# IS7MC Client (LD Client) — M1 Build & Verification Report

- **Ngày:** 2026-12-20
- **Chi tiết run & SHA-256:** [runs/m1-20261220/report.md](runs/m1-20261220/report.md)
- **Hướng dẫn build/chạy trên ổ `D:\`:** [docs/BUILD.md](../BUILD.md)

## Đã hoàn thành thực tế trên ổ `D:\` (không cài toolchain lên `C:\`)
1. **Portable WinLibs GCC `16.2.0` (`msvcrt`)** tại `D:\mingw64` + định tuyến toàn bộ cache/store/build sang `D:\LD Client\.build-cache\` và `D:\ldc-target\` (`scripts/env-d-drive.ps1`).
2. **Rust Workspace (9 crates, 27/27 tests PASS, `fmt=0`, `clippy -D warnings = 0`):**
   - `launcher-contracts`, `manifest-core`, `account-core`, `content-store`, `classic-adapter`, `native-adapter`, `diagnostics`, `launcher-core`, `android-jni`.
3. **Desktop App Tauri 2 + React 19 + TypeScript strict (`apps/desktop/`):**
   - Đã sửa lỗi `localhost refused to connect` (bật `custom-protocol` mặc định nhúng `dist/` + ảnh hero `hero-bg.jpg` vào `.exe`).
   - `typecheck=0`, `vitest 4/4 passed`, `vite build=0`.
   - Đã thiết kế lại toàn bộ UI theo thẩm mỹ **Horizon Launcher & Modrinth App** (triệt tiêu viền neon, chữ italic gradient và `<select>` thô); đã tự chụp & kiểm duyệt cửa sổ thật `1120x680` tại [desktop-home-verified.png](runs/m1-20261220/desktop-home-verified.png) (hiển thị thật SLP ping `play.is7mc.net`).
   - Binary release **`D:\ldc-target\release\ld-client-desktop.exe`** (`27,422,309` bytes, SHA-256 `64BD913DB08F5D4D18392ABFB10E8303D1F8A489B9349090C73C6A3A73C0029B`).
4. **Retest `T02` Horizon:**
   - Binary **`D:\LD Client\.build-cache\horizon-target\fast\horizon-prepare.exe`** (`4,854,807` bytes, SHA-256 `FCEEDD151EAD2E5A1CDC2CE29A2C63A485620E2B072DF4D43E94CA12C57D42A5`) build sạch từ upstream nguyên bản và chạy `--help` thành công.
5. **Android Shell Scaffold (`apps/android/`):** Kotlin + Jetpack Compose 3 nút + ModalBottomSheet + JNI bridge (`CoreBridge.kt`).

## Hạng mục còn `BLOCKED` (chưa được phép gắn `Stable`)
- **Build & chạy `horizon-client.exe` + join staging `1.21.11` (`T02`/`T03`):** cần thêm bộ game Minecraft `26.4.1` hợp pháp và URL staging IS7MC được ủy quyền.
- **Android APK & real device QA (`T04`/`T05`/`T36`/`T40`):** cần Android SDK/NDK (`27.2.12479018` / `29.0.14206865`) và điện thoại ARM64 vật lý.
- **Microsoft OAuth live (`AUTH-02`):** cần `IS7MC_MS_CLIENT_ID` (Azure Public Client App của chủ dự án).
- **Security sign-off `1.21.4` (`SEC-08`) & offline-mode admission (`SEC-09`):** giữ `1.21.4` online = `SECURITY_BLOCKED` cho tới khi kiểm thử trên staging.
