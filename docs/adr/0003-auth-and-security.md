# ADR-0003: Authentication, Security Boundaries & Release Hardening

- **Status:** Proposed (thiết kế đã khóa cho M1; thực thi staging `SEC-08`/`SEC-09` đang `BLOCKED`)
- **Date:** 2026-12-20
- **Task:** M0 / T01, T06, T07

## Context
Launcher xử lý thông tin tài khoản người chơi, tải artifact thực thi, và chạy engine game cục bộ. Đồng thời audit `engines/horizon` tại commit `c2fa48c5` phát hiện:
- `horizon-client` có sẵn **`src/control.rs`** (control socket lắng nghe Unix socket chmod 0600 hoặc TCP localhost + token cho `horizon-ctl`).
- `horizon-game` có feature `horizon-extras` mặc định bật (chứa cosmetics, Discord RPC hooks, Play with Friends, official server list của Horizon).
- `docs/security.md` của Horizon cảnh báo chiến dịch giả mạo domain (`horizonlauncher.net`, malware `oxcollector`) vào tháng 11/2026 — nhấn mạnh yêu cầu xác minh chữ ký số bắt buộc.

## Decision
1. **Tách biệt tài khoản Microsoft và Offline:**
   - Microsoft OAuth dùng registered public-client flow (PKCE/Device Code), lưu token trong OS keychain / Android Keystore. Không nhúng form mật khẩu, không hardcode client secret, không đưa token vào UI JSON hay logs.
   - Offline profile: tên hợp lệ ASCII 3–16 ký tự `[A-Za-z0-9_]`, tạo `local_profile_id` ổn định riêng, chỉ sinh offline UUID khi handshake offline-mode yêu cầu. Không giả danh premium UUID/token. UI chỉ hiện ô nhập tên Offline khi chọn chế độ Offline.
   - Lỗi OAuth KHÔNG bao giờ tự fallback sang Offline.
   - Chế độ `offline-mode` trên mạng công cộng bắt buộc bảo vệ phía server (Velocity modern forwarding, firewall private backend, Auth plugin/session binding, 2FA staff, rate limit). Client brand không bao giờ là bằng chứng xác thực hay miễn trừ GrimAC.
2. **Đóng bề mặt debug/control của Horizon trong release:**
   - Bản production IS7MC Client KHÔNG kích hoạt `--control-socket` / `$HORIZON_CONTROL`, không đóng gói `horizon-ctl` hoặc `horizon-mcp`.
   - Kiểm chứng bản build sạch không chứa `horizon-extras` nếu chủ dự án muốn tách hoàn toàn thương hiệu/telemetry/official-server list của Horizon (`--no-default-features --features audio,controllers`).
3. **Manifest & Supply-chain:**
   - Manifest ký rời bằng **Ed25519** trên exact bounded UTF-8 bytes trước khi parse (theo `docs/CONTRACTS.md`). Kiểm tra sequence monotonic, expiry và danh sách thu hồi (`revoked_artifact_ids`).
   - Tauri 2 CSP strict, chỉ render local UI assets, không bật arbitrary shell execution.
   - Tất cả log/crash report đều redact token, IP, tên tài khoản, đường dẫn cá nhân và nội dung chat; telemetry/diagnostics chỉ thu khi người dùng opt-in.

## Consequences
- Cần chủ dự án đăng ký Microsoft Azure OAuth app (public client) trước khi hoàn thành T15.
- Cần staging environment được phép trước khi chạy `SEC-08` (1.21.4) và `SEC-09` (offline collision/proxy bypass).
