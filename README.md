# Smooth Minus

**Smooth Minus** là phiên bản tùy biến và mở rộng từ dự án mã nguồn mở **Smooth 0.6.0** của [fursonek](https://github.com/fursonek/smooth), được viết bằng ngôn ngữ **Rust** dành cho Windows. Ứng dụng thay thế thanh tác vụ mặc định bằng các đảo kính nổi hiện đại cùng một **Viên thuốc trung tâm (Dynamic Island / Pill)** thích ứng theo thời gian thực.

---

## ✨ Tính năng nổi bật

### 1. Thông báo cuộc gọi đến trên đảo chính (Pill)

* **Hỗ trợ ứng dụng máy tính:** Tự động bắt tức thì hộp gọi nổi của **Zalo PC** (đọc trực tiếp tên người gọi và trạng thái qua Windows UI Automation) cùng các ứng dụng gọi điện phổ biến như Teams, WhatsApp, Viber, Discord, Telegram…
* **Hỗ trợ cuộc gọi trên trình duyệt web:** Nhận diện cuộc gọi **Facebook / Messenger** trên Microsoft Edge, Google Chrome, Brave, Firefox, Cốc Cốc…; giữ ổn định thông báo suốt thời gian đổ chuông.
* **Tương tác & đồng bộ thông minh:** Hiển thị ảnh đại diện người gọi bo tròn kèm huy hiệu điện thoại xanh, nút **Mở** chuyển thẳng tới đúng cửa sổ đang gọi, và tự động ẩn khi bạn bấm **Chấp nhận / Từ chối**, đầu bên kia ngắt máy, micro/camera kích hoạt hoặc nhạc chuông dừng phát.
* Có công tắc bật/tắt **Cuộc gọi đến** tại **Cài đặt → Thông báo** (tôn trọng chế độ *Không làm phiền* và *Tập trung*).

### 2. Giao diện kính thế hệ mới (Glass Style)

* **3 chất liệu kính** trong **Cài đặt → Giao diện**:
  * **Kính lỏng (`Liquid`):** Độ trong sâu trên cả nền Tối và nền Sáng, tăng độ sống động màu sắc nền xuyên qua kính, kết hợp lớp phản quang vòm đỉnh, viền khúc xạ 4 điểm và viền vát trong 3D.
  * **Kính mờ (`Frosted`):** Độ trong cân bằng, ánh sáng dịu và viền kính sáng đều kiểu Acrylic.
  * **Cổ điển (`Classic`):** Giao diện nhẹ nhàng, độ đục cao.
* **Tùy chỉnh chi tiết:** Thanh trượt **Sắc độ**, **Phản quang** và **Đổ bóng** (`0% – 100%`) chạy thuần GPU qua Windows Compositor; tự động xả bộ đệm DWM (`HostBackdropBrush`) hai pha chống đọng bóng đen khi thu nhỏ cửa sổ.

### 3. Hệ thống đảo thông tin & tiện ích

* **Icon pin Windows 11 mới:** Vẽ vector Direct2D sắc nét trên mọi DPI, co giãn mượt theo từng `%`, tự đổi màu theo trạng thái (Đang sạc xanh lá + tia sét, Tiết kiệm pin vàng cam, Pin yếu đỏ, Cắm nguồn không sạc có phích cắm).
* **Đảo Pin thiết bị không dây:** Tự động phát hiện và hiển thị pin thời gian thực của tai nghe, loa, chuột, bàn phím Bluetooth và tay cầm XInput (Xbox), kèm cảnh báo pin yếu.
* **Tùy chỉnh định dạng Ngày/tháng/năm:** Chọn giữa **Gọn**, **DD/MM/YYYY** hoặc **Đầy đủ** tại **Cài đặt → Chung**.
* **Kéo-thả tệp lên taskbar:** Rê tệp qua biểu tượng ứng dụng để phóng to phản hồi và tự động bung cửa sổ (hỗ trợ cả ứng dụng đang ẩn dưới khay hệ thống).
* **Kết nối nhanh Bluetooth:** Bấm trực tiếp vào từng thiết bị trong **Cài đặt nhanh → Bluetooth** để kết nối / ngắt kết nối ngay lập tức.
* **Đa ngôn ngữ & Tự động cập nhật:** Hỗ trợ đầy đủ **16 ngôn ngữ** (bao gồm Tiếng Việt) và tự kiểm tra cập nhật trực tiếp từ kho `tuannghiak49-byte/smooth-minus-`.

---

## 💻 Yêu cầu hệ thống

* **Windows 11** (khuyên dùng để có đầy đủ hiệu ứng kính `Trực tiếp / Live`) hoặc **Windows 10 x64 (22H2 trở lên)**.
* Không yêu cầu tài khoản, không thu thập dữ liệu — toàn bộ cấu hình và dữ liệu cá nhân lưu cục bộ tại `%LOCALAPPDATA%\Smooth`.

---

## 📦 Cài đặt & Sử dụng

### Cách 1: Cài đặt 1 chạm (Khuyên dùng)

1. Tải cả 2 tệp **`smooth.exe`** và **`CaiDatSmooth.bat`** tại mục [Releases](https://github.com/tuannghiak49-byte/smooth-minus-/releases) vào chung một thư mục.
2. Bấm đúp **`CaiDatSmooth.bat`** và chọn:
   * **`[1]`** — Cài đặt chuẩn.
   * **`[2]`** — Cài đặt + Khởi động nhanh cùng Windows (bỏ độ trễ 10–15 giây qua Task Scheduler).

### Cách 2: Chạy trực tiếp không cần cài

* Tải **`smooth.exe`** và mở trực tiếp.
* Chạy với tham số `smooth.exe --try` nếu muốn dùng thử bên cạnh thanh taskbar gốc của Windows.
* *(Nếu Windows SmartScreen hiện cảnh báo xanh ở lần đầu mở, chọn **More info** → **Run anyway**.)*

### Cách cập nhật từ bản cũ

* Mở **Cài đặt → Giới thiệu → Tìm kiếm phiên bản mới** để tải và nâng cấp trực tiếp ngay trong ứng dụng.

---

## 🛠️ Biên dịch từ mã nguồn

Yêu cầu đã cài đặt [Rust](https://rustup.rs/) (toolchain `stable-x86_64-pc-windows-msvc`):

```bash
# Kiểm tra định dạng, clippy và chạy test
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace

# Biên dịch bản phát hành (Release)
cargo build --release -p smooth-shell
```

Tệp thực thi sau khi biên dịch nằm tại `target/release/smooth.exe`.

---

## 🙏 Ghi nhận & Bản quyền

* Dựa trên mã nguồn gốc **Smooth 0.6.0** của **[fursonek](https://github.com/fursonek/smooth)**.
* Tùy chỉnh và phát triển tiếp bởi **[tuannghiak49-byte](https://github.com/tuannghiak49-byte/smooth-minus-)**.
* Phát hành theo giấy phép phần mềm tự do **GPL-3.0**. Dự án độc lập, không liên kết với Microsoft.