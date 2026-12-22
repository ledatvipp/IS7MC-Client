//! Native Horizon Rust engine adapter aligned to Horizon Launch API 0.1.1
//! (`engines/horizon/docs/api/launch-reference.md`).
//! Keeps engine/resource pin (`26.4.1`) strictly distinct from target server protocol (`1.21.4`..`26.4.1`),
//! strips debug control-socket env vars, and passes Microsoft sessions strictly via `--session-stdin`.

pub mod pvp_suite;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use launcher_contracts::{Engine, EngineCapability, ErrorCode, LauncherError, LauncherResult};
use manifest_core::{HORIZON_ENGINE_BUILD, HORIZON_RESOURCE_BUILD};

pub const HORIZON_DATA_VERSION: i32 = 5141;
pub const HORIZON_PREPARE_STAMP: &str = "horizon-prepare.json";

/// Exact protocol map verified directly against `engines/horizon/crates/horizon-protocol/src/adapter.rs`.
pub fn protocol_for_release(version: &str) -> Option<i32> {
    match version {
        "26.4.1" => Some(779),
        "26.4" => Some(778),
        "26.3" => Some(777),
        "26.2" => Some(776),
        "26.1.2" | "26.1.1" | "26.1" => Some(775),
        "1.21.11" => Some(774),
        "1.21.10" | "1.21.9" => Some(773),
        "1.21.8" | "1.21.7" => Some(772),
        "1.21.6" => Some(771),
        "1.21.5" => Some(770),
        "1.21.4" => Some(769),
        _ => None,
    }
}

fn find_exe(engines_dir: &Path, exe_name: &str) -> Option<PathBuf> {
    let managed = engines_dir.join(HORIZON_ENGINE_BUILD).join(exe_name);
    if managed.is_file() {
        return Some(managed);
    }
    // Check workspace build output paths on D: for local dev/M1-M2 runs.
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        for anc in cwd.ancestors().take(4) {
            candidates.push(
                anc.join(".build-cache/horizon-target/release")
                    .join(exe_name),
            );
            candidates.push(anc.join(".build-cache/horizon-target/fast").join(exe_name));
        }
    }
    candidates
        .push(PathBuf::from(r"D:\LD Client\.build-cache\horizon-target\release").join(exe_name));
    candidates.push(PathBuf::from(r"D:\LD Client\.build-cache\horizon-target\fast").join(exe_name));
    candidates.into_iter().find(|p| p.is_file())
}

pub fn find_horizon_client(engines_dir: &Path) -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        "horizon-client.exe"
    } else {
        "horizon-client"
    };
    find_exe(engines_dir, exe_name)
}

pub fn find_horizon_prepare(engines_dir: &Path) -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        "horizon-prepare.exe"
    } else {
        "horizon-prepare"
    };
    find_exe(engines_dir, exe_name)
}

pub fn find_horizon_checkout_root() -> Option<PathBuf> {
    if let Ok(cwd) = std::env::current_dir() {
        for anc in cwd.ancestors().take(4) {
            let p = anc.join("engines/horizon");
            if p.join("research-lock.json").is_file() {
                return Some(p);
            }
        }
    }
    let fallback = PathBuf::from(r"D:\LD Client\engines\horizon");
    if fallback.join("research-lock.json").is_file() {
        Some(fallback)
    } else {
        None
    }
}

pub fn is_prepared_resources_ready(resources_dir: &Path) -> bool {
    let dir = resources_dir.join(HORIZON_RESOURCE_BUILD);
    dir.join(HORIZON_PREPARE_STAMP).is_file() || dir.join("horizon-resources.json").is_file()
}

/// Runs `horizon-prepare --check --root <horizon_root> --output <output_dir>` silently.
/// Returns `true` strictly when Horizon reports exit `0` (complete and current resources).
pub fn verify_prepared_resources_cli(
    prep_exe: &Path,
    horizon_root: &Path,
    output_dir: &Path,
) -> bool {
    let mut cmd = std::process::Command::new(prep_exe);
    cmd.args([
        "--check",
        "--root",
        &horizon_root.to_string_lossy(),
        "--output",
        &output_dir.to_string_lossy(),
    ])
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.status().map(|s| s.success()).unwrap_or(false)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HorizonLaunchApiInfo {
    pub launch_api: String,
    pub horizon: String,
    pub minecraft: String,
    pub options: Vec<String>,
}

/// Runs `horizon-client --launch-api` and parses the advertised Launch API contract JSON.
pub fn probe_horizon_launch_api(client_exe: &Path) -> Option<HorizonLaunchApiInfo> {
    let mut cmd = std::process::Command::new(client_exe);
    cmd.arg("--launch-api")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let val: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let options = val
        .get("options")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|o| o.get("name").and_then(|n| n.as_str()).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    Some(HorizonLaunchApiInfo {
        launch_api: val.get("launch_api")?.as_str()?.to_string(),
        horizon: val.get("horizon")?.as_str()?.to_string(),
        minecraft: val.get("minecraft")?.as_str()?.to_string(),
        options,
    })
}

/// Returns `true` when Windows Horizon should prefer DirectX 12 over Vulkan for stability.
/// Intel integrated GPUs (Iris Xe / UHD / HD) frequently hit Vulkan swapchain TDR device-lost
/// crashes under custom server resource-pack GUI shaders (`driver 101.7076`).
pub fn should_prefer_dx12_for_windows_gpu(gpu_name: &str) -> bool {
    let lower = gpu_name
        .to_ascii_lowercase()
        .replace("(r)", "")
        .replace("(tm)", "");
    let is_discrete = [
        "nvidia",
        "geforce",
        "rtx",
        "gtx",
        "radeon rx",
        "radeon pro",
        "arc a",
        "arc b",
    ]
    .iter()
    .any(|tok| lower.contains(tok));
    if is_discrete {
        return false;
    }
    lower.contains("intel")
        && (lower.contains("iris")
            || lower.contains("uhd")
            || lower.contains("hd graphics")
            || lower.contains("intel graphics"))
}

/// Maps Horizon Launch API `0.1.1` exit codes to typed launcher error codes and i18n keys.
pub fn map_horizon_exit_code(code: Option<i32>) -> (&'static str, ErrorCode) {
    match code {
        Some(2) => ("error.native_cli_refused", ErrorCode::LaunchFailed),
        Some(75) => (
            "error.native_gpu_or_resources",
            ErrorCode::RuntimeUnsupported,
        ),
        _ => ("error.engine_crash", ErrorCode::EngineCrash),
    }
}

/// Checks real on-disk availability of the compiled Horizon executable and prepared `26.4.1` resources.
pub fn probe_capabilities(engines_dir: &Path, resources_dir: &Path) -> EngineCapability {
    if find_horizon_client(engines_dir).is_none() {
        return EngineCapability {
            engine: Engine::Native,
            available: false,
            reason_code: Some("ENGINE_BINARY_MISSING".to_string()),
            engine_build: Some(HORIZON_ENGINE_BUILD.to_string()),
            resource_build: Some(HORIZON_RESOURCE_BUILD.to_string()),
        };
    }

    if !is_prepared_resources_ready(resources_dir) {
        return EngineCapability {
            engine: Engine::Native,
            available: false,
            reason_code: Some("PREPARED_RESOURCES_MISSING".to_string()),
            engine_build: Some(HORIZON_ENGINE_BUILD.to_string()),
            resource_build: Some(HORIZON_RESOURCE_BUILD.to_string()),
        };
    }

    EngineCapability {
        engine: Engine::Native,
        available: true,
        reason_code: None,
        engine_build: Some(HORIZON_ENGINE_BUILD.to_string()),
        resource_build: Some(HORIZON_RESOURCE_BUILD.to_string()),
    }
}

/// Builds argv for `horizon-prepare` matching `docs/api/launch.md`.
#[allow(clippy::too_many_arguments)]
pub fn build_horizon_prepare_args(
    horizon_root: &Path,
    version_json: &Path,
    client_jar: &Path,
    server_jar: &Path,
    libraries_dir: &Path,
    assets_dir: &Path,
    java_home: &Path,
    output_dir: &Path,
) -> Vec<String> {
    vec![
        "--prepare".to_string(),
        "--root".to_string(),
        horizon_root.to_string_lossy().to_string(),
        "--version-json".to_string(),
        version_json.to_string_lossy().to_string(),
        "--client-jar".to_string(),
        client_jar.to_string_lossy().to_string(),
        "--server-jar".to_string(),
        server_jar.to_string_lossy().to_string(),
        "--libraries-dir".to_string(),
        libraries_dir.to_string_lossy().to_string(),
        "--assets-dir".to_string(),
        assets_dir.to_string_lossy().to_string(),
        "--java-home".to_string(),
        java_home.to_string_lossy().to_string(),
        "--output".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--complete".to_string(),
        "--progress".to_string(),
        "json".to_string(),
    ]
}

#[derive(Clone, Debug)]
pub struct NativeLaunchSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub working_dir: PathBuf,
    pub env_set: BTreeMap<String, String>,
    pub env_remove: Vec<String>,
    pub stdin_session_json: Option<String>,
    pub target_protocol: i32,
    pub resource_pin: String,
}

/// Builds a hardened Horizon child process specification aligned to Launch API 0.1.1:
/// - NEVER passes `--control` or `--control-socket`
/// - Explicitly strips `HORIZON_CONTROL`, `HORIZON_MCP_SOCKET`, and `HORIZON_SESSION_FILE`
/// - Passes Microsoft session strictly over `--session-stdin`, never on CLI argv
/// - Passes `--name <offline_player_name>` (and `HORIZON_PLAYER_NAME`) for Offline profiles without
///   `--developer-single-player`, allowing singleplayer, LAN, and offline-mode servers while never
///   inheriting a Microsoft session (online-mode servers still refuse offline profiles)
#[allow(clippy::too_many_arguments)]
pub fn build_native_launch_spec(
    engines_dir: &Path,
    resources_dir: &Path,
    game_home: PathBuf,
    target_version: &str,
    server_host: Option<&str>,
    server_port: Option<u16>,
    session_json: Option<String>,
    offline_player_name: Option<&str>,
    window_icon_png: Option<&Path>,
    gpu_backend: Option<&str>,
) -> LauncherResult<NativeLaunchSpec> {
    let target_protocol = protocol_for_release(target_version).ok_or_else(|| {
        LauncherError::new(
            ErrorCode::VersionUnsupported,
            "error.native_protocol_unsupported",
            false,
        )
    })?;

    let program = find_horizon_client(engines_dir).ok_or_else(|| {
        LauncherError::new(
            ErrorCode::RuntimeUnsupported,
            "error.native_binary_missing",
            true,
        )
        .with_hint("switch_classic")
    })?;

    let res_dir = resources_dir.join(HORIZON_RESOURCE_BUILD);
    if !is_prepared_resources_ready(resources_dir) {
        return Err(LauncherError::new(
            ErrorCode::RuntimeUnsupported,
            "error.native_resources_missing",
            true,
        )
        .with_hint("prepare_resources"));
    }

    let mut args = vec![
        "--resources".to_string(),
        res_dir.to_string_lossy().to_string(),
        "--game-dir".to_string(),
        game_home.to_string_lossy().to_string(),
        "--home".to_string(),
        game_home.to_string_lossy().to_string(),
        "--width".to_string(),
        "1280".to_string(),
        "--height".to_string(),
        "720".to_string(),
    ];

    let mut env_set = BTreeMap::new();
    env_set.insert(
        "HORIZON_HOME".to_string(),
        game_home.to_string_lossy().to_string(),
    );
    if session_json.is_some() {
        args.push("--session-stdin".to_string());
        if let Some(host) = server_host {
            let port = server_port.unwrap_or(25565);
            args.push("--quickPlayMultiplayer".to_string());
            args.push(format!("{host}:{port}"));
        }
    } else if let Some(name) = offline_player_name.map(str::trim).filter(|n| !n.is_empty()) {
        args.push("--name".to_string());
        args.push(name.to_string());
        env_set.insert("HORIZON_PLAYER_NAME".to_string(), name.to_string());
    }

    if let Some(icon_path) = window_icon_png.filter(|p| p.is_file()) {
        env_set.insert(
            "IS7MC_WINDOW_ICON_PNG".to_string(),
            icon_path.to_string_lossy().to_string(),
        );
    }

    if let Some(backend) = gpu_backend {
        match backend {
            "vulkan" => {
                env_set.insert("HORIZON_GRAPHICS_API".to_string(), "vulkan".to_string());
                env_set.insert("WGPU_BACKEND".to_string(), "vulkan".to_string());
            }
            "dx12" => {
                env_set.insert("HORIZON_GRAPHICS_API".to_string(), "dx12".to_string());
                env_set.insert("WGPU_BACKEND".to_string(), "dx12".to_string());
            }
            "opengl" | "gles3" => {
                env_set.insert("HORIZON_GRAPHICS_API".to_string(), "opengl".to_string());
            }
            _ => {}
        }
    }
    // Pass explicit target protocol to IS7 Horizon for older-release servers so proxies
    // (Velocity / ViaVersion / TCPShield) cannot break auto-detection via failed or `-1` pings.
    if target_version != HORIZON_RESOURCE_BUILD {
        env_set.insert(
            "IS7MC_TARGET_PROTOCOL".to_string(),
            target_protocol.to_string(),
        );
    }

    let env_remove = vec![
        "HORIZON_CONTROL".to_string(),
        "HORIZON_MCP_SOCKET".to_string(),
        "HORIZON_SESSION_FILE".to_string(),
    ];

    Ok(NativeLaunchSpec {
        program,
        args,
        working_dir: game_home,
        env_set,
        env_remove,
        stdin_session_json: session_json,
        target_protocol,
        resource_pin: HORIZON_RESOURCE_BUILD.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_map_matches_m0_audit() {
        assert_eq!(protocol_for_release("26.4.1"), Some(779));
        assert_eq!(protocol_for_release("26.4"), Some(778));
        assert_eq!(protocol_for_release("1.21.11"), Some(774));
        assert_eq!(protocol_for_release("1.21.4"), Some(769));
        assert_eq!(protocol_for_release("1.20.1"), None);
    }

    #[test]
    fn probe_checks_stamp_and_reports_honestly() {
        let cap = probe_capabilities(Path::new("nonexistent-eng"), Path::new("nonexistent-res"));
        assert_eq!(cap.resource_build.as_deref(), Some("26.4.1"));
        assert!(!is_prepared_resources_ready(Path::new("nonexistent-res")));
    }

    #[test]
    fn launch_spec_uses_launch_api_0_1_1_and_strips_control_socket() {
        let tmp = std::env::temp_dir().join(format!("is7mc-native-test-{}", std::process::id()));
        let eng = tmp.join("engines");
        let res = tmp.join("resources");
        let bin_dir = eng.join(HORIZON_ENGINE_BUILD);
        let res_dir = res.join(HORIZON_RESOURCE_BUILD);
        std::fs::create_dir_all(&bin_dir).unwrap();
        std::fs::create_dir_all(&res_dir).unwrap();
        let exe_name = if cfg!(windows) {
            "horizon-client.exe"
        } else {
            "horizon-client"
        };
        std::fs::write(bin_dir.join(exe_name), b"stub").unwrap();
        std::fs::write(res_dir.join(HORIZON_PREPARE_STAMP), b"{}").unwrap();

        let icon_file = tmp.join("icon_128x128.png");
        std::fs::write(&icon_file, b"\x89PNG\r\n\x1a\n").unwrap();

        let online = build_native_launch_spec(
            &eng,
            &res,
            tmp.join("home"),
            "1.21.11",
            Some("is7mc.net"),
            Some(25565),
            Some(
                r#"{"name":"Alex","uuid":"069a79f444e94726a5befca90e38aaf5","access_token":"tok"}"#
                    .to_string(),
            ),
            None,
            None,
            Some("vulkan"),
        )
        .unwrap();
        assert_eq!(online.target_protocol, 774);
        assert_eq!(
            online
                .env_set
                .get("IS7MC_TARGET_PROTOCOL")
                .map(String::as_str),
            Some("774")
        );
        assert!(online.args.contains(&"--session-stdin".to_string()));
        assert!(online.args.contains(&"--quickPlayMultiplayer".to_string()));
        assert!(online.args.contains(&"is7mc.net:25565".to_string()));
        assert!(online.stdin_session_json.is_some());
        assert_eq!(
            online
                .env_set
                .get("HORIZON_GRAPHICS_API")
                .map(String::as_str),
            Some("vulkan")
        );
        assert_eq!(
            online.env_set.get("WGPU_BACKEND").map(String::as_str),
            Some("vulkan")
        );
        assert!(online.env_remove.contains(&"HORIZON_CONTROL".to_string()));
        assert!(online
            .env_remove
            .contains(&"HORIZON_MCP_SOCKET".to_string()));
        assert!(online
            .env_remove
            .contains(&"HORIZON_SESSION_FILE".to_string()));
        assert!(!online.args.iter().any(|a| a.contains("control")));
        assert!(!online.args.iter().any(|a| a.contains("access_token")));

        let local = build_native_launch_spec(
            &eng,
            &res,
            tmp.join("home"),
            "1.21.11",
            None,
            None,
            None,
            Some("zonecluck"),
            Some(&icon_file),
            Some("auto"),
        )
        .unwrap();
        assert_eq!(
            local
                .env_set
                .get("IS7MC_WINDOW_ICON_PNG")
                .map(String::as_str),
            Some(icon_file.to_string_lossy().as_ref())
        );
        assert!(!local
            .args
            .contains(&"--developer-single-player".to_string()));
        assert!(!local.args.contains(&"--session-stdin".to_string()));
        assert!(local.args.windows(2).any(|w| w == ["--name", "zonecluck"]));
        assert_eq!(
            local.env_set.get("HORIZON_PLAYER_NAME").map(String::as_str),
            Some("zonecluck")
        );
        assert!(local
            .env_remove
            .contains(&"HORIZON_SESSION_FILE".to_string()));
        assert!(!local.env_set.contains_key("WGPU_BACKEND"));
        assert!(!local.env_set.contains_key("HORIZON_GRAPHICS_API"));

        let dx12 = build_native_launch_spec(
            &eng,
            &res,
            tmp.join("home"),
            "1.21.11",
            None,
            None,
            None,
            Some("zonecluck"),
            None,
            Some("dx12"),
        )
        .unwrap();
        assert_eq!(
            dx12.env_set.get("HORIZON_GRAPHICS_API").map(String::as_str),
            Some("dx12")
        );
        assert_eq!(
            dx12.env_set.get("WGPU_BACKEND").map(String::as_str),
            Some("dx12")
        );

        let ogl = build_native_launch_spec(
            &eng,
            &res,
            tmp.join("home"),
            "1.21.11",
            None,
            None,
            None,
            Some("zonecluck"),
            None,
            Some("opengl"),
        )
        .unwrap();
        assert_eq!(
            ogl.env_set.get("HORIZON_GRAPHICS_API").map(String::as_str),
            Some("opengl")
        );
        assert!(!ogl.env_set.contains_key("WGPU_BACKEND"));

        assert!(should_prefer_dx12_for_windows_gpu(
            "Intel(R) Iris(R) Xe Graphics"
        ));
        assert!(should_prefer_dx12_for_windows_gpu(
            "Intel(R) UHD Graphics 770"
        ));
        assert!(!should_prefer_dx12_for_windows_gpu(
            "NVIDIA GeForce RTX 4060"
        ));
        assert!(!should_prefer_dx12_for_windows_gpu("AMD Radeon RX 7800 XT"));
        assert!(!should_prefer_dx12_for_windows_gpu(
            "Intel(R) Arc(TM) A750 Graphics"
        ));

        assert_eq!(
            map_horizon_exit_code(Some(2)),
            ("error.native_cli_refused", ErrorCode::LaunchFailed)
        );
        assert_eq!(
            map_horizon_exit_code(Some(75)),
            (
                "error.native_gpu_or_resources",
                ErrorCode::RuntimeUnsupported
            )
        );
        assert_eq!(
            map_horizon_exit_code(Some(101)),
            ("error.engine_crash", ErrorCode::EngineCrash)
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
