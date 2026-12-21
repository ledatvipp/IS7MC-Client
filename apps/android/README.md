# IS7MC Launcher — Android ARM64 Client (`apps/android`)

Dự án **Kotlin + Jetpack Compose + Rust JNI** cho nền tảng ưu tiên `arm64-v8a` (`minSdk 26`, `targetSdk 36`), dùng chung Rust Core từ `crates/android-jni` → `crates/launcher-core`.

## Cấu trúc module
- **`crates/android-jni/`**: C-ABI `cdylib` (`libandroid_jni.so`) chạy Tokio 2 luồng (`is7mc-android-core`), định tuyến đầy đủ JSON RPC:
  - `handshake`, `init`, `get_snapshot`, `list_versions`
  - `create_offline_profile`, `select_account`, `remove_account`
  - `save_profile`, `set_language`, `get_server_status`
  - `cache_preview`, `cache_cleanup`, `shutdown`
  - **`probe_capabilities`**, **`set_pvp_suite`**, **`save_touch_layout`**, **`get_touch_layout`**, **`export_redacted_diagnostics`**
- **`app/src/main/cpp/`**: cầu nối NDK C (`is7mc_jni_bridge.c` + `CMakeLists.txt`), tự kiểm tra `NULL` và giải phóng `ReleaseStringUTFChars`.
- **`app/src/main/java/net/is7mc/ldclient/platform/`**: 10 module dịch vụ nền tảng viết mới 100% clean-room:
  1. `ImmersiveController.kt` — sticky immersive fullscreen + display cutout `shortEdges`.
  2. `MouseCaptureController.kt` — bắt chuột tương đối API 26+ (tự nhả khi pause/menu).
  3. `GamepadInputMapper.kt` — ánh xạ USB/Bluetooth gamepad + radial deadzone `0.15f` + nhận diện thiết bị ngoại vi.
  4. `ImeTextMirror.kt` — cầu nối bàn phím ảo (hỗ trợ Gboard & Telex/VNI) trên `SurfaceView`.
  5. `SecureTokenStore.kt` — Android Keystore (`EncryptedSharedPreferences` AES-256-GCM).
  6. `SafeLinks.kt` — allowlist HTTPS + Chrome Custom Tabs.
  7. `GameFileManager.kt` — nhập Resource Pack `.zip` qua SAF (kiểm tra chống ZIP traversal / zip bomb) & lưu ảnh `MediaStore`.
  8. `CrashReporter.kt` — lưu báo cáo crash đã redact + chia sẻ qua `FileProvider`.
  9. `DeviceProbe.kt` — đọc ABI, RAM thật, phiên bản Vulkan/GLES & thermal headroom.
  10. `service/SessionForegroundService.kt` — foreground service (`dataSync`) giữ phiên OAuth/tải file ổn định.
- **`app/src/main/java/net/is7mc/ldclient/engine/`**:
  - `TouchControlModels.kt` — 12 nút PvP + 3 preset (`PvP Mặc Định`, `4 Ngón Claw`, `Tay Trái`) + JSON clamping.
  - `TouchControlOverlay.kt` — overlay cảm ứng đa chạm + trình **chỉnh sửa HUD kéo thả toàn màn hình**.
  - `EngineHostActivity.kt` — host `SurfaceView` + `ComposeView` cô lập, hỗ trợ mở thẳng chế độ chỉnh sửa HUD (`EXTRA_EDIT_HUD_ONLY`).
- **`app/src/main/java/net/is7mc/ldclient/ui/`**: `LauncherViewModel`, `HomeScreen`, `VersionSheet`, `AccountSheet`, `SettingsSheet` chuẩn 48dp+ và bảng màu IS7MC Obsidian / Gold / Orange / Cyan.
- **`app/src/test/java/net/is7mc/ldclient/AndroidCoreContractTest.kt`**: bộ JVM unit test kiểm tra validate tên Offline, PvP preset, Touch layout clamping, Gamepad deadzone, SafeLinks, ZIP guard và CrashReporter redaction.

## Mở & chạy bằng Android Studio
1. Cài **Android Studio** + Android SDK Platform `36`, Build-Tools, và NDK `27.2.12479018`.
2. Mở thư mục `apps/android` trực tiếp trong Android Studio (đã có `gradle.properties`, `gradle/wrapper/gradle-wrapper.properties`, `res/` adaptive icon, themes, `FileProvider`).
3. (Tùy chọn) Cross-compile Rust Core cho ARM64 trước khi build APK:
   ```bash
   rustup target add aarch64-linux-android
   cargo install cargo-ndk
   cargo ndk -t arm64-v8a -o apps/android/app/src/main/jniLibs build --release -p android-jni
   ```
4. Bấm **Run** trên thiết bị/emulator ARM64. Có thể mở ngay **Cài đặt → Cảm ứng → Chỉnh sửa HUD cảm ứng (Toàn màn hình)** để kiểm thử kéo thả nút, chuột, tay cầm và bàn phím ảo mà không cần chờ binary Vulkan M2.

## Ghi chú nguồn tham khảo kiến trúc (Clean-room)
Thiết kế kiến trúc nền tảng tham khảo mô hình của cộng đồng Minecraft Android (`torch-client/torch-client` [AGPL-3.0], `starling-client/starling`, `Rayan-XOO/horizon`, và `MojoLauncher`). Toàn bộ mã Kotlin/C/Rust trong thư mục này đều được viết mới độc lập 100% cho IS7MC, **không sao chép mã nguồn** từ các dự án trên.

## Trạng thái kiểm chứng hiện tại
- `crates/android-jni`: đã chạy & **PASS** toàn bộ unit test Rust trên workspace Windows.
- Gradle build / APK / `AndroidCoreContractTest` (JVM): **`NOT_RUN / PENDING ANDROID STUDIO`** (chưa cài Android Studio/SDK/NDK theo kế hoạch test sau của chủ dự án).
- Engine launch: báo cáo trung thực `M2_HORIZON_ANDROID_PENDING` / `M3_CLASSIC_ANDROID_JVM_PENDING`.
