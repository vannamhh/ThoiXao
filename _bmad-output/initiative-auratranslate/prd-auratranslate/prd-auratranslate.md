---
type: prd
skill: bmad-prd
title: "PRD: AuraTranslate"
status: final
created: 2026-08-02
updated: 2026-12-08
---

# PRD: AuraTranslate

> **Quy ước đánh số:** mỗi yêu cầu chức năng mang một ID toàn cục `FRn` **không bao giờ được đánh số lại**. Yêu cầu bổ sung về sau nhận số mới ở cuối dãy, kể cả khi nằm giữa tài liệu. Yêu cầu phi chức năng dùng dãy riêng `NFRn`.
>
> **Nguồn:** tài liệu này chưng cất từ `brief.md`, `addendum.md` (chứa nguyên văn PRD v8.0), báo cáo nghiên cứu kỹ thuật và **kết quả đo thật của Giai đoạn 0**. Chi tiết kỹ thuật và các phương án đã loại nằm ở `addendum.md` cùng thư mục.

---

## 1. Bối cảnh & Tầm nhìn

**AuraTranslate là translation workstation chạy local-first, dành cho người dịch Anh/Trung → Việt coi trọng chất lượng hơn tốc độ.**

QuickTranslator — công cụ mà cộng đồng dịch giả Việt Nam dùng suốt hơn một thập kỷ — chỉ chạy trên Windows và dừng phát triển từ 2022. Người dịch trên macOS không có gì thay thế. Cùng lúc, làn sóng công cụ dịch AI 2026 chạy theo hướng ngược lại: cloud-based, tự động hoá tối đa, phục vụ **độc giả muốn đọc nhanh** thay vì **người dịch muốn dịch hay**.

> **Câu định vị:** các công cụ khác giúp bạn dịch xong; **AuraTranslate là nơi bản dịch của bạn sống.**

### 1.1 Bốn trụ định vị

| # | Trụ | Hệ quả bắt buộc lên thiết kế |
|---|---|---|
| **1** | **Người dịch là trung tâm, AI là công cụ** | AI đề xuất, người biên tập quyết định, hệ thống ghi nhớ quyết định đó để lần sau đề xuất sát hơn. Không có luồng nào dịch xong mà không qua tay người |
| **2** | **Bản dịch có nơi để sống** | Library là điểm vào ứng dụng, không phải màn hình phụ. Không đối thủ nào trong nhóm cạnh tranh có tầng này |
| **3** | **Local-first thật sự** | Không tài khoản, không cloud sync, không telemetry. Dữ liệu phải sống lâu hơn phần mềm |
| **4** | **Open source, GPL v3** | Lựa chọn **chủ động** — bộ dữ liệu từ điển đã chọn không buộc dự án phải theo giấy phép nào. Xem §8 |

### 1.2 Bốn nỗi đau đang giải

1. **Công cụ đã chết nhưng chưa có người kế nhiệm** — QuickTranslator dừng ở 2022, chỉ Windows, không biết gì về AI.
2. **Công sức không đọng lại ở đâu cả** — mỗi tài liệu một cửa sổ, bốn năm cửa sổ mở cùng lúc; dịch xong đẩy lên Google Docs rồi bản dịch rời khỏi công cụ.
3. **Tra cứu vẫn là lao động thủ công** — đối chiếu từ điển bằng tay, copy/paste qua lại; chương sau lại tra lại từ đầu.
4. **Vòng phản hồi bị đứt** — reviewer bỏ công sửa nhưng người dịch ít khi xem lại; cùng những lỗi ấy lặp lại ở chương tiếp theo.

*Mốc tham chiếu hiện tại: một chương mất nửa buổi đến trọn một ngày.*

### 1.3 Luận điểm sản phẩm

**AuraTranslate đặt cược rằng giá trị nằm ở môi trường làm việc bao quanh AI, không phải ở bản thân AI.**

Đây không phải trực giác riêng của dự án. Nhận định chung của ngành dịch thuật là: *LLM cho ra bản dịch trôi chảy nhưng **thiếu tính nhất quán, thiếu cưỡng chế glossary và thiếu theo dõi thay đổi** — nên hoạt động tốt nhất khi nằm **bên trong** một môi trường CAT, chứ không đứng một mình.*

Toàn bộ nhóm cạnh tranh 2026 đi ngược nhận định đó: họ đặt AI ở giữa và bỏ qua môi trường. AuraTranslate xây môi trường trước, cắm AI vào sau — thứ tự xây dựng ở §10 phản ánh đúng điều này.

### 1.4 Lợi thế thật — nói thẳng

**Không có rào cản kỹ thuật nào ở đây.** Rust, Tauri, SQLite là công cụ phổ thông; bất kỳ ai cũng dựng lại được. Nghiên cứu kỹ thuật xác nhận: không có thành phần nào của sản phẩm này là khó.

Lợi thế thật nằm ở chỗ khác: **sản phẩm được xây bởi một người dịch thật, cho công việc thật của chính mình, trong một ngách mà các sản phẩm quốc tế không nhìn tới** — cặp Anh/Trung → Việt, với Hán Việt là thành phần bắt buộc chứ không phải tuỳ chọn.

> **Ràng buộc thiết kế kèm theo:** cộng đồng đã quen với mô hình tra cứu của QuickTranslator. Đây **vừa là lợi thế** (không phải dạy lại) **vừa là ràng buộc** — lệch quá xa khỏi mô hình đó sẽ bị từ chối. Ràng buộc này áp lên C2 (Workspace) và C3 (Lookup) mạnh hơn mọi nhóm năng lực khác.
>
> 🔵 **Bổ sung 2026-08-13 (Ice) — vế thứ hai, thứ đoạn trên chưa bao giờ nói.** Ràng buộc này là một **ranh giới**, không một lệnh sao chép. QuickTranslator là mốc **tham khảo để vượt qua**: bất biến là **thao tác** người dùng đã quen tay *(bôi đen là ra kết quả, tức thì, không copy/paste)*; **cài đặt** thì mở, và ở đâu làm tốt hơn được thì **phải làm tốt hơn**. Giữ một khuyết điểm của QuickTranslator chỉ vì *"cộng đồng đã quen"* là chép cả cái dở — một mệnh đề *"QT làm thế"* là **dữ kiện, không phải lý lẽ**, và không bao giờ đủ để đóng một lựa chọn thiết kế.
>
> Vì sao bổ sung: đoạn trên chỉ phát biểu chiều **rủi ro**, và khoảng trống đó là chỗ `EXPERIENCE.md` §Interaction Primitives trôi thành *"không được thiết kế lại cho khác đi"* — một mệnh đề chặt hơn nguồn, mâu thuẫn với chính lượt Ice **loại hướng C "Kế thừa QuickTranslator"** ngày 2026-08-02. Chi tiết: `sprint-change-proposal-2026-08-13.md` §2.5.

### 1.5 Tầm nhìn dài hạn

Trong hai đến ba năm, AuraTranslate trở thành thứ mà QuickTranslator từng là với thế hệ trước — **công cụ mặc định của người dịch Việt Nam** — nhưng cho thời đại AI, và không bỏ rơi ai vì hệ điều hành họ dùng.

Điều này giải thích **vì sao C1 và C5 đáng công** dù chúng không phải thứ người dùng đòi hỏi ngay:

- **Library** lớn dần thành kho lưu trữ cá nhân: mọi thứ từng dịch, tìm được, đọc được, dùng lại được.
- **Translation Memory và Glossary** tích luỹ đủ dày để AI viết ra thứ ngày càng giống **chính người dùng**, thay vì giống một cỗ máy.

Là dự án open source, giá trị bền vững nhất có thể không phải phần mềm mà là những gì cộng đồng bồi đắp quanh nó: bộ từ điển, bộ prompt theo thể loại, và các quy chuẩn dịch thuật được chia sẻ giữa những người cùng nghề.

---

## 2. Người dùng

| Vai | Mô tả | Ràng buộc |
|---|---|---|
| **Người dịch nghiêm túc** — *primary* | Dịch Anh/Trung → Việt trên mọi lĩnh vực: truyện, tài liệu kỹ thuật, báo chí, hợp đồng. Sẵn sàng dành nửa ngày cho một chương vì chất lượng quan trọng hơn sản lượng | Là người dùng duy nhất bắt buộc cài app |
| **Reviewer** — *secondary* | Đọc và sửa bản dịch | **Không bắt buộc cài app.** Nhiều người sẽ không rời Google Docs, và điều đó được chấp nhận |
| **Người biên tập** — *cùng một người, vai khác* | Điều phối người khác dịch, rồi tự biên tập lại bản dịch của họ **ngay trong app** | Không phải người dùng thứ hai — **là chính người dùng primary ở một vai khác**, và vai này đổi theo từng Tác phẩm |
| **Người dịch bài đăng** — *cùng một người, vai khác* | Dịch bài báo, bài viết tiếng Anh rồi **bàn giao cho người khác đăng** lên website. Đơn vị công việc là một bài, không phải một bộ truyện | Không phải người dùng thứ ba — **là chính người dùng primary ở một vai khác**, và vai này đổi theo từng Tác phẩm |
| **Người đăng** — *bên thứ ba* | Nhận bản dịch và dựng lại thành bài trên website | **Không cài app, không biết gì về công cụ.** Chỉ có file trong tay |
| **Cộng đồng dịch giả Việt Nam** — *hưởng lợi rộng* | Những người bị bỏ lại khi QuickTranslator ngừng phát triển, đặc biệt trên macOS | Đối tượng của chiến lược đón nhận ở §9 |

> *(Vai **Người dịch bài đăng** và **Người đăng** bổ sung ngày 2026-08-03, sau khi chủ dự án làm rõ rằng ngoài dịch truyện còn dịch bài báo tiếng Anh để gửi đăng.)*

**Hệ quả từ vai Người dịch bài đăng:** vai này khác vai dịch truyện ở **ba điểm**, và cả ba đều đẩy yêu cầu về phía **đường xuất** chứ không phải đường dịch.

1. **Có bên thứ ba.** Người đăng không cài app và không đọc hướng dẫn — file bàn giao là toàn bộ những gì họ có.
2. **Có nghĩa vụ ghi nguồn.** Với bài báo, ghi tác giả và link bài gốc thường **là điều kiện của giấy phép bài gốc**, không phải phép lịch sự. Để nó thành thao tác tay của người đăng là chỗ nó sẽ bị quên.
3. **File bàn giao phải mang theo thứ dựng lại được bài, không chỉ mang chữ** — ảnh, chú thích ảnh, và khối ghi nguồn.

Ba điểm này sinh ra FR128, FR129, FR130 và FR131. **Mô hình dữ liệu không đổi:** FR2 đã lường trước — *"bài báo"* là một Tác phẩm có đúng một Chương, không có thực thể thứ ba.

**Hệ quả kiến trúc từ vai Reviewer:** AuraTranslate là ứng dụng **một người dùng**. Cộng tác diễn ra qua trao đổi file, không qua tài khoản hay đồng bộ đám mây. Luồng Export/Import `.docx` (C8) vì vậy **không phải tính năng phụ — nó là cầu nối duy nhất** tới nhóm review.

**Hệ quả từ vai Người biên tập:** vai này **không** cần Review Mode (FR92–FR94). Review Mode tồn tại để so *bản của tôi* với *bản reviewer đã sửa* — ở vai biên tập chỉ có **một bản** đang được hoàn thiện, nên môi trường đúng là Workspace bình thường với bản dịch đã điền sẵn (FR115). Điều thật sự cần cho vai này là **xuất xứ ở cấp segment** (FR117) và **bảo vệ Translation Memory** (FR118) — vì hai vai dùng chung một kho TM.

---

## 3. Phạm vi

### 3.1 Trong phạm vi v1

**v1 bao gồm toàn bộ mười nhóm năng lực ở §5.1.** Đây là quyết định có ý thức của chủ dự án: không có mốc trung gian nào được coi là "xong".

> ⚠️ **Đây là rủi ro lớn nhất của dự án, không phải một tuyên bố phạm vi trung tính.** Xem **R1** ở §12 — khối lượng này là nhiều năm cho một người, và rủi ro nằm ở chỗ dự án không bao giờ đạt tới trạng thái dùng được. §10 xử lý nó bằng **trình tự**, không bằng cắt phạm vi.

### 3.2 Ngoài phạm vi

- Cặp ngôn ngữ khác ngoài **Anh → Việt** và **Trung → Việt** 🔵 2026-11-14: tra ngược **Việt → Trung** trên dữ liệu Trung → Việt nằm trong phạm vi, như một cách tra từ điển (FR161). Đó không phải một cặp dịch: không có Tác phẩm Việt → Trung, không dịch, không TM, không Glossary theo chiều đó
- Cloud sync, tài khoản người dùng, real-time collaboration
- Bản web và bản mobile
- Dịch tự động hàng loạt không có người biên tập
- Ký số / notarization bản phát hành (xem §9 — ràng buộc kinh phí, không phải thiếu sót)
- **Hỗ trợ trình đọc màn hình** (ARIA đầy đủ, VoiceOver/NVDA) — xem NFR17. Ranh giới có chủ ý, không phải thiếu sót

**Ngoài phạm vi ở đường nhập từ web** *(bổ sung 2026-08-03, cùng lúc với FR122)*:

- Định dạng **`.epub`** và **`.pdf`** — chủ dự án xác nhận không nhận truyện dạng epub
- **Quét trang mục lục** để tự tìm link chương
- **Lần theo "chương sau"** để tự đi hết bộ truyện
- **Bộ đọc riêng cho từng website** — v1 chỉ có một thuật toán bóc nội dung dùng chung (FR123)

> **Vì sao ba ranh giới giữa đáng ghi:** chúng là ba cách để ứng dụng **tự quyết định tải cái gì**. Loại chúng khỏi v1 giữ nguyên tắc *phạm vi và thứ tự hoàn toàn do người dùng cấp* (FR122) — và cũng là thứ giữ điểm ra mạng mới ở NFR19 kiểm chứng được.

### 3.3 Ràng buộc nền

| Ràng buộc | Giá trị |
|---|---|
| Nền tảng | Desktop native, **macOS và Windows** |
| Kiến trúc dữ liệu | Local-first, 100% trên máy người dùng |
| Ngôn ngữ nguồn | Cố định cho từng Tác phẩm, đặt lúc tạo |
| Kết nối mạng | Bắt buộc ở **đúng ba chỗ (AD-15)**: gọi AI qua BYOK, kiểm tra phiên bản mới ở Cài đặt → Cập nhật (FR111), và tải nội dung ở đường nhập từ URL (FR122). **Cả ba chạy theo cú bấm của người dùng, trừ một ngoại lệ:** tự dịch nhanh khi người dùng đã bật tuỳ chọn (FR156). **Tra cứu và mọi thao tác dịch phải chạy được offline** — một Tác phẩm đã nhập xong dịch được trọn vẹn khi mất mạng. Ràng buộc thực thi ở NFR19 *(dòng này sửa 2026-08-03; trước đó chỉ nêu BYOK)* 🔵 2026-10-21: "hai chỗ" thành ba theo AD-15, thêm vế kiểm tra phiên bản (Story 10-7). 🔵 2026-11-01: thêm ngoại lệ tự dịch nhanh theo AD-64. 🔵 2026-12-07: chỗ thứ hai nay là kiểm, tải và cài bản mới, vẫn theo cú bấm (FR111, AD-74). 🔵 2026-12-12: thêm chỗ thứ tư, đọc giá mô hình từ trang giá của chính hãng, theo cú bấm tải danh sách mô hình ở Cài đặt › AI (AD-75); "đúng ba chỗ" nay là bốn. |
| Giấy phép dự án | GPL v3 |

---

## 4. Mục tiêu & Tiêu chí thành công

Sản phẩm này **không cạnh tranh ở tốc độ và không đặt mục tiêu thời gian nào**. Nhanh hơn là hệ quả, không phải mục tiêu.

### 4.1 Tầng A — Chỉ số sản phẩm

Đã có số đo thật từ Giai đoạn 0, dùng làm ngưỡng nghiệm thu.

| Chỉ số | Ngưỡng | Căn cứ |
|---|---|---|
| Độ trễ Auto-Lookup | Tức thì với cảm nhận người dùng | Đo được 0,022 ms phía Rust (p50), payload 679 byte |
| Tra cứu khi ngoại tuyến | **100%** hoạt động không cần mạng | Điều kiện tồn tại của sản phẩm |
| Ghi nguồn định nghĩa | **100%** mục từ hiển thị nguồn | Nguyên tắc nền, xem FR28 |
| Gián đoạn UI khi auto-save | Không có gai trễ cảm nhận được | Yêu cầu tường minh từ brief |
| Mất dữ liệu khi ứng dụng sập | **≤ 10 giây** công việc | Quyết định 2026-08-02, xem NFR18. 🔵 2026-10-25 Ice nới từ 5 lên 10 giây. |
| Thao tác hoàn toàn bằng bàn phím | Một vòng dịch trọn một Chương **không chạm chuột** | Quyết định 2026-08-02, xem NFR17 |
| Khả năng mang dữ liệu đi | Xuất được **TMX** | Trụ định vị #3 |
| Kích thước bản cài | Dưới trần **500.000.000 byte**, **không tải thêm sau khi cài** | 🔵 Đo 2026-12-21 trên bản phát hành v1.5.5: macOS **467.356.986 byte**, Windows **449.229.431 byte** *(trần nâng từ 400.000.000 cùng ngày — NFR6 sửa lần ba)* |

### 4.2 Tầng B — Chỉ số kết quả công việc

| Chỉ số | Đo cái gì | Vì sao |
|---|---|---|
| **Tuân thủ Glossary** | Tỷ lệ thuật ngữ có trong Glossary được AI dùng đúng trong bản đề xuất | Đo trực tiếp hiệu lực của Smart RAG Injector (C6) |
| **Mật độ lỗi reviewer sửa** | Số lỗi reviewer sửa trên mỗi 1000 từ, theo thời gian | Đo "chất lượng bản dịch tốt hơn" bằng bằng chứng bên ngoài |
| **Consistency drift** | Số biến thể tên gọi khác nhau của cùng một thực thể trong một Tác phẩm | Vấn đề nghiệp vụ mà cả ngành công nhận; là lý do tồn tại của Glossary + TM |

### 4.3 Counter-metrics — dấu hiệu đã đi sai hướng

| Counter-metric | Ngưỡng cảnh báo | Nếu tăng thì nghĩa là |
|---|---|---|
| **Tỷ lệ chấp nhận thẳng bản dịch AI không sửa** | Cao và tăng dần | Công cụ đã trượt về phía auto-translate — **phản bội trụ #1**. Người dùng không còn biên tập, chỉ còn duyệt |
| **Thời gian quản lý công cụ thay vì dịch** | Cao | Library và Glossary đã trở thành gánh nhập liệu thay vì hạ tầng tự tích luỹ |

> Hai counter-metric này không có ngưỡng số cứng ở v1 vì chưa có baseline. Chúng là **tín hiệu định hướng cho quyết định thiết kế**, không phải cổng nghiệm thu. Cần thu thập baseline trong vài tháng dùng thật.

---

## 5. Bản đồ năng lực & Thuật ngữ

### 5.1 Bản đồ năng lực

| # | Nhóm năng lực | Vai trò | Dải FR |
|---|---|---|---|
| **C1** | Library — kho tài liệu & trải nghiệm đọc | Điểm vào ứng dụng | FR1–FR15, FR43, FR45, FR115, FR116, FR119, FR120, FR122–FR128, FR132, FR155 |
| **C2** | Workspace — môi trường dịch **ba panel** *(🔵 2026-08-14: bốn → ba, lưới gộp Source + Editor)* | Trung tâm thao tác | FR16–FR26, FR42, FR44, FR78, FR117, FR129, **FR133, FR134** |
| **C3** | Embedded Dictionary & Lookup | Điều kiện tồn tại | FR27–FR41, FR161 *(🔵 2026-11-14: thêm FR161)* |
| **C4** | Glossary & thuật ngữ | Nơi quyết định biên tập được ghi lại | FR46–FR55, FR79, FR113, FR114, FR154, FR159 |
| **C5** | Translation Memory & tái sử dụng | Không tra lại thứ đã tra | FR56–FR64, FR118 |
| **C6** | AI mở & Smart RAG Injector | AI đề xuất dưới quyền người biên tập | FR65–FR77, FR153–FR158, FR162 *(🔵 2026-11-29: thêm FR162)* |
| **C7** | AI Proofreader | Bắt lỗi trước khi bàn giao | FR80–FR86, FR150, FR160 *(🔵 2026-11-04: thêm FR150 còn thiếu từ 2026-10-13, và FR160)* |
| **C8** | Cầu nối Reviewer — Export / Import / Diff | Cầu nối duy nhất tới nhóm review | FR87–FR95, FR121, FR130, FR131, FR163 *(🔵 2026-12-08: thêm FR163)* |
| **C9** | Dự án & dữ liệu — `.atproj`, chỉ mục, scope | Nền của C1–C8 | FR96–FR104 |
| **C10** | Phát hành & tin cậy | Vượt rào cản không ký số | FR105–FR112 |

**Tổng: 162 yêu cầu chức năng còn hiệu lực** (FR1–FR163, trừ FR20 đã rút). 🔵 2026-12-08: thêm FR163. 🔵 2026-11-29: thêm FR162. 🔵 2026-11-14: thêm FR161. 🔵 2026-11-04: thêm FR160. 🔵 2026-11-03: dòng này từng ghi 132, lệch với số định nghĩa có trong tài liệu; số mới đếm các định nghĩa `**FRn.**` sau khi thêm FR159.

### 5.2 Glossary thuật ngữ

Mọi tài liệu downstream (`bmad-ux`, `bmad-architecture`, `bmad-create-epics-and-stories`) phải dùng đúng các tên dưới đây. **Cột "Không dùng" là các biến thể đã xuất hiện trong tài liệu đầu vào và bị loại bỏ khỏi từ vựng chính thức.**

| Thuật ngữ | Nghĩa | Không dùng |
|---|---|---|
| **Tác phẩm** | Đơn vị cấp cao nhất trong Library. Một Tác phẩm = một `.atproj` = một phạm vi Glossary/TM riêng. Tài liệu ngắn là Tác phẩm có một Chương | ~~dự án~~, ~~Project~~, ~~tài liệu~~ |
| **Chương** | Đơn vị dịch bên trong một Tác phẩm, có văn bản nguồn và văn bản đích riêng | ~~document~~, ~~file~~ |
| **Segment** | Đơn vị dịch nhỏ nhất — **một câu**. Đơn vị của Translation Memory và của luồng xác nhận | ~~đoạn~~, ~~câu~~ *(khi nói về cấu trúc dữ liệu)* |
| **Library** | Khung/chế độ thứ nhất: kho Tác phẩm, điểm vào ứng dụng | ~~Thư viện~~ *(dùng "Library" nhất quán)* |
| **Workspace** | Khung/chế độ thứ hai: môi trường dịch **ba panel** *(🔵 2026-08-14)* | ~~màn hình dịch~~ |
| **Chế độ đọc** *(Reading Mode)* | Chế độ đọc lại bản dịch đã hoàn thành, không có công cụ biên tập | — |
| **Review Mode** | Bố cục hai cửa sổ side-by-side để đối chiếu bản dịch của mình với bản Reviewer đã sửa | ~~Diff Mode~~ |
| **Panel Lookup** | Panel số 2 của Workspace — nơi kết quả tra cứu từ điển và concordance hiện ra | ~~panel tra cứu~~ *(khi cần chính xác)* |
| **Auto-Lookup** | Cơ chế đưa kết quả tra cứu ra Panel Lookup ngay khi bôi đen, không cần copy/paste | — |
| **Glossary** | Bộ thuật ngữ do người dùng chốt, hai tầng Global và Tác phẩm. Cung cấp dữ liệu cho Smart RAG Injector | ~~từ điển cá nhân~~, ~~name database~~ |
| **Quy ước chữ Việt** | Luật về chữ phía bản dịch: một cụm cần tránh, cộng cụm thay thế nếu có; hai tầng Global và Tác phẩm; quét cục bộ, không gọi AI (FR159). Khác Glossary ở chỗ không neo vào câu nguồn | — |
| **Translation Memory** *(TM)* | Kho cặp *(segment nguồn → segment đích)* tích luỹ tự động khi người dùng xác nhận segment | ~~bộ nhớ dịch~~ |
| **Concordance** | Tra ngược trong TM: *"cụm từ này trước đây tôi dịch thế nào?"* | — |
| **Smart RAG Injector** | Cơ chế chèn động Glossary (kèm ghi chú) + segment TM tương tự + ba câu đứng trước vào prompt trước mỗi lần gọi AI (FR70) | — |
| **Scope** | Phân cấp cấu hình hai tầng: **Global** (toàn ứng dụng) và **Tác phẩm** (ghi đè Global) | ~~Project Scope~~ *(bí danh trong PRD v8.0)* |
| **`.atproj`** | File/thư mục dự án trên đĩa. **Nguồn sự thật** của một Tác phẩm, tự chứa mọi dữ liệu của nó | — |
| **Chỉ mục Library** | Cơ sở dữ liệu tập trung phục vụ tìm kiếm xuyên Tác phẩm. **Dẫn xuất, không phải nguồn sự thật** — dựng lại được hoàn toàn từ `.atproj` | ~~database~~ |
| **Lớp nền** | Nguồn từ điển có giấy phép sạch, bắt buộc phải có | — |
| **Lớp gỡ rời** | Nguồn từ điển có rủi ro pháp lý, đóng gói tách rời; gỡ đi không làm hỏng tra cứu (FR36) | ~~lớp tuỳ chọn~~ |
| **Hán Việt** | Âm đọc Việt của ký tự Hán. Nội dung của tab Hán Việt trong Panel Source | — |
| **Segment alignment** | Bài toán khớp cấu trúc đoạn giữa file nhập từ Reviewer và dữ liệu sẵn có | ~~Structural Index Mapping~~ *(tên trong PRD v8.0)* |
| **BYOK** | *Bring Your Own Key* — người dùng dùng API key của chính mình | — |
| **Tra nhanh** | Tra một từ ở bảng Mod+K, kết quả hiện ngay trong khung (FR161). Khác Auto-Lookup (bôi đen, ra ở Panel Lookup) và khác Dịch nhanh (AI) | ~~dịch nhanh~~ *(tên của thao tác AI, FR153–FR158)* |
| **Dịch nhanh** | Dịch một chuỗi để người dùng hiểu nghĩa khi đang duyệt, bằng cấu hình AI riêng. Kết quả chỉ để tham khảo, không phải bản dịch của Tác phẩm (FR153–FR158). `Dịch thử` là nhãn nút của thao tác này | ~~bản dịch AI~~, ~~đề xuất AI~~ *(hai từ này chỉ kết quả ở panel AI Translation, FR72)* |

---

## 6. Yêu cầu chức năng

### 6.1 C1 — Library

Library là **màn hình mở đầu**. Luồng vào ứng dụng là `Mở app → Library → chọn chương → Workspace`, không phải mở thẳng vào màn hình dịch. Nỗi đau gốc không chỉ là dịch chậm, mà là **không nắm được mình đang có những gì**.

#### Mô hình dữ liệu

**FR1.** Library tổ chức theo **hai tầng: Tác phẩm → Chương**. Một Tác phẩm tương ứng một dự án dịch; một Chương là một đơn vị dịch có văn bản nguồn và văn bản đích riêng.

**FR2.** Tài liệu đơn lẻ (hợp đồng, bài báo, tài liệu kỹ thuật ngắn) được biểu diễn là một **Tác phẩm có đúng một Chương**. Không có loại thực thể thứ ba.

**FR3.** Mỗi Tác phẩm mang metadata: tên, ảnh bìa *(tuỳ chọn)*, **ngôn ngữ nguồn** *(cố định cho toàn Tác phẩm, đặt lúc tạo)*, lĩnh vực/thể loại, ngày tạo, ngày sửa gần nhất.

**FR4.** Glossary và Translation Memory gắn ở **tầng Tác phẩm** — mọi Chương trong cùng Tác phẩm dùng chung.

#### Trạng thái & tiến độ

**FR5.** Trạng thái vòng đời có ở cả hai tầng, **bốn giá trị**: **Chưa bắt đầu / Đang dịch / Tạm ngưng / Đã xong**. Chương mới nhập mặc định là *Chưa bắt đầu*. Chương tự chuyển *Chưa bắt đầu → Đang dịch* ở lần đầu một câu của nó được lưu bản dịch không rỗng do thao tác của người dùng (gõ, nhận bản AI, dịch lô, xác nhận câu); riêng lượt điền sẵn từ TM (FR58) không tính. Không có chuyển tiếp tự động nào khác: *Đã xong* chỉ do người đặt, đặt được ngay trong Workspace, và khi câu cuối chưa xác nhận của Chương (không tính câu đã cắt bỏ) được xác nhận, hệ thống **gợi ý** đặt *Đã xong* chứ không tự đặt.

> 🔵 2026-10-27, Ice: thêm câu chuyển tiếp tự động *Chưa bắt đầu → Đang dịch* và đường đặt *Đã xong* trong Workspace. Trước đó không lượt ghi câu nào đổi trạng thái Chương, nên Chương đã dịch trọn vẫn ở *Chưa bắt đầu*, tiến độ FR7 đứng 0 và Chế độ đọc FR120 không có gì để đọc.

> 🔵 2026-10-28, Ice: xác nhận câu cũng tính là thao tác của người dùng. Lý do: Chương chỉ có chữ do TM điền sẵn rồi được xác nhận từng câu sẽ ở mãi *Chưa bắt đầu*, nên Chế độ đọc dừng ở Chương đó.

> **Vì sao bốn chứ không phải ba:** brief nêu ba trạng thái, nhưng khi nhập một Tác phẩm 2000 chương thì 1999 chương chưa hề được đụng tới. Xếp chúng vào *Tạm ngưng* làm mất nghĩa của chính trạng thái đó — *Tạm ngưng* phải giữ nguyên nghĩa **"đã làm dở rồi bỏ"**, vì đó mới là nhóm cần quay lại.

**FR6.** Trạng thái Tác phẩm được **suy ra tự động** từ trạng thái các Chương, nhưng người dùng **ghi đè thủ công được** — *Tạm ngưng* ở tầng Tác phẩm là quyết định của người, hệ thống không suy ra được.

**FR7.** Mỗi Tác phẩm hiển thị tiến độ: số Chương đã xong trên tổng số, kèm thanh tiến độ trực quan.

**FR138.** Danh sách Chương ghi **số câu chưa xác nhận** trên Chương đã xong, như FR120 làm ở Chế độ đọc.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

#### Tìm kiếm & duyệt

**FR8.** Full-text search **xuyên toàn bộ Library**: tìm đồng thời trong văn bản nguồn và văn bản dịch của mọi Tác phẩm. Kết quả trả về kèm Tác phẩm, Chương và đoạn văn bản khớp.

**FR9.** Tìm kiếm có **hai chế độ**: *chính xác dấu* (mặc định) và *khoan dung không dấu*. Hệ thống thử chế độ chính xác trước, chỉ nới lỏng khi không có kết quả hoặc khi người dùng yêu cầu.

> **Căn cứ:** Giai đoạn 0 phát hiện `unicode61` mặc định xoá dấu, gộp `má / ma / mà / mả / mã / mạ` thành một kết quả. Với công cụ dịch tiếng Việt đây là lỗi phá vỡ độ chính xác. Nhưng người dùng vẫn thường gõ không dấu cho nhanh — nên cần cả hai, không phải chọn một.

> 🔵 2026-10-28, Ice: bỏ nút chọn chế độ. Hai chế độ vẫn còn, nhưng hệ thống suy chế độ từ truy vấn: truy vấn có ít nhất một chữ Latin và không mang dấu nào được coi là *người dùng yêu cầu* khoan dung, và kết quả khớp đúng chữ đứng trước. Truy vấn có dấu hoặc chữ Hán chạy chính xác, vẫn tự nới khi không có kết quả. Lý do: người dùng phải biết có nút và bấm trước khi tìm, trong khi cách gõ đã nói họ muốn gì. Hệ quả chấp nhận: không còn cách tìm *chỉ* đúng chữ không dấu. Kiến trúc: AD-61.

**FR10.** Lọc và sắp xếp Library theo trạng thái, lĩnh vực, ngôn ngữ nguồn và ngày sửa gần nhất.

**FR139.** Tìm kiếm xuyên Library **thu hẹp phạm vi** (nguyên văn · bản dịch · cả hai) và **lọc** theo trạng thái Tác phẩm và hướng dịch.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

#### Đọc lại thành quả

**FR11.** **Chế độ đọc (Reading Mode):** đọc bản dịch đã hoàn thành, đọc liên tục qua nhiều Chương, **không hiển thị công cụ biên tập**. Mặc định chỉ hiển thị bản dịch tiếng Việt; có **công tắc bật chế độ song ngữ** khi người dùng muốn đối chiếu.

Phạm vi và thao tác của Chế độ đọc: xem FR119 (đánh dấu chỗ cần sửa) và FR120 (chỉ đọc phần đã dịch, dừng ở biên).

Bound tối thiểu cho "tối ưu cho việc đọc dài":
- **Độ rộng dòng giới hạn** (không kéo hết chiều ngang màn hình)
- **Cỡ chữ và chiều cao dòng chỉnh được**
- **Chế độ sáng và tối**

> Đặc tả typography đầy đủ thuộc về `bmad-ux`. Bốn bound trên là **mức sàn nghiệm thu** của PRD, không phải thiết kế hoàn chỉnh — bàn giao có chủ ý.

> **Vì sao đây là FR chứ không phải chi tiết UI:** mục đích số một của Library theo lời chủ dự án là *"vào xem/đọc lại bài viết, truyện mình đã dịch"*. Người dùng quay lại để **thưởng thức thành quả**, không chỉ để tìm file. Một bảng dữ liệu không đáp ứng được nhu cầu này.

> *(FR119–FR120 mang số cuối dãy theo quy ước không đánh số lại — bổ sung 2026-08-02 để đóng hai khoảng trống của FR11 mà `bmad-ux` phát hiện khi review lại Chế độ đọc.)*

**FR119.** **Đánh dấu chỗ cần sửa khi đang đọc.** Một thao tác đánh dấu câu đang đọc rồi **đọc tiếp ngay** — phiên đọc không bị cắt. Các chỗ đã đánh dấu gom thành **một danh sách theo Tác phẩm**; từ danh sách đó mở Workspace tại đúng segment để sửa một lượt. Có thêm thao tác thứ hai **nhảy thẳng** sang Workspace tại câu đó khi người dùng muốn sửa ngay.

> **Vì sao đánh dấu là chính chứ không phải nhảy thẳng:** hành vi thật của người dịch khi đọc lại bản của mình là **phát hiện chỗ sai**, không chỉ thưởng thức. Nhưng nhảy sang Workspace mỗi lần phát hiện thì **cắt đứt phiên đọc** — mà phiên đọc chính là thứ Chế độ đọc tồn tại để bảo vệ. Đánh dấu giữ được cả hai: đọc trọn vẹn, và không mất chỗ nào.

> **Đây không phải "công cụ biên tập" theo nghĩa FR11 cấm.** FR11 cấm Chế độ đọc mang bộ máy biên tập — vạch lề trạng thái, nút xác nhận, panel. Một dấu và một đường điều hướng không sửa gì cả. Ràng buộc kèm theo: affordance **không hiện thường trực**, chỉ hiện khi con trỏ chuột hoặc tiêu điểm bàn phím chạm tới câu.

**FR120.** **Chế độ đọc chỉ đọc phần đã dịch, và dừng ở biên một cách tường minh.**
- Đọc liên tục qua các Chương ở trạng thái **Đã xong**, **Đang dịch** và **Tạm ngưng**; chạm Chương **Chưa bắt đầu** thì dừng lại ở một **mốc rõ ràng** báo đã hết phần đã dịch, kèm đường sang Workspace để dịch tiếp.
- Câu và Chương chưa dịch **không hiển thị nguyên văn** — nguyên văn tiếng Trung xen giữa một trang đọc tiếng Việt là phá vỡ trải nghiệm, không phải bổ sung thông tin. Trong Chương chưa xong, mỗi dãy câu liền nhau chưa có bản dịch hiện thành **một dòng mờ ghi số câu**, dẫn sang Workspace đúng câu đầu dãy — không giấu chỗ thiếu trong im lặng.
- Câu **chưa xác nhận** trong mọi Chương được đọc **vẫn hiện**, nhưng **có dấu nhẹ phân biệt được**.

> 🔵 2026-10-27, Ice: phạm vi đọc mở từ chỉ Chương *Đã xong* sang cả *Đang dịch* và *Tạm ngưng*, mốc biên dời tới Chương *Chưa bắt đầu* đầu tiên, thêm dòng mờ cho câu chưa dịch. Lý do: người dịch muốn đọc lại phần đã dịch mà không phải đặt Chương *Đã xong* trước.

> **Vì sao câu chưa xác nhận phải có dấu:** Chương có thể được đánh dấu *Đã xong* bằng tay (FR6) trong khi vẫn còn câu chưa xác nhận. Hiện chúng như thể đã hoàn chỉnh là **nói dối về trạng thái công việc** — trái tinh thần FR5 và FR58, vốn rất cẩn thận về việc không tự coi thứ gì là đã xong.

**FR12.** Mở một Chương từ Library đưa thẳng vào Workspace, đúng Chương đó, khôi phục vị trí làm việc lần trước.

**FR148.** Người dùng **gỡ dấu "cần sửa"** đã đặt ở Chế độ đọc: gỡ từng dấu, và gỡ hết dấu của một Tác phẩm.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

**FR151.** Chế độ đọc hiện **xuất xứ bản dịch** ở cấp Chương. Đây là thông tin, không phải công cụ biên tập theo nghĩa FR11.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

#### Nhập tài liệu

**FR13.** Tạo Tác phẩm mới từ file (`.txt`, `.docx`, `.md`) hoặc từ văn bản dán trực tiếp.

**FR14.** **Nhập hàng loạt:** chọn nhiều file cùng lúc, hoặc tách một file lớn thành nhiều Chương theo mẫu phân tách do người dùng cấu hình (mẫu tiêu đề hoặc biểu thức chính quy), **có màn hình xem trước kết quả tách trước khi xác nhận**.

> **Vì sao bắt buộc:** một bộ truyện 2000 chương không thể nhập bằng tay từng chương. Không có FR này thì mô hình hai tầng ở FR1 không dùng được trên thực tế.

**FR15.** Sau khi nhập: đổi tên, sắp xếp lại thứ tự, gộp và tách Chương.

**FR137.** Màn xem trước nhập báo **ước lượng số ứng viên Glossary** sẽ vào bảng chờ, trước khi người dùng xác nhận nhập. Ước lượng chỉ đọc, không ghi bảng chờ (AD-20).

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

#### Nhập từ URL website

> *(FR122–FR123 và FR127–FR128 mang số cuối dãy theo quy ước không đánh số lại — bổ sung 2026-08-03 sau khi chủ dự án làm rõ rằng **văn bản gốc chủ yếu đến từ website**, không phải từ file tải sẵn. Trước bổ sung này, PRD chỉ có đường nhập từ file và dán tay.)*

**FR122.** **Nhập từ URL bằng danh sách link:** người dùng dán một danh sách link, **mỗi dòng một Chương**, và hệ thống xử lý **đúng thứ tự đã cho**. Tạo Tác phẩm mới, hoặc thêm Chương vào Tác phẩm sẵn có.

**Ranh giới cứng:** ứng dụng **không quét trang mục lục**, **không lần theo "chương sau"**, **không tự tìm bất kỳ link nào ngoài danh sách được cấp**. Phạm vi và thứ tự hoàn toàn do người dùng quyết định.

> **Vì sao ranh giới này nằm trong FR chứ không nằm ở §3.2:** nó không phải một tính năng bị cắt mà là **một thuộc tính của tính năng này**. Ứng dụng không bao giờ tự quyết định tải cái gì — đó là thứ khiến điểm ra mạng mới (NFR19) kiểm chứng được, và là thứ giữ cho một công cụ local-first không âm thầm biến thành một con crawler.

**FR123.** **Bóc nội dung chính bằng một thuật toán dùng chung, có màn hình xem trước bắt buộc và sửa được bằng tay.** v1 **không có bộ đọc riêng cho từng website** — chủ dự án lấy bài từ bất kỳ site nào, không đoán trước được, nên một thuật toán chung là lời giải duy nhất mở rộng được.

Màn xem trước hiện phần đã bóc của **từng Chương** và cho người dùng **sửa ranh giới bóc bằng tay** trước khi ghi xuống đĩa. Cùng khuôn với FR14 và FR115.

> **Điều kiện nghiệm thu, không phải tính năng phụ:** thuật toán chung **chắc chắn sẽ bóc sai** trên một số site — lấy thiếu phần cuối bài, lấy thừa khối bài liên quan, hoặc trượt sang khung bình luận. Đường sửa tay là thứ biến một tỉ lệ sai chấp nhận được thành một công cụ dùng được. Nghiệm thu FR này **bao gồm đường sửa tay**; một bản chỉ có thuật toán mà không có đường sửa là chưa đạt.

**FR127.** **Ảnh trong nội dung tải từ web được tải về và lưu bên trong `.atproj`; URL gốc của ảnh lưu kèm làm metadata.**

> **Vì sao không giữ link mà phải tải về:** ba lý do độc lập, mỗi lý do đủ để quyết định. **(1)** FR45 đã yêu cầu ảnh không phụ thuộc đường dẫn ngoài — một Tác phẩm phải copy sang máy khác là mở được nguyên vẹn. **(2)** Ảnh trỏ ra origin từ xa **không hiển thị được** trong ứng dụng: chính sách nội dung của webview cấm mọi origin ngoài, và nới nó ra để chiều một trường hợp là mở lại đúng lỗ hổng mà chính sách đó tồn tại để bịt. **(3)** Ảnh trỏ ra web nghĩa là **mỗi lần mở Chương là một lần gọi về server nguồn** — site đó biết người dùng đọc gì và đọc lúc nào, trái NFR12.

> **Vì sao vẫn phải lưu URL gốc:** nó không phải dữ liệu thừa mà là **đầu vào của FR130** — người đăng bài cần link ảnh theo bài gốc. Tải ảnh về và giữ URL gốc lấy được cả hai, không phải chọn một.

**FR128.** **Xuất xứ tài liệu nguồn, ghi ở tầng Chương.** Bốn trường: **tên tác giả bài gốc · tên báo hoặc website nguồn · URL bài gốc · ngày đăng bài gốc**. Tự điền khi nhập từ URL (FR122), **sửa lại được**, và **nhập tay được** cả khi văn bản đến từ file hoặc dán trực tiếp.

> **Vì sao ở tầng Chương chứ không tầng Tác phẩm:** một bộ truyện nhập từ web có **mỗi Chương một link riêng** — gắn ở tầng Tác phẩm là mất thông tin ngay từ Chương thứ hai. Với bài báo, Tác phẩm bằng đúng một Chương (FR2) nên hai tầng trùng nhau và không mất gì. Tầng Chương đúng cho cả hai; tầng Tác phẩm chỉ đúng cho một.

> *(FR132 mang số cuối dãy theo quy ước không đánh số lại — bổ sung 2026-08-03 sau khi rà soát mức sẵn sàng triển khai phát hiện tầng thiết kế đã đặc tả yêu cầu này và epics đã dành hẳn một story cho nó, nhưng PRD chưa có.)*

**FR132.** **Bộ lọc "cần xem" trên màn hình xem trước nhập.** Đầu màn xem trước luôn hiển thị **hai con số** — *`N` Chương cần xem* và *`M` Chương sạch* — kèm **một thao tác lọc** đưa danh sách về chỉ nhóm cần xem. Áp cho **mọi đường nhập** đi qua màn xem trước, không riêng đường URL.

Một Chương bị xếp vào nhóm *cần xem* khi có ít nhất một dấu hiệu cần mắt người: bảng mã đoán được với độ tin cậy thấp (FR126), ranh giới nội dung bóc ra bất thường (FR123), luật làm sạch khớp vào chỗ nghi ngờ (FR124), **số dòng bị bước chuẩn hoá nối lại bất thường (FR125)**, hoặc **link hỏng (FR122)**.

> 🔵 *(Sửa 2026-09-08 qua `correct-course` — **hai** mệnh đề trong một câu, sửa cùng lượt vì cùng một câu.*
>
> *① **Thêm dấu hiệu FR125.** Luật gộp dòng của Story 6.4 tự ghi ra rằng nó nối oan một tiêu đề không dấu chấm đứng riêng dòng vào câu kế khi không có dòng trống ngăn cách — hư hại thật trên văn bản nguồn, và số dòng bị nối cao bất thường là tín hiệu duy nhất báo nó **trước** khi ghi xuống đĩa. Con số ấy đã được tính sẵn trên toàn văn từng đơn vị rồi bị vứt (`pipeline.rs:644` giữ `.text`, bỏ hai số đếm), nên dấu hiệu này tốn 0 phép tính mới.*
>
> *② **Vế cuối hết đúng.** Trước viết "số Chương tách ra không khớp số đơn vị đầu vào (FR14)". Ba nguồn khác đã ghi "link hỏng": `epics.md:92`, AC Story 6.10, `EXPERIENCE.md:142` — hai trong ba đã được lượt `correct-course` 2026-09-08 sửa, còn PRD sót lại vì lượt đó chỉ đọc `:333` rồi kết luận "PRD không cần sửa". Vế "N link ≠ N Chương" **không mất**: nó có chủ riêng ở AC4 của Story 6.7, nơi hai con số bằng nhau là một bằng chứng quan sát được.)*

> **🔑 Vì sao đây là một FR chứ không phải một tiện ích giao diện:** FR123, FR124 và FR126 đều bắt buộc có **màn xem trước để người dùng duyệt**, và cả ba đều dựa trên giả định *người dùng thật sự nhìn*. Giả định đó **đúng ở quy mô một Chương và sai ở quy mô năm mươi**. Dán 50 link mà bắt duyệt tay 50 màn xem trước thì tới lần thứ mười người dùng sẽ bấm xác nhận mù — và khi đó **mục đích của cả ba FR kia mất sạch**, trong khi màn hình vẫn hiện ra đầy đủ và không có gì báo rằng nó đã ngừng có tác dụng.
>
> Đây cùng hạng lỗi với FR39 và FR126: **thứ hỏng mà không báo hỏng**. Khác biệt là nó hỏng ở phía người dùng chứ không ở phía máy, nên nó càng cần được viết thành yêu cầu nghiệm thu thay vì để tầng thiết kế tự lo.

> **Ranh giới:** bộ lọc **không tự bỏ qua** Chương nào. Nhóm *sạch* vẫn nhập đầy đủ và vẫn xem được; bộ lọc chỉ đổi thứ tự chú ý, không đổi phạm vi nhập. Đây vẫn là *máy đề xuất, người duyệt* của FR55.

#### Làm sạch và chuẩn hoá văn bản nhập

> *(FR124–FR126 bổ sung 2026-08-03. **Áp cho mọi đường nhập văn bản** — URL, file và dán tay — chứ không riêng đường web: một file `.txt` tải từ diễn đàn mang đúng những loại rác và đúng những vấn đề bảng mã như một trang web.)*

**FR124.** **Luật làm sạch rác nằm trong thân nội dung:** watermark, dòng *"nguồn: xxx.com"*, lời nhắn của người đăng, link quảng cáo chèn giữa văn bản. Luật là một **danh sách mẫu** (chuỗi hoặc biểu thức chính quy) mà người dùng **xem được, sửa được và tắt được**; màn xem trước **hiện những gì sắp bị xoá trước khi xoá**.

> **Vì sao luật phải lộ ra chứ không được ẩn:** đây là loại làm sạch **duy nhất có thể xoá nhầm nội dung thật** — nó thao tác bên trong vùng cần giữ, không phải bên ngoài như FR123. Một luật ẩn xoá nhầm một câu trong 2000 chương thì không ai phát hiện được, và không có gì để lần ngược. Đây là *máy đề xuất, người duyệt* của FR55 áp vào đường nhập.

**FR125.** **Chuẩn hoá xuống dòng và khoảng trắng:** gộp dòng bị ngắt tuỳ tiện, xoá dòng trống thừa, thống nhất cách phân đoạn.

> **Thứ tự bắt buộc:** chuẩn hoá chạy **trước** khi tách segment, nên **kết quả chuẩn hoá là thứ được lưu xuống**, không phải một lớp hiển thị đắp lên trên. Ranh giới segment tính một lần lúc nhập và không bao giờ tính lại; nếu chuẩn hoá là lớp hiển thị thì ranh giới đã lưu sẽ không khớp với thứ người dùng nhìn thấy.

**FR126.** **Phát hiện và sửa bảng mã ký tự — áp cho mọi đường nhập văn bản.** Tự phát hiện **UTF-8 · GB18030 · GBK · Big5 · UTF-16**; **hiện bảng mã đã đoán ngay trên màn hình xem trước**, cho người dùng đổi tay và **thấy kết quả đổi ngay lập tức**.

**Điều kiện nghiệm thu:** nhập một file `.txt` mã GBK chứa 2000 chương phải ra chữ Hán đúng; và khi hệ thống đoán sai, người dùng phải sửa được **mà không phải nhập lại từ đầu**.

> **🔑 Vì sao đây phải là một FR có nghiệm thu tường minh:** nó cùng hạng lỗi với FR39 — **thất bại im lặng**. Đọc một file GBK theo UTF-8 không phải lúc nào cũng báo lỗi; trường hợp hay gặp hơn là ra một chuỗi ký tự **hợp lệ về mặt kỹ thuật nhưng vô nghĩa**. Màn xem trước hiện ra bình thường, mẫu phân tách của FR14 không khớp gì cả, và người dùng thấy *"tách được 1 chương"* mà không hiểu vì sao — vì họ đang nhìn `ç¬¬ä¸€ç«` chứ không nhìn `第一章`. Không viết thành yêu cầu nghiệm thu thì lỗi này lọt vào sản phẩm và biểu hiện thành *"tách chương không chạy"*, ở **đúng thao tác đầu tiên người dùng làm với ứng dụng**.

#### Nhập tài liệu song ngữ

> *(FR115–FR116 mang số cuối dãy theo quy ước không đánh số lại — bổ sung 2026-08-02 sau khi chủ dự án làm rõ rằng có Tác phẩm do người khác dịch và bàn giao dưới dạng file hai cột.)*

**FR115.** **Nhập tài liệu song ngữ tạo Tác phẩm hoàn chỉnh:** từ file hai cột — bảng trong `.docx`, hoặc `.csv`/`.tsv` — trong đó một cột là văn bản gốc và một cột là bản dịch. Người dùng **khai báo cột nào là nguồn, cột nào là đích** và ngôn ngữ nguồn. Kết quả là một Tác phẩm đầy đủ: có segment nguồn, có segment đích, đã khớp cặp.

> 🔵 *(2026-09-24 — Ice bỏ bảng `.md` khỏi FR115: không bộ đọc bảng Markdown nào tồn tại, và bảng hiếm trong văn truyện. `sprint-change-proposal-2026-09-24b-no-dung-ten-ice.md`.)*

**Bắt buộc có màn hình xem trước trước khi ghi xuống đĩa**, cùng khuôn với FR14.

**Ranh giới Chương lấy từ mẫu phân tách của FR14, và mẫu đó áp lên *cột nguồn*.** *(Làm rõ ngày 2026-08-03 — không phải yêu cầu mới, nên FR115 giữ nguyên số và tổng FR không đổi.)* Một file hai cột chứa cả bộ truyện là **một dòng văn bản chưa chia Chương**, đúng hình dạng đầu vào mà FR14 xử lý; người dùng cấu hình mẫu như mọi đường nhập file khác, và màn xem trước hiện số Chương nhận ra được trước khi xác nhận.

> **Vì sao là cột nguồn chứ không phải cột đích:** đầu Chương ở cột gốc mang **dạng ổn định máy khớp được** — `第五章`, `Chapter 5`. Cột đích do **người khác dịch**, nên nó có thể ghi *"Chương 5"*, ghi theo cách khác, hoặc bỏ hẳn dòng tiêu đề. Khớp mẫu vào cột đích là đặt độ tin cậy của **cả lần nhập** vào thói quen của một người dịch mà người dùng không kiểm soát được — và khi nó hỏng thì hỏng lặng lẽ: ra một Chương duy nhất chứa cả bộ truyện.

**Mọi Chương nhập theo đường này vào trạng thái *Đang dịch*, mọi segment ở trạng thái chưa xác nhận** — kể cả khi bản dịch trông đã hoàn chỉnh. Điều này nhất quán với FR58: hệ thống **không bao giờ tự coi một câu là đã xong**; người dùng đi qua từng câu, sửa hoặc duyệt.

> **Vì sao cần FR này:** FR13 và FR14 chỉ nhận văn bản **nguồn**; FR90 nhập bản đã sửa nhưng đòi Tác phẩm **phải tồn tại sẵn**. Tác phẩm do người khác dịch và bàn giao bằng file hai cột rơi vào giữa hai đường đó — trước FR115 thì không có cách nào đưa nó vào app mà không mất bản dịch.

**FR116.** **Khớp câu trong phạm vi từng cặp hàng:** hàng trong bảng hai cột thường là **đoạn**, trong khi segment là **câu** (FR23). Hệ thống tách cả hai phía thành câu và khớp **bên trong từng cặp hàng**. Chỗ số câu hai bên lệch nhau **phải hiện ra cho người dùng nối tay** — cùng mẫu *máy khớp, người sửa* của FR91.

> 🔵 2026-12-02 (Ice): ở chế độ *Giữ khối đoạn* của màn xem trước song ngữ, đơn vị là **đoạn** chứ không phải câu — mỗi ô tách theo dòng không rỗng và các đoạn khớp theo thứ tự trong hàng; hàng lệch số đoạn vẫn hiện ra để nối tay như trên. Chế độ *Tách câu* giữ nguyên FR116.

> **Vì sao bài toán này nhẹ hơn FR91:** cặp hàng đã cho sẵn ranh giới, nên không gian khớp chỉ nằm trong một hàng chứ không phải cả Chương. Số câu lệch là chuyện thường gặp khi dịch Trung sang Việt — người dịch hay gộp hai câu Trung thành một câu Việt.

#### Hình ảnh trong tài liệu

> *(FR42–FR45 mang số cuối dãy theo quy ước không đánh số lại — chúng được bổ sung sau khi §6.1–6.3 đã soạn xong.)*

**FR43.** Chế độ đọc hiển thị hình ảnh nhúng **đúng vị trí** của chúng trong văn bản.

**FR45.** Hình ảnh được **lưu bên trong `.atproj`**, không phụ thuộc đường dẫn ngoài. Một Tác phẩm phải mang đi được nguyên vẹn khi copy sang máy khác.

---

### 6.2 C2 — Workspace

#### Bố cục

**FR16.** **Ba panel trong một cửa sổ ứng dụng duy nhất:** *Lưới đối chiếu*, *Lookup*, *AI Translation*. Đây là câu trả lời trực tiếp cho nỗi đau "bốn đến năm cửa sổ mở cùng lúc". 🔵 *(Sửa 2026-08-14: bản cũ khai **bốn**, tách *Source* và *Editor*. Lưới gộp hai cái đó làm một — mỗi câu một hàng, nguyên văn và bản dịch **cùng hàng**.)*

**FR17.** Panel hỗ trợ kéo thả để dock/undock, gộp thành tab, và thay đổi kích thước. Mỗi panel **ẩn được hoàn toàn** — người dịch không dùng AI phải giấu được panel AI Translation.

**FR18.** Bố cục workspace được lưu và khôi phục giữa các phiên làm việc. Hỗ trợ lưu nhiều **preset bố cục** và chuyển nhanh giữa chúng.

#### Panel Source

**FR19.** **Cột nguyên văn của lưới** hiển thị văn bản gốc (Anh hoặc Trung) kèm **Hán Việt** cho tài liệu tiếng Trung — xem ở chế độ chuyển đổi hoặc song song, **người dùng tự bật tắt**. 🔵 *(Sửa 2026-08-14: chữ "tab" rút — Hán Việt sống **bên trong ô nguyên văn**. Hai chế độ không đổi một chữ; Ice ký kèm lời từ chối mọi mặc định "thông minh".)*

**FR42.** **Cột nguyên văn của lưới** hiển thị hình ảnh nhúng **đúng vị trí** của chúng trong văn bản gốc. 🔵 *(Sửa 2026-08-18: "Panel Source" → "cột nguyên văn của lưới". Panel đó gộp vào `panel.grid` ở **Story 2.5b**; `grep SourcePanel|EditorPanel` trên `src/` = **0**. Lượt correct-course 2026-08-14 xử FR121 ở Epic 8 nhưng **sót tên panel ở Epic 3 và Epic 6**.)*

**FR44.** **Alt-text của hình ảnh là một segment dịch được** — tham gia Translation Memory, Glossary và luồng xác nhận như mọi segment khác. Đây là điều kiện để yêu cầu "bảo lưu liên kết hình ảnh và Alt-text" khi xuất `.md` (C8) có nghĩa thật: alt-text phải được *dịch*, không chỉ được *giữ lại*.

> *(FR129 mang số cuối dãy theo quy ước không đánh số lại — bổ sung 2026-08-03 cùng với vai **Người dịch bài đăng** ở §2.)*

**FR129.** **Chú thích ảnh (caption) là một segment dịch được, tách bạch với alt-text.** Caption tham gia Translation Memory, Glossary và luồng xác nhận như mọi segment khác, và được xuất ra ở mọi định dạng có ảnh.

> **Vì sao là một FR riêng chứ không gộp vào FR44:** caption và alt-text là **hai văn bản khác nhau phục vụ hai người đọc khác nhau** — caption là dòng chữ **người đọc nhìn thấy dưới ảnh**, alt-text là mô tả **trình đọc màn hình đọc lên** khi không thấy ảnh. Bài báo thật có cả hai và nội dung chúng khác nhau: caption thường ghi bối cảnh và nguồn ảnh, alt-text mô tả cái đang có trong ảnh. Gộp làm một nghĩa là hoặc mất caption, hoặc đẩy một bản dịch sai chỗ vào bài đăng.

> **Ghi chú bàn giao `bmad-ux`:** `EXPERIENCE.md` hiện viết *"chú thích là alt-text đã dịch (FR44)"* — gộp hai thứ làm một. Câu đó cần sửa theo FR129.

#### Thao tác xuyên panel

~~**FR20.** **Sync Scrolling** đồng bộ vị trí cuộn giữa Source, AI Translation và Editor. Có công tắc bật/tắt rõ ràng.~~

> 🔵 **FR20 RÚT 2026-08-14 (Sprint Change Proposal), Ice ký.** FR20 đồng bộ **ba** panel; lưới đối chiếu nuốt **hai** trong ba — `Source` và `Editor` nay là **cùng một hàng**, không còn gì để đồng bộ giữa chúng. Cặp còn lại là `lưới ↔ AI Translation`, và Ice chốt **không giữ**. ⚠️ **Cái mất, ghi ra:** nếu Epic 4 dựng chế độ dịch **theo lô**, nhu cầu cuộn cùng nhau **quay lại** và lúc đó không FR nào chứa nó — nợ có chủ **Epic 4**. ⇒ Nhu cầu FR20 thật sự phục vụ *(mắt không phải tìm lại chỗ)* nay được **hình dạng** trả lời: cùng một hàng là cùng một câu.

**FR21.** **Auto-Lookup:** bôi đen một cụm từ ở **cột nguyên văn của lưới** — chữ gốc hoặc âm Hán Việt — → kết quả tra cứu hiện **ngay** ở panel Lookup. Không copy, không paste, không chuyển cửa sổ. 🔵 *(Sửa 2026-08-14: "Panel Source" → "cột nguyên văn của lưới". `selectionContract.ts` **không phải sửa một dòng** — nó đăng ký theo phần tử DOM với một vai, không theo panel.)*

> 🔵 **Thu hẹp 2026-08-13 (Sprint Change Proposal), Ice ký.** Mệnh đề cũ liệt kê ba bề mặt: *"Source, AI Translation hoặc Editor"*. **Panel AI Translation và Panel Editor KHÔNG phải nguồn tra cứu** — chúng chứa **tiếng Việt đã dịch**, và từ điển nhúng là zh→vi / en→vi. Một lượt tra ở đó trả **0 hàng, 0 lỗi, 0 ms** rồi **thay mất** kết quả người dùng đang đọc ở Panel Lookup — đúng vòng tự thay thế mà `selectionContract.ts:11-17` đã bác cho Panel Lookup, chỉ tệ hơn một bậc vì thứ thay vào là **rỗng**. Hai panel đó **vẫn là bề mặt vùng chọn đã đăng ký** *(vai `display`)*: FR48 và FR60 đọc vùng chọn ở đó qua lệnh của riêng chúng. Đây là **ca áp dụng đầu tiên** của nguyên tắc ở §1.4 — giữ **thao tác**, sửa **cài đặt**.

> 🔵 **Bổ sung 2026-11-12, Ice ký.** Ở cột nguyên văn của lưới (chữ gốc hoặc âm Hán Việt), **bấm một cái** vào một chữ là tra ngay, không cần double-click. Cụm được tra là thuật ngữ Glossary chứa chữ đó nếu có, không thì từ chứa chữ đó theo bộ tách từ của engine (cùng bộ tách mà double-click dùng). Cụm đang tra hiện bằng **màu chữ ấm**, không bôi đen. Kéo chuột bôi đen một cụm tuỳ ý vẫn tra như cũ. Chế độ đọc giữ double-click (FR11 không đổi). Lý do: một cú bấm mới là thao tác quen tay ở QuickTranslator, còn bắt double-click là một lần bắt học lại mà `EXPERIENCE.md` §Auto-Lookup cấm. Phương án chọn cụm theo đầu mục dài nhất của từ điển đã được đo và bị bác.

**FR22.** **Global Hotkeys** cho các thao tác lặp lại: dịch segment hiện tại, chuyển focus giữa các panel, xác nhận segment, tra cứu cụm đang chọn, bật/tắt sync scroll. **Toàn bộ phím tắt cấu hình lại được.**

**FR144.** Màn phím tắt cho **tìm theo tên lệnh hoặc tra ngược theo phím**, **xuất và nhập bộ phím**, **trả toàn bộ về mặc định**.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

#### Biên tập theo segment

**FR23.** Editor phân đoạn văn bản thành **segment ở cấp độ câu**. Segment là đơn vị của Translation Memory (C5) và của luồng xác nhận.
- Tiếng Trung: tách theo `。！？`
- Tiếng Anh: tách theo `. ! ?`, có xử lý các trường hợp viết tắt không phải kết câu **[A4]**

> 🔵 2026-11-04: Ice bỏ `；` khỏi bộ dấu tách tiếng Trung — dấu chấm phẩy nối hai vế của cùng một câu, tách ở đó cắt câu làm đôi. Segment đã nhập giữ nguyên (AD-4).

> **Vì sao câu chứ không phải đoạn:** đây là chuẩn của mọi CAT tool, và là điều kiện để Translation Memory có giá trị thật — **câu lặp lại nhiều hơn đoạn rất nhiều**. Hai đoạn văn giống hệt nhau gần như không tồn tại, nên nếu segment là đoạn thì TM sẽ hầu như không bao giờ khớp.

**FR78.** Người dùng **gộp hai segment liền nhau** hoặc **tách một segment** khi máy tách sai. Thao tác này phải có, vì tách câu tự động luôn sai ở một tỷ lệ nhất định — nhất là với dấu chấm trong viết tắt, số thập phân và hội thoại.

**FR24.** Người dùng **xác nhận từng segment**. Segment đã xác nhận được đánh dấu trực quan phân biệt với segment đang dở.

> **Ngữ nghĩa không đổi theo vai.** Dù bạn tự dịch câu đó hay đang biên tập câu do người khác dịch, *xác nhận* luôn có nghĩa **"câu này đạt chuẩn của tôi"**. Cái đổi theo vai là **xuất xứ** của bản dịch, không phải ý nghĩa của thao tác xác nhận — xem FR117.

**FR117.** **Xuất xứ bản dịch ở cấp segment**, ba giá trị: *tôi dịch* · *người khác dịch* · *nhập từ tài liệu song ngữ*. Xuất xứ được **suy ra tự động từ hành vi**, không hỏi người dùng:

| Tình huống | Xuất xứ ghi lại |
|---|---|
| Bạn gõ bản dịch rồi xác nhận | **tôi dịch** |
| Bạn **sửa** câu sẵn có rồi xác nhận | **tôi dịch** — câu sau khi sửa là chữ của bạn |
| Bạn duyệt **nguyên văn** câu sẵn có, không sửa gì | **người khác dịch** |
| Segment nhập từ FR115, chưa ai đụng tới | **nhập từ tài liệu song ngữ** |

> Không thêm thao tác nào cho người dùng — hệ thống biết được vì nó thấy bạn có gõ hay không.

**FR25.** Điều hướng nhanh giữa các segment: kế tiếp, trước đó, và **segment chưa dịch kế tiếp**.

**FR26.** Chuyển Chương ngay trong Workspace (Chương trước / Chương sau) mà không phải quay về Library.

**FR133.** **Cắt bỏ một câu hoặc một dải câu khỏi bản dịch.** Cờ đặt trên **câu nguồn** — đây là quyết định *"đoạn này không thuộc bản dịch"*, không phải một mức độ hoàn thành, nên nó là một **trục độc lập** với trạng thái segment *(khuôn `translate="no"` của XLIFF 2.0)*. Hàng **vẫn nằm trong lưới**, gạch ngang và mờ đi — người dịch phải thấy thứ mình đã bỏ. **Đảo ngược được bất cứ lúc nào.** **Chế độ đọc và mọi bản xuất ẩn hoàn toàn.**

> **Vì sao là một FR riêng chứ không một giá trị trong bảng trạng thái:** *"cố ý bỏ trống"* và *"chưa dịch"* hôm nay **đều là `target_text` rỗng** — không phân biệt được. Hệ quả cụ thể: lệnh *"câu chưa dịch kế tiếp"* (FR25) sẽ **liên tục nhảy vào đúng những câu người dùng cố ý bỏ**, tức một tính năng điều hướng tự phá chính nó. Và vì cắt bỏ là quyết định về **thuộc hay không thuộc bản dịch**, nó **vuông góc** với mức độ hoàn thành: một câu bị cắt vẫn có trạng thái riêng của nó.

**FR134.** **Bản dịch ngắt đoạn khác bản gốc.** Một đoạn nguồn dài tách được thành hai đoạn trong bản dịch. Cấu trúc đoạn của bản dịch là **dữ liệu riêng** *(AD-46)*, mặc định soi gương bản gốc cho tới khi người dùng đổi. Trong lưới, `Enter` trong ô bản dịch là **xuống dòng**, và đó là chỗ chứa quyền này.

> **Ràng buộc kiến trúc kèm theo:** AD-37 khai *"một cờ duy nhất dùng chung cho cả nguyên văn và bản dịch"*, và mệnh đề đó là tiền đề của FR121. FR134 **không nới AD-37** — nó đi qua một **AD-46 mới** sở hữu cấu trúc đoạn của bản dịch. FR121 vì thế đổi lời hứa *("mỗi cột giữ cấu trúc đoạn của chính nó")* nhưng **không đổi nghiệm thu**, vì nghiệm thu của FR121 chỉ đọc **cột phải**.

---

### 6.3 C3 — Embedded Dictionary & Lookup

> **Từ điển nhúng offline không phải một tính năng trong danh sách. Nó là điều kiện tồn tại của sản phẩm** — thứ khiến Auto-Lookup diễn ra tức thì, không cần mạng, và độc lập hoàn toàn với AI.

#### Nền tảng

**FR27.** Toàn bộ dữ liệu từ điển **nhúng trong bản cài**. Tra cứu hoạt động 100% offline, không có cơ chế tải thêm sau khi cài đặt.

#### Hình dạng của một kết quả tra cứu

**FR28.** Panel Lookup hiển thị một **bản ghi có cấu trúc**, không phải một đoạn văn bản. Mỗi mục gồm: **nguồn · từ loại · nghĩa · ví dụ[] · trích dẫn[] · ghi chú**.

**FR29.** Một từ có nhiều từ loại phải hiện thành **nhiều mục riêng biệt**, mỗi mục có ví dụ riêng. Ví dụ: cùng một chữ dùng làm động từ và làm phó từ là hai mục, không phải một chuỗi nghĩa gộp.

**FR30.** **Ví dụ gắn với từng từ loại**, không gắn với cả từ. **Trích dẫn** là trường riêng biệt với ví dụ: trích dẫn có xuất xứ văn bản.

**FR136.** Bản ghi tra cứu hiện **âm đọc** cạnh đầu mục khi nguồn có dữ liệu âm đọc. Một chữ nhiều âm thì nghĩa nhóm theo âm, mỗi âm kèm số nghĩa.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

#### Nguyên tắc nền — hiển thị nguồn

**FR31.** **Mọi định nghĩa phải hiển thị nguồn của nó. Không có ngoại lệ, không có chế độ ẩn nguồn.**

**FR32.** Khi các nguồn bất đồng về một mục từ, hệ thống **hiển thị đồng thời cả hai**, không hợp nhất thành một câu trả lời duy nhất.

> **Đây không phải phép lịch sự học thuật mà là yêu cầu bắt buộc.** Mỗi nguồn có khiếm khuyết riêng đã biết: CVDICT dịch bằng mô hình ngôn ngữ rồi rà soát tay; các bộ nền Wiktionary có độ phủ không đều; VietPhrase không xác định được tác giả. **Một công cụ hợp nhất mọi từ điển thành một câu trả lời duy nhất là một công cụ giấu đi sai sót.** Nghiên cứu kỹ thuật xác nhận: nguyên tắc sản phẩm này hoá ra cũng là một yêu cầu kỹ thuật — không có nguồn nào đúng để chọn làm "câu trả lời duy nhất".

#### Nội dung theo ngôn ngữ

**FR33.** **Tab Hán Việt:** hiển thị âm Hán Việt cho từng ký tự tiếng Trung trong văn bản nguồn.

**FR135.** **Double-click ở tab Hán Việt chọn trọn CỤM TỪ, không một âm tiết.** Ở tab nguyên văn tiếng Trung, double-click đã chọn được cả cụm từ; tab Hán Việt phải giữ đúng hành vi ấy — cùng một văn bản, cùng một thao tác, cùng một đơn vị chọn. Đơn vị ở đây là **từ**, không phải **segment**: AD-4 *(ranh giới segment tính một lần lúc nhập)* nói về đơn vị khác và FR này không đụng tới nó.

> **Căn cứ — bộ tách từ đã có sẵn trong engine, không phải thứ phải xây.** Phân tích đầu tiên kết luận *"phải tự xây bộ tách từ, cần `jieba-rs` ở Rust, một story lớn"*. Sai, và Ice lật nó bằng một quan sát: engine đã tách từ đúng ở tab nguyên văn. Truy được qua `Intl.Segmenter` ⇒ **0 phụ thuộc mới · 0 dòng Rust** (NFR15). Vùng chọn nằm trong danh sách năng lực frontend được giữ theo AD-1, nên đây không phải một quy tắc nghiệp vụ rơi xuống TypeScript.
> ⚠️ **Vế còn hở:** `Intl.Segmenter` trên **WKWebView** chưa đo — NFR14 *(hai nền tảng)* chưa nghiệm thu cho đường này.
> ➕ **FR này ghi lại một năng lực ĐÃ PHÁT HÀNH** *(Story 1.18b, `done` 2026-08-07)* mà PRD chưa bao giờ đặc tả. Thêm 2026-09-02 qua `correct-course`.

**FR34.** Mục từ **tiếng Anh** phải có nhãn từ loại và nghĩa tiếng Việt.

**FR35.** Mục từ **tiếng Trung** phải có nhãn từ loại và ít nhất một ví dụ cách dùng khi nguồn có dữ liệu. Ở v1, nhãn từ loại và bản dịch ví dụ **bằng tiếng Anh được chấp nhận** và phải được **đánh dấu rõ là nhãn ngoại ngữ**.

> **Căn cứ:** Giai đoạn 0 đo được kaikki.org chỉ phủ **2,76%** đầu mục tiếng Trung của CVDICT, và chỉ **0,067%** có kèm ví dụ — không dùng được làm lớp từ loại cho tiếng Trung. Giải pháp đã chốt là dùng en.wiktionary làm khung từ loại + câu ví dụ, ghép nghĩa tiếng Việt từ CVDICT. Xem §8 và `addendum.md`.

#### Kiến trúc lớp nguồn

**FR36.** Các nguồn từ điển được đóng gói theo mô hình **"nền có giấy phép sạch + lớp gỡ rời được"**. Gỡ bỏ bất kỳ lớp gỡ rời nào **không được làm hỏng chức năng tra cứu** — sản phẩm vẫn hoạt động đầy đủ trên các lớp nền.

**FR37.** Người dùng bật/tắt từng nguồn từ điển trong panel Lookup.

**FR38.** Ghi công đầy đủ từng nguồn từ điển: trong ứng dụng (màn hình Attribution) và trong bản phát hành.

#### Hiệu năng tra cứu

**FR39.** Tra cứu tiếng Trung phải **trả về kết quả cho truy vấn 1 ký tự, 2 ký tự và 3 ký tự trở lên**.

> **Vì sao phải viết thành FR:** Giai đoạn 0 phát hiện FTS5 trigram trả về **rỗng** cho truy vấn 1–2 ký tự — mà phần lớn từ tiếng Trung được tra nhiều nhất lại dài 1–2 ký tự (山, 打, 中國, 學生). **Nguy hiểm ở chỗ nó không báo lỗi:** truy vấn chạy trong 0,01 ms và trả về rỗng. Nếu không viết thành yêu cầu nghiệm thu tường minh, lỗi này sẽ lọt vào sản phẩm và biểu hiện thành "tra từ không ra kết quả".

**FR40.** Tra cứu tiếng Anh nhận diện biến thể hình thái của từ. **Giới hạn đã biết và chấp nhận:** đây là *stemming*, không phải *lemmatization* thật — hệ sinh thái Rust chưa có lemmatizer trưởng thành. Đủ cho khớp Glossary, không xử lý được các biến thể bất quy tắc.

#### Tiện ích

**FR41.** Lịch sử tra cứu trong phiên làm việc, và ghim mục từ để tra lại nhanh. **`[A9]`**
🔵 2026-11-14: lịch sử chỉ ghi khi người dùng chọn tra một đầu mục; xem trước ở bảng Mod+K không ghi (FR161).

#### Tra nhanh trong bảng Mod+K

**FR161.** **Tra nhanh một từ ở bảng Mod+K.** Người dùng mở Mod+K, vào chế độ **Tra từ**, gõ một từ và xem nghĩa ngay trong khung, không rời chỗ đang làm. Từ đó là chữ Hán, pinyin, tiếng Việt hoặc tiếng Anh.

- **Vào và ra.** Gõ `/` ở ô trống, hoặc bấm lệnh **Tra từ** bằng chuột. Backspace ở ô trống đưa bảng về danh sách lệnh.
  🔵 2026-12-27: lối vào thứ hai là ô gõ ở tab **Từ điển** của Panel Tra cứu, cùng nhóm kết quả và cùng quy tắc xem trước; Enter mở bản ghi ngay trong tab.
- **Nhóm kết quả theo hình dạng câu tra, không gộp.** Câu có chữ Hán ra một nhóm Trung → Việt, cùng kết quả với panel Lookup. Câu bằng chữ Latin ra ba nhóm: Hán theo pinyin, Việt → Trung, Anh → Việt; nhóm không có mục thì ẩn. Mỗi dòng mang nguồn của nghĩa nó đưa ra (FR31), và nguồn không bao giờ gộp (FR32).
- **Pinyin.** Gõ liền hay cách, có hay không có dấu thanh hoặc số thanh, đều tra cùng một khoá; thanh bị bỏ qua khi tra, còn dòng kết quả vẫn hiện dấu thanh. Khớp hẳn đứng trước khớp phần đầu.
- **Việt → Trung.** Không có từ điển Việt → Trung riêng: kết quả là các đầu mục chữ Hán mà nghĩa tiếng Việt của chúng chứa câu tra. Nghĩa trùng khít câu tra đứng đầu. Câu có dấu chỉ khớp đúng dấu (NFR8); câu không mang dấu nào khớp cả các biến thể dấu, cùng cách đọc của FR9.
- **Xem trước, không ghi lịch sử.** Dòng đang chọn hiện bản ghi đầy đủ của đầu mục (FR28–FR32) ngay trong khung. Xem trước không thêm mục vào lịch sử tra cứu (FR41); Enter mở panel Lookup với đầu mục đó và thêm đúng một mục.
- **Không rỗng im lặng.** Đang tải, lỗi, không có kết quả, và bộ từ điển cũ đều có thông báo riêng. Một nhóm bị cắt ở 20 mục nói rõ còn nữa. Bộ từ điển trước phiên bản này vẫn tra Trung → Việt và Anh → Việt; hai nhóm còn lại báo cần cập nhật bộ từ điển.
- **Chạy offline** (FR27) và dưới ngưỡng NFR1: p95 phía Rust < 100 ms, đo trên chính lệnh này.
- **Giới hạn đã biết.** `nu` không ra `nǚ`: chữ `ü` gõ là `v` hoặc `u:`.

> **Tiêu chí nghiệm thu cho FR161:**
> - Gõ `/nihao`: dòng đầu nhóm pinyin là 你好, và khung xem trước hiện nghĩa cvdict cùng nguồn của nó.
> - `nihao`, `ni hao`, `ni3hao3`, `nǐhǎo` cho cùng một kết quả.
> - Gõ `xin chào`: nhóm Việt → Trung có 你好, nghĩa trùng khít đứng đầu.
> - Gõ `an`: ba nhóm, nhóm không có mục thì ẩn; cả ba rỗng thì hiện trạng thái "không có kết quả", không phải một khung trống.
> - Xem trước một dòng rồi mở panel Lookup bằng đường khác: lịch sử không có mục mới. Nhấn Enter: panel hiện đầu mục đó và lịch sử có thêm đúng một mục.
> - Bấm lệnh **Tra từ** bằng chuột: bảng vào chế độ tra và con trỏ ở ô gõ.
> - Gõ nhanh hai phím: chỉ phản hồi của câu mới nhất được hiện. Đang gõ bằng bộ gõ (composition mở) thì không có truy vấn nào được gửi.
> - Bộ từ điển trước phiên bản này, gõ `an`: nhóm Anh → Việt vẫn có kết quả, hai nhóm kia báo cần cập nhật bộ từ điển.
> - 200 câu tra trộn bốn hình dạng (chữ Hán, pinyin, Việt có dấu, Latin không dấu) trên bộ từ điển mới: p95 phía Rust < 100 ms, ghi kèm bản build và tải máy.

> Thêm 2026-11-14 qua `correct-course` (AD-69). Ice quyết: làm đủ ba phần (chữ Hán, pinyin, Việt → Trung); kết quả là danh sách kèm khung xem trước; vào chế độ bằng `/` và có lệnh cho chuột. Bộ từ điển đổi lược đồ nên cần một bản phát hành mới do Ice tải lên.

---

### 6.4 C4 — Glossary & thuật ngữ

Glossary là nơi các quyết định biên tập của người dùng được ghi lại để **hệ thống ép AI tuân theo** (C6). Giá trị của nó tỷ lệ thuận với độ đầy — nên cơ chế làm đầy quan trọng ngang bản thân Glossary.

#### Cấu trúc

**FR46.** Glossary có **hai tầng**: *toàn cục* (dùng chung mọi Tác phẩm) và *theo Tác phẩm* (tên nhân vật, địa danh, công pháp, thuật ngữ chuyên ngành của riêng tài liệu đó). Khi một thuật ngữ tồn tại ở cả hai tầng, **tầng Tác phẩm thắng**.

**FR47.** Mỗi mục Glossary gồm: thuật ngữ nguồn, bản dịch, ghi chú, phân loại *(tên người / địa danh / thuật ngữ chuyên ngành / khác)*, ngày thêm, và **xuất xứ** — *nhập thủ công / đề xuất khi nhập tài liệu / thu hoạch từ bản review*.

> **Trường bản dịch có hai trạng thái:** *đã chốt* và *chờ chốt* (FR114). Chỉ mục **đã chốt** mới tham gia ép AI (FR70). Mục nhập thủ công và mục thu hoạch từ bản review (FR54) luôn vào thẳng trạng thái đã chốt, vì ở hai đường đó cặp nguồn–đích đã có sẵn.

> **Vì sao cần trường xuất xứ:** nó cho phép người dùng đánh giá độ tin cậy của một mục, và cho phép rà soát lại toàn bộ những gì máy đã đề xuất nếu về sau phát hiện cơ chế đề xuất có lỗi hệ thống.

> 🔵 2026-11-03: ghi chú của mục đã chốt được gửi cho AI cùng thuật ngữ (FR70a, AD-66). **Ô nhập ghi chú phải nói rõ điều đó ngay tại chỗ nhập**, để người dùng không viết ghi chú riêng tư mà không biết nó sẽ đi tới nhà cung cấp AI.

#### Thao tác

**FR48.** Thêm nhanh vào Glossary từ **bất kỳ panel nào**: bôi đen cụm từ → thêm thuật ngữ → chọn tầng. Không phải rời màn hình đang làm việc.

**FR49.** Quản lý Glossary: tìm kiếm, sửa, xoá, **nhập và xuất** dưới định dạng văn bản mở (CSV/TSV) để chia sẻ giữa người dịch.

**FR79.** **Xuất và nhập bộ prompt** dưới dạng file văn bản mở, để người dịch chia sẻ prompt theo thể loại cho nhau. 🔵 2026-11-04: bộ prompt có hai loại, prompt dịch và chỉ dẫn Proofreader (FR160). Tệp mang theo loại của nó, nên nhập một tệp chỉ dẫn Proofreader không bao giờ tạo ra một bộ prompt dịch, và ngược lại; tệp được nhập vào đúng loại ghi trong tệp, không theo màn đang mở. Va chạm tên chỉ xét trong cùng loại. Tệp mang loại lạ bị từ chối, và hai bộ khác loại cùng tên xuất ra hai tệp khác tên (AD-68).

> **Ranh giới đã chốt:** v1 hỗ trợ chia sẻ cộng đồng **chỉ qua trao đổi file** — Glossary (CSV/TSV), prompt (file văn bản), TM (TMX), quy ước chữ Việt (CSV/TSV, FR159; 🔵 2026-11-03). **Không xây định dạng gói, không xây hạ tầng phân phối, không có server hay tài khoản.** Cộng đồng chia sẻ qua GitHub và diễn đàn, đúng cách QuickTranslator từng lan toả. Nhất quán với trụ định vị #3.

**FR50.** Mọi thuật ngữ có trong Glossary được **đánh dấu trực quan ở cột nguyên văn của lưới**, để người dịch thấy ngay câu đang dịch chứa thuật ngữ nào. 🔵 *(Sửa 2026-08-18 — xem ghi chú ở FR42.)* Mục **chờ chốt bản dịch** (FR114) cũng được đánh dấu, nhưng **phân biệt được** với mục đã chốt — đó chính là cơ hội để người dịch chốt nó.

**FR51.** Khớp thuật ngữ **phân theo ngôn ngữ**: tiếng Trung dùng khớp chính xác sau khi gấp phồn/giản (AD-63), nên thuật ngữ giản thể khớp văn bản phồn thể và ngược lại; tiếng Anh dùng khớp mờ ở cấp hình thái từ (stemming) để bắt được các biến thể. 🔵 2026-11-01: thêm phép gấp phồn/giản theo AD-63.

#### Tự động đề xuất — ba cơ chế

**FR52.** **Quét khi nhập tài liệu:** tìm ứng viên thuật ngữ = chuỗi lặp lại **từ 5 lần trở lên** *và* **không có trong từ điển nhúng**. **[A10]** Ngưỡng này **cấu hình lại được** — 5 là điểm khởi đầu, không phải hằng số.
- Tiếng Trung: chuỗi ký tự lặp không có trong từ điển; đối chiếu danh sách họ phổ biến để đoán tên người.
- Tiếng Anh: cụm viết hoa không đứng đầu câu.

**FR53.** **Duyệt hàng loạt:** ứng viên hiện thành danh sách xếp theo tần suất, kèm **số lần xuất hiện** và **ví dụ ngữ cảnh**. Người dùng duyệt hoặc bỏ bằng thao tác một phím — **không phải gõ**. Phím nhận đồng thời nhận **cả bản dịch đề xuất** khi có (FR113); phân loại đổi được bằng phím số. Duyệt phải **dừng giữa chừng và mở lại đúng chỗ** — một lần nhập lớn sinh ra hàng trăm ứng viên, đây là việc của nhiều buổi.

**FR54.** **Thu hoạch từ bản review:** khi nhập lại bản Reviewer đã sửa (C8), nếu phát hiện reviewer đổi thuật ngữ *X* thành *Y* một cách **nhất quán**, hệ thống đề xuất bổ sung cặp đó vào Glossary. Đề xuất phải nêu rõ **số lần đổi trên tổng số lần xuất hiện** để người dùng tự phán xét mức nhất quán.

> **🔑 Đây là đường bảo hiểm cho rủi ro "vòng phản hồi đứt".** Ngay cả khi người dịch **không bao giờ** mở Diff Viewer, công cụ vẫn hấp thụ bài học của reviewer và ép AI dùng đúng thuật ngữ ở lần sau. Vòng lặp học hỏi được đóng lại **ở tầng hệ thống** thay vì trông chờ vào kỷ luật con người.

**FR55.** **Mọi đề xuất tự động đều phải qua duyệt của người dùng. Không có cơ chế nào được tự ghi vào Glossary.**

#### Vòng đời bản dịch của một mục Glossary

> *(FR113–FR114 mang số cuối dãy theo quy ước không đánh số lại — chúng được bổ sung ngày 2026-08-02 để giải mâu thuẫn giữa FR47 và FR53 mà `bmad-ux` phát hiện khi dựng màn hình bảng chờ.)*

**FR113.** **Đề xuất bản dịch cho ứng viên:** với ứng viên tiếng Trung, hệ thống đề xuất sẵn bản dịch bằng **âm Hán Việt** của chuỗi đó, lấy từ dữ liệu đã nhúng (FR33) nên **chạy hoàn toàn ngoại tuyến**. Thao tác nhận một phím (FR53) nhận **cả thuật ngữ lẫn bản dịch đề xuất**, và mục vào Glossary ở trạng thái **đã chốt**. Bản dịch đề xuất sửa được về sau như mọi mục khác.

> **Vì sao đây là lời giải đúng chứ không phải mẹo:** với danh từ riêng tiếng Trung, âm Hán Việt **chính là** bản dịch quy ước mà cộng đồng dịch giả Việt Nam vẫn dùng — `北涼` → *Bắc Lương*, `徐鳳年` → *Từ Phượng Niên*, `聽潮閣` → *Thính Triều Các*. Đây là nhóm chiếm phần lớn ứng viên do FR52 quét ra. Đề xuất không phải phỏng đoán của máy mà là tra cứu một dữ kiện đã có.

**FR114.** **Trạng thái *chờ chốt bản dịch*:** khi không đề xuất được — ứng viên tiếng Anh, hoặc chuỗi tiếng Trung mà âm Hán Việt không phải cách dịch phù hợp — thao tác nhận vẫn đưa mục vào Glossary nhưng để trường bản dịch ở trạng thái **chờ chốt**. Lần **đầu tiên** người dịch gặp thuật ngữ đó trong Workspace, hệ thống hỏi **một lần** rồi khoá lại thành đã chốt.

> **Vì sao chốt lúc đó chứ không lúc duyệt:** ở bảng chờ người dùng đang nhìn một danh sách trần hàng trăm dòng; trong Workspace họ đang nhìn đúng câu chứa thuật ngữ đó. Quyết định về cách dịch một thuật ngữ cần ngữ cảnh, và đây là chỗ ngữ cảnh có sẵn.

> **Ranh giới giữ nguyên trụ định vị #1:** FR113 và FR114 **không** làm suy yếu FR55. Máy đề xuất, người bấm; không mục nào vào Glossary mà không có một thao tác của người dùng.

> Đây là trụ định vị #1 phát biểu dưới dạng yêu cầu. Đối thủ tự sinh glossary và tự cập nhật; AuraTranslate thay *"tự động quyết"* bằng *"tự động đề xuất, người dùng duyệt"* — bỏ gánh nặng gõ tay mà không nhường quyền biên tập.

**FR146.** Dải chốt bản dịch Glossary đề xuất thêm **các bản dịch đã có trong TM** cho thuật ngữ, cạnh âm Hán Việt (FR113); chọn bằng phím số.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

**FR147.** Người dùng **hoàn tác được việc chốt bản dịch** một mục Glossary ngay sau khi chốt.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

#### Quy ước chữ Việt

> Thêm 2026-11-03 (Ice). Glossary ánh xạ từ nguồn sang đích, nên chỉ bắt được một chữ khi câu nguồn chứa thuật ngữ. Quy ước chữ Việt là luật về chính phía bản dịch, không có điểm neo nào ở câu nguồn.

**FR159.** **Danh sách quy ước chữ Việt.** Mỗi luật gồm **một cụm cần tránh** và **một cụm thay thế nếu có**: *đảm bảo → bảo đảm*, *thập kỷ → thập niên*. Luật không có cụm thay thế nghĩa là *"không dùng"*: hệ thống chỉ đánh dấu, không gợi ý thay.

- **Hai tầng** Global và Tác phẩm (FR103). Tầng Tác phẩm **thêm được luật riêng** và **tắt được một luật Global** cho riêng Tác phẩm đó mà không xoá luật khỏi Global. Một luật Tác phẩm có cùng cụm cần tránh với một luật Global thì **luật Tác phẩm thắng**, như FR46.
- **Xuất và nhập** dưới dạng **CSV/TSV hai cột**, như Glossary (FR49): cột một là cụm cần tránh, cột hai là cụm thay thế, để trống nghĩa là *"không dùng"*.
- **Quét cục bộ và tất định, không gọi AI.** Chuẩn hoá Unicode NFC **chỉ dùng để so**; văn bản đã lưu không bị đổi. **Không phân biệt hoa thường.** **Không gộp *i/y***: *kỷ* và *kỉ* là hai chuỗi khác nhau, vì chính cặp đó có thể là một luật.
- **Ranh giới âm tiết:** một chỗ khớp phải bắt đầu và kết thúc ở đầu hoặc cuối văn bản, hoặc cạnh một ký tự không phải chữ cái hay chữ số (khoảng trắng, dấu câu, gạch nối). Luật *an* không khớp vào giữa *toàn*.
- **Phạm vi quét:** mọi bản dịch, gồm gợi ý ở panel AI Translation và bản dịch trong Editor, **kể cả chữ người dùng tự gõ**. Chỗ khớp được đánh dấu **ngay tại chỗ**, như phát hiện của Proofreader (FR86). Gợi ý ở panel AI Translation **chỉ được đánh dấu**; mọi thao tác thay chỉ áp lên bản dịch trong Editor. Câu đã cắt khỏi bản dịch (FR133) không bị quét. **Glossary thắng:** chỗ khớp nằm trọn trong bản dịch của một mục Glossary đã chốt mà câu nguồn chứa thuật ngữ đó thì không bị đánh dấu.
- **Thay:** người dùng nhận **từng chỗ**, hoặc **thay cả Chương** qua một bước xác nhận liệt kê **mọi chỗ khớp kèm câu chứa nó**, tất cả được chọn sẵn; người dùng bỏ chọn chỗ sai rồi mới thay. Thay cả Chương chạy **một lượt trên văn bản trước khi thay**: chữ vừa thay vào không bị luật nào khớp lại trong cùng lượt.
- **Kiểu hoa:** cụm thay thế **lấy kiểu hoa của chỗ bị thay**. Chữ đầu viết hoa thì chữ đầu cụm thay viết hoa (*Đảm bảo → Bảo đảm*); viết hoa toàn bộ thì cụm thay viết hoa toàn bộ (*ĐẢM BẢO → BẢO ĐẢM*); mọi kiểu khác thì cụm thay giữ đúng cách viết trong luật.
- **Bỏ qua có ghi nhớ:** người dùng đánh dấu một chỗ là *"không phải lỗi"*, ví dụ lời thoại nhân vật cố ý nói *đảm bảo*; lần quét sau không báo lại chỗ đó trong cùng Tác phẩm, như FR84.
- **Nhận thay giữ xuất xứ của câu**, như chấp nhận một đề xuất chính tả của Proofreader: câu *người khác dịch* vẫn là *người khác dịch*, câu *tôi dịch* vẫn là *tôi dịch*. Một lần thay quy ước không đổi nhãn FR117, nên câu AI không bị FR118 tính thành văn phong của người dùng. Câu **đã xác nhận** giữ trạng thái đã xác nhận, cặp TM của câu mang chữ mới (FR56), lịch sử phiên bản ghi lại như FR101.
- **Không bao giờ tự sửa.** Mọi thay đổi chữ do người dùng nhận, như FR85.

> ⚠️ **Ranh giới âm tiết không phải ranh giới từ.** Tiếng Việt viết cách theo âm tiết, nên luật *đảm bảo* khớp vào *"nhằm bảo đảm bảo vệ quyền lợi"*, tức đúng câu đã theo quy ước; thay không nhìn sẽ ra *"bảo bảo đảm vệ"*. Vì vậy bước xác nhận thay cả Chương liệt kê từng chỗ, không phải một hộp *"Thay N chỗ?"*. Ví dụ này là ví dụ dựng, tần suất trong văn xuôi chưa đo: trong `VietPhrase.txt` (679.311 dòng có dấu `=`), 18 dòng phía tiếng Việt chứa *đảm bảo* và 0 dòng chứa *bảo đảm bảo*, nhưng đó là cụm ngắn, không phải văn xuôi.

> **Vì sao không đủ bằng prompt (FR69):** ghi quy ước vào thân bộ prompt dùng được ngay, không cần mã, nhưng chỉ tác động lên bản dịch AI, mô hình không chắc tuân theo, và không bắt được chữ người dùng tự gõ.

> **Tiêu chí nghiệm thu cho FR159:**
> - Một lượt quét gọi AI **0** lần. Hai lượt quét trên cùng văn bản với cùng danh sách luật cho **cùng một** tập chỗ khớp.
> - Luật *kỷ* không khớp *kỉ*; luật *an* không khớp trong *toàn*; *Đảm bảo* thay thành *Bảo đảm*, *ĐẢM BẢO* thành *BẢO ĐẢM*.
> - Luật không có cụm thay thế cho ra dấu đánh dấu và **không có** thao tác thay.
> - Sau thay cả Chương, mọi chỗ bị bỏ chọn **giữ nguyên từng ký tự**; câu đã xác nhận vẫn đã xác nhận, xuất xứ không đổi, và cặp TM của nó mang chữ mới.
> - Một luật Global bị tắt ở Tác phẩm A cho **0** chỗ đánh dấu trong A và vẫn đánh dấu ở Tác phẩm B.
> - Chỗ đã đánh dấu *"không phải lỗi"* không hiện lại sau khi đóng và mở lại Tác phẩm.
> - Xuất danh sách luật rồi nhập vào một danh sách trống cho lại đúng các luật đó.

---

### 6.5 C5 — Translation Memory & tái sử dụng

#### Tích luỹ

**FR56.** **Ghi tự động:** mỗi khi người dùng xác nhận một segment ở Editor, cặp *(nguồn → đích)* được ghi vào Translation Memory. **Không có thao tác thủ công nào.** Cặp TM mang theo **xuất xứ** kế thừa từ segment (FR117).

**FR118.** **Translation Memory không được trộn phong cách.** Mỗi cặp TM mang xuất xứ *của tôi* hoặc *của người khác*, suy ra từ FR117. **Smart RAG Injector (FR70) ưu tiên cặp *của tôi*;** cặp xuất xứ khác chỉ được chèn khi không đủ cặp của chính người dùng, và khi chèn thì **đánh dấu rõ trong prompt là văn phong tham khảo, không phải văn phong của người dùng**.

> **🔑 Đây là đường bảo hiểm cho một lời hứa lõi.** FR70 tồn tại để **AI học phong cách của chính người dùng**. Nhưng chủ dự án có Tác phẩm do người khác dịch (FR115, và vai biên tập ở §2) — nếu mọi câu được xác nhận đều đổ chung vào một kho TM không phân biệt, thì TM đầy lên bằng phong cách của người khác và AI học sai người. **Càng dùng lâu càng lệch, và không có gì báo cho người dùng biết.** Xuất xứ ở cấp cặp TM là thứ chặn điều đó mà không tốn thêm thao tác nào.

> **Vì sao không đơn giản là bỏ không ghi:** biên tập 200 chương thì toàn bộ bài học biến mất, kể cả những câu chính người dùng viết lại từ đầu. FR117 phân biệt được hai loại đó nên không phải hy sinh gì.

**FR57.** TM có **phạm vi kép**: TM riêng theo Tác phẩm và TM chung toàn cục — tương ứng hai tầng scope của Glossary.

#### Tái sử dụng — ba tầng độc lập

**FR58.** **Khớp tuyệt đối (100%):** segment y hệt đã dịch trước đây được **điền sẵn** và **đánh dấu là gợi ý cần xác nhận**. Hệ thống **không** tự coi segment đó là đã hoàn thành.

**FR59.** **Khớp mờ:** hiển thị các bản dịch cũ tương tự kèm **phần trăm khớp** và **diff phần khác biệt**, để người dùng sửa nhanh thay vì dịch lại từ đầu.

**FR60.** **Concordance:** tra ngược *"cụm từ này trước đây tôi dịch thế nào?"* trên toàn bộ TM. Kết quả đưa vào **panel Lookup**, cùng chỗ với kết quả từ điển.

**FR61.** Thuật toán khớp **phân theo ngôn ngữ**: tiếng Trung dùng n-gram ký tự (không có ranh giới từ) sau khi gấp phồn/giản (AD-63), nên hai câu chỉ khác dạng chữ là khớp mờ tối đa 99%, không phải khớp tuyệt đối FR58; tiếng Anh dùng token n-gram sau stemming. 🔵 2026-11-01: thêm phép gấp theo AD-63.

#### Quản lý & mang đi

**FR62.** Xem, sửa và xoá từng mục TM. Danh sách hiển thị **xuất xứ** của từng cặp (FR118) và lọc được theo xuất xứ — để người dùng rà lại hoặc dọn sạch phần không phải văn phong của mình.

**FR63.** Khi cùng một segment nguồn có **nhiều bản dịch khác nhau**, hệ thống giữ lại tất cả và hiển thị tất cả kèm ngày, thay vì ghi đè. Người dịch tự chọn.

**FR64.** **Xuất và nhập TMX.** Đây là yêu cầu của trụ định vị #3 — dữ liệu phải sống lâu hơn phần mềm, và người dùng không bị khoá vào `.atproj`.

**FR149.** Theo từng Tác phẩm, người dùng chọn **chỉ dùng cặp TM của mình**; và **xuất TMX riêng các cặp của mình**.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

---

### 6.6 C6 — AI mở & Smart RAG Injector

> **Nghiên cứu kỹ thuật kết luận: "AI mở" là phần dễ nhất, không phải khó nhất.** Ollama và LM Studio đều phơi API tương thích OpenAI, nên BYOK và local LLM dùng chung một đường cấu hình.

#### Kết nối

**FR65.** **BYOK:** người dùng nhập API key của nhà cung cấp mình chọn.

**FR66.** **Local LLM:** kết nối tới endpoint tương thích OpenAI (Ollama, LM Studio) qua **cùng một đường cấu hình** với BYOK.

**FR67.** **API key được lưu trong keychain / credential manager của hệ điều hành.** Không lưu dạng văn bản thuần trong file dự án hay file cấu hình, không đồng bộ đi đâu.

**FR68.** Cấu hình AI (nhà cung cấp, mô hình, tham số sinh) đặt ở **tầng toàn cục**, **ghi đè được theo từng Tác phẩm**.

**FR143.** Người dùng **thử kết nối** tới nhà cung cấp AI đã cấu hình; kết quả là thành công hoặc một lỗi tường minh.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

#### Prompt

**FR69.** **Custom prompt theo thể loại** (tiên hiệp, khoa học, pháp lý, báo chí…) và theo quy chuẩn dịch. Prompt tồn tại ở cả hai tầng — toàn cục và theo Tác phẩm; **tầng Tác phẩm thắng**. 🔵 2026-11-04: thư viện prompt có hai loại bộ, prompt dịch (FR69) và chỉ dẫn Proofreader (FR160); luật "tầng Tác phẩm thắng" áp riêng trong từng loại.

> **Vì sao đây là cơ chế chính chứ không phải tính năng phụ:** phạm vi đã chốt là *mọi lĩnh vực* với cặp ngôn ngữ cố định. Custom prompt chính là thứ khiến **một công cụ phục vụ được nhiều lĩnh vực** mà không cần nhiều chế độ riêng.

#### Smart RAG Injector

**FR70.** Trước mỗi lần gọi AI, hệ thống quét câu nguồn và **chèn động vào prompt**: (a) các thuật ngữ Glossary xuất hiện trong câu, kèm bản dịch đã chốt **và ghi chú của mục**; (b) các segment tương tự tìm được trong TM; (c) khi dịch, **ba câu đứng ngay trước** trong cùng Chương, làm ngữ cảnh chỉ đọc, kèm bản dịch đã lưu nếu câu đó đã được dịch.

> 🔵 2026-11-03 qua `correct-course` (AD-65, AD-66, Ice ký): trước ngày này FR70 chỉ có (a) không kèm ghi chú, và (b).

> **Câu kề (c) áp dụng cho mọi đường dịch.** Dịch một câu, dịch lô (vùng chọn hay cả Chương) và thử lại đều mang câu kề, nên câu được thử lại có cùng ngữ cảnh như lần dịch đầu. Câu kề không lấy từ Chương khác, và câu đã cắt bỏ khỏi bản dịch không bao giờ được gửi, kể cả làm ngữ cảnh. Câu kề chỉ để mô hình đọc: chữ mô hình chép lại từ câu kề không bao giờ thành kết quả. Không có biến prompt hay tuỳ chọn nào tắt phần này.

> **Ghi chú của mục Glossary (a)** là chỗ giữ xưng hô, giới tính và cách gọi của nhân vật nhất quán giữa các Chương, vì câu kề không vượt ranh Chương. Ghi chú được gửi trọn, không giới hạn độ dài; người dùng thấy chi phí qua FR76. Người dùng biết ghi chú được gửi đi nhờ FR47.

> **Chỉ mục đã chốt được chèn.** Mục còn ở trạng thái *chờ chốt bản dịch* (FR114) không tham gia ép AI — chèn một trường trống vào prompt là vô nghĩa, và tệ hơn là gợi ý cho mô hình rằng thuật ngữ đó không có bản dịch quy ước.

> **Ưu tiên cặp TM của chính người dùng** (FR118). Cặp xuất xứ khác chỉ chèn khi không đủ, và phải đánh dấu rõ trong prompt là văn phong tham khảo.
> **🔑 Đây là chỗ TM và Glossary nhân giá trị cho nhau thay vì là hai tính năng rời.** Ngoài việc ép AI dùng đúng thuật ngữ, việc chèn *"những câu tương tự trước đây được dịch thế này"* khiến AI học **phong cách của chính người dùng** thay vì áp phong cách chung.

**FR71.** Người dùng **xem được prompt cuối cùng đã gửi đi**, bao gồm toàn bộ phần chèn động.

> Yêu cầu này phục vụ trụ #1: nếu người dùng không nhìn được vào hộp đen thì họ không thể là người quyết định. Nó cũng là công cụ chẩn đoán duy nhất khi AI không tuân thủ Glossary.

> 🔵 2026-11-01: dịch nhanh (FR153–FR158) nằm ngoài FR71. Prompt của nó cố định, không có phần chèn động, và phần thay đổi duy nhất là chữ đang hiện trên màn hình (AD-64 mục 11). FR76 vẫn áp dụng.

#### Luồng dịch

**FR72.** Kết quả AI hiện ở **panel AI Translation** và **không tự động ghi vào Editor**. Người dùng chủ động đưa sang.

> 🔵 2026-11-01: kết quả dịch nhanh hiện ngay tại chỗ đang duyệt (FR154, FR155), không qua panel này, và không đưa sang Editor được.

> 🔵 2026-11-29: một lượt dịch một câu ra ba bản, và người dùng chọn bản nào thì chỉ bản đó được đưa sang (FR162).

**FR73.** Dịch theo **từng segment** và theo **lô nhiều segment liên tiếp**, **huỷ được giữa chừng**.

> 🔵 2026-11-29: dịch **một câu** trả ba bản; dịch vùng chọn, cả Chương và thử lại giữ một bản (FR162).

**FR74.** Kết quả hiện **dần theo dòng chảy (streaming)** khi mô hình đang sinh, không bắt người dùng chờ trọn câu trả lời.

> 🔵 2026-11-29: với dịch một câu, ba bản cùng hiện dần, mỗi bản ở chỗ của nó (FR162).

**FR75.** Khi gặp lỗi mạng hoặc lỗi API: thông báo rõ nguyên nhân, **không mất công việc đang làm**, và cho phép thử lại **do người dùng chủ động**. Hệ thống **không được tự động thử lại nhiều lần** — với BYOK, mỗi lần gọi là tiền của người dùng.

**FR76.** Hiển thị số token đã dùng và **ước tính chi phí** cho mỗi lần gọi.

> 🔵 2026-11-29: lượt dịch một câu ra ba bản vẫn là một lần gọi, nên chỉ có một dòng token và chi phí cho cả lượt (FR162).

**FR162.** **Dịch một câu ra ba bản.** Khi người dùng dịch một câu, một lần gọi trả về ba bản cùng nghĩa nhưng khác cách diễn đạt, hiện cạnh nhau ở panel AI Translation để so và chọn.

- **Ba bản.** Khác nhau về từ ngữ và cấu trúc câu, cùng giữ sắc thái của nguồn. Không bản nào bỏ thuật ngữ đã chốt ở Glossary (FR46–FR55). Không có nút riêng: lệnh Dịch một câu luôn ra ba bản.
- **Hiện dần và huỷ được.** Ba bản hiện dần (FR74), huỷ được giữa chừng; bản đã nhận được thì giữ lại và vẫn đưa sang được.
- **Đưa sang Editor.** Mỗi bản có nút đưa sang riêng. Không bản nào tự ghi vào Editor (FR72). Người dùng đổi qua lại giữa các bản của cùng lượt khi ô chưa bị sửa thì không bị hỏi ghi đè; sửa dù một chữ thì vẫn hỏi.
- **Nhận ít hơn ba bản** là một trạng thái có tên, nói rõ nhận được mấy trên ba, không phải lỗi im lặng. Không nhận được bản nào thì báo lỗi riêng.
- **Bản không chọn không được lưu.** Không vào `.atproj`, không vào TM.
- **Chi phí.** Một dòng token và chi phí ước tính cho cả lượt (FR76).
- **Không đổi.** Dịch vùng chọn, dịch cả Chương, thử lại và Dịch nhanh (FR153–FR158) vẫn một bản.

> **Tiêu chí nghiệm thu cho FR162:**
> - Chọn một câu, bấm Dịch: panel hiện ba bản theo thứ tự, mỗi bản có nút đưa sang riêng.
> - Đưa bản 2 sang: Editor nhận đúng chữ bản 2, hai bản kia còn trên màn.
> - Đưa bản 2 sang khi ô đang giữ đúng chữ bản 1 của lượt đó: ghi ngay, không hỏi. Sửa một chữ ở ô rồi đưa bản khác sang: có hỏi ghi đè, và chưa ghi byte nào khi người dùng từ chối.
> - Mô hình chỉ trả một hoặc hai bản: panel hiện các bản có, kèm dòng "Nhận được N trên 3 bản".
> - Huỷ khi bản 1 đã có và bản 2 đang chảy: chữ đã nhận ở lại và đưa sang được.
> - Lỗi mạng giữa chừng: chữ đã nhận ở lại trên màn, báo lỗi, không đưa sang được, không tự thử lại (FR75).
> - Dịch vùng chọn, cả Chương, thử lại, Dịch nhanh: kết quả vẫn một bản, prompt giống từng byte với trước thay đổi.
> - Một lượt ba bản: đúng một dòng token và chi phí, bằng số nhà cung cấp trả.

> Thêm 2026-11-29 qua `correct-course` (AD-70). Ice quyết: một lượt gọi ra ba khối; lệnh Dịch một câu luôn ra ba bản; ba bản khác nhau tự do, không văn phong đặt tên; đổi giữa các bản chưa sửa không hỏi ghi đè.

**FR145.** Từ màn Xem prompt, người dùng **gửi lại đúng prompt đã lắp**. Kết quả chỉ về panel Đề xuất AI (FR72).

> 🔵 2026-11-29: Gửi lại một lượt một câu trả lại ba bản như lần đầu (FR162).

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

#### Dịch nhanh

> Thêm 2026-11-01 qua `correct-course` cho AD-64, Ice ký cùng ngày. Bảng chờ Glossary và màn xem trước nhập URL đầy câu tiếng Trung, tiếng Anh mà người dùng phải hiểu để quyết nhận hay bỏ; dịch những câu đó bằng mô hình chính thì đắt và kết quả không dùng lại được. Phần bấm tay ở FR154 đã có ở `abfd6026` với cấu hình chính và kết quả trong bộ nhớ; phần còn lại chưa dựng.

**FR153.** **Cấu hình dịch nhanh riêng:** người dùng khai nhà cung cấp, endpoint, mô hình và API key riêng cho dịch nhanh, thường là một mô hình giá rẻ. Cấu hình này dùng chung cho mọi Tác phẩm và không ghi đè theo Tác phẩm, khác FR68. Để trống cả endpoint lẫn mô hình thì cú bấm dịch nhanh dùng trọn cấu hình AI ở tầng toàn cục, không theo ghi đè của Tác phẩm. Khai một trong hai thì báo chưa cấu hình, không mượn phần còn lại của cấu hình chính.

**FR154.** **Câu dịch tham khảo ở bảng chờ Glossary:** dưới ví dụ ngữ cảnh của hàng đang mở (FR53), câu đã có bản dịch trong Tác phẩm thì hiện bản dịch đó kèm nhãn nguồn. Chưa có thì người dùng bấm để dịch nhanh câu đó. Nút mang nhãn `Dịch thử`. Kết quả hiện dần (FR74), huỷ được, ghi rõ là tham khảo, và mỗi lượt hiện số token cùng chi phí ước tính (FR76).

**FR155.** **Dịch khối ở màn xem trước nhập URL:** màn xem trước bắt buộc của đường nhập URL (FR123) chia nội dung bóc được thành các khối để người dùng giữ hoặc loại từng khối. Ở đó người dùng bấm để dịch nhanh các khối đang thấy, phân biệt nội dung với rác, kể cả khi chưa có Tác phẩm nào được tạo. Câu dịch chỉ giúp đọc; quyết định giữ hay loại vẫn do người dùng. Mỗi lượt hiện số token cùng chi phí ước tính (FR76).

**FR156.** **Tuỳ chọn tự dịch nhanh, mặc định tắt:** khi bật, hệ thống tự dịch nhanh chữ đang hiện: hàng đang mở ở FR154 và các khối đang thấy ở FR155. Tuỳ chọn chỉ có tác dụng khi cấu hình dịch nhanh đã khai riêng, nên mô hình chính không bao giờ tự chạy. Không dịch trước, không chạy nền, không chạy khi màn đã đóng, và không bắt đầu khi một lô dịch thật đang chạy. Tắt tuỳ chọn thì dừng ngay. Chỗ đã lỗi không tự thử lại; người dùng bấm mới thử lại (FR75). Cả ứng dụng chỉ có một lượt dịch nhanh tại một thời điểm: màn khác thấy trạng thái đang bận, và cuộn tiếp không huỷ lượt đang chạy.

**FR157.** **Kết quả dịch nhanh giữ đến khi người dùng dọn:** mỗi chuỗi nguồn lưu một bản và dùng lại được ở mọi Tác phẩm mà không gọi AI lần nữa, kể cả sau khi đổi mô hình. Hai chuỗi chỉ khác dạng chuẩn Unicode hoặc khoảng trắng hai đầu tính là một; ví dụ ngữ cảnh đã bị cắt (FR53) là một chuỗi riêng. Chỉ kết quả trọn vẹn được lưu, và các khối đã nhận đủ vẫn được giữ khi lượt bị huỷ giữa chừng. Kết quả ghi rõ mô hình đã dịch, và người dùng bấm `Dịch lại` để thay bản cũ.

> **Đây không phải bản dịch của Tác phẩm.** Dịch nhanh không ghi vào Editor (FR72), TM hay Glossary, và không nằm trong `.atproj`. Mất dữ liệu này chỉ tốn tiền dịch lại, không mất công việc nào: kho lưu hỏng thì ứng dụng vẫn chạy, dịch nhanh báo lỗi.

**FR158.** **Chế độ dọn dữ liệu dịch nhanh:** Cài đặt → Dữ liệu hiện số câu đã lưu, dung lượng và số câu theo từng mô hình. Người dùng dọn tất cả, hoặc dọn các câu đã dịch quá một số ngày tự chọn; tuổi tính từ lúc dịch, không phải lần dùng gần nhất. Dọn huỷ lượt đang chạy, và dọn xong dung lượng trên đĩa giảm thật. Ứng dụng không tự dọn và không đặt trần dung lượng.

#### Ranh giới

**FR77.** **Ứng dụng phải hoạt động đầy đủ khi không cấu hình AI.** Mọi năng lực ngoài C6 và C7 — Library, Workspace, từ điển, Glossary, TM, export/import — phải chạy được mà không cần một API key nào.

> Đây là điều kiện tồn tại của định vị local-first, và cũng là lý do Giai đoạn 1 tự nó đã vượt QuickTranslator mà chưa cần đến AI.

---

### 6.7 C7 — AI Proofreader

**FR80.** Quét **chính tả và ngữ pháp tiếng Việt** trên bản dịch của người dùng.

**FR81.** **Đối chiếu bản dịch với bản gốc**, đánh dấu những đoạn nghi **dịch sai**, **dịch thoát nghĩa quá xa**, hoặc **cấu trúc câu tối nghĩa**.

> **Tiêu chí nghiệm thu cho FR81:** độ chính xác của phán đoán này không nghiệm thu được theo lối thông thường — không có đáp án đúng để đối chiếu. Thứ **đo được** là **tỷ lệ báo động giả**: số phát hiện mà người dùng đánh dấu *"không phải lỗi"* (FR84) trên tổng số phát hiện. Ngưỡng nghiệm thu là **tỷ lệ đó đủ thấp để người dùng không tắt hẳn tính năng**. Đây là chỉ số duy nhất phản ánh đúng giá trị thật của proofreader, và nó neo trực tiếp vào FR84.

**FR82.** Proofreader chạy **theo yêu cầu của người dùng** (trên một segment, một Chương, hoặc vùng đang chọn), **không chạy nền liên tục**.

> **Vì sao không chạy nền:** với BYOK, quét nền liên tục là tính phí ngoài ý muốn. Với local LLM, nó chiếm tài nguyên máy suốt phiên làm việc. Cả hai đều là chi phí người dùng không chọn.

**FR83.** Mỗi phát hiện gồm: **loại lỗi**, vị trí, **giải thích ngắn**, và **đề xuất sửa**. Người dùng chấp nhận hoặc bỏ qua **từng phát hiện một**.

**FR84.** **Bỏ qua có ghi nhớ:** khi người dùng đánh dấu một phát hiện là *"không phải lỗi"*, lần quét sau không báo lại phát hiện đó trong cùng Tác phẩm.

> Không có cơ chế này thì proofreader sẽ lặp lại cùng một cảnh báo sai ở mỗi lần quét, và người dùng sẽ tắt hẳn nó đi — mất luôn phần cảnh báo đúng.

**FR85.** **Proofreader không được tự sửa văn bản.** Mọi thay đổi phải do người dùng chấp nhận.

**FR86.** Kết quả proofread hiển thị **ngay tại chỗ trên Editor** (đánh dấu trên đúng đoạn văn), không phải một danh sách rời bắt người dùng tự đối chiếu vị trí.

**FR150.** Ứng dụng hiện **tỉ lệ đã nhận · không phải lỗi · bỏ qua** của các phát hiện Proofreader.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

**FR160.** **Chỉ dẫn riêng cho Proofreader.** Người dùng viết thêm chỉ dẫn cho lượt quét, ví dụ quy ước viết số, hoặc *"chỉ so bản dịch với bản gốc của chính câu đó"*. Chỉ dẫn được lưu thành một bộ trong thư viện prompt (FR69), tách biệt với bộ prompt dịch.

- **Chỉ sửa phần chỉ dẫn.** Phần quy định cách AI trả kết quả do ứng dụng giữ, người dùng không sửa được, để một chỉ dẫn không làm mất phát hiện. Chỉ dẫn khiến AI trả lời sai định dạng thì các câu đó được báo là **chưa quét**, không bao giờ là *không có lỗi*.
- **Hai tầng.** Một bộ mặc định ở tầng Global áp cho mọi Tác phẩm. Mỗi Tác phẩm chọn một trong ba: **theo Global**, **không dùng chỉ dẫn**, hoặc **một bộ cụ thể**. Lựa chọn của Tác phẩm đi theo `.atproj` (FR97).
- **Bộ chỉ dẫn và bộ prompt dịch tách nhau hoàn toàn.** Hai loại cùng nằm trong thư viện prompt nhưng không bao giờ lẫn: lượt quét chỉ thấy bộ chỉ dẫn, lượt dịch chỉ thấy bộ prompt dịch, và hai bộ khác loại được trùng tên. Trong cùng loại, bộ tầng Tác phẩm che bộ Global cùng tên (FR69). Tác phẩm chọn một tên chỉ có ở Global vẫn dùng được bộ đó.
- **Chữ thuần.** Thân bộ chỉ dẫn được gửi nguyên văn: các biến của prompt dịch không có nghĩa ở đây và không được mở rộng. Thân rỗng nghĩa là không có chỉ dẫn.
- **Chi phí.** Chỉ dẫn được gửi lại ở mỗi lô của lượt quét và không có trần độ dài; token của nó nằm trong mức dùng của lượt (FR76).
- **Không rơi im lặng.** Bộ đã chọn có thể không còn: bị xoá, bị đổi tên trong lúc Tác phẩm đang đóng, hay `.atproj` được chép sang máy không có bộ đó. Khi đó lượt quét dừng trước khi gọi AI và báo **tên bộ bị thiếu** cùng tầng đặt lựa chọn đó. Ô chọn hiện tên đã mất kèm dấu thiếu, không để trống. Ứng dụng không tự quét bằng chỉ dẫn gốc.
- **Ranh giới với FR97.** `.atproj` vẫn mở được nguyên vẹn trên máy khác; cái không đi theo tệp chỉ là thân của bộ Global mà Tác phẩm đã chọn, nên lượt quét dừng và báo tên bộ thiếu, không quét sai. Chỉ dẫn muốn đi theo Tác phẩm thì lưu ở tầng Tác phẩm. Sửa bộ Global vẫn ăn vào mọi Tác phẩm đã chọn nó.
- **Đổi tên và xoá.** Đổi tên một bộ thì lựa chọn của Tác phẩm đang mở đi theo tên mới; lựa chọn Global đi theo khi bộ được đổi tên ở tầng Global. Tác phẩm đang đóng giữ tên cũ và gặp báo thiếu bộ ở lượt quét kế tiếp. Xoá một bộ mà lựa chọn của Tác phẩm đang mở hoặc lựa chọn Global đang trỏ tới thì cần xác nhận, và màn xác nhận nói đúng một hậu quả: lượt quét sau sẽ báo thiếu bộ, hoặc bộ Global cùng tên sẽ thay vào. Xoá không tự bỏ chọn.
- **Mỗi lượt quét ghi lại bộ chỉ dẫn đã dùng** (hoặc "không có"), để về sau tỉ lệ ở FR150 tách được theo chỉ dẫn. Cách đếm FR150 hiện tại không đổi; lượt quét có trước tính năng này không mang thông tin chỉ dẫn.
- Không chọn chỉ dẫn nào thì Proofreader quét đúng như trước. Màn xem prompt cuối cùng (FR71) chưa áp cho lượt quét; việc này nằm ở mục Deferred của spine.
- **Nghiệm thu:**
  - Global chọn bộ B, hai Tác phẩm đều ở "theo Global" và không có bộ Tác phẩm nào tên B: quét ở cả hai thì cả hai dùng chỉ dẫn của B.
  - Global chọn B, một Tác phẩm chọn bộ A: Tác phẩm đó dùng A. Tác phẩm chọn "không dùng chỉ dẫn": quét đúng như khi chưa có tính năng này, dù Global có chọn.
  - Một bộ tầng Tác phẩm trùng tên với bộ Global và được chọn: lượt quét dùng thân bộ tầng Tác phẩm.
  - Xoá bộ Global mà Tác phẩm đang mở chọn, không còn bộ cùng tên ở tầng Tác phẩm, rồi quét: lượt quét báo thiếu bộ, nêu tên, và không có lời gọi AI nào.
  - Chỉ dẫn khiến AI trả văn xuôi thay vì kết quả đọc được: các câu của lô được tính vào số chưa quét, không câu nào được báo là không có lỗi.
  - Không chọn chỉ dẫn nào ở cả hai tầng: kết quả quét giống hệt bản trước tính năng này.
  - Một bộ dịch và một bộ chỉ dẫn cùng tên tồn tại song song: lượt quét chỉ thấy bộ chỉ dẫn, lượt dịch chỉ thấy bộ dịch.
  - Sau mỗi lượt quét, bộ chỉ dẫn đã dùng (hoặc "không có") được ghi lại.

> Thêm 2026-11-04 qua `correct-course` (AD-68). Ca thúc đẩy: Proofreader báo *dịch lệch nghĩa* cho câu 5.2萬美元 → 52.000 USD, với lời giải thích trích con số 25萬美元 của câu đứng trước trong cùng lô.

---

### 6.8 C8 — Cầu nối Reviewer: Export / Import / Diff

> Luồng này **không phải tính năng phụ**. Reviewer không bắt buộc cài app, nên trao đổi file là **cầu nối duy nhất** tới nhóm review. Không có nó, AuraTranslate cắt người dùng khỏi nhóm của họ.

#### Xuất

**FR87.** Xuất **`.docx` dạng bảng hai cột**: cột trái văn bản gốc, cột phải bản dịch, **đối xứng theo segment**.

> *(FR121 mang số cuối dãy theo quy ước không đánh số lại — bổ sung 2026-08-03 theo yêu cầu của chủ dự án, sau khi `bmad-ux` dựng màn hình xuất và phát hiện PRD chưa có định dạng phục vụ việc đăng bài.)*

**FR121.** **Xuất `.docx` một khối, đối xứng theo đoạn — dành cho việc đăng bài.** Vẫn là bảng hai cột, nhưng **một hàng duy nhất cho cả Chương** và **không đường kẻ ngang**: cột trái nguyên văn, cột phải bản dịch, hai ô giữ **đúng số lần xuống đoạn như nhau** để hai bên vẫn đối chiếu được bằng mắt.

**Điều kiện nghiệm thu:** bôi đen cột phải rồi dán sang trình soạn thảo của website phải ra **văn bản liền mạch**, không kèm mảnh vụn bảng biểu. Phạm vi xuất theo FR89 như mọi định dạng khác.

Hai ràng buộc đi kèm:

- **Không nhập lại được.** Định dạng này không giữ ranh giới câu nên FR90/FR91 không áp dụng cho nó. Nó nằm **ở cuối vòng khứ hồi**, cùng nhóm với text thuần — và **màn hình xuất phải nói rõ điều đó ngay lúc chọn định dạng**, không để trong tài liệu hướng dẫn.
- **Câu chưa xác nhận không được đánh dấu trong file xuất.** Một nền màu hay một dòng ghi chú xen giữa văn xuôi sẽ đi thẳng vào bài đăng. Thay vào đó, khi phạm vi xuất còn câu chưa xác nhận thì **cảnh báo trước lúc xuất**, để người dùng quyết định.

> **Vì sao là một FR riêng chứ không phải một tuỳ chọn của FR87:** FR87 đối xứng theo **segment** để reviewer sửa rồi nhập ngược về; FR121 đối xứng theo **đoạn** để copy trọn sang website. Khác đơn vị, khác mục đích, và khác vị trí trong vòng khứ hồi. Gộp chúng thành hai ô tick của cùng một định dạng sẽ khiến người dùng chọn nhầm bản cắt đứt vòng học hỏi mà không hề biết mình vừa chọn gì.

**FR88.** Xuất **`.md` hoặc text thuần**, **bảo lưu hình ảnh và alt-text đã dịch** (FR44) **cùng chú thích ảnh đã dịch** (FR129). Hình ảnh được tham chiếu theo **kiểu người dùng chọn ở FR130** — *(mệnh đề này làm rõ ngày 2026-08-03: trước FR127 ảnh không nằm trong `.atproj` nên "bảo lưu liên kết hình ảnh" chỉ có một nghĩa; nay nó có hai và phải chọn.)*

**FR89.** Xuất theo một Chương, nhiều Chương đã chọn, hoặc cả Tác phẩm.

> *(FR130–FR131 mang số cuối dãy theo quy ước không đánh số lại — bổ sung 2026-08-03 cùng với vai **Người dịch bài đăng** ở §2.)*

**FR130.** **Chọn cách xuất hình ảnh: theo link gốc, hoặc theo file ảnh.** Lựa chọn nằm trên màn hình xuất và áp cho từng lần xuất, cùng khuôn với phạm vi xuất ở FR89.

- **Theo link gốc** — tài liệu xuất ra trỏ tới **URL ảnh của bài gốc** (FR127). Đây là thứ người đăng cần để dựng lại bài trên website.
- **Theo file ảnh** — ảnh đi kèm tài liệu xuất, lấy từ `.atproj`.

**Ràng buộc:** chỉ chọn được *theo link gốc* khi ảnh **có URL gốc lưu kèm**. Ảnh do người dùng tự thêm không có URL — khi phạm vi xuất chứa những ảnh như vậy, **màn hình xuất phải nói rõ ảnh nào sẽ không có link**, không được im lặng bỏ qua.

> **Vì sao phải nói ra thay vì âm thầm rơi:** người dùng phát hiện ảnh thiếu **sau khi đã gửi file đi** thì mất một vòng qua lại với người đăng. Đây cùng một hạng lỗi với ràng buộc *"không nhập lại được"* của FR121 — thông tin phải xuất hiện **ngay lúc chọn**, không nằm trong tài liệu hướng dẫn.

**FR131.** **Xuất khối ghi nguồn.** Năm trường: bốn trường xuất xứ tài liệu của FR128 — **tác giả · tên báo/website · URL bài gốc · ngày đăng gốc** — cộng **tên người dịch**, đặt **một lần ở cấu hình toàn cục** và không phải gõ lại mỗi bài.

Khối này **bật/tắt được** và áp cho **mọi định dạng xuất**: FR87, FR88 và FR121.

> **Mặc định tắt.** Chủ dự án đã chốt ngày 2026-08-03 rằng luồng đăng truyện **chỉ cần đúng định dạng file, không cần tiêu đề hay ghi chú đầu bài**. FR131 không đảo quyết định đó — nó phục vụ một vai khác xuất hiện sau (**Người dịch bài đăng**, §2), nơi ghi nguồn là bắt buộc. Truyện xuất ra vẫn sạch như trước trừ khi người dùng chủ động bật.

> **Vì sao ghi nguồn phải là một thao tác của công cụ chứ không của người đăng:** với bài báo, ghi tác giả và link bài gốc thường **là điều kiện của giấy phép bài gốc**, không phải phép lịch sự. Người đăng không cài app, không biết bài này dịch từ đâu, và đang làm việc từ một file. Thứ gì không nằm trong file thì không tồn tại với họ.

**FR152.** Khi xuất, người dùng chọn: **đánh số câu** · **kèm phụ lục thuật ngữ đã chốt** · **đánh dấu câu chưa xác nhận** (chỉ ở bản hai cột; FR121 không đổi).

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

**FR163.** **Sao chép bản dịch vào clipboard để dán thẳng sang Google Docs hoặc trình soạn thảo website, không qua tệp.** Nội dung chép là **chữ thuần**: đoạn của bản dịch theo cấu trúc đoạn của chính nó (AD-46), mỗi đoạn một dòng, đúng cách ghép đoạn của bản xuất text thuần (FR88). Câu bị cắt (FR133) không có mặt. Câu chưa dịch bị bỏ qua.

- **Lệnh một bấm cho Chương đang mở,** có ở ba chỗ: **Chế độ đọc**, **Workspace** và **màn Xuất**. Ở Chế độ đọc và Workspace, lệnh chép ngay, không mở màn nào, và nội dung chỉ là **thân bài**: không dòng tiêu đề Chương, không khối ghi nguồn (FR131), không tuỳ chọn FR152.
- **Trên màn Xuất,** nút Sao chép chép **đúng phạm vi đang chọn** (FR89) và kèm khối ghi nguồn khi công tắc FR131 đang bật. Phạm vi một Chương thì chỉ thân bài như lệnh một bấm. Phạm vi nhiều Chương thì mỗi Chương mở đầu bằng dòng tiêu đề, để các Chương không dính vào nhau. Các tuỳ chọn FR152 (đánh số câu, phụ lục thuật ngữ, đánh dấu câu chưa xác nhận) **không áp** cho bản chép.
- **Ngoặc kép cong.** Bản chép đổi ngoặc kép thẳng thành ngoặc cong như bản xuất để đăng: lệnh một bấm luôn đổi, nút ở màn Xuất theo ô chọn ngoặc cong đang chọn. Bản dịch trong kho không đổi. *(Thêm 2026-12-08, Ice chốt lúc cắt story.)*
- **Ảnh:** chú thích ảnh đã dịch (FR129) giữ đúng chỗ, mỗi chú thích một dòng. Ảnh có URL gốc (FR127) thì có thêm một dòng `[Ảnh: <alt-text>] <URL>` ngay trước chú thích, cùng dạng với bản xuất text thuần theo link gốc. Ảnh không có URL chỉ còn chú thích; khác bản xuất text thuần, bản chép không ghi tên tệp ảnh vì tên tệp vô nghĩa ở nơi dán. Lựa chọn *theo file ảnh* của FR130 không áp, vì chữ thuần không mang được tệp.
- **Chép luôn, báo sau.** Câu chưa xác nhận không chặn lệnh chép và không được đánh dấu trong nội dung chép. Sau khi chép, một thông báo nói đã chép, kèm số câu chưa xác nhận, số câu chưa dịch đã bỏ qua và số ảnh không có URL khi các số này khác 0.
- **Không rơi im lặng.** Clipboard từ chối thì báo lỗi, không báo đã chép. Chương không có câu nào đã dịch thì không chép và báo lý do, thay vì chép một chuỗi rỗng.

> **Vì sao chữ thuần, không HTML:** Ice chốt 2026-12-08. Bản xuất không mang định dạng trong câu, nên HTML chỉ thêm kiểu tiêu đề, ảnh nằm trong bài và link bấm được. Chữ thuần dùng lại bộ dựng text có sẵn và dán sạch ở mọi nơi nhận.

> **Vì sao lệnh một bấm không kèm khối ghi nguồn:** công tắc FR131 chỉ sống trong màn Xuất và luôn mở ở trạng thái tắt, nên lệnh một bấm không có trạng thái nào để theo. Ice chốt 2026-12-08: muốn ghi nguồn thì chép từ màn Xuất với công tắc bật, hoặc xuất tệp. Hành vi của màn Xuất không đổi.

- **Nghiệm thu:**
  - Một Chương có ba đoạn bản dịch, bấm Sao chép ở Chế độ đọc rồi dán vào Google Docs: ra đúng ba đoạn, không dòng tiêu đề, không mảnh vụn bảng biểu. Phép dán thật vào Google Docs và một trình soạn thảo website (WordPress) là kiểm tay của Ice, ghi nợ `Chủ: Epic 8`.
  - Chương có câu bị cắt và câu chưa dịch: nội dung chép không chứa cả hai, và thông báo nêu số câu chưa dịch đã bỏ qua.
  - Chương có câu chưa xác nhận: lệnh chép xong không hỏi, thông báo nêu số câu chưa xác nhận.
  - Màn Xuất, phạm vi ba Chương, công tắc ghi nguồn bật: nội dung chép có ba dòng tiêu đề và khối ghi nguồn. Một trong ba Chương đó chép bằng lệnh một bấm: không tiêu đề, không ghi nguồn.
  - Màn Xuất bật đánh số câu và phụ lục thuật ngữ: nội dung chép không có số câu và không có phụ lục.
  - Ảnh có URL gốc ra chú thích kèm dòng URL; ảnh không URL ra chú thích, và thông báo nêu số ảnh không có URL.
  - Clipboard từ chối ghi: thông báo lỗi, không có thông báo đã chép.
  - Chương không có câu nào đã dịch: clipboard giữ nguyên nội dung cũ, thông báo nói lý do.
  - Gõ một câu trong Workspace rồi bấm Sao chép ngay, chưa rời câu: câu vừa gõ có trong nội dung chép.

> Thêm 2026-12-08 qua `correct-course`. Ca thúc đẩy: đăng bản dịch lên Google Docs hoặc website phải xuất `.docx`, mở tệp, bôi đen rồi copy (nỗi đau §1 số 2; nghiệm thu FR121).

#### Nhập

**FR90.** Nhập lại file `.docx` / `.md` mà Reviewer đã chỉnh sửa, vào đúng Tác phẩm hiện có.

**FR91.** **Segment alignment:** hệ thống khớp cấu trúc đoạn giữa file nhập và dữ liệu sẵn có. Những segment **không khớp được phải hiện ra cho người dùng nối tay** — mẫu chuẩn của ngành là *máy khớp, người sửa*, không phải máy khớp im lặng.

#### Diff Viewer

**FR92.** **Review Mode:** workspace chuyển sang bố cục **hai cửa sổ side-by-side** — trái là bản dịch của người dùng, phải là bản đã nhập từ Reviewer.

**FR93.** Trong Review Mode, **ẩn văn bản gốc** và dùng thuật toán diff **bôi màu phần thêm / xoá / sửa** giữa hai bản dịch. Người dùng chỉ cần lướt để đối chiếu.

**FR94.** Từ Review Mode, **chấp nhận từng thay đổi** vào bản dịch của mình, hoặc bỏ qua.

#### Đường bảo hiểm

**FR95.** Việc nhập bản review **kích hoạt cơ chế thu hoạch thuật ngữ (FR54) một cách độc lập** — kể cả khi người dùng **không bao giờ mở Review Mode**.

> **🔑 Đây là FR quan trọng nhất của C8, và nó tồn tại vì một rủi ro chưa giải được.** Nguyên nhân gốc của việc người dịch không xem lại bản review vẫn chưa xác định, nên **không thể khẳng định Diff Viewer sẽ được dùng thật**. FR95 bảo đảm công sức của reviewer vẫn chuyển hoá thành giá trị ngay cả trong kịch bản xấu nhất — nơi FR92–FR94 không bao giờ được mở tới.

---

### 6.9 C9 — Dự án & dữ liệu

#### Nguồn sự thật

**FR96.** Mỗi Tác phẩm được lưu thành **một `.atproj` trên đĩa**. Đây là **nguồn sự thật**; người dùng copy, sao lưu và di chuyển tự do.

**FR97.** `.atproj` **tự chứa** mọi thứ thuộc về Tác phẩm: văn bản nguồn, bản dịch, segment, lịch sử phiên bản, Glossary dự án, TM dự án, prompt dự án và hình ảnh. **Copy sang máy khác phải mở được nguyên vẹn.** 🔵 2026-11-04: thân bộ chỉ dẫn Proofreader chọn từ tầng Global không nằm trong tệp; lượt quét trên máy thiếu bộ đó dừng và báo tên bộ (FR160).

**FR98.** Một **chỉ mục Library trung tâm** phục vụ tìm kiếm xuyên Tác phẩm (FR8). Chỉ mục này **phải dựng lại được hoàn toàn từ các `.atproj`** — mất chỉ mục không được làm mất dữ liệu.

**FR99.** **Quét lại thư mục:** phát hiện `.atproj` mới xuất hiện, `.atproj` đã bị di chuyển hoặc xoá (mục mồ côi trong Library), và cập nhật chỉ mục tương ứng.

**FR140.** Sau khi quét lại thư mục, ứng dụng **báo những gì đã đổi** (mới · di chuyển · mồ côi). Người dùng **tìm lại** được một mục mồ côi bằng cách chỉ đường dẫn mới, và **dựng lại toàn bộ** chỉ mục Library.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

#### Lưu và phiên bản

**FR100.** **Auto-save định kỳ, không gián đoạn UI.** Không được có gai trễ cảm nhận được khi đang gõ.

**FR101.** **Versioning:** lưu lịch sử các phiên bản dịch của từng segment; xem lại và **khôi phục** được.

**FR102.** **Sao lưu bằng cách copy thư mục là đủ.** Không được yêu cầu một thao tác export riêng để có bản sao lưu dùng được.

**FR141.** Lịch sử phiên bản của một câu ghi **xuất xứ của từng phiên bản** và **so được từng phiên bản với bản đang dùng**.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

**FR142.** Người dùng **mở thư mục của một Tác phẩm** trong trình quản lý tệp của hệ điều hành.

> Thêm 2026-10-13 qua `correct-course` (`change-hoan-thien-giao-dien-theo-mockup`).

#### Phân cấp cấu hình

**FR103.** Mọi cấu hình tồn tại ở **hai tầng**, tầng dự án ghi đè tầng toàn cục (🔵 2026-11-01: trừ cấu hình dịch nhanh, chỉ ở tầng toàn cục, FR153):

| Tầng | Chứa gì |
|---|---|
| **Global** | Cấu hình AI, prompt chung, Glossary toàn cục, TM toàn cục, quy ước chữ Việt toàn cục (FR159), bộ chỉ dẫn Proofreader mặc định (FR160), phím tắt, preset bố cục |
| **Tác phẩm** | Glossary riêng, prompt riêng, TM riêng, quy ước chữ Việt riêng và các luật Global đã tắt (FR159), lựa chọn chỉ dẫn Proofreader: theo Global, không dùng, hoặc một bộ (FR160), **ngôn ngữ nguồn (cố định, đặt lúc tạo)** |

> *Tầng Tác phẩm tương ứng "Project Scope" trong PRD v8.0 — xem Glossary §5.2.*

#### Quyền riêng tư

**FR104.** **Không telemetry.** Ứng dụng không gửi bất kỳ dữ liệu nào ra ngoài, trừ nội dung mà người dùng **chủ động** gửi cho nhà cung cấp AI đã cấu hình. 🔵 2026-11-01: ngoại lệ duy nhất không cần cú bấm là tự dịch nhanh (FR156), chỉ gửi chữ đang hiện tới cấu hình dịch nhanh người dùng đã khai.

---

### 6.10 C10 — Phát hành & tin cậy

> **Ràng buộc nền:** không có kinh phí cho ký số. Mọi bản phát hành **không ký**, không notarize. Đây là ràng buộc thật, không phải thiếu sót cần khắc phục — và nó là **rào cản đón nhận có thật** với người dùng không rành kỹ thuật. Các FR dưới đây tồn tại để bù bằng thiết kế và tài liệu, không bằng tiền.

**FR105.** Phát hành bản cài cho **macOS và Windows** qua **GitHub Releases**.

**FR106.** Công bố **checksum SHA-256** cho mọi artifact phát hành.

**FR107.** **Build công khai qua GitHub Actions**, để bất kỳ ai cũng kiểm chứng được binary khớp với mã nguồn.

**FR108.** **Hướng dẫn cài đặt có ảnh chụp màn hình** cho cả hai hệ điều hành, xử lý tường minh cảnh báo Gatekeeper trên macOS *(chuột phải → Mở)* và SmartScreen trên Windows *(More info → Run anyway)*. 🔵 2026-10-21 (Story 10.6, đo trên macOS 15.8.2): đường chuột phải → Mở chỉ còn đến macOS 14; từ macOS 15 Gatekeeper mở qua System Settings → Privacy & Security → Open Anyway, và hướng dẫn xử lý cả hai đường.

**FR109.** **Màn hình Attribution trong ứng dụng:** liệt kê mọi nguồn từ điển, giấy phép tương ứng và ghi công đầy đủ.

**FR110.** Kèm văn bản giấy phép **GPL v3** và toàn bộ giấy phép của các bộ dữ liệu trong bản phát hành.

**FR111.** Ở Cài đặt → Cập nhật, người dùng **kiểm tra, tải và cài** phiên bản mới ngay trong ứng dụng. Mỗi bước chỉ chạy khi người dùng bấm: bấm Kiểm tra thì thấy có bản mới hay không, kèm số phiên bản, mà chưa tải gì; bấm Cập nhật thì ứng dụng tải, cài, rồi mở lại ở bản mới. **Không kiểm lúc khởi động, không kiểm định kỳ, không tải trước.** Ứng dụng **chỉ cài gói mang chữ ký khớp khoá công khai của dự án** có sẵn trong bản đã cài; thiếu hoặc sai chữ ký thì không cài gì. Trước khi cài, chữ đang gõ được lưu đúng như lúc thoát ứng dụng; lưu không được thì không cài. Lỗi ở bất kỳ bước nào hiện nguyên văn kèm liên kết trang phát hành, để người dùng vẫn tải tay được như trước.

> **Vì sao:** lý do cũ của FR này đúng với một giả định: không có chữ ký thì không xác minh được bản tải về là chính chủ. Giả định đó không còn với gói cập nhật. Gói mang chữ ký minisign của một khoá riêng chỉ dự án giữ, và khoá công khai đi kèm bản đã cài, nên ứng dụng tự xác minh được mà không cần ký mã của Apple hay Microsoft. Ký mã hệ điều hành vẫn không có: lần cài tay đầu tiên vẫn gặp Gatekeeper và SmartScreen (FR108), và bản tải tay vẫn đối chiếu bằng SHA-256 (FR106). Mất khoá riêng thì mọi bản đã cài thôi cập nhật được qua nút, người dùng tải tay một lần sang bản mang khoá mới.
>
> 🔵 2026-12-07 qua `correct-course` (AD-74, Ice ký): trước ngày này FR111 ghi *"Cơ chế cập nhật **chỉ kiểm tra và thông báo** phiên bản mới. **Không tự động tải, không tự động cài.**"* Vế "theo cú bấm, không tự chạy" giữ nguyên; vế "không tải, không cài" bỏ vì chữ ký minisign thay được điều kiện mà nó dựa vào.

**FR112.** **Chính sách gỡ bỏ dữ liệu:** nếu chủ sở hữu một nguồn không xác định được tác giả (VietPhrase) lên tiếng, phải có quy trình gỡ lớp đó khỏi bản phát hành kế tiếp **mà không ảnh hưởng chức năng** — bảo đảm bởi FR36.

---

## 7. Yêu cầu phi chức năng

Phần lớn các ngưỡng dưới đây **không phải phỏng đoán** — chúng đến từ số đo thật của Giai đoạn 0.

### 7.1 Hiệu năng

| ID | Yêu cầu | Ngưỡng | Căn cứ |
|---|---|---|---|
| **NFR1** | Độ trễ Auto-Lookup ~~**đầu-cuối**: từ lúc thả chuột sau khi bôi đen, tới lúc kết quả hiển thị ở Panel Lookup~~ → của **đường Rust** của một lượt tra (xem ghi chú) | **p95 < 100 ms** **[A1]** | Backend đã đo **p50 0,022 ms · p95 0,046 ms**, payload 679 byte — tức backend chỉ tiêu **0,05 ms** trong ngân sách 100 ms. **Toàn bộ phần còn lại (~99,95 ms) dành cho vòng IPC Tauri và render frontend** 🔵 *(Sửa 2026-10-21, Ice ký — Story 10.9, Q2: bỏ vế đầu-cuối. Ngưỡng **p95 < 100 ms** áp cho **đường Rust của lượt tra** (`commands::dict::lookup`), đã đo p95 1,8–2,4 ms trên bốn lớp `.db` thật; vòng IPC Tauri và lượt vẽ của webview không còn là đối tượng đo, không viết mã đo nào cho chúng. Đây là thay đổi tầng PRD.)* |
| **NFR2** | Auto-save không làm gián đoạn thao tác gõ | **Không frame nào vượt 50 ms** trong lúc auto-save chạy | Cụ thể hoá yêu cầu "không có gai trễ" của brief; là điều kiện nghiệm thu cho rủi ro R9 |
| **NFR3** | Tìm kiếm full-text toàn Library | **p95 < 500 ms** trên thư viện 5.000 Chương | **[A6]** 🔵 Đo 2026-10-21 (Story 10.9, macOS, thư viện 5.000 Chương dựng qua đường nhập sản phẩm): p95 xấu nhất 183,9 ms — **ĐẠT**. Số của Story 5.14 là sơ bộ, thay bởi 10.9. Bằng chứng: `_bmad-output/implementation-artifacts/6-18-ban-do/REPORT.md` |
| **NFR4** | Khởi động ứng dụng tới lúc Library dùng được | **< 3 giây** trên thư viện 5.000 Chương | **[A7]** 🔵 Đo 2026-10-21 (Story 10.9, macOS): lạnh trung vị 3.151,7 ms, max 5.770,6 ms; ấm trung vị 3.331,7 ms, max 6.145,0 ms — **VƯỢT**. ⚠️ Lượt đo chạy khi tải máy khoảng 9 (một trình duyệt chạy nền); các phiên yên nhất chỉ trên ngưỡng 0,2–1,7% (lạnh 3.005–3.051 ms), nên trên máy nhàn kết luận có thể lật; Ice ký số này. Số của Story 5.14 là sơ bộ, thay bởi 10.9. Bằng chứng: `_bmad-output/implementation-artifacts/6-18-ban-do/REPORT.md` |
| **NFR5** | Bộ nhớ khi nhàn rỗi | **< 300 MB** | **[A8]** 🔵 Đo 2026-10-21 (Story 10.9, macOS): `phys_footprint` lớn nhất 700.018.688 byte (700,0 MB · 667,6 MiB, pha quay lại Library sau Chế độ đọc), RSS đối chiếu 462,5 MB; riêng Library nhàn đã 422,8 MB — **VƯỢT** theo cả MB và MiB. Số của Story 5.14 là sơ bộ, thay bởi 10.9. Bằng chứng: `_bmad-output/implementation-artifacts/6-18-ban-do/REPORT.md` |

> **Vì sao vẫn đặt ngưỡng dù chưa đo được (NFR3–NFR5):** một ngưỡng tạm sai vẫn nghiệm thu được và vẫn buộc người xây dựng phải đo; một tính từ thì không. Ba ngưỡng này được đánh dấu là tạm và có đường đóng ở Q4.

### 7.2 Dữ liệu & lưu trữ

| ID | Yêu cầu | Ngưỡng |
|---|---|---|
| **NFR6** | Kích thước bản cài kèm toàn bộ từ điển | **[A2]** Trần **500.000.000 byte** *(500 MB thập phân)* cho **payload sản phẩm** — mã, font, dữ liệu từ điển — **không có cơ chế tải thêm sau khi cài**. 🔵 *(Nâng từ 400.000.000 ngày 2026-10-21, thay đổi tầng PRD do Ice ký — xem sửa lần ba. Đo trên build release thật cùng ngày: macOS **432.363.050 byte**, Windows **415.937.424 byte** — ĐẠT.)* 🔵 *(2026-12-21, bản phát hành v1.5.5 với từ điển dict-v5: macOS **467.356.986 byte**, Windows **449.229.431 byte** — ĐẠT, còn dư 32.643.014 byte trên macOS.)* **Bản WebView2 Runtime nhúng trên Windows nằm NGOÀI trần này**; xem giải thích dưới bảng |
| **NFR7** | Tra cứu khi ngoại tuyến | **100%** hoạt động không cần mạng |
| **NFR8** | Độ chính xác dấu tiếng Việt | Chỉ mục tìm kiếm **chính** phải **phân biệt dấu**. Chế độ xoá dấu chỉ được tồn tại như một chỉ mục **phụ**, không bao giờ là mặc định. 🔵 2026-10-28 (AD-61, FR9): "mặc định" nghĩa là chỉ mục chính quyết kết quả cho mọi truy vấn có dấu, và một truy vấn có dấu không bao giờ bị gấp dấu trừ khi tìm chính xác ra 0 kết quả. Chỉ mục phụ chạy ngay từ đầu chỉ khi truy vấn không mang dấu nào, nơi không còn dấu để phân biệt. NFR8 giữ nguyên |
| **NFR9** | Khả năng mang dữ liệu đi | TM xuất được TMX; Glossary, prompt và quy ước chữ Việt (FR159; 🔵 2026-11-03) xuất được định dạng văn bản mở; `.atproj` tự chứa và mở được trên máy khác |
| **NFR10** | Toàn vẹn dữ liệu | Mất chỉ mục Library **không được** làm mất dữ liệu — chỉ mục dựng lại được hoàn toàn từ `.atproj` |

> **NFR6 sửa 2026-08-03 — Ice quyết, sau khi Story 1.2 đổi `webviewInstallMode` sang `offlineInstaller`.** Bản `.msi` trên Windows nhúng trọn WebView2 Runtime (**≈ 127 MB** lúc quyết, tải lúc build. 🔵 Đo 2026-10-21 trong `.msi` thật: 214.156.024 byte.) để giữ lời hứa *cài được khi không có mạng* — cùng lời hứa mà NFR7 và NFR12 đang mang. Runtime đó là thành phần của hệ điều hành, không phải payload của sản phẩm, nên **nó không tính vào trần NFR6** *(lúc đó là 150–200 MB. 🔵 Nay là 500.000.000 byte — xem sửa lần hai và lần ba bên dưới. Mệnh đề "WebView2 nằm ngoài trần" không đổi)*. Hệ quả bắt buộc, không được bỏ: **mọi phép đo dung lượng phải tách hai dòng** — *payload sản phẩm* (đối chiếu với trần) và *WebView2 Runtime nhúng* (ghi ra, không đối chiếu). Nhờ cách phát biểu này, trần vẫn là **một** con số chung cho macOS lẫn Windows. Đường quay lui vẫn còn nếu về sau thấy `.msi` quá lớn để người dùng tải: đổi về `downloadBootstrapper` (mất mệnh đề cài offline) hoặc phát hành NSIS thay `.msi` — cả hai là quyết định ở Story 10.2, không phải ở tầng kiến trúc.

> **NFR6 sửa lần hai 2026-08-05 — Ice quyết, trên SỐ ĐO THẬT: trần 150–200 MB → 400.000.000 byte.**
>
> Story 1.10 dựng xong hai lớp gỡ rời và đo thật. Kết quả **vượt** trần cũ, và trần cũ là thứ được sửa — không phải sản phẩm.
>
> | Khoản | Byte |
> |---|---:|
> | Baseline `.dmg` không font/từ điển | 2.334.696 |
> | Văn bản giấy phép trong bundle | 35.149 |
> | Bộ font | 21.285.713 |
> | `dict-core.db` *(5 nguồn nền)* | 154.464.256 |
> | `dict-thieu-chuu.db` | 5.787.648 |
> | `dict-vietphrase.db` | **160.083.968** |
> | **Payload sản phẩm hôm nay** | **343.991.430** |
> | Trần mới | 400.000.000 |
> | **Dư địa** | **56.008.570** |
>
> **Vì sao nâng trần thay vì cắt dữ liệu.** Ba đường ra kia đều đắt hơn thứ chúng cứu: bỏ một nguồn là bỏ năng lực sản phẩm; bỏ chỉ mục `sense_fts_nd` của riêng lớp gỡ rời làm lược đồ giữa các tệp `.db` khác nhau, buộc đường đọc phải hỏi *"tệp này có bảng đó không?"* trước mỗi truy vấn — tức **mã riêng cho từng nguồn**, đúng thứ FR36 tồn tại để chặn; và tối ưu cờ biên dịch tiết kiệm một lượng **chưa đo được**. Con số 150–200 MB là một **phán đoán trước khi có dữ liệu** *(đặt lúc mới đo 130 MB với ba nguồn)*, không phải một ràng buộc từ người dùng hay từ nền tảng.
>
> 🔴 **Lời hứa GIỮ NGUYÊN: không tải thêm sau khi cài.** Đây là lý do phương án *"NFR6 không tính lớp gỡ rời"* bị loại: nó chỉ đúng nếu lớp gỡ rời **thôi nằm trong bộ cài**, tức phải tải sau — mà lời hứa đó đang chống đỡ cho **NFR7** *(tra cứu ngoại tuyến 100%)* và **NFR12**. Trần dời được; lời hứa thì không.
>
> ⚠️ **Cái giá phải nói thẳng:** người dùng tải **~344 MB** ngay từ đầu *(Windows thêm ~127 MB WebView2)*. Đây là đánh đổi có ý thức để đổi lấy *"cài xong là dùng được, không cần mạng"*.
>
> ⚠️ **Dư địa 56.008.570 byte KHÔNG dành cho tính năng mới.** Hai lớp gỡ rời còn lại — **HVTĐTD** và **Cổ hán văn** — **chưa dựng** *(chưa có nguồn thô; xem `deferred-work.md`)*. VietPhrase một mình ăn 160 MB, nên nếu một trong hai lớp đó hành xử tương tự thì trần 400.000.000 **sẽ vượt lần nữa**. **Đo trước khi hứa** — đây chính là chỗ **[A2]** vẫn còn mở.

> 🔵 **NFR6 sửa lần ba 2026-10-21 — thay đổi tầng PRD, Ice ký trên SỐ ĐO THẬT (Story 10.9, Q1): trần 400.000.000 → 500.000.000 byte.**
>
> Trần 400.000.000 byte đã vượt trên build release thật mà chưa thêm lớp nào: bốn lớp từ điển + font + giấy phép đã là 400.541.421 byte (đo ở Story 10.1). Số dưới đây do `scripts/inspect-release.mjs` đo trên lượt `release.yml` `workflow_dispatch` run `39580744916` (commit `03376ab`), cũng là số mà ghi chú phát hành tự ghi.
>
> | Hệ điều hành | Payload sản phẩm | WebView2 nhúng (ngoài trần) | Bộ cài |
> |---|---:|---:|---:|
> | macOS | 432.363.050 | không nhúng (WKWebView) | 188.852.543 (`.dmg`) |
> | Windows | 415.937.424 | 214.156.024 | 393.306.112 (`.msi`) |
> | Dư địa với trần mới | macOS 67.636.950 · Windows 84.062.576 | | |
>
> Ice chọn 500.000.000 trong hai phương án 450.000.000 và 500.000.000; ở trần này vẫn còn chỗ cho lớp tiếng Anh đã đo (40.333.312 byte). Không gỡ lớp nào; lời hứa *"không tải thêm sau khi cài"* giữ nguyên. WebView2 trên Windows nằm trong bảng Binary của `.msi`, không phải một tệp cài ra, nên phải đọc từ chính bộ cài.

> **NFR8 giải thích:** Giai đoạn 0 đo được `unicode61` mặc định gộp `má / ma / mà / mả / mã / mạ` thành một kết quả duy nhất. Với một công cụ dịch tiếng Việt, đây là lỗi phá vỡ độ chính xác của toàn bộ tìm kiếm. Chi phí của việc lập chỉ mục hai lần đã biết: **~17 MB mỗi chỉ mục** *(số đo Giai đoạn 0, trên ba nguồn đầu)*, nằm gọn trong trần NFR6. ⚠️ **Hiệu chỉnh 2026-08-05:** trên dữ liệu thật, chi phí chỉ mục **theo tỷ lệ với nguồn**, không phải một hằng số — VietPhrase nở **6,7×** từ 23.844.586 byte thô lên 160.083.968 byte *(đầu mục ngắn, rất nhiều, cộng ba chỉ mục FTS5)*. Chỉ mục phụ vẫn giữ, không đánh đổi: bỏ nó ở riêng một lớp làm lược đồ giữa các tệp `.db` khác nhau và phá chính điều kiện của FR36.

### 7.3 Bảo mật & quyền riêng tư

| ID | Yêu cầu |
|---|---|
| **NFR11** | API key lưu trong **keychain / credential manager của hệ điều hành**. Không bao giờ ghi vào file cấu hình, file dự án hay log |
| **NFR12** | **Không telemetry.** Không có luồng dữ liệu ra ngoài nào ngoài **ba** luồng do người dùng chủ động kích hoạt: lời gọi AI, kiểm tra phiên bản mới (FR111), và tải nội dung ở đường nhập từ URL *(mở rộng 2026-08-03 cùng FR122; trước đó chỉ có lời gọi AI)* 🔵 2026-10-21: "hai" thành ba theo AD-15 (Story 10-7) 🔵 2026-11-01: tự dịch nhanh (FR156) là ngoại lệ trong luồng lời gọi AI, không thêm luồng thứ tư. Nghiệm thu: tuỳ chọn tắt hoặc cấu hình dịch nhanh trống thì **0** lời gọi AI không kèm cú bấm. 🔵 2026-12-07: luồng kiểm tra phiên bản mới (FR111) nay gồm cả tải và cài bản mới, vẫn chỉ theo cú bấm, không thêm luồng thứ tư (AD-74). Nghiệm thu: mở ứng dụng và dùng mà không bấm Kiểm tra hay Cập nhật thì **0** lời gọi tới máy chủ cập nhật. |
| **NFR13** | Không tài khoản, không đăng nhập, không đồng bộ đám mây |
| **NFR19** | **Đường nhập từ URL chỉ ra mạng khi người dùng chủ động bấm.** Không tải nền, không prefetch, không kiểm tra ngầm, không tải lại ảnh đã có. Danh sách domain ứng dụng đã gọi phải **xem được trong ứng dụng** *(số cuối dãy, bổ sung 2026-08-03)* |

> **NFR19 giải thích:** FR122 mở một điểm ra mạng thứ ba mà NFR12 trước đây không biết tới. Không có NFR19, lời hứa *"không telemetry"* trở thành thứ **không kiểm chứng được** — người dùng không có cách nào phân biệt một lời gọi hợp lệ với một lời gọi không nên có. Danh sách domain xem được là thứ biến lời hứa thành thứ **quan sát được**, và nó rẻ vì FR122 vốn đã cấm ứng dụng tự tìm link ngoài danh sách người dùng cấp.

### 7.4 Nền tảng & giấy phép

| ID | Yêu cầu |
|---|---|
| **NFR14** | Chạy native trên **macOS và Windows**, hành vi tương đương trên cả hai |
| **NFR15** | **Mọi thư viện và crate được dùng phải tương thích GPL v3.** Cần rà soát tường minh trước khi đưa mỗi phụ thuộc mới vào dự án |
| **NFR16** | Ngôn ngữ giao diện v1: **chỉ tiếng Việt**. Nhưng **toàn bộ chuỗi giao diện phải nằm ngoài mã nguồn, trong file tài nguyên riêng, ngay từ dòng code đầu tiên** |

> **NFR16 giải thích:** người dùng mục tiêu là dịch giả Việt Nam, họ không cần bản tiếng Anh — nên v1 không dịch giao diện. Nhưng tách chuỗi ra file riêng **gần như không tốn gì nếu làm từ đầu và rất đắt nếu làm sau**: thêm ngôn ngữ về sau sẽ phải rà toàn bộ codebase. Với một dự án open source mời cộng đồng quốc tế đóng góp, giữ cửa này mở là quyết định rẻ.

### 7.5 Khả năng tiếp cận & an toàn dữ liệu

> *(NFR17–NFR18 mang số cuối dãy theo quy ước không đánh số lại — bổ sung ngày 2026-08-02 để đóng hai khoảng trống mà `bmad-spec` phát hiện khi chưng cất PRD này thành SPEC.)*

| ID | Yêu cầu | Ngưỡng |
|---|---|---|
| **NFR17** | **Sàn khả năng tiếp cận** | Mọi thao tác của ứng dụng làm được **hoàn toàn bằng bàn phím** — nghiệm thu bằng một vòng dịch trọn một Chương không chạm chuột. Trạng thái focus luôn nhìn thấy rõ ở mọi panel và mọi chế độ. Tương phản văn bản đạt **WCAG AA** ở **cả hai** chế độ sáng và tối, kể cả Chế độ đọc (FR11) và phần bôi màu diff của Review Mode (FR93) |
| **NFR18** | **Cửa sổ mất dữ liệu tối đa khi ứng dụng sập** | **≤ 10 giây** công việc. 🔵 2026-10-25 Ice nới ngưỡng từ 5 lên 10 giây: trần buộc ghi 5 giây trùng đúng ngưỡng cũ nên không chừa dư, đo thật trên release `2357baf` (122 câu, 10 phím/giây, n=40) mất tối đa 5,49 s. Auto-save (FR100) kích hoạt khi người dùng ngừng gõ khoảng 2 giây, kèm **trần thời gian 5 giây buộc ghi** dù đang gõ liên tục. Phải đạt được **đồng thời** với NFR2 — không frame nào vượt 50 ms |
| **NFR20** | **Sàn chuột** | Mọi chức năng độc lập của ứng dụng làm được **bằng chuột**, người không nhớ phím tắt vẫn tìm thấy và bấm được. Nghiệm thu: **0** lệnh đã đăng ký thiếu đường chuột, trừ năm loại không phải chức năng độc lập của AD-62; lệnh mới thiếu đường chuột không vào được kho; và một lượt dùng thật bấm các đường đó trên app thật |

> **NFR17 giải thích:** áp từ **Giai đoạn 1**, cùng lý do với NFR16. FR22 đã bắt mọi thao tác lặp lại phải có phím tắt cấu hình lại được, nên keyboard-first gần như miễn phí nếu làm từ đầu và rất đắt nếu vá sau. **Hỗ trợ trình đọc màn hình không nằm trong v1** (§3.2) — editor theo segment trong webview là ca khó nhất của khả năng tiếp cận, và chưa có nhu cầu người dùng nào xác nhận. Đây là ranh giới có chủ ý.

> **NFR18 giải thích:** NFR2 nói auto-save không được gây gai trễ, nhưng không nói **mất bao nhiêu là chấp nhận được** — mà đó mới là thứ người dùng cảm nhận. Ngưỡng 5 giây nghĩa là mất nhiều nhất **một câu đang dở**. 🔵 2026-10-25: ngưỡng nay là 10 giây; trần buộc ghi 5 giây giữ nguyên nên mức mất thường gặp không đổi, 10 giây là khoảng dư cho lần ghi trễ. Với người dịch dành nửa buổi cho một Chương, 30 giây gõ đã là mất mát thật; còn ghi liên tục mỗi thay đổi thì đẩy thẳng vào R9 và xung đột với NFR2.

> **NFR20 giải thích:** thêm 2026-11-01, mang số cuối dãy, để ghi vào PRD quyết định Ice đã chốt 2026-10-30 (AD-62, Epic 14). NFR17 bảo đảm không cần chuột, NFR20 là chiều ngược lại: một chức năng chỉ có phím thì người không nhớ phím không biết nó tồn tại. "Chức năng độc lập" do AD-62 mục 3 định nghĩa, nên việc dời tiêu điểm, bước trong danh sách đã nhắm được bằng chuột và các lệnh tương tự không cần nút riêng. **Ngoài ngưỡng:** tầm với của từng nút và trình đọc màn hình (§3.2). Windows đo riêng ở `B7`. Đo trên `5a871dda`, `check:commands`: 297 lệnh có điểm chuột, 33 khai loại, 0 nợ.

---

## 8. Giấy phép & xuất xứ dữ liệu

Đây là mối quan tâm lớn nhất của dự án **ngoài phạm vi kỹ thuật**, và là lý do một nguyên tắc sản phẩm (hiển thị nguồn) trở thành yêu cầu bắt buộc.

### 8.1 Giấy phép dự án: GPL v3

**GPL v3 là lựa chọn chủ động, không phải hệ quả kỹ thuật.**

Trước đây quyết định này bị ép bởi việc dùng FVDP (GPL v2+, có tính lan truyền). Sau khi loại FVDP, **toàn bộ dữ liệu còn lại mang CC-BY-SA, phạm vi công cộng hoặc Unicode License — không có gì buộc dự án phải theo GPL nữa.** Chủ dự án vẫn giữ GPL, nay là một lập trường.

Chọn **v3 chứ không phải v2** vì v3 tương thích với crate Apache-2.0 — phủ gần trọn hệ sinh thái Rust mà không phải kiểm tra từng gói.

### 8.2 Bộ nguồn từ điển

| Lớp | Nguồn | Giấy phép | Vai trò | Trạng thái |
|---|---|---|---|---|
| **Nền** | **CVDICT** | CC-BY-SA 4.0 | Từ và cụm từ ZH→VI, >122.000 mục | ✅ Sạch |
| **Nền** | **Unihan** | Unicode License | Âm Hán Việt, nền tab Hán Việt | ✅ Sạch |
| **Nền** | **CC-CEDICT** | CC-BY-SA 4.0 | Đối chiếu chéo — ý kiến thứ ba khi các nguồn Việt bất đồng | ✅ Sạch |
| **Nền** | **kaikki.org / Wiktextract** *(viwiktionary — **vai A: mục TIẾNG ANH**)* | CC-BY-SA + GFDL | **Từ loại + nghĩa tiếng Việt + ví dụ cho ĐẦU MỤC TIẾNG ANH** — nền của **FR34**, cột dữ liệu duy nhất cho cặp **Anh → Việt**. 🟢 **ĐÃ ĐO 2026-08-05** *(mũi thăm dò)*: **119.039** đầu mục · **190.543** nghĩa · **27.396 ví dụ** · **40.333.312 byte** | 🔴 **CHƯA DỰNG vào bản phát hành** — xem cảnh báo dưới bảng |
| **Nền** | **kaikki.org / Wiktextract** *(viwiktionary — **vai B: mục tiếng Trung**)* | CC-BY-SA + GFDL | Lớp từ loại cho **đầu mục tiếng Trung** — độ phủ thấp có chủ ý (2,76%), xem §8.3 | ✅ Sạch — đã dựng, 1.598 mục |
| **Nền** | **en.wiktionary** *(qua Wiktextract)* | CC-BY-SA + GFDL | **Khung từ loại + câu ví dụ cho tiếng Trung**, ghép nghĩa tiếng Việt từ CVDICT | ✅ Sạch — xem 8.3 |
| **Gỡ rời** | **Thiều Chửu** (1942) | **Phạm vi công cộng + bản số hoá CC0 1.0** *(🟢 đã xác minh 2026-08-05 — SHA-256 byte-for-byte với `catusf/tudien`; §8.6)* | Tự điển ký tự chuẩn mực | ✅ **Sạch** — nghĩa vụ ghi công tác giả vĩnh viễn |
| **Gỡ rời** | **Cổ hán văn** — Tam tự kinh, Thiên tự văn, Bách gia tính | Văn bản gốc thuộc phạm vi công cộng *(bản chú giải **không xác minh** — xem §8.6)* | Trích dẫn minh hoạ cách dùng cổ văn | 🟡 Rủi ro đã chấp nhận |
| **Gỡ rời** | **VietPhrase** | ❓ Không xác định được tác giả | Cách cộng đồng dịch giả **thực sự** dịch, tích luỹ hơn một thập kỷ | 🟡 Đóng gói tách rời, có chính sách gỡ (FR112) |
| **Gỡ rời** | **Hán Việt Từ Điển Trích Dẫn** | © Đặng Thế Kiệt — **đã được tác giả cho phép bằng văn bản, 2026-08-02** | Nguồn duy nhất có từ loại + ví dụ + trích dẫn **bằng tiếng Việt** cho Hán Việt | ✅ Được phép — lớp gỡ rời cao cấp, xem 8.3 |
| — | ~~Trần Văn Chánh (1999)~~ | Còn bản quyền | — | không Đã loại |

> 🔴 **CẢNH BÁO 2026-08-05 — `viwiktionary` mang HAI VAI trên CÙNG MỘT tệp thô, và chỉ MỘT vai đã được cài.**
>
> `kaikki.org/dictionary/downloads/vi/vi-extract.jsonl` là bản trích **toàn ấn bản** `vi.wiktionary.org` — nó chứa mục từ của **mọi** ngôn ngữ mà ấn bản đó có. Lọc theo `lang_code` quyết định vai:
>
> | Vai | Lọc | Phục vụ | Trạng thái |
> |---|---|---|---|
> | **A — mục tiếng Anh** | `lang_code = "en"` | **FR34**, cặp **Anh → Việt** | 🔴 **chưa dựng** — 141.407 mục đang bị vứt bỏ |
> | **B — mục tiếng Trung** | `lang_code = "zh"` | Lớp từ loại ZH *(§8.3)* | ✅ đã dựng — 1.598 mục |
>
> **Vì sao vai A rơi mất:** bảng trên *(trước lần sửa này)* giao viwiktionary vai **tiếng Anh**, rồi **§8.3** — tiêu đề *"Lớp từ loại tiếng **Trung**"* — bàn cùng nguồn đó ở vai **tiếng Trung**. PRD **không nói ở đâu rằng đó là hai vai song song**, nên Story 1.9 đọc §8.3 và cài đúng một vai: `viwiktionary.rs` lọc `lang_code == "zh"` và bỏ **411.810** dòng còn lại. Kết quả đo trên `dict-core.db` đã dựng: **473.499 đầu mục, 100% `lang='zh'`, 0 mục tiếng Anh**.
>
> ⇒ **FR34 hiện KHÔNG có đường dữ liệu nào.** Đây là lỗi **mơ hồ của PRD**, không phải lỗi cài đặt — hàng bảng trên đã tách đôi để nó không lặp lại.
>
> ⚠️ **Hệ quả với NFR6 — ĐÃ ĐO, và biên còn lại rất mỏng.** Trần 400.000.000 byte chốt 2026-08-05 được đặt trên payload **chưa có** lớp tiếng Anh. Mũi thăm dò cùng ngày cho số thật:
>
> | | Byte |
> |---|---:|
> | Payload hôm nay *(7 nguồn, thiếu tiếng Anh)* | 343.991.430 |
> | **+ Lớp tiếng Anh** *(đo thật)* | **40.333.312** |
> | **Payload dự phóng** | **384.324.742** — vẫn **ĐẠT** |
> | Dư địa còn lại cho **HVTĐTD + Cổ hán văn** | **15.675.258** |
>
> 🔵 2026-10-21 (Story 10.9): bảng dự phóng này đã cũ. Payload thật trên build release là 432.363.050 byte (macOS) và 415.937.424 byte (Windows), và trần nay là 500.000.000 byte — xem NFR6 sửa lần ba.
>
> 🔴 **15,7 MB cho HAI lớp chưa dựng.** Thiều Chửu chỉ tốn 5.787.648 byte nên *có thể* vừa — nhưng **VietPhrase tốn 160.083.968**. Nếu HVTĐTD giàu ví dụ và trích dẫn như mô tả ở §8.3, nó **không vừa**. **Đo cả hai TRƯỚC khi hứa đóng gói** — xem **[A2]** ở §11.

### 8.3 Lớp từ loại tiếng Trung — quyết định "B rồi C", nay đã có cả hai

> ⚠️ **Phạm vi của §8.3 này: CHỈ đầu mục tiếng Trung — vai B của viwiktionary.** Vai A *(đầu mục **tiếng Anh**, nền của FR34)* **không** nằm trong §8.3 và **không** bị kết luận nào ở đây chi phối. Chính chỗ này từng làm vai A rơi mất — xem cảnh báo cuối §8.2.

Giai đoạn 0 đo được kaikki.org chỉ phủ **2,76%** đầu mục tiếng Trung của CVDICT, và chỉ **0,067%** có kèm ví dụ. Lựa chọn kaikki.org làm lớp từ loại **đúng cho tiếng Anh nhưng sai cho tiếng Trung** — 🔴 và câu đó đáng lẽ phải kéo theo hệ quả *"nên VẪN dùng nó cho tiếng Anh"*, nhưng PRD chưa bao giờ nói tiếp vế đó.

Quyết định khi đó là **chạy song song hai đường**: gửi thư xin phép HVTĐTD ngay, đồng thời dựng lớp C làm nền bắt buộc để **tiến độ dự án không phụ thuộc vào một lời đồng ý**. **Cả hai đường nay đều về đích.**

#### Lớp C — nền bắt buộc, không đổi

en.wiktionary cho khung từ loại và câu ví dụ, CVDICT cho nghĩa tiếng Việt. **Vẫn là lớp nền bắt buộc.** Việc HVTĐTD được đồng ý **không** biến lớp C thành tuỳ chọn — HVTĐTD là lớp gỡ rời, nên sản phẩm phải đầy đủ chức năng khi không có nó. FR35 vì vậy giữ nguyên: ở v1, nhãn từ loại và bản dịch ví dụ **bằng tiếng Anh được chấp nhận** cho mục từ tiếng Trung.

#### HVTĐTD — đã được phép, làm lớp cao cấp gỡ rời

Tác giả **Đặng Thế Kiệt** hồi âm ngày **2026-08-02**, xác nhận cho phép sử dụng data trong Từ điển Hán Việt Trích dẫn, và **đề nghị được thông báo khi công cụ hoàn thành**.

HVTĐTD chồng lên nền theo đúng mô hình đã dùng cho VietPhrase — chỉ thêm một lớp gỡ rời, **không đổi kiến trúc**.

> **Ràng buộc giấy phép:** phần dữ liệu này **không thuộc GPL v3** mà dùng theo phép riêng tác giả cấp — GPL không thể áp lên phần dự án không sở hữu. Phải ghi rõ trong `LICENSE`/`NOTICE` và trong màn hình Attribution (FR109). Vì đây là **phép sử dụng chứ không phải giấy phép mở**, lớp này giữ nguyên hình dạng gỡ rời: phép có thể được rút lại, và FR36 + FR112 đã bao trường hợp đó. Xem **R12** ở §12.

> **Test nghiệm thu FR36 mà lớp này cho không:** bật lớp → mục từ Hán Việt có từ loại · ví dụ · trích dẫn **bằng tiếng Việt**; xoá file dữ liệu đó → rơi về nhãn tiếng Anh của lớp nền, và toàn bộ bộ test tra cứu vẫn xanh.

**Phạm vi phân phối lại — quyết định 2026-08-02 (đóng Q8):** thư đồng ý nói *"sử dụng data"*, không nói rõ có bao gồm việc đóng gói và phân phối lại file dữ liệu kèm bản cài công khai trên GitHub Releases. Chủ dự án chọn **mặc định cho phép: đóng gói vào bản phát hành, gỡ khi tác giả yêu cầu.** Không hỏi lại trước khi đóng gói. Đây là cùng tư thế phản ứng đã chọn ở §8.6 — xem R12 ở §12.

### 8.4 Nguyên tắc kiến trúc: nền sạch + lớp gỡ rời

Cả VietPhrase và HVTĐTD đều dùng **chung một khuôn mẫu** (FR36): gỡ bất kỳ lớp gỡ rời nào cũng không làm hỏng chức năng tra cứu. Đây là thứ biến một rủi ro pháp lý thành một quyết định đóng gói.

### 8.5 Việc phải làm trước khi phát hành

1. **Ghi công đầy đủ từng nguồn** theo yêu cầu CC-BY-SA, và giữ share-alike cho phần dữ liệu phái sinh.
2. **Rà soát tương thích GPL v3** của toàn bộ crate Rust và thư viện frontend (NFR15).
3. **Ghi phép dùng HVTĐTD vào `LICENSE`/`NOTICE`** — nêu rõ phần dữ liệu này thuộc © Đặng Thế Kiệt, dùng theo phép riêng tác giả cấp, **không thuộc GPL v3**.

**Việc phải làm sau khi hoàn thành:** thông báo cho tác giả Đặng Thế Kiệt khi công cụ hoàn thành — đề nghị tường minh của tác giả trong thư đồng ý. Đây là nghĩa vụ dự án chứ không phải yêu cầu chức năng nên không mang số FR, nhưng nó là điều kiện của phép sử dụng nên không được rơi.

### 8.6 Rủi ro xuất xứ đã chấp nhận có ý thức

**Chủ dự án quyết định (2026-08-02): không xác minh xuất xứ trước khi phát hành.** Các việc dưới đây từng nằm trong danh sách bắt buộc và **đã được chủ động bỏ**:

| Việc đã bỏ | Rủi ro còn lại |
|---|---|
| ~~Xác minh bản quyền **bản Thiều Chửu số hoá cụ thể** **[A3]**~~ | ✅ **ĐÃ XÁC MINH 2026-08-05 (Story 1.10) — rủi ro này ĐÓNG cho Thiều Chửu.** Tệp dùng thật khớp **byte-for-byte** *(SHA-256 `20ec62ba…75f5f`)* với `tudien-2.2/dict/TudienThienChuu.txt` trong kho **`catusf/tudien`**, phát hành theo **CC0 1.0 Universal** — người số hoá **từ bỏ mọi quyền**. ⇒ Mệnh đề *"bản số hoá có thể kèm tuyên bố quyền riêng"* **không còn áp** cho bản này. Việc đã bỏ hoá ra **đã được làm**, không phải bị bỏ qua. ⚠️ **Nghĩa vụ CÒN LẠI, vĩnh viễn:** ghi công **Thiều Chửu (Nguyễn Hữu Kha, 1902–1954)** — quyền nhân thân được bảo hộ **vô thời hạn** kể cả khi tác phẩm đã vào phạm vi công cộng; CC0 **không** miễn trừ điều này. Đã cưỡng chế bằng test `thieu_chuu_attribution_names_the_author` |
| Chọn **bản Cổ hán văn không có chú giải hiện đại** | Văn bản gốc đã rất cổ, nhưng **phần chú giải của người biên soạn hiện đại thì còn bản quyền** |
| Xác nhận **phạm vi phân phối lại của HVTĐTD** trước khi đóng gói *(quyết định 2026-08-02, đóng Q8)* | Tác giả đã cho phép *"sử dụng data"*, nhưng **không nói rõ có bao gồm phân phối lại kèm bản cài công khai** hay không. Mặc định cho phép, gỡ khi tác giả yêu cầu |
| Kiểm tra điều khoản sử dụng của các website trước khi mở đường nhập từ URL *(quyết định 2026-08-03, cùng FR122)* | Tải nội dung từ website để dịch **có thể trái điều khoản của site đó**, và ranh giới thay đổi theo từng site. Chấp nhận có ý thức, không kiểm tra trước |

**Vì sao quyết định này có đường lui:** kiến trúc **lớp nền + lớp gỡ rời** (FR36) và **chính sách gỡ bỏ** (FR112) vốn được thiết kế cho VietPhrase, và **áp dụng được nguyên vẹn cho Thiều Chửu và Cổ hán văn**. Nếu có khiếu nại, hai nguồn này gỡ được khỏi bản phát hành kế tiếp mà không làm hỏng chức năng tra cứu.

**Cái giá phải trả:** rủi ro chuyển từ **chủ động** (biết trước, xử lý trước) sang **phản ứng** (xử lý khi có khiếu nại). Với một bản phát hành công khai mang tên thật, đây là đánh đổi thật chứ không phải hình thức.

> **Hệ quả bắt buộc:** vì không xác minh trước, **Cổ hán văn phải được đóng gói như lớp gỡ rời** (FR36), **không phải lớp nền** *(🔄 2026-08-05: **Thiều Chửu** nay đã xác minh sạch, nhưng **vẫn giữ hình dạng lớp gỡ rời** — hạ tầng đã dựng xong ở Story 1.10, và một nguồn gỡ rời được không bao giờ là bất lợi)* — khác với giả định ban đầu ở bảng §8.2. Kiến trúc phải phản ánh điều này. Cùng lý do đó áp cho **HVTĐTD**: đã được phép nhưng phạm vi phân phối lại không xác nhận trước, nên lớp này giữ nguyên hình dạng gỡ rời.

> **Điểm khác của HVTĐTD so với hai nguồn kia:** chủ sở hữu **đã biết mặt, đã hồi âm và đang giữ liên lạc**. Nếu có bất đồng về phạm vi, nó sẽ đến dưới dạng một yêu cầu trực tiếp chứ không phải im lặng kéo dài — nên biện pháp phản ứng ở đây rẻ hơn hẳn.

> **Rủi ro nhập từ URL khác ba rủi ro kia về bản chất, và cần nói rõ.** Ba nguồn từ điển là **dữ liệu đóng gói vào bản phát hành** — khiếu nại đến với dự án, và FR36 cùng FR112 cho đường gỡ. Nhập từ URL thì **không đóng gói gì cả**: công cụ chỉ tải thứ người dùng đã chỉ đích danh, và hành vi đó xảy ra **trên máy người dùng, dưới tên người dùng**. Vì vậy FR36 và FR112 **không áp được** ở đây; đường lui duy nhất là gỡ chính tính năng. Đổi lại, bề mặt rủi ro của **dự án** hẹp hơn hẳn — công cụ tải nội dung theo lệnh không khác trình duyệt về bản chất, và FR122 đã cấm nó tự đi tìm thêm bất cứ thứ gì.

> Phần bản quyền trong nghiên cứu là **suy luận từ dữ kiện đã xác minh, không phải ý kiến pháp lý**.

---

## 9. Phát hành, cài đặt & tin cậy

### 9.1 Ràng buộc đã chấp nhận

**Không có kinh phí cho ký số.** Không có phương án thay thế miễn phí nào cho notarization của Apple hay chứng chỉ EV của Windows (trên 400 USD, bắt buộc token phần cứng).

| Hệ quả | Giảm nhẹ (miễn phí) |
|---|---|
| macOS chặn app chưa ký/chưa notarize | FR108 — hướng dẫn cài có ảnh chụp màn hình |
| Windows SmartScreen cảnh báo | FR108 + uy tín tích luỹ dần theo lượt tải |
| Người dùng nghi ngờ tính an toàn | FR106 checksum SHA-256 + FR107 build công khai qua GitHub Actions |
| Cộng đồng dịch giả phổ thông e ngại | Video hướng dẫn cài đặt; truyền miệng trong cộng đồng — đúng cách QuickTranslator từng lan toả |

> **Nói thẳng: [A5]** đây là rào cản đón nhận có thật với người dùng không rành kỹ thuật, và **không thể xoá bỏ bằng kỹ thuật**. Nếu về sau có tài trợ hoặc quyên góp, ký số nên là khoản chi ưu tiên hàng đầu.

### 9.2 Chuỗi ràng buộc nối tiếp

Không quyết định nào dưới đây là độc lập. Ghi lại để người đọc sau **không vô tình gỡ một mắt xích**:

```
Chọn GPL          →  phải là GPLv3 để dùng crate Apache-2.0  (NFR15)
Không kinh phí    →  không ký số
                  →  niềm tin phải đến từ nơi khác
                  →  build công khai + checksum SHA-256      (FR106, FR107)
                  →  cập nhật trong app chỉ cài gói ký minisign  (FR111)
```

🔵 2026-12-07 (AD-74, Ice ký): mắt xích cuối trước ghi *"và cấm cơ chế tự cập nhật"*. Gỡ có chủ ý, không phải vô tình: chữ ký minisign của gói cập nhật là nguồn tin cậy thứ ba bên cạnh build công khai và checksum, nên cấm tải và cài trong app không còn cần cho chuỗi này. Ba mắt xích trên giữ nguyên.

---

## 10. Trình tự xây dựng

> **Đây là TRÌNH TỰ XÂY DỰNG, không phải cắt giảm phạm vi.** v1 gồm toàn bộ. Thứ tự dưới đây nhằm gỡ rủi ro sớm và đạt trạng thái dùng được sớm nhất có thể.

| Giai đoạn | Nội dung | Nhóm năng lực | Trạng thái |
|---|---|---|---|
| **0** | Bốn mũi thăm dò: độ trễ Auto-Lookup, kích thước database, tokenizer lai, độ phủ kaikki.org | — | ✅ **Hoàn tất 2026-08-02** |
| **1** | Embedded Dictionary (kèm **lớp HVTĐTD**) + panel Source (kèm tab Hán Việt) + panel Lookup + Auto-Lookup | C3, một phần C2 | Kế tiếp |
| **2** | Panel Editor + AI Translation (BYOK/local) + Glossary + Smart RAG Injector | C2, C4, C6 | |
| **3** | Library: mô hình dữ liệu, trạng thái vòng đời, tìm kiếm, chế độ đọc | C1, C9 | |
| **4** | Translation Memory + tái sử dụng segment + xuất TMX | C5 | |
| **5** | Export/Import `.docx`/`.md` + segment alignment + Diff Viewer | C8 | |
| **6** | AI Proofreader | C7 | |
| **7** | Đóng gói, tài liệu cài đặt, attribution, phát hành | C10 | |

> **🔑 Giai đoạn 1 là mốc giá trị sớm nhất** — nó làm được mọi thứ QuickTranslator làm, trên macOS. Đây cũng là bằng chứng thuyết phục nhất để mời cộng đồng thử. **Nhưng nó không phải định nghĩa "xong"** — v1 chỉ hoàn thành khi cả bảy giai đoạn xong.

### Yêu cầu cắt ngang — áp từ Giai đoạn 1, không được để lại sau

Hai yêu cầu dưới đây không thuộc riêng giai đoạn nào và chung một lý do: **rẻ nếu làm từ dòng code đầu tiên, rất đắt nếu vá sau.**

- **NFR16** — toàn bộ chuỗi giao diện nằm ngoài mã nguồn, trong file tài nguyên riêng.
- **NFR17** — sàn khả năng tiếp cận: thao tác hoàn toàn bằng bàn phím, focus nhìn thấy rõ, tương phản WCAG AA ở cả hai chế độ sáng và tối.

---

## 11. Giả định & phụ thuộc

### 11.1 Assumptions Index

**Mọi giả định của PRD nằm trong bảng này.** Chỗ nào trong tài liệu đánh dấu `[An]` đều trỏ về đây; không có giả định nào tồn tại ngoài bảng.

| # | Giả định | Xuất hiện ở | Nếu sai thì sao |
|---|---|---|---|
| **A1** | Vòng IPC Tauri thật và thời gian render frontend nằm gọn trong ngân sách 100 ms của NFR1 | NFR1 | Chưa đo được ở môi trường dòng lệnh. Rủi ro đã giảm mạnh nhờ payload 679 byte — nếu chậm, nguyên nhân sẽ ở frontend, không phải đường dữ liệu 🔵 *(2026-10-21, Story 10.9, Q2: NFR1 bỏ vế đầu-cuối nên giả định này không còn được nghiệm thu; giữ làm rủi ro đã biết, không có phép đo nào đứng sau.)* |
| **A2** | Trần **500.000.000 byte** đủ cho toàn bộ nguồn từ điển — **tính trên payload sản phẩm, không tính WebView2 Runtime nhúng** *(khoanh lại 2026-08-03; trần nâng 2026-08-05)*. 🟢 **Đã kiểm chứng MỘT PHẦN**: năm nguồn nền + Thiều Chửu + VietPhrase đo thật = **343.991.430 byte**, ĐẠT. 🔴 **Còn mở** cho **HVTĐTD**, **Cổ hán văn**, và **lớp tiếng Anh** *(đã đo 40.333.312 byte nhưng chưa vào bản phát hành)* — dự phóng đủ bảy nguồn + tiếng Anh = **384.324.742 byte**, chỉ còn **15.675.258** cho hai lớp cuối | NFR6 | A2 đã **sai một lần** theo đúng cách nó dự báo: trần cũ 150–200 MB bị vượt. Ice giải bằng cách **nâng trần, giữ lời hứa "không tải thêm sau cài"** — không phải bằng cách bỏ nguồn hay tải sau *(NFR6 sửa lần hai)*. Nếu **sai lần hai** *(hai lớp còn lại ăn hết 56.008.570 byte dư địa)*, đường ra không còn là nâng trần tiếp: ở mức đó, phải cân nhắc lại chính lời hứa **"không tải thêm sau cài"** — tức chạm vào **NFR7** và **NFR12**. **Đo hai lớp đó TRƯỚC khi hứa đóng gói chúng.** 🔵 2026-10-21 (Story 10.9): A2 đã sai lần hai — build release thật vượt 400.000.000 byte (macOS 432.363.050, Windows 415.937.424) trước cả khi có HVTĐTD, Cổ hán văn hay lớp tiếng Anh. Ice chọn nâng trần lên 500.000.000 byte (Q1 của 10.9, không gỡ lớp nào), lời hứa *"không tải thêm sau cài"* giữ nguyên. Ba lớp kia vẫn phải đo trước khi hứa đóng gói. |
| **A3** | Bản Thiều Chửu số hoá và bản Cổ hán văn dùng được về mặt pháp lý. 🔄 **Tách đôi 2026-08-05:** **Thiều Chửu** ⇒ 🟢 **ĐÃ KIỂM CHỨNG, thôi là giả định** — CC0 1.0, đối chiếu SHA-256 byte-for-byte với kho `catusf/tudien` *(Story 1.10)*. **Cổ hán văn** ⇒ 🔴 **vẫn là giả định chưa kiểm chứng**, và nay còn chưa có cả nguồn thô | §8.2, §8.6, R7 | Chỉ còn áp cho **Cổ hán văn**: gỡ khỏi bản phát hành kế tiếp qua FR112. Sản phẩm vẫn chạy đầy đủ trên các lớp nền có giấy phép sạch (FR36). ⚠️ Với Thiều Chửu, thứ thay thế rủi ro pháp lý là một **nghĩa vụ vĩnh viễn**: ghi công tác giả *(quyền nhân thân, không hết hạn, CC0 không miễn trừ)* |
| **A4** | Tách câu tự động đúng ở tỷ lệ chấp nhận được | FR23 | FR78 (gộp/tách tay) là đường lui, nhưng nếu sai quá nhiều thì thao tác thủ công sẽ nuốt hết giá trị của TM |
| **A5** | Người dùng sẵn sàng vượt qua cảnh báo Gatekeeper/SmartScreen để cài | §9.1 | Đây là rào cản đón nhận lớn nhất và không kiểm soát được bằng thiết kế |
| **A6** | Ngưỡng tìm kiếm Library **p95 < 500 ms** trên 5.000 Chương là hợp lý | NFR3 | 🔵 Kết luận 2026-10-21 (Story 10.9, macOS): **đúng** — p95 xấu nhất 183,9 ms trên 5.000 Chương thật. Windows chưa đo (B7). |
| **A7** | Ngưỡng khởi động **< 3 giây** trên 5.000 Chương là hợp lý | NFR4 | 🔵 Kết luận 2026-10-21 (Story 10.9, macOS): sản phẩm **vượt** ngưỡng — lạnh trung vị 3.151,7 ms, đo khi tải máy khoảng 9 (xem NFR4). Windows chưa đo (B7). |
| **A8** | Ngưỡng bộ nhớ nhàn rỗi **< 300 MB** là hợp lý | NFR5 | 🔵 Kết luận 2026-10-21 (Story 10.9, macOS): sản phẩm **vượt** ngưỡng — `phys_footprint` lớn nhất 700,0 MB. Windows chưa đo (B7). |
| **A9** | Người dùng thật sự cần lịch sử tra cứu và ghim mục từ | FR41 | Suy đoán từ thói quen dùng, chưa có input xác nhận. Bỏ FR41 không ảnh hưởng nhóm năng lực nào khác |
| **A10** | Ngưỡng khởi điểm **5 lần lặp** cho ứng viên Glossary là hợp lý | FR52 | Ngưỡng cấu hình lại được, nên sai không gây thiệt hại lâu dài — chỉ làm buổi đầu khó chịu (R4) |
| **A11** | Các **ngưỡng bố cục màn hình hẹp** do thiết kế đặt là hợp lý — đo theo **vùng làm việc** (chiều cao cửa sổ trừ thanh tiêu đề và thanh trạng thái), không theo kích thước màn hình | Thiết kế (`bmad-ux` EXPERIENCE.md), FR16, FR17, Q9 | Ngưỡng tạm đặt bằng phán đoán thiết kế trên mockup, chưa chạy trên máy thật. Hiệu chỉnh khi có bản chạy được (Q9) — cùng loại A6/A7/A8. **Thứ tự hy sinh không đổi khi hiệu chỉnh số:** Đề xuất AI nhường trước, Tra cứu nhường sau (rút về thanh trạng thái, không bao giờ mất hẳn), cặp Nguyên văn \| Bản dịch không bao giờ nhường |

### 11.2 Phụ thuộc bên ngoài

| Phụ thuộc | Loại | Ghi chú |
|---|---|---|
| ~~Hồi âm của tác giả HVTĐTD~~ | — | ✅ **Đã đóng 2026-08-02** — tác giả đồng ý bằng văn bản. Còn lại: xác nhận phạm vi phân phối lại (Q8) và nghĩa vụ thông báo khi hoàn thành (§8.5) |
| Nhà cung cấp AI (BYOK) | Dịch vụ bên thứ ba | Người dùng tự chọn và tự trả. Endpoint tương thích OpenAI là hợp đồng tích hợp duy nhất |
| Ollama / LM Studio | Phần mềm bên thứ ba | Dùng chung đường cấu hình với BYOK, không phải tích hợp riêng |
| GitHub Releases + Actions | Hạ tầng phát hành | Là nền của FR105–FR107 |

---

## 12. Rủi ro

| # | Rủi ro | Mức | Biện pháp |
|---|---|---|---|
| **R1** | **Phạm vi v1 gồm toàn bộ, một người làm.** Rủi ro không nằm ở kỹ thuật mà ở việc dự án không bao giờ đạt tới trạng thái dùng được | 🔴 | Là quyết định có ý thức của chủ dự án, đã tái khẳng định trong phiên này. Giảm nhẹ bằng **trình tự** (§10), không bằng cắt phạm vi. Nếu buộc phải cắt, thứ tự gợi ý từ brief: AI Proofreader → Diff Viewer → Translation Memory |
| **R2** | **Chất lượng và xuất xứ dữ liệu từ điển.** Mỗi nguồn có khiếm khuyết riêng đã biết | 🔴 → 🟢 | **Đã chuyển thành tính năng:** FR31/FR32 bắt buộc hiển thị nguồn và hiển thị bất đồng. Đây là chỗ một rủi ro trở thành điểm khác biệt |
| **R3** | **Chưa rõ vì sao vòng phản hồi bị đứt** — không thể khẳng định Diff Viewer sẽ được dùng thật | 🔴 | **FR95** là đường bảo hiểm: thu hoạch thuật ngữ chạy độc lập với Diff Viewer. Nguyên nhân gốc là câu hỏi mở có chủ ý (§13) |
| **R4** | **Glossary khởi động từ con số không** — Glossary Enforcement chỉ phát huy khi Glossary đã đầy | 🟡 | FR52–FR54: ba cơ chế đề xuất tự động, tất cả đều qua duyệt (FR55) |
| **R5** | **Phát hành không ký số** — rào cản đón nhận với người dùng phổ thông | 🟡 | §9.1. Không thể xoá bỏ bằng kỹ thuật, chỉ giảm nhẹ bằng minh bạch |
| **R6** | **VietPhrase không rõ xuất xứ** | 🟡 | Lớp gỡ rời (FR36) + chính sách gỡ (FR112) + ghi công rõ (FR38) |
| **R7** | ~~Xuất xứ Thiều Chửu và~~ **Cổ hán văn không được xác minh** — 🔄 **thu hẹp 2026-08-05: chỉ còn áp cho Cổ hán văn.** **Thiều Chửu đã xác minh** *(CC0 1.0, SHA-256 byte-for-byte, Story 1.10)* ⇒ gỡ khỏi rủi ro này | 🟡 *(hạ từ 🔴)* | Với **Cổ hán văn**: vẫn không có biện pháp phòng ngừa — đóng gói làm **lớp gỡ rời** (FR36) + chính sách gỡ bỏ (FR112). ⚠️ Trên thực tế rủi ro đang **đóng băng**: Cổ hán văn chưa có nguồn thô nên chưa được đóng gói *(xem `deferred-work.md`)*. Với **Thiều Chửu**: rủi ro pháp lý thay bằng **nghĩa vụ ghi công vĩnh viễn**, đã cưỡng chế bằng test. Xem §8.6 |
| **R8** | **Segment alignment khi nhập bản review** sai lệch | 🟡 | Bài toán đã giải trong ngành CAT tool; FR91 áp mẫu chuẩn *máy khớp, người sửa* |
| **R9** | **Gai trễ auto-save** làm gián đoạn khi gõ | 🟡 | NFR2 là ngưỡng nghiệm thu tường minh; giải pháp kỹ thuật thuộc Architecture |
| **R10** | **Không có lemmatization thật trong hệ sinh thái Rust** | 🟢 | Stemming đủ cho khớp Glossary; giới hạn đã ghi rõ trong FR40 thay vì giấu đi |
| **R11** | **Tra từ tiếng Trung 1–2 ký tự trả về rỗng mà không báo lỗi** | 🟢 | Đã phát hiện ở Giai đoạn 0 và viết thành FR39 làm điều kiện nghiệm thu |
| **R13** | **Translation Memory trộn phong cách nhiều người dịch** — chủ dự án làm cả hai vai, nên TM có thể đầy lên bằng văn phong người khác và AI học sai người. Nguy hiểm vì **lệch dần và không có gì báo** | 🔴 → 🟡 | **FR117** xuất xứ ở cấp segment suy ra tự động từ hành vi + **FR118** TM mang xuất xứ và Smart RAG ưu tiên cặp của chính người dùng + **FR62** lọc và dọn TM theo xuất xứ. Không tốn thêm thao tác nào của người dùng |
| **R12** | **HVTĐTD dùng theo phép, không theo giấy phép mở** — phép có thể được rút lại, và phạm vi phân phối lại **không được xác nhận trước khi đóng gói** (quyết định 2026-08-02, §8.6) | 🟡 | **Thuần phản ứng, đúng như đã chọn.** Giữ nguyên hình dạng **lớp gỡ rời** dù đã được đồng ý (FR36) + chính sách gỡ (FR112) — gỡ lớp = xoá một file, không đổi mã. Lớp nền C vẫn bắt buộc nên gỡ HVTĐTD không làm hỏng chức năng nào. Giảm nhẹ đặc thù: tác giả đang giữ liên lạc |

---

## 13. Câu hỏi mở

| # | Câu hỏi | Chủ | Điều kiện đóng |
|---|---|---|---|
| **Q1** | **Vì sao người dịch không xem lại bản review?** Nguyên nhân gốc chưa xác định | Chủ dự án | **Để ngỏ có chủ ý.** Ghi nhận hiện tượng như dữ kiện quan sát được, không suy diễn động cơ. FR95 khiến câu trả lời không còn chặn tiến độ |
| ~~Q2~~ | ~~Giao diện có cần bản tiếng Anh không?~~ | — | ✅ **Đóng 2026-08-02** — v1 chỉ tiếng Việt, nhưng bắt buộc tách chuỗi giao diện ra file tài nguyên riêng ngay từ đầu (NFR16) |
| ~~Q3~~ | ~~HVTĐTD có được đồng ý không?~~ | — | ✅ **Đóng 2026-08-02** — tác giả Đặng Thế Kiệt xác nhận cho phép bằng văn bản. Xem §8.3 |
| **Q4** | **Hiệu chỉnh ngưỡng tạm A6, A7, A8** (NFR3 tìm kiếm Library, NFR4 khởi động, NFR5 bộ nhớ) | Chủ dự án | Đo trên thư viện thật **sau Giai đoạn 3b**, không phải ở Giai đoạn 3. **Không chặn tiến độ** — ngưỡng tạm đã đủ để nghiệm thu. *(Sửa 2026-08-03: Giai đoạn 3 dựng Library nhưng **không có đường nào tạo ra 5.000 Chương** — nhập hàng loạt là FR14, thuộc Giai đoạn 3b. Phép đo ở Giai đoạn 3 chỉ ra được số sơ bộ trên thư viện nhỏ; phép đo đủ điều kiện phải chạy lại sau khi đường nhập hàng loạt tồn tại.)* 🔵 *(**Sửa 2026-09-15** qua `correct-course`, quyết định chủ dự án: phép đo **dời về nghiệm thu cuối — Story 10.9, Giai đoạn 7**; Story 6.18 gộp vào đó. Điều kiện "sau Giai đoạn 3b" vẫn thoả vì đường nhập hàng loạt đã có; cái đổi là **thời điểm**. "Không chặn tiến độ" vẫn đúng. Hệ quả ghi thẳng: Giai đoạn 2c, 4, 5 và 6 dựng trên ngưỡng còn tạm, trong khi số **sơ bộ** của Story 5.14 cho A7 (max 4.364,883 ms) và A8 (894,570 MB) đang vượt trần.)* 🔵 **ĐÃ ĐÓNG 2026-10-21 (Story 10.9).** Đo trên thư viện 5.000 Chương dựng qua đường nhập sản phẩm, chỉ macOS; kết luận ở A6 (đạt), A7 (vượt), A8 (vượt). Số của Story 5.14 là sơ bộ, thay bởi 10.9. Lượt đo trên Windows là nợ `Chủ: Ice` trỏ B7. |
| **Q5** | **Baseline cho counter-metrics §4.3** | Chủ dự án | Cần vài tháng dùng thật mới có số so sánh |
| ~~Q6~~ | ~~Khả năng tiếp cận có nằm trong v1 không?~~ | — | ✅ **Đóng 2026-08-02** — thành **NFR17**. Sàn bàn phím + tương phản WCAG AA; trình đọc màn hình ngoài phạm vi v1 (§3.2) |
| ~~Q7~~ | ~~Mất tối đa bao nhiêu công việc khi app sập là chấp nhận được?~~ | — | ✅ **Đóng 2026-08-02** — thành **NFR18**, ngưỡng ≤ 5 giây |
| ~~Q8~~ | ~~Phép dùng HVTĐTD có bao gồm phân phối lại không?~~ | — | ✅ **Đóng 2026-08-02** — chủ dự án chọn **mặc định cho phép** đóng gói vào bản phát hành, **gỡ khi tác giả yêu cầu**. Không hỏi lại trước khi đóng gói. Xem §8.3, §8.6 và R12 |
| **Q9** | **Hiệu chỉnh ngưỡng bố cục màn hình hẹp (A11)** — bốn mốc do thiết kế đặt: **≥ 1100×820** giữ bố cục đã chọn đủ ba panel · **< 820 cao** gộp Tra cứu và Đề xuất AI thành một panel có tab · **< 1100 rộng hoặc < 700 cao** chỉ còn **lưới**, Tra cứu rút về ngăn kéo · **< 860 rộng** báo không hỗ trợ *(🔵 2026-08-14: diễn đạt theo panel thay vì vị trí; **bốn con số không đổi**. Phạm vi rộng ra — nay phải hiệu chỉnh cho **hai** bố cục Ⓑ-1 và Ⓑ-2)* | Chủ dự án | **Đo trên máy thật khi có bản chạy được** (Giai đoạn 2 trở đi, ngay khi Workspace dựng xong). **Không chặn tiến độ** — cùng lý do A6/A7/A8: một ngưỡng tạm vẫn nghiệm thu được và vẫn buộc người dựng phải đo, một tính từ thì không. Chỉ số được hiệu chỉnh; **thứ tự hy sinh panel là quyết định, không hiệu chỉnh**. Ngưỡng gốc ở `bmad-ux` EXPERIENCE.md và `mockups/narrow-layout.html` |
| ~~Q10~~ | ~~Luật quy ước chữ Việt đụng bản dịch Glossary đã chốt?~~ | — | ✅ **Đóng 2026-11-03** — Glossary thắng: chỗ khớp nằm trọn trong bản dịch của mục đã chốt mà câu nguồn chứa thuật ngữ thì không đánh dấu (FR159) |
| ~~Q11~~ | ~~Định dạng file xuất và nhập quy ước chữ Việt?~~ | — | ✅ **Đóng 2026-11-03** — CSV/TSV hai cột như Glossary (FR159) |

### Ghi chú bàn giao

**PRD này không có User Journey, và đó là lựa chọn có chủ ý.** AuraTranslate là công cụ chuyên nghiệp **một người vận hành**, nên hình dạng đúng là *capability spec* — User Journey ở đây sẽ là gánh nặng hình thức. Hệ quả cần biết: **`bmad-ux` sẽ phải tự dựng hành trình người dùng từ FR**, đặc biệt cho ba luồng có tính trải nghiệm cao:

1. **Nhập một Tác phẩm 2000 chương** (FR13 → FR14 → FR52 → FR53) — luồng có nhiều chỗ dễ hỏng nhất
2. **Một vòng dịch hoàn chỉnh một Chương** (FR12 → FR21 → FR58 → FR70 → FR24 → FR5)
3. **Nhận bản review về và hấp thụ bài học** (FR90 → FR91 → FR92 → FR54)
