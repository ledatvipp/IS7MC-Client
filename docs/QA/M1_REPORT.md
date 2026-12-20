# IS7MC Client (LD Client) — M1 Build & Verification Report

- **Ngày:** 2026-12-20
- **Chi tiết run & SHA-256:** [runs/m1-20261220/report.md](runs/m1-20261220/report.md)
- **Hướng dẫn build/chạy trên ổ `D:\`:** [docs/BUILD.md](../BUILD.md)

## Đã hoàn thành thực tế trên ổ `D:\` (không cài toolchain lên `C:\`)
1. **Portable WinLibs GCC `16.2.0` (`msvcrt`)** tại `D:\mingw64` + định tuyến toàn bộ cache/store/build sang `D:\LD Client\.build-cache\` và `D:\ldc-target\` (`scripts/env-d-drive.ps1`).
2. **Rust Workspace (9 crates, 45/45 tests PASS + live Modrinth 7/7 PASS, `fmt=0`, `clippy -D warnings = 0`, 0 Cargo warnings):**
   - `launcher-contracts`, `manifest-core`, `account-core` (Microsoft OAuth 2.0 Device Code → XBL → XSTS → MC `launcher/login`/`login_with_xbox` → Entitlements → Profile → auto-refresh <1h + chunked Windows Credential Manager 2000-byte storage), `content-store` (`servers_dat.rs`: lossless NBT seeder thêm sẵn `IS7MC Network` / `play.is7mc.net`), `classic-adapter` (`java_runtime.rs` + `installer.rs` + `fabric_mods.rs` + JVM preset mượt `MaxGCPauseMillis=50`), `native-adapter` (Horizon Launch API `0.1.1`, `verify_prepared_resources_cli`, `probe_horizon_launch_api`, `map_horizon_exit_code`, `WGPU_BACKEND`, strip `HORIZON_CONTROL`/`HORIZON_MCP_SOCKET`), `diagnostics`, `launcher-core`, `android-jni`.
3. **Desktop App Tauri 2 + React 19 + TypeScript strict (`apps/desktop/`):**
   - Bản **v0.4.2** bật `[profile.release]` (`lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`, `panic = "abort"`), tỉa font chỉ giữ `latin` + `vietnamese`, xóa `hero-bg.jpg` thừa (`563 KB`).
   - Binary release **`D:\ldc-target\release\ld-client-desktop.exe`** giảm từ `31,875,585` còn **`11,481,088` bytes (-64.0%)**, SHA-256 `2D6ADA95F77BC1A63347650AFEEA0E73005CECA9BCA545E9103133A141782869`.
   - Ảnh kiểm duyệt cửa sổ live (`1136×689`, khởi động `3.0s`, idle WorkingSet **32.1 MiB**): [desktop-home-v6-verified.png](runs/m1-20261220/desktop-home-v6-verified.png).
4. **Retest `T02` Horizon (`engines/horizon` nguyên bản trên Windows GNU, bản stage đã `--strip-unneeded`):**
   - **`horizon-client.exe`** (`281,308,621` → **`196,108,300` bytes**, SHA-256 `76E63538CA9592A98F664D4A73D2E0D248CF1B97973F10DDD401A22E260713C2`) — `--launch-api` exit `0` (`0.1.1`, `minecraft: "26.4.1"`).
   - **`horizon-prepare.exe`** (`4,854,807` → **`3,482,030` bytes**, SHA-256 `B50ACAEE90613C25AB62448451F0E21EBF36B208F77481A5DADF6897B96CD67E`) — `--root "D:\LD Client\engines\horizon" --launch-api` exit `0` (`0.1.1`, `java_major: 25`, `schema: 7`, `output_version: 5`).
   - Cả hai đã stage vào `D:\LD Client\.build-cache\app-data\engines\horizon-c2fa48c5\` (gitignored).
5. **Android Shell Scaffold (`apps/android/`):** Kotlin + Jetpack Compose 3 nút + ModalBottomSheet + JNI bridge (`CoreBridge.kt`).

## Hạng mục còn `BLOCKED` (chưa được phép gắn `Stable`)
- **In-game join staging `1.21.11` & prepare tài nguyên `26.4.1` lần đầu (`T03`):** cần URL staging IS7MC được ủy quyền và chạy thật game với tài khoản hợp pháp (code pipeline đã hoàn chỉnh).
- **Android APK & real device QA (`T04`/`T05`/`T36`/`T40`):** cần Android SDK/NDK (`27.2.12479018` / `29.0.14206865`) và điện thoại ARM64 vật lý.
- **Microsoft OAuth live (`AUTH-02`):** flow code đã hoàn chỉnh, chỉ chờ `IS7MC_MS_CLIENT_ID` (Azure Public Client App của chủ dự án + duyệt Mojang tại `aka.ms/mce-reviewappid`), có thể nhập trực tiếp trong popup Tài khoản.
- **Security sign-off `1.21.4` (`SEC-08`) & offline-mode admission (`SEC-09`):** giữ `1.21.4` online = `SECURITY_BLOCKED` cho tới khi kiểm thử trên staging.
