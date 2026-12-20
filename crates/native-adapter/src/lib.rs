//! Native Horizon Rust engine adapter aligned to Horizon Launch API 0.1.1
//! (`engines/horizon/docs/api/launch-reference.md`).
//! Keeps engine/resource pin (`26.4.1`) strictly distinct from target server protocol (`1.21.4`..`26.4.1`),
//! strips debug control-socket env vars, and passes Microsoft sessions strictly via `--session-stdin`.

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
/// - Explicitly strips `HORIZON_CONTROL` and `HORIZON_MCP_SOCKET` from child environment
/// - Passes Microsoft session strictly over `--session-stdin`, never on CLI argv
/// - Uses `--developer-single-player` for local offline runs (no online impersonation)
pub fn build_native_launch_spec(
    engines_dir: &Path,
    resources_dir: &Path,
    game_home: PathBuf,
    target_version: &str,
    server_host: Option<&str>,
    server_port: Option<u16>,
    session_json: Option<String>,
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

    if session_json.is_some() {
        args.push("--session-stdin".to_string());
        if let Some(host) = server_host {
            let port = server_port.unwrap_or(25565);
            args.push("--quickPlayMultiplayer".to_string());
            args.push(format!("{host}:{port}"));
        }
    } else {
        args.push("--developer-single-player".to_string());
    }

    let mut env_set = BTreeMap::new();
    env_set.insert(
        "HORIZON_HOME".to_string(),
        game_home.to_string_lossy().to_string(),
    );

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

        let online = build_native_launch_spec(
            &eng,
            &res,
            tmp.join("home"),
            "1.21.11",
            Some("play.is7mc.net"),
            Some(25565),
            Some(
                r#"{"name":"Alex","uuid":"069a79f444e94726a5befca90e38aaf5","access_token":"tok"}"#
                    .to_string(),
            ),
        )
        .unwrap();
        assert_eq!(online.target_protocol, 774);
        assert!(online.args.contains(&"--session-stdin".to_string()));
        assert!(online.args.contains(&"--quickPlayMultiplayer".to_string()));
        assert!(online.args.contains(&"play.is7mc.net:25565".to_string()));
        assert!(online.stdin_session_json.is_some());
        assert!(online.env_remove.contains(&"HORIZON_CONTROL".to_string()));
        assert!(!online.args.iter().any(|a| a.contains("control")));
        assert!(!online.args.iter().any(|a| a.contains("access_token")));

        let local =
            build_native_launch_spec(&eng, &res, tmp.join("home"), "1.21.11", None, None, None)
                .unwrap();
        assert!(local
            .args
            .contains(&"--developer-single-player".to_string()));
        assert!(!local.args.contains(&"--session-stdin".to_string()));

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
