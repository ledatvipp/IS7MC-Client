//! Lossless uncompressed Minecraft Java / Horizon `servers.dat` NBT seeder.
//! Supports all standard NBT tags (`End=0`..`LongArray=12`) with strict recursion and length bounds
//! so existing player servers, icons, pack preferences, and hidden entries are preserved intact.

use std::fs;
use std::path::Path;

use launcher_contracts::{ErrorCode, LauncherError, LauncherResult};

pub const DEFAULT_IS7MC_SERVER_NAME: &str = "IS7MC Network";
pub const DEFAULT_IS7MC_SERVER_IP: &str = "is7mc.net";

const MAX_NBT_DEPTH: usize = 64;
const MAX_NBT_FILE_BYTES: usize = 8 * 1024 * 1024;
const MAX_NBT_ELEMENTS: usize = 100_000;

#[derive(Clone, Debug, PartialEq)]
enum NbtTag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<i8>),
    String(String),
    List { elem_type: u8, items: Vec<NbtTag> },
    Compound(Vec<(String, NbtTag)>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

impl NbtTag {
    fn id(&self) -> u8 {
        match self {
            Self::Byte(_) => 1,
            Self::Short(_) => 2,
            Self::Int(_) => 3,
            Self::Long(_) => 4,
            Self::Float(_) => 5,
            Self::Double(_) => 6,
            Self::ByteArray(_) => 7,
            Self::String(_) => 8,
            Self::List { .. } => 9,
            Self::Compound(_) => 10,
            Self::IntArray(_) => 11,
            Self::LongArray(_) => 12,
        }
    }

    fn get_compound_field(&self, key: &str) -> Option<&NbtTag> {
        if let Self::Compound(fields) = self {
            fields.iter().find(|(k, _)| k == key).map(|(_, v)| v)
        } else {
            None
        }
    }

    fn get_str(&self, key: &str) -> Option<&str> {
        match self.get_compound_field(key) {
            Some(NbtTag::String(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    fn is_hidden(&self) -> bool {
        match self.get_compound_field("hidden") {
            Some(NbtTag::Byte(b)) => *b != 0,
            Some(NbtTag::Short(n)) => *n != 0,
            Some(NbtTag::Int(n)) => *n != 0,
            Some(NbtTag::Long(n)) => *n != 0,
            _ => false,
        }
    }
}

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn read_bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        let slice = self.buf.get(self.pos..end)?;
        self.pos = end;
        Some(slice)
    }

    fn read_u8(&mut self) -> Option<u8> {
        Some(self.read_bytes(1)?[0])
    }

    fn read_i8(&mut self) -> Option<i8> {
        Some(self.read_u8()? as i8)
    }

    fn read_u16(&mut self) -> Option<u16> {
        let b = self.read_bytes(2)?;
        Some(u16::from_be_bytes([b[0], b[1]]))
    }

    fn read_i16(&mut self) -> Option<i16> {
        Some(self.read_u16()? as i16)
    }

    fn read_i32(&mut self) -> Option<i32> {
        let b = self.read_bytes(4)?;
        Some(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_i64(&mut self) -> Option<i64> {
        let b = self.read_bytes(8)?;
        Some(i64::from_be_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_f32(&mut self) -> Option<f32> {
        let b = self.read_bytes(4)?;
        Some(f32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_f64(&mut self) -> Option<f64> {
        let b = self.read_bytes(8)?;
        Some(f64::from_be_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_string(&mut self) -> Option<String> {
        let len = self.read_u16()? as usize;
        let bytes = self.read_bytes(len)?;
        Some(String::from_utf8_lossy(bytes).into_owned())
    }

    fn read_payload(&mut self, tag_id: u8, depth: usize) -> Option<NbtTag> {
        if depth > MAX_NBT_DEPTH {
            return None;
        }
        match tag_id {
            1 => Some(NbtTag::Byte(self.read_i8()?)),
            2 => Some(NbtTag::Short(self.read_i16()?)),
            3 => Some(NbtTag::Int(self.read_i32()?)),
            4 => Some(NbtTag::Long(self.read_i64()?)),
            5 => Some(NbtTag::Float(self.read_f32()?)),
            6 => Some(NbtTag::Double(self.read_f64()?)),
            7 => {
                let len = usize::try_from(self.read_i32()?).ok()?;
                if len > MAX_NBT_FILE_BYTES {
                    return None;
                }
                let raw = self.read_bytes(len)?;
                Some(NbtTag::ByteArray(raw.iter().map(|b| *b as i8).collect()))
            }
            8 => Some(NbtTag::String(self.read_string()?)),
            9 => {
                let elem_type = self.read_u8()?;
                let len = usize::try_from(self.read_i32()?).ok()?;
                if len > MAX_NBT_ELEMENTS {
                    return None;
                }
                if len > 0 && elem_type == 0 {
                    return None;
                }
                let mut items = Vec::with_capacity(len.min(1024));
                for _ in 0..len {
                    items.push(self.read_payload(elem_type, depth + 1)?);
                }
                Some(NbtTag::List { elem_type, items })
            }
            10 => {
                let mut fields = Vec::new();
                loop {
                    let field_type = self.read_u8()?;
                    if field_type == 0 {
                        break;
                    }
                    if fields.len() >= MAX_NBT_ELEMENTS {
                        return None;
                    }
                    let key = self.read_string()?;
                    let val = self.read_payload(field_type, depth + 1)?;
                    fields.push((key, val));
                }
                Some(NbtTag::Compound(fields))
            }
            11 => {
                let len = usize::try_from(self.read_i32()?).ok()?;
                if len > MAX_NBT_ELEMENTS {
                    return None;
                }
                let mut items = Vec::with_capacity(len.min(1024));
                for _ in 0..len {
                    items.push(self.read_i32()?);
                }
                Some(NbtTag::IntArray(items))
            }
            12 => {
                let len = usize::try_from(self.read_i32()?).ok()?;
                if len > MAX_NBT_ELEMENTS {
                    return None;
                }
                let mut items = Vec::with_capacity(len.min(1024));
                for _ in 0..len {
                    items.push(self.read_i64()?);
                }
                Some(NbtTag::LongArray(items))
            }
            _ => None,
        }
    }
}

fn read_named_root(bytes: &[u8]) -> Option<(String, NbtTag)> {
    if bytes.len() > MAX_NBT_FILE_BYTES {
        return None;
    }
    let mut r = Reader::new(bytes);
    let root_id = r.read_u8()?;
    if root_id != 10 {
        return None;
    }
    let name = r.read_string()?;
    let tag = r.read_payload(root_id, 0)?;
    Some((name, tag))
}

fn write_string(out: &mut Vec<u8>, s: &str) -> LauncherResult<()> {
    let bytes = s.as_bytes();
    let len = u16::try_from(bytes.len())
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.nbt_string_too_long", false))?;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(bytes);
    Ok(())
}

fn write_payload(out: &mut Vec<u8>, tag: &NbtTag) -> LauncherResult<()> {
    match tag {
        NbtTag::Byte(v) => out.push(*v as u8),
        NbtTag::Short(v) => out.extend_from_slice(&v.to_be_bytes()),
        NbtTag::Int(v) => out.extend_from_slice(&v.to_be_bytes()),
        NbtTag::Long(v) => out.extend_from_slice(&v.to_be_bytes()),
        NbtTag::Float(v) => out.extend_from_slice(&v.to_be_bytes()),
        NbtTag::Double(v) => out.extend_from_slice(&v.to_be_bytes()),
        NbtTag::ByteArray(items) => {
            let len = i32::try_from(items.len())
                .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.nbt_overflow", false))?;
            out.extend_from_slice(&len.to_be_bytes());
            out.extend(items.iter().map(|b| *b as u8));
        }
        NbtTag::String(s) => write_string(out, s)?,
        NbtTag::List { elem_type, items } => {
            out.push(*elem_type);
            let len = i32::try_from(items.len())
                .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.nbt_overflow", false))?;
            out.extend_from_slice(&len.to_be_bytes());
            for item in items {
                write_payload(out, item)?;
            }
        }
        NbtTag::Compound(fields) => {
            for (k, v) in fields {
                out.push(v.id());
                write_string(out, k)?;
                write_payload(out, v)?;
            }
            out.push(0); // TAG_End
        }
        NbtTag::IntArray(items) => {
            let len = i32::try_from(items.len())
                .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.nbt_overflow", false))?;
            out.extend_from_slice(&len.to_be_bytes());
            for v in items {
                out.extend_from_slice(&v.to_be_bytes());
            }
        }
        NbtTag::LongArray(items) => {
            let len = i32::try_from(items.len())
                .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.nbt_overflow", false))?;
            out.extend_from_slice(&len.to_be_bytes());
            for v in items {
                out.extend_from_slice(&v.to_be_bytes());
            }
        }
    }
    Ok(())
}

fn write_named_root(name: &str, tag: &NbtTag) -> LauncherResult<Vec<u8>> {
    let mut out = Vec::with_capacity(128);
    out.push(tag.id());
    write_string(&mut out, name)?;
    write_payload(&mut out, tag)?;
    Ok(out)
}

fn make_server_compound(name: &str, ip: &str) -> NbtTag {
    NbtTag::Compound(vec![
        ("name".to_string(), NbtTag::String(name.to_string())),
        ("ip".to_string(), NbtTag::String(ip.to_string())),
        ("hidden".to_string(), NbtTag::Byte(0)),
        ("acceptTextures".to_string(), NbtTag::Byte(1)),
    ])
}

/// Checks whether an existing server address already points to IS7MC (`is7mc.net` or `play.is7mc.net`).
pub fn matches_is7mc_host(existing_ip: &str, target_ip: &str) -> bool {
    let normalize = |raw: &str| {
        let trimmed = raw.trim().to_ascii_lowercase();
        trimmed
            .strip_suffix(":25565")
            .unwrap_or(&trimmed)
            .to_string()
    };
    let existing = normalize(existing_ip);
    let target = normalize(target_ip);
    existing == target || existing == "is7mc.net" || existing == "play.is7mc.net"
}

fn write_atomic_servers_dat(path: &Path, bytes: &[u8]) -> LauncherResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
        })?;
    }
    // Unique temp filename per process matches Horizon's `servers.dat_tmp.<pid>` pattern.
    let tmp = path.with_extension(format!("dat_tmp.{}", std::process::id()));
    fs::write(&tmp, bytes)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true))?;
    fs::rename(&tmp, path)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true))?;
    Ok(())
}

/// Ensures `servers.dat` inside `game_dir` includes `name` / `ip` as a visible entry.
/// - Creates `servers.dat` when missing (`Ok(true)`).
/// - Leaves existing corrupt files untouched (`Ok(false)`).
/// - Leaves file untouched when a visible IS7MC entry already exists (`Ok(false)`).
/// - Otherwise prepends the entry at index `0` preserving all existing servers and fields (`Ok(true)`).
pub fn ensure_default_server_entry(game_dir: &Path, name: &str, ip: &str) -> LauncherResult<bool> {
    let path = game_dir.join("servers.dat");
    if !path.exists() {
        let root = NbtTag::Compound(vec![(
            "servers".to_string(),
            NbtTag::List {
                elem_type: 10,
                items: vec![make_server_compound(name, ip)],
            },
        )]);
        let bytes = write_named_root("", &root)?;
        write_atomic_servers_dat(&path, &bytes)?;
        return Ok(true);
    }

    let raw = match fs::read(&path) {
        Ok(b) => b,
        Err(_) => return Ok(false),
    };
    let Some((root_name, mut root_tag)) = read_named_root(&raw) else {
        // Leave corrupt or unreadable servers.dat untouched so we never destroy user data.
        return Ok(false);
    };

    let NbtTag::Compound(ref mut fields) = root_tag else {
        return Ok(false);
    };

    if let Some((_, list_tag)) = fields.iter_mut().find(|(k, _)| k == "servers") {
        let NbtTag::List { elem_type, items } = list_tag else {
            return Ok(false);
        };
        if !items.is_empty() && *elem_type != 10 {
            return Ok(false);
        }
        let already_visible = items.iter().any(|entry| {
            !entry.is_hidden()
                && entry
                    .get_str("ip")
                    .map(|existing| matches_is7mc_host(existing, ip))
                    .unwrap_or(false)
        });
        if already_visible {
            return Ok(false);
        }
        *elem_type = 10;
        items.insert(0, make_server_compound(name, ip));
    } else {
        fields.push((
            "servers".to_string(),
            NbtTag::List {
                elem_type: 10,
                items: vec![make_server_compound(name, ip)],
            },
        ));
    }

    let bytes = write_named_root(&root_name, &root_tag)?;
    write_atomic_servers_dat(&path, &bytes)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_valid_nbt_servers_dat_when_missing() {
        let dir = tempfile::tempdir().unwrap();
        let changed = ensure_default_server_entry(
            dir.path(),
            DEFAULT_IS7MC_SERVER_NAME,
            DEFAULT_IS7MC_SERVER_IP,
        )
        .unwrap();
        assert!(changed);

        let bytes = fs::read(dir.path().join("servers.dat")).unwrap();
        // Exact uncompressed Java/Horizon NBT root header: TAG_Compound (10) + empty name len (0, 0).
        assert_eq!(&bytes[0..3], &[10, 0, 0]);
        let (root_name, root_tag) = read_named_root(&bytes).unwrap();
        assert_eq!(root_name, "");
        let Some(NbtTag::List {
            elem_type: 10,
            items,
        }) = root_tag.get_compound_field("servers")
        else {
            panic!("expected TAG_List of TAG_Compound");
        };
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].get_str("name"), Some("IS7MC Network"));
        assert_eq!(items[0].get_str("ip"), Some("is7mc.net"));
        assert!(!items[0].is_hidden());
        assert_eq!(
            items[0].get_compound_field("acceptTextures"),
            Some(&NbtTag::Byte(1))
        );
    }

    #[test]
    fn prepends_is7mc_preserving_existing_servers_icons_and_hidden_entries() {
        let dir = tempfile::tempdir().unwrap();
        let existing = NbtTag::Compound(vec![(
            "servers".to_string(),
            NbtTag::List {
                elem_type: 10,
                items: vec![
                    NbtTag::Compound(vec![
                        (
                            "name".to_string(),
                            NbtTag::String("Survival Friend".to_string()),
                        ),
                        (
                            "ip".to_string(),
                            NbtTag::String("mc.example.org".to_string()),
                        ),
                        (
                            "icon".to_string(),
                            NbtTag::String("iVBORw0KGgo=".to_string()),
                        ),
                        ("acceptTextures".to_string(), NbtTag::Byte(1)),
                        ("acceptedCodeOfConduct".to_string(), NbtTag::Int(42)),
                        ("hidden".to_string(), NbtTag::Byte(0)),
                    ]),
                    NbtTag::Compound(vec![
                        ("name".to_string(), NbtTag::String("QuickPlay".to_string())),
                        (
                            "ip".to_string(),
                            NbtTag::String("play.is7mc.net:25565".to_string()),
                        ),
                        ("hidden".to_string(), NbtTag::Byte(1)),
                    ]),
                ],
            },
        )]);
        let initial_bytes = write_named_root("", &existing).unwrap();
        fs::write(dir.path().join("servers.dat"), initial_bytes).unwrap();

        // First call prepends visible IS7MC because existing IS7MC entry is hidden.
        assert!(ensure_default_server_entry(
            dir.path(),
            DEFAULT_IS7MC_SERVER_NAME,
            DEFAULT_IS7MC_SERVER_IP
        )
        .unwrap());
        // Second call is strictly idempotent.
        assert!(!ensure_default_server_entry(
            dir.path(),
            DEFAULT_IS7MC_SERVER_NAME,
            DEFAULT_IS7MC_SERVER_IP
        )
        .unwrap());

        let parsed = read_named_root(&fs::read(dir.path().join("servers.dat")).unwrap())
            .unwrap()
            .1;
        let Some(NbtTag::List { items, .. }) = parsed.get_compound_field("servers") else {
            panic!("missing servers list");
        };
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].get_str("ip"), Some("is7mc.net"));
        assert!(!items[0].is_hidden());
        assert_eq!(
            items[0].get_compound_field("acceptTextures"),
            Some(&NbtTag::Byte(1))
        );
        assert_eq!(items[1].get_str("name"), Some("Survival Friend"));
        assert_eq!(items[1].get_str("icon"), Some("iVBORw0KGgo="));
        assert_eq!(
            items[1].get_compound_field("acceptTextures"),
            Some(&NbtTag::Byte(1))
        );
        assert_eq!(
            items[1].get_compound_field("acceptedCodeOfConduct"),
            Some(&NbtTag::Int(42))
        );
        assert!(items[2].is_hidden());
    }

    #[test]
    fn leaves_corrupt_servers_dat_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let corrupt = b"\x0a\x00\x00\xff\xffBAD_NBT";
        fs::write(dir.path().join("servers.dat"), corrupt).unwrap();

        let changed = ensure_default_server_entry(
            dir.path(),
            DEFAULT_IS7MC_SERVER_NAME,
            DEFAULT_IS7MC_SERVER_IP,
        )
        .unwrap();
        assert!(!changed);
        assert_eq!(fs::read(dir.path().join("servers.dat")).unwrap(), corrupt);
    }
}
