//! Versioned FFI/JNI bridge surface for the Android ARM64 Jetpack Compose shell (`apps/android`).
//! Never panics across FFI boundaries; never exposes raw pointers or credentials.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use launcher_contracts::{ErrorCode, LauncherError, CONTRACT_SCHEMA_VERSION};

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
        if raw.len() > 256 * 1024 {
            return make_error_json(ErrorCode::Unknown, "error.payload_too_large");
        }
        let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
            return make_error_json(ErrorCode::Unknown, "error.invalid_json");
        };
        let cmd = val.get("command").and_then(|v| v.as_str()).unwrap_or("");
        match cmd {
            "handshake" => serde_json::json!({
                "ok": true,
                "schema": CONTRACT_SCHEMA_VERSION,
                "engine_targets": ["native", "classic"]
            })
            .to_string(),
            _ => make_error_json(
                ErrorCode::VersionUnsupported,
                "error.android_command_pending_bridge",
            ),
        }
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

fn make_error_json(code: ErrorCode, key: &str) -> String {
    let err = LauncherError::new(code, key, false);
    serde_json::json!({ "ok": false, "error": err }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(unsafe_code)]
    fn handshake_and_null_guard() {
        assert_eq!(is7mc_core_schema_version(), CONTRACT_SCHEMA_VERSION);
        let null_res = unsafe { is7mc_core_dispatch_json(std::ptr::null()) };
        let s = unsafe { CStr::from_ptr(null_res).to_str().unwrap().to_owned() };
        unsafe { is7mc_core_free_string(null_res) };
        assert!(s.contains("\"ok\":false"));

        let req = CString::new(r#"{"command":"handshake"}"#).unwrap();
        let ok_res = unsafe { is7mc_core_dispatch_json(req.as_ptr()) };
        let ok_s = unsafe { CStr::from_ptr(ok_res).to_str().unwrap().to_owned() };
        unsafe { is7mc_core_free_string(ok_res) };
        assert!(ok_s.contains("\"ok\":true"));
    }
}
