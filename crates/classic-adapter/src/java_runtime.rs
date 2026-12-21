//! Automatic Mojang Java runtime downloader (Java 17 / 21 / 25) matching `engines/horizon/launcher/src/mojang.rs`.
//! Always checks system/managed runtimes first; only downloads verified official files on `D:\` when missing.

use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use futures_util::stream::{self, StreamExt};
use launcher_contracts::{ErrorCode, LauncherError, LauncherResult};
use serde_json::Value;
use sha1::{Digest, Sha1};
use tokio_util::sync::CancellationToken;

use crate::{probe_java_executable, select_java_runtime, DiscoveredJava};

pub const MOJANG_JAVA_INDEX_URL: &str =
    "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";
const MAX_CONCURRENT: usize = 24;
const JAVA_DOWNLOAD_MAX_ATTEMPTS: u32 = 3;
const JAVA_DOWNLOAD_BACKOFF_MS: [u64; 3] = [300, 900, 1800];

pub fn mojang_java_component(major: u32) -> &'static str {
    match major {
        25 => "java-runtime-epsilon",
        21 => "java-runtime-delta",
        17 => "java-runtime-gamma",
        _ => "java-runtime-delta",
    }
}

pub fn mojang_java_platform() -> LauncherResult<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Ok("windows-x64"),
        ("windows", "aarch64") => Ok("windows-arm64"),
        ("linux", "x86_64") => Ok("linux"),
        ("macos", "aarch64") => Ok("mac-os-arm64"),
        ("macos", "x86_64") => Ok("mac-os"),
        _ => Err(LauncherError::new(
            ErrorCode::RuntimeUnsupported,
            "error.java_platform_unsupported",
            false,
        )),
    }
}

fn safe_relative_path(raw: &str) -> LauncherResult<PathBuf> {
    let p = Path::new(raw);
    let mut clean = PathBuf::new();
    for comp in p.components() {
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

pub fn file_matches_sha1(path: &Path, expected_sha1: &str) -> bool {
    let Ok(bytes) = std::fs::read(path) else {
        return false;
    };
    let actual = hex::encode(Sha1::digest(&bytes));
    actual.eq_ignore_ascii_case(expected_sha1)
}

async fn fetch_verified_bytes(
    client: &reqwest::Client,
    url: &str,
    expected_sha1: &str,
) -> LauncherResult<Vec<u8>> {
    if !url.starts_with("https://") {
        return Err(LauncherError::new(
            ErrorCode::SignatureInvalid,
            "error.disallowed_download_scheme",
            false,
        ));
    }
    let mut last_err =
        LauncherError::new(ErrorCode::ServerUnreachable, "error.download_failed", true);
    for attempt in 0..JAVA_DOWNLOAD_MAX_ATTEMPTS {
        let resp = match client.get(url).send().await {
            Ok(r) if r.status().is_success() => r,
            Ok(r)
                if (r.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
                    || r.status().is_server_error())
                    && attempt + 1 < JAVA_DOWNLOAD_MAX_ATTEMPTS =>
            {
                tokio::time::sleep(std::time::Duration::from_millis(
                    JAVA_DOWNLOAD_BACKOFF_MS[attempt as usize],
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
                if attempt + 1 < JAVA_DOWNLOAD_MAX_ATTEMPTS {
                    tokio::time::sleep(std::time::Duration::from_millis(
                        JAVA_DOWNLOAD_BACKOFF_MS[attempt as usize],
                    ))
                    .await;
                }
                continue;
            }
        };
        let bytes = match resp.bytes().await {
            Ok(b) => b,
            Err(_) => {
                last_err =
                    LauncherError::new(ErrorCode::NetworkTimeout, "error.download_failed", true);
                if attempt + 1 < JAVA_DOWNLOAD_MAX_ATTEMPTS {
                    tokio::time::sleep(std::time::Duration::from_millis(
                        JAVA_DOWNLOAD_BACKOFF_MS[attempt as usize],
                    ))
                    .await;
                }
                continue;
            }
        };
        let actual = hex::encode(Sha1::digest(&bytes));
        if !expected_sha1.is_empty() && !actual.eq_ignore_ascii_case(expected_sha1) {
            last_err =
                LauncherError::new(ErrorCode::ChecksumMismatch, "error.checksum_mismatch", true);
            if attempt + 1 < JAVA_DOWNLOAD_MAX_ATTEMPTS {
                tokio::time::sleep(std::time::Duration::from_millis(
                    JAVA_DOWNLOAD_BACKOFF_MS[attempt as usize],
                ))
                .await;
            }
            continue;
        }
        return Ok(bytes.to_vec());
    }
    Err(last_err)
}

pub async fn ensure_java_runtime<F>(
    required_major: u32,
    managed_runtimes_dir: &Path,
    existing: &[DiscoveredJava],
    cancel: &CancellationToken,
    on_progress: F,
) -> LauncherResult<DiscoveredJava>
where
    F: Fn(u64, u64, String) + Send + Sync + 'static,
{
    if let Some(found) = select_java_runtime(existing, required_major) {
        return Ok(found.clone());
    }

    let component = mojang_java_component(required_major);
    let platform = mojang_java_platform()?;
    let runtime_home = managed_runtimes_dir.join(component);
    let java_bin = if cfg!(windows) { "java.exe" } else { "java" };
    let candidate_exe = runtime_home.join("bin").join(java_bin);
    if let Some(found) = probe_java_executable(&candidate_exe, true) {
        if found.info.major_version == required_major {
            return Ok(found);
        }
    }

    if cancel.is_cancelled() {
        return Err(LauncherError::new(
            ErrorCode::Cancelled,
            "state.cancelled",
            true,
        ));
    }

    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .read_timeout(std::time::Duration::from_secs(30))
        .pool_max_idle_per_host(24)
        .pool_idle_timeout(std::time::Duration::from_secs(60))
        .tcp_nodelay(true)
        .user_agent(concat!("IS7MC-Client/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| {
            LauncherError::new(ErrorCode::NetworkTimeout, "error.http_client_failed", true)
        })?;

    on_progress(0, 1, format!("Đang tải chỉ mục Java {required_major}..."));
    let index_resp = client
        .get(MOJANG_JAVA_INDEX_URL)
        .send()
        .await
        .map_err(|_| {
            LauncherError::new(
                ErrorCode::ServerUnreachable,
                "error.java_index_unreachable",
                true,
            )
        })?;
    let index: Value = index_resp
        .json()
        .await
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.java_index_invalid", true))?;

    let entry = &index[platform][component][0];
    let manifest_url = entry["manifest"]["url"].as_str().ok_or_else(|| {
        LauncherError::new(
            ErrorCode::RuntimeUnsupported,
            "error.java_component_missing",
            false,
        )
    })?;
    let manifest_sha1 = entry["manifest"]["sha1"].as_str().unwrap_or("");
    let manifest_bytes = fetch_verified_bytes(&client, manifest_url, manifest_sha1).await?;
    let manifest: Value = serde_json::from_slice(&manifest_bytes)
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.java_manifest_invalid", true))?;

    let files = manifest["files"].as_object().ok_or_else(|| {
        LauncherError::new(ErrorCode::Unknown, "error.java_manifest_invalid", true)
    })?;

    struct RuntimeFile {
        url: String,
        sha1: String,
        size: u64,
        dest: PathBuf,
    }

    let mut queue = Vec::new();
    let mut total_bytes: u64 = 0;
    for (rel, item) in files {
        let dest = runtime_home.join(safe_relative_path(rel)?);
        match item["type"].as_str() {
            Some("directory") => {
                let _ = std::fs::create_dir_all(&dest);
            }
            Some("file") => {
                let raw = &item["downloads"]["raw"];
                let Some(url) = raw["url"].as_str() else {
                    continue;
                };
                let sha1 = raw["sha1"].as_str().unwrap_or("");
                let size = raw["size"].as_u64().unwrap_or(0);
                total_bytes += size;
                queue.push(RuntimeFile {
                    url: url.to_string(),
                    sha1: sha1.to_string(),
                    size,
                    dest,
                });
            }
            _ => {}
        }
    }

    let done_bytes = Arc::new(AtomicU64::new(0));
    let on_progress = Arc::new(on_progress);
    let client = Arc::new(client);

    let results = stream::iter(queue.into_iter().map(|rf| {
        let client = Arc::clone(&client);
        let cancel = cancel.clone();
        let done_bytes = Arc::clone(&done_bytes);
        let on_progress = Arc::clone(&on_progress);
        async move {
            if cancel.is_cancelled() {
                return Err(LauncherError::new(
                    ErrorCode::Cancelled,
                    "state.cancelled",
                    true,
                ));
            }
            let size_ok = rf.size > 0
                && std::fs::metadata(&rf.dest)
                    .ok()
                    .is_some_and(|m| m.is_file() && m.len() == rf.size);
            if !size_ok && !file_matches_sha1(&rf.dest, &rf.sha1) {
                if let Some(parent) = rf.dest.parent() {
                    tokio::fs::create_dir_all(parent).await.map_err(|_| {
                        LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
                    })?;
                }
                let data = fetch_verified_bytes(&client, &rf.url, &rf.sha1).await?;
                let tmp = rf.dest.with_extension("part");
                tokio::fs::write(&tmp, &data).await.map_err(|_| {
                    LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
                })?;
                tokio::fs::rename(&tmp, &rf.dest).await.map_err(|_| {
                    LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
                })?;
            }
            let cur = done_bytes.fetch_add(rf.size, Ordering::Relaxed) + rf.size;
            on_progress(
                cur,
                total_bytes.max(1),
                format!("Đang cài đặt Java {required_major} ({component})"),
            );
            Ok(())
        }
    }))
    .buffer_unordered(MAX_CONCURRENT)
    .collect::<Vec<_>>()
    .await;

    for r in results {
        r?;
    }

    probe_java_executable(&candidate_exe, true).ok_or_else(|| {
        LauncherError::new(
            ErrorCode::RuntimeUnsupported,
            "error.java_runtime_verify_failed",
            true,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_java_components_and_blocks_traversal() {
        assert_eq!(mojang_java_component(25), "java-runtime-epsilon");
        assert_eq!(mojang_java_component(21), "java-runtime-delta");
        assert_eq!(mojang_java_component(17), "java-runtime-gamma");
        assert!(safe_relative_path("../evil.dll").is_err());
        assert!(safe_relative_path("bin/java.exe").is_ok());
    }
}
