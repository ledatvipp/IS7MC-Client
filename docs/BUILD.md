# Hướng dẫn Build & Chạy LD Client (IS7MC Client) trên ổ `D:\`

Toàn bộ cache, Cargo target/home, pnpm store, temp files và portable toolchain được định tuyến sang **`D:\LD Client\.build-cache\`** để **không tiêu hao dung lượng ổ `C:\`**.

## 1. Khởi tạo môi trường PowerShell (Bắt buộc trước mỗi phiên)

```powershell
. "D:\LD Client\scripts\env-d-drive.ps1"
```

Script này tự động cấu hình:
- `CARGO_TARGET_DIR` → `D:\ldc-target` (không dấu cách để `windres.exe` của MinGW biên dịch Tauri 2 thành công)
- `CARGO_HOME` → `D:\LD Client\.build-cache\cargo-home`
- `PNPM_STORE_DIR` → `D:\LD Client\.build-cache\pnpm-store`
- `npm_config_cache` → `D:\LD Client\.build-cache\npm-cache`
- `LD_CLIENT_DATA_DIR` → `D:\LD Client\.build-cache\app-data`
- `TEMP` / `TMP` → `D:\LD Client\.build-cache\tmp`
- `PATH` thêm `D:\mingw64\bin` (portable WinLibs GCC `msvcrt` x86_64, đặt không dấu cách để `ld.exe` không bị lỗi tách đường dẫn) và `%USERPROFILE%\.cargo\bin`.

## 2. Chạy kiểm thử toàn bộ Rust workspace

```powershell
cargo +1.100.0-x86_64-pc-windows-gnu test --workspace
```

## 3. Kiểm tra & Build Desktop Frontend (React + TypeScript + Vite)

```powershell
cd "D:\LD Client\apps\desktop"
pnpm install --store-dir "D:\LD Client\.build-cache\pnpm-store"
pnpm typecheck
pnpm test
pnpm build
```

## 4. Build Desktop Tauri 2 Binary (`.exe`)

Feature `custom-protocol` đã được bật mặc định trong `apps/desktop/src-tauri/Cargo.toml` nên bản release **tự nhúng trực tiếp `apps/desktop/dist/`** vào `.exe` (không phụ thuộc `localhost:1420`).

```powershell
# 1) Build frontend trước để nhúng dist/
cd "D:\LD Client\apps\desktop"
pnpm build

# 2) Build release desktop executable
cd "D:\LD Client"
cargo +1.100.0-x86_64-pc-windows-gnu build --release -p ld-client-desktop
```

File đầu ra: `D:\ldc-target\release\ld-client-desktop.exe`.

Để chạy nhanh (hoặc double-click trực tiếp file `.exe`):
```powershell
& "D:\LD Client\Start-IS7MC-Client.ps1"
```

*Thay đổi ảnh nền hero:* thay thế file `apps/desktop/src/assets/hero-bg.jpg` bằng ảnh sảnh IS7MC chính thức của chủ dự án rồi build lại frontend + desktop binary.

## 5. Cấu hình Microsoft OAuth (tùy chọn cho tài khoản bản quyền)

Khi chủ dự án đăng ký xong Azure Public Client App:
```powershell
$env:IS7MC_MS_CLIENT_ID = "<your-azure-public-client-id>"
```
Không bao giờ commit `client_id` thật hoặc secret vào Git.

## 6. Android Build (`apps/android` & `crates/android-jni`)

Cần cài Android SDK (`platforms;android-36`), NDK (`27.2.12479018` cho Horizon Native / `29.0.14206865` cho MojoLauncher), `cargo-ndk` và thiết bị ARM64 vật lý. Khi sẵn sàng:
```powershell
rustup target add aarch64-linux-android
cargo ndk -t arm64-v8a -o "apps/android/app/src/main/jniLibs" build --release -p android-jni
```
