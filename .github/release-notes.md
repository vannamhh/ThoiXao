## Thôi Xao

Bộ tra từ điển và dịch thuật chạy hoàn toàn ngoại tuyến.

### Có gì mới ở v1.5.6

- **Đổi Tác phẩm không còn mang theo dữ liệu của Tác phẩm cũ**: dải thêm nhanh Glossary tự đóng khi mở Tác phẩm khác. Trước đây, bấm *Lưu* ở dải còn mở có thể ghi đè một thuật ngữ của Tác phẩm mới. Màn Xuất trở về phạm vi cả Tác phẩm, và panel AI hiện đúng nhà cung cấp, mô hình của Tác phẩm đang mở.
- **Giữ chữ đang gõ trong ô bản dịch** khi một lượt ghi khác chạm cùng câu.
- **Gạch chân soát lỗi và quy ước chữ**: bấm vào gạch chân hoặc nhấn `F8` nay mở được dải gợi ý ở cả câu vừa gõ và đã lưu.
- **Tra từ từ bảng lệnh (`Ctrl+K`, trên macOS là `⌘K`)**: nhấn `Enter` luôn đưa panel Tra cứu ra màn hình, kể cả khi panel đang ẩn hoặc bạn đang ở Thư viện, Chế độ đọc.
- **Xuất `.md` và `.txt`** khi chưa có gì để ghi nay báo lỗi, không còn ghi tệp rỗng đè lên tệp cũ cùng tên.
- **Danh sách mô hình AI trong Cài đặt** có ô lọc và hiện 10 dòng đầu.
- **Glossary** nhớ lượt quét ứng viên còn dở sau khi thoát ứng dụng.
- **Lưu ý khi muốn quay lại bản cũ**: Tác phẩm đã mở bằng v1.5.6 sẽ không mở được bằng v1.5.5 trở về trước. Bản cũ báo lỗi và không thay đổi gì trong Tác phẩm. Nếu có thể cần quay lại, hãy sao lưu thư mục Tác phẩm trước khi cập nhật.

### Bản cài này không được ký số

Bản `.dmg` (macOS) và `.msi` (Windows) **không được ký số và không được notarize**. Dự án phi lợi nhuận, mã nguồn mở GPL-3.0-or-later, không trả phí cho chứng chỉ nhà phát triển của Apple hay chứng chỉ ký mã của Windows.

Vì vậy hệ điều hành sẽ cảnh báo khi mở lần đầu: Gatekeeper trên macOS ("Apple could not verify … is free of malware"), SmartScreen trên Windows ("Windows đã bảo vệ PC của bạn"). Cảnh báo này đến từ việc thiếu chữ ký, không phải từ nội dung tệp. Hướng dẫn từng bước kèm ảnh chụp màn hình: [INSTALL.md](https://github.com/vannamhh/ThoiXao/blob/master/INSTALL.md). Mục kiểm tra SHA-256 bên dưới đối chiếu được tệp tải về.

### Gói gì

- **macOS**: một `.dmg` universal, chạy trên cả Apple Silicon lẫn Intel.
- **Windows**: một `.msi` có nhúng sẵn WebView2, cài được khi không có mạng.
- **Từ điển** nằm sẵn trong bản cài. Ứng dụng không tải thêm gì sau khi cài.
