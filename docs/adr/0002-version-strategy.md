# ADR-0002: Version Strategy & Exact Release Mapping

- **Status:** Accepted (Catalog metadata verified; từng hàng release vẫn `pending-test` hoặc `security-blocked` cho tới khi có evidence QA)
- **Date:** 2026-12-20
- **Task:** M0 / T06, `CAT-01`, pre-check `SEC-08`

## Context
Người chơi IS7MC cần hỗ trợ dải release chính thức của Minecraft: Java Edition từ **`1.21.4` trở đi** (không mặc định bao gồm snapshot/pre-release). Tài liệu lập kế hoạch v2 yêu cầu phân biệt rạch ròi giữa:
- **Classic exact engine version** (tải đúng metadata, runtime Java và natives của bản đó), và
- **Native target protocol adapter** (engine Horizon giữ nguyên world/resource pin tại `26.4.1`, protocol adapter dịch gói tin khi kết nối server khác phiên bản).

## Verified Official Catalog (2026-12-20)
Dữ liệu đầy đủ trích từ `https://piston-meta.mojang.com/mc/game/version_manifest_v2.json` được lưu tại `docs/QA/runs/m0-20261220/official-releases-catalog.json` (15 bản release, sắp xếp theo thứ tự thời gian phát hành từ mới nhất đến cũ nhất — KHÔNG sắp xếp theo chuỗi chữ cái):

| Release | Ngày phát hành | Java Major (Classic) | Asset Index | Horizon Adapter Variant | Protocol | Pinned Layout | Trạng thái Online IS7MC |
|---|---|---:|---:|---|---:|---|---|
| `26.4.1` | 2026-12-17 | **25** | 36 | `Current` | 779 | Yes | `pending-test` |
| `26.4` | 2026-12-08 | **25** | 36 | `V26_4` | 778 | Yes | `pending-test` |
| `26.3` | 2026-09-15 | **25** | 34 | `V26_3` | 777 | No | `pending-test` |
| `26.2` | 2026-06-16 | **25** | 32 | `V26_2` | 776 | No | `pending-test` |
| `26.1.2` | 2026-04-09 | **25** | 30 | `V26_1` | 775 | No | `pending-test` |
| `26.1.1` | 2026-04-01 | **25** | 30 | `V26_1` | 775 | No | `pending-test` |
| `26.1` | 2026-03-24 | **25** | 30 | `V26_1` | 775 | No | `pending-test` |
| `1.21.11` | 2025-12-09 | **21** | 29 | `V1_21_11` | 774 | No | `pending-test` *(mặc định IS7MC)* |
| `1.21.10` | 2025-10-07 | **21** | 27 | `V1_21_10` | 773 | No | `pending-test` |
| `1.21.9` | 2025-09-30 | **21** | 27 | `V1_21_10` | 773 | No | `pending-test` |
| `1.21.8` | 2025-07-17 | **21** | 26 | `V1_21_8` | 772 | No | `pending-test` |
| `1.21.7` | 2025-06-30 | **21** | 26 | `V1_21_8` | 772 | No | `pending-test` |
| `1.21.6` | 2025-06-17 | **21** | 26 | `V1_21_6` | 771 | No | `pending-test` |
| `1.21.5` | 2025-03-25 | **21** | 24 | `V1_21_5` | 770 | No | `pending-test` |
| `1.21.4` | 2024-12-03 | **21** | 19 | `V1_21_4` | 769 | No | **`security-blocked`** (chờ `SEC-08`) |

Nguồn bằng chứng Horizon: `engines/horizon/crates/horizon-core/src/version.rs` (`VERSION_ID = "26.4.1"`, `PROTOCOL_VERSION = 779`, `DATA_VERSION = 5141`, `RESOURCE_PACK_FORMAT = (104, 0)`, `JAVA_VERSION = 25`) và `engines/horizon/crates/horizon-protocol/src/adapter.rs` + các file `v*.rs`.

## Decision
1. **Không hardcode JDK major:** Classic launcher resolver PHẢI đọc `javaVersion.majorVersion` từ version JSON chính thức — nhánh `1.21.4–1.21.11` yêu cầu **Java 21**, nhánh `26.1–26.4.1` yêu cầu **Java 25**.
2. **Tách biệt trường dữ liệu Native:** Manifest và UI PHẢI tách `engine_build` / `resource_build` (`26.4.1`, dataVersion `5141`) khỏi `target_protocol` (ví dụ `1.21.11` / protocol `774`). Tuyệt đối không quảng cáo Native chạy nguyên bản engine `1.21.11`.
3. **Cổng bảo mật `1.21.4` (`SEC-08`):** Đã kiểm chứng lại ViaVersion ngày 2026-12-20:
   - ViaVersion `5.12.3` (2026-11-24) thêm `ignore-1_20_5-1_21_4-click-items` (mặc định bật) để giảm thiểu exploit protocol dải `1.20.5–1.21.4`, nhưng cảnh báo nguyên văn: *"It is still recommended to fully block clients in that range regardless"*.
   - ViaVersion mới nhất là `5.13.2` (2026-12-16, hỗ trợ client `26.4.1`).
   - Do đó **`1.21.4` online IS7MC phải giữ trạng thái `security-blocked`** cho tới khi có kiểm thử staging và phê duyệt rủi ro bằng văn bản của chủ dự án.
4. **Mặc định khuyến nghị:** `default_target_version = "1.21.11"` (khớp backend IS7MC). Bản patch mới phát hành trong tương lai tự động vào trạng thái `pending-test`, không tự gắn `Stable`.

## Consequences
- Phải hỗ trợ tải/quản lý song song ít nhất JRE 21 và JRE 25 cho Classic (cả desktop lẫn Android MojoLauncher — cần kiểm chứng hỗ trợ JRE 25 trên Android ở T05/T40).
- Các phiên bản dùng chung protocol (`1.21.7/8`, `1.21.9/10`, `26.1/26.1.1/26.1.2`) vẫn phải có test record riêng cho từng patch Classic và kiểm chứng regression Native.
