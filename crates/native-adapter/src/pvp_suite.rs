//! 1:1 native Rust PvP & FPS Boost suite configuration adapter for IS7 Horizon.
//!
//! Writes ONLY official Horizon client-side options in `horizon-extras.txt`, `horizon-graphics.txt`,
//! and `options.txt` (verified directly against
//! `engines/horizon/crates/horizon-client-render/src/{pvp.rs,extras.rs,graphics.rs,settings.rs}`).
//! 100% anti-cheat clean: zero gameplay automation, zero reach changes, zero packet modification.
//! Always performs non-destructive atomic merges so user edits (`hudPlace:*`, `lastShaderPack`,
//! `pickedShaderPack`, `graphicsApi`, `fov`, `key_*`, `soundCategory_*`, etc.) are preserved intact.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use launcher_contracts::{default_modules_for_preset, ErrorCode, LauncherError, LauncherResult};

pub const HORIZON_EXTRAS_FILE: &str = "horizon-extras.txt";
pub const HORIZON_GRAPHICS_FILE: &str = "horizon-graphics.txt";
pub const MINECRAFT_OPTIONS_FILE: &str = "options.txt";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HorizonPvpSuiteConfig {
    pub preset: String,
    pub enabled_modules: Vec<String>,
    pub extras_entries: BTreeMap<&'static str, String>,
    pub graphics_entries: BTreeMap<&'static str, String>,
    pub options_entries: BTreeMap<&'static str, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppliedPvpSuite {
    pub preset: String,
    pub enabled_count: usize,
    pub extras_keys_written: usize,
    pub graphics_keys_written: usize,
    pub options_keys_written: usize,
}

fn effective_module_set(preset: &str, custom_modules: Option<&[String]>) -> HashSet<String> {
    match custom_modules {
        Some(list) => list.iter().cloned().collect(),
        None => default_modules_for_preset(preset).into_iter().collect(),
    }
}

/// Resolves a launcher PvP preset and optional custom module overrides into exact 1:1
/// `horizon-extras.txt` and `options.txt` key-value pairs understood by IS7 Horizon.
pub fn resolve_horizon_pvp_suite(
    preset: &str,
    custom_modules: Option<&[String]>,
) -> HorizonPvpSuiteConfig {
    let active = effective_module_set(preset, custom_modules);
    let has = |m: &str| active.contains(m);
    let vanilla_clean = preset == "vanilla-clean" && custom_modules.is_none();

    let fps_core = !vanilla_clean && has("fps-core");
    let extra_culling = !vanilla_clean && has("extra-culling");
    let network_krypton = !vanilla_clean && has("network-krypton");
    let fast_load = !vanilla_clean && has("fast-load");
    let totem_kit = !vanilla_clean && has("totem-kit");
    let shaders_iris = !vanilla_clean && has("shaders-iris");
    let fps_opt = fps_core || extra_culling || fast_load;
    let hud_suite = !vanilla_clean && has("hud-suite");
    let custom_crosshair = !vanilla_clean && has("custom-crosshair");
    let low_fire = !vanilla_clean && has("low-fire");
    let hit_color = !vanilla_clean && has("hit-color");
    let toggle_sprint = !vanilla_clean && has("toggle-sprint");
    let hurt_cam = !vanilla_clean && has("hurt-cam");
    let fullbright = !vanilla_clean && has("fullbright");
    let zoom = !vanilla_clean && has("zoom");
    let chat_qol = !vanilla_clean && has("chat-qol");
    let dynamic_lights = !vanilla_clean && has("dynamic-lights");
    let legacy_18 = !vanilla_clean && has("legacy-18");

    let mut ex: BTreeMap<&'static str, String> = BTreeMap::new();
    let b = |v: bool| if v { "true" } else { "false" }.to_string();

    // Performance & stability extras (never alters gameplay rules).
    ex.insert("hideBlockParticles", b(fps_opt));
    ex.insert("uiSoundReserve", b(network_krypton));
    ex.insert("autoReconnect", b(network_krypton));

    // HUD Suite (1:1 parity with AxolotlClient / EvergreenHUD / Uku's Armor HUD / FPS Display).
    // All widgets read client state only and never send extra packets.
    ex.insert("hudFps", b(hud_suite));
    ex.insert("hudFpsCorner", "top_left".to_string());
    ex.insert("hudCps", b(hud_suite));
    ex.insert("hudCpsCorner", "top_left".to_string());
    ex.insert("hudKeys", b(hud_suite));
    ex.insert("hudKeysCorner", "bottom_left".to_string());
    ex.insert("hudArmour", b(hud_suite));
    ex.insert("hudArmourCorner", "bottom_right".to_string());
    ex.insert("hudArmourPercent", b(hud_suite));
    ex.insert("hudEffects", b(hud_suite));
    ex.insert("hudEffectsCorner", "top_right".to_string());
    ex.insert("hudHeld", b(hud_suite || totem_kit));
    ex.insert("hudHeldCorner", "bottom_right".to_string());
    ex.insert("hudPing", b(hud_suite));
    ex.insert("hudPingCorner", "top_left".to_string());
    ex.insert("hudCoords", b(hud_suite));
    ex.insert("hudCoordsCorner", "top_left".to_string());
    ex.insert("hudServer", b(hud_suite));
    ex.insert("hudServerCorner", "top_left".to_string());
    ex.insert("hudCombo", b(hud_suite));
    ex.insert("hudComboCorner", "top_left".to_string());
    ex.insert("hudReach", b(hud_suite)); // Measure-only display; reach remains 100% vanilla.
    ex.insert("hudReachCorner", "top_left".to_string());
    ex.insert("hudSpeed", b(hud_suite));
    ex.insert("hudSpeedCorner", "top_left".to_string());
    ex.insert("hudClock", b(hud_suite));
    ex.insert("hudClockCorner", "top_right".to_string());
    ex.insert("hudBackground", b(hud_suite));
    ex.insert(
        "hudOpacity",
        if hud_suite { "45" } else { "47" }.to_string(),
    );
    ex.insert("hudShadow", "true".to_string());
    ex.insert("hudEditorKey", "key.keyboard.right.shift".to_string());

    // Custom Crosshair & Block Outline.
    ex.insert("crosshair", b(custom_crosshair));
    ex.insert("crosshairShape", "cross".to_string());
    ex.insert(
        "crosshairSize",
        if custom_crosshair { "5" } else { "7" }.to_string(),
    );
    ex.insert(
        "crosshairGap",
        if custom_crosshair { "2" } else { "0" }.to_string(),
    );
    ex.insert("crosshairThickness", "1".to_string());
    ex.insert(
        "crosshairColour",
        if custom_crosshair {
            "white"
        } else {
            "inverted"
        }
        .to_string(),
    );
    ex.insert("crosshairOutline", b(custom_crosshair));
    ex.insert("crosshairDot", b(custom_crosshair));
    ex.insert(
        "crosshairHover",
        if custom_crosshair { "red" } else { "off" }.to_string(),
    );
    ex.insert("outline", b(custom_crosshair));
    ex.insert(
        "outlineColour",
        if custom_crosshair { "cyan" } else { "black" }.to_string(),
    );
    ex.insert(
        "outlineOpacity",
        if custom_crosshair { "75" } else { "40" }.to_string(),
    );
    ex.insert(
        "outlineThickness",
        if custom_crosshair { "2" } else { "1" }.to_string(),
    );

    // Low Fire, compact Shield & compact Totem animation (visibility without unfair fog changes).
    ex.insert("lowFire", if low_fire { "40" } else { "0" }.to_string());
    ex.insert(
        "shieldSize",
        if low_fire { "70" } else { "100" }.to_string(),
    );
    ex.insert(
        "totemSize",
        if low_fire || totem_kit { "60" } else { "100" }.to_string(),
    );

    // Hit Color flash & numeric enchantments ("Sharpness 5").
    ex.insert("hit", b(hit_color));
    ex.insert("hitColour", "red".to_string());
    ex.insert(
        "hitOpacity",
        if hit_color { "40" } else { "30" }.to_string(),
    );
    ex.insert("numericEnchants", b(hit_color));

    // Fullbright (toggle key: G).
    ex.insert("fullbright", b(fullbright));
    ex.insert("fullbrightKey", "key.keyboard.g".to_string());

    // Smooth Zoom (toggle/hold key: C).
    ex.insert("zoom", b(zoom));
    ex.insert("zoomKey", "key.keyboard.c".to_string());
    ex.insert("zoomLevel", "4".to_string());
    ex.insert("zoomSmooth", "true".to_string());
    ex.insert("zoomSensitivity", "true".to_string());

    // Chat QoL.
    ex.insert("chatTimestamps", b(chat_qol));
    ex.insert("chatCompact", b(chat_qol));
    ex.insert("chatCopy", b(chat_qol));
    ex.insert("chatSearch", b(chat_qol));
    ex.insert("chatAnimation", b(chat_qol));

    // Dynamic Lights (1:1 parity with LambDynamicLights).
    ex.insert("dynamicLights", b(dynamic_lights));

    // Visual-only 1.8.9 combat feel (combatRules stays FALSE so servers never see altered packets).
    ex.insert(
        "combatFeel",
        if legacy_18 { "legacy" } else { "modern" }.to_string(),
    );
    ex.insert("combatIndicator", "true".to_string());
    ex.insert("combatSounds", "false".to_string());
    ex.insert("combatRules", "false".to_string());
    ex.insert("sneakSnap", b(legacy_18));
    ex.insert("legacyCrouchPose", b(legacy_18));

    // Horizon native graphics & culling stack (`horizon-graphics.txt`, verified against
    // `engines/horizon/crates/horizon-client-render/src/graphics.rs`).
    let mut gfx: BTreeMap<&'static str, String> = BTreeMap::new();
    gfx.insert(
        "entityCulling",
        if fps_core { "async" } else { "off" }.to_string(),
    );
    gfx.insert(
        "particleCulling",
        if fps_core { "async" } else { "off" }.to_string(),
    );
    gfx.insert(
        "gpuCulling",
        if fps_core { "auto" } else { "off" }.to_string(),
    );
    gfx.insert("caveCulling", "true".to_string());
    gfx.insert("batchTranslucent", "true".to_string());
    gfx.insert(
        "parallelTick",
        if fps_core { "auto" } else { "off" }.to_string(),
    );
    gfx.insert("framePacing", "efficient".to_string());
    gfx.insert(
        "leafCulling",
        if extra_culling { "hidden" } else { "off" }.to_string(),
    );
    gfx.insert("blockEntityCacheSigns", "true".to_string());
    gfx.insert(
        "blockEntityCacheShulkerBoxes",
        b(extra_culling || totem_kit),
    );
    gfx.insert("blockEntityCacheChests", b(extra_culling));
    gfx.insert("blockEntityCacheDecoratedPots", b(extra_culling));
    gfx.insert("blockEntityCacheBells", b(extra_culling));
    gfx.insert("blockEntityCacheBanners", b(extra_culling));
    gfx.insert("blockEntityCacheCopperGolemStatues", b(extra_culling));
    gfx.insert("shadowCache", b(shaders_iris));

    // RAM & VRAM budget tuning for large server resource packs (verified in Horizon `graphics.rs`).
    // Vanilla Clean leaves budgets at `0` (Horizon internal auto default).
    gfx.insert(
        "textureBudgetMiB",
        if fps_core { "384" } else { "0" }.to_string(),
    );
    gfx.insert(
        "pbrBudgetMiB",
        if fps_core && shaders_iris {
            "256"
        } else if fps_core {
            "128"
        } else {
            "0"
        }
        .to_string(),
    );
    gfx.insert(
        "uploadBudgetKiB",
        if fps_core { "4096" } else { "0" }.to_string(),
    );
    gfx.insert(
        "chunkUpdates",
        if fps_core { "12" } else { "0" }.to_string(),
    );

    // Vanilla `options.txt` entries synced alongside `horizon-extras.txt`.
    let mut opt: BTreeMap<&'static str, String> = BTreeMap::new();
    opt.insert("toggleSprint", b(toggle_sprint));
    opt.insert("toggleCrouch", b(toggle_sprint));
    opt.insert(
        "damageTiltStrength",
        if hurt_cam { "0.25" } else { "1.0" }.to_string(),
    );
    opt.insert("particles", if fps_opt { "1" } else { "0" }.to_string());

    let mut enabled_modules: Vec<String> = active.into_iter().collect();
    enabled_modules.sort();

    HorizonPvpSuiteConfig {
        preset: preset.to_string(),
        enabled_modules,
        extras_entries: ex,
        graphics_entries: gfx,
        options_entries: opt,
    }
}

/// Non-destructively merges `updates` into a `key:value` config file, preserving every
/// unrelated line, order, and player customization verbatim.
pub fn merge_colon_kv_text(existing: &str, updates: &BTreeMap<&'static str, String>) -> String {
    let mut written: HashSet<&str> = HashSet::with_capacity(updates.len());
    let mut lines: Vec<String> = Vec::new();

    for raw_line in existing.lines() {
        let line = raw_line.trim_end_matches('\r');
        if let Some((key, _val)) = line.split_once(':') {
            let trimmed_key = key.trim();
            if let Some((&k_static, new_val)) = updates.get_key_value(trimmed_key) {
                lines.push(format!("{k_static}:{new_val}"));
                written.insert(k_static);
                continue;
            }
        }
        lines.push(line.to_string());
    }

    for (&k, v) in updates {
        if !written.contains(k) {
            lines.push(format!("{k}:{v}"));
        }
    }

    let mut out = lines.join("\n");
    out.push('\n');
    out
}

fn write_text_atomic(path: &Path, content: &str) -> LauncherResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|_| {
            LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
        })?;
    }
    let tmp = path.with_extension("is7-tmp");
    std::fs::write(&tmp, content.as_bytes())
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true))?;
    std::fs::rename(&tmp, path).map_err(|_| {
        let _ = std::fs::remove_file(&tmp);
        LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true)
    })?;
    Ok(())
}

/// Applies the resolved 1:1 PvP & FPS Boost suite directly to `game_dir/horizon-extras.txt`,
/// `game_dir/horizon-graphics.txt`, and `game_dir/options.txt` atomically without overwriting
/// unrelated user settings.
pub fn apply_horizon_pvp_suite(
    game_dir: &Path,
    preset: &str,
    custom_modules: Option<&[String]>,
) -> LauncherResult<AppliedPvpSuite> {
    let cfg = resolve_horizon_pvp_suite(preset, custom_modules);
    std::fs::create_dir_all(game_dir)
        .map_err(|_| LauncherError::new(ErrorCode::DiskFull, "error.disk_write_failed", true))?;

    let extras_path = game_dir.join(HORIZON_EXTRAS_FILE);
    let existing_extras = std::fs::read_to_string(&extras_path).unwrap_or_default();
    let merged_extras = merge_colon_kv_text(&existing_extras, &cfg.extras_entries);
    write_text_atomic(&extras_path, &merged_extras)?;

    let graphics_path = game_dir.join(HORIZON_GRAPHICS_FILE);
    let existing_graphics = std::fs::read_to_string(&graphics_path).unwrap_or_default();
    let merged_graphics = merge_colon_kv_text(&existing_graphics, &cfg.graphics_entries);
    write_text_atomic(&graphics_path, &merged_graphics)?;

    let options_path = game_dir.join(MINECRAFT_OPTIONS_FILE);
    let existing_options = std::fs::read_to_string(&options_path).unwrap_or_default();
    let merged_options = merge_colon_kv_text(&existing_options, &cfg.options_entries);
    write_text_atomic(&options_path, &merged_options)?;

    Ok(AppliedPvpSuite {
        preset: cfg.preset,
        enabled_count: cfg.enabled_modules.len(),
        extras_keys_written: cfg.extras_entries.len(),
        graphics_keys_written: cfg.graphics_entries.len(),
        options_keys_written: cfg.options_entries.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_all_four_presets_with_anti_cheat_safe_keys() {
        let fps = resolve_horizon_pvp_suite("fps-boost", None);
        assert_eq!(
            fps.extras_entries
                .get("hideBlockParticles")
                .map(String::as_str),
            Some("true")
        );
        assert_eq!(
            fps.extras_entries.get("hudFps").map(String::as_str),
            Some("false")
        );
        assert_eq!(
            fps.extras_entries.get("combatRules").map(String::as_str),
            Some("false")
        );
        assert_eq!(
            fps.graphics_entries
                .get("entityCulling")
                .map(String::as_str),
            Some("async")
        );
        assert_eq!(
            fps.graphics_entries
                .get("particleCulling")
                .map(String::as_str),
            Some("async")
        );
        assert_eq!(
            fps.graphics_entries.get("gpuCulling").map(String::as_str),
            Some("auto")
        );
        assert_eq!(
            fps.graphics_entries.get("parallelTick").map(String::as_str),
            Some("auto")
        );
        assert_eq!(
            fps.graphics_entries.get("leafCulling").map(String::as_str),
            Some("hidden")
        );
        assert_eq!(
            fps.graphics_entries
                .get("blockEntityCacheChests")
                .map(String::as_str),
            Some("true")
        );
        assert_eq!(
            fps.graphics_entries.get("shadowCache").map(String::as_str),
            Some("false")
        );
        assert_eq!(
            fps.graphics_entries
                .get("textureBudgetMiB")
                .map(String::as_str),
            Some("384")
        );
        assert_eq!(
            fps.graphics_entries.get("pbrBudgetMiB").map(String::as_str),
            Some("128")
        );
        assert_eq!(
            fps.graphics_entries
                .get("uploadBudgetKiB")
                .map(String::as_str),
            Some("4096")
        );
        assert_eq!(
            fps.graphics_entries.get("chunkUpdates").map(String::as_str),
            Some("12")
        );
        assert_eq!(
            fps.options_entries.get("particles").map(String::as_str),
            Some("1")
        );

        let pvp = resolve_horizon_pvp_suite("pvp-fps", None);
        assert_eq!(
            pvp.extras_entries.get("hudFps").map(String::as_str),
            Some("true")
        );
        assert_eq!(
            pvp.extras_entries.get("hudKeys").map(String::as_str),
            Some("true")
        );
        assert_eq!(
            pvp.extras_entries.get("hudKeysCorner").map(String::as_str),
            Some("bottom_left")
        );
        assert_eq!(
            pvp.extras_entries
                .get("hudArmourCorner")
                .map(String::as_str),
            Some("bottom_right")
        );
        assert_eq!(
            pvp.extras_entries
                .get("hudEffectsCorner")
                .map(String::as_str),
            Some("top_right")
        );
        assert_eq!(
            pvp.extras_entries.get("lowFire").map(String::as_str),
            Some("40")
        );
        assert_eq!(
            pvp.extras_entries.get("fullbrightKey").map(String::as_str),
            Some("key.keyboard.g")
        );
        assert_eq!(
            pvp.extras_entries.get("zoomKey").map(String::as_str),
            Some("key.keyboard.c")
        );
        assert_eq!(
            pvp.extras_entries.get("hudEditorKey").map(String::as_str),
            Some("key.keyboard.right.shift")
        );
        assert_eq!(
            pvp.extras_entries.get("combatFeel").map(String::as_str),
            Some("modern")
        );
        assert_eq!(
            pvp.extras_entries.get("combatRules").map(String::as_str),
            Some("false")
        );
        assert_eq!(
            pvp.options_entries.get("toggleSprint").map(String::as_str),
            Some("true")
        );
        assert_eq!(
            pvp.extras_entries.get("chatAnimation").map(String::as_str),
            Some("true")
        );
        assert_eq!(
            pvp.options_entries
                .get("damageTiltStrength")
                .map(String::as_str),
            Some("0.25")
        );

        let pro = resolve_horizon_pvp_suite("pvp-pro", None);
        assert_eq!(
            pro.extras_entries.get("dynamicLights").map(String::as_str),
            Some("true")
        );
        assert_eq!(
            pro.extras_entries.get("combatFeel").map(String::as_str),
            Some("legacy")
        );
        assert_eq!(
            pro.extras_entries.get("sneakSnap").map(String::as_str),
            Some("true")
        );
        assert_eq!(
            pro.extras_entries.get("combatRules").map(String::as_str),
            Some("false")
        );
        assert_eq!(
            pro.graphics_entries
                .get("textureBudgetMiB")
                .map(String::as_str),
            Some("384")
        );
        assert_eq!(
            pro.graphics_entries.get("pbrBudgetMiB").map(String::as_str),
            Some("128")
        );

        let pro_shaders = resolve_horizon_pvp_suite(
            "pvp-pro",
            Some(&["fps-core".to_string(), "shaders-iris".to_string()]),
        );
        assert_eq!(
            pro_shaders
                .graphics_entries
                .get("pbrBudgetMiB")
                .map(String::as_str),
            Some("256")
        );

        let clean = resolve_horizon_pvp_suite("vanilla-clean", None);
        assert_eq!(
            clean.extras_entries.get("hudFps").map(String::as_str),
            Some("false")
        );
        assert_eq!(
            clean.extras_entries.get("crosshair").map(String::as_str),
            Some("false")
        );
        assert_eq!(
            clean.extras_entries.get("lowFire").map(String::as_str),
            Some("0")
        );
        assert_eq!(
            clean.extras_entries.get("fullbright").map(String::as_str),
            Some("false")
        );
        assert_eq!(
            clean.extras_entries.get("zoom").map(String::as_str),
            Some("false")
        );
        assert_eq!(
            clean
                .extras_entries
                .get("hideBlockParticles")
                .map(String::as_str),
            Some("false")
        );
        assert_eq!(
            clean
                .options_entries
                .get("damageTiltStrength")
                .map(String::as_str),
            Some("1.0")
        );
        assert_eq!(
            clean
                .graphics_entries
                .get("entityCulling")
                .map(String::as_str),
            Some("off")
        );
        assert_eq!(
            clean
                .graphics_entries
                .get("leafCulling")
                .map(String::as_str),
            Some("off")
        );
        assert_eq!(
            clean
                .graphics_entries
                .get("blockEntityCacheShulkerBoxes")
                .map(String::as_str),
            Some("false")
        );
        assert_eq!(
            clean
                .graphics_entries
                .get("shadowCache")
                .map(String::as_str),
            Some("false")
        );
        assert_eq!(
            clean
                .graphics_entries
                .get("textureBudgetMiB")
                .map(String::as_str),
            Some("0")
        );
        assert_eq!(
            clean
                .graphics_entries
                .get("pbrBudgetMiB")
                .map(String::as_str),
            Some("0")
        );
        assert_eq!(
            clean
                .graphics_entries
                .get("uploadBudgetKiB")
                .map(String::as_str),
            Some("0")
        );
        assert_eq!(
            clean
                .graphics_entries
                .get("chunkUpdates")
                .map(String::as_str),
            Some("0")
        );
        assert_eq!(
            clean.options_entries.get("particles").map(String::as_str),
            Some("0")
        );
    }

    #[test]
    fn resolves_isolated_totem_network_and_shader_modules() {
        let totem = resolve_horizon_pvp_suite("fps-boost", Some(&["totem-kit".to_string()]));
        assert_eq!(
            totem.extras_entries.get("hudHeld").map(String::as_str),
            Some("true")
        );
        assert_eq!(
            totem.extras_entries.get("totemSize").map(String::as_str),
            Some("60")
        );
        assert_eq!(
            totem
                .extras_entries
                .get("autoReconnect")
                .map(String::as_str),
            Some("false")
        );
        assert_eq!(
            totem
                .graphics_entries
                .get("blockEntityCacheShulkerBoxes")
                .map(String::as_str),
            Some("true")
        );
        assert_eq!(
            totem
                .graphics_entries
                .get("blockEntityCacheChests")
                .map(String::as_str),
            Some("false")
        );

        let net = resolve_horizon_pvp_suite("fps-boost", Some(&["network-krypton".to_string()]));
        assert_eq!(
            net.extras_entries.get("autoReconnect").map(String::as_str),
            Some("true")
        );
        assert_eq!(
            net.extras_entries.get("uiSoundReserve").map(String::as_str),
            Some("true")
        );
        assert_eq!(
            net.extras_entries
                .get("hideBlockParticles")
                .map(String::as_str),
            Some("false")
        );

        let shader = resolve_horizon_pvp_suite("fps-boost", Some(&["shaders-iris".to_string()]));
        assert_eq!(
            shader
                .graphics_entries
                .get("shadowCache")
                .map(String::as_str),
            Some("true")
        );
        assert_eq!(
            shader
                .graphics_entries
                .get("entityCulling")
                .map(String::as_str),
            Some("off")
        );
    }

    #[test]
    fn merges_horizon_extras_graphics_and_options_without_clobbering_user_edits() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(HORIZON_EXTRAS_FILE),
            "hudPlace:fps,0.1,0.1,120\nlastShaderPack:BSL_v8.zip\nlowFire:0\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join(HORIZON_GRAPHICS_FILE),
            "pickedShaderPack:BSL_v8.zip\ngraphicsApi:vulkan\nentityCulling:off\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join(MINECRAFT_OPTIONS_FILE),
            "fov:0.5\nkey_key.attack:key.mouse.left\ntoggleSprint:false\n",
        )
        .unwrap();

        let applied = apply_horizon_pvp_suite(dir.path(), "pvp-fps", None).unwrap();
        assert!(applied.extras_keys_written > 20);
        assert_eq!(applied.graphics_keys_written, 20);
        assert_eq!(applied.options_keys_written, 4);

        let extras = std::fs::read_to_string(dir.path().join(HORIZON_EXTRAS_FILE)).unwrap();
        assert!(extras.contains("hudPlace:fps,0.1,0.1,120"));
        assert!(extras.contains("lastShaderPack:BSL_v8.zip"));
        assert!(extras.contains("lowFire:40"));
        assert!(extras.contains("chatAnimation:true"));
        assert_eq!(extras.matches("lowFire:").count(), 1);

        let gfx = std::fs::read_to_string(dir.path().join(HORIZON_GRAPHICS_FILE)).unwrap();
        assert!(gfx.contains("pickedShaderPack:BSL_v8.zip"));
        assert!(gfx.contains("graphicsApi:vulkan"));
        assert!(gfx.contains("entityCulling:async"));
        assert!(gfx.contains("leafCulling:hidden"));
        assert!(gfx.contains("gpuCulling:auto"));
        assert_eq!(gfx.matches("entityCulling:").count(), 1);

        let opts = std::fs::read_to_string(dir.path().join(MINECRAFT_OPTIONS_FILE)).unwrap();
        assert!(opts.contains("fov:0.5"));
        assert!(opts.contains("key_key.attack:key.mouse.left"));
        assert!(opts.contains("toggleSprint:true"));
        assert!(opts.contains("damageTiltStrength:0.25"));
        assert_eq!(opts.matches("toggleSprint:").count(), 1);
    }
}
