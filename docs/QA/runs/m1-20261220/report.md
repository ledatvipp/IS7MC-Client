# QA Run Record — `m1-20261220`

- **Run ID:** `m1-20261220`
- **Date:** 2026-12-20
- **Environment:** Windows 11 Home Single Language `10.0.26300` x64, Rust `1.100.0-x86_64-pc-windows-gnu` + portable WinLibs GCC `16.2.0` (`msvcrt`) tại `D:\mingw64`, Node `v25.2.1`, pnpm `10.30.3`.
- **Host Hardware (verified via CIM + `GlobalMemoryStatusEx`):** `13th Gen Intel(R) Core(TM) i7-1355U` (10C/12T), `Intel(R) Iris(R) Xe Graphics`, 16 GiB RAM.
- **Design reference disclosure:** Hosted `uizze.com/mcp` was not connected in this session; visual overhaul was grounded directly in the owner's local `D:\D\ALL\All Web\Website-IS7MC` codebase/assets and verified against a real `PrintWindow` capture (`1136x689`).

## Built Release Artifacts (Local unsigned dev builds)

| Artifact | Path | Size (bytes) | SHA-256 |
|---|---|---:|---|
| Desktop Launcher (`ld-client-desktop.exe`, v0.4.1 Fabric optimization mods sync) | `D:\ldc-target\release\ld-client-desktop.exe` | `31,875,585` | `EF47940B6359806B3CC9B4D6FF9EF14EF80D45AC40E388050C7EA206AF662A42` |
| Upstream Horizon Client (`horizon-client.exe`, unedited `fast` profile) | `D:\LD Client\.build-cache\horizon-target\fast\horizon-client.exe` | `281,308,621` | `5904862B67ACFAB23BD0AD19B7B99C60DBDF6DEE55D6DC17372F4D0CAFCCE86F` |
| Upstream Horizon Preparer (`horizon-prepare.exe`, unedited `fast` profile) | `D:\LD Client\.build-cache\horizon-target\fast\horizon-prepare.exe` | `4,854,807` | `FCEEDD151EAD2E5A1CDC2CE29A2C63A485620E2B072DF4D43E94CA12C57D42A5` |

> Cả `horizon-client.exe` và `horizon-prepare.exe` đã được stage tại `D:\LD Client\.build-cache\app-data\engines\horizon-c2fa48c5\` (gitignored).

## Verification Summary

| Suite / Command | Exit Code | Result | Evidence |
|---|---:|---|---|
| `cargo +1.100.0-x86_64-pc-windows-gnu fmt --all -- --check` | `0` | **PASS** | — |
| `cargo +1.100.0-x86_64-pc-windows-gnu clippy --workspace --exclude ld-client-desktop --all-targets -- -D warnings` | `0` | **PASS (0 warnings/errors)** | — |
| `cargo +1.100.0-x86_64-pc-windows-gnu test --workspace --exclude ld-client-desktop` | `0` | **42 passed, 0 failed** (1 ignored live network test; classic-adapter 10+1) | — |
| `cargo +1.100.0-x86_64-pc-windows-gnu test -p classic-adapter -- --ignored --nocapture` | `0` | **PASS** (live Modrinth sync `1.21.11`: **7/7 JARs** SHA-1 verified & `.is7mc-managed-mods.json` written in `3.80s`) | — |
| `pnpm typecheck` (`apps/desktop`) | `0` | **PASS** | — |
| `pnpm test` (`vitest run`, `apps/desktop`) | `0` | **5/5 passed** (eyebrow/2-col bar/no micro-meta/icon-only settings, NewsOverlay, MS vs Offline separation, `1.21.4` block, `AI Điều chỉnh` v2 3-preset flow) | — |
| `pnpm build` (`tsc --noEmit && vite build`) | `0` | **PASS** (bundled `be-vietnam-pro` 900 + offline fonts + 6 IS7MC assets) | — |
| `cargo +1.100.0-x86_64-pc-windows-gnu build --release -p ld-client-desktop` | `0` | **PASS** (`PrintWindow` 1136×689, startup 3.0s, idle WS **33.9 MiB** ≤ 150 MiB, live SLP `ONLINE · PING 335ms`) | [desktop-home-v5-verified.png](desktop-home-v5-verified.png) |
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
