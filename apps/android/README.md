# IS7MC Launcher — Android ARM64 Shell (`apps/android`)

Khung ứng dụng **Kotlin + Jetpack Compose + Rust JNI** cho nền tảng ưu tiên `arm64-v8a` (minSdk `26`, targetSdk `36`), dùng chung domain Rust từ `crates/android-jni` → `crates/launcher-core`.

## Kiến trúc
- `crates/android-jni`: thư viện `cdylib` (`libandroid_jni.so`) cung cấp C-ABI an toàn (`is7mc_core_schema_version`, `is7mc_core_dispatch_json`, `is7mc_core_free_string`), giới hạn payload `256 KiB`, không panic qua FFI, runtime Tokio 2 luồng gọn nhẹ (`is7mc-android-core`).
- `app/src/main/cpp/is7mc_jni_bridge.c` + `CMakeLists.txt`: cầu nối NDK C bọc `libandroid_jni.so`, luôn giải phóng UTF-8 chars và kiểm tra `NULL` để tránh rò rỉ bộ nhớ.
- `core/LauncherModels.kt` & `core/LauncherRepository.kt`: dữ liệu bất biến khớp `docs/CONTRACTS.md`, toàn bộ I/O chạy trên `Dispatchers.IO`. Tự động dùng Rust Core khi đã đóng gói `.so`, fallback lưu nguyên tử vào `filesDir/android-shell-state.json`.
- `ui/LauncherViewModel.kt`: `AndroidViewModel` + `StateFlow`, structured coroutines trong `viewModelScope`, không giữ tham chiếu `Activity`.
- `ui/components/`: `HomeScreen` (3 nút chính chuẩn `>= 48dp`), `VersionSheet` (IS7 Horizon / Classic + 4 preset PvP), `AccountSheet` (Microsoft OAuth tách biệt Offline), `SettingsSheet` (Chung / Cảm ứng / Hệ thống).
- `engine/EngineHostActivity.kt`: host `SurfaceView` riêng biệt cho M2 (Horizon Vulkan) và M3 (Classic Android JVM), gỡ `SurfaceHolder.Callback` đầy đủ trong `onDestroy`.

## Build `libandroid_jni.so` (cần Android NDK + `cargo-ndk`)
```bash
rustup target add aarch64-linux-android
cargo install cargo-ndk
cargo ndk -t arm64-v8a -o apps/android/app/src/main/jniLibs build --release -p android-jni
```

## Build APK (cần Android SDK 36 + JDK 17)
```bash
cd apps/android
gradle assembleDebug
```

## Trạng thái kiểm chứng hiện tại
- `crates/android-jni`: unit test Rust chạy & PASS trên Windows workspace (kiểm chứng `handshake → init → get_snapshot → list_versions → create_offline_profile → select_account → save_profile → set_language → cache_preview → shutdown` và null/UTF-8/size guards).
- Gradle APK build & thiết bị ARM64 thật: **`BLOCKED / NOT_RUN`** (môi trường hiện tại chưa cài Android SDK/NDK/Gradle).
- Engine launch: báo cáo trung thực `M2_HORIZON_ANDROID_PENDING` / `M3_CLASSIC_ANDROID_JVM_PENDING`, không giả lập trạng thái chạy thành công.
