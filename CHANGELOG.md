# Changelog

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
