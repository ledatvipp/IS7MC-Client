# IS7MC Client (LD Client) — M0 Audit & PoC Report

- **Ngày báo cáo:** 2026-12-20
- **Phạm vi thực hiện:** Chỉ **M0 (`T00`–`T07`)** theo `AGENTS.md`, `plan.md` và `CODEX_PROMPT.md`. Chưa triển khai M1 (`apps/`, `crates/`).
- **Trạng thái tổng thể M0 Gate:** **CHƯA ĐẠT (PARTIAL / BLOCKED)** — Các phần audit nguồn, tải source chuẩn đã pin SHA, thu thập catalog chính thức, kiểm tra bảo mật `1.21.4`, lập bộ 5 ADR & notices đã hoàn tất (`PASS`). Các bước build/chạy thực tế (`T02`–`T05`) đang `BLOCKED` do thiếu toolchain/SDK/thiết bị thật/staging.

## 1. Bảng trạng thái task M0 (`T00`–`T07`)

| Task | Tên | Trạng thái | Kết quả tóm tắt & Bằng chứng |
|---|---|---|---|
| `T00` | Inspect repo & environment | **PASS** | Đã khởi tạo Git `main`, tạo `.gitignore`, commit gói tài liệu gốc (`4729212`), ghi log môi trường không chứa secrets: [t00-env.log](runs/m0-20261220/logs/t00-env.log). |
| `T01` | Audit Horizon & port candidates | **PASS** (`AUD-01`) | Đã tải & pin SHA `horizon` và `MojoLauncher` dạng Git submodule; cách ly audit refs `Rayan-XOO/horizon` và `starling@97dd3655` (MIT); ghi rõ 4 repo bị từ chối trong [upstream-pins.json](../../upstream-pins.json) và [NOTICES.md](../../third_party/NOTICES.md). |
| `T02` | Build upstream desktop unchanged | **BLOCKED** (`AUD-02`) | Đã thử cả MSVC (`cargo check --locked -p horizon-prepare` → thiếu `link.exe`, exit `101`) và GNU (`cargo +1.100.0-x86_64-pc-windows-gnu build --locked --profile fast -p horizon-prepare` → thiếu `dlltool.exe`, exit `101`). Logs: [t02-msvc-check.log](runs/m0-20261220/logs/t02-msvc-check.log), [t02-gnu-build.log](runs/m0-20261220/logs/t02-gnu-build.log). |
| `T03` | Native desktop protocol PoC | **BLOCKED** | Chưa có binary từ `T02`, chưa có bản game hợp pháp `26.4.1` cho `horizon-prepare`, và chưa có local Vanilla / IS7MC staging `1.21.11` được ủy quyền. |
| `T04` | Android native surface/input PoC | **BLOCKED** (`AUD-03`) | Đã audit mã nguồn `Rayan-XOO/horizon` (`NativeActivity`, `crates/horizon-android`, wgpu Vulkan/GLES3, cpal AAudio, API 26, `ndk;27.2.12479018`). Thiếu Android SDK/NDK, `adb`, thiết bị ARM64 thật. |
| `T05` | Classic Android runtime comparison | **BLOCKED** (`AUD-04`) | Đã audit `MojoLauncher` (`v3_openjdk`, LGPL-3.0, `compileSdk=36`, `minSdk=21`, `ndkVersion=29.0.14206865`). Thiếu Android SDK/NDK và thiết bị thật để chứng minh Java 21/25 & GL/Vulkan driver. |
| `T06` | Official release catalog & security research | **PASS** (`CAT-01`; `SEC-08` staging **BLOCKED**) | Thu thập đủ **15 bản release chính thức** `1.21.4` → `26.4.1` kèm Java major (21/25), asset index, SHA-1 version JSON và đối chiếu trực tiếp `adapter.rs` của Horizon: [official-releases-catalog.json](runs/m0-20261220/official-releases-catalog.json). Xác minh lại ViaVersion `5.12.3` & `5.13.2`. |
| `T07` | ADRs, pins, notices & M0 handoff | **PASS** (đề xuất, chờ chủ dự án duyệt gate) | Hoàn tất 5 ADR ([0001](../adr/0001-engine-choice.md)–[0005](../adr/0005-distribution.md)), [upstream-pins.json](../../upstream-pins.json), [NOTICES.md](../../third_party/NOTICES.md) và [run report](runs/m0-20261220/report.md). |

## 2. Nguồn mã nguồn đã tải & pin chính xác

| Thành phần | Đường dẫn local | Branch / SHA đã xác minh | License | Theo dõi Git |
|---|---|---|---|---|
| **Horizon (Native engine)** | `engines/horizon` | `main` @ `c2fa48c53ba54f2202b08cdba0fbcaf7ced29711` | `LGPL-3.0-only` | Submodule |
| **MojoLauncher (Classic Android)** | `engines/classic-android` | `v3_openjdk` @ `39baabb80d1c57ef0a45caec62a09c1292e0da16` | `LGPL-3.0-only` | Submodule |
| **Rayan-XOO/horizon (Ref)** | `third_party/audit-refs/rayan-xoo-horizon` | `android-port` @ `e60c121b26f8896b6f87fb02e0b5716ce8b05881` | `LGPL-3.0-only` | Gitignored |
| **Starling MIT snapshot (Ref)** | `third_party/audit-refs/starling-mit-97dd3655` | detached @ `97dd36553a67cbd7af3038603464f7725b9efaa0` | `MIT` | Gitignored |

**Từ chối import (không clone):** `sunrise-org/sunrise` (PolyForm Shield), `starling-client/starling` HEAD (PolyForm Shield), `PommeMC/Client` (GPL-3.0), `torch-client/torch-client` (AGPL-3.0).

## 3. Phát hiện kỹ thuật quan trọng từ mã nguồn thực tế
1. **Horizon resource pin hiện tại là `26.4.1` (protocol `779`, dataVersion `5141`, resourcePackFormat `(104, 0)`, Java `25`)** — xác minh từ `engines/horizon/crates/horizon-core/src/version.rs`.
2. **Horizon protocol adapter bao phủ toàn bộ dải `1.20.2 (764)` → `26.4.1 (779)`**, bao gồm `1.21.4 (769)`, `1.21.5 (770)`, `1.21.6 (771)`, `1.21.7/8 (772)`, `1.21.9/10 (773)`, `1.21.11 (774)`, `26.1/26.1.1/26.1.2 (775)`, `26.2 (776)`, `26.3 (777)`, `26.4 (778)`, `26.4.1 (779)`.
3. **Chuyển đổi Java Major ở `26.1`:** Nhánh `1.21.4–1.21.11` yêu cầu **Java 21**, nhánh `26.1–26.4.1` yêu cầu **Java 25**. Launcher Classic tuyệt đối không hardcode JDK major.
4. **Cảnh báo `horizon-extras` & Control Socket:**
   - `horizon-client/src/control.rs` tồn tại control socket (Unix socket 0600 hoặc localhost TCP + token cho `horizon-ctl`). Bản release IS7MC phải tắt hoàn toàn, không đóng gói `horizon-ctl`/`horizon-mcp`.
   - `horizon-game` bật mặc định `horizon-extras` (cosmetics, Play with Friends, official server list, Discord RPC hook); cần kiểm chứng build sạch với `--no-default-features --features audio,controllers`.
5. **Cổng bảo mật `1.21.4`:** ViaVersion `5.12.3` (2026-11-24) bổ sung `ignore-1_20_5-1_21_4-click-items` nhưng vẫn khuyến cáo chặn client dải `1.20.5–1.21.4`. ViaVersion mới nhất là `5.13.2` (2026-12-16, hỗ trợ `26.4.1`). Giữ `1.21.4` online IS7MC ở trạng thái **`SECURITY_BLOCKED`** đến khi hoàn tất `SEC-08`.
6. **Phát hiện độ lệch Android NDK:** `Rayan-XOO/horizon` dùng `ndk;27.2.12479018` (`minSdk=26`, không Gradle, resource pin `26.3`, chưa test thiết bị thật) còn `MojoLauncher` dùng `ndk;29.0.14206865` (`minSdk=21`, `compileSdk=36`).
7. **Baseline hiệu năng:** `NOT_RUN` (chưa có build chạy thực tế và chưa có thiết bị Android vật lý — không có số đo giả).

## 4. Đầu vào còn thiếu & hành động tiếp theo
1. **Cài MSVC Build Tools + Windows SDK trên máy dev** (để mở khóa `T02`, Tauri 2 desktop build):
   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
   Đồng thời cân nhắc cài Rust `1.99.1` (`rustup toolchain install 1.99.1`) để khớp CI của `engines/horizon`.
2. **Cung cấp môi trường test an toàn cho `T03` & `SEC-08`:** Bản cài Minecraft Java `26.4.1` hợp pháp (để chạy `horizon-prepare`) + server local Vanilla hoặc URL/quyền truy cập IS7MC staging `1.21.11` (không dùng production).
3. **Cài Android SDK/NDK + thiết bị ARM64 thật cho `T04`/`T05`:** SDK platform 35/36, NDK 27 & 29, `platform-tools` (`adb`), và điện thoại Android ARM64 thật (Adreno/Mali).
4. **Quyết định của chủ dự án cần chốt trước khi sang M1:**
   - Phê duyệt có giữ M0 ở trạng thái hiện tại để xử lý xong `T02`–`T05`, **hay** chấp nhận rủi ro rõ ràng để mở khóa song song các task M1 Desktop độc lập (`T10`–`T15`, UI skeleton) trong khi chờ Android SDK/thiết bị thật.
   - Thông tin đăng ký Microsoft OAuth App (public client ID) cho `T15`.
   - Cấu hình Git remote để push repository lên GitHub/GitLab.
   - Chính sách offline-mode / Auth plugin trên staging IS7MC cho `SEC-09`.
