//! Versioned FFI/JNI bridge surface for the Android ARM64 Jetpack Compose shell (`apps/android`).
//! Routes bounded UTF-8 JSON commands into a shared `LauncherOrchestrator` backed by a compact
//! 2-thread Tokio runtime, never panics across FFI boundaries, and never exposes raw pointers or
//! credentials to the JVM layer.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use account_core::InMemorySecretStore;
use content_store::DataLayout;
use launcher_contracts::{
    Engine, ErrorCode, Language, LauncherError, LauncherResult, ProfilePatch,
    CONTRACT_SCHEMA_VERSION, VALID_PVP_MODULES, VALID_PVP_PRESETS,
};
use launcher_core::LauncherOrchestrator;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

const MAX_PAYLOAD_BYTES: usize = 256 * 1024;
const MAX_TOUCH_BUTTONS: usize = 32;
const TOUCH_LAYOUT_FILE: &str = "android-touch-layout.json";
const VALID_TOUCH_PRESETS: &[&str] = &["default-pvp", "claw-4-finger", "left-handed"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct TouchButtonDto {
    id: String,
    x: f32,
    y: f32,
    scale: f32,
    opacity: f32,
    #[serde(default = "default_true")]
    visible: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct TouchLayoutDto {
    preset: String,
    #[serde(default = "default_one")]
    global_scale: f32,
    #[serde(default = "default_opacity")]
    global_opacity: f32,
    #[serde(default)]
    buttons: Vec<TouchButtonDto>,
}

fn default_true() -> bool {
    true
}

fn default_one() -> f32 {
    1.0
}

fn default_opacity() -> f32 {
    0.72
}

fn sanitize_touch_layout(mut layout: TouchLayoutDto) -> LauncherResult<TouchLayoutDto> {
    if !VALID_TOUCH_PRESETS.contains(&layout.preset.as_str()) {
        return Err(LauncherError::new(
            ErrorCode::Unknown,
            "error.invalid_touch_preset",
            false,
        ));
    }
    if layout.buttons.len() > MAX_TOUCH_BUTTONS {
        return Err(LauncherError::new(
            ErrorCode::Unknown,
            "error.too_many_touch_buttons",
            false,
        ));
    }
    layout.global_scale = layout.global_scale.clamp(0.5, 2.0);
    layout.global_opacity = layout.global_opacity.clamp(0.2, 1.0);
    for btn in &mut layout.buttons {
        btn.id = btn.id.trim().chars().take(32).collect();
        if btn.id.is_empty() {
            return Err(LauncherError::new(
                ErrorCode::Unknown,
                "error.invalid_touch_button_id",
                false,
            ));
        }
        btn.x = btn.x.clamp(0.0, 1.0);
        btn.y = btn.y.clamp(0.0, 1.0);
        btn.scale = btn.scale.clamp(0.5, 2.0);
        btn.opacity = btn.opacity.clamp(0.2, 1.0);
    }
    Ok(layout)
}

fn write_touch_layout_atomic(
    data_dir: &std::path::Path,
    layout: &TouchLayoutDto,
) -> LauncherResult<()> {
    std::fs::create_dir_all(data_dir)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true))?;
    let path = data_dir.join(TOUCH_LAYOUT_FILE);
    let tmp = data_dir.join(format!("{TOUCH_LAYOUT_FILE}.tmp"));
    let body = serde_json::to_string_pretty(layout)
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false))?;
    std::fs::write(&tmp, body.as_bytes())
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true))?;
    std::fs::rename(&tmp, &path).map_err(|_| {
        let _ = std::fs::remove_file(&tmp);
        LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
    })?;
    Ok(())
}

struct HostInstance {
    data_dir: PathBuf,
    runtime: tokio::runtime::Runtime,
    core: Arc<LauncherOrchestrator>,
}

fn host_slot() -> &'static Mutex<Option<HostInstance>> {
    static HOST: OnceLock<Mutex<Option<HostInstance>>> = OnceLock::new();
    HOST.get_or_init(|| Mutex::new(None))
}

fn init_host(data_dir: PathBuf, ms_client_id: Option<String>) -> LauncherResult<bool> {
    if data_dir.as_os_str().is_empty() {
        return Err(LauncherError::new(
            ErrorCode::Unknown,
            "error.invalid_data_dir",
            false,
        ));
    }

    let mut guard = host_slot()
        .lock()
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.lock_poisoned", false))?;

    if let Some(ref existing) = *guard {
        if existing.data_dir == data_dir {
            return Ok(false);
        }
    }

    let layout = DataLayout::new(&data_dir)?;
    let secrets = Arc::new(InMemorySecretStore::default());
    let core = LauncherOrchestrator::open_with(layout, secrets, ms_client_id)?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("is7mc-android-core")
        .enable_all()
        .build()
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.runtime_init_failed", false))?;

    *guard = Some(HostInstance {
        data_dir,
        runtime,
        core,
    });
    Ok(true)
}

fn with_host<T, F>(f: F) -> LauncherResult<T>
where
    F: FnOnce(&tokio::runtime::Runtime, &Arc<LauncherOrchestrator>) -> LauncherResult<T>,
{
    let guard = host_slot()
        .lock()
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.lock_poisoned", false))?;
    let Some(ref host) = *guard else {
        return Err(LauncherError::new(
            ErrorCode::RuntimeUnsupported,
            "error.android_core_not_initialized",
            true,
        ));
    };
    f(&host.runtime, &host.core)
}

fn shutdown_host() -> LauncherResult<()> {
    let mut guard = host_slot()
        .lock()
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.lock_poisoned", false))?;
    if let Some(host) = guard.take() {
        drop(host.core);
        host.runtime.shutdown_background();
    }
    Ok(())
}

fn ok_json<T: Serialize>(data: &T) -> String {
    match serde_json::to_value(data) {
        Ok(val) => json!({ "ok": true, "data": val }).to_string(),
        Err(_) => make_error_json(ErrorCode::Unknown, "error.serialize_failed"),
    }
}

fn make_error_json(code: ErrorCode, key: &str) -> String {
    let err = LauncherError::new(code, key, false);
    json!({ "ok": false, "error": err }).to_string()
}

fn err_to_json(err: LauncherError) -> String {
    json!({ "ok": false, "error": err }).to_string()
}

fn parse_uuid(val: &Value, field: &str) -> LauncherResult<Uuid> {
    let raw = val
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| LauncherError::new(ErrorCode::Unknown, "error.missing_field", false))?;
    Uuid::parse_str(raw)
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.invalid_uuid", false))
}

fn dispatch_command(val: &Value) -> String {
    let cmd = val.get("command").and_then(Value::as_str).unwrap_or("");
    let res = match cmd {
        "handshake" => {
            let initialized = host_slot().lock().map(|g| g.is_some()).unwrap_or(false);
            return json!({
                "ok": true,
                "schema": CONTRACT_SCHEMA_VERSION,
                "launcher_version": env!("CARGO_PKG_VERSION"),
                "engine_targets": ["native", "classic"],
                "initialized": initialized,
            })
            .to_string();
        }
        "init" => {
            let Some(dir_str) = val
                .get("data_dir")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                return make_error_json(ErrorCode::Unknown, "error.invalid_data_dir");
            };
            let ms_client_id = val
                .get("ms_client_id")
                .and_then(Value::as_str)
                .map(str::to_string);
            init_host(PathBuf::from(dir_str), ms_client_id).map(|created| {
                json!({
                    "initialized": true,
                    "created": created,
                    "schema": CONTRACT_SCHEMA_VERSION,
                })
            })
        }
        "get_snapshot" => {
            with_host(|rt, core| Ok(rt.block_on(core.get_snapshot()))).and_then(|s| {
                serde_json::to_value(s).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
                })
            })
        }
        "list_versions" => {
            let engine = match val.get("engine").and_then(Value::as_str) {
                Some("native") => Some(Engine::Native),
                Some("classic") => Some(Engine::Classic),
                _ => None,
            };
            let include_snapshots = val
                .get("include_snapshots")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            with_host(|rt, core| {
                let mut entries = rt.block_on(core.list_versions(engine));
                if !include_snapshots {
                    entries.retain(|e| !e.is_snapshot);
                }
                Ok(entries)
            })
            .and_then(|e| {
                serde_json::to_value(e).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
                })
            })
        }
        "create_offline_profile" => {
            let name = val.get("name").and_then(Value::as_str).unwrap_or("");
            with_host(|rt, core| rt.block_on(core.create_offline_profile(name))).and_then(|a| {
                serde_json::to_value(a).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
                })
            })
        }
        "select_account" => match parse_uuid(val, "account_id") {
            Ok(id) => with_host(|rt, core| rt.block_on(core.select_account(id))).and_then(|s| {
                serde_json::to_value(s).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
                })
            }),
            Err(e) => Err(e),
        },
        "remove_account" => {
            let confirm = val.get("confirm").and_then(Value::as_bool).unwrap_or(false);
            match parse_uuid(val, "account_id") {
                Ok(id) => with_host(|rt, core| rt.block_on(core.remove_account(id, confirm)))
                    .map(|_| json!({ "removed": true })),
                Err(e) => Err(e),
            }
        }
        "save_profile" => {
            let profile_id = match parse_uuid(val, "profile_id") {
                Ok(id) => id,
                Err(e) => return err_to_json(e),
            };
            let expected_generation = val
                .get("expected_generation")
                .and_then(Value::as_u64)
                .unwrap_or(1);
            let patch_val = val
                .get("patch")
                .cloned()
                .unwrap_or(Value::Object(Default::default()));
            let patch: ProfilePatch = match serde_json::from_value(patch_val) {
                Ok(p) => p,
                Err(_) => return make_error_json(ErrorCode::Unknown, "error.invalid_patch"),
            };
            with_host(|rt, core| {
                rt.block_on(core.save_profile(profile_id, patch, expected_generation))
            })
            .and_then(|r| {
                serde_json::to_value(r).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
                })
            })
        }
        "set_language" => {
            let lang = match val.get("language").and_then(Value::as_str) {
                Some("en") => Language::En,
                Some("vi") => Language::Vi,
                _ => return make_error_json(ErrorCode::Unknown, "error.invalid_language"),
            };
            with_host(|rt, core| rt.block_on(core.set_language(lang))).and_then(|s| {
                serde_json::to_value(s).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
                })
            })
        }
        "get_server_status" => {
            let force = val.get("force").and_then(Value::as_bool).unwrap_or(false);
            with_host(|rt, core| Ok(rt.block_on(core.get_server_status(force)))).and_then(|s| {
                serde_json::to_value(s).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
                })
            })
        }
        "cache_preview" => {
            with_host(|rt, core| Ok(rt.block_on(core.cache_preview()))).and_then(|p| {
                serde_json::to_value(p).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
                })
            })
        }
        "cache_cleanup" => {
            let confirm = val.get("confirm").and_then(Value::as_bool).unwrap_or(false);
            match parse_uuid(val, "preview_id") {
                Ok(id) => with_host(|rt, core| rt.block_on(core.cache_cleanup(id, confirm)))
                    .and_then(|r| {
                        serde_json::to_value(r).map_err(|_| {
                            LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
                        })
                    }),
                Err(e) => Err(e),
            }
        }
        "probe_capabilities" => Ok(json!({
            "schema": CONTRACT_SCHEMA_VERSION,
            "launcher_version": env!("CARGO_PKG_VERSION"),
            "native": {
                "ready": false,
                "reason_code": "M2_HORIZON_ANDROID_PENDING"
            },
            "classic": {
                "ready": false,
                "reason_code": "M3_CLASSIC_ANDROID_JVM_PENDING"
            },
            "pvp_presets": VALID_PVP_PRESETS,
            "pvp_modules": VALID_PVP_MODULES,
            "touch_presets": VALID_TOUCH_PRESETS,
        })),
        "set_pvp_suite" => {
            let profile_id = match parse_uuid(val, "profile_id") {
                Ok(id) => id,
                Err(e) => return err_to_json(e),
            };
            let expected_generation = val
                .get("expected_generation")
                .and_then(Value::as_u64)
                .unwrap_or(1);
            let pvp_preset = val
                .get("pvp_preset")
                .and_then(Value::as_str)
                .map(str::to_string);
            let pvp_modules: Option<Option<Vec<String>>> = match val.get("pvp_modules") {
                Some(Value::Array(arr)) => Some(Some(
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect(),
                )),
                Some(Value::Null) => Some(None),
                None => None,
                Some(_) => {
                    return make_error_json(ErrorCode::Unknown, "error.invalid_pvp_modules");
                }
            };
            let patch = ProfilePatch {
                pvp_preset,
                pvp_modules,
                ..Default::default()
            };
            with_host(|rt, core| {
                rt.block_on(core.save_profile(profile_id, patch, expected_generation))
            })
            .and_then(|r| {
                serde_json::to_value(r).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
                })
            })
        }
        "save_touch_layout" => {
            let raw_layout = val
                .get("layout")
                .cloned()
                .unwrap_or(Value::Object(Default::default()));
            let parsed: TouchLayoutDto = match serde_json::from_value(raw_layout) {
                Ok(l) => l,
                Err(_) => return make_error_json(ErrorCode::Unknown, "error.invalid_touch_layout"),
            };
            let sanitized = match sanitize_touch_layout(parsed) {
                Ok(l) => l,
                Err(e) => return err_to_json(e),
            };
            with_host(|_rt, core| {
                write_touch_layout_atomic(core.layout().root.as_path(), &sanitized)?;
                serde_json::to_value(&sanitized).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
                })
            })
        }
        "get_touch_layout" => with_host(|_rt, core| {
            let path = core.layout().root.join(TOUCH_LAYOUT_FILE);
            if !path.is_file() {
                return Ok(json!(null));
            }
            let raw = std::fs::read_to_string(&path).map_err(|_| {
                LauncherError::new(ErrorCode::Unknown, "error.touch_layout_read_failed", true)
            })?;
            let parsed: TouchLayoutDto = serde_json::from_str(&raw).map_err(|_| {
                LauncherError::new(ErrorCode::Unknown, "error.invalid_touch_layout", true)
            })?;
            serde_json::to_value(parsed).map_err(|_| {
                LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
            })
        }),
        "export_redacted_diagnostics" => {
            let consent = val.get("consent").and_then(Value::as_bool).unwrap_or(false);
            with_host(|rt, core| rt.block_on(core.export_diagnostics(consent))).and_then(|r| {
                serde_json::to_value(r).map_err(|_| {
                    LauncherError::new(ErrorCode::Unknown, "error.serialize_failed", false)
                })
            })
        }
        "shutdown" => shutdown_host().map(|_| json!({ "shutdown": true })),
        _ => {
            return make_error_json(
                ErrorCode::VersionUnsupported,
                "error.android_command_pending_bridge",
            );
        }
    };

    match res {
        Ok(data) => ok_json(&data),
        Err(err) => err_to_json(err),
    }
}

/// Returns the contract schema version spoken by this native core library.
#[no_mangle]
#[allow(unsafe_code)]
pub extern "C" fn is7mc_core_schema_version() -> u32 {
    CONTRACT_SCHEMA_VERSION
}

/// Validates and routes a bounded UTF-8 JSON command request safely without panicking.
/// Caller owns freeing the returned string via `is7mc_core_free_string`.
///
/// # Safety
/// `input_ptr` must be either null or a valid, null-terminated UTF-8 C string that stays
/// readable for the duration of this call.
#[no_mangle]
#[allow(unsafe_code)]
pub unsafe extern "C" fn is7mc_core_dispatch_json(input_ptr: *const c_char) -> *mut c_char {
    let result = std::panic::catch_unwind(|| {
        if input_ptr.is_null() {
            return make_error_json(ErrorCode::Unknown, "error.null_input");
        }
        let cstr = CStr::from_ptr(input_ptr);
        let Ok(raw) = cstr.to_str() else {
            return make_error_json(ErrorCode::Unknown, "error.invalid_utf8");
        };
        if raw.len() > MAX_PAYLOAD_BYTES {
            return make_error_json(ErrorCode::Unknown, "error.payload_too_large");
        }
        let Ok(val) = serde_json::from_str::<Value>(raw) else {
            return make_error_json(ErrorCode::Unknown, "error.invalid_json");
        };
        dispatch_command(&val)
    });

    let body =
        result.unwrap_or_else(|_| make_error_json(ErrorCode::Unknown, "error.internal_panic"));
    CString::new(body)
        .unwrap_or_else(|_| CString::default())
        .into_raw()
}

/// Frees a C string previously returned by `is7mc_core_dispatch_json`.
///
/// # Safety
/// `ptr` must be either null or a pointer previously returned by `is7mc_core_dispatch_json`
/// that has not yet been freed.
#[no_mangle]
#[allow(unsafe_code)]
pub unsafe extern "C" fn is7mc_core_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _ = CString::from_raw(ptr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(unsafe_code)]
    fn call_json(payload: &Value) -> Value {
        let req = CString::new(payload.to_string()).unwrap();
        let ptr = unsafe { is7mc_core_dispatch_json(req.as_ptr()) };
        let text = unsafe { CStr::from_ptr(ptr).to_str().unwrap().to_owned() };
        unsafe { is7mc_core_free_string(ptr) };
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    #[allow(unsafe_code)]
    fn handshake_and_null_guard() {
        assert_eq!(is7mc_core_schema_version(), CONTRACT_SCHEMA_VERSION);
        let null_res = unsafe { is7mc_core_dispatch_json(std::ptr::null()) };
        let s = unsafe { CStr::from_ptr(null_res).to_str().unwrap().to_owned() };
        unsafe { is7mc_core_free_string(null_res) };
        assert!(s.contains("\"ok\":false"));

        // Invalid UTF-8 rejected without panicking.
        let bad_utf8: [u8; 3] = [0xff, 0xfe, 0x00];
        let utf8_res = unsafe { is7mc_core_dispatch_json(bad_utf8.as_ptr().cast()) };
        let utf8_s = unsafe { CStr::from_ptr(utf8_res).to_str().unwrap().to_owned() };
        unsafe { is7mc_core_free_string(utf8_res) };
        assert!(utf8_s.contains("error.invalid_utf8"));

        // Payload over 256 KiB rejected cleanly.
        let huge = format!(
            "{{\"command\":\"handshake\",\"pad\":\"{}\"}}",
            "a".repeat(MAX_PAYLOAD_BYTES + 16)
        );
        let huge_c = CString::new(huge).unwrap();
        let huge_res = unsafe { is7mc_core_dispatch_json(huge_c.as_ptr()) };
        let huge_s = unsafe { CStr::from_ptr(huge_res).to_str().unwrap().to_owned() };
        unsafe { is7mc_core_free_string(huge_res) };
        assert!(huge_s.contains("error.payload_too_large"));

        let hs = call_json(&json!({ "command": "handshake" }));
        assert_eq!(hs["ok"], true);
        assert_eq!(hs["schema"], CONTRACT_SCHEMA_VERSION);
    }

    #[test]
    fn full_android_core_lifecycle_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let init = call_json(&json!({
            "command": "init",
            "data_dir": dir.path().to_string_lossy(),
        }));
        assert_eq!(init["ok"], true, "{init}");

        let snap = call_json(&json!({ "command": "get_snapshot" }));
        assert_eq!(snap["ok"], true, "{snap}");
        let profile_id = snap["data"]["profiles"][0]["profile_id"]
            .as_str()
            .unwrap()
            .to_string();

        let versions = call_json(&json!({ "command": "list_versions", "engine": "classic" }));
        assert_eq!(versions["ok"], true, "{versions}");
        assert!(versions["data"].as_array().unwrap().len() >= 2);

        let bad_user = call_json(&json!({ "command": "create_offline_profile", "name": "a" }));
        assert_eq!(bad_user["ok"], false, "{bad_user}");

        let created = call_json(&json!({
            "command": "create_offline_profile",
            "name": "IS7Android",
        }));
        assert_eq!(created["ok"], true, "{created}");
        let acct_id = created["data"]["account_id"].as_str().unwrap().to_string();

        let selected = call_json(&json!({
            "command": "select_account",
            "account_id": acct_id,
        }));
        assert_eq!(selected["ok"], true, "{selected}");
        let generation = selected["data"]["generation"].as_u64().unwrap();

        let saved = call_json(&json!({
            "command": "save_profile",
            "profile_id": profile_id,
            "expected_generation": generation,
            "patch": {
                "engine": "classic",
                "target_version": "1.21.11",
                "flavor": "optimized-fabric",
                "pvp_preset": "pvp-fps",
            },
        }));
        assert_eq!(saved["ok"], true, "{saved}");
        assert_eq!(saved["data"]["profile"]["pvp_preset"], "pvp-fps");

        let lang = call_json(&json!({ "command": "set_language", "language": "en" }));
        assert_eq!(lang["ok"], true, "{lang}");
        assert_eq!(lang["data"]["language"], "en");

        let preview = call_json(&json!({ "command": "cache_preview" }));
        assert_eq!(preview["ok"], true, "{preview}");

        let caps = call_json(&json!({ "command": "probe_capabilities" }));
        assert_eq!(caps["ok"], true, "{caps}");
        assert_eq!(
            caps["data"]["native"]["reason_code"],
            "M2_HORIZON_ANDROID_PENDING"
        );
        assert_eq!(
            caps["data"]["classic"]["reason_code"],
            "M3_CLASSIC_ANDROID_JVM_PENDING"
        );
        assert!(caps["data"]["pvp_presets"].as_array().unwrap().len() >= 4);
        assert!(caps["data"]["pvp_modules"].as_array().unwrap().len() >= 17);

        let latest_snap = call_json(&json!({ "command": "get_snapshot" }));
        let pvp_gen = latest_snap["data"]["generation"].as_u64().unwrap();
        let pvp_res = call_json(&json!({
            "command": "set_pvp_suite",
            "profile_id": profile_id,
            "expected_generation": pvp_gen,
            "pvp_preset": "pvp-pro",
            "pvp_modules": ["fps-core", "hud-suite", "zoom"],
        }));
        assert_eq!(pvp_res["ok"], true, "{pvp_res}");
        assert_eq!(pvp_res["data"]["profile"]["pvp_preset"], "pvp-pro");

        let bad_touch = call_json(&json!({
            "command": "save_touch_layout",
            "layout": { "preset": "not-valid", "buttons": [] }
        }));
        assert_eq!(bad_touch["ok"], false, "{bad_touch}");

        let touch_save = call_json(&json!({
            "command": "save_touch_layout",
            "layout": {
                "preset": "claw-4-finger",
                "global_scale": 5.0,
                "global_opacity": 0.01,
                "buttons": [
                    { "id": "attack", "x": 1.4, "y": -0.3, "scale": 3.0, "opacity": 0.1, "visible": true }
                ]
            }
        }));
        assert_eq!(touch_save["ok"], true, "{touch_save}");
        assert_eq!(touch_save["data"]["global_scale"], 2.0);
        assert!((touch_save["data"]["global_opacity"].as_f64().unwrap() - 0.2).abs() < 1e-5);
        assert_eq!(touch_save["data"]["buttons"][0]["x"], 1.0);
        assert_eq!(touch_save["data"]["buttons"][0]["y"], 0.0);
        assert_eq!(touch_save["data"]["buttons"][0]["scale"], 2.0);
        assert!(
            (touch_save["data"]["buttons"][0]["opacity"]
                .as_f64()
                .unwrap()
                - 0.2)
                .abs()
                < 1e-5
        );

        let touch_get = call_json(&json!({ "command": "get_touch_layout" }));
        assert_eq!(touch_get["ok"], true, "{touch_get}");
        assert_eq!(touch_get["data"]["preset"], "claw-4-finger");

        let diag_denied =
            call_json(&json!({ "command": "export_redacted_diagnostics", "consent": false }));
        assert_eq!(diag_denied["ok"], false, "{diag_denied}");
        let diag_ok =
            call_json(&json!({ "command": "export_redacted_diagnostics", "consent": true }));
        assert_eq!(diag_ok["ok"], true, "{diag_ok}");

        let bye = call_json(&json!({ "command": "shutdown" }));
        assert_eq!(bye["ok"], true, "{bye}");
    }
}
