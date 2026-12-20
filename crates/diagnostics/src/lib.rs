//! Privacy-minimum diagnostics, deterministic secret/path/chat redaction, and opt-in zip export.

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::sync::OnceLock;

use chrono::Utc;
use launcher_contracts::{
    DiagnosticsExportResult, ErrorCode, LauncherError, LauncherResult, PlatformInfo,
};
use regex::Regex;
use serde::Serialize;

pub const MAX_DIAGNOSTIC_LOG_BYTES: usize = 512 * 1024; // 512 KiB per log
pub const MAX_EXPORT_BYTES: usize = 5 * 1024 * 1024; // 5 MiB cap

struct Redactors {
    bearer: Regex,
    jwt: Regex,
    kv_secret: Regex,
    win_user_path: Regex,
    unix_user_path: Regex,
    chat_line: Regex,
    ipv4: Regex,
}

fn redactors() -> &'static Redactors {
    static CELL: OnceLock<Redactors> = OnceLock::new();
    CELL.get_or_init(|| Redactors {
        bearer: Regex::new(r"(?i)Bearer\s+[A-Za-z0-9._\-+/=]+").unwrap_or_else(|_| unreachable!()),
        jwt: Regex::new(r"\beyJ[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{4,}\b")
            .unwrap_or_else(|_| unreachable!()),
        kv_secret: Regex::new(
            r#"(?i)(access_?token|refresh_?token|client_?secret|xsts_?token|password|authorization)(\s*[:=]\s*"?)([^\s"',}]+)"#,
        )
        .unwrap_or_else(|_| unreachable!()),
        win_user_path: Regex::new(r"(?i)[A-Z]:\\Users\\[^\\/:*?<>|\r\n]+")
            .unwrap_or_else(|_| unreachable!()),
        unix_user_path: Regex::new(r"/(?:home|Users)/[^/\s:]+")
            .unwrap_or_else(|_| unreachable!()),
        chat_line: Regex::new(r"\[CHAT\]\s+.*").unwrap_or_else(|_| unreachable!()),
        ipv4: Regex::new(r"\b(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)\b")
            .unwrap_or_else(|_| unreachable!()),
    })
}

/// Redacts tokens, JWTs, credentials, personal OS paths, chat contents, IPs, and known usernames.
pub fn redact_text(input: &str, known_names: &[String]) -> (String, usize) {
    let r = redactors();
    let mut count = 0usize;

    let mut out = r
        .bearer
        .replace_all(input, |_: &regex::Captures<'_>| {
            count += 1;
            "Bearer [REDACTED]".to_string()
        })
        .into_owned();

    out = r
        .jwt
        .replace_all(&out, |_: &regex::Captures<'_>| {
            count += 1;
            "[JWT_REDACTED]".to_string()
        })
        .into_owned();

    out = r
        .kv_secret
        .replace_all(&out, |caps: &regex::Captures<'_>| {
            count += 1;
            format!("{}{}[REDACTED]", &caps[1], &caps[2])
        })
        .into_owned();

    out = r
        .win_user_path
        .replace_all(&out, |_: &regex::Captures<'_>| {
            count += 1;
            r"<USER_HOME>".to_string()
        })
        .into_owned();

    out = r
        .unix_user_path
        .replace_all(&out, |_: &regex::Captures<'_>| {
            count += 1;
            "<USER_HOME>".to_string()
        })
        .into_owned();

    out = r
        .chat_line
        .replace_all(&out, |_: &regex::Captures<'_>| {
            count += 1;
            "[CHAT] [REDACTED]".to_string()
        })
        .into_owned();

    out = r
        .ipv4
        .replace_all(&out, |caps: &regex::Captures<'_>| {
            let ip = &caps[0];
            if ip == "127.0.0.1" {
                ip.to_string()
            } else {
                count += 1;
                "[IP_REDACTED]".to_string()
            }
        })
        .into_owned();

    for name in known_names {
        let trimmed = name.trim();
        if trimmed.len() >= 3 && out.contains(trimmed) {
            out = out.replace(trimmed, "[PLAYER]");
            count += 1;
        }
    }

    (out, count)
}

#[derive(Serialize)]
struct DiagSummary {
    export_id: String,
    exported_at: String,
    launcher_version: String,
    platform: PlatformInfo,
    redacted_items: usize,
}

/// Exports a sanitized diagnostic archive ONLY when user consent is explicitly `true`.
pub fn export_diagnostics_zip(
    consent: bool,
    exports_dir: &Path,
    logs_dir: &Path,
    launcher_version: &str,
    known_names: &[String],
) -> LauncherResult<DiagnosticsExportResult> {
    if !consent {
        return Err(LauncherError::new(
            ErrorCode::AuthDenied,
            "error.diagnostics_consent_required",
            true,
        ));
    }

    fs::create_dir_all(exports_dir)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.export_dir_failed", true))?;

    let export_id = format!("diag-{}", Utc::now().format("%Y%m%d-%H%M%S"));
    let file_name = format!("{export_id}.zip");
    let zip_path = exports_dir.join(&file_name);

    let file = File::create(&zip_path)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.export_create_failed", true))?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let mut total_redacted = 0usize;
    let mut total_log_bytes = 0usize;

    if let Ok(entries) = fs::read_dir(logs_dir) {
        for e in entries.flatten() {
            if total_log_bytes >= MAX_EXPORT_BYTES {
                break;
            }
            let p = e.path();
            if !p.is_file() {
                continue;
            }
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
            if ext != "log" && ext != "txt" {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&p) else {
                continue;
            };
            let slice = if raw.len() > MAX_DIAGNOSTIC_LOG_BYTES {
                &raw[raw.len() - MAX_DIAGNOSTIC_LOG_BYTES..]
            } else {
                &raw
            };
            let (clean, n) = redact_text(slice, known_names);
            total_redacted += n;
            total_log_bytes += clean.len();
            let entry_name = format!(
                "logs/{}",
                p.file_name().unwrap_or_default().to_string_lossy()
            );
            if zip.start_file(entry_name, opts).is_ok() {
                let _ = zip.write_all(clean.as_bytes());
            }
        }
    }

    let summary = DiagSummary {
        export_id: export_id.clone(),
        exported_at: Utc::now().to_rfc3339(),
        launcher_version: launcher_version.to_string(),
        platform: PlatformInfo::current(),
        redacted_items: total_redacted,
    };
    let summary_json = serde_json::to_vec_pretty(&summary).map_err(|_| {
        LauncherError::new(ErrorCode::Unknown, "error.export_serialize_failed", false)
    })?;
    zip.start_file("summary.json", opts)
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.export_write_failed", false))?;
    zip.write_all(&summary_json)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.export_write_failed", false))?;
    zip.finish().map_err(|_| {
        LauncherError::new(ErrorCode::DiskFull, "error.export_finish_failed", false)
    })?;

    let bytes_written = fs::metadata(&zip_path).map(|m| m.len()).unwrap_or(0);
    Ok(DiagnosticsExportResult {
        export_id,
        file_name,
        bytes_written,
        redacted_items: total_redacted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_tokens_paths_chat_and_ips() {
        let sample = concat!(
            "Authorization: Bearer abc.def.ghi\n",
            "token=eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3OCJ9.sig12345\n",
            "access_token=\"secret123\"\n",
            "path=C:\\Users\\Alice\\AppData\\Local\\IS7MC\n",
            "[CHAT] Hello secret world\n",
            "remote=192.168.1.42 player=SecretName\n",
        );
        let (clean, n) = redact_text(sample, &["SecretName".to_string()]);
        assert!(n >= 5);
        assert!(!clean.contains("abc.def.ghi"));
        assert!(!clean.contains("sig12345"));
        assert!(!clean.contains("secret123"));
        assert!(!clean.contains("Alice"));
        assert!(!clean.contains("Hello secret world"));
        assert!(!clean.contains("192.168.1.42"));
        assert!(!clean.contains("SecretName"));
    }

    #[test]
    fn export_requires_explicit_consent() {
        let dir = tempfile::tempdir().unwrap();
        let err = export_diagnostics_zip(
            false,
            &dir.path().join("exports"),
            &dir.path().join("logs"),
            "0.1.0",
            &[],
        )
        .unwrap_err();
        assert_eq!(err.code, ErrorCode::AuthDenied);

        fs::create_dir_all(dir.path().join("logs")).unwrap();
        fs::write(
            dir.path().join("logs/app.log"),
            "access_token=topsecret\nC:\\Users\\Bob\\file.txt\n",
        )
        .unwrap();
        let ok = export_diagnostics_zip(
            true,
            &dir.path().join("exports"),
            &dir.path().join("logs"),
            "0.1.0",
            &["Bob".to_string()],
        )
        .unwrap();
        assert!(ok.bytes_written > 0);
        assert!(ok.redacted_items >= 2);
    }
}
