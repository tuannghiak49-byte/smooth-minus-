# Nhật ký thay đổi (Changelog)

Mọi thay đổi đáng chú ý của **Smooth Minus** (bản fork không chính thức từ [fursonek/smooth](https://github.com/fursonek/smooth)) đều được ghi lại tại đây.

## [1.1.0] - 2026-12-31

### Tính năng mới
- **Thông báo cuộc gọi đến trên đảo chính (Pill):**
  - Hiển thị ảnh đại diện người gọi bo tròn kèm huy hiệu điện thoại xanh lá, tên người gọi, dòng trạng thái cuộc gọi, nút **Mở** để chuyển thẳng đến đúng cửa sổ đang đổ chuông và nút **Đóng (`×`)**.
  - **Hỗ trợ ứng dụng máy tính:** Tự động bắt hộp gọi nổi của **Zalo PC** (đọc trực tiếp tên người gọi và trạng thái qua Windows UI Automation) cùng các ứng dụng gọi điện như Teams, WhatsApp, Viber, Discord, Telegram…
  - **Hỗ trợ cuộc gọi trên trình duyệt web:** Nhận diện cuộc gọi **Facebook / Messenger** trên Microsoft Edge, Google Chrome, Brave, Firefox, Cốc Cốc, Opera, Vivaldi, Arc; giữ ổn định thông báo trên đảo chính suốt thời gian đổ chuông (không còn tự tắt sau 5 giây khi banner Windows tự ẩn).
  - **Tự động ẩn khi cuộc gọi kết thúc hoặc đã trả lời:** Kết hợp 4 cơ chế đồng bộ — theo dõi hộp thoại *Cuộc gọi nhỡ / Gọi lại* trong trình duyệt, phát hiện cửa sổ cuộc gọi mới mở khi bấm *Chấp nhận*, nhận biết khi micro/camera được bật cho ứng dụng/trình duyệt gọi, và theo dõi phiên nhạc chuông WASAPI.
  - Bổ sung công tắc bật/tắt **Cuộc gọi đến** trong **Cài đặt → Thông báo** (tôn trọng chế độ *Không làm phiền* và *Tập trung*).

### Cải thiện & Sửa lỗi
- **Khắc phục triệt để lỗi đọng bóng đen DWM trên nền kính trực tiếp (`Live`):** Áp dụng cơ chế làm mới `HostBackdropBrush` hai pha (`detach_backdrop` → `restore_backdrop`) sau khi thu nhỏ hoặc ẩn cửa sổ, giúp nền kính thanh taskbar luôn trong sạch, không còn lưu vệt mờ cũ phía sau.
- **Mở đúng cửa sổ cuộc gọi web:** Khóa phạm vi tìm cửa sổ trong `find_call_window` theo đúng trình duyệt phát sinh cuộc gọi, sửa lỗi bấm vào thông báo cuộc gọi Messenger web nhưng lại nhảy sang cửa sổ Zalo.

## [1.0.4] - 2026-12-30

### Cải thiện & Sửa lỗi
- Hoàn thiện nhận diện thương hiệu **Smooth Minus** trên giao diện Cài đặt, màn hình Cập nhật và Giới thiệu.
- Tinh chỉnh giao diện tổng thể, bố cục đảo và cải thiện độ ổn định khi sử dụng hằng ngày.

## [1.0.3] - 2026-12-30

### Tính năng mới
- **Nâng cấp hiệu ứng kính trong suốt (Glass):** Bổ sung mục **Chất liệu kính** trong **Cài đặt → Giao diện** với 3 lựa chọn: **Kính lỏng (`Liquid`)**, **Kính mờ (`Frosted`)** và **Cổ điển (`Classic`)**.
- Bổ sung thanh trượt **Phản quang (`0% – 100%`)** tùy chỉnh độ sáng viền khúc xạ và ánh phản chiếu trên bề mặt kính.

## [1.0.2] - 2026-12-30

### Tính năng mới
- **Tùy chọn định dạng ngày trên thanh trạng thái:** Thêm mục **Định dạng ngày** trong **Cài đặt → Chung** cho phép chuyển đổi giữa **Gọn**, **`DD/MM/YYYY`** và **Đầy đủ** (hiển thị cả thứ và ngày/tháng/năm).

### Cải thiện
- Cải thiện khả năng đọc mức pin cho thiết bị ngoại vi và tay cầm không dây.

## [1.0.1] - 2026-12-30

### Tính năng mới
- **Đảo phụ Pin thiết bị (`Pin thiết bị`):** Bổ sung đảo hiển thị phần trăm pin trực tiếp trên thanh taskbar cùng bảng chi tiết cho các thiết bị không dây kết nối với máy tính (bàn phím cơ không dây, chuột, tai nghe, loa Bluetooth…).
- **Màn hình Giới thiệu bản địa hóa:** Hiển thị rõ thông tin ghi công tác giả gốc **fursonek** (Smooth 0.6.0) và liên kết kho tùy chỉnh `tuannghiak49-byte/smooth-minus-` trong **Cài đặt → Giới thiệu**.

## [0.6.3] - 2026-12-30

### Tính năng mới
- Ra mắt bộ cài đặt nhanh một chạm **`CaiDatSmooth.bat`** hỗ trợ người dùng phổ thông cài đặt và cập nhật dễ dàng.

### Cải thiện & Sửa lỗi
- Tự động căn giữa thanh taskbar chuẩn xác trên nhiều độ phân giải và tỷ lệ hiển thị (DPI) khác nhau.
- Sửa lỗi căn chỉnh từng pixel và khắc phục vấn đề phát hiện khởi động cùng Windows.

## [0.6.2] - 2026-12-30

### Tính năng mới
- **Tùy chỉnh độ đổ bóng (`0% – 100%`):** Thêm thanh trượt **Đổ bóng** trong **Cài đặt → Giao diện**, áp dụng trực tiếp khi kéo và lưu vào `config.toml`.
- **Tự động kiểm tra cập nhật:** Chuyển nguồn cập nhật trong **Cài đặt → Giới thiệu** về kho `tuannghiak49-byte/smooth-minus-`.

### Cải thiện
- Cải thiện phản hồi kết nối Bluetooth và độ ổn định khi kéo-thả tệp qua thanh taskbar.

## [0.6.1] - 2026-12-30

### Tính năng mới
- **Kéo-thả file lên taskbar:** Giữ file đang kéo lên biểu tượng ứng dụng đang mở khoảng **0,4 giây** để tự động đưa cửa sổ ứng dụng lên trước mặt hoặc mở khung xem trước nhiều cửa sổ.
- **Kết nối nhanh Bluetooth:** Bấm vào từng thiết bị trong **Cài đặt nhanh → Bluetooth** để mở rộng thẻ và bấm **Kết nối / Ngắt kết nối** trực tiếp.

### Cải thiện & Sửa lỗi
- Căn thẳng hàng thời tiết, nhiệt độ, ngày tháng, đồng hồ và `%` pin trên thanh trạng thái (`bar.rs`).

## [0.6.0] - Bản gốc (fursonek/smooth)

- Mã nguồn nền tảng từ dự án mã nguồn mở **[fursonek/smooth](https://github.com/fursonek/smooth)** phát hành theo giấy phép **GNU GPL v3.0**.
