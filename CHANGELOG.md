# Changelog

## Unreleased

### Android: live server status, removing accounts, layout file crash
- The home screen shows player count and ping while visible.
- Saved accounts can be removed, with confirmation.
- Fixed: importing an invalid touch-layout file, or a corrupt saved one, crashed the HUD editor.
- **Verification:** NOT RUN on a device.

### Android layout fits the device
- Home screen adapts to narrow, split-screen, landscape and tablet sizes; buttons grow with large system fonts; the account sheet scrolls above the keyboard.
- **Verification:** NOT RUN on a device.

### Smaller, smoother Android app
- APK is now built with R8 and resource shrinking (still signed with a throwaway key).
- The home screen stops animating in the background; developer status text removed from Settings.
- **Verification:** NOT RUN.

### Android home screen, sheets and APK workflow
- New home screen (portrait and landscape) with logo, account pill and copyable server address; developer status strip removed.
- Version sheet lists every version; account sheet defaults to Offline and no longer shows a disabled Microsoft button.
- Fixed: with the Rust core loaded, switching account or version reset the mobile settings on screen.
- Added the `Android APK` workflow and vendored OpenSSL for the Android build.
- Releases now include a debug-signed Android APK.
- **Verification:** APK build and JVM tests pass in CI; device behaviour: NOT RUN. The app still cannot launch the game.

## 0.10.1 — 2026-12-22

### Top bar refresh
- Larger logo and wordmark; rebuilt update button showing the current and new version.
- Account pill: softer layered shadow, gradient rim tinted by account type, rounded-square avatar.

## 0.10.0 — 2026-12-22

> These binaries contain the launcher only. The Horizon engine changes below (`patches/horizon`) are not shipped in this release.

### Version and account popups, Microsoft sign-in, pack download guard, PvP settings that stick
- **UI:** version popup rebuilt in the news-deck style with far less text; account popup to match, showing sign-in progress (browser → Xbox Live → game profile) and a device-code option; new hero line; PvP module descriptions now say what each engine really does.
- **Microsoft sign-in (`crates/account-core`):** the loopback listener reads whole requests (long codes and cookie headers were cut at 4 KiB), is no longer stalled by browser preconnects, also serves `::1`, and closes on Cancel or a new attempt. Network failures on token renewal are reported as such instead of "sign-in expired"; clearing the Client ID returns to the build's own; missing error strings added. Split into `callback.rs` / `chain.rs`, with the whole chain tested against a local mock.
- **Horizon:** server resource-pack downloads dial only public addresses (spellings like `http://127.1/` and names resolving to the LAN got through before), redirects included. The held-item HUD widget also counts carried totems.
- **PvP suite:** launching no longer overwrites what was changed in-game; a setting is written only when missing or when the launcher's own choice for it changes (`content_store::managed_settings`). Java Classic now turns toggle sprint / hurt cam back off when the module is switched off.
- **Verification (local, Windows):** `pnpm typecheck` / `test` (9/9) / `build`, `cargo fmt --all --check`, clippy and tests for the changed crates pass. Real Microsoft login and in-game Horizon behaviour: NOT RUN.

### Fix Intel Iris Xe Vulkan Device-Lost Crash & Sync CI `alsa-sys` Failure
- **Horizon graphics API env var & Intel iGPU DX12 auto-routing (`crates/native-adapter/src/lib.rs`, `crates/launcher-core/src/lib.rs`, `crates/launcher-core/src/hardware_tuner.rs`):**
  - Fixed `build_native_launch_spec` to emit `HORIZON_GRAPHICS_API` (which Horizon actually reads in `graphics.rs`) alongside `WGPU_BACKEND` for `vulkan` / `dx12` / `opengl`.
  - Added `should_prefer_dx12_for_windows_gpu()` and cached `hardware_tuner::cached_hardware_profile()` so Windows Intel integrated GPUs (`Iris Xe` / `UHD` / `HD`) automatically route to `dx12` when `gpu_backend` is `auto` (and AI Tuner recommends `dx12` on `Engine::Native`), avoiding recurring Vulkan swapchain TDR `Device is lost` crashes under custom server resource-pack GUI shaders (`driver 101.7076`). Discrete GPUs (`NVIDIA`, `AMD RX`, `Intel Arc`) remain unchanged.
  - Added unit tests for `HORIZON_GRAPHICS_API` env mapping and Intel iGPU vs discrete GPU classification.
- **GitHub Actions `Sync Horizon Upstream` fix (`.github/workflows/sync-horizon-upstream.yml`):**
  - Installed `libasound2-dev`, `libudev-dev`, and `pkg-config` before compiling `horizon-client` / `horizon-game` on `ubuntu-latest`, fixing the `alsa-sys` build panic seen in run `50932162503`.
- **Safe CI-gated auto-merge & Dependabot revert (`Cargo.toml`, `Cargo.lock`, `apps/desktop/package.json`, `apps/desktop/pnpm-lock.yaml`, `.github/workflows/auto-merge-prs.yml`, `.github/dependabot.yml`):**
  - Reverted broken Dependabot major-version bumps (`ed25519-dalek 2→3`, `zip 2→9`, `sha1/sha2 0.10→0.11`, `windows-sys 0.59→0.101`, `vitest 2→5`, `typescript 5→7`, `jsdom 25→31`) that merged on `main` before CI completed (no branch protection enabled). Preserved green GitHub Actions bumps (`#7`).
  - Removed premature `gh pr merge --auto` on `pull_request` events; `auto-merge-prs.yml` now only merges inside `workflow_run` after `CI` (`verify-windows` & `verify-linux`) finishes with `SUCCESS`.
  - Configured `dependabot.yml` to ignore `version-update:semver-major` for `cargo` and `npm`.

### Signature IS7MC Update Button & Near-Autonomous GitHub Auto-Merge
- **Signature IS7MC Update UI (`apps/desktop/src/components/UpdateActionButton.tsx`, `App.tsx`, `NewsOverlay.tsx`, `SettingsModal.tsx`, `styles.css`, `App.test.tsx`):**
  - Replaced the generic `+` footer button and buried Settings ghost button with a dedicated obsidian-gold architectural HUD component (`UpdateActionButton`) featuring corner brackets, 4 live states (`idle`/`up-to-date`, `checking` cyan scan, `available` molten-gold CTA with `SHA-256` badge and version delta `vX → vY`, and `applying` progress sweep), orbital-sync hover/spin icon, and clean error/status line.
  - Hydrated update state once in `App.tsx` so Topbar (`version-pill-btn.is-update-ready` showing `vX → vY` + shimmer `CẬP NHẬT`), `NewsOverlay`, and `SettingsModal` share a single live source without duplicate API calls. All animations respect `.app-paused` and `prefers-reduced-motion`.
  - **Verification:** `pnpm typecheck = 0`, `vitest 9/9 PASS` (including new hydrated update CTA test), `pnpm build = 0` (`1.96s`).
- **Near-autonomous GitHub auto-merge (`.github/workflows/sync-horizon-upstream.yml`, `.github/workflows/auto-merge-prs.yml`, `.github/dependabot.yml`, `scripts/sync-horizon-upstream.ps1`):**
  - Enabled native GitHub repo settings (`allow_auto_merge=true`, `allow_squash_merge=true`, `delete_branch_on_merge=true`, `can_approve_pull_request_reviews=true`) and created labels `auto-merge` and `horizon-sync`.
  - Upgraded `sync-horizon-upstream.yml` to run every 6 hours with `merge_mode` (`pr-auto-merge` / `direct-main`), `dry_run`, upstream commit summary, automated conflict Issue creation/commenting (never touching `main`), `server_packs` + `horizon-game` verification, and automatic squash-merge.
  - Added `auto-merge-prs.yml` (strictly same-repo PRs only, label `auto-merge`, trusted author allowlist: `github-actions[bot]`, `dependabot[bot]`, `app/dependabot`, `ledatvipp`) + `dependabot.yml` (grouped weekly updates for `cargo`, `npm`, `github-actions`) + `-AutoCommitAndPush` flag in `scripts/sync-horizon-upstream.ps1`.
  - **Verification:** YAML validation passed for all 3 workflow/config files; `cargo fmt --all -- --check = 0`, `cargo clippy --workspace --all-targets -- -D warnings = 0`, **`68/68` Rust workspace tests PASS** (`1` ignored live Modrinth test).

### Android ARM64 Wireframe D-Pad, Mobile Controls & IS7 Horizon Upstream Sync + Pack Hardening
- **Android ARM64 clean-room controls & Rust JNI config (`crates/android-jni/src/lib.rs`, `apps/android`):**
  - Added `"torch-dpad"` preset to `VALID_TOUCH_PRESETS` and added `save_android_mobile_config` / `get_android_mobile_config` + `mobile_renderers` (`auto`, `vulkan`, `zink`, `gl4es`, `ltw`) to `crates/android-jni` with strict validation, bounds clamping (`resolution_scale` 50–100%, `gyro_sensitivity` 0.2–3.0×, `virtual_mouse_speed` 0.4–2.5×), and atomic JSON persistence.
  - Built 100% clean-room 3×3 translucent wireframe D-pad (`TORCH_DPAD`: `SNK`/`^`/`SPR`, `<`/`○`/`>`, `INV`/`v`/`ESC` with swipe-up auto-sprint and hold/toggle Sneak & Sprint), top-right `CHAT` + `MOUSE`, mid-right live `FPS` & `RAM (GiB)` telemetry (`Choreographer` + `Runtime.getRuntime()`, stopped in `onPause`), circular `JUMP`, square `USE`, and compact `ATK`.
  - Added **Chat Mode Portrait Swap (`SWAP`)** toggling landscape ↔ portrait orientation with `X` close button and quick command bar (`/spawn`, `/is`, `/warp`, `/login`).
  - Added **Virtual Mouse Mode** (relative drag cursor + `LMB`/`RMB`/`SCR↑`/`SCR↓`/`EXIT` for GUIs/chests), lifecycle-safe `GyroscopeLookController`, **Renderer / Driver picker** (`Auto`, `Vulkan`, `Zink`, `GL4ES`, `LTW`), **Resolution Scale (50%–100%)**, and **SAF JSON layout import/export** in `SettingsSheet` and `EngineHostActivity` (now extending `ComponentActivity`).
  - Added unit tests for `torch-dpad` and `MobileRuntimeConfig` in Rust (`crates/android-jni`) and JVM (`AndroidCoreContractTest.kt`). Android Gradle/APK tests remain **`NOT_RUN / PENDING ANDROID STUDIO`**.
- **IS7 Horizon RAM Optimization (`crates/native-adapter/src/pvp_suite.rs`):**
  - Added RAM/VRAM-bounded `horizon-graphics.txt` keys when `fps-core` is enabled (`textureBudgetMiB:384`, `pbrBudgetMiB:128` / `256` with shaders, `uploadBudgetKiB:4096`, `chunkUpdates:12`), leaving `vanilla-clean` at `0` (Horizon auto default).
- **IS7 Horizon Upstream Merge (`7bb1dbb1` → `7081b952`), Server Pack Hardening & Auto-Merge (`patches/horizon/is7mc-branding-and-pack-security.patch`, `upstream-pins.json`, `scripts/sync-horizon-upstream.ps1`, `.github/workflows/sync-horizon-upstream.yml`):**
  - Exported all local IS7MC changes (branding, icon, Smooth Zoom, log-spam fixes, pack security) and merged cleanly onto upstream `horizon-rust/horizon` `7081b952` (bringing Velocity transfer chat resets, `NoiseBasedAquifer` flat-grid RAM optimization, bundle lookahead sync, wind charge fall protection, and GPU culling optimizations). Resolved the single test-region conflict in `net.rs` preserving both tests.
  - Hardened server resource pack downloads in `server_packs.rs` & `download.rs`: `normalize_pack_url` (trim + `%20`), whitespace-trimmed `valid_url` / `parse_sha1`, 3-attempt exponential backoff (`400ms`, `1200ms`) on transient transport / `408`/`429`/`5xx`, atomic `.tmp` download + verify + rename for ALL requests, 64 KiB read buffer with 256 KiB progress throttling, empty-ZIP rejection, `MIN_RATIO_CHECK_UNCOMPRESSED_BYTES` raised to `128 MiB` for PackSquash/ItemsAdder compatibility, `MAX_KEPT = 8` with `.tmp` cleanup in `vacuum`, and `shrink_to_fit()` on non-transfer disconnect.
  - Upgraded `scripts/sync-horizon-upstream.ps1` (`-ExportLocalFirst`, `-RunTests`, `D:\ldc-target\horizon`, `horizon-client --lib --tests` + `horizon-game` check) and `.github/workflows/sync-horizon-upstream.yml` (`server_packs` test + `gh pr merge --auto --squash` auto-merge).
  - **Verification:** `cargo fmt --all -- --check = 0`, `cargo clippy --workspace --all-targets -- -D warnings = 0` (zero warnings), **`68/68` Rust workspace tests PASS** (1 ignored live Modrinth test), Desktop `pnpm typecheck = 0`, `vitest 8/8 PASS`, Horizon `cargo check --lib --tests -p horizon-client = 0` and `cargo check -p horizon-game = 0` on `7081b952` (`horizon-client` runtime `cargo test` **`BLOCKED_HOST_RAM`** locally due to LLVM OOM on the monolithic test binary; enabled in `sync-horizon-upstream.yml` on `ubuntu-latest`). Android Gradle / APK / JVM tests remain **`NOT_RUN / PENDING ANDROID STUDIO`**.

### Launcher Memory/CPU Leak Elimination & Android ARM64 Client Foundation
- **Zero-polling game exit watcher & clean child reaping (`crates/launcher-core/src/lib.rs`, `apps/desktop/src-tauri/src/lib.rs`):**
  - Replaced the `800ms` polling loop (`child.try_wait()`) with event-driven `tokio::select!` on `child.wait()` + `oneshot` stop signal (`running_stop_tx`), eliminating idle CPU polling during gameplay and preventing zombie handles when stopping a game.
  - Added async `child.wait()` reaping for `open_external_url` and `open_instance_folder` processes.
  - Fixed Tauri broadcast listener exiting permanently on `RecvError::Lagged(_)`.
- **Throttled progress & shared bounded resources (`crates/launcher-core/src/lib.rs`, `news_feed.rs`, `updater.rs`, `crates/account-core/src/lib.rs`):**
  - Added `80ms` atomic throttle (`should_emit_progress`) before all 5 download progress `tokio::spawn` callbacks (always forwarding `0` and completion).
  - Reused shared `OnceLock<reqwest::Client>` pools with bounded idle connections/timeouts across `AccountBroker`, `news_feed`, and `updater`.
  - Pruned stale/expired entries and capped `pending_browser` / `pending_codes` maps at `8` entries in `account-core` (`prune_stale_pending_entries_bounds_memory`).
- **Frontend leak & idle CPU/GPU fixes (`apps/desktop/src/App.tsx`, `AccountModal.tsx`, `styles.css`, `App.test.tsx`):**
  - Patched non-terminal `onEvent` progress updates in-place instead of calling `getSnapshot()` on every event; guarded `getSnapshot()` with `snapshotInFlightRef` and `disposed` cleanup.
  - Added `copyIpTimerRef` cleanup, `mountedRef` guard in `AccountModal` OAuth polling, and `visibilitychange` + running-game pause (`.app-paused` pauses animations/transitions and `BlurWord` interval / `ShowcaseDeck` rotation).
- **Android ARM64 Client — Platform Services, Touch HUD Editor & Extended JNI Contracts (`crates/android-jni`, `apps/android`):**
  - Extended `crates/android-jni` with `probe_capabilities`, `set_pvp_suite`, `save_touch_layout` / `get_touch_layout` (atomic JSON with preset allowlist & numeric clamping), and consent-gated `export_redacted_diagnostics`.
  - Added Android Studio config (`gradle.properties`, `gradle-wrapper.properties` pinning Gradle `8.10.2`), adaptive vector icon, `Theme.IS7MC.Launcher` / `Theme.IS7MC.Game` (`shortEdges` cutout), and `FileProvider` allowlist (`file_paths.xml`).
  - Built 10 clean-room platform service modules (`ImmersiveController`, `MouseCaptureController`, `GamepadInputMapper`, `ImeTextMirror`, `SecureTokenStore`, `SafeLinks`, `GameFileManager` with SAF ZIP traversal guard & MediaStore export, `CrashReporter` with redaction, `DeviceProbe`, and `SessionForegroundService`).
  - Built 12-button multi-touch PvP overlay & drag-and-drop full-screen HUD editor (`TouchControlModels`, `TouchControlOverlay`) hosted in `EngineHostActivity` (`EXTRA_EDIT_HUD_ONLY = true`), wired into `MainActivity` / `SettingsSheet` alongside SAF pack import, diagnostics sharing, and real device info.
  - Added JVM contract unit tests (`AndroidCoreContractTest.kt`).
  - **Verification:** `cargo fmt --all -- --check = 0`, `cargo clippy --workspace --all-targets -- -D warnings = 0`, **`68/68` Rust workspace tests PASS** (1 ignored live Modrinth test), Desktop `pnpm typecheck = 0`, `vitest 8/8 PASS`. Android Gradle / APK / JVM tests remain **`NOT_RUN / PENDING ANDROID STUDIO`**.
- **Android ARM64 Client foundation (`crates/android-jni`, `apps/android`):**
  - Upgraded `crates/android-jni` to route bounded UTF-8 JSON commands (`handshake`, `init`, `get_snapshot`, `list_versions`, `create_offline_profile`, `select_account`, `remove_account`, `save_profile`, `set_language`, `get_server_status`, `cache_preview`, `cache_cleanup`, `shutdown`) into `LauncherOrchestrator` on a compact 2-thread Tokio runtime (`is7mc-android-core`), with full `catch_unwind` FFI guards and unit tests.
  - Added NDK C JNI shim (`is7mc_jni_bridge.c` + `CMakeLists.txt`), updated Gradle/Manifest, implemented clean Kotlin MVVM (`LauncherModels`, `LauncherRepository` with `Dispatchers.IO` + atomic persistence, `LauncherViewModel`), Compose sheets (`HomeScreen`, `VersionSheet`, `AccountSheet`, `SettingsSheet`), and leak-safe `EngineHostActivity` (`SurfaceView` lifecycle).
  - Android Gradle APK build & physical ARM64 QA remain `BLOCKED / NOT_RUN` on this host (Android SDK/NDK/Gradle not installed).
- **Verification:** `pnpm typecheck = 0`, `vitest 8/8 PASS`, `pnpm build = 0` (`3.59s`), `cargo fmt --all -- --check = 0`, `cargo clippy --workspace --all-targets -- -D warnings = 0` (zero warnings), **`68/68` Rust workspace tests PASS** (1 ignored live Modrinth test), `cargo check -p ld-client-desktop = 0`.
- Rotate between SkyBlock and Tu Tiên illustrations in the IS7MC server banner. The backdrop stays still while a dialog is open, when the banner is collapsed, or when reduced motion is enabled.

## 0.9.0 — 2026-12-21

### Curated Fabric PvP & Boost FPS Modpacks + 1:1 Rust Native Horizon PvP Suite
- **Shared PvP preset & module contracts (`crates/launcher-contracts/src/lib.rs`):** added `VALID_PVP_PRESETS` (`fps-boost`, `pvp-fps`, `pvp-pro`, `vanilla-clean`), `VALID_PVP_MODULES` (17 anti-cheat-clean modules), `default_modules_for_preset()`, strict allowlist validation, and backward-compatible `pvp_preset` / `pvp_modules` fields on `LauncherProfile` and `ProfilePatch`.
- **Expanded Modrinth-verified Fabric PvP & FPS Boost catalog (`crates/classic-adapter/src/fabric_mods.rs`, `installer.rs`):**
  - Researched and verified live on Modrinth API for both **1.21.4 and 1.21.11** (28 curated entries including auto-pulled transitive dependencies `fabric-api`, `cloth-config`, `ukulib`, `placeholder-api`):
    - **FPS Core:** `sodium`, `sodium-extra`, `reeses-sodium-options`, `lithium`, `ferrite-core`, `immediatelyfast`, `dynamic-fps`, `entityculling`, `moreculling`, `badoptimizations`, `krypton`, `fastquit`, `language-reload`.
    - **PvP & QoL (100% GrimAC Safe):** `axolotlclient` (Keystrokes, CPS, FPS, Ping, Combo, Reach display, Armor, Effects, Custom Crosshair, Low Fire, Hit Color, ToggleSprint, Zoom, HUD Editor), `betterhurtcam`, `gamma-utils`, `appleskin`, `mouse-tweaks`, `chat-heads`, `totemcounter`, `shulkerboxtooltip`, `modmenu`, `lambdynamiclights`, and opt-in `iris`.
  - Added transitive dependency closure (`select_fabric_mods_for_profile`), fixed-point missing-dependency pruning (`filter_missing_dependencies`), `profile_fingerprint` invalidation inside `.is7mc-managed-mods.json` TTL fast-path, and non-destructive `apply_classic_pvp_options()` (`toggleSprint`, `toggleCrouch`, `damageTiltStrength`).
- **1:1 Rust Native PvP & FPS Boost port for IS7 Horizon (`crates/native-adapter/src/pvp_suite.rs`, `crates/launcher-core/src/lib.rs`, `engines/horizon`):**
  - Exact 1:1 mapping across **`horizon-extras.txt`**, **`horizon-graphics.txt`**, and **`options.txt`**: all 13 HUD widgets (Editor key `Right Shift`), Custom Crosshair & cyan Block Outline, Low Fire (`40%`), Shield (`70%`), Totem (`60%`), Hit Color & Numeric Enchants, Toggle Sprint/Sneak, Reduced Hurt Cam (`0.25`), Fullbright (`G`, SP/LAN fair-play), built-in Smooth Zoom (`C`, `4×`), Chat QoL (`Timestamp`/`Compact`/`Copy`/`Ctrl+F`/`Animation`), Dynamic Lights, visual-only 1.8.9 combat feel (`combatRules:false`), plus full native graphics culling (`entityCulling:async`, `particleCulling:async`, `gpuCulling:auto`, `leafCulling:hidden`, `parallelTick:auto`, 7× `blockEntityCache*`, and opt-in `shadowCache`).
  - Split isolated module controls for `totem-kit` (`hudHeld`, `totemSize:60`, `blockEntityCacheShulkerBoxes`), `network-krypton` (`autoReconnect`, `uiSoundReserve`), and `shaders-iris` (`shadowCache`).
  - Patched built-in native Smooth Zoom fallback inside `engines/horizon` (`game/interface/extras.rs`) so holding `zoomKey` (`C`) works directly without requiring an external Zoom mod.
  - Non-destructive atomic merging preserves player customizations (`hudPlace:*`, `lastShaderPack`, `pickedShaderPack`, `graphicsApi`, `fov`, keybinds). Auto-applies on `save_profile()` and before launch for `Engine::Native`.
- **Launcher UI (`apps/desktop/src/pvpCatalog.ts`, `VersionModal.tsx`, `SettingsModal.tsx`, `styles.css`, `i18n.ts`, `App.tsx`, `App.test.tsx`):**
  - Added compact 4-preset PvP & Boost FPS selector with `100% Sạch Anti-Cheat` badge inside `VersionModal` for both **Fabric tối ưu** and **IS7 Horizon**.
  - Added dedicated **`PvP & Mods`** tab in `SettingsModal` showing engine mode, hotkeys, 4 quick presets, and a 3-group toggle grid mapping each module 1:1 to its Fabric mod or Rust Native Horizon feature.
- **Verification:** `pnpm typecheck = 0`, `vitest 7/7 PASS`, `pnpm build = 0` (`1.12s`), `cargo fmt --all -- --check = 0`, `cargo clippy --workspace --all-targets -- -D warnings = 0` (zero warnings), **`66/66` Rust workspace tests PASS** (1 ignored live Modrinth test), release `ld-client-desktop.exe` **`6,401,536` bytes (`6.10 MiB`)** (SHA-256 `6C245AC13D3C41D81177F4B0B696134F7B3F62A9970888EE3A240FA17463D5A4`), rebuilt `horizon-client.exe` **`163,526,144` bytes (`155.95 MiB`)** (SHA-256 `D1FF9742449520B423B175AF459A1A930C0B38179DF03CE70E85635F2F60C687`, includes built-in native Smooth Zoom + 3 log-spam fixes).

## 0.8.2 — 2026-12-21

### Faster Downloads & Launch Pipeline, Horizon Game Log Fixes, Upgraded AI Tuner UI & Linux CI Fix
- **Faster downloads & game startup (`crates/classic-adapter/src/fabric_mods.rs`, `installer.rs`, `java_runtime.rs`, `lib.rs`, `crates/launcher-core/src/lib.rs`):**
  - Concurrent Modrinth metadata resolution (`buffer_unordered(7)`), `MOD_CONCURRENCY` `4` → `8`, 6-hour verified mod manifest TTL fast-path, and zero-copy `hard_link` sync (with copy fallback) into `mods/`.
  - Boosted `LIB_CONCURRENCY` `12` → `24`, `ASSET_CONCURRENCY` `16` → `32`, `MAX_CONCURRENT` (Java) `12` → `24` with pooled keep-alive `reqwest` clients (`tcp_nodelay`, `connect_timeout(10s)`, `read_timeout(30s)`), removing the hard 45s total download timeout on large files.
  - Added 3× retry with exponential backoff to Mojang Java runtime downloads.
  - Added O(1) size fast-path checks for already-verified libraries/client/server/Java files, 6-hour cached Fabric Loader profile JSON, `.natives-stamp` extraction skip, and `.verified` asset-index stamp (only written when 0 asset downloads fail).
  - Parallelized Classic Fabric mod sync + Java runtime ensure and Native Java 25 + Mojang 26.4.1 preparation with `tokio::try_join!`.
  - Tuned G1GC startup/pause flags (`balanced` / `high-throughput`: `G1MixedGCCountTarget=4`, `InitiatingHeapOccupancyPercent=15`, `G1MixedGCLiveThresholdPercent=90`, `G1RSetUpdatingPauseTimePercent=5`, `SurvivorRatio=32`, `PerfDisableSharedMem`, `MaxTenuringThreshold=1`; capped `-Xms` to `2048M` on non-`high-throughput` presets for faster JVM boot).
- **IS7 Horizon game log fixes (`engines/horizon`):**
  - Guarded `World::mark_dirty` against Paper/Spigot virtual-GUI sentinel coordinate `i32::MIN >> 4` (`-134217728`), stopping 50+ `No data for position: chunk (-134217728, 0)` warnings per session.
  - Demoted `Horizon: ignoring minecraft:ambient_entity_effect: no such vanilla particle in this version` from `warn!` to `debug!`.
  - Filtered noisy `symphonia*` `Info` demuxer logs in `Logger::enabled` (preserving `Warn`/`Error`).
- **Upgraded AI Điều chỉnh UI (`apps/desktop/src/components/SettingsModal.tsx`, `styles.css`):**
  - Integrated hardware grade badge (`S` / `A` / `B` / `C`), unified CPU/GPU/RAM telemetry cards with inline score bars and bottleneck badge, AI diagnosis callout, structured 3-preset selector cards with category tags and quick specs (`chunks · FPS · RAM`), side-by-side Before → After diff grid with change highlights, and matching-state indicator.
- **CI & Workspace hygiene (`apps/desktop/src/__tests__/App.test.tsx`, `apps/desktop/src-tauri/Cargo.toml`):**
  - Fixed Linux CI `verify-linux` test mismatch on `.promo-title` regex (`IS7MC NETWORK` vs local `IS7MC.NET`).
  - Inherited `repository.workspace = true` and `homepage.workspace = true` in `ld-client-desktop` to eliminate Cargo unused-field warnings.
- **Verification:** `pnpm typecheck = 0`, `vitest 6/6 PASS`, `pnpm build = 0` (`1.81s`), `cargo fmt --all -- --check = 0`, `cargo clippy --workspace --all-targets -- -D warnings = 0` (zero warnings), **`61/61` Rust workspace tests PASS** (1 ignored live Modrinth test), release `ld-client-desktop.exe` **`6,346,240` bytes (`6.05 MiB`)** (SHA-256 `CB659F17D8FCABD9E1E6DAEE975FDAF337A05333C0FFD4D13104D2030B45193F`). Horizon source fixes are applied in `engines/horizon` (`horizon-client-lib` compiled cleanly); final `horizon-client.exe` relink was blocked by low free disk space on `D:` (`os error 112`, `0.28 GB` free) — free space on `D:` before rerunning the Horizon release link.

## 0.8.1 — 2026-12-21

### Linux x64 Support, CI Verification & Dual-Platform GitHub Releases
- **Linux runtime (`apps/desktop/src-tauri/src/lib.rs`, `crates/content-store/src/lib.rs`, `crates/launcher-core/src/hardware_tuner.rs`):**
  - Added `xdg-open` handlers for `open_external_url` and `open_instance_folder` on Linux (`#[cfg(target_os = "linux")]`).
  - Added XDG data directory resolution (`$XDG_DATA_HOME/is7mc-launcher` → `~/.local/share/is7mc-launcher`).
  - Added `/proc/meminfo` RAM detection (`MemTotal` / `MemAvailable`) for AI Điều chỉnh on Linux.
- **Linux auto-updater (`crates/launcher-core/src/updater.rs`):** added `LINUX_RELEASE_ASSET_NAME` (`ld-client-desktop-linux-x86_64`), OS-aware `platform_release_asset_name()`, `0o755` executable mode after atomic swap on Unix, and dual-platform checksum test coverage.
- **GitHub Actions CI & Release (`.github/workflows/ci.yml`, `.github/workflows/release.yml`):**
  - Added `verify-linux` job (`ubuntu-22.04` with Tauri 2 WebKitGTK dependencies).
  - Upgraded `release.yml` to build **Windows x64** (`ld-client-desktop.exe`) and **Linux x64** (`ld-client-desktop-linux-x86_64` + `ld-client-desktop-linux-x86_64.tar.gz` containing `.desktop` entry, icon, and setup notes) in parallel with unified `SHA256SUMS.txt` and extracted `CHANGELOG.md` notes.
- **Verification:** `pnpm typecheck = 0`, `vitest 6/6 PASS`, `pnpm build = 0`, `cargo fmt --all = 0`, `cargo clippy --workspace --all-targets -- -D warnings = 0`, Rust workspace tests **PASS** (1 ignored), release `ld-client-desktop.exe` **`6,324,224` bytes (`6.03 MiB`)** (SHA-256 `F6F81BE3E57207B812468A7DA5CEA5D083A0FA16F7FFDD8176B6E54440CFA3FF`).

## 0.8.0 — 2026-12-21

### Production Download Reliability, Deep GitHub Integration, Live Auto-Updating Changelog & IS7 Horizon Runtime Fixes
- **Hardened streaming download engine (`crates/classic-adapter/src/installer.rs`, `fabric_mods.rs`):** upgraded Mojang & Modrinth downloads to incremental streaming SHA-1 hashing into unique `.part-*` temp files, **3 retry attempts with exponential backoff** (`300ms` / `900ms` / `1800ms`) on transient network errors, HTTP `429`/`5xx`, or checksum mismatch, cleanup on failure, atomic rename retries for transient Windows AV locks, and `connect_timeout(10s)` + `read_timeout(30s)`.
- **Auto-updating launcher & engine with clean single-instance handoff (`crates/launcher-core/src/updater.rs`, `apps/desktop/src-tauri/src/lib.rs`):**
  - Added retry/backoff for GitHub Releases API, `SHA256SUMS.txt`, and streamed asset downloads.
  - Supports optional atomic SHA-256-verified updates for `horizon-client.exe` alongside `ld-client-desktop.exe` (with backup + rollback on failure).
  - Added `IS7MC_UPDATE_HANDOFF=1` mutex wait + delayed `app.exit(0)` so relaunched updates cleanly acquire the Win32 single-instance lock.
- **Auto-updating live Changelog & News Feed (`crates/launcher-core/src/news_feed.rs`, `manifest-core/src/lib.rs`, `launcher-core/src/lib.rs`):**
  - Concurrently fetches live Discord announcements (`is7mc.net/api/discord/messages`), **GitHub Releases**, and live **`CHANGELOG.md`** (`raw.githubusercontent.com/ledatvipp/IS7MC-Client/main/CHANGELOG.md`), deduplicates by version, caches atomically to `news-cache.json` for offline access, and falls back to bundled v0.8.0 entries.
- **Deep GitHub repository hooks (`.github/workflows/ci.yml`, `.github/workflows/release.yml`, `.github/ISSUE_TEMPLATE/`, `Cargo.toml`, `package.json`, `NewsOverlay.tsx`, `ErrorModal.tsx`, `SettingsModal.tsx`):**
  - Added Windows CI workflow on `main` (frontend typecheck/test/build + `cargo fmt/clippy/test`), upgraded Release workflow to attach `CHANGELOG.md` and auto-extract matching version notes from `CHANGELOG.md`, and added `bug_report.yml` & `feature_request.yml` issue templates.
  - Wired **auto update check** on opening News Overlay, **Mở trên GitHub** & **GitHub** buttons, **Báo lỗi GitHub** in `ErrorModal` (error code only, zero secrets), and **Cập nhật ngay** / **GitHub Repo** / **Báo lỗi** in `SettingsModal`.
- **UI cleanup (`AccountModal.tsx`, `i18n.ts`, `App.test.tsx`):** removed the redundant Offline warning banner (`Chỉ dùng cho singleplayer / LAN / server offline-mode cho phép...`).
- **IS7 Horizon runtime & taskbar icon fixes (`engines/horizon`, `crates/content-store/src/servers_dat.rs`, `crates/native-adapter/src/lib.rs`, `crates/launcher-core/src/lib.rs`):**
  - Fixed `timeline minecraft:day: no clock` disconnect on `1.21.11` servers by synthesizing the default `minecraft:overworld` clock when missing (`lan/data/world.rs`).
  - Relaxed server resource pack ZIP guard limits (`100k` entries, `2 GiB`, ratio `500` above `64 MiB`, `from_utf8_lossy` filenames while still blocking traversal), bumped timeout `30s` → `60s`, and added `acceptTextures: 1` to seeded `servers.dat` entries.
  - Added WGSL `@invariant` on `@builtin(position)` in `stars.wgsl`, `terrain.wgsl`, and `entity.wgsl` — eliminating **all** depth-`Equal` validation warnings on Intel Iris Xe Vulkan (`INVARIANT_WARNINGS=0`).
  - Guarded `mark_dirty` against virtual-GUI coordinates (`i32::MIN`) to stop `No data for position: chunk (-134217728, 0)` warning spam.
  - Added dynamic **Minecraft window & taskbar icon** loaded from the player's own local asset index (`IS7MC_WINDOW_ICON_PNG`, IS7MC PNG fallback) plus `OUT_DIR` `.ico` staging for GNU `windres` (`PE_ICON_GROUP_COUNT=1`, live `WM_GETICON` verified).
  - Enabled `strip = "symbols"` in `engines/horizon/Cargo.toml` (cleanly stripped `horizon-client.exe`: **`163,526,144` bytes** / `155.95 MiB`, SHA-256 `5BEA81FD3353BA5024506AD408E07367C2C118C0B6C1A89AD767C48A52944D05` — full standalone native Rust game engine + Wasmtime/Cranelift + wgpu/Vulkan/DX12, distinct from the **`6.03 MiB`** launcher).
- **Verification:** `pnpm typecheck = 0`, `vitest 6/6 PASS`, `pnpm build = 0` (`1.21s`), `cargo fmt --all -- --check = 0`, `cargo clippy --workspace --all-targets -- -D warnings = 0`, **`59/59` Rust workspace tests PASS** (1 ignored live Modrinth test), release `ld-client-desktop.exe` **`6,326,784` bytes (`6.03 MiB`)** (SHA-256 `6F314ED6BE21116F544514042478FB8E0EF83A97A5726FEDD02451A8315A3072`).
- **Capture:** live extracted Minecraft grass-block taskbar/window icon at [horizon-window-icon-v16-verified.png](docs/QA/runs/m1-20261220/horizon-window-icon-v16-verified.png).

## 0.7.9 — 2026-12-21

### Fix Horizon `"Offline developer session: single-player only."` Error
- **Root cause:** `crates/native-adapter/src/lib.rs` passed `--developer-single-player` whenever launching without a Microsoft session, which causes Horizon (`developer_launch.rs`) to block all LAN and offline-mode multiplayer joins.
- **Fix (`crates/native-adapter/src/lib.rs`, `crates/launcher-core/src/lib.rs`):** stopped passing `--developer-single-player` for Offline profiles, added `offline_player_name` passing `--name <name>` and `HORIZON_PLAYER_NAME`, and explicitly stripped `HORIZON_SESSION_FILE` from child env (preserving strict separation from Microsoft accounts; online-mode-only servers still reject offline joins).
- **Verification:** `cargo fmt --check = 0`, `cargo clippy --workspace --all-targets -- -D warnings = 0`, `native-adapter` `3/3 PASS`, `launcher-core` `12/12 PASS`, release `ld-client-desktop.exe` **`6,264,832` bytes** (SHA-256 `10E767EE29753C04BA54F833337F1D242376C940C71888373A92D501A32BDE16`).

## 0.7.8 — 2026-12-21

### Remove Redundant Footer Close Button in Account Modal
- Removed the duplicate footer `Đóng` / `Close` button from `apps/desktop/src/components/AccountModal.tsx` (top-right `X` button, backdrop click, and `Escape` remain).
- Added regression assertion in `apps/desktop/src/__tests__/App.test.tsx` confirming only the icon-only `X` close button exists.
- **Verification:** `pnpm typecheck = 0`, `vitest 6/6 PASS`, `pnpm build = 0` (`2.14s`), release `ld-client-desktop.exe` **`6,263,808` bytes** (SHA-256 `F4EA827A496873FD079AB7C02443E08F5C150AFE60EC351C248A00DA559B411B`).

## 0.7.7 — 2026-12-21

### Rename User-Facing Branding from `IS7MC Client` to `IS7MC Launcher`
- Updated hero heading (`App.tsx`: `IS7MC LAUNCHER`, `.hero-heading` sized `clamp(38px, 4.35vw, 54px)` in `styles.css` so it stays single-line with clearance beside the promo card), `<title>` & boot preloader (`index.html`), localized VI/EN copy (`i18n.ts`, `AccountModal.tsx`), Tauri product/window title (`tauri.conf.json`) + single-instance Win32 `FindWindowW` matcher (`apps/desktop/src-tauri/src/lib.rs`), Microsoft OAuth callback HTML (`crates/account-core/src/lib.rs`), and news feed author metadata (`crates/launcher-core/src/news_feed.rs`).
- Preserved technical identifiers (`ld-client-desktop`, `net.is7mc.ldclient`, `IS7MC_MS_CLIENT_ID`, `horizon-client.exe`, GitHub URL) and the user-provided raster PNG logo (`is7mc-logo.png` / `icon.ico`).
- **Verification:** `pnpm typecheck = 0`, `vitest 6/6 PASS` (added `IS7MC LAUNCHER` heading assertion), `pnpm build = 0`, `cargo fmt --check = 0`, `cargo clippy --workspace --all-targets -- -D warnings = 0`, `account-core` `5/5 PASS`, `launcher-core` `12/12 PASS`, release `ld-client-desktop.exe` **`6,263,808` bytes** (SHA-256 `A1026C777816A5BD5AC978434C9362349593A1EC679543485FB1B82883554C7C`).
- **Captures:** [desktop-preloader-v15-verified.png](docs/QA/runs/m1-20261220/desktop-preloader-v15-verified.png) & [desktop-home-v15-verified.png](docs/QA/runs/m1-20261220/desktop-home-v15-verified.png).

## 0.7.6 — 2026-12-21

### Hybrid Windows `.exe` Icon, Upgraded Large Dynamic Island, Auth Shake, `2.45s` 4-Step Preloader & Size Optimization
- **Hybrid Win32 `icon.ico` & Explorer icon cache refresh (`apps/desktop/src-tauri/icons/icon.ico`, `tauri.conf.json`):** rebuilt `icon.ico` (`116,210` bytes) with **32-bit DIB BMP** for `16×16`, `32×32`, `48×48` and compressed PNG for `128×128`, `256×256` from the `IS7MC CLIENT` transparent PNG; removed redundant `128x128@2x.png` (`77,029` bytes) and refreshed Windows Shell icon cache via `SHChangeNotify` + `ie4uinit.exe -show`. Verified both `16×16` and `32×32` icons directly inside the compiled `.exe`.
- **Upgraded large centered Dynamic Island (`apps/desktop/src/App.tsx`, `styles.css`):** moved account selector from the right edge to a floating OLED-style pill centered in the `58px` topbar (`min-width: 288px`, `height: 48px`, `32px` `PlayerHead` avatar with status live pip, `NGƯỜI CHƠI / TÀI KHOẢN` eyebrow + bold IGN, `MS` / `OFFLINE` / `ĐĂNG NHẬP` badge, rounded chevron pill, top glass sheen, cyan→amber bottom micro-rim, spring hover morph).
- **Simultaneous auth shake (`App.tsx`, `styles.css`, `App.test.tsx`):** clicking **`CHƠI NGAY`** without an active account triggers `shake-alert` on **both** the Play button and the centered Dynamic Island (`Chọn tài khoản!`) without invoking `beginPlay` or opening an error dialog (`prefers-reduced-motion` aware).
- **4-step `2.45s` boot preloader (`App.tsx`, `index.html`):** stepped progression (`0.28` → `0.56` at `580ms` → `0.82` at `1250ms` → `1.0` at `1850ms`), holds `2450ms` (`0ms` under reduced motion), fades out (`0.42s`), and removes cleanly (`4500ms` safety cap).
- **Launcher size optimization:** resized `is7mc-logo.png` (`47,028` → `30,629` bytes), recompressed `backdrop-tutien.jpg` (`149,352` → `78,339` bytes), enabled Vite `sourcemap: false`, `assetsInlineLimit: 0`, and `cssMinify: true` (`index.css` `75.21 kB` / gzip `29.96 kB` → **`54.21 kB` / gzip `10.78 kB`**), and removed unused `tokio/signal` feature (`Cargo.toml`).
- **Verification:** `pnpm typecheck = 0`, `vitest 6/6 PASS`, `pnpm build = 0`, `fmt = 0`, `clippy -D warnings = 0`, **`57/57` Rust tests PASS** (1 ignored), release `ld-client-desktop.exe` **`6,263,808` bytes** (down from `6,351,872` bytes, **`-88,064` bytes / `-86.0 KiB`** even with the larger Dynamic Island and bundled promo banners; SHA-256 `92977945C42E5C525AA1A3F14A2701E1EB6668836F94770552E536618F387F71`).
- **Captures:** [exe-icon-16-v14-verified.png](docs/QA/runs/m1-20261220/exe-icon-16-v14-verified.png), [exe-icon-32-v14-verified.png](docs/QA/runs/m1-20261220/exe-icon-32-v14-verified.png), [desktop-preloader-v14-verified.png](docs/QA/runs/m1-20261220/desktop-preloader-v14-verified.png), and [desktop-home-v14-verified.png](docs/QA/runs/m1-20261220/desktop-home-v14-verified.png).

## 0.7.5 — 2026-12-21

### Upgraded Boot Preloader Visuals & Smooth 1.15s Timing
- **Redesigned `#boot-preloader` (`apps/desktop/index.html`, zero inline `<script>`, CSP-safe):** added dual **cyan + amber** ambient glow matching the new `IS7MC CLIENT` logo, masked architectural grid, 4 subtle corner brackets, counter-rotating dual rings (`116px` amber outer + `96px` cyan inner), enlarged `74×74` logo with `bpPopIn`, `28px` gradient title, live status line (`#boot-preloader-status`), and GPU-composited `#boot-preloader-fill` progress bar with shimmer (`prefers-reduced-motion` aware).
- **Smooth `1.15s` progression (`apps/desktop/src/App.tsx`):** steps progress `0.28` → `0.55` (*`ĐANG TẢI CẤU HÌNH...`*) → `1.0` (*`SẴN SÀNG`*), holds `minMs = 1150ms` (`0ms` under reduced motion), fades out (`scale(1.03)`, `0.38s`), and removes the overlay node from the DOM (`3000ms` safety cap).
- **Verification:** `pnpm typecheck = 0`, `vitest 5/5 PASS`, `pnpm build = 0`, release `ld-client-desktop.exe` **`6,351,872` bytes** (SHA-256 `6D81E7456518551D14401E01D2D2B9D9BC029970C06EA239D196BE2A29E7F654`), live captures at [desktop-preloader-v13-verified.png](docs/QA/runs/m1-20261220/desktop-preloader-v13-verified.png) and [desktop-home-v13-verified.png](docs/QA/runs/m1-20261220/desktop-home-v13-verified.png).

## 0.7.4 — 2026-12-21

### New `IS7MC CLIENT` Logo, Preloader Emblem & Multi-Size Windows Taskbar/Exe Icon
- Updated UI logo (`apps/desktop/src/assets/is7mc-logo.png`, `192×192` transparent RGBA PNG, `47,028` bytes), favicon & boot preloader emblem (`apps/desktop/index.html`), and topbar `.brand-logo-img` (`28×28`, `styles.css`).
- Generated full Tauri/Windows icon set in `apps/desktop/src-tauri/icons/`: `32x32.png`, `128x128.png`, `128x128@2x.png` (`256×256`), and multi-resolution PNG-in-ICO `icon.ico` (**7 sizes: `16, 24, 32, 48, 64, 128, 256` px**, `118,228` bytes); registered in `tauri.conf.json`.
- Re-embedded the new icon resource into `ld-client-desktop.exe` (`6,351,360` bytes, SHA-256 `E0AFED57AD5BC58F7C549EC6B32D33675471D5F88CD22BC81A540171F1918D98`).
- **Verification:** `pnpm typecheck = 0`, `vitest 5/5 PASS`, `pnpm build = 0`, Windows `ExtractAssociatedIcon` verified at [exe-icon-v12-verified.png](docs/QA/runs/m1-20261220/exe-icon-v12-verified.png), live captures at [desktop-preloader-v12-verified.png](docs/QA/runs/m1-20261220/desktop-preloader-v12-verified.png) and [desktop-home-v12-verified.png](docs/QA/runs/m1-20261220/desktop-home-v12-verified.png).

## 0.7.3 — 2026-12-21

### Windows Deep Optimization & Instant Obsidian/Amber Boot Preloader
- **Zero-spawn Java discovery (`crates/classic-adapter/src/lib.rs`):** parses `<java_home>/release` (`JAVA_VERSION`, `IMPLEMENTOR`) directly in `probe_java_executable()` before falling back to `java.exe -version` (`CREATE_NO_WINDOW`). On Windows with JDK 8/21/25, startup now spawns **0 `java.exe` and 0 `conhost.exe` processes (even hidden)** and `classic-adapter` tests dropped from `1.15s` → **`0.03s`**.
- **Single-instance guard & D-drive WebView2 cache (`apps/desktop/src-tauri/src/lib.rs`, `Cargo.toml`, `apps/desktop/src-tauri/Cargo.toml`):**
  - Win32 `CreateMutexW` (`Local\IS7MC_LD_CLIENT_SINGLE_INSTANCE`) prevents duplicate launcher instances (restores & focuses the existing `"IS7MC Client"` window and exits immediately; bypass with `IS7MC_ALLOW_MULTI=1`).
  - Routes `WEBVIEW2_USER_DATA_FOLDER` to `<data_root>/webview2` on `D:\` so `C:\` never accumulates browser cache.
- **Instant CSP-safe boot preloader & zero white flash (`apps/desktop/index.html`, `main.tsx`, `App.tsx`, `tauri.conf.json`):**
  - Added critical inline HTML/CSS preloader (zero inline `<script>`, complies with `script-src 'self'`) featuring the obsidian grid, amber radial glow, rotating hexagonal ring, `IS7MC CLIENT`, and GPU-composited progress bar (`prefers-reduced-motion` aware).
  - Starts window hidden (`"visible": false`, `#08090D`) and invokes `show_main_window` on first `requestAnimationFrame` (with 450ms Rust fallback) to eliminate WebView2 white flash; removes `#boot-preloader` from the DOM after `loadAll()` completes (`min 320ms`, `2200ms` safety cap).
- **Render & startup polish (`App.tsx`, `styles.css`):** deferred background `checkUpdate()` by `1200ms`, added `decoding="async"` on images, and added `content-visibility: auto` on `.version-list` and `.news-list-scroll`.
- **Verification:** `pnpm typecheck = 0`, `vitest 5/5 PASS`, `pnpm build = 0`, `fmt = 0`, `clippy -D warnings = 0`, **57/57 Rust tests PASS** (`parses_jdk_release_file_without_spawning_java` added), release `ld-client-desktop.exe` **`6,220,288` bytes** (SHA-256 `EC37091B3216ACCA3F5E3C1CE81B0DD3C9A87F232721171410ECE5A1896E8984`), PE Subsystem `2` (`WINDOWS_GUI`), **`0` `java.exe`/`conhost.exe` spawned**, **0 visible console windows**, single-instance verified (`COUNT=1`), `<data_root>\webview2` verified, cold start **`358 ms`**, idle WS **`31.2 MiB`**.
- **Captures:** [desktop-preloader-v11-verified.png](docs/QA/runs/m1-20261220/desktop-preloader-v11-verified.png) & [desktop-home-v11-verified.png](docs/QA/runs/m1-20261220/desktop-home-v11-verified.png).

## 0.7.2 — 2026-12-21

### Bottom-Right Dock Utilities, No Maximize Button & `www.is7mc.net`
- Moved icon-only **Settings (`⚙️`)** and **Open Folder (`📁`)** buttons into the bottom-right dock beside compact `01 //` and `02 //` telemetry cells (`App.tsx`, `styles.css`), restoring generous spacing for **`CHƠI NGAY`** and **`Phiên bản`**.
- Removed the **Maximize** button from the custom frameless title bar (keeping **Minimize** & **Close** only) and set `"maximizable": false` in `apps/desktop/src-tauri/tauri.conf.json`.
- Updated the **Website / Trang chủ** button URL to **`https://www.is7mc.net/`** (`promoConfig.ts`) and added `https://www.is7mc.net/` to the `open_external_url` allowlist (`apps/desktop/src-tauri/src/lib.rs`).
- **Verification:** `pnpm typecheck = 0`, `vitest 5/5 PASS`, `pnpm build = 0`, `fmt = 0`, `clippy -D warnings = 0`, **56/56 Rust tests PASS**, release `ld-client-desktop.exe` **`5,869,056` bytes** (SHA-256 `0FD80EA396D95025D48CF159C9D2B488296535B838B4186AA73B1E3456E7F39B`), PE Subsystem `2` (`WINDOWS_GUI`), **0 visible console windows**, cold start **`657 ms`**, idle WS **`30.5 MiB`**, live capture at `docs/QA/runs/m1-20261220/desktop-home-v10-verified.png`.

## 0.7.1 — 2026-12-21

### Open Game Folder Button
- Added safe backend resolver `LauncherOrchestrator::resolve_instance_game_dir()` (`crates/launcher-core/src/lib.rs`) ensuring the active instance directory exists strictly inside `layout.root` (never accepts arbitrary paths from UI).
- Added Tauri command `open_instance_folder` (`apps/desktop/src-tauri/src/lib.rs`) opening the instance directory via `explorer.exe` with `CREATE_NO_WINDOW` + `Stdio::null()`.
- Added icon-only **Folder** button (`Mở thư mục game` / `Open game folder`) beside Settings in `App.tsx`, balanced all 4 hero action controls cleanly on a single row (`styles.css`), and added frontend + Rust assertions.
- **Verification:** `pnpm typecheck = 0`, `vitest 5/5 PASS`, `pnpm build = 0`, `fmt = 0`, `clippy -D warnings = 0`, **56/56 Rust tests PASS**, release `ld-client-desktop.exe` **`5,869,056` bytes** (SHA-256 `7E962E59411D491E3817EEE952AB407744D71C3166F59327CE0FE44EA6F17834`), PE Subsystem `2` (`WINDOWS_GUI`), **0 visible console windows**, cold start **`380 ms`**, idle WS **`33.2 MiB`**, live captures at `docs/QA/runs/m1-20261220/desktop-home-v9-verified.png` and `docs/QA/runs/m1-20261220/account-modal-pkce-verified.png`.

## 0.7.0 — 2026-12-21

### `is7mc.net`, Redesigned `VersionModal`, Collapsible Server Promo Banner, 5.59 MiB Size Optimization, Browser PKCE OAuth, Horizon Protocol Pin & GitHub Public Auto-Updater
- **IP & version defaults (`crates/launcher-contracts`, `content-store`, `classic-adapter`, `native-adapter`, `apps/desktop`, `apps/android`):**
  - Switched default server IP from `play.is7mc.net` to **`is7mc.net`** across launcher core, `servers.dat` NBT seeder (keeps dedup for both `is7mc.net` and `play.is7mc.net`), default `options.txt`, news chips, Android shell, and Desktop UI.
  - Switched `DEFAULT_TARGET_VERSION` to latest official release **`26.4.1`** and synchronized workspace version to **`0.7.0`**.
- **Updated `VersionModal` (`apps/desktop/src/components/VersionModal.tsx`):**
  - Renamed **`IS7 Rust`** → **`IS7 Horizon`**.
  - Removed `"Khuyên dùng"` / `"Recommended"` badge and removed `"← Quay lại"` footer button (use `X` / `Esc`).
  - Moved **`02 // LOADER`** (with Fabric `Ổn định` / `Mới nhất` channel) **above** **`03 // PHIÊN BẢN GAME`**.
  - Automatically defaults to the latest unblocked release (`pickLatestVersion`) on open and when switching engines.
- **Collapsible IS7MC Server Promo Banner (`ShowcaseDeck.tsx`, `promoConfig.ts`, `styles.css`):**
  - Made all 3 header dots (**Red / Amber / Green**) interactive `<button>` controls that smoothly collapse/expand the panel (`aria-expanded`).
  - Replaced the 4 mode tabs with a clean **IS7MC Network** server promo banner (real SLP telemetry pill + `is7mc.net` copy, Website, and Discord action bar), configurable from `src/promoConfig.ts` for easy custom artwork swaps.
- **Launcher & engine size optimization:**
  - Removed 4 unused mode images (`-1.51 MB`), resized `is7mc-logo.png` (`362,436` → **`34,257` bytes**), converted `backdrop-tutien.png` → `backdrop-tutien.jpg` (`315,487` → **`149,352` bytes**), dropped redundant font weight `800`, and added Vite `stripLegacyWoffPlugin()` (zero `.woff` legacy files). **`dist/` dropped `-73.1%` (`3,183,615` bytes / 52 files → `857,354` bytes / 22 files).**
  - Enabled `[profile.release]` **`opt-level = "z"` + `lto = "fat"`**: `ld-client-desktop.exe` dropped **`-49.2%`** from `11,544,576` bytes to **`5,863,424` bytes (`5.59 MiB`)** (**`-81.6%`** vs original `31.88 MiB`).
- **Standard Microsoft OAuth 2.0 Authorization Code + PKCE (`crates/account-core`, `AccountModal.tsx`):**
  - Implemented RFC 8252 browser sign-in flow (`http://localhost:<port>/callback`, S256 PKCE challenge, CSRF `state` check, styled IS7MC completion HTML page, background token exchange + Windows Credential Manager chunked storage). Clicking **`Đăng nhập bằng Microsoft`** opens the browser directly instead of requiring manual device-code entry.
  - Added RFC 7636 Appendix B test vector & callback parser unit test.
- **Horizon multiplayer compatibility (`engines/horizon/.../net.rs`, `crates/native-adapter`):**
  - Added `IS7MC_TARGET_PROTOCOL` env override in Horizon `older_server()` so `IS7 Horizon` explicitly pins older server protocol versions (e.g., `1.21.11` → `774`) without failing on proxies (Velocity/ViaVersion/TCPShield) that return `-1` or rate-limit pre-login pings. Updated patch `patches/horizon/is7mc-branding-and-pack-security.patch` (`74,285` bytes).
- **GitHub Public Auto-Updater (`crates/launcher-core/src/updater.rs`, `.github/workflows/release.yml`):**
  - Linked launcher to public repo **`ledatvipp/IS7MC-Client`** (`releases/latest`). Checks on startup (displays `CẬP NHẬT` badge on `v0.7.0` pill when newer SemVer exists) and enforces **mandatory SHA-256 verification** from `SHA256SUMS.txt` before performing atomic Windows swap with backup/rollback and silent `CREATE_NO_WINDOW` restart.
  - Added GitHub Actions release workflow (`.github/workflows/release.yml`) to build `ld-client-desktop.exe` + `SHA256SUMS.txt` on `v*` tags.
- **Verification:**
  - Frontend: `pnpm typecheck = 0`, `vitest 5/5 PASS`, `pnpm build = 0` (`dist/` = `857,354` bytes, `0` `.woff`).
  - Rust: `fmt=0`, `clippy --workspace --all-targets -D warnings = 0`, `clippy -p ld-client-desktop -D warnings = 0`, **56/56 unit tests PASS** (1 ignored live Modrinth test).
  - `ld-client-desktop.exe`: **`5,863,424` bytes** (SHA-256 `CDA1CD5FCCB3044A7A67FE6BDCAD4E8D127D4666AF10430CF0B435C002A5EE3F`), PE Subsystem `2` (`WINDOWS_GUI`), **0 visible console windows** (`EnumWindows`), cold start **`593 ms`**, idle WS **`32.7 MiB`**, live capture `docs/QA/runs/m1-20261220/desktop-home-v8-verified.png`.
  - `horizon-client.exe` (rebuilt + `--strip-unneeded`): **`163,368,870` bytes** (SHA-256 `9E2134FAAE799B239464255672A6AEA8DC7CBE5270344B885674AFA5013B71B8`, `-32.85 MB`), `--launch-api` exit `0` (`0.1.1`, `minecraft: "26.4.1"`).

## 0.6.1 — 2026-12-21

### Zero Flashing Terminal Windows on Windows Startup & Game Launch
- **Eliminated startup console flashes (`crates/classic-adapter/src/lib.rs`):** added `#[cfg(windows)] cmd.creation_flags(0x0800_0000)` (`CREATE_NO_WINDOW`) and `.stdin(Stdio::null())` to `probe_java_executable()` so background `java.exe -version` discovery never opens visible terminal windows when `ld-client-desktop.exe` (`IMAGE_SUBSYSTEM_WINDOWS_GUI`) starts. Added candidate path deduplication in `discover_java_runtimes()` and public helper `preferred_windowless_java()` (prefers sibling `javaw.exe` on Windows when present).
- **Silent game launches with persistent logs (`crates/launcher-core/src/lib.rs`):**
  - `Engine::Classic`: uses `preferred_windowless_java(&spec.program)`, sets `CREATE_NO_WINDOW`, `.stdin(Stdio::null())`, and redirects stdout/stderr to `<game_dir>/logs/is7-classic.log` (with safe `Stdio::null()` fallback).
  - `Engine::Native`: sets `CREATE_NO_WINDOW` and redirects stdout/stderr to `<game_dir>/logs/is7-native.log` while preserving piped `--session-stdin` for Horizon Launch API `0.1.1`.
  - Standardized `CREATE_NO_WINDOW` constant and `.stdin(Stdio::null())` across `hardware_tuner.rs` and `native-adapter/src/lib.rs`.
- **Silent external URL opening (`apps/desktop/src-tauri/src/lib.rs`):** replaced `cmd /C start` with `rundll32.exe url.dll,FileProtocolHandler <url>` + `CREATE_NO_WINDOW` + `Stdio::null()`.
- **Regression guardrail & unit tests:** added `preferred_windowless_java_uses_javaw_when_available` (`classic-adapter`) and `all_windows_command_spawns_suppress_console_window` (`launcher-core`, scans all production `.rs` files in `crates/` and `apps/desktop/src-tauri/src/`).
- **Verification:** `fmt=0`, `clippy --workspace --all-targets -D warnings = 0`, `clippy -p ld-client-desktop -D warnings = 0`, **52/52 Rust unit tests PASS**, release `ld-client-desktop.exe` **`11,544,576` bytes** (SHA-256 `850288C365928F6ED7912974DEC3A0CD7335ACA8DB709E9FA9CB0AC712470B24`, PE Magic `0x20B`, Subsystem `2` = `WINDOWS_GUI`), live `EnumWindows` check confirmed **0 visible console/terminal windows** on startup (only `Tauri Window` `IS7MC Client` + internal `Tao Thread Event Target`), cold start **`682 ms`**, idle WS **`33.6 MiB`**.

## 0.6.0 — 2026-12-21

### Modrinth-Style VersionModal, Live Mojang Snapshots, 4-Stage Progress Dock & Horizon Auto-Sync
- **Automated Horizon upstream merge (`scripts/sync-horizon-upstream.ps1`, `.github/workflows/sync-horizon-upstream.yml`):** daily CI workflow & local script (`-DryRun`, `-Build`, `-Strip`) that fetches `horizon-rust/horizon` `main`, applies `patches/horizon/is7mc-branding-and-pack-security.patch` with `--3way`, keeps **Horizon Rust** (LGPL-3.0) as the core of `IS7 Rust`, updates `upstream-pins.json`, and opens a PR automatically (tested `-DryRun` exit `0`).
- **Live Mojang catalog, Snapshots & Fabric channel (`crates/launcher-contracts`, `crates/classic-adapter`, `crates/launcher-core`, `apps/desktop/src-tauri`):**
  - Added `is_snapshot` to `CatalogEntry` and `fabric_channel` (`"stable"` | `"latest"`) to `LauncherProfile` / `ProfilePatch`.
  - Added `fetch_mojang_catalog()` & `filter_mojang_catalog_from_1_21_4()` reading official `version_manifest_v2.json` (10-minute cache, offline fallback to bundled manifest).
  - Updated `install_mojang_version` to respect `fabric_channel` (`"stable"` vs `"latest"`).
  - Keeps `1.21.4` online IS7MC strictly `SECURITY_BLOCKED`.
- **Redesigned `VersionModal` (Modrinth layout in IS7MC Website obsidian/amber theme):** identity emblem preview card, simple **`IS7 Rust`** vs **`Java Classic`** engine selector, **`Hiện Snapshot`** checkbox + live Mojang refresh button, searchable version dropdown, **`Vanilla` | `Fabric tối ưu`** loader bar, and **`Ổn định` | `Mới nhất`** Fabric channel bar.
- **4-Stage Smooth Launch Progress Dock (`App.tsx`, `styles.css`):** live pulsing amber indicator, exact `% · cur/total` readout, 4-step stage tracker (`Tệp game` → `Mod` → `Java` → `Mở game` / `Java 25` → `26.4.1` → `Horizon` → `Mở game`), `7px` GPU-composited `transform: scaleX` track with shimmer & indeterminate mode (`prefers-reduced-motion` aware).
- **Verification:** `sync-horizon-upstream.ps1 -DryRun` exit `0`, `fmt=0`, `clippy -D warnings = 0` (**0 warnings**), **50/50 Rust unit tests PASS**, `pnpm typecheck = 0`, `vitest 5/5 PASS` (updated for new `VersionModal`), `pnpm build = 0`, release `ld-client-desktop.exe` **`11,538,944` bytes** (SHA-256 `FD3A326C4176AA0B02982AA7C7A7BCD91635466BBE2DE9970D203998B791BFEE`), cold start **`1,619 ms`**, idle WS **`33.5 MiB`**, capture at `docs/QA/runs/m1-20261220/desktop-home-v7-verified.png`.

## 0.5.1 — 2026-12-21

### Complete In-Game `IS7MC` Branding & Clean Splash Layout
- **Language files (`en_us.json`, `vi_vn.json`):** rebranded `39` English and `29` Vietnamese display values (`playhorizon.dev` → `is7mc.net`, `Horizon` → `IS7MC`) while preserving all translation keys and CLI command names (`horizon-prepare`, `horizon-ctl`).
- **F3 debug overlay, sign-in fallback & loading mark:** updated `game/interface/debug_lines.rs` (`IS7MC Client {v} ({v}/is7mc)`, `IS7MC GPU`, `IS7MC passes`, `IS7MC pass detail`), `debug_overlay.rs`, `net.rs` (`NOT_SIGNED_IN` → `IS7MC launcher`), and `game/interface/loading_mark.rs` (obsidian `0xFF0A_0C10` + IS7MC amber `0xFFF5_A524`).
- **Clean splash screen & boot logs:** capped bottom-left boot logs in `boot_paint.rs` & `ui_theme.rs` from `24` to **`6` lines** so startup logs no longer overlap the centered `IS7 Client` wordmark; updated renderer/autotune/loading-screen logs to `IS7MC renderer:` / `IS7MC terrain autotune:` / `IS7MC:`.
- **Preserved compatibility:** wire brand `"horizon"` and Launch API `0.1.1` (`--launch-api`, `"Horizon: crash report saved to "`) remain unchanged. Updated patch exported at `patches/horizon/is7mc-branding-and-pack-security.patch` (`71,726` bytes UTF-8).
- **Verification:** `horizon-client.exe` rebuilt + `--strip-unneeded` (`281,587,290` → **`196,216,844` bytes**, SHA-256 `A6F5DB397E953E9D0A51BE4B56BAB02AC0E2FADF558B5F1410E725FC451557DC`), `--launch-api` exit `0`, live splash capture (`1136×679`, loading screen shown after `1,706 ms`, **zero overlap**, `IS7MC renderer:` logs) at `docs/QA/runs/m1-20261220/horizon-is7-splash-v2-verified.png`.

## 0.5.0 — 2026-12-21

### IS7 Client Rebrand, Horizon Upstream `7bb1dbb1` Sync, Resource Pack Hardening & Faster Cold Start
- **Horizon upstream sync (`engines/horizon` branch `is7mc-fork`):** fast-forwarded from `c2fa48c5` to **`7bb1dbb16cee81d9f44b45553ab378e258aa8e16`** (10 upstream commits: Apple M1/M2 terrain fix, forced chunk region fix, villager/mob farm DAB fixes, freezing potions fix, Wasm mod index filter, registry 16 MiB cap). Updated `upstream-pins.json` and `third_party/NOTICES.md`.
- **`IS7 Client` branding (preserving wire brand `"horizon"` & Launch API `0.1.1`):** updated GDI & GPU boot splash (`boot_paint.rs`, `ui_theme.rs`) to **`IS7 Client`** / amber **`IS7MC Network · Native Rust Engine`** (`#F5A524`) and all 3 OS window titles (`loading_screen.rs`, `no_resources.rs`, `window_handler.rs`) to **`IS7 Client`**. Exported clean UTF-8 patch at `patches/horizon/is7mc-branding-and-pack-security.patch`.
- **Two-layer Resource Pack Security:**
  - **Horizon engine (`server_packs.rs`, `server_packs/download.rs`):** SSRF host/IP validation (blocks `localhost`, `.local`, loopback, private RFC1918, link-local/metadata `169.254.0.0/16`, unique-local IPv6, multicast, embedded `user:pass@`), max `5` HTTP redirects with post-redirect URL re-validation, and `zip v9.1.3` central-directory validation (max `25,000` entries, max `1 GiB` uncompressed, ratio `<= 100`, blocks `..`/absolute/drive-letter entries).
  - **Launcher core (`crates/content-store/src/resource_pack_guard.rs`):** fast, non-destructive pre-launch audit of `<game_dir>/resourcepacks/*.zip` and `<game_dir>/downloads/` (blocks launch with typed `error.unsafe_resource_pack` if an unsafe/corrupt archive is detected without ever deleting user files).
- **Faster cold start (`crates/launcher-core`, `apps/desktop/src-tauri`):** moved `java.exe -version` discovery off the startup thread (`open_default_fast()` + `spawn_background_runtime_discovery()`), cutting cold-start window open time to **`2,683 ms`** (idle RAM **`35.7 MiB`**).
- **Verification:**
  - `horizon-client.exe` (rebuilt + `--strip-unneeded`): **`281,591,631` → `196,216,844` bytes** (**-30.3%**), SHA-256 `E75371A23173C7D5E6DEF9C04A2B4D587211BBF779D46D7CD380EEC2619E920F`, `--launch-api` exit `0`, live splash/title capture at `docs/QA/runs/m1-20261220/horizon-is7-splash-verified.png` (`TITLE='IS7 Client'`, Vulkan Iris Xe first frame presented).
  - Launcher Rust: `fmt=0`, `clippy -D warnings = 0`, **49/49 tests PASS** (incl. 4 new `resource_pack_guard` tests).
  - Frontend: `pnpm typecheck = 0`, `vitest 5/5 PASS`, `pnpm build = 0`.
  - Release binary `ld-client-desktop.exe`: **`11,527,168` bytes**, SHA-256 `43CD16204FBD122007A6F8953D3E057C5CF7155BD4E62FF2A8EDC154B19A0A9C`.

## 0.4.2 — 2026-12-21

### Pre-Seed `play.is7mc.net`, Horizon Launch API `0.1.1` Hardening & Binary/Storage Optimization
- **Multiplayer `servers.dat` NBT seeder (`crates/content-store/src/servers_dat.rs`):** pure, zero-panic, bounded uncompressed Minecraft Java / Horizon NBT reader & writer (`TAG_End`..`TAG_LongArray`). Automatically adds `IS7MC Network` (`play.is7mc.net`) as a visible entry in `servers.dat` for **both Classic and Native Horizon** (plus `lastServer:play.is7mc.net` in default `options.txt` only when absent) while losslessly preserving all player servers, favicons, `acceptTextures`, `acceptedCodeOfConduct`, and hidden entries. Leaves corrupt `servers.dat` files untouched.
- **Horizon Launch API `0.1.1` hardening (`crates/native-adapter`, `crates/launcher-core`):** added `verify_prepared_resources_cli` (`horizon-prepare --check --root ... --output ...`), `probe_horizon_launch_api`, `map_horizon_exit_code` (maps exit `2` → `error.native_cli_refused`, `75` → `error.native_gpu_or_resources`), explicit `WGPU_BACKEND` (`vulkan`/`dx12`) forwarding, and kept `HORIZON_CONTROL`/`HORIZON_MCP_SOCKET` unconditionally stripped.
- **Classic JVM smoothness tuning (`crates/classic-adapter`):** upgraded `balanced` (`G1HeapRegionSize=32M`, `ParallelRefProcEnabled`, `DisableExplicitGC`), `low-memory` (`UseStringDeduplication`), and `high-throughput` (`AlwaysPreTouch`, `MaxGCPauseMillis=50` replacing `200`, `G1NewSizePercent=30`, `G1HeapRegionSize=32M`).
- **Size & bundle optimization:**
  - Enabled workspace `[profile.release]` (`opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`, `panic = "abort"`) and cleaned all 3 Cargo manifest warnings.
  - **`ld-client-desktop.exe`:** **`31,875,585` → `11,481,088` bytes** (**-64.0% / -19.45 MiB**, SHA-256 `2D6ADA95F77BC1A63347650AFEEA0E73005CECA9BCA545E9103133A141782869`).
  - **Staged Horizon binaries (`--strip-unneeded`, `--launch-api` exit `0` verified):**
    - `horizon-client.exe`: **`281,308,621` → `196,108,300` bytes** (**-30.3% / -81.25 MiB**, SHA-256 `76E63538CA9592A98F664D4A73D2E0D248CF1B97973F10DDD401A22E260713C2`).
    - `horizon-prepare.exe`: **`4,854,807` → `3,482,030` bytes** (**-28.3% / -1.31 MiB**, SHA-256 `B50ACAEE90613C25AB62448451F0E21EBF36B208F77481A5DADF6897B96CD67E`).
  - **Frontend bundle:** trimmed `@fontsource` imports to `latin` + `vietnamese` only and removed unused `hero-bg.jpg` (`563 KB`); CSS **`92.91 kB` → `68.82 kB`** (**-25.9%**), `dist/` = **52 files (`3,183,615` bytes)**.
- **Verification:** `fmt=0`, `clippy -D warnings = 0` (**0 warnings**), **45/45 Rust unit tests PASS**, `pnpm typecheck = 0`, `vitest 5/5 PASS`, `pnpm build = 0`, live `PrintWindow` capture (`1136×689`, startup `3.0s`, idle WS **32.1 MiB**) at `docs/QA/runs/m1-20261220/desktop-home-v6-verified.png`.

## 0.4.1 — 2026-12-20

### Auto-Install Curated Fabric Optimization Mods (Modrinth, SHA-1 Verified)
- **Fabric optimization mod sync (`crates/classic-adapter/src/fabric_mods.rs`):** when `Classic · Fabric tối ưu` (`ClassicFlavor::OptimizedFabric`) is selected, the launcher automatically resolves, downloads from `https://cdn.modrinth.com/` (strict origin + safe `.jar` filename checks + SHA-1 verification into `<mc_root>/mod-cache/<sha1>/`), and syncs 7 server-safe, anti-cheat-clean mods: `Fabric API`, `Sodium`, `Lithium`, `FerriteCore`, `ImmediatelyFast`, `Dynamic FPS`, and `Entity Culling`.
- **Safe dependency & user-mod handling:** skips `requires_fabric_api` mods automatically when `fabric-api` is unavailable for a brand-new MC release; keeps verified offline fallback via `<game_dir>/mods/.is7mc-managed-mods.json`; only prunes stale launcher-managed JARs and **never** deletes user-placed mods.
- **Launch pipeline & UI (`crates/launcher-core`, `apps/desktop`):** wired into `Engine::Classic` (only for `OptimizedFabric`, untouched for `Vanilla`) with live `phase.downloading_mods` progress; added concise inline auto-install note inside `VersionModal` (home screen stays strictly 3 buttons).
- **Verification:** `fmt=0`, `clippy -D warnings = 0`, `42/42` Rust unit tests PASS, live Modrinth download test (`1.21.11`, **7/7 JARs SHA-1 verified**) PASS in `3.80s`, `pnpm typecheck = 0`, `vitest 5/5 PASS`, `pnpm build = 0`, release binary `31,875,585` bytes (SHA-256 `EF47940B6359806B3CC9B4D6FF9EF14EF80D45AC40E388050C7EA206AF662A42`).

## 0.4.0 — 2026-12-20

### Full Microsoft OAuth 2.0, Mojang/Fabric/Java Auto-Installer & Horizon Launch API 0.1.1
- **Microsoft OAuth 2.0 (`crates/account-core`):** implemented full Device Code → Xbox Live → XSTS (exact `XErr` mapping `2148916233`/`2148916235`/`2148916236`/`2148916237`/`2148916238`) → Minecraft `launcher/login` (with `login_with_xbox` fallback) → Entitlements → Profile → auto-refresh (`< 1h`), plus 2000-byte UTF-8-safe chunked Windows Credential Manager storage and runtime `IS7MC_MS_CLIENT_ID` configuration inside `AccountModal` (Microsoft tab only, no hardcoded third-party Client ID).
- **Classic Java & Fabric auto-installer (`crates/classic-adapter`):** added `java_runtime.rs` (auto-detects existing JDK 21/25 or downloads official Mojang Java 17/21/25 with SHA-1 verification) and `installer.rs` (Mojang `version_manifest_v2.json`, client/server JARs, OS-filtered libraries, safe flat `.dll` native extraction with Zip-Slip & 32 MiB cap, assetIndex/objects, Fabric Loader + Maven dedup, default `options.txt` only when absent).
- **Horizon Launch API 0.1.1 & Native engine build (`crates/native-adapter`, `engines/horizon`):** aligned `native-adapter` verbatim to Launch API `0.1.1` (`horizon-prepare.json`, `--root`, `--resources`, `--game-dir`, `--home`, `--width 1280 --height 720`, `--session-stdin`, `--quickPlayMultiplayer`, `--developer-single-player`; strips `HORIZON_CONTROL`/`HORIZON_MCP_SOCKET`). Compiled unedited `horizon-client.exe` (`281,308,621` bytes, SHA-256 `5904862B67ACFAB23BD0AD19B7B99C60DBDF6DEE55D6DC17372F4D0CAFCCE86F`) and verified `--launch-api` exit `0` for both `horizon-client.exe` and `horizon-prepare.exe`.
- **Async launch pipeline & UI (`crates/launcher-core`, `apps/desktop`):** upgraded `begin_play` to an async cancellable prepare/download/launch pipeline with live progress bar, `Hủy` cancel, `Dừng` stop button while playing, exit watcher, and `horizon-prepare` `stderr::null()` deadlock fix. Added Tauri commands `set_ms_client_id`, `poll_microsoft_login`, `stop_game`, and strict-HTTPS-allowlisted `open_external_url`.
- **Verification:** `fmt=0`, `clippy -D warnings = 0`, `39/39` Rust tests PASS, `typecheck=0`, `vitest 5/5` PASS, `vite build=0`, release binary `31,624,598` bytes (SHA-256 `D7F94BBED301748D258203E29B7F6C6436A86E54F2E3ACCCAC11FFC15F338F13`), live `PrintWindow` capture (`1136×689`, startup `3.0s`, idle WS **33.9 MiB**) at `docs/QA/runs/m1-20261220/desktop-home-v5-verified.png`.

## 0.3.1 — 2026-12-20

### Matte Obsidian Polish, Live News/Changelog Overlay & AI Hardware Tuner v2
- **Typography & Hero refinement:** switched `IS7MC CLIENT` heading to `Be Vietnam Pro` 900 (`font-black`, matching `Website-IS7MC`), updated eyebrow to `IS7MC NETWORK // LAUNCHER`, restored real `blur(14px) → blur(0)` character-by-character fade-in/out on `NƠI ĐỂ ...`, enlarged `CHƠI NGAY` text to `24px / 900`, removed plastic white gloss overlays, removed redundant micro-meta line (`Horizon Rust • 8 chunks · 60 FPS`), and removed `03 // TRẠNG THÁI` cell (leaving a crisp 2-column spotlight bottom bar).
- **Performance optimization:** stripped redundant `backdrop-filter` blur layers from topbar/buttons/HUD pills and paused `BlurWord` & `ShowcaseDeck` timers whenever a modal/overlay is open, reducing idle WorkingSet to **31.3 MiB**.
- **News & Changelog Overlay (`v0.1.0 | TIN TỨC`):** added `crates/launcher-core/src/news_feed.rs` fetching live public `https://is7mc.net/api/discord/messages` (3s timeout, HTTPS allowlist) with deterministic launcher changelog fallback, plus `NewsOverlay.tsx` matching `Website-IS7MC`'s exact 2-column news deck (`TIN TỨC` solid + `MỚI NHẤT.` amber outline, `# Thông Báo`, Discord link/prev/next, inline code chips, tag pills, active gradient sidebar, progress track, `+ KIỂM TRA CẬP NHẬT`).
- **AI Điều chỉnh v2:** extended hardware telemetry (`available_ram_mib`, `cpu_max_mhz`, `gpu_driver_version`, `display_refresh_hz`), added 0–100 `CPU/GPU/RAM` score bars, bottleneck explanation, 3 tailored presets (`Đẹp & Mượt`, `Tối đa Chất lượng`, `Ưu tiên FPS`), before→after diff chips, and `Áp dụng & Lưu ngay`.
- **Verification:** `34/34` Rust tests PASS, `fmt=0`, `clippy -D warnings = 0`, `typecheck=0`, `vitest 5/5` PASS, release binary `30,483,685` bytes (SHA-256 `4DF74D0F6E792F409302F2465DA93E9BAC85992AD5776274EB653BE33DE9C243`), live `PrintWindow` capture (`1136×689`, idle WS **31.3 MiB**) at `docs/QA/runs/m1-20261220/desktop-home-v4-verified.png`.

## 0.3.0 — 2026-12-20

### Website-IS7MC Visual Overhaul, Vanilla Defaults & Real AI Hardware Tuner
- **Website-IS7MC layout & offline Vietnamese typography:** bundled `@fontsource/anton`, `@fontsource/be-vietnam-pro`, `@fontsource/chakra-petch`, and `@fontsource/jetbrains-mono` plus real IS7MC assets (`is7mc-logo.png`, `backdrop-tutien.png`, `mode-global.png`, `mode-skyblock.png`, `mode-survival.png`, `mode-tutien.webp`). Added monumental `Anton` `IS7MC CLIENT` heading, animated `hero-rise` / `hero-line` / `BlurWord` motion (respecting `prefers-reduced-motion`), right-side elevated glass `ShowcaseDeck` bound strictly to real SLP status (zero fake TPS/player counts), and 3-column bottom telemetry bar (`01 // ĐỊA CHỈ MÁY CHỦ`, `02 // ENGINE & PHIÊN BẢN`, `03 // TRẠNG THÁI`).
- **iOS-style Play & Icon-only Settings:** enlarged primary `CHƠI NGAY` CTA (`58px` height, `18px` squircle, top specular highlight, hover shimmer, `Chakra Petch` 700) and turned `Cài đặt` into a matching `58×58px` SVG gear icon-only button (`aria-label="Cài đặt"`).
- **Minecraft player head avatars:** added `PlayerHead.tsx` loading crisp pixelated Minecraft head textures from `https://mc-heads.net/avatar/<name>/<size>` (CSP `img-src` updated in `tauri.conf.json`) with an inline 8×8 pixel Steve SVG fallback when offline.
- **Vanilla Minecraft defaults & real `AI Điều chỉnh` tuner:** updated `LauncherProfile::default()` to normal Minecraft defaults (`High`, `12` chunks, `120` FPS, Auto RAM, `Vanilla`). Added `crates/launcher-core/src/hardware_tuner.rs` (Win32 `GlobalMemoryStatusEx` + bounded CIM CPU/GPU detection) with generous headroom tuning and exposed `recommend_ai_settings` Tauri command inside the upgraded obsidian glass `SettingsModal`. Fixed GPU classification normalization for `(R)`/`(TM)` marketing markers (e.g., `Intel(R) Iris(R) Xe Graphics`).
- **Upgraded popups:** refined `SettingsModal`, `VersionModal`, `AccountModal`, and `ErrorModal` with Website-IS7MC obsidian glass, amber-cyan top accent bar, mono `01 // ...` kickers, and smooth `modalEnter` animations while preserving strict Microsoft/Offline separation and the `1.21.4` security block.
- **Verification:** `32/32` Rust tests PASS, `fmt=0`, `clippy -D warnings = 0`, `typecheck=0`, `vitest 4/4` PASS, release binary `30,237,694` bytes (SHA-256 `B296447C1B5811EEB45B299A6CFBC1A81FDE3C6875914B9E8EFC8B82F1A34DDE`), live `PrintWindow` capture (`1136x689`, idle WorkingSet **33.6 MiB**) at `docs/QA/runs/m1-20261220/desktop-home-v3-verified.png`.

## 0.2.0 — 2026-12-20

### Redesigned Desktop UI (Horizon Launcher & Modrinth App craft)
- Removed AI-slop styling (outer neon amber border, italic glowing gradient heading, bouncy hover translate, raw native OS `<select>` elements).
- Adopted clean obsidian/hairline hierarchy (`#0B0C0F` / `#111318`, `rgba(255,255,255,0.08)` borders), upright editorial heading `IS7MC Client`, disciplined `#F5A524` accent strictly for the primary Play button and active markers, copyable `play.is7mc.net` pill, and Horizon-style `Engine`/`Môi trường` rows.
- Replaced native `<select>` dropdowns with a custom accessible version listbox (`VersionModal`) and Horizon-style numbered settings rows (`01`–`06`) with pill selectors (`SettingsModal`).
- Verified visually via real `PrintWindow` capture (`1120x680`) in `docs/QA/runs/m1-20261220/desktop-home-verified.png` with live SLP status (`play.is7mc.net`).

## 0.1.1 — 2026-12-20

### Fixed & Improved
- **Fixed `localhost refused to connect` (Image 1):** enabled default `custom-protocol = ["tauri/custom-protocol"]` in `apps/desktop/src-tauri/Cargo.toml` and updated CSP/backgroundColor in `tauri.conf.json` so `ld-client-desktop.exe` embeds `apps/desktop/dist/` directly instead of connecting to `http://localhost:1420`.
- **Upgraded Desktop UI to match `UI_REFERENCE.png` (Image 2):** added bundled voxel sunset citadel hero artwork (`apps/desktop/src/assets/hero-bg.jpg`), refined gold-bordered charcoal theme, pixel-style avatar pill, SVG button icons, and kept Microsoft/Offline tabs strictly separated per `plan.md`.
- **Backend Launch & `D:\` Data Routing:** `DataLayout::from_env_or_default()` now defaults to `D:\LD Client\.build-cache\app-data` on this machine even when launched directly without env scripts; wired real `tokio::process::Command` spawning/stopping in `LauncherOrchestrator` and added local `.minecraft` detection (`classic-adapter`).
- Added `Start-IS7MC-Client.ps1` convenience launcher script.

## 0.1.0 — 2026-12-20

### M0 (Audit & Governance)
- Initialized Git monorepo on `main` with strict `.gitignore` and pinned submodules:
  - `engines/horizon` (`horizon-rust/horizon` @ `c2fa48c53ba54f2202b08cdba0fbcaf7ced29711`, LGPL-3.0)
  - `engines/classic-android` (`MojoLauncher/MojoLauncher` @ `39baabb80d1c57ef0a45caec62a09c1292e0da16`, LGPL-3.0)
- Audited Android native refs (`Rayan-XOO/horizon`, isolated MIT `starling@97dd3655`) and rejected incompatible licenses (PolyForm Shield / GPL / AGPL).
- Collected official Mojang release catalog (`1.21.4` → `26.4.1`, 15 releases) with Java 21 / Java 25 mapping and ViaVersion `5.12.3` / `5.13.2` security check.
- Authored ADRs `0001`–`0005`, `upstream-pins.json`, `third_party/NOTICES.md`, and `docs/QA/M0_REPORT.md`.

### M1 (Launcher Core, Desktop Shell & Android Scaffold — D:\ Drive)
- Added portable D:\ environment routing (`scripts/env-d-drive.ps1`, `.cargo/config.toml`) and installed portable `llvm-mingw` under `.build-cache/tools/`.
- Implemented Rust workspace crates: `launcher-contracts`, `manifest-core`, `account-core`, `content-store`, `classic-adapter`, `native-adapter`, `diagnostics`, `launcher-core`, `android-jni`.
- Implemented real Minecraft Server List Ping (SLP) with 2s timeout, Ed25519 manifest signature verification, atomic installer journal & recovery, resumable SHA-256 downloader, safe ZIP extractor, Windows Credential Store broker, JDK 21/25 auto-detection, hardened Horizon adapter (control socket stripped), and opt-in redacted diagnostics export.
- Built Tauri 2 + React 19 + TypeScript strict desktop app (`apps/desktop/`) matching IS7MC charcoal/gold/orange design tokens with strictly 3 home buttons, separated Microsoft/Offline account modal, VI/EN i18n, and Vitest tests.
- Scaffolded Kotlin + Jetpack Compose Android shell (`apps/android/`).
