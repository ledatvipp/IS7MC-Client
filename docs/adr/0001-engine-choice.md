# ADR-0001: Engine Choice (Native Horizon + Classic Official Java + Android Runtime)

- **Status:** Proposed (Desktop Native: chờ MSVC Build Tools để build T02; Android Native & Android Classic: Blocked chờ SDK/NDK và thiết bị ARM64 vật lý)
- **Date:** 2026-12-20
- **Task:** M0 / T01, T04, T05, T07

## Context
IS7MC Client hướng tới một launcher nhẹ, đáng tin cậy trên Windows x64 và Android ARM64 với hai engine chạy song song trên cùng một giao diện tối giản (3 nút home):
1. **Native:** engine viết bằng Rust, nhẹ/nhanh, không chạy Java mod `.jar`.
2. **Classic:** chạy Minecraft: Java Edition chính thức đúng phiên bản (Vanilla hoặc profile Fabric tối ưu được kiểm duyệt).

Không yêu cầu thay đổi máy chủ IS7MC (Velocity + Paper/Purpur 1.21.11).

## Decision
1. **Native Engine (Desktop + tương lai Android):** Chọn **`horizon-rust/horizon`** (LGPL-3.0) làm upstream pin chính tại commit `c2fa48c53ba54f2202b08cdba0fbcaf7ced29711`.
   - `engines/horizon` được gắn làm Git submodule pinned SHA (không track `main` HEAD).
   - Loại bỏ `horizon-extras` trên bản release IS7MC (`--no-default-features --features audio,controllers` sau khi kiểm chứng build) và tắt hoàn toàn `horizon-ctl` / control socket trong production.
2. **Classic Engine (Desktop):** Dùng trực tiếp tiến trình Minecraft Java chính thức theo metadata `version_manifest_v2.json` của Mojang (launcher giải quyết runtime Java 21 / Java 25, natives, libraries, argv mảng an toàn — không bundle file game độc quyền).
3. **Classic Android Runtime Candidate:** Pin **`MojoLauncher/MojoLauncher`** (`v3_openjdk` @ `39baabb80d1c57ef0a45caec62a09c1292e0da16`, LGPL-3.0) tại `engines/classic-android` để đánh giá PoC T05/T40. Không gắn nhãn Stable trước khi kiểm thử trên thiết bị thật (Adreno/Mali).
4. **Android Native Port:** CHƯA đưa vào `engines/` ở M0. Lưu hai nguồn tham chiếu cục bộ đã cách ly (`third_party/audit-refs/`, gitignored):
   - **`Rayan-XOO/horizon`** (`android-port` @ `e60c121b26f8896b6f87fb02e0b5716ce8b05881`, LGPL-3.0): kiến trúc `NativeActivity` + `crates/horizon-android` + wgpu (Vulkan/GLES3 fallback) + cpal AAudio (API 26, arm64-v8a). Upstream tự ghi rõ: *"compiles, links and packages; not yet run on a device"*.
   - **`starling-client/starling` historical MIT snapshot** (`97dd36553a67cbd7af3038603464f7725b9efaa0`): chỉ tham khảo ý tưởng UX/touch/input ở commit MIT trước khi đổi license.

## Alternatives Considered
- **`sunrise-org/sunrise` (`206002f7`):** Từ chối vì PolyForm Shield 1.0.0 + điều khoản Noncompete.
- **`starling-client/starling` HEAD (`1541394c`):** Từ chối vì đã relicense sang PolyForm Shield 1.0.0 sau `97dd3655`.
- **`PommeMC/Client` (`ad29e65d`, GPL-3.0) & `torch-client/torch-client` (`2f28eddd`, AGPL-3.0):** Từ chối import mã nguồn do copyleft mạnh; chỉ tham khảo kiến trúc.
- **Tự viết engine Minecraft Rust mới từ đầu:** Không khả thi về chi phí/thời gian so với fork LGPL-3.0 đã có protocol adapter 1.20.2–26.4.1.

## Consequences
- Phải tuân thủ đầy đủ nghĩa vụ LGPL-3.0 của `horizon` và `MojoLauncher` (xem ADR-0004 và `third_party/NOTICES.md`).
- Rủi ro lớn nhất hiện tại: `Rayan-XOO/horizon` chưa được chạy thực tế trên thiết bị thật, và resource pin trong `ANDROID.md` của nó ghi `26.3` trong khi upstream `horizon` đã ở `26.4.1`.

## Staged Exit Criteria
- **Desktop Native:** Cài MSVC Build Tools + Rust `1.99.1`, build thành công `horizon-prepare` và `horizon-client` (T02), vượt qua kiểm thử join local Vanilla + IS7MC staging `1.21.11` (T03).
- **Android Native & Classic:** Có Android SDK/NDK (`ndk;27.2.12479018` cho Rayan-XOO, `ndk;29.0.14206865` cho MojoLauncher) + thiết bị ARM64 vật lý (Adreno/Mali) để chạy smoke & soak test T04/T05.
