# QA Run Record — `m1-20261220`

- **Run ID:** `m1-20261220`
- **Date:** 2026-12-20
- **Environment:** Windows 11 Home Single Language `10.0.26300` x64, Rust `1.100.0-x86_64-pc-windows-gnu` + portable WinLibs GCC `16.2.0` (`msvcrt`) tại `D:\mingw64`, Node `v25.2.1`, pnpm `10.30.3`.
- **Host Hardware (verified via CIM + `GlobalMemoryStatusEx`):** `13th Gen Intel(R) Core(TM) i7-1355U` (10C/12T), `Intel(R) Iris(R) Xe Graphics`, 16 GiB RAM.
- **Design reference disclosure:** Hosted `uizze.com/mcp` was not connected in this session; visual overhaul was grounded directly in the owner's local `D:\D\ALL\All Web\Website-IS7MC` codebase/assets and verified against a real `PrintWindow` capture (`1136x689`).

## Built Release Artifacts (Local unsigned dev builds)

| Artifact | Path | Size (bytes) | SHA-256 |
|---|---|---:|---|
| Desktop Launcher (`ld-client-desktop.exe`, v0.7.0 `is7mc.net` + `IS7 Horizon` + collapsible promo banner + PKCE OAuth + GitHub auto-updater + `opt-level=z` / `lto=fat`) | `D:\ldc-target\release\ld-client-desktop.exe` | `5,863,424` | `CDA1CD5FCCB3044A7A67FE6BDCAD4E8D127D4666AF10430CF0B435C002A5EE3F` |
| IS7 Horizon Native Engine (`horizon-client.exe`, fork `7bb1dbb1` + `IS7MC` rebrand + splash fix + SSRF/ZIP guard + `IS7MC_TARGET_PROTOCOL`, stripped) | `D:\LD Client\.build-cache\app-data\engines\horizon-c2fa48c5\horizon-client.exe` | `163,368,870` | `9E2134FAAE799B239464255672A6AEA8DC7CBE5270344B885674AFA5013B71B8` |
| Upstream Horizon Preparer (staged, `--strip-unneeded`, unedited src) | `D:\LD Client\.build-cache\app-data\engines\horizon-c2fa48c5\horizon-prepare.exe` | `3,482,030` | `B50ACAEE90613C25AB62448451F0E21EBF36B208F77481A5DADF6897B96CD67E` |

> Cả `horizon-client.exe` và `horizon-prepare.exe` đã được stage tại `D:\LD Client\.build-cache\app-data\engines\horizon-c2fa48c5\` (gitignored).

## Verification Summary

| Suite / Command | Exit Code | Result | Evidence |
|---|---:|---|---|
| `cargo +1.100.0-x86_64-pc-windows-gnu fmt --all -- --check` | `0` | **PASS** | — |
| `cargo +1.100.0-x86_64-pc-windows-gnu clippy --workspace --exclude ld-client-desktop --all-targets -- -D warnings` | `0` | **PASS (0 warnings/errors)** | — |
| `cargo +1.100.0-x86_64-pc-windows-gnu test --workspace --exclude ld-client-desktop` | `0` | **56 passed, 0 failed** (1 ignored live network test; incl. PKCE RFC 7636 vector, 3 `updater::*`, `preferred_windowless_java`, `all_windows_command_spawns_suppress_console_window`) | — |
| `cargo +1.100.0-x86_64-pc-windows-gnu test -p classic-adapter -- --ignored --nocapture` | `0` | **PASS** (live Modrinth sync `1.21.11`: **7/7 JARs** SHA-1 verified & `.is7mc-managed-mods.json` written in `3.80s`) | — |
| `scripts/sync-horizon-upstream.ps1 -DryRun` | `0` | **PASS** (verified against live `horizon-rust/horizon` `origin/main`) | — |
| `pnpm typecheck` (`apps/desktop`) | `0` | **PASS** | — |
| `pnpm test` (`vitest run`, `apps/desktop`) | `0` | **5/5 passed** (incl. new Modrinth-style `VersionModal` snapshots & Fabric channel test) | — |
| `pnpm build` (`tsc --noEmit && vite build`) | `0` | **PASS** | — |
| `cargo +1.100.0-x86_64-pc-windows-gnu build --release -p ld-client-desktop` | `0` | **PASS** (`5,863,424` bytes / `5.59 MiB`, PE Subsystem `2` `WINDOWS_GUI`, **`0` visible console windows** via `EnumWindows`, cold start **`593 ms`** ≤ `3,000 ms`, idle WS **`32.7 MiB`** ≤ 150 MiB, `dist/` = **`857,354` bytes**) | [desktop-home-v8-verified.png](desktop-home-v8-verified.png) |
| `engines/horizon`: `horizon-client.exe` live splash v2 & `--launch-api` | `0` | **PASS** (`TITLE='IS7 Client'`, splash `IS7 Client` / `IS7MC Network · Native Rust Engine`, **6-line boot log zero overlap**, `IS7MC renderer:` logs, loading screen in `1,706 ms`) | [horizon-is7-splash-v2-verified.png](horizon-is7-splash-v2-verified.png) |
| `engines/horizon`: `horizon-client.exe --launch-api` | `0` | **PASS** (Launch API `0.1.1`, `minecraft: "26.4.1"`, `horizon: "0.1.0"`, flags verified verbatim) | — |
| `engines/horizon`: `horizon-prepare.exe --root "D:\LD Client\engines\horizon" --launch-api` | `0` | **PASS** (Launch API `0.1.1`, `minecraft: "26.4.1"`, `java_major: 25`, `schema: 7`, `output_version: 5`) | [t02-retest-gnu.log](logs/t02-retest-gnu.log) |
| Live Mojang & Fabric metadata check | `0` | **PASS** (`version_manifest_v2.json` latest `26.4.1`, `1.21.11` found; `meta.fabricmc.net` 255 loaders for `1.21.11`, latest `0.20.1`) | — |

## Test Matrix Coverage (`docs/TEST_MATRIX.md`)

| Test ID | Status | Scope | Notes |
|---|---|---|---|
| `BLD-01` | **PASS** | B | Core workspace + Tauri 2 desktop release binary + bundled fonts/assets clean on `D:\`. |
| `AUD-02` | **PASS (Build + API)** | B | Cả `horizon-client.exe` (281.3 MB) và `horizon-prepare.exe` (4.85 MB) build sạch nguyên bản upstream trên Windows GNU và xác minh `--launch-api` (`0.1.1`). Join staging thật vẫn chờ `T03` + tài khoản MS/bộ tài nguyên `26.4.1`. |
| `CAT-01..04` | **PASS** | F | Official chronological order, exact metadata & rule filtering, Native protocol vs `26.4.1` resource pin separation. |
| `SEC-01..04`, `SEC-07`, `SEC-10` | **PASS** | F | Ed25519 exact-byte verification, replay/expiry/revocation, safe ZIP anti-traversal/bomb, unknown fields rejected, diagnostics redaction & opt-in consent, revoked update refusal. |
| `AUTH-01`, `AUTH-03` | **PASS** | F | Offline ASCII 3–16 validation, duplicate warning, scope separation, no tokens in JSON, chunked Credential Manager 2000-byte storage & XSTS error mapping. |
| `DL-01..07` | **PASS** | F | Streaming SHA-256 download, mismatch rejection, journal crash recovery, lock conflict, GC saves preservation, schema-ahead read-only refusal. |
| `UI-01..04` | **PASS** | F | `Be Vietnam Pro` 900 title, iOS `CHƠI NGAY`, icon-only SVG `Cài đặt`, `ShowcaseDeck` real SLP data, 2-column bottom bar, `PlayerHead` avatar, `NewsOverlay`, `AI Điều chỉnh` v2, MS Device Code UI + runtime Client ID box, `1.21.4` security block banner, `Esc` dismiss. |
| `AUD-03`, `AUD-04`, `AND-01..04` | **BLOCKED** | D | Requires Android SDK/NDK + physical ARM64 device. |
| `AUTH-02` | **BLOCKED** | D | Flow code đã hoàn chỉnh (Device Code → XBL → XSTS → MC `launcher/login` / `login_with_xbox` → Entitlements → Profile → auto refresh), nhưng login live cần Azure Public Client ID (`IS7MC_MS_CLIENT_ID`) do chủ dự án đăng ký và duyệt Mojang (`aka.ms/mce-reviewappid`). Có thể nhập trực tiếp trong popup Tài khoản. |
| `SEC-08`, `SEC-09`, `RUN-03`, `NET-*`, `WORLD-*`, `PACK-*`, `MODE-*` | **BLOCKED** | S | Requires authorized IS7MC staging environment & first-run legal Minecraft `26.4.1` prepare/join test. |
