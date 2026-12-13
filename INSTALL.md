# Cài đặt Thôi Xao

## Bản cài này không được ký số

Bản `.dmg` (macOS) và `.msi` (Windows) **không được ký số và không được notarize**. Thôi Xao là dự án phi lợi nhuận, mã nguồn mở GPL-3.0-or-later; chứng chỉ nhà phát triển của Apple (để ký và notarize) và chứng chỉ ký mã của Windows đều tốn phí hằng năm, và dự án không có kinh phí cho chúng.

Vì vậy hệ điều hành sẽ cảnh báo ở lần mở đầu: Gatekeeper trên macOS, SmartScreen trên Windows. Cảnh báo đến từ việc thiếu chữ ký, không phải từ nội dung tệp. Để biết tệp bạn tải về đúng là tệp do GitHub Actions dựng, hãy đối chiếu SHA-256 (bước đầu của mỗi phần dưới đây) trước khi mở.

Hướng dẫn không bao giờ yêu cầu bạn tắt Gatekeeper hay SmartScreen cho toàn máy; mỗi bước chỉ cho phép đúng một ứng dụng này.

Vì bản cài không được ký số nên ứng dụng không tự cập nhật; nó chỉ kiểm tra khi bạn bấm ở Cài đặt → Cập nhật, rồi báo có bản mới để bạn tự tải và đối chiếu checksum.

Tải bản cài từ trang Releases của dự án: <https://github.com/vannamhh/ThoiXao/releases>. Tên tệp trong lệnh dưới đây là của bản `1.5.3`, ảnh chụp từ bản `0.1.0`; bản sau đổi số phiên bản.

## macOS

Tên tệp: `thoixao_1.5.3_universal.dmg` (chạy trên cả Apple Silicon lẫn Intel). Ảnh chụp trên macOS 15.8.2, máy Intel; trên máy Apple Silicon chưa được kiểm tra. Nếu macOS báo ứng dụng "is damaged and can't be opened" (đã hỏng và không thể mở), đừng tìm cách lách: hãy báo trên trang Issues của dự án. Nếu macOS của bạn dùng tiếng Việt, tên nút sẽ là bản tiếng Việt ghi trong ngoặc.

### Bước 1. Đối chiếu SHA-256

Tải cả `thoixao_1.5.3_universal.dmg` và `SHA256SUMS.txt` về cùng một thư mục. Mở Terminal, vào thư mục đó và chạy:

```sh
shasum -a 256 thoixao_1.5.3_universal.dmg
shasum -a 256 -c --ignore-missing SHA256SUMS.txt
```

Dòng thứ hai phải in `thoixao_1.5.3_universal.dmg: OK`. Hoa thường trong hash không quan trọng.

![Terminal chạy lệnh đối chiếu SHA-256 trên macOS](install-guide/macos-00-kiem-checksum.png)

Nếu kết quả lệch (không phải `OK`): đừng mở tệp, hãy xoá và tải lại. Tải lại vẫn lệch thì báo trên trang Issues của dự án, kèm tên tệp và hash bạn thấy.

### Bước 2. Mở tệp .dmg và kéo vào Applications

Nháy đúp `thoixao_1.5.3_universal.dmg`, rồi kéo biểu tượng Thôi Xao vào thư mục Applications.

![Cửa sổ .dmg đang mở](install-guide/macos-01-mo-dmg.png)

### Bước 3. Mở ứng dụng và gặp hộp thoại chặn

Mở Thôi Xao từ Applications. macOS hiện hộp thoại "“Thôi Xao.app” Not Opened". Đây là Gatekeeper. Nhấn **Done**, không chọn Move to Bin.

![Hộp thoại Gatekeeper chặn lần mở đầu](install-guide/macos-02-gatekeeper-chan.png)

### Bước 4. Cho phép ứng dụng

**macOS 15 trở lên (đã chụp ảnh):** mở **System Settings** (Cài đặt hệ thống) → **Privacy & Security** (Quyền riêng tư & Bảo mật), cuộn xuống phần Security, nhấn **Open Anyway** (Vẫn mở) cạnh dòng nói Thôi Xao bị chặn.

![Privacy & Security hiện nút Open Anyway](install-guide/macos-03-quyen-rieng-tu-bao-mat.png)

Hộp thoại xác nhận "Open “Thôi Xao.app”?" hiện ra; nhấn **Open Anyway** và nhập mật khẩu máy khi được hỏi.

![Hộp thoại xác nhận Open Anyway](install-guide/macos-04-xac-nhan-open-anyway.png)

**macOS 14 trở xuống (chưa có ảnh):** nhấn chuột phải (hoặc Control + nhấn) vào Thôi Xao trong Applications, chọn **Mở** (Open), rồi nhấn **Mở** trong hộp thoại. Nhánh này chưa được chụp ảnh vì chưa có máy macOS cũ để đo.

### Bước 5. Cửa sổ Thôi Xao đầu tiên

Sau bước trên, Thôi Xao mở. Những lần sau mở bình thường, không còn cảnh báo.

![Cửa sổ Thôi Xao đầu tiên](install-guide/macos-05-auratranslate-da-mo.png)

## Windows

Tên tệp: `thoixao_1.5.3_x64_en-US.msi` (có nhúng sẵn WebView2, cài được khi không có mạng).

### Bước 1. Tải về và giữ tệp

Tải `thoixao_1.5.3_x64_en-US.msi` và `SHA256SUMS.txt` bằng Edge hoặc Chrome. Trình duyệt có thể báo tệp "không thường được tải xuống"; mở menu của mục tải và chọn **Keep** (Giữ), nếu được hỏi thì chọn **Keep anyway**. Bước này chưa có ảnh; ảnh sẽ được thêm từ bản phát hành đầu tiên.

### Bước 2. Đối chiếu SHA-256

Mở PowerShell trong thư mục chứa tệp và chạy:

```powershell
Get-FileHash .\thoixao_1.5.3_x64_en-US.msi -Algorithm SHA256
```

So hash in ra với dòng của `thoixao_1.5.3_x64_en-US.msi` trong `SHA256SUMS.txt`. Hoa thường trong hash không quan trọng.

![PowerShell chạy Get-FileHash](install-guide/windows-00-kiem-checksum.png)

Nếu hai hash lệch: đừng mở tệp, hãy xoá và tải lại. Tải lại vẫn lệch thì báo trên trang Issues của dự án, kèm tên tệp và hash bạn thấy.

### Bước 3. Vượt cảnh báo SmartScreen

Nháy đúp tệp `.msi`. Windows hiện "Windows protected your PC" (Windows đã bảo vệ PC của bạn). Nhấn **More info**.

![Cảnh báo SmartScreen](install-guide/windows-02-smartscreen.png)

Nút **Run anyway** xuất hiện; nhấn nó.

![SmartScreen sau More info, có nút Run anyway](install-guide/windows-03-smartscreen-run-anyway.png)

### Bước 4. Trình cài đặt

Trình cài đặt mở ở màn hình chào. Nhấn **Next**.

![Màn hình chào của trình cài](install-guide/windows-04-trinh-cai-chao.png)

Chọn thư mục cài (mặc định dùng được) rồi nhấn **Next**.

![Chọn thư mục cài](install-guide/windows-05-thu-muc-cai.png)

Nhấn **Install**.

![Sẵn sàng cài](install-guide/windows-06-san-sang-cai.png)

Windows hỏi quyền quản trị (UAC) và ghi "Publisher: Unknown" vì bản cài không ký số: nhấn **Yes**.

![Hộp thoại UAC](install-guide/windows-07-uac.png)

Chờ trình cài chạy xong.

![Đang cài](install-guide/windows-08-dang-cai.png)

Để ô **Launch Thôi Xao** được đánh dấu và nhấn **Finish**.

![Cài đặt hoàn tất](install-guide/windows-09-hoan-tat.png)

### Bước 5. Cửa sổ Thôi Xao đầu tiên

Thôi Xao mở ngay sau Finish. Những lần sau mở từ menu Start, không còn cảnh báo SmartScreen.

![Cửa sổ Thôi Xao đầu tiên](install-guide/windows-10-auratranslate-da-mo.png)
