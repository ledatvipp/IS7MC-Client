# ADR-0004: License Compliance & Source Import Policy

- **Status:** Accepted
- **Date:** 2026-12-20
- **Task:** M0 / T01 (`AUD-01`)

## Context
Hệ sinh thái Minecraft Rust client có nhiều fork đổi license sang PolyForm Shield, GPL-3.0 hoặc AGPL-3.0. Nhầm lẫn mã nguồn hoặc asset độc quyền sẽ chặn khả năng phân phối hợp pháp LD Client / IS7MC Client.

## Decision
1. **Nguồn được phép pin và sử dụng theo nghĩa vụ LGPL-3.0:**
   - `horizon-rust/horizon` @ `c2fa48c53ba54f2202b08cdba0fbcaf7ced29711` (`LGPL-3.0-only`, đã xác minh `THIRD_PARTY_NOTICES.md` không còn code Iris/OpenJDK vi phạm).
   - `MojoLauncher/MojoLauncher` @ `39baabb80d1c57ef0a45caec62a09c1292e0da16` (`LGPL-3.0-only`, kèm notice cho `bytehook`, `gl4es`, `mesa`, `mojoexec`, `pffft`).
2. **Nguồn chỉ tham khảo cục bộ (chưa import vào repo chính):**
   - `Rayan-XOO/horizon` @ `e60c121b26f8896b6f87fb02e0b5716ce8b05881` (`LGPL-3.0-only`, gitignored tại `third_party/audit-refs/rayan-xoo-horizon`).
   - `starling-client/starling` **CHỈ commit lịch sử `97dd36553a67cbd7af3038603464f7725b9efaa0`** (`MIT`, gitignored tại `third_party/audit-refs/starling-mit-97dd3655`). Bất kỳ file nào nếu mượn về sau phải ghi provenance từng file và giữ copyright notice.
3. **Nguồn BỊ TỪ CHỐI import mã nguồn (ghi rõ trong `upstream-pins.json`):**
   - `sunrise-org/sunrise` @ `206002f75491e35945f17d62335632c81f4a8c73` (`PolyForm Shield 1.0.0 + Sunrise Additional Terms 1.0`).
   - `starling-client/starling` HEAD @ `1541394ca139a7309c1532af067bee869622fb90` (`PolyForm Shield 1.0.0 + Starling Additional Terms 1.0`).
   - `PommeMC/Client` @ `ad29e65dcc772c26818d6f6d486ab60872cc2157` (`GPL-3.0`).
   - `torch-client/torch-client` @ `2f28edddf2eb6004503f74cc3bdfa4295744140c` (`AGPL-3.0`).
4. **Quy tắc tài sản độc quyền Mojang:**
   - Tuyệt đối không commit hoặc rehost Minecraft client jar, textures, sounds, fonts, hay Bedrock button textures từ Mojang. Mọi tài nguyên game phải đến từ bản game hợp pháp của người chơi thông qua quy trình chính thức.

## Consequences
- Khi phát hành nhị phân công khai có chứa mã nguồn LGPL-3.0 (đặc biệt bản sửa đổi Horizon hoặc MojoLauncher), dự án phải duy trì liên kết cung cấp source code tương ứng, `third_party/NOTICES.md`, SBOM và hướng dẫn relinking.
- Launcher shell viết mới (`apps/`, `crates/`) giữ tách biệt với engine qua ranh giới process/JNI sạch để không trộn lẫn license.
