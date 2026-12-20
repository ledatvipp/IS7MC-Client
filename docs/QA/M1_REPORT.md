# IS7MC Client (LD Client) — M1 Build & Verification Report

- **Ngày:** 2026-12-20
- **Chi tiết run & SHA-256:** [runs/m1-20261220/report.md](runs/m1-20261220/report.md)
- **Hướng dẫn build/chạy trên ổ `D:\`:** [docs/BUILD.md](../BUILD.md)

## Đã hoàn thành thực tế trên ổ `D:\` (không cài toolchain lên `C:\`)
1. **Portable WinLibs GCC `16.2.0` (`msvcrt`)** tại `D:\mingw64` + định tuyến toàn bộ cache/store/build sang `D:\LD Client\.build-cache\` và `D:\ldc-target\` (`scripts/env-d-drive.ps1`).
2. **Rust Workspace (9 crates, 42/42 tests PASS + live Modrinth 7/7 PASS, `fmt=0`, `clippy -D warnings = 0`):**
   - `launcher-contracts`, `manifest-core`, `account-core` (Microsoft OAuth 2.0 Device Code → XBL → XSTS → MC `launcher/login`/`login_with_xbox` → Entitlements → Profile → auto-refresh <1h + chunked Windows Credential Manager 2000-byte storage), `content-store`, `classic-adapter` (`java_runtime.rs` + `installer.rs` + `fabric_mods.rs`: tự tải & kiểm SHA-1 bộ 7 mod Fabric tối ưu từ Modrinth gồm `Fabric API`, `Sodium`, `Lithium`, `FerriteCore`, `ImmediatelyFast`, `Dynamic FPS`, `Entity Culling`, giữ nguyên mod của người chơi), `native-adapter` (Horizon Launch API `0.1.1`, `horizon-prepare.json`, `--session-stdin`, strip `HORIZON_CONTROL`/`HORIZON_MCP_SOCKET`), `diagnostics`, `launcher-core` (async cancellable launch pipeline + stderr deadlock fix + `hardware_tuner.rs` v2 + `news_feed.rs`), `android-jni`.
3. **Desktop App Tauri 2 + React 19 + TypeScript strict (`apps/desktop/`):**
   - Bản **v0.4.1** tự động đồng bộ bộ 7 mod Fabric tối ưu từ Modrinth khi chọn `Classic · Fabric tối ưu` kèm tiến trình `phase.downloading_mods` và ghi chú gọn trong `VersionModal` (home vẫn đúng 3 nút).
   - Binary release **`D:\ldc-target\release\ld-client-desktop.exe`** (`31,875,585` bytes, SHA-256 `EF47940B6359806B3CC9B4D6FF9EF14EF80D45AC40E388050C7EA206AF662A42`).
   - Ảnh kiểm duyệt cửa sổ live gần nhất (`1136×689`, khởi động `3.0s`, idle WorkingSet **33.9 MiB**): [desktop-home-v5-verified.png](runs/m1-20261220/desktop-home-v5-verified.png).
4. **Retest `T02` Horizon (`engines/horizon` nguyên bản trên Windows GNU):**
   - **`horizon-client.exe`** (`281,308,621` bytes, SHA-256 `5904862B67ACFAB23BD0AD19B7B99C60DBDF6DEE55D6DC17372F4D0CAFCCE86F`) — `--launch-api` exit `0` (Launch API `0.1.1`, `minecraft: "26.4.1"`).
   - **`horizon-prepare.exe`** (`4,854,807` bytes, SHA-256 `FCEEDD151EAD2E5A1CDC2CE29A2C63A485620E2B072DF4D43E94CA12C57D42A5`) — `--root "D:\LD Client\engines\horizon" --launch-api` exit `0` (Launch API `0.1.1`, `java_major: 25`, `schema: 7`, `output_version: 5`).
   - Cả hai đã stage vào `D:\LD Client\.build-cache\app-data\engines\horizon-c2fa48c5\` (gitignored).
5. **Android Shell Scaffold (`apps/android/`):** Kotlin + Jetpack Compose 3 nút + ModalBottomSheet + JNI bridge (`CoreBridge.kt`).

## Hạng mục còn `BLOCKED` (chưa được phép gắn `Stable`)
- **In-game join staging `1.21.11` & prepare tài nguyên `26.4.1` lần đầu (`T03`):** cần URL staging IS7MC được ủy quyền và chạy thật game với tài khoản hợp pháp (code pipeline đã hoàn chỉnh).
- **Android APK & real device QA (`T04`/`T05`/`T36`/`T40`):** cần Android SDK/NDK (`27.2.12479018` / `29.0.14206865`) và điện thoại ARM64 vật lý.
- **Microsoft OAuth live (`AUTH-02`):** flow code đã hoàn chỉnh, chỉ chờ `IS7MC_MS_CLIENT_ID` (Azure Public Client App của chủ dự án + duyệt Mojang tại `aka.ms/mce-reviewappid`), có thể nhập trực tiếp trong popup Tài khoản.
- **Security sign-off `1.21.4` (`SEC-08`) & offline-mode admission (`SEC-09`):** giữ `1.21.4` online = `SECURITY_BLOCKED` cho tới khi kiểm thử trên staging.
