//! Curated server-safe Fabric optimization mod sync backed by the official Modrinth API.
//! Downloads strictly from `https://cdn.modrinth.com/`, verifies SHA-1 digests into a shared
//! cache under `<mc_root>/mod-cache/<sha1>/`, tracks only launcher-managed JARs in
//! `<game_dir>/mods/.is7mc-managed-mods.json`, and never deletes user-placed mods.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::stream::{self, StreamExt};
use launcher_contracts::{default_modules_for_preset, ErrorCode, LauncherError, LauncherResult};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use tokio_util::sync::CancellationToken;

use crate::java_runtime::file_matches_sha1;

const MODRINTH_API_BASE: &str = "https://api.modrinth.com/v2/project";
const MODRINTH_CDN_PREFIX: &str = "https://cdn.modrinth.com/";
const MANAGED_MANIFEST_FILE: &str = ".is7mc-managed-mods.json";
const MANAGED_MANIFEST_SCHEMA: u32 = 1;
const MOD_CONCURRENCY: usize = 8;
const MOD_SYNC_TTL_SECS: u64 = 6 * 3600;
const USER_AGENT: &str = concat!(
    "IS7MC-Launcher/",
    env!("CARGO_PKG_VERSION"),
    " (https://is7mc.net)"
);
const MOD_DOWNLOAD_MAX_ATTEMPTS: u32 = 3;
const MOD_DOWNLOAD_BACKOFF_MS: [u64; 3] = [300, 900, 1800];
static MOD_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug)]
pub struct CuratedModSpec {
    pub slug: &'static str,
    pub display_name: &'static str,
    pub category: &'static str,
    pub module_id: &'static str,
    pub requires: &'static [&'static str],
}

/// Complete curated, anti-cheat-safe Fabric FPS Boost & PvP mod catalog (verified live on
/// Modrinth for both 1.21.4 and 1.21.11). Dependencies are resolved transitively.
pub const CURATED_FABRIC_MODS: &[CuratedModSpec] = &[
    // ── Libraries (auto-pulled transitively when required) ──
    CuratedModSpec {
        slug: "fabric-api",
        display_name: "Fabric API",
        category: "lib",
        module_id: "lib",
        requires: &[],
    },
    CuratedModSpec {
        slug: "cloth-config",
        display_name: "Cloth Config API",
        category: "lib",
        module_id: "lib",
        requires: &[],
    },
    CuratedModSpec {
        slug: "ukulib",
        display_name: "ukulib",
        category: "lib",
        module_id: "lib",
        requires: &[],
    },
    CuratedModSpec {
        slug: "placeholder-api",
        display_name: "Text Placeholder API",
        category: "lib",
        module_id: "lib",
        requires: &[],
    },
    // ── Boost FPS Core ──
    CuratedModSpec {
        slug: "sodium",
        display_name: "Sodium",
        category: "fps",
        module_id: "fps-core",
        requires: &[],
    },
    CuratedModSpec {
        slug: "sodium-extra",
        display_name: "Sodium Extra",
        category: "fps",
        module_id: "fps-core",
        requires: &["sodium"],
    },
    CuratedModSpec {
        slug: "reeses-sodium-options",
        display_name: "Reese's Sodium Options",
        category: "fps",
        module_id: "fps-core",
        requires: &["sodium"],
    },
    CuratedModSpec {
        slug: "lithium",
        display_name: "Lithium",
        category: "fps",
        module_id: "fps-core",
        requires: &[],
    },
    CuratedModSpec {
        slug: "ferrite-core",
        display_name: "FerriteCore",
        category: "fps",
        module_id: "fps-core",
        requires: &[],
    },
    CuratedModSpec {
        slug: "immediatelyfast",
        display_name: "ImmediatelyFast",
        category: "fps",
        module_id: "fps-core",
        requires: &[],
    },
    CuratedModSpec {
        slug: "dynamic-fps",
        display_name: "Dynamic FPS",
        category: "fps",
        module_id: "fps-core",
        requires: &["fabric-api"],
    },
    CuratedModSpec {
        slug: "entityculling",
        display_name: "Entity Culling",
        category: "fps",
        module_id: "fps-core",
        requires: &["fabric-api"],
    },
    // ── Extra Culling & Client Loops ──
    CuratedModSpec {
        slug: "moreculling",
        display_name: "MoreCulling",
        category: "fps",
        module_id: "extra-culling",
        requires: &["cloth-config"],
    },
    CuratedModSpec {
        slug: "badoptimizations",
        display_name: "BadOptimizations",
        category: "fps",
        module_id: "extra-culling",
        requires: &[],
    },
    // ── Network Stack Optimization ──
    CuratedModSpec {
        slug: "krypton",
        display_name: "Krypton",
        category: "fps",
        module_id: "network-krypton",
        requires: &[],
    },
    // ── Fast Quit & Resource Reload ──
    CuratedModSpec {
        slug: "fastquit",
        display_name: "FastQuit",
        category: "fps",
        module_id: "fast-load",
        requires: &["fabric-api", "cloth-config"],
    },
    CuratedModSpec {
        slug: "language-reload",
        display_name: "Language Reload",
        category: "fps",
        module_id: "fast-load",
        requires: &["fabric-api"],
    },
    // ── All-in-one PvP HUD / Crosshair / Low Fire / Hit Color / Toggle Sprint / Zoom ──
    CuratedModSpec {
        slug: "axolotlclient",
        display_name: "AxolotlClient",
        category: "pvp",
        module_id: "hud-suite",
        requires: &["fabric-api"],
    },
    // ── Smooth Hurt Cam ──
    CuratedModSpec {
        slug: "betterhurtcam",
        display_name: "BetterHurtCam",
        category: "pvp",
        module_id: "hurt-cam",
        requires: &["ukulib"],
    },
    // ── Fullbright ──
    CuratedModSpec {
        slug: "gamma-utils",
        display_name: "Gamma Utils",
        category: "pvp",
        module_id: "fullbright",
        requires: &["fabric-api", "cloth-config"],
    },
    // ── PvP QoL (Hunger / Inventory / Chat) ──
    CuratedModSpec {
        slug: "appleskin",
        display_name: "AppleSkin",
        category: "qol",
        module_id: "chat-qol",
        requires: &["fabric-api"],
    },
    CuratedModSpec {
        slug: "mouse-tweaks",
        display_name: "Mouse Tweaks",
        category: "qol",
        module_id: "chat-qol",
        requires: &["fabric-api"],
    },
    CuratedModSpec {
        slug: "chat-heads",
        display_name: "Chat Heads",
        category: "qol",
        module_id: "chat-qol",
        requires: &[],
    },
    // ── PvP Pro Kit (Totem / Shulker / Mod Menu) ──
    CuratedModSpec {
        slug: "totemcounter",
        display_name: "TotemCounter",
        category: "pvp",
        module_id: "totem-kit",
        requires: &["ukulib"],
    },
    CuratedModSpec {
        slug: "shulkerboxtooltip",
        display_name: "ShulkerBoxTooltip",
        category: "qol",
        module_id: "totem-kit",
        requires: &["fabric-api"],
    },
    CuratedModSpec {
        slug: "modmenu",
        display_name: "Mod Menu",
        category: "qol",
        module_id: "totem-kit",
        requires: &["fabric-api", "placeholder-api"],
    },
    // ── Dynamic Lights ──
    CuratedModSpec {
        slug: "lambdynamiclights",
        display_name: "LambDynamicLights",
        category: "qol",
        module_id: "dynamic-lights",
        requires: &["fabric-api"],
    },
    // ── Shaders (Opt-in) ──
    CuratedModSpec {
        slug: "iris",
        display_name: "Iris Shaders",
        category: "qol",
        module_id: "shaders-iris",
        requires: &["sodium"],
    },
];

/// Backwards-compatible alias for legacy callers referencing the baseline catalog.
pub const OPTIMIZED_FABRIC_MODS: &[CuratedModSpec] = CURATED_FABRIC_MODS;

/// Selects curated Fabric mods matching the active preset + optional custom module list,
/// automatically including the transitive closure of required library dependencies.
pub fn select_fabric_mods_for_profile(
    preset: &str,
    custom_modules: Option<&[String]>,
) -> Vec<&'static CuratedModSpec> {
    let active: HashSet<String> = match custom_modules {
        Some(list) => list.iter().cloned().collect(),
        None => default_modules_for_preset(preset).into_iter().collect(),
    };

    let axolotl_needed = [
        "hud-suite",
        "custom-crosshair",
        "low-fire",
        "hit-color",
        "toggle-sprint",
        "zoom",
    ]
    .iter()
    .any(|m| active.contains(*m));

    let mut wanted: HashSet<&'static str> = HashSet::new();
    for spec in CURATED_FABRIC_MODS {
        if spec.module_id == "lib" {
            continue;
        }
        let selected = if spec.slug == "axolotlclient" {
            axolotl_needed
        } else {
            active.contains(spec.module_id)
        };
        if selected {
            wanted.insert(spec.slug);
        }
    }

    // Transitive dependency closure (fixed-point iteration).
    let mut changed = true;
    while changed {
        changed = false;
        for spec in CURATED_FABRIC_MODS {
            if !wanted.contains(spec.slug) {
                continue;
            }
            for &dep in spec.requires {
                if wanted.insert(dep) {
                    changed = true;
                }
            }
        }
    }

    CURATED_FABRIC_MODS
        .iter()
        .filter(|s| wanted.contains(s.slug))
        .collect()
}

pub fn compute_profile_fingerprint(specs: &[&CuratedModSpec]) -> String {
    let mut slugs: Vec<&str> = specs.iter().map(|s| s.slug).collect();
    slugs.sort_unstable();
    slugs.join(",")
}

#[derive(Clone, Debug, Deserialize)]
pub struct ModrinthVersion {
    pub version_number: String,
    pub version_type: String,
    pub files: Vec<ModrinthFile>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ModrinthFile {
    pub url: String,
    pub filename: String,
    #[serde(default)]
    pub primary: bool,
    pub hashes: ModrinthHashes,
    #[serde(default)]
    pub size: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ModrinthHashes {
    pub sha1: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedModFile {
    pub slug: String,
    pub version_number: String,
    pub filename: String,
    pub url: String,
    pub sha1: String,
    pub size: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ManagedModRecord {
    pub slug: String,
    pub version_number: String,
    pub filename: String,
    pub sha1: String,
    pub size: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ManagedModsManifest {
    pub schema: u32,
    pub mc_version: String,
    #[serde(default)]
    pub synced_at_unix: u64,
    #[serde(default)]
    pub profile_fingerprint: String,
    pub mods: Vec<ManagedModRecord>,
}

fn now_unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn is_manifest_fresh_and_intact(
    mods_dir: &Path,
    manifest: &ManagedModsManifest,
    mc_version: &str,
    expected_fingerprint: &str,
    now_secs: u64,
) -> bool {
    if manifest.schema != MANAGED_MANIFEST_SCHEMA
        || manifest.mc_version != mc_version
        || manifest.profile_fingerprint != expected_fingerprint
        || manifest.mods.is_empty()
        || manifest.synced_at_unix == 0
    {
        return false;
    }
    if now_secs.saturating_sub(manifest.synced_at_unix) > MOD_SYNC_TTL_SECS {
        return false;
    }
    manifest.mods.iter().all(|rec| {
        if !is_safe_mod_filename(&rec.filename) {
            return false;
        }
        let Ok(meta) = std::fs::metadata(mods_dir.join(&rec.filename)) else {
            return false;
        };
        if !meta.is_file() {
            return false;
        }
        if rec.size > 0 {
            meta.len() == rec.size
        } else {
            meta.len() > 0
        }
    })
}

fn cached_file_fast_ok(path: &Path, expected_size: u64, expected_sha1: &str) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    if expected_size > 0 {
        meta.len() == expected_size
    } else {
        file_matches_sha1(path, expected_sha1)
    }
}

#[derive(Clone, Debug)]
pub struct SyncedFabricMods {
    pub mods_dir: PathBuf,
    pub installed_files: Vec<String>,
    pub skipped_slugs: Vec<String>,
    pub used_offline_cache: bool,
}

pub fn is_safe_mod_filename(name: &str) -> bool {
    !name.is_empty()
        && name.to_ascii_lowercase().ends_with(".jar")
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && !name.contains(':')
        && name
            .chars()
            .all(|c| c.is_ascii_graphic() && !matches!(c, '*' | '?' | '"' | '<' | '>' | '|'))
}

fn select_primary_jar(files: &[ModrinthFile]) -> Option<&ModrinthFile> {
    files
        .iter()
        .find(|f| f.primary && is_safe_mod_filename(&f.filename))
        .or_else(|| files.iter().find(|f| is_safe_mod_filename(&f.filename)))
}

/// Picks the best release (or beta fallback, skipping alpha) version from Modrinth results,
/// enforcing `https://cdn.modrinth.com/` origin and single-segment safe `.jar` filenames.
pub fn pick_best_modrinth_version(
    slug: &str,
    versions: &[ModrinthVersion],
) -> Option<ResolvedModFile> {
    let candidate = versions
        .iter()
        .find(|v| v.version_type == "release")
        .or_else(|| versions.iter().find(|v| v.version_type == "beta"))?;
    let file = select_primary_jar(&candidate.files)?;
    if !file.url.starts_with(MODRINTH_CDN_PREFIX) {
        return None;
    }
    if file.hashes.sha1.len() != 40 || !file.hashes.sha1.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(ResolvedModFile {
        slug: slug.to_string(),
        version_number: candidate.version_number.clone(),
        filename: file.filename.clone(),
        url: file.url.clone(),
        sha1: file.hashes.sha1.to_ascii_lowercase(),
        size: file.size,
    })
}

/// Fixed-point dependency filter: drops any resolved mod whose required curated dependency
/// is absent so Fabric Loader never crashes on startup when a mod lags behind a new MC release.
pub fn filter_missing_dependencies(
    mut resolved: Vec<ResolvedModFile>,
    specs: &[&CuratedModSpec],
    skipped_slugs: &mut Vec<String>,
) -> Vec<ResolvedModFile> {
    let mut removed_any = true;
    while removed_any {
        removed_any = false;
        let present: HashSet<String> = resolved.iter().map(|m| m.slug.clone()).collect();
        let mut next = Vec::with_capacity(resolved.len());
        for item in resolved {
            let missing_dep = specs
                .iter()
                .find(|s| s.slug == item.slug)
                .is_some_and(|s| s.requires.iter().any(|&dep| !present.contains(dep)));
            if missing_dep {
                if !skipped_slugs.contains(&item.slug) {
                    skipped_slugs.push(item.slug);
                }
                removed_any = true;
            } else {
                next.push(item);
            }
        }
        resolved = next;
    }
    resolved
}

/// Removes ONLY previously launcher-managed JARs that are no longer active.
/// User-placed mods inside `mods_dir` are never touched.
pub fn prune_stale_managed_mods(
    mods_dir: &Path,
    previous: Option<&ManagedModsManifest>,
    active_filenames: &HashSet<String>,
) -> usize {
    let Some(prev) = previous else {
        return 0;
    };
    let mut removed = 0usize;
    for rec in &prev.mods {
        if !is_safe_mod_filename(&rec.filename) || active_filenames.contains(&rec.filename) {
            continue;
        }
        let target = mods_dir.join(&rec.filename);
        if target.is_file() && std::fs::remove_file(&target).is_ok() {
            removed += 1;
        }
    }
    removed
}

fn read_managed_manifest(mods_dir: &Path) -> Option<ManagedModsManifest> {
    let path = mods_dir.join(MANAGED_MANIFEST_FILE);
    let raw = std::fs::read_to_string(path).ok()?;
    let manifest: ManagedModsManifest = serde_json::from_str(&raw).ok()?;
    if manifest.schema != MANAGED_MANIFEST_SCHEMA {
        return None;
    }
    Some(manifest)
}

fn verify_offline_manifest(
    mods_dir: &Path,
    manifest: &ManagedModsManifest,
    mc_version: &str,
) -> bool {
    if manifest.mc_version != mc_version || manifest.mods.is_empty() {
        return false;
    }
    manifest.mods.iter().all(|rec| {
        is_safe_mod_filename(&rec.filename)
            && file_matches_sha1(&mods_dir.join(&rec.filename), &rec.sha1)
    })
}

fn write_manifest_atomic(mods_dir: &Path, manifest: &ManagedModsManifest) -> LauncherResult<()> {
    let path = mods_dir.join(MANAGED_MANIFEST_FILE);
    let tmp = mods_dir.join(format!("{MANAGED_MANIFEST_FILE}.tmp"));
    let json = serde_json::to_vec_pretty(manifest).map_err(|_| {
        LauncherError::new(ErrorCode::Unknown, "error.mod_manifest_serialize", false)
    })?;
    std::fs::write(&tmp, json)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true))?;
    std::fs::rename(&tmp, &path)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true))?;
    Ok(())
}

async fn download_mod_to_cache(
    client: &reqwest::Client,
    cache_root: &Path,
    item: &ResolvedModFile,
) -> LauncherResult<PathBuf> {
    use tokio::io::AsyncWriteExt;

    if !item.url.starts_with(MODRINTH_CDN_PREFIX) || !is_safe_mod_filename(&item.filename) {
        return Err(LauncherError::new(
            ErrorCode::SignatureInvalid,
            "error.disallowed_download_scheme",
            false,
        ));
    }
    let cached_path = cache_root.join(&item.sha1).join(&item.filename);
    if cached_file_fast_ok(&cached_path, item.size, &item.sha1) {
        return Ok(cached_path);
    }
    if let Some(parent) = cached_path.parent() {
        tokio::fs::create_dir_all(parent).await.map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
        })?;
    }

    let mut last_err =
        LauncherError::new(ErrorCode::ServerUnreachable, "error.download_failed", true);

    for attempt in 0..MOD_DOWNLOAD_MAX_ATTEMPTS {
        let resp = match client.get(&item.url).send().await {
            Ok(r) if r.status().is_success() => r,
            Ok(r)
                if (r.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
                    || r.status().is_server_error())
                    && attempt + 1 < MOD_DOWNLOAD_MAX_ATTEMPTS =>
            {
                tokio::time::sleep(Duration::from_millis(
                    MOD_DOWNLOAD_BACKOFF_MS[attempt as usize],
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
                if attempt + 1 < MOD_DOWNLOAD_MAX_ATTEMPTS {
                    tokio::time::sleep(Duration::from_millis(
                        MOD_DOWNLOAD_BACKOFF_MS[attempt as usize],
                    ))
                    .await;
                }
                continue;
            }
        };

        let seq = MOD_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = cached_path.with_file_name(format!("{}.part-{seq}", item.filename));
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
            if attempt + 1 < MOD_DOWNLOAD_MAX_ATTEMPTS {
                tokio::time::sleep(Duration::from_millis(
                    MOD_DOWNLOAD_BACKOFF_MS[attempt as usize],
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

        let actual = hex::encode(hasher.finalize());
        if !actual.eq_ignore_ascii_case(&item.sha1) {
            let _ = tokio::fs::remove_file(&tmp).await;
            last_err =
                LauncherError::new(ErrorCode::ChecksumMismatch, "error.checksum_mismatch", true);
            if attempt + 1 < MOD_DOWNLOAD_MAX_ATTEMPTS {
                tokio::time::sleep(Duration::from_millis(
                    MOD_DOWNLOAD_BACKOFF_MS[attempt as usize],
                ))
                .await;
            }
            continue;
        }

        if tokio::fs::rename(&tmp, &cached_path).await.is_err() {
            let _ = tokio::fs::remove_file(&tmp).await;
            return Err(LauncherError::new(
                ErrorCode::DiskFull,
                "error.disk_write_failed",
                true,
            ));
        }
        return Ok(cached_path);
    }
    Err(last_err)
}

async fn sync_file_to_mods_dir(
    src: &Path,
    mods_dir: &Path,
    item: &ResolvedModFile,
) -> LauncherResult<()> {
    let dest = mods_dir.join(&item.filename);
    if cached_file_fast_ok(&dest, item.size, &item.sha1) {
        return Ok(());
    }
    let tmp = mods_dir.join(format!("{}.part", item.filename));
    // Prefer zero-copy hard link on the same volume (D:\); fall back to copy if cross-device.
    if tokio::fs::hard_link(src, &tmp).await.is_err() {
        tokio::fs::copy(src, &tmp).await.map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
        })?;
    }
    if tokio::fs::rename(&tmp, &dest).await.is_err() {
        let _ = tokio::fs::remove_file(&tmp).await;
        return Err(LauncherError::new(
            ErrorCode::DiskFull,
            "error.disk_write_failed",
            true,
        ));
    }
    Ok(())
}

/// Resolves, downloads (SHA-1 verified), and syncs the baseline FPS-boost Fabric mod stack.
pub async fn sync_optimized_fabric_mods<F>(
    mc_root: &Path,
    game_dir: &Path,
    mc_version: &str,
    cancel: &CancellationToken,
    on_progress: F,
) -> LauncherResult<SyncedFabricMods>
where
    F: Fn(u64, u64) + Send + Sync + 'static,
{
    sync_fabric_mods_for_preset(
        mc_root,
        game_dir,
        mc_version,
        "fps-boost",
        None,
        cancel,
        on_progress,
    )
    .await
}

/// Resolves, downloads (SHA-1 verified), and syncs the curated Fabric FPS/PvP mod stack
/// for the requested preset and optional custom module overrides.
/// Falls back to an already-verified offline manifest when Modrinth is unreachable.
pub async fn sync_fabric_mods_for_preset<F>(
    mc_root: &Path,
    game_dir: &Path,
    mc_version: &str,
    preset: &str,
    custom_modules: Option<&[String]>,
    cancel: &CancellationToken,
    on_progress: F,
) -> LauncherResult<SyncedFabricMods>
where
    F: Fn(u64, u64) + Send + Sync + 'static,
{
    let mods_dir = game_dir.join("mods");
    tokio::fs::create_dir_all(&mods_dir)
        .await
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true))?;

    let selected_specs = select_fabric_mods_for_profile(preset, custom_modules);
    let fingerprint = compute_profile_fingerprint(&selected_specs);
    let prev_manifest = read_managed_manifest(&mods_dir);
    let total_steps = selected_specs.len().max(1) as u64;
    let on_progress = Arc::new(on_progress);

    // Fast path: if manifest is fresh within TTL, matches the selected profile fingerprint,
    // and every managed JAR matches its recorded size, skip all Modrinth API requests.
    if let Some(ref prev) = prev_manifest {
        if is_manifest_fresh_and_intact(&mods_dir, prev, mc_version, &fingerprint, now_unix_secs())
        {
            on_progress(total_steps, total_steps);
            return Ok(SyncedFabricMods {
                mods_dir,
                installed_files: prev.mods.iter().map(|m| m.filename.clone()).collect(),
                skipped_slugs: Vec::new(),
                used_offline_cache: false,
            });
        }
    }

    let offline_ready = prev_manifest
        .as_ref()
        .map(|m| verify_offline_manifest(&mods_dir, m, mc_version))
        .unwrap_or(false);

    on_progress(0, total_steps);

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(30))
        .pool_max_idle_per_host(16)
        .pool_idle_timeout(Duration::from_secs(60))
        .tcp_nodelay(true)
        .user_agent(USER_AGENT)
        .build()
        .map_err(|_| LauncherError::new(ErrorCode::Unknown, "error.http_init", false))?;

    // Resolve all selected Modrinth project versions concurrently (capped at 10 in-flight).
    let mc_ver_owned = mc_version.to_string();
    let meta_concurrency = selected_specs.len().clamp(1, 10);
    let meta_specs: Vec<CuratedModSpec> = selected_specs.iter().map(|s| **s).collect();
    let meta_results = stream::iter(meta_specs)
        .map(|spec| {
            let client = client.clone();
            let cancel = cancel.clone();
            let mc_ver = mc_ver_owned.clone();
            async move {
                if cancel.is_cancelled() {
                    return Err(LauncherError::new(
                        ErrorCode::Cancelled,
                        "state.cancelled",
                        true,
                    ));
                }
                let url = format!(
                    "{MODRINTH_API_BASE}/{}/version?loaders=%5B%22fabric%22%5D&game_versions=%5B%22{mc_ver}%22%5D",
                    spec.slug
                );
                let resp = match client.get(&url).send().await {
                    Ok(r) if r.status().is_success() => r,
                    _ => return Ok((spec.slug, None, true)),
                };
                let versions: Vec<ModrinthVersion> = match resp.json().await {
                    Ok(v) => v,
                    Err(_) => return Ok((spec.slug, None, true)),
                };
                Ok((spec.slug, pick_best_modrinth_version(spec.slug, &versions), false))
            }
        })
        .buffer_unordered(meta_concurrency)
        .collect::<Vec<_>>()
        .await;

    let mut raw_resolved: Vec<ResolvedModFile> = Vec::with_capacity(selected_specs.len());
    let mut skipped_slugs: Vec<String> = Vec::new();
    let mut network_failed = false;

    for res in meta_results {
        let (slug, picked, failed) = res?;
        if failed {
            if offline_ready {
                network_failed = true;
                break;
            }
            return Err(LauncherError::new(
                ErrorCode::ServerUnreachable,
                "error.modrinth_unreachable",
                true,
            ));
        }
        match picked {
            Some(file) => raw_resolved.push(file),
            None => skipped_slugs.push(slug.to_string()),
        }
    }

    if network_failed {
        if let Some(prev) = prev_manifest {
            on_progress(total_steps, total_steps);
            return Ok(SyncedFabricMods {
                mods_dir,
                installed_files: prev.mods.into_iter().map(|m| m.filename).collect(),
                skipped_slugs,
                used_offline_cache: true,
            });
        }
    }

    let resolved = filter_missing_dependencies(raw_resolved, &selected_specs, &mut skipped_slugs);
    let dl_total = resolved.len().max(1) as u64;
    let done = Arc::new(AtomicU64::new(0));
    let cache_root = mc_root.join("mod-cache");

    let results: Vec<LauncherResult<ManagedModRecord>> = stream::iter(resolved)
        .map(|item| {
            let client = client.clone();
            let cache_root = cache_root.clone();
            let mods_dir = mods_dir.clone();
            let cancel = cancel.clone();
            let done = Arc::clone(&done);
            let on_progress = Arc::clone(&on_progress);
            async move {
                if cancel.is_cancelled() {
                    return Err(LauncherError::new(
                        ErrorCode::Cancelled,
                        "state.cancelled",
                        true,
                    ));
                }
                let cached = download_mod_to_cache(&client, &cache_root, &item).await?;
                sync_file_to_mods_dir(&cached, &mods_dir, &item).await?;
                let cur = done.fetch_add(1, Ordering::Relaxed) + 1;
                on_progress(cur, dl_total);
                Ok(ManagedModRecord {
                    slug: item.slug,
                    version_number: item.version_number,
                    filename: item.filename,
                    sha1: item.sha1,
                    size: item.size,
                })
            }
        })
        .buffer_unordered(MOD_CONCURRENCY)
        .collect()
        .await;

    let mut records = Vec::with_capacity(results.len());
    for res in results {
        records.push(res?);
    }

    let active_filenames: HashSet<String> = records.iter().map(|r| r.filename.clone()).collect();
    prune_stale_managed_mods(&mods_dir, prev_manifest.as_ref(), &active_filenames);

    let new_manifest = ManagedModsManifest {
        schema: MANAGED_MANIFEST_SCHEMA,
        mc_version: mc_version.to_string(),
        synced_at_unix: now_unix_secs(),
        profile_fingerprint: fingerprint,
        mods: records.clone(),
    };
    write_manifest_atomic(&mods_dir, &new_manifest)?;
    on_progress(dl_total, dl_total);

    Ok(SyncedFabricMods {
        mods_dir,
        installed_files: records.into_iter().map(|r| r.filename).collect(),
        skipped_slugs,
        used_offline_cache: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_ver(vtype: &str, vnum: &str, url: &str, filename: &str) -> ModrinthVersion {
        ModrinthVersion {
            version_number: vnum.to_string(),
            version_type: vtype.to_string(),
            files: vec![ModrinthFile {
                url: url.to_string(),
                filename: filename.to_string(),
                primary: true,
                hashes: ModrinthHashes {
                    sha1: "0123456789abcdef0123456789abcdef01234567".to_string(),
                },
                size: 1234,
            }],
        }
    }

    #[test]
    fn selects_release_over_beta_and_blocks_unsafe_origins_and_paths() {
        let versions = vec![
            mk_ver(
                "alpha",
                "1.0-alpha",
                "https://cdn.modrinth.com/data/x/a.jar",
                "a.jar",
            ),
            mk_ver(
                "beta",
                "1.0-beta",
                "https://cdn.modrinth.com/data/x/b.jar",
                "b.jar",
            ),
            mk_ver(
                "release",
                "1.0.0",
                "https://cdn.modrinth.com/data/x/r.jar",
                "r.jar",
            ),
        ];
        let picked = pick_best_modrinth_version("sodium", &versions).unwrap();
        assert_eq!(picked.version_number, "1.0.0");
        assert_eq!(picked.filename, "r.jar");

        let beta_only = vec![mk_ver(
            "beta",
            "0.9-beta",
            "https://cdn.modrinth.com/data/x/b.jar",
            "b.jar",
        )];
        assert_eq!(
            pick_best_modrinth_version("lithium", &beta_only)
                .unwrap()
                .version_number,
            "0.9-beta"
        );

        let alpha_only = vec![mk_ver(
            "alpha",
            "0.1-alpha",
            "https://cdn.modrinth.com/data/x/a.jar",
            "a.jar",
        )];
        assert!(pick_best_modrinth_version("lithium", &alpha_only).is_none());

        let bad_origin = vec![mk_ver(
            "release",
            "1.0",
            "https://evil.example.com/x.jar",
            "x.jar",
        )];
        assert!(pick_best_modrinth_version("sodium", &bad_origin).is_none());

        let bad_path = vec![mk_ver(
            "release",
            "1.0",
            "https://cdn.modrinth.com/data/x/x.jar",
            "../evil.jar",
        )];
        assert!(pick_best_modrinth_version("sodium", &bad_path).is_none());
    }

    #[test]
    fn skips_transitive_dependents_when_required_libs_missing() {
        let mk_res = |slug: &str| ResolvedModFile {
            slug: slug.to_string(),
            version_number: "1.0".to_string(),
            filename: format!("{slug}.jar"),
            url: format!("https://cdn.modrinth.com/data/{slug}/{slug}.jar"),
            sha1: "0123456789abcdef0123456789abcdef01234567".to_string(),
            size: 100,
        };
        let specs = select_fabric_mods_for_profile("pvp-pro", None);
        let slugs: HashSet<&str> = specs.iter().map(|s| s.slug).collect();
        assert!(slugs.contains("axolotlclient"));
        assert!(slugs.contains("betterhurtcam"));
        assert!(slugs.contains("ukulib"));
        assert!(slugs.contains("placeholder-api"));
        assert!(slugs.contains("cloth-config"));
        assert!(slugs.contains("sodium-extra"));
        assert!(slugs.contains("moreculling"));
        assert!(slugs.contains("krypton"));
        assert!(slugs.contains("totemcounter"));
        assert!(slugs.contains("modmenu"));

        let mut skipped = vec!["fabric-api".to_string(), "ukulib".to_string()];
        let filtered = filter_missing_dependencies(
            vec![
                mk_res("sodium"),
                mk_res("sodium-extra"),
                mk_res("dynamic-fps"),
                mk_res("betterhurtcam"),
                mk_res("totemcounter"),
                mk_res("badoptimizations"),
            ],
            &specs,
            &mut skipped,
        );
        let kept_slugs: Vec<&str> = filtered.iter().map(|m| m.slug.as_str()).collect();
        assert_eq!(
            kept_slugs,
            vec!["sodium", "sodium-extra", "badoptimizations"]
        );
        assert!(skipped.contains(&"dynamic-fps".to_string()));
        assert!(skipped.contains(&"betterhurtcam".to_string()));
        assert!(skipped.contains(&"totemcounter".to_string()));
    }

    #[test]
    fn prunes_only_stale_managed_mods_and_preserves_user_mods() {
        let dir = tempfile::tempdir().unwrap();
        let mods_dir = dir.path().join("mods");
        std::fs::create_dir_all(&mods_dir).unwrap();
        std::fs::write(mods_dir.join("old-sodium.jar"), b"old").unwrap();
        std::fs::write(mods_dir.join("new-sodium.jar"), b"new").unwrap();
        std::fs::write(mods_dir.join("my-custom-mod.jar"), b"user").unwrap();

        let prev = ManagedModsManifest {
            schema: MANAGED_MANIFEST_SCHEMA,
            mc_version: "1.21.11".to_string(),
            synced_at_unix: now_unix_secs(),
            profile_fingerprint: "sodium".to_string(),
            mods: vec![
                ManagedModRecord {
                    slug: "sodium".to_string(),
                    version_number: "0.8.0".to_string(),
                    filename: "old-sodium.jar".to_string(),
                    sha1: "0123456789abcdef0123456789abcdef01234567".to_string(),
                    size: 3,
                },
                ManagedModRecord {
                    slug: "lithium".to_string(),
                    version_number: "0.21.4".to_string(),
                    filename: "new-sodium.jar".to_string(),
                    sha1: "0123456789abcdef0123456789abcdef01234567".to_string(),
                    size: 3,
                },
            ],
        };
        let active: HashSet<String> = ["new-sodium.jar".to_string()].into_iter().collect();
        let removed = prune_stale_managed_mods(&mods_dir, Some(&prev), &active);
        assert_eq!(removed, 1);
        assert!(!mods_dir.join("old-sodium.jar").exists());
        assert!(mods_dir.join("new-sodium.jar").exists());
        assert!(mods_dir.join("my-custom-mod.jar").exists());
    }

    #[test]
    fn manifest_ttl_fast_path_accepts_fresh_intact_and_rejects_stale_or_changed_profile() {
        let dir = tempfile::tempdir().unwrap();
        let mods_dir = dir.path().join("mods");
        std::fs::create_dir_all(&mods_dir).unwrap();
        std::fs::write(mods_dir.join("sodium.jar"), b"abcdef").unwrap();
        let now = 1_760_000_000;
        let fresh = ManagedModsManifest {
            schema: MANAGED_MANIFEST_SCHEMA,
            mc_version: "1.21.11".to_string(),
            synced_at_unix: now - 60,
            profile_fingerprint: "sodium".to_string(),
            mods: vec![ManagedModRecord {
                slug: "sodium".to_string(),
                version_number: "0.8.0".to_string(),
                filename: "sodium.jar".to_string(),
                sha1: "0123456789abcdef0123456789abcdef01234567".to_string(),
                size: 6,
            }],
        };
        assert!(is_manifest_fresh_and_intact(
            &mods_dir, &fresh, "1.21.11", "sodium", now
        ));
        assert!(!is_manifest_fresh_and_intact(
            &mods_dir,
            &fresh,
            "1.21.11",
            "axolotlclient,sodium",
            now
        ));
        assert!(!is_manifest_fresh_and_intact(
            &mods_dir, &fresh, "1.21.10", "sodium", now
        ));
        assert!(!is_manifest_fresh_and_intact(
            &mods_dir,
            &fresh,
            "1.21.11",
            "sodium",
            now + MOD_SYNC_TTL_SECS + 10
        ));

        // Corrupted size invalidates fast path immediately.
        let mut wrong_size = fresh.clone();
        wrong_size.mods[0].size = 999;
        assert!(!is_manifest_fresh_and_intact(
            &mods_dir,
            &wrong_size,
            "1.21.11",
            "sodium",
            now
        ));

        // Missing file invalidates fast path immediately.
        std::fs::remove_file(mods_dir.join("sodium.jar")).unwrap();
        assert!(!is_manifest_fresh_and_intact(
            &mods_dir, &fresh, "1.21.11", "sodium", now
        ));
    }

    #[tokio::test]
    #[ignore = "live Modrinth network download test; run explicitly with --ignored"]
    async fn live_sync_1_21_11_curated_mods_to_d_drive_scratch() {
        let scratch = PathBuf::from(r"D:\LD Client\.build-cache\scratch-mod-sync");
        let _ = std::fs::remove_dir_all(&scratch);
        let mc_root = scratch.join("mc-root");
        let game_dir = scratch.join("instance");
        let cancel = CancellationToken::new();

        let res = sync_optimized_fabric_mods(&mc_root, &game_dir, "1.21.11", &cancel, |_, _| {})
            .await
            .expect("live Modrinth sync must succeed for 1.21.11");

        assert!(
            res.installed_files.len() >= 7,
            "expected 7 mods, got {:?} (skipped: {:?})",
            res.installed_files,
            res.skipped_slugs
        );
        assert!(!res.used_offline_cache);
        let manifest_path = game_dir.join("mods").join(MANAGED_MANIFEST_FILE);
        assert!(manifest_path.is_file());
        let manifest = read_managed_manifest(&game_dir.join("mods")).unwrap();
        assert_eq!(manifest.mods.len(), 7);
        for rec in &manifest.mods {
            assert!(
                file_matches_sha1(&game_dir.join("mods").join(&rec.filename), &rec.sha1),
                "SHA-1 mismatch for {}",
                rec.filename
            );
        }
        let _ = std::fs::remove_dir_all(&scratch);
    }
}
