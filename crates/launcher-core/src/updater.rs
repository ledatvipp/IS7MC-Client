//! GitHub Public Release checker & SHA-256-verified atomic self-updater.
//! Default repository: `ledatvipp/IS7MC-Client` (overrideable via `IS7MC_UPDATE_REPO`).
//! Security rules:
//! - Strictly HTTPS against GitHub / GitHub asset origins.
//! - Hard 100 MiB download cap.
//! - Mandatory SHA-256 verification against `SHA256SUMS.txt` from the same release before swapping binaries.
//! - Automatic backup + immediate rollback if the atomic replacement fails.

use std::path::{Path, PathBuf};

use chrono::Utc;
use content_store::DataLayout;
use futures_util::StreamExt;
use launcher_contracts::{ErrorCode, LauncherError, LauncherResult, UpdateOffer};
use manifest_core::{validate_allowed_https_url, DEFAULT_ALLOWED_ORIGINS, HORIZON_ENGINE_BUILD};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

pub const GITHUB_UPDATE_REPO: &str = "ledatvipp/IS7MC-Client";
pub const WINDOWS_RELEASE_ASSET_NAME: &str = "ld-client-desktop.exe";
pub const LINUX_RELEASE_ASSET_NAME: &str = "ld-client-desktop-linux-x86_64";
pub const HORIZON_RELEASE_ASSET_NAME: &str = if cfg!(windows) {
    "horizon-client.exe"
} else {
    "horizon-client"
};
pub const SHA256_SUMS_ASSET_NAME: &str = "SHA256SUMS.txt";
const MAX_UPDATE_BYTES: u64 = 100 * 1024 * 1024;
const MAX_ENGINE_UPDATE_BYTES: u64 = 150 * 1024 * 1024;
const MAX_SUMS_BYTES: usize = 64 * 1024;
const UPDATE_MAX_ATTEMPTS: u32 = 3;
const UPDATE_BACKOFF_MS: [u64; 3] = [300, 900, 1800];

/// Returns the expected GitHub Release binary asset name for the current OS.
pub fn platform_release_asset_name() -> &'static str {
    if cfg!(windows) {
        WINDOWS_RELEASE_ASSET_NAME
    } else if cfg!(target_os = "linux") {
        LINUX_RELEASE_ASSET_NAME
    } else {
        WINDOWS_RELEASE_ASSET_NAME
    }
}

#[cfg(unix)]
fn mark_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(meta) = std::fs::metadata(path) {
        let mut perms = meta.permissions();
        perms.set_mode(0o755);
        let _ = std::fs::set_permissions(path, perms);
    }
}

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

fn resolved_repo() -> String {
    std::env::var("IS7MC_UPDATE_REPO")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s.contains('/') && !s.contains(".."))
        .unwrap_or_else(|| GITHUB_UPDATE_REPO.to_string())
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

/// Returns `true` strictly when `candidate` is a higher SemVer release than `current`.
pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

/// Parses a GNU-style `SHA256SUMS.txt` file and returns the lowercase 64-hex digest for `asset_name`.
pub fn parse_sha256_sums(contents: &str, asset_name: &str) -> Option<String> {
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let digest = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if digest.len() == 64
            && digest.bytes().all(|b| b.is_ascii_hexdigit())
            && name.eq_ignore_ascii_case(asset_name)
        {
            return Some(digest.to_ascii_lowercase());
        }
    }
    None
}

fn build_client() -> LauncherResult<reqwest::Client> {
    static UPDATER_HTTP_CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    if let Some(cli) = UPDATER_HTTP_CLIENT.get() {
        return Ok(cli.clone());
    }
    let built = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .read_timeout(std::time::Duration::from_secs(30))
        .pool_max_idle_per_host(2)
        .pool_idle_timeout(std::time::Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::limited(5))
        .user_agent(concat!("IS7MC-Launcher/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| {
            LauncherError::new(ErrorCode::NetworkTimeout, "error.http_client_failed", true)
        })?;
    Ok(UPDATER_HTTP_CLIENT.get_or_init(|| built).clone())
}

async fn get_with_retry(
    client: &reqwest::Client,
    url: &str,
    accept: Option<&str>,
) -> Option<reqwest::Response> {
    for attempt in 0..UPDATE_MAX_ATTEMPTS {
        let mut req = client.get(url);
        if let Some(a) = accept {
            req = req.header("Accept", a);
        }
        match req.send().await {
            Ok(resp)
                if (resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
                    || resp.status().is_server_error())
                    && attempt + 1 < UPDATE_MAX_ATTEMPTS =>
            {
                tokio::time::sleep(std::time::Duration::from_millis(
                    UPDATE_BACKOFF_MS[attempt as usize],
                ))
                .await;
            }
            Ok(resp) => return Some(resp),
            Err(_) if attempt + 1 < UPDATE_MAX_ATTEMPTS => {
                tokio::time::sleep(std::time::Duration::from_millis(
                    UPDATE_BACKOFF_MS[attempt as usize],
                ))
                .await;
            }
            Err(_) => return None,
        }
    }
    None
}

async fn download_verified_asset(
    client: &reqwest::Client,
    url: &str,
    expected_sha256: &str,
    max_bytes: u64,
    part_path: &Path,
) -> LauncherResult<()> {
    validate_allowed_https_url(url, DEFAULT_ALLOWED_ORIGINS)?;
    let mut last_err = LauncherError::new(
        ErrorCode::NetworkTimeout,
        "error.update_download_failed",
        true,
    );
    for attempt in 0..UPDATE_MAX_ATTEMPTS {
        let resp = match client.get(url).send().await {
            Ok(r) if r.status().is_success() => r,
            Ok(r)
                if (r.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
                    || r.status().is_server_error())
                    && attempt + 1 < UPDATE_MAX_ATTEMPTS =>
            {
                tokio::time::sleep(std::time::Duration::from_millis(
                    UPDATE_BACKOFF_MS[attempt as usize],
                ))
                .await;
                continue;
            }
            Ok(_) => {
                return Err(LauncherError::new(
                    ErrorCode::ServerUnreachable,
                    "error.update_download_failed",
                    true,
                ));
            }
            Err(_) => {
                last_err = LauncherError::new(
                    ErrorCode::NetworkTimeout,
                    "error.update_download_failed",
                    true,
                );
                if attempt + 1 < UPDATE_MAX_ATTEMPTS {
                    tokio::time::sleep(std::time::Duration::from_millis(
                        UPDATE_BACKOFF_MS[attempt as usize],
                    ))
                    .await;
                }
                continue;
            }
        };

        let mut file = tokio::fs::File::create(part_path).await.map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.update_write_failed", true)
        })?;
        let mut hasher = Sha256::new();
        let mut total: u64 = 0;
        let mut stream = resp.bytes_stream();
        let mut stream_failed = false;
        while let Some(chunk) = stream.next().await {
            let Ok(bytes) = chunk else {
                stream_failed = true;
                break;
            };
            total = total.saturating_add(bytes.len() as u64);
            if total > max_bytes {
                drop(file);
                let _ = std::fs::remove_file(part_path);
                return Err(LauncherError::new(
                    ErrorCode::ArchiveUnsafe,
                    "error.update_size_exceeded",
                    false,
                ));
            }
            hasher.update(&bytes);
            if file.write_all(&bytes).await.is_err() {
                drop(file);
                let _ = std::fs::remove_file(part_path);
                return Err(LauncherError::new(
                    ErrorCode::DiskFull,
                    "error.update_write_failed",
                    true,
                ));
            }
        }
        if stream_failed {
            drop(file);
            let _ = std::fs::remove_file(part_path);
            if attempt + 1 < UPDATE_MAX_ATTEMPTS {
                tokio::time::sleep(std::time::Duration::from_millis(
                    UPDATE_BACKOFF_MS[attempt as usize],
                ))
                .await;
            }
            continue;
        }
        let _ = file.flush().await;
        drop(file);

        let actual_sha = hex::encode(hasher.finalize());
        if actual_sha != expected_sha256 {
            let _ = std::fs::remove_file(part_path);
            last_err = LauncherError::new(
                ErrorCode::ChecksumMismatch,
                "error.update_checksum_mismatch",
                true,
            );
            if attempt + 1 < UPDATE_MAX_ATTEMPTS {
                tokio::time::sleep(std::time::Duration::from_millis(
                    UPDATE_BACKOFF_MS[attempt as usize],
                ))
                .await;
            }
            continue;
        }
        return Ok(());
    }
    Err(last_err)
}

/// Checks GitHub Releases (`ledatvipp/IS7MC-Client`) for a newer verified release.
/// Fails softly (`available: false`) when offline or when no release has been published yet (404).
pub async fn check_github_release(
    current_version: &str,
    channel: &str,
    has_rollback: bool,
) -> UpdateOffer {
    let repo = resolved_repo();
    let api_url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let fallback_repo_url = format!("https://github.com/{repo}/releases");

    let base_offer = |note_key: &str| UpdateOffer {
        offer_id: format!("check-{}", Utc::now().timestamp()),
        channel: channel.to_string(),
        available: false,
        current_version: current_version.to_string(),
        target_version: None,
        can_rollback: has_rollback,
        note_key: Some(note_key.to_string()),
        release_url: Some(fallback_repo_url.clone()),
        download_url: None,
        sha256: None,
        release_notes: None,
    };

    let Ok(client) = build_client() else {
        return base_offer("update.up_to_date_or_offline");
    };
    let Some(resp) = get_with_retry(&client, &api_url, Some("application/vnd.github+json")).await
    else {
        return base_offer("update.up_to_date_or_offline");
    };

    if resp.status().as_u16() == 404 || !resp.status().is_success() {
        return base_offer("update.up_to_date_or_offline");
    }

    let Ok(release) = resp.json::<GithubRelease>().await else {
        return base_offer("update.up_to_date_or_offline");
    };

    if release.prerelease && channel == "stable" {
        return base_offer("update.up_to_date");
    }

    let target_ver = release
        .tag_name
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();
    if !is_newer_version(current_version, &target_ver) {
        return UpdateOffer {
            offer_id: format!("gh-{target_ver}"),
            channel: channel.to_string(),
            available: false,
            current_version: current_version.to_string(),
            target_version: Some(target_ver),
            can_rollback: has_rollback,
            note_key: Some("update.up_to_date".to_string()),
            release_url: Some(if release.html_url.is_empty() {
                fallback_repo_url
            } else {
                release.html_url
            }),
            download_url: None,
            sha256: None,
            release_notes: None,
        };
    }

    let asset_name = platform_release_asset_name();
    let exe_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(asset_name));
    let sums_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(SHA256_SUMS_ASSET_NAME));

    let mut download_url = None;
    let mut sha256 = None;

    if let (Some(exe), Some(sums)) = (exe_asset, sums_asset) {
        if exe.size <= MAX_UPDATE_BYTES
            && validate_allowed_https_url(&exe.browser_download_url, DEFAULT_ALLOWED_ORIGINS)
                .is_ok()
            && validate_allowed_https_url(&sums.browser_download_url, DEFAULT_ALLOWED_ORIGINS)
                .is_ok()
        {
            if let Some(sum_resp) = get_with_retry(&client, &sums.browser_download_url, None).await
            {
                if sum_resp.status().is_success() {
                    if let Ok(sum_bytes) = sum_resp.bytes().await {
                        if sum_bytes.len() <= MAX_SUMS_BYTES {
                            let text = String::from_utf8_lossy(&sum_bytes);
                            if let Some(digest) = parse_sha256_sums(&text, asset_name) {
                                download_url = Some(exe.browser_download_url.clone());
                                sha256 = Some(digest);
                            }
                        }
                    }
                }
            }
        }
    }

    let notes = if release.body.trim().is_empty() {
        None
    } else {
        Some(release.body.chars().take(600).collect())
    };

    UpdateOffer {
        offer_id: format!("gh-{target_ver}"),
        channel: channel.to_string(),
        available: true,
        current_version: current_version.to_string(),
        target_version: Some(target_ver),
        can_rollback: has_rollback,
        note_key: Some(if sha256.is_some() {
            "update.ready_verified".to_string()
        } else {
            "update.manual_github".to_string()
        }),
        release_url: Some(if release.html_url.is_empty() {
            fallback_repo_url
        } else {
            release.html_url
        }),
        download_url,
        sha256,
        release_notes: notes,
    }
}

/// Cleans up leftover `*.exe.old` file created by a previous Windows atomic self-update.
pub fn cleanup_previous_update_binary() {
    if let Ok(exe) = std::env::current_exe() {
        let old = old_binary_path(&exe);
        if old.is_file() {
            let _ = std::fs::remove_file(old);
        }
    }
}

fn old_binary_path(exe: &Path) -> PathBuf {
    let name = exe
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("ld-client-desktop.exe");
    exe.with_file_name(format!("{name}.old"))
}

/// Verifies `offer` carries a valid HTTPS GitHub download URL and SHA-256 digest,
/// streams the release binary, verifies checksum, swaps atomically with backup/rollback,
/// and relaunches the updated binary silently (`CREATE_NO_WINDOW`).
pub async fn apply_github_update(layout: &DataLayout, offer: &UpdateOffer) -> LauncherResult<()> {
    let download_url = offer.download_url.as_deref().ok_or_else(|| {
        LauncherError::new(
            ErrorCode::SignatureInvalid,
            "error.update_missing_checksum",
            true,
        )
    })?;
    let expected_sha = offer
        .sha256
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| {
            LauncherError::new(
                ErrorCode::SignatureInvalid,
                "error.update_missing_checksum",
                true,
            )
        })?;
    validate_allowed_https_url(download_url, DEFAULT_ALLOWED_ORIGINS)?;

    let updates_dir = layout.root.join("updates");
    let backups_dir = layout.backups_dir();
    std::fs::create_dir_all(&updates_dir)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.update_dir_failed", true))?;
    std::fs::create_dir_all(&backups_dir)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.update_dir_failed", true))?;

    let target_ver = offer.target_version.as_deref().unwrap_or("latest");
    let safe_ver: String = target_ver
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    let part_path = updates_dir.join(format!("ld-client-desktop-{safe_ver}.exe.part"));

    let client = build_client()?;
    download_verified_asset(
        &client,
        download_url,
        &expected_sha,
        MAX_UPDATE_BYTES,
        &part_path,
    )
    .await?;

    // Optional atomic engine update: if the same GitHub release ships horizon-client.exe + SHA256SUMS.txt,
    // verify and swap it into the managed engine directory with backup/rollback.
    let _ = maybe_update_horizon_engine(&client, layout, target_ver).await;

    let current_exe = std::env::current_exe()
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.update_swap_failed", true))?;
    let backup_exe = backups_dir.join(format!("ld-client-desktop-{}.exe", offer.current_version));
    let _ = std::fs::copy(&current_exe, &backup_exe);
    let prev_meta = serde_json::json!({
        "previous_version": offer.current_version,
        "backup_path": backup_exe.to_string_lossy(),
        "updated_to": target_ver,
        "updated_at": Utc::now().to_rfc3339(),
    });
    let _ = std::fs::write(
        backups_dir.join("previous-release.json"),
        serde_json::to_vec_pretty(&prev_meta).unwrap_or_default(),
    );

    // Atomic Windows swap: rename running exe -> .old, copy verified new exe -> original path.
    let old_exe = old_binary_path(&current_exe);
    let _ = std::fs::remove_file(&old_exe);
    std::fs::rename(&current_exe, &old_exe).map_err(|_| {
        let _ = std::fs::remove_file(&part_path);
        LauncherError::new(ErrorCode::InstallConflict, "error.update_swap_failed", true)
    })?;

    if std::fs::copy(&part_path, &current_exe).is_err() {
        // Immediate rollback.
        let _ = std::fs::rename(&old_exe, &current_exe);
        let _ = std::fs::remove_file(&part_path);
        return Err(LauncherError::new(
            ErrorCode::DiskFull,
            "error.update_swap_failed",
            true,
        ));
    }
    let _ = std::fs::remove_file(&part_path);
    #[cfg(unix)]
    mark_executable(&current_exe);

    let mut cmd = std::process::Command::new(&current_exe);
    cmd.env("IS7MC_UPDATE_HANDOFF", "1")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let _ = cmd.spawn();
    Ok(())
}

async fn maybe_update_horizon_engine(
    client: &reqwest::Client,
    layout: &DataLayout,
    target_ver: &str,
) -> LauncherResult<()> {
    let repo = resolved_repo();
    let api_url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let Some(resp) = get_with_retry(client, &api_url, Some("application/vnd.github+json")).await
    else {
        return Ok(());
    };
    if !resp.status().is_success() {
        return Ok(());
    }
    let Ok(release) = resp.json::<GithubRelease>().await else {
        return Ok(());
    };
    let Some(engine_asset) = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(HORIZON_RELEASE_ASSET_NAME))
    else {
        return Ok(());
    };
    let Some(sums_asset) = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(SHA256_SUMS_ASSET_NAME))
    else {
        return Ok(());
    };
    if engine_asset.size > MAX_ENGINE_UPDATE_BYTES {
        return Ok(());
    }
    validate_allowed_https_url(&sums_asset.browser_download_url, DEFAULT_ALLOWED_ORIGINS)?;
    let Some(sum_resp) = get_with_retry(client, &sums_asset.browser_download_url, None).await
    else {
        return Ok(());
    };
    if !sum_resp.status().is_success() {
        return Ok(());
    }
    let Ok(sum_bytes) = sum_resp.bytes().await else {
        return Ok(());
    };
    if sum_bytes.len() > MAX_SUMS_BYTES {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&sum_bytes);
    let Some(expected_sha) = parse_sha256_sums(&text, HORIZON_RELEASE_ASSET_NAME) else {
        return Ok(());
    };

    let safe_ver: String = target_ver
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    let part_path = layout
        .root
        .join("updates")
        .join(format!("horizon-client-{safe_ver}.exe.part"));
    download_verified_asset(
        client,
        &engine_asset.browser_download_url,
        &expected_sha,
        MAX_ENGINE_UPDATE_BYTES,
        &part_path,
    )
    .await?;

    let engine_dir = layout.engines_dir().join(HORIZON_ENGINE_BUILD);
    std::fs::create_dir_all(&engine_dir)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.update_dir_failed", true))?;
    let target_exe = engine_dir.join(HORIZON_RELEASE_ASSET_NAME);
    let backup_exe = engine_dir.join("horizon-client.exe.bak");
    if target_exe.is_file() {
        let _ = std::fs::remove_file(&backup_exe);
        let _ = std::fs::rename(&target_exe, &backup_exe);
    }
    if std::fs::rename(&part_path, &target_exe).is_err() {
        if std::fs::copy(&part_path, &target_exe).is_err() {
            if backup_exe.is_file() {
                let _ = std::fs::rename(&backup_exe, &target_exe);
            }
            let _ = std::fs::remove_file(&part_path);
            return Err(LauncherError::new(
                ErrorCode::DiskFull,
                "error.update_swap_failed",
                true,
            ));
        }
        let _ = std::fs::remove_file(&part_path);
    }
    #[cfg(unix)]
    mark_executable(&target_exe);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_works() {
        assert!(is_newer_version("0.6.1", "0.7.0"));
        assert!(is_newer_version("0.7.0", "1.0.0"));
        assert!(is_newer_version("0.7.0", "v0.7.1"));
        assert!(!is_newer_version("0.7.0", "0.7.0"));
        assert!(!is_newer_version("0.7.0", "0.6.9"));
        assert!(!is_newer_version("0.7.0", "invalid"));
    }

    #[test]
    fn parses_sha256_sums_and_rejects_bad_lines() {
        let win_digest = "a".repeat(64);
        let linux_digest = "b".repeat(64);
        let sample = format!(
            "# comment\n{win_digest}  ld-client-desktop.exe\n{linux_digest}  ld-client-desktop-linux-x86_64\n1234  short.exe\n"
        );
        assert_eq!(
            parse_sha256_sums(&sample, WINDOWS_RELEASE_ASSET_NAME),
            Some(win_digest)
        );
        assert_eq!(
            parse_sha256_sums(&sample, LINUX_RELEASE_ASSET_NAME),
            Some(linux_digest)
        );
        assert_eq!(parse_sha256_sums(&sample, "missing.exe"), None);
    }

    #[tokio::test]
    async fn apply_update_refuses_missing_checksum_or_disallowed_origin() {
        let dir = tempfile::tempdir().unwrap();
        let layout = DataLayout::new(dir.path()).unwrap();
        let no_sum = UpdateOffer {
            offer_id: "t1".into(),
            channel: "stable".into(),
            available: true,
            current_version: "0.7.0".into(),
            target_version: Some("0.8.0".into()),
            can_rollback: false,
            note_key: None,
            release_url: None,
            download_url: Some("https://github.com/ledatvipp/IS7MC-Client/releases/download/v0.8.0/ld-client-desktop.exe".into()),
            sha256: None,
            release_notes: None,
        };
        assert_eq!(
            apply_github_update(&layout, &no_sum)
                .await
                .unwrap_err()
                .code,
            ErrorCode::SignatureInvalid
        );

        let bad_origin = UpdateOffer {
            download_url: Some("https://evil.example/ld-client-desktop.exe".into()),
            sha256: Some("b".repeat(64)),
            ..no_sum
        };
        assert_eq!(
            apply_github_update(&layout, &bad_origin)
                .await
                .unwrap_err()
                .code,
            ErrorCode::SignatureInvalid
        );
    }
}
