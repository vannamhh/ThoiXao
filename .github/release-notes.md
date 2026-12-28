## Thôi Xao

Bộ tra từ điển và dịch thuật chạy hoàn toàn ngoại tuyến.

### Có gì mới ở v1.5.7

- **Màn Xem trước lượt nhập gọn lại, việc chính nổi rõ**: tên Tác phẩm, ngôn ngữ và văn bản luôn mở. Link hoặc tệp nguồn, bảng mã, luật làm sạch, cách tách Chương và xuất xứ nằm mỗi thứ một dòng, bấm để mở. Dòng nào có lỗi, hoặc bảng mã đoán chưa chắc, thì tự mở.
- **Nút Nhập luôn nằm ở chân màn hình**. Khi còn link hoặc tệp hỏng, chân màn ghi rõ có mấy mục hỏng và cách gỡ.
- **Các khối văn bản của trang web không còn dòng nhãn *Đoán là nội dung* / *Nội dung***. Trạng thái đọc ở vạch màu bên lề. Nút *Loại khối này* và *Giữ từ đây* đứng cạnh khối đang chọn.
- **Gõ để tra từ ngay trong panel Tra cứu**: tab Từ điển có ô gõ nhận chữ Hán, pinyin, tiếng Việt và tiếng Anh.
- **Gõ trong bảng lệnh (`Ctrl+K`, trên macOS là `⌘K`) để tra từ không còn khựng** giữa các phím.
- **Lưu ý khi muốn quay lại bản cũ**: Tác phẩm đã mở bằng v1.5.6 trở lên sẽ không mở được bằng v1.5.5 trở về trước. Bản cũ báo lỗi và không thay đổi gì trong Tác phẩm. Nếu đang dùng v1.5.5 trở về trước và có thể cần quay lại, hãy sao lưu thư mục Tác phẩm trước khi cập nhật.

### Bản cài này không được ký số

Bản `.dmg` (macOS) và `.msi` (Windows) **không được ký số và không được notarize**. Dự án phi lợi nhuận, mã nguồn mở GPL-3.0-or-later, không trả phí cho chứng chỉ nhà phát triển của Apple hay chứng chỉ ký mã của Windows.

Vì vậy hệ điều hành sẽ cảnh báo khi mở lần đầu: Gatekeeper trên macOS ("Apple could not verify … is free of malware"), SmartScreen trên Windows ("Windows đã bảo vệ PC của bạn"). Cảnh báo này đến từ việc thiếu chữ ký, không phải từ nội dung tệp. Hướng dẫn từng bước kèm ảnh chụp màn hình: [INSTALL.md](https://github.com/vannamhh/ThoiXao/blob/master/INSTALL.md). Mục kiểm tra SHA-256 bên dưới đối chiếu được tệp tải về.

### Gói gì

- **macOS**: một `.dmg` universal, chạy trên cả Apple Silicon lẫn Intel.
- **Windows**: một `.msi` có nhúng sẵn WebView2, cài được khi không có mạng.
- **Từ điển** nằm sẵn trong bản cài. Ứng dụng không tải thêm gì sau khi cài.
