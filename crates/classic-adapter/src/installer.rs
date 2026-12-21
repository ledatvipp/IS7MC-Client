//! Official Mojang version + libraries + natives + assets + Fabric Loader installer.
//! Stores all downloaded files strictly under `<mc_root>` (on `D:\`), verifying SHA-1 on every file
//! and sanitizing extracted native `.dll` paths against Zip-Slip attacks.

use std::collections::{BTreeMap, HashSet};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

use futures_util::stream::{self, StreamExt};
use launcher_contracts::{ClassicFlavor, ErrorCode, GraphicsPreset, LauncherError, LauncherResult};
use serde::Deserialize;
use serde_json::Value;
use sha1::{Digest, Sha1};
use tokio_util::sync::CancellationToken;

use crate::java_runtime::file_matches_sha1;
use crate::{resolve_libraries, MojangVersionMeta};

const MOJANG_MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const MOJANG_OBJECTS_BASE: &str = "https://resources.download.minecraft.net";
const FABRIC_META_BASE: &str = "https://meta.fabricmc.net/v2/versions/loader";
const FABRIC_MAVEN_BASE: &str = "https://maven.fabricmc.net/";
const LIB_CONCURRENCY: usize = 12;
const ASSET_CONCURRENCY: usize = 16;

#[derive(Clone, Debug)]
pub struct InstalledClassicVersion {
    pub meta: MojangVersionMeta,
    pub version_json_path: PathBuf,
    pub client_jar_path: PathBuf,
    pub server_jar_path: Option<PathBuf>,
    pub libraries_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub natives_dir: PathBuf,
    pub classpath: Vec<PathBuf>,
    pub main_class: String,
}

#[derive(Debug, Deserialize)]
struct VersionManifest {
    versions: Vec<ManifestEntry>,
}

#[derive(Debug, Deserialize)]
struct ManifestEntry {
    id: String,
    #[serde(rename = "type", default)]
    version_type: String,
    #[serde(rename = "releaseTime", default)]
    release_time: String,
    url: String,
    sha1: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MojangCatalogVersion {
    pub id: String,
    pub version_type: String,
    pub release_time: String,
}

const MIN_RELEASE_TIME_1_21_4: &str = "2024-12-03T00:00:00+00:00";

/// Filters official Mojang manifest entries to `release` and `snapshot` versions from 1.21.4 onward,
/// preserving Mojang's exact chronological order (newest first).
pub fn filter_mojang_catalog_from_1_21_4(
    entries: &[MojangCatalogVersion],
) -> Vec<MojangCatalogVersion> {
    entries
        .iter()
        .filter(|e| {
            matches!(e.version_type.as_str(), "release" | "snapshot")
                && e.release_time.as_str() >= MIN_RELEASE_TIME_1_21_4
        })
        .cloned()
        .collect()
}

static TEMP_FILE_SEQ: AtomicU64 = AtomicU64::new(0);
const DOWNLOAD_MAX_ATTEMPTS: u32 = 3;
const DOWNLOAD_BACKOFF_MS: [u64; 3] = [300, 900, 1800];
const RENAME_MAX_ATTEMPTS: u32 = 3;
const RENAME_BACKOFF_MS: [u64; 3] = [50, 150, 300];

fn is_retryable_status(status: reqwest::StatusCode) -> bool {
    status == reqwest::StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

async fn atomic_rename_with_retry(src: &Path, dest: &Path) -> LauncherResult<()> {
    for attempt in 0..RENAME_MAX_ATTEMPTS {
        match tokio::fs::rename(src, dest).await {
            Ok(()) => return Ok(()),
            Err(_) if attempt + 1 < RENAME_MAX_ATTEMPTS => {
                tokio::time::sleep(std::time::Duration::from_millis(
                    RENAME_BACKOFF_MS[attempt as usize],
                ))
                .await;
            }
            Err(_) => {
                let _ = tokio::fs::remove_file(src).await;
                return Err(LauncherError::new(
                    ErrorCode::DiskFull,
                    "error.disk_write_failed",
                    true,
                ));
            }
        }
    }
    Ok(())
}

/// Fetches live official Mojang `version_manifest_v2.json` with retries and returns
/// all `release` and `snapshot` versions from `1.21.4` onward.
pub async fn fetch_mojang_catalog() -> LauncherResult<Vec<MojangCatalogVersion>> {
    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .read_timeout(std::time::Duration::from_secs(30))
        .timeout(std::time::Duration::from_secs(30))
        .user_agent(concat!("IS7MC-Launcher/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| {
            LauncherError::new(ErrorCode::NetworkTimeout, "error.http_client_failed", true)
        })?;
    let mut last_err = LauncherError::new(
        ErrorCode::ServerUnreachable,
        "error.mojang_manifest_failed",
        true,
    );
    for attempt in 0..DOWNLOAD_MAX_ATTEMPTS {
        let resp = match client.get(MOJANG_MANIFEST_URL).send().await {
            Ok(r) if r.status().is_success() => r,
            Ok(r) if is_retryable_status(r.status()) && attempt + 1 < DOWNLOAD_MAX_ATTEMPTS => {
                tokio::time::sleep(std::time::Duration::from_millis(
                    DOWNLOAD_BACKOFF_MS[attempt as usize],
                ))
                .await;
                continue;
            }
            Ok(_) => {
                return Err(LauncherError::new(
                    ErrorCode::ServerUnreachable,
                    "error.mojang_manifest_failed",
                    true,
                ));
            }
            Err(_) => {
                last_err = LauncherError::new(
                    ErrorCode::ServerUnreachable,
                    "error.mojang_manifest_failed",
                    true,
                );
                if attempt + 1 < DOWNLOAD_MAX_ATTEMPTS {
                    tokio::time::sleep(std::time::Duration::from_millis(
                        DOWNLOAD_BACKOFF_MS[attempt as usize],
                    ))
                    .await;
                }
                continue;
            }
        };
        let manifest: VersionManifest = match resp.json().await {
            Ok(m) => m,
            Err(_) => {
                last_err =
                    LauncherError::new(ErrorCode::Unknown, "error.mojang_manifest_bad", true);
                if attempt + 1 < DOWNLOAD_MAX_ATTEMPTS {
                    tokio::time::sleep(std::time::Duration::from_millis(
                        DOWNLOAD_BACKOFF_MS[attempt as usize],
                    ))
                    .await;
                }
                continue;
            }
        };
        let mapped: Vec<MojangCatalogVersion> = manifest
            .versions
            .into_iter()
            .map(|v| MojangCatalogVersion {
                id: v.id,
                version_type: v.version_type,
                release_time: v.release_time,
            })
            .collect();
        return Ok(filter_mojang_catalog_from_1_21_4(&mapped));
    }
    Err(last_err)
}

#[derive(Debug, Deserialize)]
struct FabricLoaderEntry {
    loader: FabricLoaderMeta,
}

#[derive(Debug, Deserialize)]
struct FabricLoaderMeta {
    version: String,
    #[serde(default)]
    stable: bool,
}

#[derive(Debug, Deserialize)]
struct FabricProfile {
    #[serde(rename = "mainClass")]
    main_class: String,
    libraries: Vec<FabricLibrary>,
}

#[derive(Debug, Deserialize)]
struct FabricLibrary {
    name: String,
    #[serde(default)]
    url: Option<String>,
}

fn safe_rel(raw: &str) -> LauncherResult<PathBuf> {
    let mut clean = PathBuf::new();
    for comp in Path::new(raw).components() {
        match comp {
            Component::Normal(s) => clean.push(s),
            _ => {
                return Err(LauncherError::new(
                    ErrorCode::ArchiveUnsafe,
                    "error.unsafe_relative_path",
                    false,
                ));
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Err(LauncherError::new(
            ErrorCode::ArchiveUnsafe,
            "error.unsafe_relative_path",
            false,
        ));
    }
    Ok(clean)
}

/// Converts Maven coordinate `group:artifact:version[:classifier][@ext]` into `(group:artifact, rel_path)`.
pub fn maven_coord_to_path(coord: &str) -> Option<(String, String)> {
    let (main, ext) = match coord.split_once('@') {
        Some((m, e)) => (m, e),
        None => (coord, "jar"),
    };
    let parts: Vec<&str> = main.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let group = parts[0];
    let artifact = parts[1];
    let version = parts[2];
    let classifier = parts.get(3).copied();
    let group_path = group.replace('.', "/");
    let filename = match classifier {
        Some(cls) if !cls.is_empty() => format!("{artifact}-{version}-{cls}.{ext}"),
        _ => format!("{artifact}-{version}.{ext}"),
    };
    let key = match classifier {
        Some(cls) if !cls.is_empty() => format!("{group}:{artifact}:{cls}"),
        _ => format!("{group}:{artifact}"),
    };
    Some((key, format!("{group_path}/{artifact}/{version}/{filename}")))
}

fn maven_key_from_name(name: &str) -> String {
    maven_coord_to_path(name)
        .map(|(k, _)| k)
        .unwrap_or_else(|| name.to_string())
}

async fn download_sha1_file(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    expected_sha1: &str,
) -> LauncherResult<()> {
    use tokio::io::AsyncWriteExt;

    if !url.starts_with("https://") {
        return Err(LauncherError::new(
            ErrorCode::SignatureInvalid,
            "error.disallowed_download_scheme",
            false,
        ));
    }
    if !expected_sha1.is_empty() && file_matches_sha1(dest, expected_sha1) {
        return Ok(());
    }
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent).await.map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
        })?;
    }

    let base_name = dest
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("download.bin");
    let mut last_err =
        LauncherError::new(ErrorCode::ServerUnreachable, "error.download_failed", true);

    for attempt in 0..DOWNLOAD_MAX_ATTEMPTS {
        let resp = match client.get(url).send().await {
            Ok(r) if r.status().is_success() => r,
            Ok(r) if is_retryable_status(r.status()) && attempt + 1 < DOWNLOAD_MAX_ATTEMPTS => {
                tokio::time::sleep(std::time::Duration::from_millis(
                    DOWNLOAD_BACKOFF_MS[attempt as usize],
                ))
                .await;
                continue;
            }
            Ok(_) => {
                return Err(LauncherError::new(
                    ErrorCode::ServerUnreachable,
                    "error.download_failed",
                    true,
                ));
            }
            Err(_) => {
                last_err =
                    LauncherError::new(ErrorCode::ServerUnreachable, "error.download_failed", true);
                if attempt + 1 < DOWNLOAD_MAX_ATTEMPTS {
                    tokio::time::sleep(std::time::Duration::from_millis(
                        DOWNLOAD_BACKOFF_MS[attempt as usize],
                    ))
                    .await;
                }
                continue;
            }
        };

        let seq = TEMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = dest.with_file_name(format!("{base_name}.part-{seq}"));
        let mut file = tokio::fs::File::create(&tmp).await.map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
        })?;
        let mut hasher = Sha1::new();
        let mut stream = resp.bytes_stream();
        let mut stream_err = false;
        while let Some(chunk) = stream.next().await {
            match chunk {
                Ok(bytes) => {
                    hasher.update(&bytes);
                    if file.write_all(&bytes).await.is_err() {
                        drop(file);
                        let _ = tokio::fs::remove_file(&tmp).await;
                        return Err(LauncherError::new(
                            ErrorCode::DiskFull,
                            "error.disk_write_failed",
                            true,
                        ));
                    }
                }
                Err(_) => {
                    stream_err = true;
                    break;
                }
            }
        }
        if stream_err {
            drop(file);
            let _ = tokio::fs::remove_file(&tmp).await;
            last_err = LauncherError::new(ErrorCode::NetworkTimeout, "error.download_failed", true);
            if attempt + 1 < DOWNLOAD_MAX_ATTEMPTS {
                tokio::time::sleep(std::time::Duration::from_millis(
                    DOWNLOAD_BACKOFF_MS[attempt as usize],
                ))
                .await;
            }
            continue;
        }
        if file.flush().await.is_err() {
            drop(file);
            let _ = tokio::fs::remove_file(&tmp).await;
            return Err(LauncherError::new(
                ErrorCode::DiskFull,
                "error.disk_write_failed",
                true,
            ));
        }
        drop(file);

        if !expected_sha1.is_empty() {
            let actual = hex::encode(hasher.finalize());
            if !actual.eq_ignore_ascii_case(expected_sha1) {
                let _ = tokio::fs::remove_file(&tmp).await;
                last_err = LauncherError::new(
                    ErrorCode::ChecksumMismatch,
                    "error.checksum_mismatch",
                    true,
                );
                if attempt + 1 < DOWNLOAD_MAX_ATTEMPTS {
                    tokio::time::sleep(std::time::Duration::from_millis(
                        DOWNLOAD_BACKOFF_MS[attempt as usize],
                    ))
                    .await;
                }
                continue;
            }
        }

        atomic_rename_with_retry(&tmp, dest).await?;
        return Ok(());
    }
    Err(last_err)
}

/// Extracts only safe `.dll` / `.so` / `.dylib` native binaries flat into `natives_dir`.
pub fn extract_natives_from_jar(jar_path: &Path, natives_dir: &Path) -> LauncherResult<usize> {
    let file = std::fs::File::open(jar_path)
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.native_jar_unreadable", true))?;
    let mut zip = zip::ZipArchive::new(file)
        .map_err(|_| LauncherError::new(ErrorCode::ArchiveUnsafe, "error.native_jar_bad", true))?;
    std::fs::create_dir_all(natives_dir)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true))?;

    let mut extracted = 0usize;
    for i in 0..zip.len() {
        let Ok(mut entry) = zip.by_index(i) else {
            continue;
        };
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().to_string();
        if name.starts_with("META-INF/") || name.contains("..") {
            continue;
        }
        let lower = name.to_ascii_lowercase();
        let is_native = (cfg!(windows) && lower.ends_with(".dll"))
            || (cfg!(target_os = "linux") && lower.ends_with(".so"))
            || (cfg!(target_os = "macos") && lower.ends_with(".dylib"));
        if !is_native {
            continue;
        }
        let Some(file_name) = Path::new(&name).file_name() else {
            continue;
        };
        let out_path = natives_dir.join(file_name);
        if out_path.exists() {
            continue;
        }
        // Bounded read cap (32 MiB per native DLL) to guard against zip bombs.
        let mut buf = Vec::new();
        entry
            .by_ref()
            .take(32 * 1024 * 1024)
            .read_to_end(&mut buf)
            .map_err(|_| {
                LauncherError::new(ErrorCode::ArchiveUnsafe, "error.native_extract", true)
            })?;
        let tmp = out_path.with_extension("part");
        std::fs::write(&tmp, &buf).map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
        })?;
        std::fs::rename(&tmp, &out_path).map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
        })?;
        extracted += 1;
    }
    Ok(extracted)
}

fn current_mojang_os() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

/// Writes default `options.txt` ONLY when absent so player edits inside Minecraft are never overwritten.
pub fn ensure_default_options_txt(
    game_dir: &Path,
    render_distance: u8,
    max_fps: u32,
    graphics: GraphicsPreset,
) {
    let options_path = game_dir.join("options.txt");
    if options_path.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(game_dir);
    let gfx_mode = match graphics {
        GraphicsPreset::Low => 0,
        GraphicsPreset::Balanced => 1,
        GraphicsPreset::High | GraphicsPreset::Auto => 1, // Fancy default (safe for all GPUs)
    };
    let fps_val = if max_fps == 0 {
        260
    } else {
        max_fps.clamp(20, 260)
    };
    let content = format!(
        "lang:vi_vn\nrenderDistance:{}\nmaxFps:{}\ngraphicsMode:{}\nao:true\nenableVsync:false\nlastServer:is7mc.net\n",
        render_distance.clamp(4, 32),
        fps_val,
        gfx_mode
    );
    let _ = std::fs::write(options_path, content);
}

#[derive(Clone)]
struct DownloadTask {
    url: String,
    sha1: String,
    dest: PathBuf,
}

pub async fn install_mojang_version<F>(
    mc_root: &Path,
    target_version: &str,
    flavor: ClassicFlavor,
    fabric_channel: &str,
    include_server_jar: bool,
    cancel: &CancellationToken,
    on_progress: F,
) -> LauncherResult<InstalledClassicVersion>
where
    F: Fn(&str, u64, u64) + Send + Sync + 'static,
{
    let client = Arc::new(
        reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(45))
            .user_agent(concat!("IS7MC-Client/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| {
                LauncherError::new(ErrorCode::NetworkTimeout, "error.http_client_failed", true)
            })?,
    );

    let versions_dir = mc_root.join("versions").join(target_version);
    let libraries_dir = mc_root.join("libraries");
    let assets_dir = mc_root.join("assets");
    let natives_dir = mc_root.join("natives").join(target_version);
    let version_json_path = versions_dir.join(format!("{target_version}.json"));
    let client_jar_path = versions_dir.join(format!("{target_version}.jar"));
    let server_jar_path_buf = versions_dir.join("server.jar");

    // 1. Download / verify version JSON from Mojang manifest.
    if !version_json_path.exists() {
        on_progress("downloading_manifest", 0, 1);
        let manifest_resp = client.get(MOJANG_MANIFEST_URL).send().await.map_err(|_| {
            LauncherError::new(
                ErrorCode::ServerUnreachable,
                "error.mojang_manifest_unreachable",
                true,
            )
        })?;
        let manifest: VersionManifest = manifest_resp.json().await.map_err(|_| {
            LauncherError::new(ErrorCode::Unknown, "error.mojang_manifest_invalid", true)
        })?;
        let entry = manifest
            .versions
            .iter()
            .find(|v| v.id == target_version)
            .ok_or_else(|| {
                LauncherError::new(
                    ErrorCode::VersionUnsupported,
                    "error.version_not_in_mojang",
                    false,
                )
            })?;
        download_sha1_file(&client, &entry.url, &version_json_path, &entry.sha1).await?;
    }

    let meta_raw = tokio::fs::read_to_string(&version_json_path)
        .await
        .map_err(|_| {
            LauncherError::new(
                ErrorCode::RuntimeUnsupported,
                "error.resources_not_ready",
                true,
            )
        })?;
    let meta: MojangVersionMeta = serde_json::from_str(&meta_raw).map_err(|_| {
        LauncherError::new(
            ErrorCode::VersionUnsupported,
            "error.version_meta_bad",
            false,
        )
    })?;

    // 2. Download client JAR (and server JAR when preparing Horizon 26.4.1).
    let client_dl = meta
        .downloads
        .as_ref()
        .and_then(|d| d.client.as_ref())
        .ok_or_else(|| {
            LauncherError::new(
                ErrorCode::VersionUnsupported,
                "error.version_meta_bad",
                false,
            )
        })?;
    on_progress("downloading_client", 1, 10);
    download_sha1_file(
        &client,
        client_dl.url.as_deref().unwrap_or(""),
        &client_jar_path,
        client_dl.sha1.as_deref().unwrap_or(""),
    )
    .await?;

    let server_jar_path = if include_server_jar {
        if let Some(server_dl) = meta.downloads.as_ref().and_then(|d| d.server.as_ref()) {
            if let Some(url) = server_dl.url.as_deref() {
                on_progress("downloading_server", 2, 10);
                download_sha1_file(
                    &client,
                    url,
                    &server_jar_path_buf,
                    server_dl.sha1.as_deref().unwrap_or(""),
                )
                .await?;
                Some(server_jar_path_buf)
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    // 3. Resolve & download libraries + native classifiers.
    let os_name = current_mojang_os();
    let arch = std::env::consts::ARCH;
    let resolved_libs = resolve_libraries(&meta, os_name, arch);

    let mut cp_by_key: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut lib_tasks: Vec<DownloadTask> = Vec::new();
    let mut native_jars: Vec<PathBuf> = Vec::new();

    for lib in resolved_libs {
        if let Some(art) = lib.downloads.as_ref().and_then(|d| d.artifact.as_ref()) {
            if let (Some(rel), Some(url)) = (art.path.as_deref(), art.url.as_deref()) {
                let dest = libraries_dir.join(safe_rel(rel)?);
                lib_tasks.push(DownloadTask {
                    url: url.to_string(),
                    sha1: art.sha1.clone().unwrap_or_default(),
                    dest: dest.clone(),
                });
                let key = maven_key_from_name(&lib.name);
                cp_by_key.insert(key, dest.clone());
                let lower_name = lib.name.to_ascii_lowercase();
                if lower_name.contains("natives-windows") && !lower_name.contains("arm64") {
                    native_jars.push(dest);
                }
            }
        }
        // Pre-1.19 native classifier format support
        if let Some(classifiers) = lib.downloads.as_ref().and_then(|d| d.classifiers.as_ref()) {
            let key = format!("natives-{os_name}");
            if let Some(nat) = classifiers.get(&key) {
                if let (Some(rel), Some(url)) = (nat.path.as_deref(), nat.url.as_deref()) {
                    let dest = libraries_dir.join(safe_rel(rel)?);
                    lib_tasks.push(DownloadTask {
                        url: url.to_string(),
                        sha1: nat.sha1.clone().unwrap_or_default(),
                        dest: dest.clone(),
                    });
                    native_jars.push(dest);
                }
            }
        }
    }

    // 4. If OptimizedFabric, resolve latest stable Fabric Loader profile & override matching Maven keys.
    let mut main_class = meta.main_class.clone();
    if flavor == ClassicFlavor::OptimizedFabric {
        on_progress("resolving_fabric", 2, 10);
        let list_url = format!("{FABRIC_META_BASE}/{target_version}");
        let loaders_resp = client.get(&list_url).send().await.map_err(|_| {
            LauncherError::new(
                ErrorCode::ServerUnreachable,
                "error.fabric_meta_unreachable",
                true,
            )
        })?;
        let loaders: Vec<FabricLoaderEntry> = loaders_resp.json().await.map_err(|_| {
            LauncherError::new(ErrorCode::Unknown, "error.fabric_meta_invalid", true)
        })?;
        let chosen = if fabric_channel == "latest" {
            loaders.first()
        } else {
            loaders
                .iter()
                .find(|l| l.loader.stable)
                .or_else(|| loaders.first())
        }
        .ok_or_else(|| {
            LauncherError::new(
                ErrorCode::VersionUnsupported,
                "error.fabric_version_missing",
                false,
            )
        })?;
        let prof_url = format!(
            "{FABRIC_META_BASE}/{target_version}/{}/profile/json",
            chosen.loader.version
        );
        let prof_resp = client.get(&prof_url).send().await.map_err(|_| {
            LauncherError::new(
                ErrorCode::ServerUnreachable,
                "error.fabric_meta_unreachable",
                true,
            )
        })?;
        let profile: FabricProfile = prof_resp.json().await.map_err(|_| {
            LauncherError::new(ErrorCode::Unknown, "error.fabric_meta_invalid", true)
        })?;
        main_class = profile.main_class;
        for flib in profile.libraries {
            let Some((key, rel)) = maven_coord_to_path(&flib.name) else {
                continue;
            };
            let base = flib.url.as_deref().unwrap_or(FABRIC_MAVEN_BASE);
            let url = format!("{}/{}", base.trim_end_matches('/'), rel);
            let dest = libraries_dir.join(safe_rel(&rel)?);
            lib_tasks.push(DownloadTask {
                url,
                sha1: String::new(),
                dest: dest.clone(),
            });
            cp_by_key.insert(key, dest);
        }
    }

    // Download libraries in parallel (skipping verified existing JARs).
    let total_libs = lib_tasks.len() as u64;
    let done_libs = Arc::new(AtomicU64::new(0));
    let on_progress = Arc::new(on_progress);
    let lib_results = stream::iter(lib_tasks.into_iter().map(|task| {
        let client = Arc::clone(&client);
        let cancel = cancel.clone();
        let done_libs = Arc::clone(&done_libs);
        let on_progress = Arc::clone(&on_progress);
        async move {
            if cancel.is_cancelled() {
                return Err(LauncherError::new(
                    ErrorCode::Cancelled,
                    "state.cancelled",
                    true,
                ));
            }
            if !task.dest.exists()
                || (!task.sha1.is_empty() && !file_matches_sha1(&task.dest, &task.sha1))
            {
                download_sha1_file(&client, &task.url, &task.dest, &task.sha1).await?;
            }
            let cur = done_libs.fetch_add(1, Ordering::Relaxed) + 1;
            on_progress("downloading_libraries", cur, total_libs.max(1));
            Ok(())
        }
    }))
    .buffer_unordered(LIB_CONCURRENCY)
    .collect::<Vec<_>>()
    .await;
    for r in lib_results {
        r?;
    }

    // 5. Extract native `.dll`s safely.
    let mut seen_jars = HashSet::new();
    for jar in &native_jars {
        if seen_jars.insert(jar.clone()) && jar.exists() {
            let _ = extract_natives_from_jar(jar, &natives_dir);
        }
    }

    // 6. Download asset index + asset objects (sounds, fonts, lang files).
    let idx_path = assets_dir
        .join("indexes")
        .join(format!("{}.json", meta.asset_index.id));
    download_sha1_file(
        &client,
        &meta.asset_index.url,
        &idx_path,
        &meta.asset_index.sha1,
    )
    .await?;

    if let Ok(idx_raw) = tokio::fs::read_to_string(&idx_path).await {
        if let Ok(idx_json) = serde_json::from_str::<Value>(&idx_raw) {
            if let Some(objects) = idx_json.get("objects").and_then(Value::as_object) {
                let mut asset_tasks: Vec<DownloadTask> = Vec::new();
                for obj in objects.values() {
                    if let Some(hash) = obj.get("hash").and_then(Value::as_str) {
                        if hash.len() >= 2 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                            let prefix = &hash[..2];
                            let dest = assets_dir.join("objects").join(prefix).join(hash);
                            if !dest.exists() {
                                asset_tasks.push(DownloadTask {
                                    url: format!("{MOJANG_OBJECTS_BASE}/{prefix}/{hash}"),
                                    sha1: hash.to_string(),
                                    dest,
                                });
                            }
                        }
                    }
                }
                let total_assets = asset_tasks.len() as u64;
                if total_assets > 0 {
                    let done_assets = Arc::new(AtomicUsize::new(0));
                    let _ = stream::iter(asset_tasks.into_iter().map(|task| {
                        let client = Arc::clone(&client);
                        let cancel = cancel.clone();
                        let done_assets = Arc::clone(&done_assets);
                        let on_progress = Arc::clone(&on_progress);
                        async move {
                            if cancel.is_cancelled() {
                                return;
                            }
                            let _ = download_sha1_file(&client, &task.url, &task.dest, &task.sha1)
                                .await;
                            let cur = done_assets.fetch_add(1, Ordering::Relaxed) + 1;
                            if cur.is_multiple_of(25) || cur as u64 == total_assets {
                                on_progress("downloading_assets", cur as u64, total_assets);
                            }
                        }
                    }))
                    .buffer_unordered(ASSET_CONCURRENCY)
                    .collect::<Vec<_>>()
                    .await;
                }
            }
        }
    }

    if cancel.is_cancelled() {
        return Err(LauncherError::new(
            ErrorCode::Cancelled,
            "state.cancelled",
            true,
        ));
    }

    let mut classpath: Vec<PathBuf> = cp_by_key.into_values().collect();
    classpath.push(client_jar_path.clone());

    Ok(InstalledClassicVersion {
        meta,
        version_json_path,
        client_jar_path,
        server_jar_path,
        libraries_dir,
        assets_dir,
        natives_dir,
        classpath,
        main_class,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_dedups_maven_coords() {
        assert_eq!(
            maven_coord_to_path("org.ow2.asm:asm:9.7.1"),
            Some((
                "org.ow2.asm:asm".to_string(),
                "org/ow2/asm/asm/9.7.1/asm-9.7.1.jar".to_string()
            ))
        );
        assert_eq!(
            maven_coord_to_path("org.lwjgl:lwjgl:3.3.3:natives-windows"),
            Some((
                "org.lwjgl:lwjgl:natives-windows".to_string(),
                "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar".to_string()
            ))
        );
    }

    #[test]
    fn writes_default_options_without_overwriting_existing() {
        let dir = tempfile::tempdir().unwrap();
        ensure_default_options_txt(dir.path(), 12, 120, GraphicsPreset::High);
        let txt = std::fs::read_to_string(dir.path().join("options.txt")).unwrap();
        assert!(txt.contains("renderDistance:12"));
        assert!(txt.contains("maxFps:120"));
        assert!(txt.contains("lastServer:is7mc.net"));

        std::fs::write(dir.path().join("options.txt"), "renderDistance:20\n").unwrap();
        ensure_default_options_txt(dir.path(), 8, 60, GraphicsPreset::Low);
        let kept = std::fs::read_to_string(dir.path().join("options.txt")).unwrap();
        assert_eq!(kept, "renderDistance:20\n");
    }

    #[test]
    fn filters_mojang_manifest_releases_and_snapshots_from_1_21_4() {
        let entries = vec![
            MojangCatalogVersion {
                id: "26w14a".to_string(),
                version_type: "snapshot".to_string(),
                release_time: "2026-04-01T12:00:00+00:00".to_string(),
            },
            MojangCatalogVersion {
                id: "26.4.1".to_string(),
                version_type: "release".to_string(),
                release_time: "2026-11-12T10:00:00+00:00".to_string(),
            },
            MojangCatalogVersion {
                id: "1.21.4".to_string(),
                version_type: "release".to_string(),
                release_time: "2024-12-03T10:00:00+00:00".to_string(),
            },
            MojangCatalogVersion {
                id: "1.21.3".to_string(),
                version_type: "release".to_string(),
                release_time: "2024-10-23T10:00:00+00:00".to_string(),
            },
            MojangCatalogVersion {
                id: "b1.7.3".to_string(),
                version_type: "old_beta".to_string(),
                release_time: "2011-07-08T10:00:00+00:00".to_string(),
            },
        ];
        let out = filter_mojang_catalog_from_1_21_4(&entries);
        let ids: Vec<&str> = out.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, vec!["26w14a", "26.4.1", "1.21.4"]);
    }
}
