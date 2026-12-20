//! Native Horizon Rust engine adapter.
//! Keeps engine/resource pin (`26.4.1`) strictly distinct from target server protocol (`1.21.4`..`26.4.1`),
//! strips debug control-socket env vars, and never reports fake Ready/Stable status.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use launcher_contracts::{Engine, EngineCapability, ErrorCode, LauncherError, LauncherResult};
use manifest_core::{HORIZON_ENGINE_BUILD, HORIZON_RESOURCE_BUILD};

pub const HORIZON_DATA_VERSION: i32 = 5141;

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

/// Checks real on-disk availability of the compiled Horizon executable and prepared `26.4.1` resources.
pub fn probe_capabilities(engines_dir: &Path, resources_dir: &Path) -> EngineCapability {
    let exe_name = if cfg!(windows) {
        "horizon-client.exe"
    } else {
        "horizon-client"
    };
    let exe_path = engines_dir.join(HORIZON_ENGINE_BUILD).join(exe_name);
    let res_marker = resources_dir
        .join(HORIZON_RESOURCE_BUILD)
        .join("horizon-resources.json");

    if !exe_path.exists() {
        return EngineCapability {
            engine: Engine::Native,
            available: false,
            reason_code: Some("ENGINE_BINARY_MISSING".to_string()),
            engine_build: Some(HORIZON_ENGINE_BUILD.to_string()),
            resource_build: Some(HORIZON_RESOURCE_BUILD.to_string()),
        };
    }

    if !res_marker.exists() {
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

#[derive(Clone, Debug)]
pub struct NativeLaunchSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub working_dir: PathBuf,
    pub env_set: BTreeMap<String, String>,
    pub env_remove: Vec<String>,
    pub target_protocol: i32,
    pub resource_pin: String,
}

/// Builds a hardened Horizon child process specification:
/// - NEVER passes `--control` or `--control-socket`
/// - Explicitly strips `HORIZON_CONTROL` from child environment
/// - Never invokes `horizon-ctl` or `horizon-mcp`
pub fn build_native_launch_spec(
    engines_dir: &Path,
    resources_dir: &Path,
    game_home: PathBuf,
    target_version: &str,
    server_host: Option<&str>,
    server_port: Option<u16>,
) -> LauncherResult<NativeLaunchSpec> {
    let target_protocol = protocol_for_release(target_version).ok_or_else(|| {
        LauncherError::new(
            ErrorCode::VersionUnsupported,
            "error.native_protocol_unsupported",
            false,
        )
    })?;

    let exe_name = if cfg!(windows) {
        "horizon-client.exe"
    } else {
        "horizon-client"
    };
    let program = engines_dir.join(HORIZON_ENGINE_BUILD).join(exe_name);
    if !program.exists() {
        return Err(LauncherError::new(
            ErrorCode::RuntimeUnsupported,
            "error.native_binary_missing",
            true,
        )
        .with_hint("switch_classic"));
    }

    let res_dir = resources_dir.join(HORIZON_RESOURCE_BUILD);
    if !res_dir.join("horizon-resources.json").exists() {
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
    ];
    if let Some(host) = server_host {
        let port = server_port.unwrap_or(25565);
        args.push("--server".to_string());
        args.push(format!("{host}:{port}"));
    }

    let mut env_set = BTreeMap::new();
    env_set.insert(
        "HORIZON_HOME".to_string(),
        game_home.to_string_lossy().to_string(),
    );

    // Release hardening: strip debug/control socket env vars unconditionally.
    let env_remove = vec![
        "HORIZON_CONTROL".to_string(),
        "HORIZON_MCP_SOCKET".to_string(),
    ];

    Ok(NativeLaunchSpec {
        program,
        args,
        working_dir: game_home,
        env_set,
        env_remove,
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
    fn probe_reports_missing_honestly() {
        let cap = probe_capabilities(Path::new("nonexistent-eng"), Path::new("nonexistent-res"));
        assert!(!cap.available);
        assert_eq!(cap.reason_code.as_deref(), Some("ENGINE_BINARY_MISSING"));
        assert_eq!(cap.resource_build.as_deref(), Some("26.4.1"));
    }

    #[test]
    fn launch_spec_strips_control_socket_and_never_passes_control_flag() {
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
        std::fs::write(res_dir.join("horizon-resources.json"), b"{}").unwrap();

        let spec = build_native_launch_spec(
            &eng,
            &res,
            tmp.join("home"),
            "1.21.11",
            Some("play.is7mc.net"),
            Some(25565),
        )
        .unwrap();
        assert_eq!(spec.target_protocol, 774);
        assert_eq!(spec.resource_pin, "26.4.1");
        assert!(spec.env_remove.contains(&"HORIZON_CONTROL".to_string()));
        assert!(!spec.args.iter().any(|a| a.contains("control")));

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
