<p align="center"><img src="docs/images/banner.webp" width="100%" alt="Smooth - Thanh taskbar tùy biến cho Windows 11"></p>
<h1 align="center">Smooth (Bản tùy chỉnh / Unofficial Fork)</h1>
<p align="center">Bản mod dựa trên mã nguồn mở <a href="https://github.com/fursonek/smooth">fursonek/smooth</a> — thanh taskbar nổi dạng kính cho Windows 11 viết bằng Rust.</p>
<p align="center">
  <a href="https://github.com/tuannghiak49-byte/smooth-minus-/releases/latest"><strong>Tải xuống bản mới nhất</strong></a> ·
  <a href="CHANGELOG.md">Nhật ký thay đổi</a> ·
  <a href="https://github.com/fursonek/smooth">Dự án gốc (fursonek/smooth)</a>
</p>

> **Lưu ý về nguồn gốc & bản quyền:** Đây là bản tùy chỉnh không chính thức (fork) do `@tuannghiak49-byte` phát triển từ tháng 12/2026 dựa trên mã nguồn gốc **[Smooth 0.6.0](https://github.com/fursonek/smooth)** của **fursonek** và các cộng tác viên Smooth, tiếp tục phát hành theo giấy phép **GNU GPL v3.0**. Mọi lỗi phát sinh từ các tính năng tùy chỉnh của bản này vui lòng báo tại mục [Issues của kho này](https://github.com/tuannghiak49-byte/smooth-minus-/issues), không báo sang dự án gốc.

![Giao diện tối: Cài đặt nhanh, bảng chính và Start](docs/images/dark.jpg)

## Điểm khác biệt so với bản gốc 0.6.0

- **Đảo độc lập hiển thị pin thiết bị không dây (`Pin thiết bị`):**
  - Bật/tắt và kéo-thả sắp xếp vị trí trong **Cài đặt → Thanh ứng dụng → Các đảo**.
  - Tự ẩn gọn gàng khi chưa có thiết bị không dây nào kết nối và tự hiện lại theo thời gian thực ngay khi kết nối/ngắt thiết bị (`DeviceWatcher`).
  - Tự nhận diện loại thiết bị theo mã phần cứng Bluetooth chuẩn (**Tai nghe, Loa, Chuột, Bàn phím, Tay cầm chơi game, Thiết bị không dây**), đọc pin Bluetooth chính xác theo `ContainerId` và hỗ trợ tay cầm không dây XInput (Xbox).
  - Bấm vào đảo để mở pop-up xem chi tiết từng thiết bị đang kết nối gồm icon phân loại, tên, trạng thái, `%` pin và thanh pin trực quan (tự cảnh báo màu cam khi `≤ 25%` và đỏ khi `≤ 15%`).
- **Tự động căn thẳng hàng chuẩn từng pixel trên mọi màn hình & DPI:** Căn chỉnh quang học theo thông số font thực tế (DirectWrite), khóa chung đường chân chữ cho toàn bộ chữ trên thanh trạng thái và các đảo phụ, đồng bộ kích thước icon và tắt làm tròn lệch trục cho biểu tượng hệ thống.
- **Tùy chỉnh đổ bóng (0% – 100%):** Thanh trượt **Đổ bóng** trong **Cài đặt → Giao diện** (ngay dưới mục **Sắc độ**), áp dụng đồng bộ cho thanh taskbar, bảng kính, thẻ kéo từ Stash và hiệu ứng ảnh chụp màn hình bay vào viên thuốc; tự lưu vào `config.toml`.
- **Kéo-thả file lên taskbar trực quan hơn:** Rê file qua thanh ứng dụng có phản hồi phóng to/sáng icon; giữ **0,4 giây** trên biểu tượng ứng dụng đang mở (hoặc ứng dụng đã ghim đang ẩn dưới khay hệ thống như Zalo) sẽ tự bung cửa sổ hoặc mở khung xem trước nhiều cửa sổ.
- **Kết nối nhanh Bluetooth:** Trong **Cài đặt nhanh → Bluetooth**, bấm vào từng thiết bị sẽ mở rộng thẻ nút **Kết nối / Ngắt kết nối** trực tiếp kèm trạng thái **Đang kết nối… / Đang ngắt kết nối…** (hỗ trợ thiết bị âm thanh Bluetooth; thiết bị khác sẽ mở trang cài đặt Bluetooth của Windows).
- **Cài đặt 1 chạm & khởi động nhanh:** Kèm công cụ **`CaiDatSmooth.bat`** giúp cài đè từ bản gốc trong 1 cú bấm, tùy chọn khởi động nhanh qua Task Scheduler (bỏ độ trễ 10–15 giây lúc mở máy) và tự đối chiếu đúng đường dẫn `smooth.exe` khi bật *Khởi động cùng Windows*.
- **Tự cập nhật & ghi công bản mod đầy đủ (16 ngôn ngữ):** Nhận thông báo và cập nhật trực tiếp từ kho `tuannghiak49-byte/smooth-minus-` trong **Cài đặt → Giới thiệu**, hiển thị rõ mục **Bản mod & bản quyền** tự đổi ngôn ngữ theo giao diện.

## Tính năng cốt lõi (từ Smooth gốc)

Smooth thay thế thanh taskbar, Start menu, `Alt+Tab` và bảng Cài đặt nhanh bằng một file thực thi Rust gọn nhẹ, vẽ trực tiếp bằng Windows Compositor (không dùng trình duyệt nhúng, không chạy dịch vụ nền, không cần tài khoản).

- **Thanh đảo (Islands):** Ứng dụng, ngày giờ & thời tiết, RAM, CPU, ổ đĩa, mạng, giới hạn AI, GitHub, thời gian dùng máy, hình nền, pin thiết bị không dây, hiện màn hình nền — kéo thả để sắp xếp lại vị trí.
- **Viên thuốc (Pill) & Bảng chính:** Hiển thị nhạc đang phát kèm sóng âm, hẹn giờ/tập trung, sự kiện sắp tới, thông báo, mã OTP đăng nhập, ảnh chụp màn hình kéo-thả nhanh và Stash lưu tạm.
- **Bảng nhớ tạm (`Win+V`):** Xem trực tiếp văn bản, liên kết, mã màu, tệp và hình ảnh đã sao chép; hỗ trợ tìm kiếm và ghim mục dùng thường xuyên.
- **Cài đặt nhanh (`Win+A`):** Wi-Fi, Bluetooth, âm thanh theo từng ứng dụng, độ sáng (kể cả màn hình rời), chế độ nguồn, bộ chọn màu và khay hệ thống (System Tray).
- **An toàn cho taskbar gốc:** Lưu lại trạng thái taskbar trước khi ẩn và có tiến trình canh gác (`guard`) tự động khôi phục taskbar Windows nếu ứng dụng thoát hoặc gặp sự cố.

![Giao diện sáng: Thời tiết, bảng chính và Start](docs/images/light.jpg)

## Cài đặt & Sử dụng

Yêu cầu: **Windows 11 (x64)**.

### Cách 1: Cài đặt nhanh 1 chạm (Khuyên dùng)

1. Tải cả 2 file **`smooth.exe`** và **`CaiDatSmooth.bat`** tại [trang phát hành mới nhất](https://github.com/tuannghiak49-byte/smooth-minus-/releases/latest) vào chung một thư mục (mặc định là `Downloads`).
2. Bấm đúp **`CaiDatSmooth.bat`** và chọn:
   - **`[1]` Cài đặt / Cập nhật nhanh:** Tự đóng bản cũ (kể cả bản gốc `fursonek/smooth`), chép vào `%LOCALAPPDATA%\Programs\Smooth\smooth.exe`, cập nhật lối tắt và giữ nguyên toàn bộ cấu hình cũ.
   - **`[2]` Cài đặt + Khởi động nhanh:** Cài xong tự đăng ký tác vụ trên Task Scheduler để bỏ độ trễ 10–15 giây lúc khởi động Windows (cần bấm **Yes** ở hộp thoại UAC).
   - **`[3]` Khôi phục taskbar Windows gốc** / **`[4]` Gỡ cài đặt hoàn toàn** khi cần.

### Cách 2: Chạy trực tiếp hoặc dùng dòng lệnh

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

### Cập nhật phiên bản mới

Nếu bạn đã cài từ bản `0.6.1` trở lên, chỉ cần mở **Cài đặt → Giới thiệu → Tìm kiếm phiên bản mới** để tải và cập nhật trực tiếp ngay trong ứng dụng.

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

File đầu ra nằm tại `target\release\smooth.exe`.

## Giấy phép & Ghi công tác giả

- Mã nguồn gốc thuộc bản quyền của **fursonek** và **[Smooth contributors](https://github.com/fursonek/smooth)**, phát hành theo giấy phép **[GNU General Public License v3.0 (GPL-3.0-only)](LICENSE)**.
- Các bản chỉnh sửa trong kho này (từ tháng 12/2026) bởi **tuannghiak49-byte** tiếp tục tuân thủ và phát hành theo cùng giấy phép **[GNU GPL v3.0](LICENSE)**.
- Các crate `smooth-motion`, `smooth-shapes` và `smooth-compose` giữ nguyên giấy phép gốc MIT / Apache-2.0.
- Dữ liệu thời tiết được cung cấp bởi [Open-Meteo](https://open-meteo.com) theo giấy phép CC BY 4.0.
- Đây là dự án mã nguồn mở độc lập, không liên kết hoặc được bảo trợ bởi Microsoft. Windows là thương hiệu của Microsoft.
