# Changelog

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
