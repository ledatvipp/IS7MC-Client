//! Official Minecraft: Java Edition Classic adapter.
//! Resolves Mojang version metadata rules, detects installed Java 21 / Java 25 runtimes,
//! builds safe shell-free argv `LaunchSpec`s, and manages pinned Fabric allowlist profiles.

pub mod fabric_mods;
pub mod installer;
pub mod java_runtime;

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use launcher_contracts::{
    validate_jvm_preset, ClassicFlavor, DetectedRuntime, ErrorCode, LauncherError, LauncherResult,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize)]
pub struct MojangRuleOs {
    pub name: Option<String>,
    pub arch: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MojangRule {
    pub action: String,
    pub os: Option<MojangRuleOs>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MojangArtifact {
    pub path: Option<String>,
    pub sha1: Option<String>,
    pub size: Option<u64>,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MojangDownloads {
    pub artifact: Option<MojangArtifact>,
    #[serde(default)]
    pub classifiers: Option<BTreeMap<String, MojangArtifact>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MojangLibrary {
    pub name: String,
    pub downloads: Option<MojangDownloads>,
    pub rules: Option<Vec<MojangRule>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MojangJavaVersion {
    pub component: String,
    #[serde(rename = "majorVersion")]
    pub major_version: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MojangAssetIndex {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MojangVersionDownloads {
    pub client: Option<MojangArtifact>,
    #[serde(default)]
    pub server: Option<MojangArtifact>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MojangVersionMeta {
    pub id: String,
    #[serde(rename = "mainClass")]
    pub main_class: String,
    #[serde(rename = "assetIndex")]
    pub asset_index: MojangAssetIndex,
    #[serde(rename = "javaVersion")]
    pub java_version: MojangJavaVersion,
    #[serde(default)]
    pub downloads: Option<MojangVersionDownloads>,
    pub libraries: Vec<MojangLibrary>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FabricModPin {
    pub id: String,
    pub name: String,
    pub version: String,
    pub mc_version: String,
    pub sha256: String,
    pub license: String,
}

/// Curated optimization allowlist metadata (downloaded from official origins after verification,
/// never bundled as unsigned JARs).
pub fn approved_fabric_allowlist(mc_version: &str) -> Vec<FabricModPin> {
    if !matches!(
        mc_version,
        "1.21.4"
            | "1.21.5"
            | "1.21.6"
            | "1.21.7"
            | "1.21.8"
            | "1.21.9"
            | "1.21.10"
            | "1.21.11"
            | "26.1"
            | "26.1.1"
            | "26.1.2"
            | "26.2"
            | "26.3"
            | "26.4"
            | "26.4.1"
    ) {
        return vec![];
    }
    vec![
        FabricModPin {
            id: "sodium".into(),
            name: "Sodium".into(),
            version: "pending-pin".into(),
            mc_version: mc_version.into(),
            sha256: String::new(),
            license: "PolyForm-Shield-1.0.0 (user-fetched from Modrinth)".into(),
        },
        FabricModPin {
            id: "lithium".into(),
            name: "Lithium".into(),
            version: "pending-pin".into(),
            mc_version: mc_version.into(),
            sha256: String::new(),
            license: "LGPL-3.0".into(),
        },
        FabricModPin {
            id: "ferrite-core".into(),
            name: "FerriteCore".into(),
            version: "pending-pin".into(),
            mc_version: mc_version.into(),
            sha256: String::new(),
            license: "MIT".into(),
        },
        FabricModPin {
            id: "immediatelyfast".into(),
            name: "ImmediatelyFast".into(),
            version: "pending-pin".into(),
            mc_version: mc_version.into(),
            sha256: String::new(),
            license: "LGPL-3.0".into(),
        },
    ]
}

/// Evaluates Mojang OS/arch rules deterministically for a target platform.
pub fn rule_allows(rules: Option<&[MojangRule]>, os_name: &str, arch: &str) -> bool {
    let Some(rules) = rules else {
        return true;
    };
    if rules.is_empty() {
        return true;
    }
    let mut allowed = false;
    for rule in rules {
        let matches = match &rule.os {
            None => true,
            Some(os) => {
                let os_ok = os.name.as_deref().is_none_or(|n| n == os_name);
                let arch_ok = os.arch.as_deref().is_none_or(|a| {
                    a == arch
                        || (a == "x64" && arch == "x86_64")
                        || (a == "arm64" && arch == "aarch64")
                });
                os_ok && arch_ok
            }
        };
        if matches {
            allowed = rule.action == "allow";
        }
    }
    allowed
}

/// Filters Mojang libraries matching target OS and arch rules.
pub fn resolve_libraries<'a>(
    meta: &'a MojangVersionMeta,
    os_name: &str,
    arch: &str,
) -> Vec<&'a MojangLibrary> {
    meta.libraries
        .iter()
        .filter(|lib| rule_allows(lib.rules.as_deref(), os_name, arch))
        .collect()
}

pub fn parse_java_major(version_output: &str) -> Option<u32> {
    // Handles: `java version "25.0.2"`, `openjdk version "21.0.5"`, `java version "1.8.0_401"`.
    let start = version_output.find('"')? + 1;
    let rest = &version_output[start..];
    let end = rest.find('"')?;
    let ver = &rest[..end];
    let mut parts = ver.split('.');
    let first = parts.next()?.parse::<u32>().ok()?;
    if first == 1 {
        parts.next()?.parse::<u32>().ok()
    } else {
        Some(first)
    }
}

#[derive(Clone, Debug)]
pub struct DiscoveredJava {
    pub info: DetectedRuntime,
    pub executable: PathBuf,
}

/// Returns the sibling `javaw.exe` on Windows when `exe` is `java.exe` and `javaw.exe` exists,
/// avoiding console window allocation for GUI launches.
pub fn preferred_windowless_java(exe: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        if exe
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("java.exe"))
        {
            let javaw = exe.with_file_name("javaw.exe");
            if javaw.is_file() {
                return javaw;
            }
        }
    }
    exe.to_path_buf()
}

fn normalize_candidate_key(path: &Path) -> PathBuf {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    #[cfg(windows)]
    {
        PathBuf::from(resolved.to_string_lossy().to_ascii_lowercase())
    }
    #[cfg(not(windows))]
    {
        resolved
    }
}

fn parse_release_version_major(ver: &str) -> Option<u32> {
    let mut parts = ver.trim().split('.');
    let first = parts.next()?.parse::<u32>().ok()?;
    if first == 1 {
        parts.next()?.parse::<u32>().ok()
    } else {
        Some(first)
    }
}

fn parse_release_value<'a>(content: &'a str, key: &str) -> Option<&'a str> {
    let prefix = format!("{key}=");
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(&prefix) {
            return Some(rest.trim().trim_matches('"'));
        }
    }
    None
}

fn detect_vendor_label(text: &str) -> &'static str {
    let lower = text.to_ascii_lowercase();
    if lower.contains("temurin") || lower.contains("adoptium") {
        "Eclipse Temurin"
    } else if lower.contains("openjdk") {
        "OpenJDK"
    } else if lower.contains("hotspot") || lower.contains("oracle") {
        "Oracle HotSpot"
    } else {
        "Java"
    }
}

/// Reads `<java_home>/release` without spawning `java.exe`, eliminating even hidden
/// `conhost.exe` creation during launcher startup on Windows.
pub fn parse_java_release_file(exe: &Path, managed: bool) -> Option<DiscoveredJava> {
    let java_home = exe.parent()?.parent()?;
    let release_path = java_home.join("release");
    let meta = std::fs::metadata(&release_path).ok()?;
    if !meta.is_file() || meta.len() > 16 * 1024 {
        return None;
    }
    let content = std::fs::read_to_string(&release_path).ok()?;
    let ver = parse_release_value(&content, "JAVA_VERSION")?;
    let major = parse_release_version_major(ver)?;
    let vendor_src = parse_release_value(&content, "IMPLEMENTOR")
        .unwrap_or_else(|| parse_release_value(&content, "IMPLEMENTOR_VERSION").unwrap_or(""));
    let vendor = detect_vendor_label(vendor_src);
    Some(DiscoveredJava {
        info: DetectedRuntime {
            id: format!(
                "java-{major}-{}",
                if managed { "managed" } else { "system" }
            ),
            major_version: major,
            vendor: vendor.to_string(),
            managed,
        },
        executable: exe.to_path_buf(),
    })
}

pub fn probe_java_executable(exe: &Path, managed: bool) -> Option<DiscoveredJava> {
    if !exe.exists() {
        return None;
    }
    // Fast zero-process path: parse `<java_home>/release` first (present on JDK/JRE 8–25+).
    if let Some(info) = parse_java_release_file(exe, managed) {
        return Some(info);
    }
    let mut cmd = Command::new(exe);
    cmd.arg("-version").stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().ok()?;
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    let major = parse_java_major(&combined)?;
    let vendor = detect_vendor_label(&combined);
    Some(DiscoveredJava {
        info: DetectedRuntime {
            id: format!(
                "java-{major}-{}",
                if managed { "managed" } else { "system" }
            ),
            major_version: major,
            vendor: vendor.to_string(),
            managed,
        },
        executable: exe.to_path_buf(),
    })
}

/// Discovers installed Java runtimes without modifying the system.
pub fn discover_java_runtimes(managed_runtimes_dir: Option<&Path>) -> Vec<DiscoveredJava> {
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let java_bin = if cfg!(windows) { "java.exe" } else { "java" };

    let mut try_probe = |candidate: PathBuf, managed: bool| {
        if !candidate.exists() {
            return;
        }
        let key = normalize_candidate_key(&candidate);
        if !seen.insert(key) {
            return;
        }
        if let Some(j) = probe_java_executable(&candidate, managed) {
            found.push(j);
        }
    };

    if let Some(dir) = managed_runtimes_dir {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for e in entries.flatten() {
                try_probe(e.path().join("bin").join(java_bin), true);
            }
        }
    }

    if let Ok(java_home) = std::env::var("JAVA_HOME") {
        try_probe(PathBuf::from(java_home).join("bin").join(java_bin), false);
    }

    #[cfg(windows)]
    {
        for root in [
            r"C:\Program Files\Java",
            r"C:\Program Files\Eclipse Adoptium",
        ] {
            if let Ok(entries) = std::fs::read_dir(root) {
                for e in entries.flatten() {
                    try_probe(e.path().join("bin").join(java_bin), false);
                }
            }
        }
    }

    found.sort_by_key(|a| std::cmp::Reverse(a.info.major_version));
    found
}

/// Safe JVM arguments per preset (allowlist only, no arbitrary user shell strings).
pub fn jvm_preset_args(preset: &str, ram_mib: u32) -> LauncherResult<Vec<String>> {
    validate_jvm_preset(preset)?;
    let clamped = ram_mib.clamp(1024, 32768);
    let min_mib = if preset == "high-throughput" {
        (clamped / 2).max(512)
    } else {
        (clamped / 2).clamp(512, 2048)
    };
    let mut args = vec![format!("-Xms{min_mib}M"), format!("-Xmx{clamped}M")];
    match preset {
        "safe" => {
            args.push("-XX:+UseG1GC".into());
        }
        "balanced" => {
            args.extend([
                "-XX:+UseG1GC".into(),
                "-XX:+UnlockExperimentalVMOptions".into(),
                "-XX:+ParallelRefProcEnabled".into(),
                "-XX:+DisableExplicitGC".into(),
                "-XX:+PerfDisableSharedMem".into(),
                "-XX:G1NewSizePercent=20".into(),
                "-XX:G1ReservePercent=20".into(),
                "-XX:MaxGCPauseMillis=50".into(),
                "-XX:G1HeapRegionSize=32M".into(),
                "-XX:G1MixedGCCountTarget=4".into(),
                "-XX:InitiatingHeapOccupancyPercent=15".into(),
                "-XX:G1MixedGCLiveThresholdPercent=90".into(),
                "-XX:G1RSetUpdatingPauseTimePercent=5".into(),
                "-XX:SurvivorRatio=32".into(),
                "-XX:MaxTenuringThreshold=1".into(),
            ]);
        }
        "low-memory" => {
            args.extend([
                "-XX:+UseG1GC".into(),
                "-XX:+UseStringDeduplication".into(),
                "-XX:MaxGCPauseMillis=35".into(),
                "-XX:+DisableExplicitGC".into(),
            ]);
        }
        "high-throughput" => {
            args.extend([
                "-XX:+UseG1GC".into(),
                "-XX:+UnlockExperimentalVMOptions".into(),
                "-XX:+AlwaysPreTouch".into(),
                "-XX:+ParallelRefProcEnabled".into(),
                "-XX:+DisableExplicitGC".into(),
                "-XX:+PerfDisableSharedMem".into(),
                "-XX:G1NewSizePercent=30".into(),
                "-XX:G1ReservePercent=20".into(),
                "-XX:MaxGCPauseMillis=50".into(),
                "-XX:G1HeapRegionSize=32M".into(),
                "-XX:G1MixedGCCountTarget=4".into(),
                "-XX:InitiatingHeapOccupancyPercent=15".into(),
                "-XX:G1MixedGCLiveThresholdPercent=90".into(),
                "-XX:G1RSetUpdatingPauseTimePercent=5".into(),
                "-XX:SurvivorRatio=32".into(),
                "-XX:MaxTenuringThreshold=1".into(),
            ]);
        }
        _ => {}
    }
    Ok(args)
}

#[derive(Clone, Debug)]
pub struct LaunchSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub working_dir: PathBuf,
    pub required_java_major: u32,
    pub flavor: ClassicFlavor,
}

#[allow(clippy::too_many_arguments)]
pub fn build_classic_launch_spec(
    java_exe: PathBuf,
    meta: &MojangVersionMeta,
    game_dir: PathBuf,
    assets_dir: PathBuf,
    natives_dir: Option<&Path>,
    main_class_override: Option<&str>,
    classpath: &str,
    player_name: &str,
    player_uuid: Uuid,
    access_token: &str,
    ram_mib: u32,
    jvm_preset: &str,
    flavor: ClassicFlavor,
    server_host: Option<&str>,
    server_port: Option<u16>,
) -> LauncherResult<LaunchSpec> {
    if player_name.contains('\0') || player_name.contains('\n') || player_name.contains('\r') {
        return Err(LauncherError::new(
            ErrorCode::AuthDenied,
            "error.unsafe_launch_arg",
            false,
        ));
    }
    let mut args = jvm_preset_args(jvm_preset, ram_mib)?;
    if let Some(nat) = natives_dir {
        args.push(format!("-Djava.library.path={}", nat.to_string_lossy()));
    }
    args.push("-Dminecraft.launcher.brand=IS7MC-Client".into());
    args.push(format!(
        "-Dminecraft.launcher.version={}",
        env!("CARGO_PKG_VERSION")
    ));
    let effective_main = main_class_override.unwrap_or(&meta.main_class);
    args.extend([
        "-cp".into(),
        classpath.to_string(),
        effective_main.to_string(),
        "--username".into(),
        player_name.to_string(),
        "--version".into(),
        meta.id.clone(),
        "--gameDir".into(),
        game_dir.to_string_lossy().to_string(),
        "--assetsDir".into(),
        assets_dir.to_string_lossy().to_string(),
        "--assetIndex".into(),
        meta.asset_index.id.clone(),
        "--uuid".into(),
        player_uuid.simple().to_string(),
        "--accessToken".into(),
        access_token.to_string(),
        "--userType".into(),
        if access_token == "0" { "legacy" } else { "msa" }.into(),
    ]);
    if let Some(host) = server_host {
        let port = server_port.unwrap_or(25565);
        args.extend(["--quickPlayMultiplayer".into(), format!("{host}:{port}")]);
    }
    Ok(LaunchSpec {
        program: java_exe,
        args,
        working_dir: game_dir,
        required_java_major: meta.java_version.major_version,
        flavor,
    })
}

/// Detects an existing user-owned official `.minecraft` directory without modifying it.
pub fn discover_official_minecraft_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            let p = PathBuf::from(appdata).join(".minecraft");
            if p.exists() {
                return Some(p);
            }
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(home) = std::env::var_os("HOME") {
            let p = PathBuf::from(home).join(".minecraft");
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

/// Lists exact official version IDs already installed inside a user-owned `.minecraft/versions/`.
pub fn list_official_installed_versions(mc_dir: &Path) -> Vec<String> {
    let mut versions = Vec::new();
    let Ok(entries) = std::fs::read_dir(mc_dir.join("versions")) else {
        return versions;
    };
    for e in entries.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        if p.join(format!("{name}.json")).exists() && p.join(format!("{name}.jar")).exists() {
            versions.push(name);
        }
    }
    versions.sort();
    versions
}

/// Checks whether the required Java major version matches the exact Mojang metadata requirement.
pub fn select_java_runtime(
    runtimes: &[DiscoveredJava],
    required_major: u32,
) -> Option<&DiscoveredJava> {
    // Prefer exact match, preferring managed runtime first.
    runtimes
        .iter()
        .find(|r| r.info.major_version == required_major && r.info.managed)
        .or_else(|| {
            runtimes
                .iter()
                .find(|r| r.info.major_version == required_major)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_java_versions_correctly() {
        assert_eq!(
            parse_java_major("java version \"25.0.2\" 2026-01-20 LTS"),
            Some(25)
        );
        assert_eq!(
            parse_java_major("openjdk version \"21.0.5\" 2024-10-15"),
            Some(21)
        );
        assert_eq!(parse_java_major("java version \"1.8.0_401\""), Some(8));
    }

    #[test]
    fn rule_filtering_works_for_windows_x64() {
        let raw = r#"{
            "id": "1.21.11",
            "mainClass": "net.minecraft.client.main.Main",
            "assetIndex": {"id": "29", "sha1": "abc", "size": 100, "url": "https://piston-meta.mojang.com/x"},
            "javaVersion": {"component": "java-runtime-delta", "majorVersion": 21},
            "libraries": [
                {"name": "win:lib:1", "rules": [{"action": "allow", "os": {"name": "windows"}}]},
                {"name": "linux:lib:1", "rules": [{"action": "allow", "os": {"name": "linux"}}]},
                {"name": "common:lib:1"}
            ]
        }"#;
        let meta: MojangVersionMeta = serde_json::from_str(raw).unwrap();
        let libs = resolve_libraries(&meta, "windows", "x86_64");
        let names: Vec<&str> = libs.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, vec!["win:lib:1", "common:lib:1"]);
        assert_eq!(meta.java_version.major_version, 21);
    }

    #[test]
    fn launch_spec_uses_argv_array_and_rejects_bad_preset() {
        let raw = r#"{
            "id": "26.4.1",
            "mainClass": "net.minecraft.client.main.Main",
            "assetIndex": {"id": "36", "sha1": "abc", "size": 100, "url": "https://piston-meta.mojang.com/x"},
            "javaVersion": {"component": "java-runtime-epsilon", "majorVersion": 25},
            "libraries": []
        }"#;
        let meta: MojangVersionMeta = serde_json::from_str(raw).unwrap();
        let spec = build_classic_launch_spec(
            PathBuf::from("java.exe"),
            &meta,
            PathBuf::from("D:/game"),
            PathBuf::from("D:/assets"),
            Some(Path::new("D:/natives")),
            None,
            "a.jar;b.jar",
            "PlayerOne",
            Uuid::new_v4(),
            "0",
            4096,
            "balanced",
            ClassicFlavor::Vanilla,
            Some("is7mc.net"),
            Some(25565),
        )
        .unwrap();
        assert_eq!(spec.required_java_major, 25);
        assert!(spec.args.contains(&"-Xmx4096M".to_string()));
        assert!(spec.args.contains(&"is7mc.net:25565".to_string()));

        assert!(jvm_preset_args("-javaagent:bad.jar", 4096).is_err());

        let safe = jvm_preset_args("safe", 4096).unwrap();
        assert!(safe.contains(&"-XX:+UseG1GC".to_string()));
        assert!(!safe.iter().any(|a| a.contains("AlwaysPreTouch")));

        let bal = jvm_preset_args("balanced", 4096).unwrap();
        assert!(bal.contains(&"-XX:G1HeapRegionSize=32M".to_string()));
        assert!(bal.contains(&"-XX:+ParallelRefProcEnabled".to_string()));
        assert!(bal.contains(&"-XX:+DisableExplicitGC".to_string()));

        let low = jvm_preset_args("low-memory", 2048).unwrap();
        assert!(low.contains(&"-XX:+UseStringDeduplication".to_string()));

        let high = jvm_preset_args("high-throughput", 6144).unwrap();
        assert!(high.contains(&"-XX:+AlwaysPreTouch".to_string()));
        assert!(high.contains(&"-XX:MaxGCPauseMillis=50".to_string()));
        assert!(!high.contains(&"-XX:MaxGCPauseMillis=200".to_string()));
    }

    #[test]
    fn preferred_windowless_java_uses_javaw_when_available() {
        let dir = tempfile::tempdir().unwrap();
        let java_exe = dir.path().join("java.exe");
        std::fs::write(&java_exe, b"").unwrap();
        // Without sibling javaw.exe, returns original java.exe.
        assert_eq!(preferred_windowless_java(&java_exe), java_exe);

        let javaw_exe = dir.path().join("javaw.exe");
        std::fs::write(&javaw_exe, b"").unwrap();
        #[cfg(windows)]
        assert_eq!(preferred_windowless_java(&java_exe), javaw_exe);
        #[cfg(not(windows))]
        assert_eq!(preferred_windowless_java(&java_exe), java_exe);
    }

    #[test]
    fn parses_jdk_release_file_without_spawning_java() {
        let dir = tempfile::tempdir().unwrap();
        let bin_dir = dir.path().join("bin");
        std::fs::create_dir_all(&bin_dir).unwrap();
        let fake_java = bin_dir.join("java.exe");
        std::fs::write(&fake_java, b"").unwrap();

        std::fs::write(
            dir.path().join("release"),
            "IMPLEMENTOR=\"Oracle Corporation\"\nJAVA_VERSION=\"21\"\n",
        )
        .unwrap();
        let j21 = probe_java_executable(&fake_java, false).unwrap();
        assert_eq!(j21.info.major_version, 21);
        assert_eq!(j21.info.vendor, "Oracle HotSpot");

        std::fs::write(
            dir.path().join("release"),
            "IMPLEMENTOR=\"Eclipse Adoptium\"\nJAVA_VERSION=\"25.0.2\"\n",
        )
        .unwrap();
        let j25 = probe_java_executable(&fake_java, true).unwrap();
        assert_eq!(j25.info.major_version, 25);
        assert_eq!(j25.info.vendor, "Eclipse Temurin");
        assert!(j25.info.managed);

        std::fs::write(dir.path().join("release"), "JAVA_VERSION=\"1.8.0_401\"\n").unwrap();
        let j8 = probe_java_executable(&fake_java, false).unwrap();
        assert_eq!(j8.info.major_version, 8);
    }

    #[test]
    fn detects_local_java_runtimes_if_installed() {
        let detected = discover_java_runtimes(None);
        // Does not fail on CI without Java; prints detected runtimes on this machine.
        for j in &detected {
            assert!(j.info.major_version >= 8);
        }
    }
}
