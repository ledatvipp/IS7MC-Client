<div align="center">
  <a href="https://is7mc.net/"><img src="apps/desktop/src/assets/is7mc-logo.png" width="104" alt="Logo IS7MC Network"></a>
  <h1>IS7MC Client</h1>
  <p>Launcher Minecraft dành cho IS7MC Network, với hai chế độ chơi trong cùng một giao diện.</p>
  <p><strong>Windows x64</strong> · <strong>Java Classic</strong> · <strong>IS7 Horizon</strong></p>
  <p>
    <a href="https://github.com/ledatvipp/IS7MC-Client/releases"><strong>GitHub Releases</strong></a> ·
    <a href="https://is7mc.net/">Trang chủ IS7MC</a> ·
    <a href="https://discord.com/invite/is7mc">Discord</a>
  </p>
  <a href="docs/QA/runs/m1-20261220/desktop-home-v9-verified.png">
    <img src="docs/QA/runs/m1-20261220/desktop-home-v9-verified.png" width="1120" alt="Màn hình chính IS7MC Client với nút Chơi ngay, bộ chọn phiên bản và bảng thông tin máy chủ">
  </a>
  <p><sub>Ảnh chụp bản phát triển trên Windows</sub></p>
</div>

## Bắt đầu

Bản Windows x64 đã được build và chạy thử cục bộ. GitHub Releases hiện chưa có bản tải công khai. Bạn có thể tự build launcher theo [hướng dẫn build trên Windows](docs/BUILD.md).

1. Mở **Tài khoản** và chọn hồ sơ. Đăng nhập Microsoft mở trình duyệt và cần cấu hình ứng dụng Microsoft đã được phê duyệt. Hồ sơ **Offline** dùng cho môi trường cho phép tài khoản offline.
2. Mở **Phiên bản** để chọn chế độ chơi và phiên bản.
3. Nhấn **Chơi ngay**. Địa chỉ máy chủ IS7MC là `is7mc.net`, có thể sao chép ngay từ màn hình chính.

## Hai chế độ chơi

| Chế độ | Trải nghiệm |
| --- | --- |
| **Java Classic** | Chạy Minecraft: Java Edition theo phiên bản đã chọn. Chọn **Vanilla** hoặc **Fabric tối ưu** trong bộ chọn phiên bản. |
| **IS7 Horizon** | Chạy client native viết bằng Rust, dựa trên [Horizon](https://github.com/horizon-rust/horizon). Khả năng kết nối phụ thuộc vào giao thức máy chủ và phạm vi tương thích đã kiểm thử. |

<details>
<summary>Xem màn hình khởi động của IS7 Horizon</summary>
<br>
<img src="docs/QA/runs/m1-20261220/horizon-is7-splash-v2-verified.png" width="800" alt="Màn hình khởi động IS7 Client với dòng chữ IS7MC Network và Native Rust Engine">
</details>

## Tình trạng hỗ trợ

| Nền tảng | Tình trạng |
| --- | --- |
| **Windows x64** | Có bản phát triển đã build và chạy thử cục bộ. Đăng nhập Microsoft thực tế và kết nối IS7MC staging còn chờ xác minh. |
| **Android ARM64** | Đang phát triển. Chưa xác minh trên thiết bị thật. |

Danh mục Java Classic hướng tới các bản Minecraft từ **1.21.4** trở đi. Khả năng chơi online cần được xác minh theo từng tổ hợp nền tảng, chế độ và phiên bản. Hiện **1.21.4** bị chặn khi kết nối IS7MC online theo chính sách bảo mật của launcher. Xem [báo cáo kiểm thử](docs/QA/runs/m1-20261220/report.md) và [ma trận kiểm thử](docs/TEST_MATRIX.md).

## Phát triển và đóng góp

Ứng dụng desktop dùng **Tauri, React và TypeScript**. Logic launcher dùng chung được viết bằng **Rust**. Giao diện Android dùng **Kotlin** và kết nối với Rust qua **JNI**.

```powershell
git clone --recurse-submodules https://github.com/ledatvipp/IS7MC-Client.git
cd IS7MC-Client
```

Tiếp tục với [cấu hình môi trường và lệnh build](docs/BUILD.md). Xem [changelog](CHANGELOG.md) để theo dõi thay đổi.

Khi [báo lỗi trên GitHub](https://github.com/ledatvipp/IS7MC-Client/issues), hãy ghi phiên bản launcher, hệ điều hành, chế độ chơi, phiên bản Minecraft và các bước tái hiện. Chỉ đính kèm ảnh hoặc log đã che thông tin tài khoản.

## Giấy phép và thành phần bên thứ ba

Thông tin giấy phép của Horizon, MojoLauncher và các thành phần tích hợp nằm trong [Third-Party Notices](third_party/NOTICES.md). Tệp Minecraft: Java Edition được lấy từ nguồn chính thức của Mojang.
