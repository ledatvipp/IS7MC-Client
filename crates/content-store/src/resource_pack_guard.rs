//! Fast, non-destructive central-directory security auditor for Minecraft resource packs.
//! Scans `<game_dir>/resourcepacks/*.zip` and `<game_dir>/downloads/` without modifying or
//! deleting any user files.

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use zip::ZipArchive;

pub const MAX_PACK_ENTRIES: usize = 25_000;
pub const MAX_PACK_UNCOMPRESSED_BYTES: u64 = 1_073_741_824; // 1 GiB
pub const MAX_PACK_COMPRESSION_RATIO: u64 = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackAuditStatus {
    Valid,
    UnsafePath(String),
    ZipBomb,
    TooManyEntries(usize),
    InvalidArchive,
    MissingMcmeta,
}

impl PackAuditStatus {
    pub fn is_security_risk(&self) -> bool {
        matches!(
            self,
            Self::UnsafePath(_) | Self::ZipBomb | Self::TooManyEntries(_) | Self::InvalidArchive
        )
    }
}

#[derive(Clone, Debug)]
pub struct PackAuditEntry {
    pub path: PathBuf,
    pub status: PackAuditStatus,
}

#[derive(Clone, Debug, Default)]
pub struct ResourcePackAuditReport {
    pub entries: Vec<PackAuditEntry>,
}

impl ResourcePackAuditReport {
    pub fn unsafe_entries(&self) -> Vec<&PackAuditEntry> {
        self.entries
            .iter()
            .filter(|e| e.status.is_security_risk())
            .collect()
    }
}

fn is_unsafe_zip_entry_name(name: &str) -> bool {
    name.contains('\0')
        || name.starts_with('/')
        || name.starts_with('\\')
        || (name.len() >= 2
            && name.as_bytes()[1] == b':'
            && name.as_bytes()[0].is_ascii_alphabetic())
        || name.split(['/', '\\']).any(|seg| seg == "..")
}

/// Audits a single resource pack ZIP using central-directory metadata only (no extraction).
pub fn audit_resource_pack_zip(path: &Path) -> PackAuditStatus {
    let Ok(file) = File::open(path) else {
        return PackAuditStatus::InvalidArchive;
    };
    let Ok(mut zip) = ZipArchive::new(file) else {
        return PackAuditStatus::InvalidArchive;
    };
    if zip.len() > MAX_PACK_ENTRIES {
        return PackAuditStatus::TooManyEntries(zip.len());
    }
    let mut total_uncompressed: u64 = 0;
    let mut has_mcmeta = false;

    for i in 0..zip.len() {
        let Ok(entry) = zip.by_index_raw(i) else {
            return PackAuditStatus::InvalidArchive;
        };
        let name = entry.name();
        if is_unsafe_zip_entry_name(name) {
            return PackAuditStatus::UnsafePath(name.to_string());
        }
        let trimmed = name.trim_end_matches('/');
        if trimmed.eq_ignore_ascii_case("pack.mcmeta") {
            has_mcmeta = true;
        } else {
            let mut parts = trimmed.split(['/', '\\']);
            if let (Some(_root), Some(second), None) = (parts.next(), parts.next(), parts.next()) {
                if second.eq_ignore_ascii_case("pack.mcmeta") {
                    has_mcmeta = true;
                }
            }
        }
        let uncomp = entry.size();
        let comp = entry.compressed_size();
        match total_uncompressed.checked_add(uncomp) {
            Some(next) if next <= MAX_PACK_UNCOMPRESSED_BYTES => total_uncompressed = next,
            _ => return PackAuditStatus::ZipBomb,
        }
        if comp > 64 * 1024 && uncomp > comp.saturating_mul(MAX_PACK_COMPRESSION_RATIO) {
            return PackAuditStatus::ZipBomb;
        }
    }

    if !has_mcmeta {
        PackAuditStatus::MissingMcmeta
    } else {
        PackAuditStatus::Valid
    }
}

/// Scans `<game_dir>/resourcepacks/*.zip` and `<game_dir>/downloads/` (up to depth 2).
pub fn audit_instance_resource_packs(game_dir: &Path) -> ResourcePackAuditReport {
    let mut entries = Vec::new();

    let rp_dir = game_dir.join("resourcepacks");
    if let Ok(rd) = fs::read_dir(&rp_dir) {
        for item in rd.flatten() {
            let p = item.path();
            if p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("zip"))
                    .unwrap_or(false)
            {
                let status = audit_resource_pack_zip(&p);
                entries.push(PackAuditEntry { path: p, status });
            }
        }
    }

    let dl_dir = game_dir.join("downloads");
    if let Ok(rd) = fs::read_dir(&dl_dir) {
        for sub in rd.flatten() {
            let sp = sub.path();
            if sp.is_dir() {
                if let Ok(files) = fs::read_dir(&sp) {
                    for f in files.flatten() {
                        let fp = f.path();
                        if fp.is_file() {
                            let status = audit_resource_pack_zip(&fp);
                            entries.push(PackAuditEntry { path: fp, status });
                        }
                    }
                }
            }
        }
    }

    ResourcePackAuditReport { entries }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    fn write_zip(path: &Path, files: &[(&str, &[u8])]) {
        let mut w = zip::ZipWriter::new(File::create(path).unwrap());
        let opts = SimpleFileOptions::default();
        for (name, data) in files {
            w.start_file(*name, opts).unwrap();
            w.write_all(data).unwrap();
        }
        w.finish().unwrap();
    }

    #[test]
    fn accepts_valid_standard_and_root_wrapped_packs() {
        let dir = tempfile::tempdir().unwrap();
        let std_pack = dir.path().join("std.zip");
        write_zip(
            &std_pack,
            &[
                ("pack.mcmeta", b"{\"pack\":{\"pack_format\":46}}"),
                ("assets/minecraft/textures/block/dirt.png", b"png"),
            ],
        );
        assert_eq!(audit_resource_pack_zip(&std_pack), PackAuditStatus::Valid);

        let wrapped = dir.path().join("wrapped.zip");
        write_zip(&wrapped, &[("MyPack-v1/pack.mcmeta", b"{}")]);
        assert_eq!(audit_resource_pack_zip(&wrapped), PackAuditStatus::Valid);
    }

    #[test]
    fn flags_missing_mcmeta_without_treating_as_security_risk() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("empty.zip");
        write_zip(&p, &[("README.txt", b"hi")]);
        let st = audit_resource_pack_zip(&p);
        assert_eq!(st, PackAuditStatus::MissingMcmeta);
        assert!(!st.is_security_risk());
    }

    #[test]
    fn detects_path_traversal_and_absolute_paths() {
        let dir = tempfile::tempdir().unwrap();
        let trav = dir.path().join("trav.zip");
        write_zip(&trav, &[("../evil.txt", b"x"), ("pack.mcmeta", b"{}")]);
        assert!(matches!(
            audit_resource_pack_zip(&trav),
            PackAuditStatus::UnsafePath(_)
        ));

        let abs = dir.path().join("abs.zip");
        write_zip(&abs, &[("/etc/passwd", b"x")]);
        assert!(matches!(
            audit_resource_pack_zip(&abs),
            PackAuditStatus::UnsafePath(_)
        ));
    }

    #[test]
    fn detects_invalid_archive_and_instance_scan_preserves_files() {
        let dir = tempfile::tempdir().unwrap();
        let rp = dir.path().join("resourcepacks");
        fs::create_dir_all(&rp).unwrap();
        let bad = rp.join("corrupt.zip");
        fs::write(&bad, b"NOT_A_ZIP_DATA").unwrap();
        assert_eq!(
            audit_resource_pack_zip(&bad),
            PackAuditStatus::InvalidArchive
        );

        let report = audit_instance_resource_packs(dir.path());
        assert_eq!(report.entries.len(), 1);
        assert_eq!(report.unsafe_entries().len(), 1);
        assert!(bad.exists(), "auditor must never delete user files");
    }
}
