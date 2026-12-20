# IS7MC Client (LD Client) — M1 Build & Verification Report

- **Ngày:** 2026-12-20
- **Chi tiết run & SHA-256:** [runs/m1-20261220/report.md](runs/m1-20261220/report.md)
- **Hướng dẫn build/chạy trên ổ `D:\`:** [docs/BUILD.md](../BUILD.md)

## Đã hoàn thành thực tế trên ổ `D:\` (không cài toolchain lên `C:\`)
1. **Portable WinLibs GCC `16.2.0` (`msvcrt`)** tại `D:\mingw64` + định tuyến toàn bộ cache/store/build sang `D:\LD Client\.build-cache\` và `D:\ldc-target\` (`scripts/env-d-drive.ps1`).
2. **Rust Workspace (9 crates, 34/34 tests PASS, `fmt=0`, `clippy -D warnings = 0`):**
   - `launcher-contracts`, `manifest-core`, `account-core`, `content-store`, `classic-adapter`, `native-adapter`, `diagnostics`, `launcher-core` (`hardware_tuner.rs` v2 đọc CPU/GPU/RAM/Hz thật + điểm số + 3 preset + `news_feed.rs` đọc live `https://is7mc.net/api/discord/messages` kèm fallback changelog), `android-jni`.
3. **Desktop App Tauri 2 + React 19 + TypeScript strict (`apps/desktop/`):**
   - Bản **v0.3.1** matte architectural obsidian (loại bỏ hoàn toàn cảm giác nhựa bóng): font **`Be Vietnam Pro` 900** cho `IS7MC CLIENT`, eyebrow **`IS7MC NETWORK // LAUNCHER`**, animation `blur(14px) → 0` đúng chuẩn web cho `NƠI ĐỂ ...`, nút **`CHƠI NGAY`** chữ lớn **`24px / 900`**, bỏ dòng micro-meta và bỏ ô `03 // TRẠNG THÁI` còn thanh 2 cột gọn gàng, thêm nút **`v0.1.0 | TIN TỨC`** mở trang **`TIN TỨC MỚI NHẤT.`** giống hệt Website-IS7MC, **AI Điều chỉnh v2** 3 preset + xem trước thay đổi.
   - Đã tự chụp & kiểm duyệt cửa sổ thật (`1136×689`, idle WorkingSet **31.3 MiB**) tại [desktop-home-v4-verified.png](runs/m1-20261220/desktop-home-v4-verified.png).
   - Binary release **`D:\ldc-target\release\ld-client-desktop.exe`** (`30,483,685` bytes, SHA-256 `4DF74D0F6E792F409302F2465DA93E9BAC85992AD5776274EB653BE33DE9C243`).
4. **Retest `T02` Horizon:**
   - Binary **`D:\LD Client\.build-cache\horizon-target\fast\horizon-prepare.exe`** (`4,854,807` bytes, SHA-256 `FCEEDD151EAD2E5A1CDC2CE29A2C63A485620E2B072DF4D43E94CA12C57D42A5`) build sạch từ upstream nguyên bản và chạy `--help` thành công.
5. **Android Shell Scaffold (`apps/android/`):** Kotlin + Jetpack Compose 3 nút + ModalBottomSheet + JNI bridge (`CoreBridge.kt`).

## Hạng mục còn `BLOCKED` (chưa được phép gắn `Stable`)
- **Build & chạy `horizon-client.exe` + join staging `1.21.11` (`T02`/`T03`):** cần thêm bộ game Minecraft `26.4.1` hợp pháp và URL staging IS7MC được ủy quyền.
- **Android APK & real device QA (`T04`/`T05`/`T36`/`T40`):** cần Android SDK/NDK (`27.2.12479018` / `29.0.14206865`) và điện thoại ARM64 vật lý.
- **Microsoft OAuth live (`AUTH-02`):** cần `IS7MC_MS_CLIENT_ID` (Azure Public Client App của chủ dự án).
- **Security sign-off `1.21.4` (`SEC-08`) & offline-mode admission (`SEC-09`):** giữ `1.21.4` online = `SECURITY_BLOCKED` cho tới khi kiểm thử trên staging.
