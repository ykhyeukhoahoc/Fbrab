# 🐰 Fbrab — Ứng dụng Facebook siêu nhẹ cho Android

**Fbrab** là ứng dụng mạng xã hội siêu nhẹ được xây dựng với lõi **Rust** và khung **Tauri 2.0**, thiết kế tối ưu tốc độ tải, tiết kiệm dung lượng bộ nhớ và thích ứng linh hoạt với mọi kích thước màn hình từ điện thoại, máy tính bảng đến điện thoại gập.

---

## ✨ Tính năng nổi bật

* **Hiệu năng cao, dung lượng siêu nhẹ:** Lõi ứng dụng biên dịch bằng ngôn ngữ **Rust**, tối ưu kích thước file cài đặt và giảm thiểu mức tiêu thụ RAM so với ứng dụng truyền thống.
* **Giao diện thích ứng thông minh (Mobile / Tablet / Máy gập):** Tự động nhận diện kích thước màn hình khi xoay ngang hoặc đóng/mở máy gập để chuyển đổi mượt mà giữa giao diện di động (`m.facebook.com`) và giao diện màn hình lớn (`www.facebook.com`).
* **Hiển thị chuẩn toàn màn hình:** Tự động căn chỉnh vùng hiển thị an toàn, không bị đè lên thanh trạng thái (giờ, pin, thông báo hệ thống).
* **Cầu nối thông báo gốc:** Tích hợp lõi Rust theo dõi và đẩy thông báo mới trực tiếp ra thanh thông báo của Android.
* **Hỗ trợ phần cứng cho cuộc gọi:** Cấp sẵn quyền Camera, Micro và Âm thanh để sử dụng tính năng gọi thoại/video trên nền tảng web.
* **Trải nghiệm gọn gàng:** Tự động ẩn các biểu ngữ nhắc tải ứng dụng gốc gây vướng màn hình.

---

## 🛠️ Công nghệ sử dụng

| Thành phần | Công nghệ |
| :--- | :--- |
| **Lõi ứng dụng (Core)** | Rust |
| **Khung đóng gói Mobile** | Tauri 2.0 |
| **Tự động hóa biên dịch (CI/CD)** | GitHub Actions (xuất APK tự động cho chip ARM64) |

---

## 📥 Hướng dẫn tải và cài đặt (APK)

1. Chuyển sang thẻ **Actions** ở thanh menu phía trên của kho lưu trữ này.
2. Chọn tiến trình **Build Fbrab Android APK** mới nhất có dấu tích xanh (thành công).
3. Kéo xuống mục **Artifacts** ở cuối trang và bấm tải **Fbrab-Android-APK**.
4. Giải nén tệp `.zip` để lấy file `.apk` và cài đặt trực tiếp lên thiết bị Android của bạn.

---

## ⚠️ Lưu ý
* Vì ứng dụng được đóng gói bản thử nghiệm (Debug APK) tự động qua GitHub Actions, bạn cần bật quyền **"Cài đặt ứng dụng từ nguồn không xác định"** trên điện thoại khi cài đặt lần đầu.
