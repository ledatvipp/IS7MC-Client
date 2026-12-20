# IS7MC Client & Launcher — Implementation Master Plan v2.0
**Ngày:** 20/12/2026 | **Chủ dự án:** IS7MC Network | **Trạng thái:** specification để AI triển khai; chưa có bản build/certification.

## Cách sử dụng tài liệu

Đọc toàn bộ plan, `AGENTS.md`, `docs/CONTRACTS.md` và `docs/TEST_MATRIX.md` trước khi mở PR. Mục 0–11 giữ các yêu cầu sản phẩm v1; mục 12–19 khóa thiết kế triển khai v2, được ưu tiên khi có xung đột. Bắt đầu bằng `CODEX_PROMPT.md` và chỉ làm M0 trước. Không tự đánh dấu PASS, không khai báo bản hỗ trợ nếu chưa có evidence.

## 0. Quyết định sản phẩm

Một sản phẩm, hai engine, một giao diện. Phục vụ người chơi IS7MC trên PC và Android; ưu tiên vào game nhanh, tương thích, ít lỗi, nhẹ và dễ bảo trì. Không yêu cầu đổi server từ Paper/Purpur sang Rust.

- Native: fork Horizon làm engine Rust, dự kiến tận dụng các port Android có giấy phép phù hợp; không chạy Java mod jar. Chỉ phát hành version/protocol đã qua test.
- Classic: launcher chạy Minecraft Java chính thức với profile Vanilla/Fabric + bộ mod tối ưu được kiểm duyệt (Sodium, Lithium, FerriteCore, ImmediatelyFast nếu tương thích). Người chơi có thể dùng profile Vanilla để chẩn đoán. Không gói hoặc phân phối client jar/asset độc quyền của Mojang; người chơi chuẩn bị file từ nguồn chính thức được phép.
- Desktop: Windows x64 ưu tiên, macOS arm64/x64 và Linux x64; ARM64 khác đánh giá sau.
- Android: native arm64 ưu tiên, khảo sát x86_64 cho emulator; Classic qua runtime Android tương thích Minecraft Java (đánh giá MojoLauncher/Pojav lineage). Không hứa 32-bit hoặc iOS ở v1. Cả hai engine là mục tiêu Android; Classic Android không được gắn Stable trước khi runtime/driver/mods/test chứng minh đủ.
- Hỗ trợ dải release chính thức từ **1.21.4 trở đi**, gồm patch versions hiện có; không bao gồm snapshots/pre-release theo mặc định. Phiên bản tương lai thêm qua manifest có kiểm thử, không tự quảng cáo hỗ trợ.
- Microsoft account và Offline account tách biệt. Offline/local mode cho chơi không cần kết nối xác thực mỗi lần trên bản game có quyền sử dụng, singleplayer/LAN và server offline-mode cho phép; không giả danh Microsoft, không bypass sở hữu game, không cấp quyền chơi online-mode trái phép.
- Launcher miễn phí; không ads, không module cheat, không inject, không yêu cầu tắt bảo vệ hệ điều hành. Native không thay đổi kết quả combat hoặc packet bất thường để lách anti-cheat.
- Địa chỉ mặc định: play.is7mc.net. Trang chủ: https://www.is7mc.net/. Máy chủ mặc định Java qua Velocity; Android Native/Classic là Java client, không phải Bedrock/Geyser client.
- Định nghĩa "đầy đủ": Classic có game đúng version; Native phải hỗ trợ kết nối protocol, resource pack và trải nghiệm IS7MC tương đương theo test matrix; không đánh đồng native protocol translation với chạy nguyên bản engine của từng version.

## 1. UX/UI — một màn hình, ba nút

Phong cách tham chiếu trang IS7MC ngày lập plan: nền đen/charcoal, chữ tiêu đề condensed đậm, vàng-cam gradient, đường viền vàng tinh tế, khoảng trắng tốt, trạng thái xanh dịu. Thiết kế mới riêng để tránh biến launcher thành website thu nhỏ. Logo/mascot dùng asset gốc do IS7MC cung cấp. Background hình sảnh do IS7MC sở hữu hoặc asset được cấp phép; không đưa hình minh họa AI/layout demo vào bản ship nếu chưa duyệt.

### 1.1 Design tokens (đề xuất, căn chỉnh với web token/brand assets khi triển khai)
| Token | Giá trị |
|---|---|
| Background | #08090D |
| Surface | #12141A |
| Surface elevated | #1A1D24 |
| Brand | #FFC324 → #FF8800 |
| Border | #5C4524 (opacity thấp), neutral #282B34 |
| Text | #F7F7FA; secondary #A4A8B2 |
| Success | #34D399; warning #FBBF24; error #F87171 |
| Radius | 10–14px; 12px spacing base, 24px desktop outer margin |
| Typography | Condensed/display cho tiêu đề; sans dễ đọc cho nội dung; mono cho version/status |
| Animation | 120–180ms, respect reduced motion; không animated video mặc định |

### 1.2 Màn home
- Top bar: logo IS7MC CLIENT, nút avatar/tài khoản, minimize/maximize/close (desktop). Avatar là control phụ, không phải nút navigation lớn; ở màn nhỏ cũng có trong popup Cài đặt.
- Hero: ảnh thế giới game với gradient đen ở vùng text, tên sản phẩm, IP, trạng thái server thật (online/offline/không rõ); không bịa số online hoặc ping. Không auto carousel.
- Footer action group: **CHƠI NGAY** (primary orange), **Phiên bản** (secondary), **Cài đặt** (secondary compact). Chip text tóm tắt cấu hình: Native/Classic + target version + trạng thái cài đặt; đổi từ nút Phiên bản.
- Nếu chưa cấu hình: tự đề xuất Native khi đã được chứng nhận trên thiết bị, nếu không Classic; chọn protocol khuyến nghị 1.21.11 khớp backend IS7MC. Chỉ chọn Native nếu ma trận runtime/version/server pass.
- Đăng nhập và tải lần đầu nằm trong luồng Chơi; người chơi không phải đọc tài liệu kỹ thuật.
- Chơi ngay = join play.is7mc.net sau auth và cài đặt. Chơi singleplayer / kết nối IP khác đặt trong tùy chọn nâng cao, không làm loãng home.

### 1.3 Popup Phiên bản
- Segmented: Native | Classic. Giải thích 1 dòng mỗi engine: Native = nhẹ/nhanh; Classic = tương thích mod/game đúng phiên bản.
- Dropdown release (1.21.4, 1.21.5, ...); danh sách sinh từ manifest, các bản không hỗ trợ hiện lý do và cách dùng Classic, không giả vờ tương thích.
- Badge nhỏ theo trạng thái Installed / Ready / Beta / Unsupported. Chỉ hiển thị khi cần quyết định.
- Với Native: "Phiên bản kết nối" là target protocol, hiển thị engine build trong Nâng cao để tránh nhầm với full game version. Singleplayer theo resource/engine pin, không hạ world version.
- Nút Áp dụng; nút Đóng/Esc, focus trap, focus restoration. Lưu lựa chọn, không tải ngay nếu chưa nhấn Chơi hoặc không có xác nhận.
- Classic: tùy chọn Vanilla / Fabric tối ưu trong chi tiết, không đưa hết mod ra home.

### 1.4 Popup Cài đặt
Tab Cơ bản: đồ họa Tự động/Thấp/Cân bằng/Cao, giới hạn FPS, render distance, âm thanh, ngôn ngữ, bộ nhớ tự động, tài khoản.
Tab Nâng cao: GPU/backend, resolution scale, JVM args (Classic only, preset an toàn), quản lý instance/resource pack, launcher cache, nút sửa game, xem log, export diagnostics, reset, cài đặt touch Android. Mod manager ở tab này; không mở tab mới.
- Android: bottom sheet/fullscreen sheet khi nội dung dài; one-handed; 48dp touch target; safe area/insets, bàn phím không che form, back đóng popup trước khi thoát.
- Desktop: responsive từ 960×600 logical px, mặc định 1120×680; không horizontal scroll; keyboard navigation và scale 125/150/200%; contrast WCAG AA mục tiêu.

### 1.5 Popup Tài khoản
- Microsoft: OAuth chính thức (public-client flow/PKCE hoặc Device Code nếu được phép); không nhúng form mật khẩu; không hardcode secret; kiểm tra quyền sử dụng game theo flow hợp lệ, keychain/Keystore.
- Offline: tên người chơi hợp lệ, hiển thị rõ phạm vi **offline-mode/LAN/singleplayer**. Tạo local profile ID ổn định; game UUID theo quy ước protocol chỉ khi cần; không giả lập premium UUID / token. Không lấy tên premium làm quyền xác thực. Profile tách biệt với Microsoft.
- Offline account có thể chọn khi mất mạng đối với dữ liệu đã chuẩn bị hợp lệ; không tải hoặc chạy file game độc quyền trái phép. Khi tài nguyên chưa có, hướng dẫn người dùng nhập cài đặt hợp lệ hoặc tải qua quy trình chính thức.
- Nếu vào IS7MC offline-mode từ đường mạng công cộng: bắt buộc server-side account authentication (Auth plugin/identity service đã kiểm duyệt, rate limit, session binding, 2FA staff), không tin tên trong client là bằng chứng danh tính; không tự gửi password vào chat. Không cấp OP/VIP theo username do client tự khai. Cần kiểm tra/di trú namespace UUID player hiện tại trước khi mở rollout.
- Online-mode: chỉ account Microsoft hợp lệ; local identity không thể thay thế. Nếu mất Internet, chỉ các chế độ thực sự local khả dụng.
- Không tự động biến lỗi OAuth thành offline login; xin người dùng chọn lựa rõ ràng.

### 1.6 Playing / install states
Idle → Profile resolution → Auth/resource entitlement check nếu cần → Resolve manifest → Download/resume → Verify → Prepare → Ready → Launch → Connecting → In game.
Lỗi: popup câu ngắn + nút Thử lại / Sửa game / Đổi sang Classic; chi tiết log chỉ khi mở. Không tự chuyển engine silently (đặc biệt worlds); giữ thông tin lỗi và lựa chọn. Cancel hủy tệp tạm có thể resume, không xóa bản đang chạy. Giữ một cửa sổ launcher; có tùy chọn minimize khi chơi.

## 2. Version strategy và baseline

Nguồn chính thức ngày lập plan: Minecraft 26.4.1 được phát hành 17/12/2026. Horizon docs hiện có adapter nhận diện protocol 1.21.4 đến 26.3, nhưng các snapshot tài liệu khác nhau về resource pin (26.3/26.4); chọn commit cụ thể qua build/test mới xác định chính xác. Không ghi cứng latest = 26.3. Tải danh sách release từ manifest được phép, lưu hash và build pin.

| Nhóm version đích | Classic | Native |
|---|---|---|
| 1.21.4 | Exact official version, P0 | Adapter có upstream; P0 test bảo mật + parity |
| 1.21.5 | Exact | Adapter có upstream; test |
| 1.21.6 | Exact | Adapter có upstream; test |
| 1.21.7, 1.21.8 | Exact mỗi patch | Adapter cùng nhóm protocol, vẫn test mỗi patch |
| 1.21.9, 1.21.10 | Exact mỗi patch | Adapter có upstream; test |
| 1.21.11 | Exact, mặc định IS7MC | Ưu tiên số 1; test plugin/resource pack |
| 26.1.x | Exact từng release | Adapter có upstream; test |
| 26.2.x | Exact từng release | Kiểm tra từng patch/adapter |
| 26.3.x | Exact từng release | Xác nhận resource pin + adapter |
| 26.4, 26.4.1 và patch releases tiếp theo | Exact nếu runtime tương thích | Phải pin engine/adapter mới; chưa tự nhận Stable |
| Release tương lai | Manifest động, kiểm thử | Port/adapter và QA trước khi publish |

Tất cả cột là **mục tiêu**, không phải kết quả chứng nhận của bản IS7MC. Bản 1.21.4 có cảnh báo an toàn từ ViaVersion về nhóm protocol 1.20.5–1.21.4; test bản vá và biện pháp giảm thiểu trong staging, không mở production không kiểm soát nếu vẫn có lỗ hổng. Nếu bất kỳ bản release nào chưa an toàn, UI ghi Unsupported/Blocked có lý do; hỗ trợ đầy đủ chỉ được công bố khi mọi entry mục tiêu đạt tiêu chí.

- Native giữ game/renderer/world format tại pin upstream; protocol adapter map registry, item stack/components (nhất là 1.21.4 CMD), packet lifecycle, resource pack format negotiation, metadata/entity, attributes, text, chat, sounds, particles, chunk, recipes, inventory, physics, combat. Test against actual Vanilla server & IS7MC staging; không chỉ handshake.
- Classic tự lấy metadata: version JSON, assets index, runtime Java theo yêu cầu version (không hardcode JDK major), OS/arch natives/libraries, Fabric loader/modpack manifest hợp lệ. Mỗi profile exact version, không downgrade world. Fabric mod được khóa version/hash và tương thích runtime.
- Tích hợp ViaVersion/ViaBackwards tại tầng phù hợp của Velocity/Paper staging; tránh double-translation, log negotiated protocol (không tin client brand string làm security).
- Không phụ thuộc cập nhật game server lên 26.x trước khi client hoàn thiện. Backend 1.21.11 tiếp tục hoạt động qua proxy.

## 3. Architecture / repository

```text
is7mc-client/
  apps/
    desktop/             # Tauri + React + TypeScript UI
    android/             # Kotlin + Jetpack Compose hoặc UI native + Rust JNI
  crates/
    launcher-core/       # version resolution, downloads, instance, orchestration
    account-core/        # typed account model, OAuth/secure token broker
    manifest-core/       # signatures, release catalog, policy and checksums
    platform-bridge/     # Windows/macOS/Linux/Android abstractions
    native-adapter/      # start Rust engine, IPC scoped, capabilities
    classic-adapter/     # official Java runtime/profile LaunchSpec
    diagnostics/         # redacted logs, crash summary
  engines/
    horizon/             # pinned upstream fork with small patches
    classic-android/     # audited upstream integration if validated
  integrations/
    is7mc-api/           # status, news, version policy, pack manifest
    protocol-fixtures/   # references to legally obtained test inputs, no Mojang assets in Git
  tests/
    unit/ integration/ e2e/ protocol/ visual/ perf/ security/
  packaging/
    windows/ macos/ linux/ android/
  docs/
    ADRs/ licenses/ runbooks/ QA/
```

Shared Rust launcher core and profile state, desktop and Android UI shells with consistent design contract; don't duplicate game logic. Alternative UI framework may be chosen only after PoC; engine should not import launcher UI library.
- Pin upstream SHA, retain copyright and notices, record patches and source provenance file by file. Merge from upstream periodically into staging, then CI/parity/release gates; never ship tracking HEAD.
- Horizon upstream: prioritize LGPL-compatible stable commit audited for resources/version. Android community port: inspect Rayan-XOO and Starling's pre-license-change snapshot (MIT scope according to Starling LICENSE; verify exact commit/files, not the newest Sunrise-derived version). Do not simply merge code across GPL/AGPL/PolyForm forks or copy proprietary UI. Pomme/Torch architecture as reference; independently implement where license does not permit import. Review obligations (copyleft/source/relinking where applicable) prior to public binaries.
- Classic Android: compare MojoLauncher runtime architecture vs building Android bridge. Retain licensing and dependency notices, verify Java version/GL compatibility, touch/insets/native libs; don't bundle official game code.
- Use typed IPC command surface (no arbitrary shell execute, no remote code eval); local only authenticated session channel. Disable upstream agent/control socket and dev/admin debug APIs in production. Account credentials never cross untrusted UI/webview; short-lived session only via approved flow, scrub logs.
- Shared immutable cache of allowed assets/libraries by hash, per-engine per-version profiles and save directories. Do not share mutable saves/options across native/classic. Import/export only with backup and explicit compatibility check.

### Service architecture
Launcher → HTTPS config/status API (read-only, cache + timeout, fallback signed bundled manifest).
Launcher → official asset/runtime endpoints (licensed/authorized) and IS7MC signed release CDN (own binaries only).
Game → play.is7mc.net / existing Edge → Velocity → Paper/Purpur 1.21.11 modes. Geyser continues serving Bedrock separately.
Optional plugin IS7MC ClientBridge over namespaced plugin messages for supported features/settings handshake; enforce schema bounds, auth/session scope, protocol version, compatibility no-client fallback; never trust client report as proof of integrity/fair play. No auto-bans based on launcher brand. Server authoritative permissions, inventory, economy, combat.

## 4. Manifest / profile contract

Example illustrative (not production credentials or actual URLs):
```json
{
  "schema": 1,
  "channel": "stable",
  "minLauncherVersion": "1.0.0",
  "defaultConnectVersion": "1.21.11",
  "versions": {
    "1.21.11": {
      "classic": {"status": "pending-test"},
      "native": {"status": "pending-test", "engineBuild": "PIN_AFTER_QA"}
    }
  },
  "artifacts": [],
  "issuedAt": "2026-12-20T00:00:00Z"
}
```
Detached signature over exact bounded UTF-8 manifest bytes (see docs/CONTRACTS.md); artifact platform/arch/url/size/sha256, download limits, version monotonicity, revocation/security policy. Build status = Stable only via signed CI release process. Manifest and feature flags cannot execute scripts. Offline cached manifest only within verified policy; never run revoked artifact if known.
Profiles: profileId, engine, targetVersion, installStatus, accountId, graphicsPreset, instanceDir, packProfile, optional exact modpackBuild; never store passwords/tokens in JSON. Config migration idempotent with backup. Native engine build and target protocol separate.

## 5. Product features and scope

P0: home/popup, accounts, licensed resource acquisition/import/verification, Native/Classic launch, version catalog, profile separation, download/resume/repair, MVP update/rollback, signed artifacts, auto graphics, touch controls, IS7MC staging compat, crash diagnostics opt-in.
P1: multi-device profiles locally, pack cache/gc, keyboard/controller rebinding, auto server connect, extra displays & animation tests, modpack profiles per release, localization VI/EN, public beta.
P2: conditional LOD, shader support only capability verified, optional QoL/vanilla-equivalent HUD, replay, richer news links; no cheat or combat assist. Optional integrations not required to join.
Out of initial scope: iOS, 32-bit Android guarantee, custom payment store, new multiplayer server engine, replicating official Realms, arbitrary mod-to-Rust auto-port, guaranteeing FPS on all hardware.

## 6. Security, downloads and operational reliability

- Authorized Microsoft OAuth app registration with least scopes; use secure auth libraries; desktop OS keychain and Android Keystore; never read/publish other users' tokens. No shared client secrets. Respect game entitlement.
- HTTPS endpoints allow-list for official game files, first-party builds and explicitly trusted mod sources; checksums per official metadata plus signed IS7MC release index, size and extraction limits. Protect Zip Slip/symlinks, decompression bombs, disk full, concurrent writers and unsafe paths. Validate before install.
- Atomic staging → verify → activate. A/B build cache and rollback only to non-revoked valid build; updater separate from game, never replace in-use binary; Android OS package signatures preserved, no background code fetching that violates distribution policy.
- Code signing Windows, notarize macOS, release-sign APK with protected keystore, verify reproducibility where feasible. CI secrets restricted, no signing PRs from untrusted forks. SBOM, dependency scanning (Rust/npm/Android/Java), license report, provenance.
- Network failure: reconnect/resume, exponential bounded retries, status API unavailable does not mean server down. Launcher continues from valid local cache; auth expired online requires login, offline account remains distinct.
- Privacy-minimum diagnostics: consent opt-in, redact usernames/IP/tokens/chat/paths; aggregation with retention policy; no persistent hardware fingerprint or anti-debug. No invasive anticheat.
- Offline-mode admission is a server security constraint: authenticated proxy path, backend ports private/firewalled, Velocity modern forwarding secret, session auth layer and permission checks; test spoofing, replay, staff-name impersonation and duplicate sessions. Do not reconfigure production until approved and staged.
- Data ownership: export configs; optional remove only instance-managed content after explicit confirmation. No automatic deletion of user saves.

## 7. Performance / device QA

Proposed metrics are targets, not measured claims.
| Metric | Target / pass process |
|---|---|
| Launcher startup | P95 <= 3s desktop cold on reference mid-tier device, <= 5s Android; measure after fresh install and warm |
| Idle | avoid continuously rendering GPU/video; target <= 150MB desktop launcher memory after idle, validate actual WebView process totals |
| Native | compare exact same server scenario, render distance, pack, frame cap and device vs Classic Vanilla and optimized Fabric, include 1% lows and stutter, not only average FPS |
| Low-tier device | 720p/8 chunks low, sustainable 30 FPS target if supported; adjust by device, don't promise all hardware |
| Mobile | 20–30 min sustained soak with temperature/throttling, battery and memory tracking; test Vulkan/GL fallback, background/resume, phone call, rotation, input latency, low memory |
| Reliability | no reproducible P0 crash/data loss; 99% successful automated launch/join over staged repeated trials; signed release rollback tested |
| Resource packs | visual and interaction parity for GUI fonts/models/animations and plugin assets including missing/unavailable pack paths |

Reference devices: Windows Intel iGPU / AMD iGPU / discrete NVIDIA, Apple Silicon and Linux; Android Snapdragon Adreno, MediaTek Mali, budget PowerVR (unsupported if driver unsafe), 4–8GB RAM tiers. Real devices mandatory; emulator does not prove performance. Use fixed scene and actual staging mode replay + 30 minute soak. Record OS/driver/build/pack/hash/protocol, P50/P95/P99 frame time, RSS/memory, network/CPU, battery/thermal. Budget targets adjust after baseline and document changes.

## 8. IS7MC compatibility matrix (hard release gates)

For each engine, supported OS/arch, each target release/protocol, test solo Vanilla fixture + Velocity/Paper staging; risk-based covering arrays for full combinations, all P0 protocol versions explicitly tested. Native protocol recognized is not enough. For versions with divergent item components, run actual client comparisons.
- Auth: online valid/expired/revoked, offline allowed/denied/duplicate, premium-name collision; auth plugin, no escalation; server switch/reconnect.
- Transport: ping/status, login encryption/secure chat, transfer, compression, timeouts, packet errors, IPv4/IPv6 if supported, edge failover.
- World: chunks/light/biome/entity spawn/despawn, dimension switching, teleport, inventory click/cursor resync, trade/crafting, custom recipes, shift-click, death/respawn.
- Gameplay: Vanilla-equivalent movement, jumping, boat, swimming, elytra, mining/place, hit timing/knockback/sprint/sneak; GrimAC false-positive assessment vs Vanilla (never weaken checks just for Native).
- Resource: server-sent packs, denial, hashes, custom font Unicode Vietnamese, custom model data, text components, item components, layer/texture, reload/packs stacking.
- Display engine: packet-only BlockDisplay/ItemDisplay/TextDisplay, spawn metadata, transformation matrices/quaternions, interpolation, billboard, visibility/distance, client cleanup; bench representative LeDatHPet dragon/pets; test static, idle animation, movement, reconnect, teleport. 50/100/300 representative display objects with frame pacing (adjust to real model budgets).
- IS7MC modes: SMP, Survival, SkyBlock, BoxPvP, Tu Tiên, RNG Tycoon, login/lobby/crates/quest/shop/bossbar/scoreboard/MythicMobs/battlepass; mode names from config not hardcoded.
- Classic official exact-version behavior; compare visual pack screenshots with consent and non-published proprietary assets; native adapter regressions tracked by fixture.
- UI: first launch <= 3 actions to play after auth/download; 1 click repeat play; no inaccessible popups, keyboard navigation, touch/IME safe area, user cancellation/retry.
- Install/update: clean install, corrupt zip/checksum, paused downloads, interrupted update/power loss, expired manifest, cache cleanup, low disk, revoked binary, rollback and migration. Verify no user save loss.
- Security: fake release signature, path traversal, malicious pack/archive, injection in username/arguments, malicious server packet size/decoder fuzz, OAuth token redaction, offline account impersonation and proxy bypass. Run only on authorized fixtures/staging.

Status per test is PASS / FAIL / BLOCKED / NOT RUN with logs/screenshots/redacted evidence. Publish Stable matrix only for PASS; runtime/OS/protocol combos not tested remain Beta or unsupported. If a security blocker cannot be mitigated, do not advertise "all versions supported" until resolved.

## 9. Milestones and delivery

Estimates for dedicated small engineering effort; parallel UI/engine work possible but Android runtime/driver quality and protocol parity dominate. Re-estimate after M0.
| Milestone | Estimated | Exit deliverable |
|---|---:|---|
| M0 Audit + PoC | 1–2 weeks | upstream SHAs/NOTICE/license review; desktop Horizon build + 1.21.11 join; Android Native build; Classic Android runtime PoC; benchmark & risk register |
| M1 Launcher core + experience | 2–4 weeks | 3-button responsive UI, popup flows, typed profile/account manager, signed manifest/downloader, Classic desktop exact 1.21.4+ catalog |
| M2 Native engine port/compat | 3–6 weeks | desktop+Android native, upstream protocol adapter, 1.21.11 and all target release family gates, packs and display entities, no debug socket in release |
| M3 Classic Android + integration | 2–4 weeks | Java runtime bridge, touch controls, Fabric profile QA, engine switching, per-platform sign/install/update and IS7MC end-to-end |
| M4 Closed beta | 2–3 weeks | real phone/desktop cohorts, crash/perf baseline, feedback & remediation, all P0 passes on intended launch matrix |
| M5 Public beta/stable | 2–4 weeks | signed builds, website download choice, docs/privacy/license source fulfillment, staged rollout, rollback runbook |
Indicative sequential effort 12–23 weeks; actual calendar depends on staff/overlap/upstream regressions. Do not label Public Stable early to match estimate.

Release order: internal desktop + Android PoC → desktop Classic/Native closed beta → Android Native closed beta + Classic Android preview → stable on certified platform+engine+version entries. If Android Classic is blocked, be transparent about preview status; full product goal remains both engines. Public beta does not imply 26.4.1 Native exact runtime support.

## 10. Acceptance and evidence for Codex implementer

- Start with architecture ADRs, dependency/license audit and build proof. Don't modify unrelated production infrastructure or repo without instruction.
- For each task: define acceptance before coding; add tests; build actual release target; capture trustworthy logs/CI artifact SHA; record what was not tested. No placeholder button or fake online status. Do not label missing feature as complete.
- Maintain baseline references at pinned commit; run cargo fmt/clippy/test, platform builds, UI checks and protocol fixtures in CI. Unit tests on version resolver, manifest signatures, state machine, account isolation, downloads and rollback; integration tests for real launch processes; visual snapshots for home and all dialogs.
- Keep docs: AGENTS.md, ADR-001 engine choice, ADR-002 version strategy, ADR-003 auth/security, ADR-004 license/source imports, ADR-005 distribution; README build, test matrix, changelog, support FAQ, release checklist.
- Definition of Done release: three home actions functional; offline/Microsoft state correct; licenses & authentic source provenance; full supported list proven; no severe regressions; source publication/notice obligations fulfilled; signing and rollback pass; device compatibility accurately displayed; website/installer never claim features absent.
- First deliverable after plan: M0 proof report and pinned decision; no fake full implementation.
- Suggested first branch: feat/launcher-shell; separate upstream-sync/*, feat/native-android, feat/classic-runtime, release/*; protect main, PR review and evidence. No editing prod server until staging approved.

## 11. Sources (checked 20/12/2026)

1. IS7MC visual reference and server modes: https://www.is7mc.net/
2. Horizon repository: https://github.com/horizon-rust/horizon
3. Horizon native adapter docs: https://github.com/horizon-rust/horizon/blob/main/docs/native-client.md (pin exact revision; resource pin variation across retrieved snapshots must be resolved)
4. Horizon Android community option: https://github.com/Rayan-XOO/horizon
5. Starling Android and license: https://github.com/starling-client/starling and https://github.com/starling-client/starling/blob/starling/LICENSE (historical MIT scope stated at 97dd36553a67cbd7af3038603464f7725b9efaa0; verify sources before reuse)
6. Sunrise license: https://github.com/sunrise-org/sunrise/blob/main/LICENSE (PolyForm Shield plus additional terms; no automatic source reuse)
7. PommeMC: https://github.com/PommeMC/Client
8. Torch: https://github.com/torch-client/torch-client
9. Android Classic candidate: https://github.com/MojoLauncher/MojoLauncher
10. ViaVersion: https://github.com/ViaVersion/ViaVersion and https://modrinth.com/plugin/viaversion/version/5.12.3 (older-protocol security advisory in release notes; verify latest)
11. Velocity forwarding: https://docs.papermc.io/velocity/player-information-forwarding/
12. Current game release: https://www.minecraft.net/en-us/article/minecraft-java-edition-26-4-1
13. Minecraft EULA / usage guidelines: https://www.minecraft.net/en-us/eula and https://www.minecraft.net/en-us/usage-guidelines

**Assumptions needing owner review but not blocking PoC:** Windows first; Android arm64 baseline; no launcher payments/ads; Microsoft and local Offline account distinction; IS7MC backend 1.21.11 until verified otherwise; profile default via capability policy; all timing/metrics are estimates, not measured. Exact upstream revisions and supported version list must be verified by M0 and gates.

---

# PHẦN II — IMPLEMENTATION SPECIFICATION V2.0

## 12. Kiến trúc được khóa và boundaries

### 12.1 Các lựa chọn mặc định
- Desktop: Rust + Tauri 2 + React/TypeScript strict + Vite; CSS tokens, không component library cồng kềnh. Chỉ bật feature cần thiết; dựa native system WebView, kiểm tra điều kiện WebView2 trên Windows. Không Electron. Shell không chứa engine.
- Android: Kotlin + Jetpack Compose, Rust shared core qua JNI với interface versioned, coroutine dispatcher IO; Surface/ANativeWindow cho engine. Không ép chạy desktop WebView trên điện thoại. Runtime Android Classic biệt lập nơi khả thi. Java/JNI/GL surface lifecycle là rủi ro riêng, PoC quyết định.
- Rust async I/O dùng Tokio với concurrency có giới hạn; serde typed DTO; reqwest/rustls hoặc system trust theo ADR; tránh nhiều HTTP stack. Dependency mới phải có lý do. Giữ lockfiles, rust-toolchain, gradle wrapper, Node LTS pin, CI image pin. Không cài latest tự động mỗi build.
- v1 ưu tiên Windows x64 và Android ARM64; macOS/Linux sau khi qua build/test, không quảng cáo dựa trên compile-only. Windows 10/11, Android 10+ là baseline thăm dò, min SDK/OS chính thức sau PoC/Ndk/GL; phạm vi Android 64-bit, kiểm tra GPU driver. Không làm 32-bit/iOS trong MVP.
- Dữ liệu cấu hình nhỏ: versioned JSON + atomic replace + lock; index cache SQLite nếu profiling chứng minh cần; chưa thêm backend DB bắt buộc. Không lưu telemetry hoặc world state trên cloud mặc định.
- UI gọi command định kiểu, event bất đồng bộ không block main/UI thread; không dùng URL remote làm UI, chỉ local assets với CSP strict; Tauri capabilities tối thiểu, FS/HTTP execution qua Rust whitelist, không bật shell tự do.
- Native desktop là child process; engine crash không làm mất shell. Android dùng engine host Activity và process isolation nếu PoC tương thích; Rust core sở hữu task state, Activity chỉ observe. JNI release reference/surface đúng vòng đời; không giữ reference tới Activity cũ. Nếu một runtime không thể isolate, ADR phải ghi tác động và có recovery.
- Platform abstraction có interface cụ thể; trait chỉ tại I/O boundary. Không abstract mọi class; không microservices cho launcher.

### 12.2 Dependency direction

```mermaid
flowchart TD
    Desktop[Desktop UI] --> Commands[Typed command facade]
    Android[Android UI / JNI] --> Commands
    Commands --> Core[Launcher orchestrator]
    Core --> Account[Account broker]
    Core --> Catalog[Manifest and policy]
    Core --> Store[Instance and content store]
    Core --> Native[Native adapter]
    Core --> Classic[Classic adapter]
    Core --> Diag[Diagnostics]
    Native --> Horizon[Pinned Horizon]
    Classic --> JVM[Java runtime bridge]
    Catalog --> Net[Platform I/O]
    Store --> Net
    Account --> Net
    Native --> Net
    Classic --> Net
```

Engine modules không import account/storage UI; account broker trả session handle opaque; orchestrator nhận report capabilities và runtime events. UI không biết argv, password, refresh token, absolute path của keychain. Không log token; không truyền token qua command dòng lệnh do launcher tự thiết kế. Nếu official launch args cần access token, dùng đúng contract của game, hạn chế process access và tuyệt đối redact diagnostics.

### 12.3 Boundary modules và trách nhiệm
| Module | API chính (tên dự kiến) | Không được làm |
|---|---|---|
| launcher-core | resolve_play, install, launch, get_state, cancel | Đọc UI DOM, thực thi arbitrary command |
| manifest-core | verify_envelope, evaluate_policy, resolve_version | Trust unsigned remote config |
| account-core | list_profiles, begin_login, activate, logout, session_for | Token vào UI/file JSON |
| content-store | fetch, verify, stage, activate, gc | Xóa saves, overwrite binary in-use |
| native-adapter | probe, prepare, launch, stop, poll | Tự quảng cáo protocol chưa pass |
| classic-adapter | resolve_metadata, runtime_plan, launch_spec | Bundle official game JAR, shell interpolation |
| platform-bridge | platform_info, keychain, process, storage, network | Kết nối prod tự động khi test |
| diagnostics | record, redact, export | Collect secrets, chat, arbitrary files |

Interface/type đầy đủ tại docs/CONTRACTS.md. M0 phải ghi ADR và mapping API thực tế upstream thay vì ép engine theo interface tưởng tượng. Kiểm soát event sequence, event dedup, session owner, generation ID. Khi user chọn engine/version mới, chỉ đổi draft; running instance giữ resolved immutable snapshot.

## 13. Quy trình source/upstream, build và phát hành

### 13.1 Audit và fork Horizon
1. Fetch upstream public repo, đọc LICENSE/NOTICE từng module, submodule, asset, shader, runtime; ghi git URL, tag/SHA, date, hash và scope. Xác minh build instructions thực tế; không suy từ README marketing.
2. Build unchanged commit trên môi trường sạch. Lưu stdout/stderr redacted, toolchain, checksum binary, exact commands, result. Nếu upstream build fail, reproduce và lập issue/patch nhỏ; không bỏ qua test upstream để báo build pass.
3. Chọn candidate pinned, tạo branch upstream/<pin>, fork branch is7mc, patches chia nhỏ: platform, integration, branding, protocol fixes, perf. Không sửa renderer/gameplay wholesale làm khó rebase. Chỉ đưa code Android từ commit có license và dependency phù hợp; nếu không, viết bridge riêng.
4. Tạo engine adapter, POC start → join staging → disconnect → restart với process lifecycle. Audit socket/stdin/control/debug, tắt dev agents/remote control trong release build. Không chạy remote CLI tùy ý.
5. Định kỳ upstream-sync theo batch nhỏ; diff changed code, test affected matrix, run old baseline; no auto deploy. Giữ patch queue và documented conflict resolution. Bảo vệ source obligations khi ship fork.
6. Classic Android candidate: checkout Mojo/Pojav lineage được duyệt, test ARM64 runtime Java major theo metadata + Adreno/Mali driver, LWJGL/GL, touch, sound, game files verified, 1.21.11 join. Nếu fail, document alternatives; không hứa compatibility. Không gộp runtime license vô launcher license.

### 13.2 Repository governance
- Git monorepo (layout mục 3); docs/adr/0001-…; upstream pins machine-readable; third_party/NOTICES + generated SBOM. Engine có thể git submodule hoặc vendored source nếu ADR chứng minh dễ offline build và tuân license. Không commit downloaded Mojang assets, runtime nhị phân không được phép, world thật, tokens.
- CI tier: PR fast lint/unit/schema/fixture/snapshot; merge integration build Windows+Linux (macOS nếu enabled), Android assemble + emulator smoke; nightly protocol fixtures + restart/download chaos; release full devices/staging, signed build and provenance. Release job không ký code từ PR untrusted.
- Toolchain: commands thực tế ghi trong README theo repo; mục tiêu cargo fmt --check, cargo clippy --locked --all-targets ... (deny warnings cho first-party, dependency/upstream exceptions documented), cargo test --locked, pnpm install --frozen-lockfile + lint/typecheck/test/build, gradlew test/lint/assemble. Không tự thêm flag bỏ warnings/test để CI xanh.
- Mỗi task PR nhỏ, scope rõ, diff review; test trước/đi cùng fix. Cập nhật CHANGELOG, test IDs; không massive refactor chưa cần. Reproduce lỗi trước, fix root cause, regression test. Không "TODO" ở path P0.
- Sản phẩm release có manifest signed, binaries code-sign, hashes, update signature, SBOM, notice/source offer, release notes, compatibility certification, rollback plan. Tauri updater dùng chữ ký updater chính thức ngoài code signing OS; Android cập nhật bằng package signature/cơ chế hệ điều hành, không download arbitrary .so/.dex để bypass. HTTPS thôi không đủ.

## 14. Data lifecycle và downloader

### 14.1 Layout dữ liệu
- Root từ OS application data (Android app-private storage, desktop platform user directory); không hardcode C:/ hoặc /sdcard. Content objects/<sha256> immutable, runtimes/<id>, engines/<build-id>, instances/<uuid>/game, logs/, staging/<job-id>, journals/, locks/, manifests/.
- Runtime, native binary và pack khác version: dedup hash content nếu được phép; hardlink chỉ file immutable, fallback copy khi cross filesystem, không hardlink saves/options. Mỗi instance gameDir, saves, mods, config, resourcepacks, options riêng. Nơi world được import ghi source version, backup path, allowed migration; không downgrade tự động.
- Config schema bump, migration transaction journal; backup trước migrate, idempotent; nếu schema mới hơn unsupported thì fail read-only và hướng dẫn. Profile delete có confirmation và list path, không xóa toàn bộ root/upstream install. GC mark-and-sweep trên registry, exclude running pins, installed/rollback builds and pending jobs; dry-run hiển thị số bytes; không scan arbitrary root.
- Runtime requirements theo official metadata (Java version, arch, natives, arguments, rules) và audited Android runtime. Parse rules đúng OS/features, document unsupported. Dùng Process API argv array, không shell. JVM sizing safe (auto memory dựa available RAM/cgroup và OS reserve; UI chọn thấp hơn nếu cần). Không thêm JVM flags bừa/unsafe. Exact vanilla profile là fallback diagnostics.

### 14.2 Download pipeline
1. Verify signed manifest và validate schema/size/expiry/sequence/allowed origins. Version resolve snapshot immutable. Revocation > fallback; reject invalid/untrusted manifest, không accept silent.
2. Enumerate dependency/artifact closure (official metadata and verified modpacks), determine missing objects by hash/size, reserve free space (including extract+rollback), lock job+targets, deduplicate concurrent requests.
3. Resume partial với If-Range/ETag hoặc verify range; nếu server đổi object/range inconsistent, discard partial safely. SHA256 for IS7MC artifacts; official provided hash/size, plus local SHA256 index where feasible. Chunk/path length limits; validate URL redirects and scheme each hop; timeouts/backoff bounded, retry only transient failures; no unlimited loop.
4. Verify length/hash/signature before unpack. Archive extraction reject absolute, .., drive letters, symlink/reparse, hardlink and path collision (case-insensitive desktop), count/extracted bytes/ratio limits, no script execution. Stage under owned temp dir, prevent TOCTOU/path escape. Validate executable/runtime expected files and permissions.
5. Fsync files/journal + atomic rename/replace per OS, active build pointer commit; if power loss, replay journal or restore last verified pointer. Old build valid until complete; no active mutation. Resume/cancel safe; failed install not marked Ready. Recovery scans only owned staging, no arbitrary deletes.
6. Repair recalculates managed file hashes, refetches missing/corrupt only; backup user custom configuration before overwrite. Check token separately from install. Launch checks relevant file hashes/cached validation record; performance optimize immutable verification safely.
7. On offline: only installed validated resources, cached policy and appropriate offline profile; no fabricated auth/session. Known revoked never run; stale manifest behavior documented policy, local play may be allowed only within valid conditions.
- Start concurrency default 4 files/device, bounded by memory/network and user setting, avoid unbounded buffer/channels; configurable bytes cap; incremental progress bytes verified not just received. One install transaction per instance.

## 15. Authentication, transport và server integration

- Local Offline profile: name validated (Java compatible 3–16 ASCII letters/digits/underscore as default), stable random local profile UUID; separate protocol offline UUID derived only where required for offline-mode Java handshake. Never use claimed premium UUID. Explicit account selection; duplicate names warn; profile data not merged by username. Account mode visible in settings and play summary. Microsoft login fails/expired → offer reauth or explicit local mode, not silent downgrade.
- Microsoft: official registered public-client app, verified redirect/PKCE/state and device-flow policy, no custom password form. Token storage OS secure, scope minimal, refresh serialized, expiry check at use, revocation/logout wipes handle+keychain entry. Offline app use does not grant license to acquire game assets. No public token dump in crash reports. Network-free local play only if permitted resources preinstalled.
- Proxy path: current IS7MC Velocity + Paper/Purpur backend 1.21.11 from project context, confirm staging config before action. Edge routing A1/B1, forwarding secret server-side, backend firewall denies public bypass; don't place secrets in launcher/CDN. Java client cannot pretend Geyser/Floodgate identity. IS7MC offline admission ONLY if owner-approved policy and real server-side authentication/account binding and authorization, session expiration, replay defense/duplicate handling, rate limits. Identity/permissions always derived on trusted server; no staff identity by client claimed name.
- Status API timeout ~2s cached status with timestamp; show Unknown if stale, no fake online. Direct server probe bounded and separate from auth. Optional version policy/read-only read endpoint returns server capabilities, no shell/action execution. Dashboard/news links open official external browser by allowlist, not webview remote HTML.
- ClientBridge optional, not MVP blocker; namespaced payload version/length, authenticated connection context, server-owned permissions. Vanilla clients can play as before. Test with Grim without whitelisting engine/brand/bypassing anti-cheat. Distinguish IPv4/v6, network timeout, invalid packs, rejected auth, incompatible version; no auto reconnect storm; reconnect exponential cap and manual Retry.
- 1.21.4 gate: recognized hazard of protocols 1.20.5–1.21.4 in ViaVersion 5.12.3 notes. Recheck actual current patches and mitigation; do not enable unsafe public protocol merely to meet marketing; Classic exact 1.21.4 builds can be certified for local testing separately. Staging security fixture and owner-approved security signoff before online availability.

## 16. UX implementation acceptance (design system + states)

- Home only 3 primary action controls: CHƠI NGAY, PHIÊN BẢN, CÀI ĐẶT. Compact account/status line, IS7MC logo. Header chrome/account icon allowed secondary; no sidebar/menu grid/news carousel/ads. Play immediately uses selected certified runtime+version+account, if missing prompts in sequential dialog. 1 click repeat play; first-run 3 meaningful actions after legitimate resources/account already ready (actual authentication/download can require separate consent). Không giả game action là một click nếu còn thiếu auth.
- Desktop layout 1120×680, min 960×600 logical; adaptive text/spacing; Android portrait (home thumb-friendly), no horizontal scroll 360dp; settings/version/account BottomSheet with scroll and keyboard insets. Engine touch overlay lives in game, not home. Accessible semantic labels, focus-visible, disabled reason, screen reader, reduced motion. No video/gif at idle. Only local optimized image, lazy decode, fallback solid gradient; official brand assets supplied by owner.
- Dialogs render real state: version filtered per device, target releases all discoverable with reason for blocked/supported, Native connect version separate from actual engine/world; Classic exact, profiles Vanilla/Fabric pinned. Settings Basic graphics/FPS/RAM/locale/account; Advanced runtime, mods, telemetry consent, diagnostics, cache, Repair, key maps. Microsoft form only OAuth; Offline field only when Offline selected (demo image artistic inconsistency not functional behavior).
- State transitions: Idle→Resolving→NeedsAccount/NeedsResources→Downloading→Verifying→Preparing→Ready→Launching→Connecting→Playing→Idle. Failure/Cancelled terminal operation states; retry is fresh attempt from verified checkpoint. UI must derive from backend event; ignore old generation messages. Only one active game per instance, no double-click start; prompt before switching running profile; exit status visible. Modal escape/back dismiss only if safe, progress cancel confirmation when data staged.
- Error UI: plain Vietnamese short message, code+safe guidance + log details fold out, actionable Retry/Repair/Change engine as appropriate. Do not display secret, raw OAuth response, username injection. Classic fallback requires user choice, never migrate saves silently. UI language VI default, EN translation keys, no raw error English if known.
- Demo UI_REFERENCE.png is inspiration/approved discussion reference, not build assets, not exact geometry contract. Match IS7MC orange/gold + charcoal, reuse owner-approved logo/background. All controls work against typed APIs; no fake result, no mocked backend in release profile.

## 17. Performance engineering — đo thật, tối ưu đúng bottleneck

### 17.1 Baseline and budgets
Các số sau là **budget kỹ thuật ban đầu**, chưa đo. M0 freeze device IDs, versions, CPU/GPU/driver, OS build, resolution, render distance, frame cap, pack hash, server replay script, thermal conditions. Nếu budget không phù hợp, nêu số đo và ADR, không nới để làm xanh release.

| Chỉ số | Desktop mid-tier | Android mid-tier | Cách đo |
|---|---:|---:|---|
| Cold launcher start P95 | <=3s | <=5s | 20 launches, first interactive render |
| Warm start P95 | <=1.5s | <=2.5s | 20 opens, independent runs |
| Idle launcher memory | <=150 MiB total process tree | <=120 MiB PSS | 60s sau idle, WebView/runtime processes incl. |
| Idle shell CPU | <=1% một logical core avg | gần 0, không wake lock liên tục | sample 60s, background too |
| Play cached to interactive join | target <=30s | target <=45s | report per engine/runtime, network/auth separate |
| UI responsiveness | P95 input-to-visible <=100ms | <=150ms | modal, progress and cancel under I/O |
| Low device gameplay | 720p 8 chunks cap 30 FPS | 720p-equivalent scale 6–8 chunks 30 FPS | P95 frame <=33.3ms mục tiêu, actual scene; unsupported if not viable |
| Sustained gameplay | 30-min soak; no P0 crash | 30-min soak; no OS thermal severe warning, track throttling/battery | 3 runs minimum per reference device |
| Repeated install/launch/join | >=99 successes/100 staged runs per certified representative path | same | report denominator, reason, retries and CI link |
| Regression | no reproducible major crash/memory leak; <=10% P95 frame-time regression vs pinned baseline | same | compare repeat runs and variance, justify exceptions |

Native vs Classic không áp đặt con số thắng trước khi đo; compare Native, Classic Vanilla, Classic Fabric cùng pack, resolution, world/fixture, graphics settings and FPS cap. Report median/P95/P99 frame time, 1% low, average FPS, process memory, CPU/GPU utilization, launch latency, bandwidth, thermal curve and battery drain %/hour. Distinguish startup/first-chunk shader compilation, steady-state, spawn display burst; no cherry-picking. Native cannot trade parity/safety for FPS.
- Shell: no polling > needed; status refresh backoff; progress max ~10Hz coalesce, virtualize lists only if needed, defer settings/diagnostics modules, track bundle size and resource decode. Unmount expensive previews, no video background, no JS render loop at idle. Hide/minimize when in game; avoid background refresh and unnecessary WebView process. Android lifecycle pause/release surfaces, avoid permanent foreground service/wake locks.
- Game: profile flamegraph/tracing and hardware metrics before optimization; cap draw calls/resource allocations via engine upstream capabilities, chunk meshing scheduling bounded, avoid locks on render loop. Native maintain deterministic packet/gameplay semantics; no "FPS mod" changing combat. Per-device conservative automatic preset; fallback safe graphics only after failure and user aware. Driver blacklist based on evidence, not vendor guesses.
- Fabric allowlist: one reproducible pack per version, pinned hashes/source/license and loader compatibility; startup/rejoin and mod conflicts testing. No blanket downloading newest mods; no forced shader. Vanilla fallback same exact version, separate profile.
- Android: test landscape/rotation, cutout/gesture insets, controller, keyboard IME, touch sensitivity, background/restore, low memory, calls, screen off, thermal throttling; choose GL/Vulkan only if validated runtime. Never measure emulator FPS as real device proof. Balanced mode default, lower render distance/scale on constrained device; do not force device max clocks.
- Bench artifact: JSON/CSV raw samples, config and fixture hashes; graphs optional; no secrets. Compare against previous release and upstream baseline. Investigate regressions > threshold before merge, label significance; one bad driver can block that device class, not necessarily all desktop releases.

## 18. Backlog theo task ID và đặc tả exit gate

Mỗi dòng = unit of work có thể tạo issue/PR, không nhất thiết một commit. Dependency phải pass trước task downstream. M0–M5 tương ứng lịch mục 9; thời gian chỉ estimate.

| ID | Task | Dependency | Acceptance / evidence |
|---|---|---|---|
| T00 | Inspect repo & environment, no changes | none | report source tree, toolchain, constraints, no secrets |
| T01 | Audit Horizon/current port candidates | T00 | pin + notices/source license table; rejected candidates reasons |
| T02 | Build upstream desktop unchanged | T01 | actual executable, exact commands, logs, SHA, smoke |
| T03 | Native desktop protocol PoC | T02 | actual local Vanilla + authorized 1.21.11 staging join/move/inventory/pack/disconnect; BLOCKED if no staging |
| T04 | Android native surface/input/runtime PoC | T01 | ARM64 APK/dev install + real device smoke or explicit blocker |
| T05 | Classic Android runtime comparison | T00 | valid source, arm64 Java+graphics+game join evidence, runtime limitations |
| T06 | Version release catalog and security research | T01 | official release list incl all patches >=1.21.4; upstream protocol/resource matrix, old version risk, corrected baseline |
| T07 | ADR + architecture acceptance | T02–T06 | 5 ADRs, chosen pins, risks, baseline measurements, status and M1 authorization |
| T10 | Monorepo skeleton + CI locked toolchain | T07 | builds first-party crates & UI shells on actual targets; CI lint/test |
| T11 | Contracts & schema, typed errors, events | T10 | schema unit tests, unknown input fail-closed, cancellation and event sequencing |
| T12 | Instance store, lock, migrations, cache | T11 | temp-root tests for atomicity/locking, rollback and save isolation |
| T13 | Version resolver and signed catalog | T11 | official fixture release IDs exact; untrusted/revoked/expired manifest negative tests |
| T14 | Download/installer/repair/GC | T12,T13 | streaming, resume, checksum, malformed archive, interrupted transaction/low disk tests |
| T15 | Account local + Microsoft broker | T11 | real secure stores and allowed auth flow; offline/online separation, fake token only in tests |
| T16 | Classic Desktop exact launch | T12–T15 | real vanilla process and verified args, release profiles, runtime resolver |
| T17 | Launcher orchestrator | T11–T16 | state machine, one instance, cancellation/retry/crash; no fake success |
| T18 | Desktop 3-button home/popup UI | T17 | responsive, keyboard, manual visual review and E2E |
| T19 | Graphics preset/Fabric allowlist | T13,T16 | pinned compatible mod versions, Vanilla fallback and baseline |
| T20 | Updater & initial desktop packaging | T14,T18 | signed-update test, A/B recovery, dev build vs signed release clearly distinct |
| T21 | Debug/diagnostics opt-in and redaction | T17 | export crash evidence, token/chat/path redaction, bounded logs |
| T22 | M1 integration gate | T10–T21 | clean install → choose account/version → actual launch/join; no P0 fail; desktop Classic beta eligibility |
| T30 | Horizon integration wrapper & process boundary | T07,T17 | isolated engine, safe IPC, stop/restart, disabled debug access |
| T31 | Status/capabilities real adapter | T30 | no false Ready/Stable; immutable supported build/version snapshot |
| T32 | Protocol families/patch regression | T31,T06 | every release exact entry tested; fixtures for translations and malformed packets |
| T33 | Resource pack / Unicode / GUI | T32 | compare official clients, server packs accept/reject, fonts/CMD/components |
| T34 | Display entities / IS7MC mode parity | T32,T33 | real LeDatHPet/BlockDisplay interpolation and inventory GUI/scoreboard evidence |
| T35 | Native gameplay & anti-cheat validation | T32 | authorized staging standardized movement/combat, no Grim relax, compare false positives |
| T36 | Android JNI bridge & lifecycle | T30,T04 | ARM64 shared core, surface restoration/memory, local profiles |
| T37 | Android Compose UI & touch input | T36,T18 | same visual/command model; game input metrics, safe areas |
| T38 | Native real hardware/benchmark gate | T33–T37 | actual PC + Android hardware, performance reports, release matrix no P0 fail |
| T40 | Android Classic runtime integration | T05,T36,T16 | valid JVM/graphics runtime launches exact release on real device |
| T41 | Android Classic input/display/mods | T37,T40 | touch/controller rotation/recovery, Vanilla + approved Fabric |
| T42 | Android install/update/signing | T14,T38,T40 | OS installer path, signature/rollback, permissions/data isolation |
| T43 | Staging proxy/account/pack security | T15,T32,T40 | owner-approved disposable staging, offline admission tests, 1.21.4 signoff; no prod edits |
| T44 | M3 integrated application gate | T38,T41–T43 | both engines, actual certified rows, documented unsupported device entries |
| T50 | Closed beta cohort & telemetry consent | T44 | feedback, reproducible issues, device matrix, no remote secrets |
| T51 | Fixes + full QA/release rehearsal | T50 | all P0 tests pass on intended rows, crash/perf evidence, rollback drill |
| T52 | Stable gated release & website handoff | T51 | signed binaries and catalog, source/NOTICE/SBOM, accurate downloads, runbook and owner approval |

### Gates and stop conditions
- M0 STOP if license unclear, actual upstream build fails, critical Android runtime impossible, or no staging/device. Complete what can be tested locally, return blocker with evidence, do not let M0 silently pass. Owner can approve moving to independent tasks with explicit risk, not certify untested combinations.
- M1 desktop release-ready only for exact certified Classic rows; Native not available unless T31 evidence. M2 native certified only rows passing T38, no declarations based on recognized protocol. M3 Android Classic experimental until T44. Preview/Beta statuses accurately restrict path; blocked security cannot be overridden by UI.
- All P0 failures block affected target row; shared vulnerability/data loss blocks whole release. P1 defects documented, owner-approved exception only if safe; P2 backlog. Every support claim = catalog row + exact build SHA + runtime/engine + OS/arch/device class + server/pack + evidence IDs.
- Release can be incremental. User goal remains every official release 1.21.4+ for both modes, but future patches dynamically enter pending-test, not promised automatic support. Declare where exact Classic vs Native target-protocol vs local-only differs. No marketing all-supported while blocked.

## 19. Delivery handoff, operation và risk register
- Stage channels internal → closed beta → public beta → stable. Desktop and Android separate builds; manifest includes minimum launcher and certification policy; can rollback active artifact to older valid build, never security-revoked. Android update/recovery follows installer/signature rules (no unsafe downgrade/overwrite). Status API/CDN unavailable fallback verified cached metadata. If signing key compromised, freeze release, revoke, rotate via documented trust ceremony, notify users; root key offline with owner control, not in AI repo.
- Release runbook: verify CI artifacts hash/signature; upload only approved artifacts; publish signed manifest after CDN validation; fetch from clean client, run staging smoke; canary cohort; monitor opt-in errors; stop rollout on crash/security threshold, disable affected tuple via signed policy, rollback; preserve users' worlds. Owner approval for public rollout. No automatic server config edits or secret access.
- Support: FAQ in Vietnamese, troubleshooting by typed code, diagnostics opt-in. Export logs sanitized and limited; no full game directories/screenshots with personal data by default. Metrics aggregate; retention decision before collection. Websites download selection recognizes OS/arch where known, show manual option; labels only certified feature/version.
- Reporting: docs/QA/runs/<run-id>/report.md with environment + commit + command + date + test ID/status + artifact path/checksum. Include failure logs, screenshots, perf sample file and known limitations, not fabricated values; test matrix update. Record TODO/remaining not silently removed. Use CI logs or local signed artifacts where applicable.

| Risk | Impact | Mitigation / exit |
|---|---|---|
| Horizon protocol adapter not same game version | pack/gameplay incompatibility | exact mapping table, real server tests, Native status Beta/Blocked; Classic exact fallback |
| Android Classic runtime/GL or java version incompatible | incomplete Android goal | isolate PoC, audited fallback runtime, do not ship unverified |
| GPU variance, thermal, low memory | stutter/crash | reference cohorts, presets, PSS/thermal soak, driver evidence |
| 1.21.4 public admission known hazard | server/client safety | staging recent advisory + patch and security signoff, block until safe |
| Upstream relicensing/dependency obligations | distribution blocked | pin exact revisions, legal/owner review, source obligations, fresh original adapter |
| Offline username spoofing and premium collisions | account/economy/staff compromise | independent server auth, UUID mapping migration, private backend and replay tests |
| Download/auth/update service outage | cannot play | verified local cache, bounded retries, explicit local offline, update rollback |
| Resource packs/custom displays diverge | modes look broken | actual IS7MC staging pack + Display fixture; benchmark animation |
| AI creates oversized architecture or fake tests | maintainability, false confidence | task gates, measured tests, minimal modules, review, strict AGENTS |
| User worlds corrupted by version switch/GC | data loss | isolated profiles, migration backup, immutable pins, destructive tests |
| CI passes but real mobile fails | unstable APK | mandatory real hardware evidence and per-device certification |

**Decisions requiring audit/owner later:** exact Horizon & Android runtime SHAs, official game resource policy, Microsoft application registration, offline-mode staging auth architecture, current production server/pack/version catalog, devices for real QA and distribution/signing accounts. No private credentials are required for initial inspection/fixture work. Report unavailable inputs as BLOCKED. Proposed budgets and schedule are planning targets; adjust only using concrete measurement.

**Reference supplements:** https://v2.tauri.app/plugin/updater/ ; https://v2.tauri.app/security/capabilities/ ; https://v2.tauri.app/security/csp/ ; https://docs.papermc.io/velocity/security/ ; https://github.com/MojoLauncher/MojoLauncher ; https://github.com/ViaVersion/ViaVersion/releases . Recheck official sources at M0 and pin actual revision. This plan is not proof of functioning code.
