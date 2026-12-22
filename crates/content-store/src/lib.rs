//! Managed data layout, cross-process locks, atomic JSON migrations, installer journal,
//! resumable streaming downloader, safe archive extractor, repair, and mark-and-sweep GC.

pub mod managed_settings;
pub mod resource_pack_guard;
pub mod servers_dat;

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use chrono::{DateTime, Utc};
use fs2::FileExt;
use futures_util::StreamExt;
use launcher_contracts::{
    CacheCleanupResult, CachePreview, ErrorCode, LauncherError, LauncherResult,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

pub const DEFAULT_DOWNLOAD_CONCURRENCY: usize = 4;
pub const MAX_ARCHIVE_FILES: usize = 10_000;
pub const MAX_ARCHIVE_EXTRACTED_BYTES: u64 = 2 * 1024 * 1024 * 1024; // 2 GiB
pub const MAX_ARCHIVE_RATIO: u64 = 100;

/// Owns the structured application data directory layout defined in `plan.md` section 14.1.
#[derive(Clone, Debug)]
pub struct DataLayout {
    pub root: PathBuf,
}

impl DataLayout {
    pub fn new(root: impl Into<PathBuf>) -> LauncherResult<Self> {
        let layout = Self { root: root.into() };
        layout.ensure_dirs()?;
        Ok(layout)
    }

    pub fn from_env_or_default() -> LauncherResult<Self> {
        let root = if let Ok(custom) = std::env::var("LD_CLIENT_DATA_DIR") {
            PathBuf::from(custom)
        } else if cfg!(windows) && Path::new(r"D:\LD Client").exists() {
            // Prefer D:\ project cache when running on this workspace without explicit env override.
            PathBuf::from(r"D:\LD Client\.build-cache\app-data")
        } else if let Some(exe) = std::env::current_exe().ok().and_then(|p| {
            let s = p.to_string_lossy();
            if s.len() >= 2
                && s.as_bytes()[1] == b':'
                && s.as_bytes()[0].eq_ignore_ascii_case(&b'D')
            {
                p.parent().map(|d| d.join("is7mc-data"))
            } else {
                None
            }
        }) {
            exe
        } else if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            PathBuf::from(local).join("IS7MC-Client")
        } else if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
            PathBuf::from(xdg).join("is7mc-launcher")
        } else if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            PathBuf::from(home).join(".local/share/is7mc-launcher")
        } else {
            PathBuf::from(".ld-client-data")
        };
        Self::new(root)
    }

    pub fn ensure_dirs(&self) -> LauncherResult<()> {
        for sub in [
            "objects",
            "runtimes",
            "engines",
            "instances",
            "staging",
            "journals",
            "locks",
            "manifests",
            "logs",
            "exports",
            "backups",
        ] {
            fs::create_dir_all(self.root.join(sub)).map_err(|_| {
                LauncherError::new(ErrorCode::DiskFull, "error.data_dir_create_failed", false)
            })?;
        }
        Ok(())
    }

    pub fn objects_dir(&self) -> PathBuf {
        self.root.join("objects")
    }
    pub fn object_path(&self, sha256: &str) -> PathBuf {
        self.objects_dir().join(sha256)
    }
    pub fn runtimes_dir(&self) -> PathBuf {
        self.root.join("runtimes")
    }
    pub fn engines_dir(&self) -> PathBuf {
        self.root.join("engines")
    }
    pub fn instances_dir(&self) -> PathBuf {
        self.root.join("instances")
    }
    pub fn instance_game_dir(&self, game_dir_id: Uuid) -> PathBuf {
        self.instances_dir()
            .join(game_dir_id.to_string())
            .join("game")
    }
    pub fn staging_dir(&self, job_id: Uuid) -> PathBuf {
        self.root.join("staging").join(job_id.to_string())
    }
    pub fn journals_dir(&self) -> PathBuf {
        self.root.join("journals")
    }
    pub fn locks_dir(&self) -> PathBuf {
        self.root.join("locks")
    }
    pub fn manifests_dir(&self) -> PathBuf {
        self.root.join("manifests")
    }
    pub fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }
    pub fn exports_dir(&self) -> PathBuf {
        self.root.join("exports")
    }
    pub fn backups_dir(&self) -> PathBuf {
        self.root.join("backups")
    }

    pub fn drive_label(&self) -> String {
        let s = self.root.to_string_lossy();
        if s.len() >= 2 && s.as_bytes()[1] == b':' {
            format!("{}:\\", s[0..1].to_uppercase())
        } else {
            s.to_string()
        }
    }

    pub fn ensure_instance_dirs(&self, game_dir_id: Uuid) -> LauncherResult<PathBuf> {
        let game = self.instance_game_dir(game_dir_id);
        for sub in ["saves", "mods", "config", "resourcepacks"] {
            fs::create_dir_all(game.join(sub)).map_err(|_| {
                LauncherError::new(ErrorCode::DiskFull, "error.instance_dir_failed", false)
            })?;
        }
        Ok(game)
    }
}

/// Cross-process exclusive file lock preventing concurrent mutating installs.
pub struct InstanceLock {
    file: File,
}

impl InstanceLock {
    pub fn try_acquire(locks_dir: &Path, name: &str) -> LauncherResult<Self> {
        fs::create_dir_all(locks_dir).map_err(|_| {
            LauncherError::new(ErrorCode::InstallConflict, "error.lock_dir_failed", true)
        })?;
        let path = locks_dir.join(format!("{name}.lock"));
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&path)
            .map_err(|_| {
                LauncherError::new(ErrorCode::InstallConflict, "error.lock_open_failed", true)
            })?;
        file.try_lock_exclusive().map_err(|_| {
            LauncherError::new(ErrorCode::InstallConflict, "error.install_busy", true)
                .with_hint("retry_later")
        })?;
        Ok(Self { file })
    }
}

impl Drop for InstanceLock {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

/// Writes JSON atomically via temp file + sync_all + rename.
pub fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> LauncherResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.dir_create_failed", false)
        })?;
    }
    let bytes = serde_json::to_vec_pretty(value).map_err(|_| {
        LauncherError::new(ErrorCode::Unknown, "error.json_serialize_failed", false)
    })?;
    let tmp = path.with_extension(format!("tmp-{}", Uuid::new_v4()));
    {
        let mut f = File::create(&tmp).map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.temp_write_failed", true)
        })?;
        f.write_all(&bytes).map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.temp_write_failed", true)
        })?;
        f.sync_all()
            .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.temp_sync_failed", true))?;
    }
    fs::rename(&tmp, path).map_err(|_| {
        let _ = fs::remove_file(&tmp);
        LauncherError::new(ErrorCode::Unknown, "error.atomic_rename_failed", true)
    })?;
    Ok(())
}

/// Reads a versioned JSON file, backing up before migrating older schemas,
/// and refusing newer unsupported schemas read-only.
pub fn read_and_check_schema(
    path: &Path,
    expected_schema: u32,
    backups_dir: &Path,
) -> LauncherResult<Option<serde_json::Value>> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path)
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.config_read_failed", false))?;
    let val: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.config_corrupt", false))?;
    let schema = val.get("schema").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    if schema > expected_schema {
        return Err(LauncherError::new(
            ErrorCode::VersionUnsupported,
            "error.config_schema_ahead",
            false,
        )
        .with_ctx("found_schema", schema.to_string()));
    }
    if schema < expected_schema {
        fs::create_dir_all(backups_dir).ok();
        let backup = backups_dir.join(format!(
            "{}.v{}.bak",
            path.file_name().unwrap_or_default().to_string_lossy(),
            schema
        ));
        let _ = fs::copy(path, backup);
    }
    Ok(Some(val))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JournalPhase {
    Prepared,
    Fetched,
    Verified,
    Extracted,
    Activated,
    Committed,
    Aborted,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstallJournal {
    pub txn_id: Uuid,
    pub operation_id: Uuid,
    pub target_name: String,
    pub phase: JournalPhase,
    pub previous_pointer: Option<String>,
    pub new_pointer: String,
    pub staging_job_id: Uuid,
    pub updated_at: DateTime<Utc>,
}

impl InstallJournal {
    pub fn new(
        operation_id: Uuid,
        target_name: impl Into<String>,
        previous_pointer: Option<String>,
        new_pointer: impl Into<String>,
        staging_job_id: Uuid,
    ) -> Self {
        Self {
            txn_id: Uuid::new_v4(),
            operation_id,
            target_name: target_name.into(),
            phase: JournalPhase::Prepared,
            previous_pointer,
            new_pointer: new_pointer.into(),
            staging_job_id,
            updated_at: Utc::now(),
        }
    }

    pub fn transition(&mut self, layout: &DataLayout, phase: JournalPhase) -> LauncherResult<()> {
        self.phase = phase;
        self.updated_at = Utc::now();
        let path = layout.journals_dir().join(format!("{}.json", self.txn_id));
        write_json_atomic(&path, self)
    }
}

/// Replays/cleans any incomplete transactions left behind by a crash or power loss.
/// Never touches `saves/` or committed active pointers.
pub fn recover_incomplete_transactions(layout: &DataLayout) -> LauncherResult<usize> {
    let mut recovered = 0usize;
    let Ok(entries) = fs::read_dir(layout.journals_dir()) else {
        return Ok(0);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(mut journal) = serde_json::from_str::<InstallJournal>(&raw) else {
            continue;
        };
        if matches!(
            journal.phase,
            JournalPhase::Committed | JournalPhase::Aborted
        ) {
            continue;
        }
        // Clean owned staging directory and abort uncommitted transaction so previous pointer stays intact.
        let staging = layout.staging_dir(journal.staging_job_id);
        if staging.exists() {
            let _ = fs::remove_dir_all(&staging);
        }
        journal.transition(layout, JournalPhase::Aborted)?;
        recovered += 1;
    }
    Ok(recovered)
}

/// Computes lowercase SHA-256 hex digest of a file using bounded streaming reads.
pub fn sha256_file(path: &Path) -> LauncherResult<String> {
    let mut f = File::open(path)
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.hash_file_open_failed", true))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f
            .read(&mut buf)
            .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.hash_read_failed", true))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

#[derive(Clone, Debug)]
pub struct DownloadRequest {
    pub url: String,
    pub dest_path: PathBuf,
    pub expected_sha256: String,
    pub expected_size: Option<u64>,
    pub allow_http_localhost_for_tests: bool,
}

#[derive(Clone, Debug)]
pub struct DownloadResult {
    pub bytes_received: u64,
    pub bytes_verified: u64,
    pub sha256: String,
    pub resumed: bool,
}

/// Streams a download to `<dest>.part` with optional HTTP Range resume, ETag check,
/// cancellation, bounded retries, and mandatory SHA-256 verification before atomic rename.
pub async fn download_verified<F>(
    req: &DownloadRequest,
    cancel: CancellationToken,
    mut on_progress: F,
) -> LauncherResult<DownloadResult>
where
    F: FnMut(u64, u64),
{
    let parsed = url::Url::parse(&req.url)
        .map_err(|_| LauncherError::new(ErrorCode::SignatureInvalid, "error.bad_url", false))?;
    let is_local_test = req.allow_http_localhost_for_tests
        && parsed.scheme() == "http"
        && matches!(parsed.host_str(), Some("127.0.0.1") | Some("localhost"));
    if parsed.scheme() != "https" && !is_local_test {
        return Err(LauncherError::new(
            ErrorCode::SignatureInvalid,
            "error.insecure_url_scheme",
            false,
        ));
    }

    if let Some(parent) = req.dest_path.parent() {
        tokio::fs::create_dir_all(parent).await.map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.download_dir_failed", true)
        })?;
    }

    let part_path = req.dest_path.with_extension("part");
    let etag_path = req.dest_path.with_extension("part.etag");
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()
        .map_err(|_| {
            LauncherError::new(ErrorCode::NetworkTimeout, "error.http_client_failed", true)
        })?;

    let mut attempt = 0u32;
    let max_attempts = 3u32;
    let mut resumed_any = false;

    let total_received = loop {
        attempt += 1;
        if cancel.is_cancelled() {
            return Err(LauncherError::new(
                ErrorCode::Cancelled,
                "error.cancelled",
                true,
            ));
        }

        let existing_len = tokio::fs::metadata(&part_path)
            .await
            .map(|m| m.len())
            .unwrap_or(0);
        let saved_etag = tokio::fs::read_to_string(&etag_path).await.ok();

        let mut builder = client.get(&req.url);
        if existing_len > 0 {
            builder = builder.header(reqwest::header::RANGE, format!("bytes={existing_len}-"));
            if let Some(ref etag) = saved_etag {
                builder = builder.header(reqwest::header::IF_RANGE, etag.trim());
            }
        }

        let resp = match tokio::select! {
            _ = cancel.cancelled() => {
                return Err(LauncherError::new(ErrorCode::Cancelled, "error.cancelled", true));
            }
            r = builder.send() => r,
        } {
            Ok(r) => r,
            Err(_) if attempt < max_attempts => {
                tokio::time::sleep(std::time::Duration::from_millis(200 * u64::from(attempt)))
                    .await;
                continue;
            }
            Err(_) => {
                return Err(LauncherError::new(
                    ErrorCode::NetworkTimeout,
                    "error.download_network_failed",
                    true,
                ));
            }
        };

        let status = resp.status();
        let new_etag = resp
            .headers()
            .get(reqwest::header::ETAG)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        let (append, mut received) = if status == reqwest::StatusCode::PARTIAL_CONTENT
            && existing_len > 0
        {
            // Check ETag consistency if both present.
            let etag_ok = match (&saved_etag, &new_etag) {
                (Some(old), Some(cur)) => old.trim() == cur.trim(),
                _ => true,
            };
            if etag_ok {
                resumed_any = true;
                (true, existing_len)
            } else {
                // Server object changed; restart cleanly from 0.
                let _ = tokio::fs::remove_file(&part_path).await;
                let _ = tokio::fs::remove_file(&etag_path).await;
                (false, 0)
            }
        } else if status.is_success() {
            // 200 OK replaces any partial file safely.
            let _ = tokio::fs::remove_file(&part_path).await;
            (false, 0)
        } else if status.is_server_error() && attempt < max_attempts {
            tokio::time::sleep(std::time::Duration::from_millis(200 * u64::from(attempt))).await;
            continue;
        } else {
            return Err(LauncherError::new(
                ErrorCode::ServerUnreachable,
                "error.download_http_status",
                true,
            )
            .with_ctx("status", status.as_u16().to_string()));
        };

        if let Some(ref etag) = new_etag {
            let _ = tokio::fs::write(&etag_path, etag).await;
        }

        let mut file = tokio::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .append(append)
            .truncate(!append)
            .open(&part_path)
            .await
            .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.part_open_failed", true))?;

        let mut stream = resp.bytes_stream();
        let mut stream_err = false;
        while let Some(chunk_res) = tokio::select! {
            _ = cancel.cancelled() => {
                let _ = file.flush().await;
                return Err(LauncherError::new(ErrorCode::Cancelled, "error.cancelled", true));
            }
            c = stream.next() => c,
        } {
            match chunk_res {
                Ok(chunk) => {
                    file.write_all(&chunk).await.map_err(|_| {
                        LauncherError::new(ErrorCode::DiskFull, "error.part_write_failed", true)
                    })?;
                    received += chunk.len() as u64;
                    on_progress(received, req.expected_size.unwrap_or(0));
                }
                Err(_) => {
                    stream_err = true;
                    break;
                }
            }
        }
        file.flush().await.map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.part_flush_failed", true)
        })?;
        drop(file);

        if stream_err {
            if attempt < max_attempts {
                tokio::time::sleep(std::time::Duration::from_millis(200 * u64::from(attempt)))
                    .await;
                continue;
            }
            return Err(LauncherError::new(
                ErrorCode::NetworkTimeout,
                "error.download_stream_interrupted",
                true,
            ));
        }
        break received;
    };

    if let Some(exp) = req.expected_size {
        if total_received != exp {
            return Err(LauncherError::new(
                ErrorCode::ChecksumMismatch,
                "error.download_size_mismatch",
                true,
            )
            .with_hint("repair"));
        }
    }

    let actual_sha = sha256_file(&part_path)?;
    if !actual_sha.eq_ignore_ascii_case(&req.expected_sha256) {
        let _ = tokio::fs::remove_file(&part_path).await;
        let _ = tokio::fs::remove_file(&etag_path).await;
        return Err(LauncherError::new(
            ErrorCode::ChecksumMismatch,
            "error.checksum_mismatch",
            true,
        )
        .with_hint("repair"));
    }

    tokio::fs::rename(&part_path, &req.dest_path)
        .await
        .map_err(|_| {
            LauncherError::new(ErrorCode::Unknown, "error.download_commit_failed", true)
        })?;
    let _ = tokio::fs::remove_file(&etag_path).await;

    Ok(DownloadResult {
        bytes_received: total_received,
        bytes_verified: total_received,
        sha256: actual_sha,
        resumed: resumed_any,
    })
}

/// Safe ZIP extractor preventing Zip Slip, drive letters, symlinks, case-insensitive collisions,
/// excessive file counts, and decompression bombs.
pub fn extract_zip_safe(archive_path: &Path, dest_dir: &Path) -> LauncherResult<usize> {
    fs::create_dir_all(dest_dir)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.extract_dir_failed", false))?;
    let file = File::open(archive_path).map_err(|_| {
        LauncherError::new(ErrorCode::ArchiveUnsafe, "error.archive_open_failed", false)
    })?;
    let mut archive = zip::ZipArchive::new(file).map_err(|_| {
        LauncherError::new(ErrorCode::ArchiveUnsafe, "error.archive_invalid", false)
    })?;

    if archive.len() > MAX_ARCHIVE_FILES {
        return Err(LauncherError::new(
            ErrorCode::ArchiveUnsafe,
            "error.archive_too_many_files",
            false,
        ));
    }

    let mut seen_lower: HashSet<String> = HashSet::new();
    let mut total_written: u64 = 0;
    let mut extracted_count: usize = 0;

    for idx in 0..archive.len() {
        let mut entry = archive.by_index(idx).map_err(|_| {
            LauncherError::new(ErrorCode::ArchiveUnsafe, "error.archive_entry_error", false)
        })?;

        // Block Unix symlinks (mode 0o120000).
        if let Some(mode) = entry.unix_mode() {
            if (mode & 0o170000) == 0o120000 {
                return Err(LauncherError::new(
                    ErrorCode::ArchiveUnsafe,
                    "error.archive_symlink_blocked",
                    false,
                ));
            }
        }

        let raw_name = entry.name().to_string();
        if raw_name.contains(':') || raw_name.starts_with('/') || raw_name.starts_with('\\') {
            return Err(LauncherError::new(
                ErrorCode::ArchiveUnsafe,
                "error.archive_absolute_path",
                false,
            ));
        }

        let rel_path = Path::new(&raw_name);
        for comp in rel_path.components() {
            match comp {
                Component::Normal(_) => {}
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(LauncherError::new(
                        ErrorCode::ArchiveUnsafe,
                        "error.archive_path_traversal",
                        false,
                    ));
                }
            }
        }

        let normalized_lower = raw_name.replace('\\', "/").to_ascii_lowercase();
        if !entry.is_dir() && !seen_lower.insert(normalized_lower) {
            return Err(LauncherError::new(
                ErrorCode::ArchiveUnsafe,
                "error.archive_case_collision",
                false,
            ));
        }

        let out_path = dest_dir.join(rel_path);
        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|_| {
                LauncherError::new(ErrorCode::DiskFull, "error.extract_mkdir_failed", false)
            })?;
            continue;
        }

        let compressed = entry.compressed_size().max(1);
        let declared = entry.size();
        if declared / compressed > MAX_ARCHIVE_RATIO && declared > 1024 * 1024 {
            return Err(LauncherError::new(
                ErrorCode::ArchiveUnsafe,
                "error.archive_bomb_ratio",
                false,
            ));
        }

        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).map_err(|_| {
                LauncherError::new(ErrorCode::DiskFull, "error.extract_mkdir_failed", false)
            })?;
        }
        let mut out_file = File::create(&out_path).map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.extract_create_failed", false)
        })?;
        let mut buf = [0u8; 32 * 1024];
        let mut entry_written: u64 = 0;
        loop {
            let n = entry.read(&mut buf).map_err(|_| {
                LauncherError::new(ErrorCode::ArchiveUnsafe, "error.archive_read_failed", false)
            })?;
            if n == 0 {
                break;
            }
            entry_written += n as u64;
            total_written += n as u64;
            if total_written > MAX_ARCHIVE_EXTRACTED_BYTES {
                let _ = fs::remove_file(&out_path);
                return Err(LauncherError::new(
                    ErrorCode::ArchiveUnsafe,
                    "error.archive_size_limit",
                    false,
                ));
            }
            if entry_written / compressed > MAX_ARCHIVE_RATIO && entry_written > 1024 * 1024 {
                let _ = fs::remove_file(&out_path);
                return Err(LauncherError::new(
                    ErrorCode::ArchiveUnsafe,
                    "error.archive_bomb_ratio",
                    false,
                ));
            }
            out_file.write_all(&buf[..n]).map_err(|_| {
                LauncherError::new(ErrorCode::DiskFull, "error.extract_write_failed", false)
            })?;
        }
        extracted_count += 1;
    }

    Ok(extracted_count)
}

fn dir_file_count(dir: &Path) -> usize {
    if !dir.exists() {
        return 0;
    }
    let mut count = 0;
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                count += dir_file_count(&p);
            } else {
                count += 1;
            }
        }
    }
    count
}

/// Counts user saves files across all instances so GC guarantees they are never touched.
pub fn count_all_save_files(layout: &DataLayout) -> usize {
    let mut total = 0;
    let Ok(entries) = fs::read_dir(layout.instances_dir()) else {
        return 0;
    };
    for e in entries.flatten() {
        total += dir_file_count(&e.path().join("game").join("saves"));
    }
    total
}

/// Mark-and-sweep GC preview over immutable `objects/` and orphaned `staging/`.
/// NEVER touches `instances/*/game/saves/` or any pinned object hash.
pub fn preview_cache_gc(layout: &DataLayout, pinned_hashes: &HashSet<String>) -> CachePreview {
    let mut reclaimable_bytes = 0u64;
    let mut file_count = 0usize;

    if let Ok(entries) = fs::read_dir(layout.objects_dir()) {
        for e in entries.flatten() {
            let p = e.path();
            if !p.is_file() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            if !pinned_hashes.contains(&name) {
                if let Ok(m) = p.metadata() {
                    reclaimable_bytes += m.len();
                    file_count += 1;
                }
            }
        }
    }

    CachePreview {
        preview_id: Uuid::new_v4(),
        reclaimable_bytes,
        file_count,
        excluded_saves_count: count_all_save_files(layout),
        generated_at: Utc::now(),
    }
}

/// Removes unpinned managed files from `objects/`. User saves are untouched by construction.
pub fn run_cache_gc(
    layout: &DataLayout,
    pinned_hashes: &HashSet<String>,
) -> LauncherResult<CacheCleanupResult> {
    let mut removed_files = 0usize;
    let mut freed_bytes = 0u64;

    let entries = match fs::read_dir(layout.objects_dir()) {
        Ok(e) => e,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Ok(CacheCleanupResult {
                removed_files: 0,
                freed_bytes: 0,
                saves_untouched: true,
            });
        }
        Err(_) => {
            return Err(LauncherError::new(
                ErrorCode::Unknown,
                "error.gc_read_failed",
                true,
            ));
        }
    };

    for e in entries.flatten() {
        let p = e.path();
        if !p.is_file() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        if pinned_hashes.contains(&name) {
            continue;
        }
        let size = p.metadata().map(|m| m.len()).unwrap_or(0);
        if fs::remove_file(&p).is_ok() {
            removed_files += 1;
            freed_bytes += size;
        }
    }

    Ok(CacheCleanupResult {
        removed_files,
        freed_bytes,
        saves_untouched: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[test]
    fn journal_recovery_and_lock_conflict() {
        let dir = tempfile::tempdir().unwrap();
        let layout = DataLayout::new(dir.path()).unwrap();

        let _lock = InstanceLock::try_acquire(&layout.locks_dir(), "inst-1").unwrap();
        let second = InstanceLock::try_acquire(&layout.locks_dir(), "inst-1");
        assert_eq!(second.err().unwrap().code, ErrorCode::InstallConflict);

        let job_id = Uuid::new_v4();
        fs::create_dir_all(layout.staging_dir(job_id)).unwrap();
        fs::write(layout.staging_dir(job_id).join("partial.bin"), b"junk").unwrap();

        let mut j = InstallJournal::new(Uuid::new_v4(), "native", Some("v1".into()), "v2", job_id);
        j.transition(&layout, JournalPhase::Fetched).unwrap();

        let recovered = recover_incomplete_transactions(&layout).unwrap();
        assert_eq!(recovered, 1);
        assert!(!layout.staging_dir(job_id).exists());
    }

    #[test]
    fn gc_preserves_pinned_and_saves() {
        let dir = tempfile::tempdir().unwrap();
        let layout = DataLayout::new(dir.path()).unwrap();
        let game = layout.ensure_instance_dirs(Uuid::new_v4()).unwrap();
        let save_file = game.join("saves").join("world.dat");
        fs::write(&save_file, b"important-world-save").unwrap();

        fs::write(layout.object_path("keephash"), b"123456").unwrap();
        fs::write(layout.object_path("dropha"), b"abcdef").unwrap();

        let mut pinned = HashSet::new();
        pinned.insert("keephash".to_string());

        let preview = preview_cache_gc(&layout, &pinned);
        assert_eq!(preview.file_count, 1);
        assert_eq!(preview.reclaimable_bytes, 6);
        assert_eq!(preview.excluded_saves_count, 1);

        let res = run_cache_gc(&layout, &pinned).unwrap();
        assert_eq!(res.removed_files, 1);
        assert_eq!(res.freed_bytes, 6);
        assert!(layout.object_path("keephash").exists());
        assert!(!layout.object_path("dropha").exists());
        assert_eq!(fs::read(&save_file).unwrap(), b"important-world-save");
    }

    #[test]
    fn schema_ahead_rejected_read_only() {
        let dir = tempfile::tempdir().unwrap();
        let layout = DataLayout::new(dir.path()).unwrap();
        let cfg = layout.root.join("settings.json");
        fs::write(&cfg, r#"{"schema": 99}"#).unwrap();
        let err = read_and_check_schema(&cfg, 1, &layout.backups_dir()).unwrap_err();
        assert_eq!(err.code, ErrorCode::VersionUnsupported);
    }

    #[test]
    fn safe_zip_blocks_traversal_and_extracts_clean_archive() {
        let dir = tempfile::tempdir().unwrap();
        let bad_zip = dir.path().join("bad.zip");
        {
            let f = File::create(&bad_zip).unwrap();
            let mut w = zip::ZipWriter::new(f);
            w.start_file("../escape.txt", zip::write::SimpleFileOptions::default())
                .unwrap();
            w.write_all(b"evil").unwrap();
            w.finish().unwrap();
        }
        let err = extract_zip_safe(&bad_zip, &dir.path().join("out-bad")).unwrap_err();
        assert_eq!(err.code, ErrorCode::ArchiveUnsafe);
        assert!(!dir.path().join("escape.txt").exists());

        let good_zip = dir.path().join("good.zip");
        {
            let f = File::create(&good_zip).unwrap();
            let mut w = zip::ZipWriter::new(f);
            w.start_file("sub/hello.txt", zip::write::SimpleFileOptions::default())
                .unwrap();
            w.write_all(b"hello is7mc").unwrap();
            w.finish().unwrap();
        }
        let out = dir.path().join("out-good");
        let n = extract_zip_safe(&good_zip, &out).unwrap();
        assert_eq!(n, 1);
        assert_eq!(
            fs::read_to_string(out.join("sub/hello.txt")).unwrap(),
            "hello is7mc"
        );
    }

    #[tokio::test]
    async fn download_verified_clean_and_checksum_mismatch() {
        let payload = b"IS7MC verified payload bytes";
        let expected_sha = hex::encode(Sha256::digest(payload));

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            for _ in 0..2 {
                let (mut sock, _) = listener.accept().await.unwrap();
                let mut buf = [0u8; 1024];
                let _ = tokio::io::AsyncReadExt::read(&mut sock, &mut buf).await;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nETag: \"v1\"\r\nConnection: close\r\n\r\n",
                    payload.len()
                );
                let _ = tokio::io::AsyncWriteExt::write_all(&mut sock, resp.as_bytes()).await;
                let _ = tokio::io::AsyncWriteExt::write_all(&mut sock, payload).await;
            }
        });

        let dir = tempfile::tempdir().unwrap();
        let ok_res = download_verified(
            &DownloadRequest {
                url: format!("http://{addr}/ok"),
                dest_path: dir.path().join("ok.bin"),
                expected_sha256: expected_sha,
                expected_size: Some(payload.len() as u64),
                allow_http_localhost_for_tests: true,
            },
            CancellationToken::new(),
            |_, _| {},
        )
        .await
        .unwrap();
        assert_eq!(ok_res.bytes_verified, payload.len() as u64);

        let bad_err = download_verified(
            &DownloadRequest {
                url: format!("http://{addr}/bad"),
                dest_path: dir.path().join("bad.bin"),
                expected_sha256: "0".repeat(64),
                expected_size: Some(payload.len() as u64),
                allow_http_localhost_for_tests: true,
            },
            CancellationToken::new(),
            |_, _| {},
        )
        .await
        .unwrap_err();
        assert_eq!(bad_err.code, ErrorCode::ChecksumMismatch);

        let _ = server.await;
    }
}
