# Changelog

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
