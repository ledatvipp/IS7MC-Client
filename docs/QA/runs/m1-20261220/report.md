# QA Run Record — `m1-20261220`

- **Run ID:** `m1-20261220`
- **Date:** 2026-12-20
- **Environment:** Windows 11 Home Single Language `10.0.26300` x64, Rust `1.100.0-x86_64-pc-windows-gnu` + portable WinLibs GCC `16.2.0` (`msvcrt`) tại `D:\mingw64`, Node `v25.2.1`, pnpm `10.30.3`.
- **Disk safety:** `C:` free **13.58 GiB** (không cài thêm toolchain/cache lên `C:`), `D:` free **34.24 GiB**.

## Built Release Artifacts (Local unsigned dev builds)

| Artifact | Path | Size (bytes) | SHA-256 |
|---|---|---:|---|
| Desktop Launcher (`ld-client-desktop.exe`, `custom-protocol` bundled) | `D:\ldc-target\release\ld-client-desktop.exe` | `27,420,591` | `15C379722145815B337135DC8CF790A71972236A83BE4827A38D06FC8456219C` |
| Upstream Horizon Preparer (`horizon-prepare.exe`, unedited) | `D:\LD Client\.build-cache\horizon-target\fast\horizon-prepare.exe` | `4,854,807` | `FCEEDD151EAD2E5A1CDC2CE29A2C63A485620E2B072DF4D43E94CA12C57D42A5` |

## Verification Summary

| Suite / Command | Exit Code | Result | Log |
|---|---:|---|---|
| `cargo +1.100.0-x86_64-pc-windows-gnu test --workspace --exclude ld-client-desktop` | `0` | **27 passed, 0 failed** (across 9 crates) | [rust-test.log](logs/rust-test.log) |
| `cargo +1.100.0-x86_64-pc-windows-gnu fmt --all -- --check` | `0` | **PASS** | [rust-clippy.log](logs/rust-clippy.log) |
| `cargo +1.100.0-x86_64-pc-windows-gnu clippy --workspace --exclude ld-client-desktop --all-targets -- -D warnings` | `0` | **PASS (0 warnings/errors)** | [rust-clippy.log](logs/rust-clippy.log) |
| `pnpm typecheck` (`apps/desktop`) | `0` | **PASS** | [frontend-check.log](logs/frontend-check.log) |
| `pnpm test` (`vitest run`, `apps/desktop`) | `0` | **4/4 passed** | [frontend-check.log](logs/frontend-check.log) |
| `pnpm build` (`tsc --noEmit && vite build`) | `0` | **PASS** (`dist/` + `hero-bg` built) | [frontend-check.log](logs/frontend-check.log) |
| `cargo +1.100.0-x86_64-pc-windows-gnu build --release -p ld-client-desktop` | `0` | **PASS** (`custom-protocol`, `hero-bg` embedded, smoke launch `IS7MC Client` alive 4s) | [desktop-release-build-v2.log](logs/desktop-release-build-v2.log) |
| `engines/horizon`: `cargo +1.100.0-x86_64-pc-windows-gnu build --locked --profile fast -p horizon-prepare` | `0` | **PASS** (`--help` verified) | [t02-retest-gnu.log](logs/t02-retest-gnu.log) |

## Test Matrix Coverage (`docs/TEST_MATRIX.md`)

| Test ID | Status | Scope | Notes |
|---|---|---|---|
| `BLD-01` | **PASS** | B | Core workspace + Tauri 2 desktop release binary + frontend build clean on `D:\`. |
| `AUD-02` | **PARTIAL PASS** | B | `horizon-prepare.exe` built cleanly unchanged on `D:\` & `--help` smoke OK. Full `horizon-client.exe` + prepared assets test pending `T03` inputs. |
| `CAT-01..04` | **PASS** | F | Official chronological order, exact metadata & rule filtering, Native protocol vs `26.4.1` resource pin separation. |
| `SEC-01..04`, `SEC-07`, `SEC-10` | **PASS** | F | Ed25519 exact-byte verification, replay/expiry/revocation, safe ZIP anti-traversal/bomb, unknown fields rejected, diagnostics redaction & opt-in consent, revoked update refusal. |
| `AUTH-01`, `AUTH-03` | **PASS** | F | Offline ASCII 3–16 validation, duplicate warning, scope separation, no tokens in JSON. |
| `DL-01..07` | **PASS** | F | Streaming SHA-256 download, mismatch rejection, journal crash recovery, lock conflict, GC saves preservation, schema-ahead read-only refusal. |
| `UI-01..04` | **PASS** | F | Strictly 3 home buttons, Offline name field hidden on Microsoft tab, `1.21.4` security block banner, `Esc` dismiss. |
| `AUD-03`, `AUD-04`, `AND-01..04` | **BLOCKED** | D | Requires Android SDK/NDK + physical ARM64 device. |
| `AUTH-02` | **BLOCKED** | D | Requires owner-registered Microsoft Azure public-client ID (`IS7MC_MS_CLIENT_ID`). |
| `SEC-08`, `SEC-09`, `RUN-03`, `NET-*`, `WORLD-*`, `PACK-*`, `MODE-*` | **BLOCKED** | S | Requires authorized IS7MC staging environment & legal Minecraft `26.4.1` assets. |
