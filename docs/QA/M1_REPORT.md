# IS7MC Client (LD Client) — M1 Build & Verification Report

- **Ngày:** 2026-12-20
- **Chi tiết run & SHA-256:** [runs/m1-20261220/report.md](runs/m1-20261220/report.md)
- **Hướng dẫn build/chạy trên ổ `D:\`:** [docs/BUILD.md](../BUILD.md)

## Đã hoàn thành thực tế trên ổ `D:\` (không cài toolchain lên `C:\`)
1. **Portable WinLibs GCC `16.2.0` (`msvcrt`)** tại `D:\mingw64` + định tuyến toàn bộ cache/store/build sang `D:\LD Client\.build-cache\` và `D:\ldc-target\` (`scripts/env-d-drive.ps1`).
2. **Rust Workspace (9 crates, 57/57 tests PASS + live Modrinth 7/7 PASS, `fmt=0`, `clippy -D warnings = 0`, 0 Cargo warnings):**
   - `launcher-contracts` (`0.7.0`, `is7mc.net`, `DEFAULT_TARGET_VERSION = "26.4.1"`, `MicrosoftBrowserAuthStart`, GitHub `UpdateOffer`), `manifest-core` (GitHub trusted origins), `account-core` (RFC 8252 Authorization Code + PKCE browser OAuth + Device Code fallback), `content-store` (`servers_dat.rs` + `resource_pack_guard.rs`), `classic-adapter` (zero-spawn `<java_home>/release` parser), `native-adapter` (`IS7MC_TARGET_PROTOCOL` override), `diagnostics`, `launcher-core` (`updater.rs` GitHub SHA-256 atomic self-updater, `all_windows_command_spawns_suppress_console_window`), `android-jni`.
3. **Desktop App Tauri 2 + React 19 + TypeScript strict (`apps/desktop/`):**
   - Bản **v0.7.3**: Preloader obsidian/amber không inline `<script>` (zero white flash), Single-Instance Win32 mutex, `WEBVIEW2_USER_DATA_FOLDER` định tuyến về ổ `D:\`, **0 `java.exe` / 0 `conhost.exe` (kể cả ẩn)** lúc khởi động.
   - Binary release **`D:\ldc-target\release\ld-client-desktop.exe`**: **`6,220,288` bytes**, SHA-256 `EC37091B3216ACCA3F5E3C1CE81B0DD3C9A87F232721171410ECE5A1896E8984`, PE Subsystem `2` (`WINDOWS_GUI`), mở lạnh **`358 ms`**, idle WorkingSet **`31.2 MiB`**.
   - Ảnh kiểm duyệt cửa sổ live: [desktop-preloader-v11-verified.png](runs/m1-20261220/desktop-preloader-v11-verified.png), [desktop-home-v11-verified.png](runs/m1-20261220/desktop-home-v11-verified.png) & splash game [horizon-is7-splash-v2-verified.png](runs/m1-20261220/horizon-is7-splash-v2-verified.png).
4. **Retest `T02` Horizon (`engines/horizon` branch `is7mc-fork` @ `7bb1dbb1` + patch `IS7 Client` / `IS7MC`, pack security & `IS7MC_TARGET_PROTOCOL`):**
   - **`horizon-client.exe`** (`196,216,844` → **`163,368,870` bytes**, SHA-256 `9E2134FAAE799B239464255672A6AEA8DC7CBE5270344B885674AFA5013B71B8`) — `--launch-api` exit `0` (`0.1.1`, `minecraft: "26.4.1"`), hỗ trợ `IS7MC_TARGET_PROTOCOL` cho proxy Velocity/ViaVersion/TCPShield.
   - Ảnh splash v2: [horizon-is7-splash-v2-verified.png](runs/m1-20261220/horizon-is7-splash-v2-verified.png).
   - **`horizon-prepare.exe`** (`4,854,807` → **`3,482,030` bytes**, SHA-256 `B50ACAEE90613C25AB62448451F0E21EBF36B208F77481A5DADF6897B96CD67E`) — `--root "D:\LD Client\engines\horizon" --launch-api` exit `0` (`0.1.1`, `java_major: 25`, `schema: 7`, `output_version: 5`).
   - Patch UTF-8 đầy đủ lưu tại `patches/horizon/is7mc-branding-and-pack-security.patch` (`74,285` bytes, LGPL-3.0).
5. **Android Shell Scaffold (`apps/android/`):** Kotlin + Jetpack Compose 3 nút + ModalBottomSheet + JNI bridge (`CoreBridge.kt`).

## Hạng mục còn `BLOCKED` (chưa được phép gắn `Stable`)
- **In-game join staging `1.21.11` & prepare tài nguyên `26.4.1` lần đầu (`T03`):** cần URL staging IS7MC được ủy quyền và chạy thật game với tài khoản hợp pháp (code pipeline đã hoàn chỉnh).
- **Android APK & real device QA (`T04`/`T05`/`T36`/`T40`):** cần Android SDK/NDK (`27.2.12479018` / `29.0.14206865`) và điện thoại ARM64 vật lý.
- **Microsoft OAuth live (`AUTH-02`):** flow code đã hoàn chỉnh, chỉ chờ `IS7MC_MS_CLIENT_ID` (Azure Public Client App của chủ dự án + duyệt Mojang tại `aka.ms/mce-reviewappid`), có thể nhập trực tiếp trong popup Tài khoản.
- **Security sign-off `1.21.4` (`SEC-08`) & offline-mode admission (`SEC-09`):** giữ `1.21.4` online = `SECURITY_BLOCKED` cho tới khi kiểm thử trên staging.
