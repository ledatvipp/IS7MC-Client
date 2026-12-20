# QA Run Record — `m1-20261220`

- **Run ID:** `m1-20261220`
- **Date:** 2026-12-20
- **Environment:** Windows 11 Home Single Language `10.0.26300` x64, Rust `1.100.0-x86_64-pc-windows-gnu` + portable WinLibs GCC `16.2.0` (`msvcrt`) tại `D:\mingw64`, Node `v25.2.1`, pnpm `10.30.3`.
- **Host Hardware (verified via CIM + `GlobalMemoryStatusEx`):** `13th Gen Intel(R) Core(TM) i7-1355U` (10C/12T), `Intel(R) Iris(R) Xe Graphics`, 16 GiB RAM.
- **Design reference disclosure:** Hosted `uizze.com/mcp` was not connected in this session; visual overhaul was grounded directly in the owner's local `D:\D\ALL\All Web\Website-IS7MC` codebase/assets and verified against a real `PrintWindow` capture (`1136x689`).

## Built Release Artifacts (Local unsigned dev builds)

| Artifact | Path | Size (bytes) | SHA-256 |
|---|---|---:|---|
| Desktop Launcher (`ld-client-desktop.exe`, v0.3.1 matte obsidian + NewsOverlay + AI Tuner v2) | `D:\ldc-target\release\ld-client-desktop.exe` | `30,483,685` | `4DF74D0F6E792F409302F2465DA93E9BAC85992AD5776274EB653BE33DE9C243` |
| Upstream Horizon Preparer (`horizon-prepare.exe`, unedited) | `D:\LD Client\.build-cache\horizon-target\fast\horizon-prepare.exe` | `4,854,807` | `FCEEDD151EAD2E5A1CDC2CE29A2C63A485620E2B072DF4D43E94CA12C57D42A5` |

## Verification Summary

| Suite / Command | Exit Code | Result | Evidence |
|---|---:|---|---|
| `cargo +1.100.0-x86_64-pc-windows-gnu fmt --all -- --check` | `0` | **PASS** | — |
| `cargo +1.100.0-x86_64-pc-windows-gnu clippy --workspace --exclude ld-client-desktop --all-targets -- -D warnings` | `0` | **PASS (0 warnings/errors)** | — |
| `cargo +1.100.0-x86_64-pc-windows-gnu test --workspace --exclude ld-client-desktop` | `0` | **34 passed, 0 failed** (incl. vanilla default, 4 `hardware_tuner` v2 tests & 2 `news_feed` tests) | — |
| `pnpm typecheck` (`apps/desktop`) | `0` | **PASS** | — |
| `pnpm test` (`vitest run`, `apps/desktop`) | `0` | **5/5 passed** (eyebrow/2-col bar/no micro-meta/icon-only settings, NewsOverlay, MS vs Offline separation, `1.21.4` block, `AI Điều chỉnh` v2 3-preset flow) | — |
| `pnpm build` (`tsc --noEmit && vite build`) | `0` | **PASS** (bundled `be-vietnam-pro` 900 + offline fonts + 6 IS7MC assets) | — |
| `cargo +1.100.0-x86_64-pc-windows-gnu build --release -p ld-client-desktop` | `0` | **PASS** (`PrintWindow` 1136×689, idle WS **31.3 MiB** ≤ 150 MiB, live SLP `ONLINE · PING 289ms`) | [desktop-home-v4-verified.png](desktop-home-v4-verified.png) |
| `engines/horizon`: `cargo +1.100.0-x86_64-pc-windows-gnu build --locked --profile fast -p horizon-prepare` | `0` | **PASS** (`--help` verified) | [t02-retest-gnu.log](logs/t02-retest-gnu.log) |

## Test Matrix Coverage (`docs/TEST_MATRIX.md`)

| Test ID | Status | Scope | Notes |
|---|---|---|---|
| `BLD-01` | **PASS** | B | Core workspace + Tauri 2 desktop release binary + bundled fonts/assets clean on `D:\`. |
| `AUD-02` | **PARTIAL PASS** | B | `horizon-prepare.exe` built cleanly unchanged on `D:\` & `--help` smoke OK. Full `horizon-client.exe` + prepared assets test pending `T03` inputs. |
| `CAT-01..04` | **PASS** | F | Official chronological order, exact metadata & rule filtering, Native protocol vs `26.4.1` resource pin separation. |
| `SEC-01..04`, `SEC-07`, `SEC-10` | **PASS** | F | Ed25519 exact-byte verification, replay/expiry/revocation, safe ZIP anti-traversal/bomb, unknown fields rejected, diagnostics redaction & opt-in consent, revoked update refusal. |
| `AUTH-01`, `AUTH-03` | **PASS** | F | Offline ASCII 3–16 validation, duplicate warning, scope separation, no tokens in JSON. |
| `DL-01..07` | **PASS** | F | Streaming SHA-256 download, mismatch rejection, journal crash recovery, lock conflict, GC saves preservation, schema-ahead read-only refusal. |
| `UI-01..04` | **PASS** | F | Monumental `Anton` title, iOS `CHƠI NGAY`, icon-only SVG `Cài đặt`, `ShowcaseDeck` real SLP data, 3-column bottom bar, `PlayerHead` avatar, `AI Điều chỉnh` hardware tuner, MS/Offline separation, `1.21.4` security block banner, `Esc` dismiss. |
| `AUD-03`, `AUD-04`, `AND-01..04` | **BLOCKED** | D | Requires Android SDK/NDK + physical ARM64 device. |
| `AUTH-02` | **BLOCKED** | D | Requires owner-registered Microsoft Azure public-client ID (`IS7MC_MS_CLIENT_ID`). |
| `SEC-08`, `SEC-09`, `RUN-03`, `NET-*`, `WORLD-*`, `PACK-*`, `MODE-*` | **BLOCKED** | S | Requires authorized IS7MC staging environment & legal Minecraft `26.4.1` assets. |
