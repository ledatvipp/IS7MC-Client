# IS7MC Client (LD Client) — M1 Build & Verification Report

- **Ngày:** 2026-12-20
- **Chi tiết run & SHA-256:** [runs/m1-20261220/report.md](runs/m1-20261220/report.md)
- **Hướng dẫn build/chạy trên ổ `D:\`:** [docs/BUILD.md](../BUILD.md)

## Đã hoàn thành thực tế trên ổ `D:\` (không cài toolchain lên `C:\`)
1. **Portable WinLibs GCC `16.2.0` (`msvcrt`)** tại `D:\mingw64` + định tuyến toàn bộ cache/store/build sang `D:\LD Client\.build-cache\` và `D:\ldc-target\` (`scripts/env-d-drive.ps1`).
2. **Rust Workspace (9 crates, 52/52 tests PASS + live Modrinth 7/7 PASS, `fmt=0`, `clippy -D warnings = 0`, 0 Cargo warnings):**
   - `launcher-contracts` (`is_snapshot`, `fabric_channel`), `manifest-core`, `account-core`, `content-store` (`servers_dat.rs` + `resource_pack_guard.rs`), `classic-adapter` (`fetch_mojang_catalog` live releases + snapshots from `1.21.4`, `fabric_channel` `stable`/`latest`, `fabric_mods.rs`, `preferred_windowless_java` + `CREATE_NO_WINDOW` Java probe), `native-adapter` (Horizon Launch API `0.1.1`), `diagnostics`, `launcher-core` (`list_versions_live`, `open_default_fast`, `open_process_log_stdio`, `all_windows_command_spawns_suppress_console_window`), `android-jni`.
3. **Desktop App Tauri 2 + React 19 + TypeScript strict (`apps/desktop/`):**
   - Bản **v0.6.1** sửa triệt để lỗi nháy nhiều cửa sổ terminal khi khởi động `ld-client-desktop.exe` và khi chạy game Classic/Native (`CREATE_NO_WINDOW`, ưu tiên `javaw.exe`, redirect log ra `logs/is7-classic.log` & `logs/is7-native.log`, `rundll32.exe` thay `cmd /C start`), bổ sung test chống hồi quy toàn workspace.
   - Binary release **`D:\ldc-target\release\ld-client-desktop.exe`**: **`11,544,576` bytes**, SHA-256 `850288C365928F6ED7912974DEC3A0CD7335ACA8DB709E9FA9CB0AC712470B24`, PE Subsystem `2` (`WINDOWS_GUI`), **0 cửa sổ console hiển thị** (`EnumWindows` verified), mở lạnh **`682 ms`**, idle WorkingSet **`33.6 MiB`**.
   - Ảnh kiểm duyệt cửa sổ live: [desktop-home-v7-verified.png](runs/m1-20261220/desktop-home-v7-verified.png) & splash game [horizon-is7-splash-v2-verified.png](runs/m1-20261220/horizon-is7-splash-v2-verified.png).
4. **Retest `T02` Horizon (`engines/horizon` branch `is7mc-fork` @ `7bb1dbb1` + patch `IS7 Client` / `IS7MC` & pack security):**
   - **`horizon-client.exe`** (`281,587,290` → **`196,216,844` bytes**, SHA-256 `A6F5DB397E953E9D0A51BE4B56BAB02AC0E2FADF558B5F1410E725FC451557DC`) — `--launch-api` exit `0` (`0.1.1`, `minecraft: "26.4.1"`), live splash v2 verified **không còn đè chữ**, title **`IS7 Client`**, tagline **`IS7MC Network · Native Rust Engine`**, `en_us`/`vi_vn`/F3/loading mark/boot logs đổi sang **`IS7MC`**.
   - Ảnh splash v2: [horizon-is7-splash-v2-verified.png](runs/m1-20261220/horizon-is7-splash-v2-verified.png).
   - **`horizon-prepare.exe`** (`4,854,807` → **`3,482,030` bytes**, SHA-256 `B50ACAEE90613C25AB62448451F0E21EBF36B208F77481A5DADF6897B96CD67E`) — `--root "D:\LD Client\engines\horizon" --launch-api` exit `0` (`0.1.1`, `java_major: 25`, `schema: 7`, `output_version: 5`).
   - Patch UTF-8 đầy đủ lưu tại `patches/horizon/is7mc-branding-and-pack-security.patch` (`71,726` bytes, LGPL-3.0).
5. **Android Shell Scaffold (`apps/android/`):** Kotlin + Jetpack Compose 3 nút + ModalBottomSheet + JNI bridge (`CoreBridge.kt`).

## Hạng mục còn `BLOCKED` (chưa được phép gắn `Stable`)
- **In-game join staging `1.21.11` & prepare tài nguyên `26.4.1` lần đầu (`T03`):** cần URL staging IS7MC được ủy quyền và chạy thật game với tài khoản hợp pháp (code pipeline đã hoàn chỉnh).
- **Android APK & real device QA (`T04`/`T05`/`T36`/`T40`):** cần Android SDK/NDK (`27.2.12479018` / `29.0.14206865`) và điện thoại ARM64 vật lý.
- **Microsoft OAuth live (`AUTH-02`):** flow code đã hoàn chỉnh, chỉ chờ `IS7MC_MS_CLIENT_ID` (Azure Public Client App của chủ dự án + duyệt Mojang tại `aka.ms/mce-reviewappid`), có thể nhập trực tiếp trong popup Tài khoản.
- **Security sign-off `1.21.4` (`SEC-08`) & offline-mode admission (`SEC-09`):** giữ `1.21.4` online = `SECURITY_BLOCKED` cho tới khi kiểm thử trên staging.
