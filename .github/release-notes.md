## Thôi Xao

Bộ tra từ điển và dịch thuật chạy hoàn toàn ngoại tuyến.

### Có gì mới ở v1.5.5

- **Đổi phím xác nhận câu sang `Enter`, xuống dòng trong câu bằng `Shift+Enter`**: khi con trỏ ở trong ô bản dịch, bấm `Enter` xác nhận câu đang sửa và chuyển sang câu chưa xác nhận kế tiếp; bấm `Shift+Enter` xuống dòng ngay trong câu mà không tách câu.
- **Bảo vệ điều hướng ngoài ô bản dịch và bộ gõ tiếng Việt (IME)**: `Enter` trần chỉ bắn khi tiêu điểm nằm trong ô bản dịch, không cướp phím trên nút bấm, thẻ Thư viện, Chế độ đọc, thanh TM/Glossary hay các ô nhập khác; chốt IME (`isComposing` và `keyCode === 229`) áp dụng cho cả lúc gõ lẫn màn bắt phím tắt.
- **Lưu ý cho người dùng đã tự gán phím trước đó**: cấu hình phím tắt đã lưu riêng không bị tự động xoá; nếu trước đây từng gán `Shift+Enter` cho *Xác nhận câu đang sửa*, mở **Cài đặt → Phím tắt** và bấm **Về mặc định** để chuyển sang `Enter`.

### Bản cài này không được ký số

Bản `.dmg` (macOS) và `.msi` (Windows) **không được ký số và không được notarize**. Dự án phi lợi nhuận, mã nguồn mở GPL-3.0-or-later, không trả phí cho chứng chỉ nhà phát triển của Apple hay chứng chỉ ký mã của Windows.

Vì vậy hệ điều hành sẽ cảnh báo khi mở lần đầu: Gatekeeper trên macOS ("Apple could not verify … is free of malware"), SmartScreen trên Windows ("Windows đã bảo vệ PC của bạn"). Cảnh báo này đến từ việc thiếu chữ ký, không phải từ nội dung tệp. Hướng dẫn từng bước kèm ảnh chụp màn hình: [INSTALL.md](https://github.com/vannamhh/ThoiXao/blob/master/INSTALL.md). Mục kiểm tra SHA-256 bên dưới đối chiếu được tệp tải về.

### Gói gì

- **macOS**: một `.dmg` universal, chạy trên cả Apple Silicon lẫn Intel.
- **Windows**: một `.msi` có nhúng sẵn WebView2, cài được khi không có mạng.
- **Từ điển** nằm sẵn trong bản cài. Ứng dụng không tải thêm gì sau khi cài.
