//! Game settings the launcher manages in `key:value` files (`options.txt` and Horizon's),
//! merged so that what the player changes in-game survives the next launch.
//!
//! A sidecar `<file>.is7-applied` remembers what the launcher last asked for. A key is
//! written when the file lacks it, or when the launcher's wish for it has changed since
//! then (another preset or module switch). Otherwise whatever the file holds stays.

use std::collections::{BTreeMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};

const RECORD_SUFFIX: &str = ".is7-applied";

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

/// Whether [`sync`] has written `path` before.
pub fn is_managed(path: &Path) -> bool {
    beside(path, RECORD_SUFFIX).is_file()
}

/// A missing file is empty; any other failure must not end in the file being replaced.
fn read_or_empty(path: &Path) -> io::Result<String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e),
    }
}

fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = beside(path, ".is7-tmp");
    std::fs::write(&tmp, content)?;
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

fn parse(text: &str) -> BTreeMap<&str, &str> {
    text.lines()
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| (key.trim(), value))
        .collect()
}

/// `existing` with the keys that must change replaced or appended; every other line,
/// and the line order, stays.
fn merge(
    existing: &str,
    wanted: &BTreeMap<&str, String>,
    applied: &BTreeMap<&str, &str>,
) -> String {
    let changed = |key: &str, value: &str| applied.get(key).copied() != Some(value);
    let mut present = HashSet::new();
    let mut lines = Vec::new();
    for line in existing.lines() {
        if let Some((key, _)) = line.split_once(':') {
            if let Some((key, value)) = wanted.get_key_value(key.trim()) {
                present.insert(*key);
                if changed(key, value) {
                    lines.push(format!("{key}:{value}"));
                    continue;
                }
            }
        }
        lines.push(line.to_string());
    }
    for (key, value) in wanted {
        if !present.contains(key) {
            lines.push(format!("{key}:{value}"));
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Brings `path` up to date with `wanted` without undoing the player's own changes.
pub fn sync(path: &Path, wanted: &BTreeMap<&str, String>) -> io::Result<()> {
    let existing = read_or_empty(path)?;
    let record_path = beside(path, RECORD_SUFFIX);
    // An unreadable record only means the launcher's values are written once more.
    let record = std::fs::read_to_string(&record_path).unwrap_or_default();
    let mut applied = parse(&record);

    let merged = merge(&existing, wanted, &applied);
    if merged != existing {
        write_atomic(path, &merged)?;
    }

    applied.extend(wanted.iter().map(|(k, v)| (*k, v.as_str())));
    let updated: String = applied.iter().map(|(k, v)| format!("{k}:{v}\n")).collect();
    if updated != record {
        write_atomic(&record_path, &updated)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wanted(pairs: &[(&'static str, &str)]) -> BTreeMap<&'static str, String> {
        pairs.iter().map(|(k, v)| (*k, v.to_string())).collect()
    }

    #[test]
    fn in_game_changes_survive_until_the_launcher_changes_its_mind() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("options.txt");
        std::fs::write(&path, "fov:0.5\nlowFire:0\n").unwrap();
        let read = || std::fs::read_to_string(&path).unwrap();

        assert!(!is_managed(&path));
        let preset = wanted(&[("lowFire", "40"), ("hudFps", "true")]);
        sync(&path, &preset).unwrap();
        assert_eq!(read(), "fov:0.5\nlowFire:40\nhudFps:true\n");
        assert!(is_managed(&path));

        // The player turns things down in-game; the next launch keeps that.
        std::fs::write(&path, "fov:0.5\nlowFire:20\nhudFps:false\n").unwrap();
        sync(&path, &preset).unwrap();
        assert_eq!(read(), "fov:0.5\nlowFire:20\nhudFps:false\n");

        // A changed wish is written; the untouched one still stays the player's.
        sync(&path, &wanted(&[("lowFire", "0"), ("hudFps", "true")])).unwrap();
        assert_eq!(read(), "fov:0.5\nlowFire:0\nhudFps:false\n");

        // A key the game dropped comes back.
        std::fs::write(&path, "fov:0.5\n").unwrap();
        sync(&path, &wanted(&[("lowFire", "0")])).unwrap();
        assert_eq!(read(), "fov:0.5\nlowFire:0\n");
    }

    #[test]
    fn an_unreadable_settings_file_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("options.txt");
        std::fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        assert!(sync(&path, &wanted(&[("lowFire", "40")])).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), [0xff, 0xfe, 0x00]);
    }
}
