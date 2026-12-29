<p align="center"><img src="docs/images/banner.webp" width="100%" alt="Smooth - Thanh taskbar tùy biến cho Windows 11"></p>
<h1 align="center">Smooth (Bản tùy chỉnh / Unofficial Fork)</h1>
<p align="center">Bản mod dựa trên mã nguồn mở <a href="https://github.com/fursonek/smooth">fursonek/smooth</a> — thanh taskbar nổi dạng kính cho Windows 11 viết bằng Rust.</p>
<p align="center">
  <a href="https://github.com/tuannghiak49-byte/smooth-minus-/releases/latest"><strong>Tải xuống bản mới nhất</strong></a> ·
  <a href="CHANGELOG.md">Nhật ký thay đổi</a> ·
  <a href="https://github.com/fursonek/smooth">Dự án gốc (fursonek/smooth)</a>
</p>

> **Lưu ý về nguồn gốc & bản quyền:** Đây là bản tùy chỉnh không chính thức (fork) do `@tuannghiak49-byte` chỉnh sửa từ tháng 12/2026 dựa trên mã nguồn gốc **[Smooth 0.6.0](https://github.com/fursonek/smooth)** của **fursonek** và các cộng tác viên Smooth, tiếp tục phát hành theo giấy phép **GNU GPL v3.0**. Mọi lỗi phát sinh từ các tính năng tùy chỉnh của bản này vui lòng báo tại mục [Issues của kho này](https://github.com/tuannghiak49-byte/smooth-minus-/issues), không báo sang dự án gốc.

![Giao diện tối: Cài đặt nhanh, bảng chính và Start](docs/images/dark.jpg)

## Điểm khác biệt so với bản gốc 0.6.0

- **Căn thẳng thanh trạng thái:** Đồng bộ cỡ chữ giờ, `%` pin và căn dọc biểu tượng thời tiết để thời tiết, nhiệt độ, thứ/ngày và đồng hồ thẳng hàng nhau.
- **Kéo-thả file lên taskbar:** Kéo file giữ lên biểu tượng ứng dụng đang mở (ví dụ kéo file Excel vào Zalo) khoảng **0,4 giây** sẽ tự bung cửa sổ ứng dụng lên để thả trực tiếp, hoặc mở khung xem trước nếu ứng dụng có nhiều cửa sổ.
- **Kết nối nhanh Bluetooth:** Trong **Cài đặt nhanh → Bluetooth**, bấm vào từng thiết bị sẽ mở rộng thẻ hiển thị nút **Kết nối / Ngắt kết nối** trực tiếp (hỗ trợ thiết bị âm thanh Bluetooth; thiết bị không phải âm thanh sẽ mở trang cài đặt Bluetooth của Windows).
- **Tùy chỉnh đổ bóng (0% – 100%):** Thêm thanh trượt **Đổ bóng** trong **Cài đặt → Giao diện** (ngay dưới mục **Sắc độ**), áp dụng trực tiếp khi kéo và tự lưu vào `config.toml`.
- **Tự cập nhật từ kho bản mod:** Trỏ nguồn kiểm tra phiên bản trong **Cài đặt → Giới thiệu** về `tuannghiak49-byte/smooth-minus-` để nhận bản cập nhật mới trực tiếp trong ứng dụng (từ bản `0.6.1` trở đi).

## Tính năng cốt lõi (từ Smooth gốc)

Smooth thay thế thanh taskbar, Start menu, `Alt+Tab` và bảng Cài đặt nhanh bằng một file thực thi Rust gọn nhẹ, vẽ trực tiếp bằng Windows Compositor (không dùng trình duyệt nhúng, không chạy dịch vụ nền, không cần tài khoản).

- **Thanh đảo (Islands):** Ứng dụng, ngày giờ & thời tiết, RAM, CPU, ổ đĩa, mạng, giới hạn AI, GitHub, thời gian dùng máy, hình nền — kéo thả để sắp xếp lại vị trí.
- **Viên thuốc (Pill) & Bảng chính:** Hiển thị nhạc đang phát kèm sóng âm, hẹn giờ/tập trung, sự kiện sắp tới, thông báo, mã OTP đăng nhập, ảnh chụp màn hình kéo-thả nhanh và Stash lưu tạm.
- **Bảng nhớ tạm (`Win+V`):** Xem trực tiếp văn bản, liên kết, mã màu, tệp và hình ảnh đã sao chép; hỗ trợ tìm kiếm và ghim mục dùng thường xuyên.
- **Cài đặt nhanh (`Win+A`):** Wi-Fi, Bluetooth, âm thanh theo từng ứng dụng, độ sáng (kể cả màn hình rời), chế độ nguồn, bộ chọn màu và khay hệ thống (System Tray).
- **An toàn cho taskbar gốc:** Lưu lại trạng thái taskbar trước khi ẩn và có tiến trình canh gác (`guard`) tự động khôi phục taskbar Windows nếu ứng dụng thoát hoặc gặp sự cố.

![Giao diện sáng: Thời tiết, bảng chính và Start](docs/images/light.jpg)

## Cài đặt & Sử dụng

Yêu cầu: **Windows 11 (x64)**.

1. Tải file **`smooth.exe`** tại [trang phát hành mới nhất](https://github.com/tuannghiak49-byte/smooth-minus-/releases/latest).
2. Vì đây là bản tự biên dịch chưa có chữ ký số trả phí, lần đầu mở nếu Windows SmartScreen hiện bảng cảnh báo xanh (*Windows protected your PC*), hãy bấm **More info** → **Run anyway**.
3. Các lệnh chạy nhanh:

```powershell
smooth.exe --try        # Chạy thử bên cạnh taskbar gốc, không chiếm phím tắt
smooth.exe              # Chạy trực tiếp
smooth.exe --install    # Cài vào %LOCALAPPDATA%\Programs\Smooth, tạo lối tắt & cập nhật Startup
smooth.exe --quit       # Thoát ứng dụng đang chạy
smooth.exe --restore    # Khôi phục taskbar gốc của Windows nếu cần
smooth.exe --uninstall  # Gỡ cài đặt hoàn toàn
```

### Nếu bạn đã từng cài bản gốc của `fursonek/smooth`

Mở Terminal/PowerShell tại thư mục chứa `smooth.exe` bản mới vừa tải và chạy:

```powershell
.\smooth.exe --install
```

Lệnh này sẽ tự đóng bản cũ, chép đè bản tùy chỉnh vào `%LOCALAPPDATA%\Programs\Smooth\smooth.exe` và cập nhật lại lối tắt Start Menu cùng Windows Startup (giữ nguyên toàn bộ thiết lập trong `%LOCALAPPDATA%\Smooth\config.toml`).

## Quyền riêng tư & Cập nhật

Ứng dụng không thu thập dữ liệu đo từ xa và không yêu cầu tài khoản. Các kết nối mạng chỉ thực hiện khi được bật:

| Tính năng | Đích kết nối |
|---|---|
| Kiểm tra phiên bản mới | [GitHub Releases của kho bản mod](https://github.com/tuannghiak49-byte/smooth-minus-/releases) (có thể tắt trong *Cài đặt → Giới thiệu*) |
| Thời tiết | [Open-Meteo](https://open-meteo.com) (chỉ khi bạn chọn địa điểm) |
| Hoạt động GitHub / Lịch `.ics` / Giới hạn AI | Chỉ khi bạn tự nhập tên tài khoản hoặc đường dẫn |

## Tự biên dịch từ mã nguồn

Cài đặt [Rust](https://rustup.rs) và Visual Studio C++ Build Tools, sau đó chạy tại thư mục gốc:

```powershell
cargo build --release -p smooth-shell
```

File đầu ra nằm tại `targetelease\smooth.exe`.

## Giấy phép & Ghi công tác giả

- Mã nguồn gốc thuộc bản quyền của **fursonek** và **[Smooth contributors](https://github.com/fursonek/smooth)**, phát hành theo giấy phép **[GNU General Public License v3.0 (GPL-3.0-only)](LICENSE)**.
- Các bản chỉnh sửa trong kho này (từ tháng 12/2026) bởi **tuannghiak49-byte** tiếp tục tuân thủ và phát hành theo cùng giấy phép **[GNU GPL v3.0](LICENSE)**.
- Các crate `smooth-motion`, `smooth-shapes` và `smooth-compose` giữ nguyên giấy phép gốc MIT / Apache-2.0.
- Dữ liệu thời tiết được cung cấp bởi [Open-Meteo](https://open-meteo.com) theo giấy phép CC BY 4.0.
- Đây là dự án mã nguồn mở độc lập, không liên kết hoặc được bảo trợ bởi Microsoft. Windows là thương hiệu của Microsoft.
