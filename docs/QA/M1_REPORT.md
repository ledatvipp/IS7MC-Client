# IS7MC Client (LD Client) — M1 Build & Verification Report

- **Ngày:** 2026-12-20
- **Chi tiết run & SHA-256:** [runs/m1-20261220/report.md](runs/m1-20261220/report.md)
- **Hướng dẫn build/chạy trên ổ `D:\`:** [docs/BUILD.md](../BUILD.md)

## Đã hoàn thành thực tế trên ổ `D:\` (không cài toolchain lên `C:\`)
1. **Portable WinLibs GCC `16.2.0` (`msvcrt`)** tại `D:\mingw64` + định tuyến toàn bộ cache/store/build sang `D:\LD Client\.build-cache\` và `D:\ldc-target\` (`scripts/env-d-drive.ps1`).
2. **Rust Workspace (9 crates, 32/32 tests PASS, `fmt=0`, `clippy -D warnings = 0`):**
   - `launcher-contracts` (đã đặt mặc định Minecraft chuẩn: `High`, `12` chunks, `120` FPS, RAM Auto, `Vanilla`), `manifest-core`, `account-core`, `content-store`, `classic-adapter`, `native-adapter`, `diagnostics`, `launcher-core` (bổ sung `hardware_tuner.rs` đọc CPU/GPU/RAM thật trên Windows qua `GlobalMemoryStatusEx` + CIM với chế độ đề xuất nới rộng), `android-jni`.
3. **Desktop App Tauri 2 + React 19 + TypeScript strict (`apps/desktop/`):**
   - Thiết kế lại toàn bộ theo **`Website-IS7MC`**: nền Tu Tiên obsidian + lưới kiến trúc, tiêu đề **`IS7MC CLIENT`** dùng font **`Anton`** offline (`@fontsource`), dòng mô tả chuyển động `BlurWord` (`Chakra Petch`), nút **`CHƠI NGAY`** to kiểu iOS có specular highlight & shimmer, nút **`Phiên bản`** kính mờ, nút **`Cài đặt`** chỉ icon SVG bánh răng (`58×58px`), **`ShowcaseDeck`** hiển thị 4 cụm chơi với **ping SLP thật** (`ONLINE · PING 335ms`), thanh **3 cột** phía dưới (`01 // ĐỊA CHỈ MÁY CHỦ`, `02 // ENGINE & PHIÊN BẢN`, `03 // TRẠNG THÁI`), avatar **đầu người chơi Minecraft thật** (`https://mc-heads.net/avatar/...` kèm SVG Steve fallback khi offline), và **AI Điều chỉnh** ngay trong popup Cài đặt.
   - Đã tự chụp & kiểm duyệt cửa sổ thật (`1136x689`, idle WorkingSet **33.6 MiB**) tại [desktop-home-v3-verified.png](runs/m1-20261220/desktop-home-v3-verified.png).
   - Binary release **`D:\ldc-target\release\ld-client-desktop.exe`** (`30,237,694` bytes, SHA-256 `B296447C1B5811EEB45B299A6CFBC1A81FDE3C6875914B9E8EFC8B82F1A34DDE`).
   - Ghi chú trung thực: MCP hosted `uizze.com/mcp` chưa kết nối trong phiên này; thiết kế bám trực tiếp vào repo `Website-IS7MC` và kiểm duyệt bằng ảnh `PrintWindow` thật.
4. **Retest `T02` Horizon:**
   - Binary **`D:\LD Client\.build-cache\horizon-target\fast\horizon-prepare.exe`** (`4,854,807` bytes, SHA-256 `FCEEDD151EAD2E5A1CDC2CE29A2C63A485620E2B072DF4D43E94CA12C57D42A5`) build sạch từ upstream nguyên bản và chạy `--help` thành công.
5. **Android Shell Scaffold (`apps/android/`):** Kotlin + Jetpack Compose 3 nút + ModalBottomSheet + JNI bridge (`CoreBridge.kt`).

## Hạng mục còn `BLOCKED` (chưa được phép gắn `Stable`)
- **Build & chạy `horizon-client.exe` + join staging `1.21.11` (`T02`/`T03`):** cần thêm bộ game Minecraft `26.4.1` hợp pháp và URL staging IS7MC được ủy quyền.
- **Android APK & real device QA (`T04`/`T05`/`T36`/`T40`):** cần Android SDK/NDK (`27.2.12479018` / `29.0.14206865`) và điện thoại ARM64 vật lý.
- **Microsoft OAuth live (`AUTH-02`):** cần `IS7MC_MS_CLIENT_ID` (Azure Public Client App của chủ dự án).
- **Security sign-off `1.21.4` (`SEC-08`) & offline-mode admission (`SEC-09`):** giữ `1.21.4` online = `SECURITY_BLOCKED` cho tới khi kiểm thử trên staging.
