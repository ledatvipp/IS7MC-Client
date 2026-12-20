# ADR-0005: Packaging, Distribution & Update Strategy

- **Status:** Proposed (chờ hoàn tất M0 toolchain & signing decisions của chủ dự án)
- **Date:** 2026-12-20
- **Task:** M0 / T07

## Context
Mục tiêu phát hành ưu tiên **Windows x64** và **Android ARM64** trước (macOS/Linux sau khi có CI/build/QA thực tế). Không dùng Electron; ưu tiên dung lượng nhỏ, cập nhật an toàn có rollback và phân phối minh bạch đúng ma trận chứng nhận.

## Decision
1. **Desktop (Windows x64 ưu tiên):**
   - Shell: **Tauri 2 + React + TypeScript strict + Vite** dùng system Edge WebView2 (máy phát triển đã có WebView2 `159.0.4402.72`).
   - Native engine và Classic JVM chạy như child process tách biệt (crash game không làm sập launcher).
   - Cập nhật shell dùng **Tauri Updater với chữ ký Ed25519/minisign độc lập** bên cạnh Windows code signing. Không tự ghi đè binary đang chạy; hỗ trợ A/B rollback về bản hợp lệ không bị thu hồi.
2. **Android (ARM64 ưu tiên):**
   - Shell: **Kotlin + Jetpack Compose** gọi Rust core qua JNI có version handshake; engine chạy trên Host Activity tách biệt lifecycle surface (`ANativeWindow`).
   - Cập nhật APK qua cơ chế cài đặt/chữ ký package của hệ điều hành Android; **không** tải `.so`/`.dex` tùy ý từ xa để lách chữ ký.
   - Ràng buộc phát hiện từ M0:
     - `MojoLauncher` yêu cầu `compileSdk = 36`, `targetSdk = 36`, `minSdk = 21`, `ndkVersion = 29.0.14206865`.
     - `Rayan-XOO/horizon` yêu cầu `minSdk = 26` (Android 8.0+), `arm64-v8a`, `ndk;27.2.12479018` (đóng gói `aapt2` + `zipalign` + `apksigner`, không Gradle).
3. **Kênh phát hành & cổng chất lượng:**
   - Kênh: `internal` → `closed-beta` → `public-beta` → `stable`.
   - Mọi bản tải trên website/launcher chỉ được gắn nhãn `Stable` cho đúng bộ `(platform, engine, targetVersion, scope)` đã có record `PASS` và chữ ký chứng nhận.
   - Root signing key giữ offline dưới quyền chủ dự án, không lưu trong repo hay CI PR từ fork không tin cậy.

## Consequences
- Windows CI/máy dev cần MSVC C++ Build Tools + Windows SDK (hiện máy dev đang thiếu `link.exe` và Windows Kits) và toolchain Rust `1.99.1` khớp `engines/horizon/tools/ci/rust-version`.
- Android build cần thống nhất/cài song song NDK 27/29 hoặc chuyển Horizon Android sang NDK 29 sau khi test thực tế trên thiết bị thật.
