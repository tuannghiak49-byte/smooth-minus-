# Lịch sử thay đổi (Changelog)

Mọi thay đổi quan trọng của **Smooth Minus** đều được ghi nhận tại đây.

---

## \[1.1.0\] - 2026-12-31

### Tính năng mới

* **Thông báo cuộc gọi đến trên đảo chính (`Pill::Call`):**
  * Hiển thị ảnh đại diện người gọi bo tròn kèm huy hiệu điện thoại xanh, tên người gọi, trạng thái cuộc gọi, nút **Mở** và nút **Đóng (`×`)**.
  * Tự động bắt hộp gọi nổi của **Zalo PC** qua Windows UI Automation cùng các ứng dụng gọi điện desktop khác (Teams, WhatsApp, Viber, Discord, Telegram…).
  * Nhận diện cuộc gọi **Facebook / Messenger** trên trình duyệt web (Edge, Chrome, Brave, Firefox, Cốc Cốc…), giữ ổn định trên đảo chính suốt thời gian đổ chuông.
  * Tự động ẩn đảo cuộc gọi khi bấm **Chấp nhận / Từ chối** trực tiếp trên web, khi đầu bên kia ngắt máy, khi micro/camera được kích hoạt hoặc khi nhạc chuông trình duyệt dừng phát.
  * Thêm công tắc bật/tắt **Cuộc gọi đến** (16 ngôn ngữ) tại **Cài đặt → Thông báo**.

### Sửa lỗi & Cải thiện

* **Sửa lỗi đọng bóng đen trên nền kính DWM (`Glass Live`):** Áp dụng cơ chế làm mới `HostBackdropBrush` hai pha sau khi thu nhỏ/ẩn cửa sổ ứng dụng tối màu (như Adobe Premiere), giữ nền kính luôn trong sạch.
* **Sửa lỗi mở nhầm ứng dụng khi bấm cuộc gọi web:** Khóa phạm vi tìm cửa sổ theo đúng trình duyệt/ứng dụng đang gọi để không nhảy nhầm sang Zalo khi bấm cuộc gọi Messenger web.

---

## \[1.0.4\] - 2026-12-30

### Thay đổi & Cải thiện

* Chính thức đổi tên hiển thị giao diện ứng dụng thành **Smooth Minus** (dựa trên bản gốc **Smooth 0.6.0** của fursonek).
* Thay thế icon pin font cũ bằng **icon pin vector Direct2D chuẩn Windows 11 mới** (co giãn mượt theo từng `%`, hỗ trợ đầy đủ màu trạng thái Đang sạc, Tiết kiệm pin, Pin yếu và Cắm nguồn không sạc).
* Sửa lỗi nhỏ và tinh chỉnh lại giao diện tổng thể.

---

## \[1.0.3\] - 2026-12-29

### Tính năng mới

* Nâng cấp hiệu ứng kính với 3 chất liệu **Chất liệu kính** trong **Cài đặt → Giao diện**: **Kính lỏng (`Liquid`)**, **Kính mờ (`Frosted`)** và **Cổ điển (`Classic`)**.
* Bổ sung thanh trượt **Phản quang (`0% – 100%`)** và viền kính siêu mảnh đồng bộ cho các thẻ con bên trong.

---

## \[1.0.2\] - 2026-12-29

### Tính năng mới

* Bổ sung tùy chọn **Định dạng ngày** trên thanh trạng thái tại **Cài đặt → Chung**: **Gọn** (`T3 29`), **DD/MM/YYYY** (`29/12/2026`) và **Đầy đủ** (`T3, 29/12/2026`).

---

## \[1.0.1\] - 2026-12-28

### Tính năng mới

* Thêm **đảo Pin thiết bị không dây** độc lập: tự động ẩn/hiện qua `DeviceWatcher`, nhận diện loại thiết bị Bluetooth (tai nghe, loa, chuột, bàn phím, tay cầm) và tay cầm không dây XInput (Xbox), kèm cảnh báo pin yếu.
* Bổ sung mục **Bản mod & bản quyền** (đủ 16 ngôn ngữ) tại **Cài đặt → Giới thiệu**.

---

## \[0.6.1 – 0.6.3\] - 2026-12

### Tính năng mới & Cải thiện

* Căn chỉnh thẳng hàng chuẩn từng pixel cho thanh trạng thái và toàn bộ các đảo phụ trên mọi độ phân giải & DPI.
* Bổ sung thanh trượt **Đổ bóng (`0% – 100%`)** áp dụng đồng bộ cho thanh taskbar, bảng kính và hiệu ứng kéo-thả.
* Hỗ trợ **kéo-thả tệp lên taskbar** để tự động bung cửa sổ ứng dụng (kể cả app đang ẩn dưới khay hệ thống).
* Thêm thẻ **Kết nối / Ngắt kết nối nhanh Bluetooth** trực tiếp trong **Cài đặt nhanh → Bluetooth**.
* Tích hợp tự động kiểm tra & cập nhật từ kho `tuannghiak49-byte/smooth-minus-` và bổ sung công cụ cài đặt nhanh **`CaiDatSmooth.bat`**.

---

## \[0.6.0\] - Bản gốc

* Phiên bản gốc **Smooth 0.6.0** phát triển bởi **fursonek**.