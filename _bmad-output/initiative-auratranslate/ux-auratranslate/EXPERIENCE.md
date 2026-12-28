---
name: AuraTranslate
status: final
created: 2026-08-02
updated: 2026-12-28
design: DESIGN.md
sources:
  - _bmad-output/initiative-auratranslate/spec-auratranslate/spec-auratranslate.md
  - _bmad-output/initiative-auratranslate/spec-auratranslate/requirements.md
  - _bmad-output/initiative-auratranslate/spec-auratranslate/glossary.md
  - _bmad-output/initiative-auratranslate/prd-auratranslate/prd-auratranslate.md
  - _bmad-output/initiative-auratranslate/architecture-auratranslate/architecture-auratranslate.md
---

> Từ vựng dùng trong tài liệu này là từ vựng chính thức ở `spec-AuraTranslate/glossary.md`. Tác phẩm · Chương · Segment · Library · Workspace · Chế độ đọc · Review Mode · Panel Lookup · Auto-Lookup · Glossary · Translation Memory · Concordance · Smart RAG Injector. Không dùng biến thể.

## Foundation

Desktop native macOS và Windows, **một cửa sổ hệ điều hành duy nhất** (AD-24). Bên trong là ba chế độ: **Library**, **Workspace**, **Chế độ đọc**. Review Mode không phải chế độ thứ tư mà là một bố cục của Workspace.

Hệ bố cục là **dockview-vue**: dock, undock, gộp tab, đổi kích thước và preset đều là năng lực sẵn có của nó, không tự viết lại. Nhận diện thị giác ở `DESIGN.md`; tài liệu này chỉ nói hành vi.

Frontend **không chứa quy tắc nghiệp vụ** (AD-1). Tách câu, khớp ngôn ngữ, phân giải scope đều nằm ở Rust. Ngoại lệ tường minh duy nhất: văn bản đang gõ trong Editor là state cục bộ, đẩy xuống Rust theo hợp đồng flush của AD-35.

Giao diện **chỉ tiếng Việt** ở v1, nhưng không chuỗi nào nằm trong mã — tất cả ở `i18n/vi.json` theo khoá chấm (NFR16, AD-21).

## Information Architecture

```
Cửa sổ ứng dụng
├── Library ................. điểm vào, mở app là thấy cái này
│   ├── lưới Tác phẩm — bìa, tên, tiến độ, trạng thái
│   ├── tìm kiếm xuyên thư viện — hai chế độ dấu
│   ├── bộ lọc — trạng thái · lĩnh vực · ngôn ngữ nguồn · ngày sửa
│   ├── nhập tài liệu: màn nhập → màn xem trước hợp nhất
│   │     └── tab Dán · Tệp (gồm cả song ngữ hai cột) · URL (mỗi dòng một Chương)
│   └── xuất → cột cấu hình · cột xem trước · chân dính (§Màn Xuất)
├── Workspace ............... mở một Chương là vào đây
│   ├── preset 2×2 (mặc định)   Nguyên văn | Bản dịch
│   │                           Tra cứu    | Đề xuất AI
│   ├── preset 4 cột            Nguyên văn | Tra cứu | Đề xuất AI | Bản dịch
│   ├── preset Review Mode      Bản dịch của tôi | Bản Reviewer đã sửa
│   └── bảng chờ Glossary — duyệt ứng viên hàng loạt
└── Chế độ đọc .............. đọc lại thành quả, không có công cụ biên tập
    └── đọc liên tục qua nhiều Chương · công tắc song ngữ
```

Ba chế độ là **ngang hàng**, không phân cấp. Chuyển giữa chúng bằng `⌘1` `⌘2` `⌘3` hoặc tab ở thanh tiêu đề. Chuyển chế độ **luôn giữ ngữ cảnh**: rời Workspace sang Chế độ đọc rồi quay lại thì vẫn đúng Chương, đúng câu, đúng vị trí cuộn (FR12).

### Thanh tiêu đề và lối vào

🔵 2026-10-13 (D1, D10, D11, D13b của `change-hoan-thien-giao-dien-theo-mockup`): thanh tiêu đề chỉ mang ba tab chế độ, công tắc bố cục và một nút `Công cụ ▾`; các lối vào khác rời thanh tiêu đề về chỗ theo ngữ cảnh.

🔵 2026-10-28 (AD-61, FR9): tìm kiếm xuyên thư viện vẫn có hai chế độ dấu, nhưng không còn nút chọn; cách gõ quyết chế độ. Gõ không dấu thì tìm cả các biến thể dấu, kết quả khớp đúng chữ đứng trước; gõ có dấu hoặc chữ Hán thì tìm chính xác.

```
Thanh tiêu đề
├── trái   Library · Workspace · Chế độ đọc        ⌘1 ⌘2 ⌘3
└── phải   [Proofreader: "Chương 47 · đã quét N câu"] · công tắc Ⓑ-2/Ⓑ-1 · Công cụ ▾
```

🔵 2026-10-30 (AD-62, Ice chọn): chỗ đặt nút cho các lệnh chưa có đường chuột nằm ở `tickets/epic-san-chuot/ux-san-chuot/EXPERIENCE.md`; công tắc bố cục thêm ô Review Mode, `Công cụ ▾` thêm Ngưỡng quét Glossary và ba công tắc panel. 🔵 2026-11-17 (Ice): Ngưỡng quét Glossary rời menu, chỉ còn ở Cài đặt › Glossary; xem §Thứ tự trong `Công cụ ▾`.

`Công cụ ▾` là mục duy nhất trên thanh tiêu đề mà mockup không vẽ. Nó là danh sách thả xuống trong webview, giống nhau trên macOS và Windows, không dùng menu gốc của hệ điều hành; mỗi mục ghi kèm phím.

| Lối vào | Chỗ theo ngữ cảnh | `Công cụ ▾` | Phím |
|---|---|---|---|
| Quản lý Glossary | — | có | `Mod+Alt+M` |
| Quản lý TM | — | có | phím riêng, không `Mod+M` (gộp segment) |
| Cài đặt | — | có | `Mod+,` |
| Quét chính tả | bộ chọn phạm vi trong dải Proofreader · trạng thái bên phải thanh tiêu đề | có | `⌘P` |
| Chỗ đã bỏ qua | link trong dải Proofreader | có | — |
| Thay cả Chương theo quy ước | nút trong dải quy ước (lọc sẵn theo luật đang xem) | có (Tất cả luật) | — |
| Quản lý quy ước chữ Việt | liên kết trong dải quy ước | có | `Mod+Alt+A` |
| Nhập bản reviewer | thẻ Tác phẩm · thanh hành động danh sách Chương | có | — |
| Nối tay | bước liền sau khi nhập · link trong Review Mode khi còn đoạn chưa nối | có | — |
| Duyệt thu hoạch thuật ngữ | bước sau khi nhập bản reviewer | có | — |
| Bảng chờ Glossary | Workspace | — | `Mod+Alt+Q` |
| Review Mode | preset Workspace | — | `Mod+Alt+3` |
| Xuất | thanh hành động danh sách Chương | — | — |
| Sao chép Chương (FR163) | thanh công cụ Chế độ đọc · thanh trạng thái Workspace · chân dính màn Xuất (§Sao chép bản dịch) | — | gán được, không có phím mặc định |
| Thêm Chương… | thanh hành động danh sách Chương · trang Tác phẩm | — (rời menu 2026-11-17, Ice) | — |
| Ngưỡng quét Glossary | Cài đặt › Glossary | — (rời menu 2026-11-17, Ice) | `Mod+Alt+T` |

### Thứ tự trong `Công cụ ▾`

*(🔵 2026-11-17, Ice)* Mục xếp theo loại dữ liệu được quản lý. Nhóm chia bằng đường phân cách `.ui-menu-sep`, không in nhãn nhóm; tên nhóm dưới đây chỉ để đọc spine.

```
Công cụ ▾
├── Glossary        Quản lý Glossary · Duyệt thu hoạch thuật ngữ
├── TM              Quản lý bộ nhớ dịch (TM)
├── Quy ước         Quét chính tả · Chỗ đã bỏ qua · Quản lý quy ước chữ Việt · Thay cả Chương theo quy ước
├── Reviewer        Nhập bản reviewer · Nối tay bản reviewer
├── Bố cục          Sắp xếp panel · Đối chiếu · Tra cứu · Đề xuất AI   (công tắc, giữ như hiện tại)
└── cuối            Mở bảng lệnh · Cài đặt
```

- Ice chọn nhóm theo dữ liệu thay cho nhóm theo nhịp làm việc (đưa vào → kiểm → reviewer → dữ liệu).
- Nhóm Bố cục giữ nguyên bốn công tắc `ui-switch__track` như mã hiện tại; ba công tắc panel chỉ hiện ở Workspace.
- *Quét chính tả* đã có trong bảng trên nhưng chưa có trong menu. Mục này dispatch `ai.proofread.scope.open` (nhãn i18n đúng là *Quét chính tả*), mở bộ chọn ba ô Câu này · Vùng chọn · Cả Chương; lệnh đã có nút ở đầu panel Đối chiếu. Lệnh này không có phím; `⌘P` trong bảng trên là `ai.proofread.run`, chỉ quét câu đang đứng.
- Lệnh rời menu vẫn phải còn đường chuột (AD-62). *Thêm Chương…* còn nút ở Library; `glossary.settings.open` khai `pointer: 'via'` qua Cài đặt.

## Voice and Tone

Viết cho **một người dịch chuyên nghiệp**, không phải cho người dùng phổ thông cần dỗ dành.

- **Nói việc, không nói cảm xúc.** "Đã gộp hai câu." chứ không phải "Tuyệt vời! Đã gộp xong 🎉".
- **Nêu hệ quả, không chỉ nêu sự kiện.** "Câu mới chưa xác nhận — lịch sử của hai câu cũ vẫn tra lại được." Người dùng cần biết sổ sách của mình ra sao.
- **Không đổ lỗi người dùng.** Lỗi API là "Nhà cung cấp không phản hồi", không phải "Bạn đã nhập sai khoá".
- **Số liệu là số liệu.** "412 token · ước tính ~0,004 USD" — không làm tròn thành "một chút chi phí".
- **Xưng hô:** không xưng "chúng tôi", không gọi người dùng là "bạn" trong thông báo trạng thái. Câu trạng thái viết ở dạng vô nhân xưng.

Mọi chuỗi ở trên là khoá trong `vi.json`. Không chuỗi hiển thị nào được sinh ở Rust (AD-21) — Rust trả `{ code, message_key, params, retryable }`.

## Component Patterns

**Panel** — mỗi panel ẩn được hoàn toàn (FR17); ẩn panel Đề xuất AI là ca sử dụng thật của người dịch không dùng AI, không phải trường hợp biên. Preset bố cục lưu và chuyển bằng phím (FR18).

**Bản ghi từ điển** — bản ghi có cấu trúc, không phải đoạn văn (FR28). Mỗi nguồn là một khối riêng xếp chồng dọc. **Không có trạng thái nào hợp nhất các nguồn** (AD-19). 🔵 2026-10-13 (D5, D6): không có dòng dẫn trước các khối. Mỗi khối mở bằng một dòng đầu gọn — tên nguồn · số nghĩa · `⌄` thu gọn, như `lookup-real-density.html` — và bất đồng đọc ra từ chính các khối xếp chồng. FR32 không đổi.

**Bộ chọn nguồn từ điển** *(quyết định 2026-10-13, D2, D12)* — nút `Nguồn N/M ▾` ở đầu panel Tra cứu, cạnh link "Nguồn dữ liệu"; link này đứng ngang hàng tiêu đề "Tra cứu". Nút mở một popup, mỗi nguồn một dòng: công tắc · tên ngắn · tên đầy đủ · số mục của chữ đang tra. `↑↓` chọn dòng, `Space` bật/tắt nguồn đang chọn qua `lookup.toggle_source`. Không có phím riêng cho từng nguồn: danh sách nguồn dẫn xuất lúc chạy còn sổ lệnh là tĩnh (AD-34, Story 1.19). `Esc` đóng popup và trả tiêu điểm về nút (UX-DR17). FR37 không đổi; dải chip ở `sources-attribution.html` §1 không còn hiệu lực.

**Lịch sử tra cứu** *(quyết định 2026-10-13, D13)* — hai chip phạm vi `Phiên này · Chương này`. Không có chip "Cả Tác phẩm" của `lookup-history-pins.html`: lịch sử chỉ sống trong phiên (FR41).

**Editor liền mạch** — trang văn bản liền, không ô không bảng. Trạng thái từng câu đọc ở vạch lề. Ranh giới câu ẩn, hiện khi con trỏ chạm hoặc rê chuột.

**Bảng chờ Glossary** — danh sách ứng viên xếp theo tần suất, mỗi dòng có số lần xuất hiện và một ví dụ ngữ cảnh. Duyệt và bỏ bằng **một phím**, không gõ (FR53). Không mục nào rời bảng chờ sang Glossary mà không qua thao tác của người dùng (FR55, AD-20).

**Dải mọc dưới câu đang sửa** — mẫu chung cho mọi thứ cần hỏi người dùng *về câu này*, thay cho hộp thoại: chốt bản dịch Glossary lần đầu gặp (FR114), phát hiện Proofreader (FR83), và gợi ý TM khớp mờ (FR59). Dải đẩy văn bản xuống chứ không phủ lên nó, và thu lại ngay khi xong. 🔵 2026-10-13 (D8): slot chung trên thanh trạng thái mà Story 3.6 dựng (Ice ký 2026-08-22) bị thay; dải là một track hàng ngay dưới hàng đang sửa trong lưới. `GlossaryQuickAdd` không gắn với câu nào nên ở lại chân cửa sổ. Vị trí đáy panel trong `glossary-confirm-inline.html` không còn hiệu lực. 🔵 2026-10-28 (Ice chọn): gợi ý TM không còn là dải đẩy văn bản xuống mà là popup bám ngay dưới ô bản dịch của câu đó, rộng bằng cột nguồn cộng cột bản dịch, phủ lên các câu bên dưới. Lý do: trong cột bản dịch hẹp, các cột ngày, bản dịch và nút của danh sách TM ép bản dịch thành một cột chữ vài từ mỗi dòng. Chốt Glossary và Proofreader vẫn là dải đẩy văn bản xuống.

**Chỉ một dải mọc tại một thời điểm** *(quyết định 2026-08-03)*. Một câu có thể kích hoạt cả ba. Nguyên tắc xếp thứ tự: **cái nào chặn thì thắng, cái nào chỉ gợi ý thì nhường.**

1. **Chốt Glossary.** Chặn thật — thuật ngữ chưa chốt không tham gia ép AI (FR70), nên để treo là để một lỗ hổng chạy tiếp qua mọi câu sau. Hỏi **một lần trong cả Tác phẩm**.
2. **Proofreader.** Không chặn hệ thống, nhưng **đang chờ một quyết định về chính câu này**, và bỏ qua thì nó **tích lại**.
3. **Gợi ý TM.** Nhường cả hai. Bỏ qua chỉ tốn công gõ lại một câu, và câu đó vẫn nằm nguyên trong TM cho lần sau.

Xử lý xong dải trên thì dải dưới mọc ngay tại chỗ vừa thu — không thao tác nào, và vị trí không nhảy vì cả ba cùng chiều cao đầu mục. 🔵 2026-10-28: khi dải dưới là gợi ý TM, dải trên thu lại (văn bản bên dưới dịch lên) và popup TM mở ngay dưới ô bản dịch.

🔵 2026-11-03 (FR159): dải **quy ước** là loại dải thứ tư, xếp ngay sau Proofreader và trước gợi ý TM; đặc tả ở §Quy ước chữ Việt.

> **Va chạm này không có trong PRD.** `FR59`, `FR83` và `FR114` được viết độc lập, không FR nào nhắc tới FR kia; nó chỉ lộ ra khi cả ba dùng chung một mẫu thị giác trên cùng một dòng văn bản. Đây là **quyết định ở tầng thiết kế** — sai thì sửa ở đây, không phải mở lại PRD.

**Màn xem trước hợp nhất — một màn hình, ba tầng, không phải ba hộp thoại** *(quyết định 2026-08-03)*. Bảng mã (FR126), ranh giới bóc (FR123) và luật làm sạch (FR124) mô tả **cùng một văn bản ở cùng một thời điểm**; AD-39 đã chốt chúng là một pipeline thứ tự cố định và *"xem trước hiển thị kết quả sau toàn bộ chuỗi"*. Đặc tả riêng ở mục **Đường nhập** bên dưới.

**Khối nội dung — đơn vị của mọi thao tác trong màn xem trước.** Nội dung chia thành khối theo đoạn. Mỗi khối mang đúng một trong ba trạng thái, đọc ở vạch lề như segment trong Editor:

| Vạch | Nghĩa |
|---|---|
| `confirmed` | giữ lại, người dùng đã chạm tay |
| `tm-rule` | giữ lại, **máy đoán, chưa ai xác nhận** |
| `ornament` mờ | đã loại — khối chìm xuống `surface-sunken`, chữ rút về `on-surface-variant` |

**Phân biệt giữ lại với loại bỏ bằng độ lùi, không bằng màu nhấn thứ hai.** Khối bị loại đổi cả kiểu chữ — từ chữ đọc `source-cjk` sang chữ giao diện cỡ nhỏ — nên mắt biết ngay nó không còn là nội dung. Hệ thống này vốn phân biệt bằng độ lùi (`ornament`, `surface-sunken`, `outline-faint`) chứ không bằng sắc màu; đây là dùng lại ngữ pháp sẵn có. Xanh mực `primary` vẫn chỉ dành cho ba việc cũ.

**Ranh giới do máy đoán dùng `tm-rule`, và đó không phải màu mới.** Trong toàn ứng dụng `tm-rule` đã luôn nghĩa là *máy đề xuất, chưa ai xác nhận* — đúng y nghĩa của một ranh giới thuật toán vừa đặt. Người dùng chạm vào thì nó thành `confirmed`, cùng ngữ pháp với trạng thái segment.

**Phát hiện Proofreader — gạch chân, không phải vạch lề** *(quyết định 2026-08-03)*. `FR86` bắt đánh dấu tại chỗ trên Editor, nhưng vạch lề đã dùng hết **sáu** giá trị cho trạng thái segment *(🔵 2026-08-15, Story 2.5b: năm → sáu — `draft` lấp một **hàng vốn đã thiếu** trong bảng, không xin một kênh thị giác cho một trạng thái mới; **lý do của mệnh đề này KHÔNG đổi một chữ**, chỉ con số đổi)* và cột bản dịch cố tình không chia khối trong một ô. Lời giải: phát hiện là **gạch chân lượn sóng dưới đúng cụm chữ có vấn đề**, ở `text-underline-offset: 4px` để không chạm dấu nằm dưới của `ạ` `ộ` `ợ`. Hai lớp thông tin, hai chỗ đọc — vạch lề nói *trạng thái câu*, gạch chân nói *chỗ nghi ngờ*.

Hai màu, không thêm màu mới nào vào bảng: **`error`** cho chính tả và ngữ pháp (`FR80` — có đáp án đúng), **`tm-rule`** cho nghi về nghĩa (`FR81` — là phán đoán, và màu này trong toàn ứng dụng đã luôn nghĩa là *máy đề xuất, chưa ai xác nhận*). 🔵 2026-11-03: bản dựng vẽ gạch chân nghi về nghĩa bằng `tm-text` (`var(--color-tm-text)` trong `GridBlock.vue`), không phải `tm-rule`; `tm-rule` là màu của nét và chưa bao giờ là màu chữ hay màu gạch chân của dấu. Nghĩa "máy đề xuất, chưa ai xác nhận" giữ nguyên.

**Lớp phủ — một bề rộng, một vùng cuộn** *(🔵 2026-11-17, Ice)*. Bề rộng, bậc ngoại lệ và luật cuộn ở DESIGN.md §Lớp phủ — một bề rộng, một vùng cuộn. Về hành vi: đầu và chân khung luôn trong tầm nhìn, nên nút chính không bao giờ bị cuộn khuất. Con trỏ bàn phím đi xuống danh sách thì vùng cuộn duy nhất cuộn theo; không có lần cuộn thứ hai bên trong. Màn nào cần danh sách dài cạnh khối cấu hình thì tách thành hai cột cạnh nhau, không lồng danh sách cuộn vào khung cuộn.

## State Patterns

**Trạng thái segment** — **sáu** giá trị, đọc ở cột trạng thái của lưới:

| Giá trị | Nghĩa | Sinh ra từ |
|---|---|---|
| `confirmed` | đã xác nhận | người dùng xác nhận (FR24) |
| `primary` | đang sửa, con trỏ ở đây | tiêu điểm |
| `draft` | **đã dịch tay, chưa xác nhận** | người dùng gõ chữ vào |
| `tm-rule` | điền sẵn từ TM khớp 100%, **chưa** xác nhận | FR58 |
| trống | chưa dịch | mặc định khi nhập |
| `ornament` mờ | đã về hưu do gộp/tách | AD-5 |

> 🔵 **2026-09-24 (Ice chốt, phiếu quyết #65):** giá trị *về hưu* rút khỏi vạch trạng thái — hàng về hưu không còn hiện trong lưới (AD-5), nên không đường nào tới nó. Token màu `ornament` vẫn sống cho `draft` và cho khối bị loại ở màn xem trước nhập.

> 🔵 **Sửa 2026-08-14 — Ice. Bảng cũ THIẾU MỘT HÀNG, và chỗ thiếu đó là một lỗi dùng được.**
>
> Bản cũ có năm giá trị và gom *"đã dịch tay, chưa xác nhận"* chung ô **không vạch** với *"chưa dịch"*. Hai hoàn cảnh khác hẳn nhau **trông y hệt**: người dịch nhìn một Chương dở và **không phân biệt được câu mình đã làm với câu chưa động tới**.
>
> Chỗ thiếu này đã đi vào bản dựng: `resolveSegmentRule` cho cả hai ra `'none'`, và một test khoá nó lại bằng câu *"chưa dịch cũng ⇒ KHÔNG vạch — hai hoàn cảnh, một giá trị, và đó là chủ ý"*. Chủ ý ấy đến từ bảng này, không từ lượt cài đặt.
>
> **Chuẩn ngành xác nhận chỗ thiếu:** XLIFF 2.0 tách đúng ba mốc `initial` · `translated` · `final`. Hàng `draft` mới thêm chính là `translated` — trạng thái nằm giữa *chưa làm* và *đã ký*.

Hệ thống **không bao giờ tự coi một câu là xong**. Khớp TM 100% vẫn phải người xác nhận.

**Cắt bỏ là một TRỤC RIÊNG, không phải giá trị thứ bảy** *(2026-08-14, Ice)*. Một câu nguồn có thể bị **cắt bỏ** — không dịch, không đưa vào bản ra. Nó **vẫn giữ trạng thái của riêng nó** ở bảng trên, nên nó là một **cờ độc lập**, đúng khuôn `translate="no"` của XLIFF.

- Cờ đặt trên **câu nguồn**, không phải trên bản dịch — đây là quyết định *"đoạn này không thuộc bản dịch"*, không phải một mức độ hoàn thành.
- Hàng **vẫn nằm trong lưới**, gạch ngang và mờ đi: người dịch phải thấy thứ mình đã bỏ, nếu không nó thành một lỗ hổng im lặng.
- **Đảo ngược được bất cứ lúc nào** — bỏ cờ thì câu quay về đúng trạng thái cũ với nội dung cũ.
- **Chế độ đọc và bản xuất không vẽ nó.** Không dấu vết, không `[…]`, không chỗ trống — ẩn hoàn toàn.
- Áp cho **một câu hoặc một dải câu**; phạm vi do người dùng chọn từng lần, không định trước.

**Trạng thái tra cứu** — có kết quả · không có kết quả · nhiều nguồn bất đồng. Không có trạng thái "đang tải": tra cứu chạy dưới 100ms đầu-cuối (NFR1), spinner ở đây là tiếng ồn.

**Trạng thái AI** — chưa cấu hình · đang sinh (chảy dần) · xong · lỗi · đã huỷ. **Chưa cấu hình không phải trạng thái lỗi** — ứng dụng chạy đầy đủ không cần AI (FR77), nên panel này chỉ mời cấu hình, không cảnh báo.

**Lỗi mạng và lỗi API** — nêu rõ nguyên nhân, giữ nguyên công việc đang làm, và **chỉ thử lại khi người dùng bấm** (FR75). Không tự động thử lại: với BYOK mỗi lần gọi là tiền của người dùng.

**Trạng thái bảng mã** *(2026-08-03)* — ba giá trị: **nguồn tự khai** (`.docx`, hoặc HTTP có `charset` tin được) · **tự đoán, tin cậy cao** · **tự đoán, tin cậy thấp**. Chỉ giá trị thứ ba mở dải đối chiếu năm ứng viên. Không có trạng thái lỗi: một file đọc sai bảng mã **không hỏng**, nó chỉ ra chữ không đọc được — và đó là thứ mắt phân xử, không phải thứ hệ thống phán quyết.

**Trạng thái một Chương trong một lần nhập nhiều Chương** — **sạch** hoặc **cần xem**. *Cần xem* gom **năm** nguyên nhân: bảng mã tin cậy thấp · phần bóc ra ngắn bất thường so với trung vị các Chương khác · luật làm sạch xoá quá nhiều · **số dòng bị bước chuẩn hoá nối lại cao bất thường so với trung vị các Chương khác** · link hỏng. Bộ đếm ở đầu màn xem trước luôn hiện cả hai con số.

> 🔵 *(Sửa 2026-09-15 qua `correct-course` — "lần nhập nhiều link" đã hẹp hơn AC Story 6.10, vốn áp cho **mọi** lần nhập nhiều Chương: tệp, dán tay, URL. Story 6.16b mở sang đường song ngữ. Nguyên nhân *link hỏng* chỉ có nghĩa trên đường URL, và *bóc ra ngắn bất thường* chỉ trên đường có bước bóc nội dung.)*

> 🔵 **2026-11-02:** *"luôn hiện cả hai con số"* chỉ áp khi lượt nhập có từ hai Chương; lượt một Chương ẩn bộ đếm. Xem *§Bố cục: cột cấu hình, cột văn bản, chân dính*.

> 🔵 *(Nới 2026-09-08 qua `correct-course` — thêm nguyên nhân thứ năm, khớp UX-DR29 trong `epics.md` và FR132 trong `prd.md`. Một Chương **không đo được** một dấu hiệu thì không được đếm là *sạch* dựa trên dấu hiệu ấy: AD-39 đặt bước chuẩn hoá và bước làm sạch TRƯỚC bước tách Chương, nên trên đường tệp/dán tay chỉ Chương đầu có số đếm thật. Màn hình phải phân biệt được **chưa đo** với **đã đo và sạch**.)*

**Đã lưu** — thanh trạng thái ghi "Đã lưu N giây trước". Không hộp thoại, không dấu chấm "chưa lưu" gây lo lắng: NFR18 bảo đảm mất tối đa 5 giây.

## Interaction Primitives

**Auto-Lookup** — bôi đen ở **Nguyên văn** (kể cả tab Hán Việt) thì kết quả hiện ngay ở Panel Lookup. Không copy, không paste, không hộp thoại. Đây là tương tác lặp nhiều nhất trong sản phẩm, và là **thao tác** cộng đồng đã quen tay ở QuickTranslator — **thao tác đó không được bắt học lại**.

> 🔵 **Sửa 2026-08-13 — Ice. Đây là một lượt SỬA NGUYÊN TẮC, không một lượt ngoại lệ.**
>
> Bản cũ đọc: *"bôi đen ở bất kỳ panel nào (Nguyên văn, Đề xuất AI, hoặc Bản dịch)… là thứ cộng đồng đã quen ở QuickTranslator — **không được thiết kế lại cho khác đi**."* Mệnh đề đóng đó **chặt hơn nguồn của chính nó** và **mâu thuẫn với một quyết định Ice đã ký**:
>
> - `prd.md:56` — chỗ ràng buộc này thật sự sống — chỉ nói *"**lệch quá xa** khỏi mô hình đó sẽ bị từ chối"*. Đó là một **ranh giới**, không một lệnh sao chép.
> - `.memlog.md:11` của chính tài liệu này chép đúng bản mềm: *"KHÔNG được lệch xa"*.
> - 🔴 Ngày **2026-08-02**, ba hướng thị giác được dựng và hướng **C — *"Kế thừa QuickTranslator"*** *(khung viền rõ, tương phản cao, "không cố tỏ ra hiện đại — cố tỏ ra quen tay")* **bị Ice LOẠI**; Ice chọn hướng B — Bàn viết *(`.memlog.md:15-16`)*. `DESIGN.md:149` ghi lại nguyên văn lập trường đó.
>
> ⇒ **Lập trường đúng, và nó áp cho toàn sản phẩm: QuickTranslator là mốc tham khảo để VƯỢT QUA, không phải bản mẫu để bê nguyên si.** Hai vế, và ranh giới giữa chúng phải đọc được:
>
> | | |
> |---|---|
> | **BẤT BIẾN — *thao tác*** | Bôi đen là ra kết quả, **tức thì**, không copy/paste, không hộp thoại. Đây là thứ cộng đồng đã quen tay và **không được bắt học lại** — đúng cái `prd.md:56` gọi là *"không phải dạy lại"* |
> | **MỞ — *cài đặt*** | Bề mặt nào là nguồn · kết quả trình bày ra sao · nguồn nào hiện · ngôn ngữ thị giác · bố cục. Ở đâu AuraTranslate làm **tốt hơn** được thì **phải làm tốt hơn** |
>
> 🔴 **Và vế thứ hai có chiều bắt buộc, không chỉ chiều cho phép:** giữ một khuyết điểm của QuickTranslator chỉ vì *"cộng đồng đã quen"* là **chép cả cái dở**. Một mệnh đề *"QT làm thế"* **không bao giờ đủ** để đóng một lựa chọn thiết kế — nó là dữ kiện, không phải lý lẽ.
>
> **Ca áp dụng đầu tiên, chính là lượt sửa này:** bản cũ liệt kê ba bề mặt. Hai bề mặt sau — Đề xuất AI và Bản dịch — chứa **tiếng Việt đã dịch**; tra chúng trong một từ điển zh→vi / en→vi cho **0 hàng, 0 lỗi, 0 ms** rồi **thay mất** thứ người dùng đang đọc ở Panel Lookup *(FR21 · `sprint-change-proposal-2026-08-13.md`)*. **Thao tác** giữ nguyên; **cài đặt** sửa ở đúng chỗ nó tệ hơn.

> 🔵 **Bổ sung 2026-11-12, Ice ký — FR21.** Thao tác bất biến ở bảng trên nay gồm cả **bấm một cái**: bấm một chữ ở Nguyên văn (kể cả âm Hán Việt) thì tra thuật ngữ Glossary chứa chữ đó, không có thì tra từ chứa chữ đó. Cụm đang tra đổi sang màu chữ ấm thay vì bôi đen. Kéo chuột bôi đen vẫn tra; `Mod`+click vẫn chỉ đánh dấu chỗ cắt; Chế độ đọc giữ double-click.

**Gộp và tách câu** — `⌘M` gộp, `⌘/` tách. Cả hai là command đăng ký, không phải hệ quả phụ của việc gõ. 🔵 **BỔ SUNG 2026-08-17 (Story 2.9, Ice ký):** chỗ cắt cho `⌘/` đánh dấu bằng **`Mod`+click** ở cột nguyên văn — một cú **bấm đơn hay double-click TRƠN không đánh dấu gì**. Lý do: cột đó dùng chung `mouseup` với **Auto-Lookup** (FR21), nên trước lượt sửa này mỗi lần tra một từ để **đọc** cũng rơi một dấu cắt, và một cú double-click *(bắn hai `mouseup`)* rơi **hai** dấu — cho một lượt `⌘/` người dùng không định gọi, trên dữ liệu mà AD-5 không cho hoàn tác.

**Gộp ngầm** — 🔵 **SỬA 2026-08-17 (Story 2.8).** Câu này mang bản UX-DR32 **CŨ** — *"gõ đè lên đúng vị trí ranh giới **là** ra lệnh gộp"*. Tiền đề đó đã bị Sprint Change Proposal 2026-08-14 bác *(trong lưới hai cột, ranh giới giữa hai câu là ranh giới **HÀNG**, không một vị trí con trỏ trong một dòng văn liền tục)*, và `epics.md` đã sửa theo: cử chỉ kích hoạt nay là **`Backspace` ở đầu ô** (Story 2.9). Ngữ nghĩa AD-5 dưới đây **không đổi một chữ**. Bản đúng: **`Backspace` ở đầu ô bản dịch** **là** ra lệnh gộp. Hệ thống thực hiện đúng ngữ nghĩa AD-5: hai câu cũ về hưu và vẫn tra lại được lịch sử, câu mới bắt đầu ở trạng thái chưa xác nhận với lịch sử rỗng. Một dòng báo ở lề. 🔵 **SỬA 2026-08-18 (Ice ký, SCP 2026-08-18b):** mệnh đề *"hoàn tác bằng `⌘Z`"* **RÚT**. Nó là **mẩu sót** của chính lượt sửa 2026-08-17 ở dòng này — lượt ấy thay cử chỉ kích hoạt nhưng để nguyên vế `⌘Z` ở cuối câu — và nó **mâu thuẫn với `:169` trong cùng tệp**: *"trên dữ liệu mà **AD-5 không cho hoàn tác**"*. Đo thêm: không FR nào đòi hoàn tác, và dòng báo đang chạy *(`vi.json:101`)* không hứa nó. **Đường quay lại là gọi lại chính lệnh gộp/tách** — cả hai là lệnh có sẵn; không byte nào bị phá, cái mất là công sức thao tác. **Không chặn, không hỏi lại** — chặn lại sẽ phá đúng cảm giác tự do mà Editor liền mạch tồn tại để có. 🔵 **SỬA 2026-11-01 (Ice chọn):** cử chỉ `Backspace` ở đầu ô **RÚT**. Ice dùng thật: xoá chữ rồi bấm thừa một cú là gộp nhầm câu, không hỏi, không hoàn tác được, và caret về đầu ô mới nên mỗi cú sau gộp thêm một câu. Gộp nay là lệnh tường minh `⌘M` hoặc mục menu chuột phải của câu; `Backspace` ở đầu ô không làm gì. Ngữ nghĩa AD-5 không đổi.

**Đưa bản dịch AI sang Editor** — `⌘⇧↵`, luôn do người dùng chủ động (FR72). Không có đường nào để kết quả AI tự chảy vào Bản dịch.

**Sửa ranh giới bóc — bàn phím là đường chính** *(2026-08-03)*. Bản năng thiết kế cho việc chọn vùng văn bản là **kéo chuột**, và đó là chỗ màn xem trước dễ thủng NFR17 nhất. Mô hình thao tác đi theo khối, không theo con trỏ ký tự:

| Phím | Việc |
|---|---|
| `J` `K` hoặc `↑` `↓` | đi giữa các khối |
| `Space` | bật/tắt giữ khối đang chọn |
| `[` `]` | đặt đầu và cuối vùng giữ một lần |
| `E` | mở bộ chọn bảng mã |
| `R` | bật/tắt luật làm sạch đang khớp khối này |
| `⌥←` `⌥→` | Chương trước / sau trong cùng lần nhập |
| `⌥W` | chỉ xem các Chương **cần xem** |
| `⌘↵` | xác nhận nhập |

Kéo chuột vẫn dùng được, nhưng nó là **đường thứ hai**. Mọi phím trên là command đăng ký trong `CommandRegistry` như mọi thao tác khác (AD-34).

**Sync Scrolling** — đồng bộ cuộn giữa Nguyên văn, Đề xuất AI và Bản dịch, có công tắc rõ ràng (FR20). Đây là lý do preset 2×2 đặt Nguyên văn và Bản dịch **cạnh nhau**: đối chiếu theo chiều ngang là thao tác lặp hàng trăm lần mỗi Chương.

## Accessibility Floor

Đây là hợp đồng cấu trúc, không phải danh sách mong muốn — cưỡng chế bởi AD-34.

1. **Mọi thao tác đi qua `CommandRegistry`.** Handler chuột chỉ được `dispatch` một command đã đăng ký. Nhờ vậy "thao tác nào chưa gán được phím" là câu hỏi liệt kê được tự động. Command id dùng khoá chấm có tiền tố miền, cùng hình dạng khoá `vi.json`.
2. **Mỗi chế độ và mỗi panel khai báo điểm vào focus.** Chuyển panel phải dời focus DOM tường minh. Không chế độ nào để focus rơi về `body`.
3. **Tiêu điểm luôn nhìn thấy** — vạch dọc `primary` ở mép trái panel cộng tiêu đề đậm màu. 🔵 2026-10-25 Ice bỏ vạch dọc ở mép trái panel; chỉ còn tiêu đề tab đậm màu.
4. **Màu chỉ đến từ token đã kiểm tương phản** ở cả hai theme. Xem bảng sàn tương phản trong `DESIGN.md` — ba màu đã bị loại vì trượt AA.

**Tiêu chí nghiệm thu (NFR17):** dịch trọn một Chương từ đầu tới cuối — mở từ Library, tra cứu, gọi AI, đưa sang, sửa, gộp một câu, xác nhận, sang Chương kế — **không chạm chuột một lần nào**.

**Ngoài phạm vi v1:** hỗ trợ trình đọc màn hình (ARIA đầy đủ, VoiceOver/NVDA). Ranh giới có chủ ý, ghi ở PRD §3.2 — không phải thiếu sót cần vá lén.

## Bề mặt nhập — lưới hai cột đối chiếu

> 🔵 **Mục MỚI, 2026-08-14 — Ice ký sau một phiên bàn tròn có bản dựng thật trước mắt.**
>
> Mục này **lật** hình dạng cũ của Editor (*một dòng văn liên tục, không ô, không bảng*) và **viết lại UX-DR13**. Nó ra đời vì một câu của Ice: *"nhập biên dịch vô cùng tệ hại… nếu không app gần như vứt bỏ, vô dụng."*

### Vì sao đổi — ba quyết định đúng chồng lên nhau thành một bề mặt sai

Không có lỗi cài đặt nào ở đây. Có **ba quyết định, mỗi cái hợp lý một mình**:

1. Bảng trạng thái thiếu hàng `draft` ⇒ *đã dịch* và *chưa dịch* trông y hệt.
2. Lượt thu hẹp UX-DR20 *(Ice ký 2026-08-13, đo thật: mỗi câu rỗng đẩy chữ **9,05 px**, một Chương mới thụt hàng trăm px và bố cục **nhảy trong lúc làm việc**)* gỡ nét ranh giới của câu rỗng ⇒ câu chưa dịch rộng **0 px**, vô hình, **không bấm trúng được bằng chuột**.
3. Ba khoá lỗi từ chối không có đường ra màn hình ⇒ bấm xác nhận trên một câu chưa dịch thì **không một pixel nào đổi**.

Cộng lại: người dịch **không thấy** câu chưa dịch, **không bấm được** vào nó, và khi thao tác bị từ chối thì **không được báo**. Ba lần im lặng liên tiếp.

**Nguyên nhân gốc nằm ở hình dạng, không ở ba mục trên.** Một dòng văn liên tục là hình dạng để **ĐỌC** một bản dịch đã xong. Suốt thời gian dịch, bề mặt ấy **gần như rỗng** — và một dòng văn liên tục không có cách nào diễn đạt *"ở đây sẽ có một câu, nhưng chưa"* mà không hoặc **chiếm chỗ** (bố cục nhảy) hoặc **tàng hình** (không bấm được). Hai vế đó đã được đo và chúng **xung khắc**.

⇒ Văn xuôi chảy liên tục **không mất** — nó **về Chế độ đọc**, đúng chỗ của nó. Đây là khuôn memoQ: **lưới để làm việc, bản xem trước để đọc**.

### Hình dạng

**Mỗi câu là một HÀNG.** Trên hàng đó, từ trái sang: **vạch trạng thái** · **số câu** · **nguyên văn** · **bản dịch**. 🔵 2026-10-13 (D3): nhãn trạng thái không còn hiện; chữ trạng thái vẫn nằm trong hàng, ẩn khỏi mắt, cho trình đọc màn hình. Trạng thái nhìn thấy do vạch mang (DESIGN.md §Vạch lề segment).

- **Cùng một hàng là cùng một câu.** Đối chiếu trở thành **cấu trúc**, không còn là một tính năng phải dựng.
  ⇒ **FR20 (Sync Scrolling) mất hai phần ba lý do tồn tại** — `Source ↔ Editor` nay là cùng một hàng.
  🔵 **Sửa 2026-08-14 sau lượt rà correct-course.** Bản đầu của mục này viết *"FR20 thành thừa — không còn hai thứ để đồng bộ"*, và câu đó **không đúng**: FR20 khai **ba** panel, và nó **bỏ quên panel Đề xuất AI** — thứ vẫn là một cột riêng ở cả Ⓑ-1 lẫn Ⓑ-2, với nội dung cả Chương nếu Epic 4 dựng chế độ dịch **theo lô**. **Kết luận không đổi** *(Ice chốt rút hẳn FR20 ngày 2026-08-14)*, nhưng lý do phải nói đúng: cặp thứ ba bị **bỏ**, không phải **không tồn tại**. Món nợ có chủ **Epic 4**.
  ⇒ Nhu cầu *"bấm câu gốc thì câu dịch sáng lên"* **biến mất** thay vì phải cài. *(Nhu cầu đó có thật — Ice hỏi 2026-08-14 — và `epics.md` **không có FR nào** cho nó.)*
- **Ô trống có chiều cao thật.** Câu chưa dịch không thể tàng hình: hàng có chiều cao riêng, độc lập với việc nó có chữ hay không. Đây là điều kiện mà hình dạng cũ **không thể** thoả.
- **Một câu, một vạch.** Máng lề trở lại đúng nghĩa gốc của UX-DR19.
  Ở hình dạng cũ, nhiều câu chung một dòng thị giác nên các vạch phải xếp thành làn ngang — và *"hai vạch, bốn vạch"* chỉ có nghĩa **"dòng này có bốn câu"**, không phải một mức trạng thái. Một ngôn ngữ thị giác **trông như có nghĩa mà không có nghĩa**; nó tệ hơn không nói gì.
- **Ngắt đoạn** đọc từ `is_paragraph_end` đã lưu, dựng thành khoảng thở giữa các nhóm hàng — **không** phải một hàng rỗng.

### Bố cục — UX-DR13 viết lại

UX-DR13 cũ khai *"lưới 2×2, hàng trên `Nguyên văn | Bản dịch`"*, với lý do *"đối chiếu ngang là thao tác lặp hàng trăm lần mỗi Chương"*. Lý do ấy **vẫn đúng** — nhưng lưới hai cột phục vụ nó **tốt hơn**, và nó **gộp** hai panel đó làm một.

Hai hình dạng, **cả hai đều dựng**, người dùng chọn — *"không cứng ngắc"* (Ice, 2026-08-14):

| | Hình dạng | Ghi chú |
|---|---|---|
| **Ⓑ-2** *(mặc định)* | Lưới chiếm **trái, toàn chiều cao**; Tra cứu và Đề xuất AI xếp dọc bên phải | Nhiều câu trong tầm mắt nhất |
| **Ⓑ-1** | Lưới chiếm **cả bề ngang ở trên**; Tra cứu và Đề xuất AI hàng dưới | Cột nguyên văn rộng gấp đôi — dễ thở cho Hán Việt |

### Hán Việt — giữ nguyên FR19, không mặc định thông minh nào

Hán Việt sống **bên trong ô nguyên văn**. Cả hai chế độ FR19 còn nguyên: **chuyển đổi** (thay chỗ chữ Hán) hoặc **song song** (xếp dưới, token `source-hanviet`).

**Người dùng tự bật tắt.** Ice ký 2026-08-14, và ký kèm một lời từ chối: **không** buộc chế độ đi theo bố cục, **không** tự mở riêng cho hàng đang sửa. Hai phương án "thông minh" đó đã được nêu và **bị bác**.

**Auto-Lookup (FR21) không mất gì** — vùng chọn vẫn nằm trong ô, ô vẫn mang neo `segment.id`. Thao tác quen tay từ QuickTranslator giữ nguyên từng nhịp.

⚠️ **Cái giá, ghi ra thay vì để người sau tự phát hiện:** âm Hán Việt là chữ Latin, nên một câu Hán ~30 ký tự nở ra ~150 ký tự — dài gấp 4–5 lần dòng gốc. Ở cột hẹp của Ⓑ-2 *(ước ~330 px)*, một hàng bật *song song* có thể cao **6–7 dòng**, ăn mất chính thứ Ⓑ-2 được chọn để có. **Đây là ước lượng hình học, CHƯA ĐO trên bản dựng thật** — nó là một cận để cảnh báo, không phải một phép đo. Ai dựng thì đo lại và ghi số.

### Phím

| Phím | Việc |
|---|---|
| `⌘Enter` | **Xác nhận và sang câu kế.** Chuẩn memoQ + Trados; đã có sẵn trong bản dựng — 🔵 **SỬA 2026-12-20 (Ice quyết):** mặc định *Xác nhận câu đang sửa* (`editor.confirm_segment`) đổi sang `Enter` trần (bỏ `Mod+Enter`), xác nhận và sang câu chưa xác nhận kế tiếp; người dùng vẫn gán lại được về `⌘Enter` hay `⇧Enter` ở màn Phím tắt. |
| `Enter` | **Xuống dòng trong ô** — và đây là chỗ chứa quyền *"bản dịch ngắt đoạn khác bản gốc"* — 🔵 **SỬA 2026-12-20 (Ice quyết):** mặc định nay là **Xác nhận và sang câu chưa xác nhận kế tiếp** khi con trỏ ở trong ô bản dịch (`isContentEditable === true`); ngoài ô bản dịch (`<button>`, `<a>`, Thư viện, danh sách Chương, Chế độ đọc, thanh TM/Glossary, `<input>`/`<textarea>`) vẫn nhường hành vi gốc. Xuống dòng mặc định chuyển sang `Shift+Enter`; nếu gán *Xác nhận câu đang sửa* sang phím khác, `Enter` trần tự về lại xuống dòng. |
| `Shift+Enter` | dự phòng cho xuống dòng, nếu bản dựng cần hai đường — 🔵 **THÊM 2026-11-13 (Ice quyết):** người dùng gán `Shift+Enter` cho *Xác nhận câu đang sửa* ở màn phím tắt thì nó xác nhận ngay trong ô bản dịch, ngoại lệ duy nhất của luật vùng gõ (`CommandSpec.shiftEnterWhileTyping`, nay `firesInEditingHost`). Ô input ngoài lưới vẫn nhường, `Enter` trơn vẫn xuống dòng. 🔵 **SỬA 2026-12-11 (Ice quyết):** không còn là ngoại lệ duy nhất — tám lệnh `editor.*` di chuyển/xác nhận khai `CommandSpec.firesInEditingHost`, và hợp âm người dùng gán cho chúng chạy trong ô nếu là `F1`–`F12`, `⌥`+mũi tên (không `⇧`) hoặc `⇧Enter`; màn Phím tắt báo khi gán hợp âm không chạy trong ô. 🔵 **SỬA 2026-12-20 (Ice quyết):** mặc định trong ô bản dịch nay là **xuống dòng trong ô** (`insertLineBreak`, chèn `\n` phẳng theo AD-46, không tách câu theo AD-37; ngoài ô bản dịch vẫn giữ `library.continue_translation`). `chordFiresInEditingHost` mở rộng thêm `Enter` trần cho cả tám lệnh `editor.*` có cờ `firesInEditingHost` kèm ràng buộc `Enter` trần chỉ bắn trong ô bản dịch; `Shift+Enter` vẫn chạy trong ô nếu người dùng gán lại. |
| `⌘M` | **Gộp với câu trên**, cùng mục menu chuột phải của câu — 🔵 **SỬA 2026-11-01 (Ice chọn):** hàng này từng ghi `Backspace` đầu ô; cử chỉ đó đã rút, `Backspace` ở đầu ô không làm gì. |
| `Mod`+click | **Đánh dấu chỗ cắt** ở cột nguyên văn — 🔵 **THÊM 2026-08-17 (Story 2.9).** Bấm đơn/double-click trơn để trống cho tra cứu (FR21). Bấm trùng một điểm đã có thì **gỡ** nó ra. |
| `⌘/` | **Tách câu, thực hiện ở CỘT NGUYÊN VĂN** — 🔵 **SỬA 2026-08-17 (Story 2.8):** ô này viết `⌘T`, ngược `epics.md:2502` *(AC, nguồn chính thức)* và ngược chính dòng `:169` của tệp này. Hợp âm đã đăng ký trong mã là `Mod+Slash`. |
| `⌘⌥↓` | **Câu chưa dịch kế tiếp** — 🔵 **SỬA 2026-08-18 (Story 2.10, Quyết định #1(c), Ice ký):** ô này viết `⌥↓`, và phím đó **không dùng được ở ca thường nhất**. Đo trên WKWebView 605.1.15 thật: `Alt` không phải phím bổ trợ chính nên luật vùng gõ (`commands/keys.ts`) **nuốt** hợp âm khi caret đang ở trong một ô bản dịch — tức đúng lúc người dùng vừa gõ xong một câu và muốn nhảy tiếp. Đối chứng dương: cùng hợp âm với tiêu điểm **ngoài** ô thì lệnh chạy. Thêm `⌘` để nó đi qua luật ấy; `⌥↓` được trả lại cho *"xuống cuối đoạn"* của macOS. Command id **không đổi**, nên phím người dùng đã tự gán vẫn giữ nguyên. |
| `⌘⌥]` `⌘⌥[` | **Chương sau** / **Chương trước** — 🔵 **THÊM 2026-08-18 (Story 2.11, FR26).** Bảng này trước đó **không một hàng nào** cho chuyển Chương, và chỗ người ta tưởng đã đặt trước — `⌥←`/`⌥→` — hoá ra thuộc bảng *"Sửa ranh giới bóc"* ở `:184` **của màn xem trước nhập** (UX-DR33), không phải Workspace. Cặp phím trần ấy cũng **không dùng được** ở đây: `commands/keys.ts` nuốt mọi hợp âm không mang `⌘`/`Ctrl` khi caret đang trong ô bản dịch, tức đúng ca thường nhất của FR26 *(người dùng vừa gõ xong câu cuối Chương)* — cùng phép đo đã lật `⌥↓` → `⌘⌥↓` ở Story 2.10. Cặp ngoặc mang `⌘` nên nó đi qua. **Chuyển Chương flush bản dịch đang gõ TRƯỚC**, và một lượt flush trượt thì **chặn** lượt chuyển. Ở Chương đầu/cuối: báo trên thanh trạng thái, **không quay vòng**. |
| *(chưa gán)* | **Câu kế tiếp** / **Câu trước đó** — 🔵 **THÊM 2026-08-18 (Story 2.10, FR25).** Hai lệnh điều hướng **theo vị trí**: chúng **dừng** ở câu đã cắt bỏ, khác `⌘⌥↓` vốn nhảy qua *(nếu cả ba cùng nhảy qua thì không đường bàn phím nào đưa con trỏ tới một câu đã cắt bỏ để khôi phục — FR133 vế "đảo ngược được" sẽ chỉ còn đường chuột)*. **Cố ý chưa có phím mặc định** (Quyết định #2(c), Ice ký): người dùng tự gán qua màn hình phím tắt. |

🔴 **`Enter` trơn KHÔNG được giao việc xác nhận, và đây là một quyết định có bằng chứng.** OmegaT có dùng `Enter` để sang câu, nhưng kèm tuỳ chọn *"Use TAB to Advance"* đặt ra **chính vì `Enter` va chạm với bộ gõ IME**. Người dùng của sản phẩm này gõ **tiếng Việt bằng bộ gõ**, nơi `Enter` là phím chốt dấu. Giao `Enter` cho việc ký nghĩa là một lượt chốt Telex có thể **xác nhận nhầm một câu rồi nhảy đi**.
Lớp lỗi này **không đường nghiệm thu nào của dự án bắt được** — không bộ chạy test nào mô phỏng được một bộ gõ tiếng Việt thật. Nó chỉ lộ ra ở tay người dùng. 🔵 **SỬA 2026-12-20 (Ice quyết):** lệnh cấm `Enter` trần này được đảo — mặc định *Xác nhận câu đang sửa* chuyển sang `Enter` trần để thuận tiện khi xác nhận lặp lại ở mọi câu. Chốt IME ở đầu `keys.ts::handle` kiểm cả `isComposing === true` lẫn `keyCode === 229`; vì bộ test vẫn không mô phỏng được bộ gõ tiếng Việt thật, phép thử tay trên macOS (Ice) và Windows (`B7`) được ghi vào `deferred-work.md`.

🔴 **TÁCH làm ở cột nguyên văn, GỘP làm được từ cả hai phía.** Tách một segment là tách **cả hai vế**; một vị trí con trỏ bên bản dịch **không suy ra được chỗ cắt bên nguyên văn** — không có phép chiếu nào từ ký tự tiếng Việt sang ký tự tiếng Trung. Cùng lý do Trados và memoQ đều bắt tách ở cột nguồn. Gộp thì ngược lại: kết quả xác định ở cả hai vế *(nối `source_text` của hai câu, nối `target_text` của hai câu)*, nên nó chạy được từ `⌘M` khi caret ở ô bản dịch. 🔵 2026-11-01: câu này từng ghi *"từ một phím `Backspace`"*; cử chỉ đó đã rút.

**Hệ quả cho ý "gõ dấu chấm để tách câu"** *(Ice nêu 2026-08-14)*: nửa **gộp** của ý đó dựng được và tự nhiên; nửa **tách** thì vướng đúng bức tường trên. Và nó **không cần thiết**: một segment giữ `target_text` là **một chuỗi bất kỳ** — viết hai câu Việt cho một câu Trung **không đòi tách gì cả**.

## Đường nhập — màn nhập

*(Mục bổ sung 2026-11-15. Ice: "nhập nội dung đang tách nhiều trường thao tác riêng rẽ, trùng lặp và chưa nhất quán… chia ra nhiều cửa sổ, nhiều thao tác dư thừa". Trước ngày này màn nhập chưa có đặc tả: mỗi story thêm nguồn mới gắn một khối và một nút riêng. Mockup [`mockups/import-entry.html`](mockups/import-entry.html).)*

Màn nhập là bước đứng trước màn xem trước hợp nhất. Nó gồm **một lớp phủ, một khối chung, ba tab nguồn và một nút đi tiếp**, và thay màn *Nhập từ website* riêng. Ice chọn hình dạng này (Phương án A) trong ba phương án. Hai phương án còn lại là B (một ô vào tự nhận loại nguồn) và C (màn nhập chỉ nhận nguồn, mọi trường dời sang màn xem trước); số thao tác của từng phương án nằm trong memlog 2026-11-15.

Hiện trạng, đếm từ template chưa đo trên app: Tên và Ngôn ngữ nguồn được hỏi ba lần (màn nhập, màn URL, màn xem trước). Màn nhập có bốn nút đi tiếp ("Tạo Tác phẩm từ văn bản", "…từ tệp", "…từ tệp song ngữ", "Nhập từ website…"). Nhập một tệp vào Tác phẩm mới mất 6 thao tác, kể cả gõ tên. Theo đặc tả này, Tên không còn phải gõ, và kéo thả một tệp chỉ còn 4 thao tác: mở, thả, Xem trước, Nhập. Nhập 50 link mất 6 thao tác, nay còn 5.

| Vùng | Chứa | Hành vi |
|---|---|---|
| **Khối chung** | Đưa vào (Tác phẩm mới / Tác phẩm đã có + ô chọn) · Tên Tác phẩm · Ngôn ngữ nguồn (Tự phát hiện · Tiếng Trung · Tiếng Anh) · Thể loại | Hiện một lần, đứng trên hàng tab, giữ nguyên khi đổi tab. Chọn *Tác phẩm đã có* thì ba trường dưới hiện giá trị của Tác phẩm đó và không sửa được |
| **Hàng tab nguồn** | Dán · Tệp · URL | Dáng *tab con trong panel* (DESIGN.md §Ba cấp điều khiển). Đổi tab không xoá nội dung tab khác; chỉ tab đang chọn được gửi đi |
| Tab **Dán** | Một ô văn bản | — |
| Tab **Tệp** | Danh sách tệp (tên · loại nhận ra · `Bỏ`) · `Chọn tệp…` (hộp thoại hệ điều hành, chọn nhiều) · dòng *hoặc thả tệp vào bất kỳ đâu trên khung này* kèm danh sách đuôi | Nhận `.txt` `.md` `.docx` `.csv` `.tsv`. Hộp thoại và kéo thả đọc **cùng một** danh sách đuôi |
| Tab **URL** | Ô dán link có cột số dòng · *N link · sẽ tạo N Chương · M domain* · *Chỉ tải đúng N link này. Không tìm thêm link nào khác.* | Giữ nguyên lời hứa và bộ đếm của màn URL cũ (NFR19) |
| **Chân** | Đích (*Tạo Tác phẩm mới* / *Thêm Chương vào cuối «tên»*) · `Huỷ` · nút chính | Nút chính là `Xem trước ⌘↵` ở tab Dán và Tệp, `Tải N link ⌘↵` ở tab URL, vì bấm ở tab URL là gọi mạng nên nhãn phải nói ra |

**Tên tự điền khi ô còn trống** (Ice). Tab Tệp lấy tên tệp đầu tiên bỏ đuôi; tab Dán lấy dòng đầu không trống; tab URL lấy tiêu đề bài đầu tiên sau khi tải, tức điền ở màn xem trước. Tên người dùng đã gõ không bao giờ bị đè. Vì thế **Tên trống không khoá nút chính**; màn xem trước vẫn khoá `Nhập` khi tên còn trống, như hiện nay.

**Màn xem trước giữ Tên · Ngôn ngữ nguồn · Thể loại sửa được, điền sẵn** (Ice). Ở đó người dùng sửa khi đã thấy nội dung và kết quả dò ngôn ngữ, không phải nhập lại.

**Thả tệp ở bất kỳ đâu trên lớp phủ** (Ice). Khi đang kéo tệp, cả khung hiện một lớp viền đứt `primary` ghi *Thả để thêm N tệp vào tab Tệp*. Thả xong, màn chuyển sang tab Tệp và thêm tệp vào danh sách. Lớp viền chỉ để báo hiệu, không nhận tiêu điểm.

**Song ngữ không có tab riêng** (Ice). `.csv` và `.tsv` luôn là song ngữ. `.docx` do app dò bảng hai cột: danh sách tệp ghi *.docx, dò khi xem trước*, và màn xem trước có công tắc *Đọc như văn bản thường / Đọc như song ngữ* để sửa khi dò sai.

**Một lượt nhập chỉ một loại tệp** (Ice). Tệp thường lẫn với tệp song ngữ thì tệp khác loại được tô `error` và ghi *song ngữ, khác loại*. Nút chính khoá, kèm câu *Một lượt nhập chỉ một loại: bỏ tệp song ngữ, hoặc bỏ các tệp văn bản.*, và mỗi tệp đều có `Bỏ`. [ASSUMPTION] Hai tệp song ngữ trong một lượt cũng bị từ chối theo cùng cách, vì đường song ngữ nhận một tệp.

**Tác phẩm đã có áp cho mọi tab** (Ice). Lối vào đặt ở hai chỗ: ô *Đưa vào* trong màn nhập, và lệnh *Thêm Chương…* trên thẻ Tác phẩm cùng thanh hành động danh sách Chương. Lệnh *Thêm Chương…* mở màn nhập với Tác phẩm đó đã chọn sẵn. Riêng nguồn song ngữ thì phía Rust chưa nhận đích có sẵn. Cho tới khi nhận được, màn xem trước báo rõ lý do và đề nghị chuyển sang Tác phẩm mới; app không bao giờ khoá im lặng.

**Phím.** `⌘↵` là nút chính, `Esc` đóng lớp phủ. Hàng tab theo mẫu tablist: `←` `→` đổi tab khi tiêu điểm ở hàng tab. [ASSUMPTION] Lần mở đầu tiên chọn tab Dán, sau đó nhớ tab dùng lần cuối. Hai lời mời ở Library rỗng (*dán* · *chọn tệp*) mở thẳng tab tương ứng.

## Đường nhập — màn xem trước hợp nhất

*(Mục bổ sung 2026-08-03 cho FR122–FR128. Đây là bề mặt **đầu tiên** người dùng chạm vào sản phẩm, và là nơi hai lỗi đắt nhất của ứng dụng có thể xảy ra im lặng.)*

### Thứ tự nhìn đi theo quan hệ nhân quả

Ba tầng nằm trên **một** màn hình, xếp dọc theo đúng thứ tự chúng phụ thuộc nhau:

| Tầng | Việc | FR |
|---|---|---|
| **1** | Bảng mã | FR126 |
| **2** | Ranh giới nội dung | FR123 |
| **3** | Luật làm sạch | FR124 |

**Bảng mã đứng trên cùng vì bảng mã sai thì mọi thứ dưới nó vô nghĩa** — bóc nội dung trên chữ rác, luật khớp vào chữ rác. Đặt nó xuống dưới hay giấu vào Cài đặt sẽ khiến người dùng ngồi sửa ranh giới trên một văn bản đã hỏng. Chuẩn hoá xuống dòng và khoảng trắng (FR125) không có tầng riêng: nó chạy ngầm và kết quả là thứ ba tầng trên đang hiển thị.

Không có nút *"Tiếp theo"* giữa các tầng. Đổi bảng mã ở tầng 1 thì tầng 2 và 3 dựng lại **ngay, trong bộ nhớ** — chưa segment nào tồn tại nên không có gì phải cho về hưu (AD-39). Đây chính là cách thoả điều kiện nghiệm thu *"sửa được mà không phải nhập lại từ đầu"* của FR126.

> 🔵 **2026-11-02 (Ice chọn Phương án 1):** ba tầng không còn xếp dọc trên một dòng chảy. Thứ tự nhân quả giữ nguyên **trong cột cấu hình** (bảng mã trên luật làm sạch), còn tầng 2 thành cột văn bản. Lý do và bố cục ở mục *Bố cục: cột cấu hình, cột văn bản, chân dính* ngay dưới.

### Bố cục: cột cấu hình, cột văn bản, chân dính

*(Mục bổ sung 2026-11-02. Ice: "phải kéo mãi mới tới cuối trang để nhập 1 chương". Mockup [`mockups/import-preview-gon.html`](mockups/import-preview-gon.html) đặt hiện trạng dựng lại và hai phương án cạnh nhau.)*

Một bài epochtimes.com bóc ra 301 khối (67 giữ · 234 loại). Bố cục dọc vẽ đủ 301 khối, in lại ~4 KiB văn bản ở tầng luật, rồi mới tới nút xác nhận. Trên mockup ở khung 1280×860 (WebKit Playwright, chưa đo app thật): phải cuộn **18 955 px** mới thấy nút; bố cục dưới đây **0 px**, 67 khối hiện ra thay vì 301. Phương án 2 (một cột thu gọn, giữ thứ tự dọc, thanh nhảy tầng) cũng ra 0 px; Ice chọn Phương án 1 vì sửa luật, xuất xứ hay bảng mã mà mắt vẫn ở trên văn bản.

Áp cho mọi đường nhập (URL, tệp, dán tay) — đường URL thôi bị ép một cột.

| Vùng | Chứa | Hành vi |
|---|---|---|
| **Cột cấu hình** (trái, ~344 px) | Nguồn (link/tệp, Bỏ) · Đưa vào (Tác phẩm mới/đã có) · tên Tác phẩm · ngôn ngữ nguồn · Bảng mã · Luật làm sạch · Xuất xứ (bốn trường xếp dọc) | Dính đầu khi cột văn bản cuộn; dài hơn khung thì tự cuộn riêng |

🔵 2026-11-15 (Ice): cột cấu hình thêm **Thể loại** cạnh tên và ngôn ngữ nguồn. Cả ba điền sẵn từ màn nhập và sửa được ở đây, không bắt nhập lại; Đưa vào chỉ đọc. Xem §Đường nhập — màn nhập.
| **Cột văn bản** (phải) | Tầng 2: dãy khối của Chương đang chọn, có biên `[` `]` | Cuộn theo trang |
| **Chân dính** | *Sẽ tạo N Chương · số ký tự · ~ứng viên Glossary · trạng thái ban đầu* · *Chưa ghi gì xuống đĩa · Đã gọi N domain · xem* · `Huỷ` · `Nhập N Chương ⌥⌘↵` | Luôn hiện, ở mọi vị trí cuộn |

**Tên Tác phẩm cao theo nội dung, không cuộn trong ô** (Ice 2026-11-02). Tiêu đề bài báo thường dài hai đến bốn dòng; một ô cuộn giấu đúng phần người dùng cần đọc lại trước khi tạo Tác phẩm.

**Khối loại liền nhau gộp thành một dải:** *`▸ 98 khối đã loại` · loại nội dung · vài chữ đầu · Mở*. Mở dải thì từng khối hiện với `Giữ khối này`. J/K đi qua dải như một khối, dải đang nhắm mở bằng `Space`. Khối giữ luôn hiện đủ. Đây là thứ đưa số khối vẽ ra từ 301 về 67.

**Tầng sạch thu thành một dòng.** Bảng mã tin cậy cao: *`UTF-8 · tin cậy cao · Đổi E`*; dải năm ứng viên chỉ tự mở khi tin cậy thấp (giữ nguyên *Lỗi bảng mã tự lộ ra bằng mắt*). Luật làm sạch **không in lại văn bản**: chỗ bị xoá gạch ngang ngay trong khối ở cột văn bản, đúng câu đã viết ở *Luật làm sạch hiện thứ sắp bị xoá*.

**Nhiều Chương:** con trỏ Chương (`⌥←` `⌥→`), bộ đếm *cần xem / sạch* và `⌥W` đứng ở đầu cột văn bản như [`mockups/web-import.html`](mockups/web-import.html); danh sách Chương mở được từ đó. **Một Chương:** cả khối Tách Chương ẩn, chân dính đã nói *Sẽ tạo 1 Chương*. 🔵 2026-11-02: câu *"bộ đếm luôn hiện cả hai con số"* ở mục *Trạng thái một Chương* nay chỉ áp khi lượt nhập có từ hai Chương.

#### Phân cấp: phần chính mở, phần phụ gập

*(🔵 2026-12-28, Ice chọn Phương án A. Ice: "không có chính phụ, phân cấp rõ ràng gì cả, nhìn các dòng cứ đều đều nhau". Mockup [`mockups/import-preview-phan-cap.html`](mockups/import-preview-phan-cap.html) có hiện trạng, hai phương án và năm trường hợp của A. Khối này thay mọi câu trái nó trong mục *Bố cục*.)*

Phương án B giữ mọi nhóm mở. Với tệp 12 Chương có hai luật, đo trên mockup 1280×860 (Chromium, chưa đo app thật): A có 4 ô và nút ở cột trái, B có 12 và phải cuộn.

- **Cột cấu hình là một thẻ** `surface` có bóng `panel`, gồm hai nhóm: **Tác phẩm** (luôn mở) rồi **Nguồn và xử lý** (gập). Văn bản dán không có dòng nguồn nên nhóm thứ hai mang tên *Xử lý văn bản*. Đường kẻ chỉ đứng giữa hai nhóm, không kẻ giữa các dòng; trong nhóm cách 14px, giữa hai nhóm cách 28px phía trên đường kẻ.
- **Tác phẩm:** nhãn đứng trên ô. Tên dùng `read-md` nét 600, là chữ lớn nhất trong thẻ, cao đúng số dòng của tên (một dòng là 35px). Hai chip ngôn ngữ nằm cùng một hàng. *Tạo mới* / *Đã có* đứng ở góc phải tiêu đề nhóm, thay dòng *Đích: …*; với Tác phẩm đã có, ba trường là chữ, không phải ô.
- **Nguồn và xử lý:** mỗi việc một dòng *nhãn · giá trị hiện tại · hành động*, theo thứ tự Link/Tệp → Bảng mã → Luật làm sạch → Tách Chương (tệp, dán) hoặc Xuất xứ (URL). Bấm dòng hoặc `Enter`/`Space` thì mở tại chỗ; các dòng mở độc lập. Gập lại không làm mất chữ đang gõ dở.
- **Dòng tự mở, không gập được, khi có việc cần xem:** bảng mã tin cậy thấp, mẫu tách hỏng, mẫu neo `^` chỉ ra một Chương, lỗi thêm hoặc sửa luật, lỗi lưu xuất xứ. Giá trị của dòng có lỗi mang `error`. `E` mở dòng Bảng mã, `R` mở dòng Luật làm sạch, rồi tiêu điểm vào trong dòng đó.
- **Bảng mã ẩn hẳn** khi không có ứng viên nào để đổi (văn bản dán). Khung *Nguồn tự khai bảng mã* bỏ.
- **Xuất xứ** ghi trường còn thiếu (*Thiếu tác giả*); đủ bốn trường thì ghi tên báo. Mở ra vẫn là bốn trường, trường trống giữ câu *không tìm thấy*.
- **Cột văn bản là một tờ** `surface-page` cao hết khung và tự cuộn; không có nền lạnh nào bên trong. Bỏ tiêu đề *Ranh giới nội dung* ở đường tệp và dán. Đường URL: một hàng đầu gồm *Chương 1/3 ‹ ›*, số khối giữ và loại, *cần xem*, nút dịch.
- **Khối không in nhãn trạng thái** (Ice 2026-12-28): *Đoán là nội dung*, *Nội dung*, *Đã loại* bỏ khỏi mặt khối. Trạng thái đọc ở vạch lề và độ lùi; trình đọc màn hình vẫn nghe được. Nút của khối đang chọn nằm bên phải chữ, cột hẹp thì xuống dưới chữ, và đổi khối đang chọn không làm các dòng nhảy.
- **Danh sách Chương** (tệp và dán, từ hai Chương) đứng trên văn bản, vì kiểm mẫu tách là việc đầu tiên ở đường này. Đường URL giữ danh sách dưới văn bản, vì đã có `‹ ›`.
- **Link hoặc tệp hỏng:** chưa có gì để xem trước nên danh sách nguồn mở sẵn, chiếm cả bề ngang; chân màn ghi số mục hỏng và cách gỡ, nút Nhập khoá.
- **Chân màn dán đáy khung**, tràn hai mép, nền `surface`: *12 Chương* nét 600, phần còn lại `on-surface-variant`. Bỏ *Trạng thái ban đầu*, vì luôn là *Chưa bắt đầu*.

**Một tiêu đề, một câu.** *Xuất xứ tài liệu* in một lần; *chưa ghi gì xuống đĩa* chỉ ở chân dính.

~~Còn mở, chưa quyết ở tầng thiết kế: ô *Mẫu phân tách Chương* đang hiện ở đường URL, trong khi tiêu chí hình dạng của AD-39 nói đầu vào đã một-link-một-Chương thì không tách. Winston xác nhận trước khi story chạm vào ô này.~~
🔵 **2026-11-02 (Winston):** AD-39 đã quyết, không cần AD mới. Đầu vào đã một-đơn-vị-một-Chương **không có ô mẫu phân tách**. Phía Rust đã đúng: `already_chaptered` làm `split_chapters_step` bỏ qua mẫu vô điều kiện, nên ô đang hiện ở đường URL là điều khiển chết — gõ mẫu vào, không gì đổi, không gì báo. Ô ẩn theo **hình dạng** đầu vào, không theo tên đường nhập: Ice chọn để Rust gửi một cờ bool trong `ChapterSplitPreviewWire` (nguồn sự thật là `already_chaptered`), thay vì webview so `lastSubmittedFrom === 'urls'`, vì danh sách đường nhập sẽ sai ở đường thứ tư.

### Lỗi bảng mã tự lộ ra bằng mắt, không bằng cảnh báo

Khi độ tin cậy dò thấp, một dải mở ra **ngay trên văn bản** với năm ứng viên, mỗi ứng viên kèm **bản dựng thật** của cùng một đoạn 6–8 ký tự đầu Chương:

```
UTF-8      GB18030     GBK        Big5       UTF-16
ç¬¬ä¸€ç«   第一章 雪   第一章 雪   姼銝€蝡    ⽦Ɫ畜
không ra   ✓ đang      cũng ra    không ra   không ra
chữ        chọn        chữ        chữ        chữ
```

**Người dịch Việt nhận ra `第一章` với `ç¬¬ä¸€ç«` trong một phần giây** — nhanh hơn và chắc chắn hơn mọi câu cảnh báo mô tả vấn đề. Đây là lý do mẫu chữ đặt ở cỡ `read` chứ không cỡ giao diện: phải đủ lớn để phân biệt được nét chữ Hán.

> **Vì sao không dùng hộp thoại cảnh báo.** FR126 cùng hạng lỗi *thất bại im lặng* với FR39 — một cảnh báo chỉ nói *"có thể sai"* thì người dùng vẫn không biết chọn gì. Đối chiếu năm bản dựng biến một phán đoán kỹ thuật thành một **câu hỏi thị giác** mà người dùng trả lời được ngay.

### Ranh giới cứng của FR122 phải đếm được

Dưới ô dán link, hai con số đứng cạnh nhau: **`N` link · sẽ tạo `N` Chương**, kèm một câu — *"Chỉ tải đúng N link này. Không tìm thêm link nào khác."*

Hai con số **bằng nhau là bằng chứng đọc được** rằng ứng dụng không tự đi tìm gì. Nếu về sau có ai thêm tính năng quét mục lục, hai số này lệch và màn hình tự tố cáo. Mạnh hơn một câu cam kết viết trong tài liệu hướng dẫn.

### Bộ lọc "cần xem" là thứ giữ cho màn hình dùng được ở quy mô thật

Dán 50 link mà bắt duyệt tay 50 màn xem trước thì tới lần thứ mười người dùng sẽ bấm xác nhận mù — và mục đích của cả màn hình này mất sạch. Đầu màn hình luôn hiện **hai con số**: *`N` Chương cần xem* và *`M` Chương sạch*, `⌥W` lọc về nhóm đầu.

### Luật làm sạch hiện thứ sắp bị xoá, trước khi xoá

Chỗ bị luật xoá hiện **gạch ngang tại chỗ trong văn bản** bằng nét `ornament`, kèm nhãn luật đã khớp. Danh sách luật ở tầng 3 cho bật/tắt từng luật và ghi **hai con số**: khớp bao nhiêu chỗ *trong Chương này* và bao nhiêu chỗ *trong cả lần nhập*.

Mỗi luật mang nhãn tầng — **Toàn cục** hoặc **Tác phẩm** — và **cả hai tầng cùng áp** (ngữ nghĩa hợp nhất, AD-18). Đây là loại làm sạch duy nhất có thể **xoá nhầm nội dung thật**, nên nó tuân đúng nguyên tắc *máy đề xuất, người duyệt* của FR55: không luật nào chạy mà người dùng không nhìn thấy nó vừa làm gì.

### Xuất xứ tài liệu tự điền, sửa tại chỗ

Bốn trường của FR128 — tác giả · báo/website · URL bài gốc · ngày đăng — gom **một khối ở đầu mỗi Chương** trong màn xem trước, tự điền từ trang. Trường không tìm thấy hiện chữ nghiêng *"không tìm thấy"* thay vì để trống, để người dùng biết hệ thống **đã tìm** chứ không phải quên.

Với Tác phẩm nhập từ file hay dán tay, cùng khối đó mở được từ danh sách Chương. Bốn trường ở **tầng Chương** chứ không tầng Tác phẩm — truyện web mỗi Chương một link riêng.

### Nhật ký domain (NFR19)

Hai chỗ: một dòng tóm tắt ở chân màn xem trước — *"Đã gọi `N` domain · xem"* — và bảng đầy đủ trong **Cài đặt › Quyền riêng tư**.

Hai tầng allowlist của AD-41 phân biệt bằng **nhãn chữ**, không bằng màu: `Tài liệu` cho host người dùng dán link, `Ảnh` cho host mà những trang đó tham chiếu tới. Mỗi hàng ghi **vì sao được phép** — đó là thứ biến lời hứa *"không telemetry"* thành thứ người dùng kiểm được.

## Màn Xuất — cột cấu hình, cột xem trước, chân dính

*(Mục bổ sung 2026-11-16. Ice: "quá nhiều chi tiết, và màn hình preview nằm ở cuối khá bất tiện". Mockup [`mockups/export-gon.html`](mockups/export-gon.html) đặt hiện trạng dựng lại và hai phương án cạnh nhau. Phạm vi, định dạng và hình dạng tệp vẫn theo [`mockups/export-share.html`](mockups/export-share.html) và [`mockups/export-images-attribution.html`](mockups/export-images-attribution.html); mục này chỉ thay bố cục và mật độ chữ.)*

Bố cục dọc cũ xếp bảy nhóm lựa chọn, mỗi lựa chọn kèm một đến ba câu mô tả, rồi mới tới bản xem trước và nút Xuất. Trên mockup ở khung 1280×860 (WebKit Playwright, chưa đo app thật): phải cuộn **469 px** mới thấy bản xem trước và **899 px** mới thấy nút Xuất, với 13 câu mô tả trên màn. Bố cục dưới đây: **0 px** cho cả hai, còn 1 câu mô tả. Phương án B (bản xem trước chiếm cả khung, các nhóm thành năm nút trên một dải) cũng ra 0 px; Ice chọn Phương án A vì anh đổi cả bốn nhóm gần như mỗi lần xuất: A tốn một cú bấm cho mỗi lần đổi, B tốn hai. B rộng hơn 344 px nhưng thấp hơn 50 px, và trang Word chỉ rộng 820 px nên phần rộng thêm phần lớn là lề.

Cùng khuôn với §Đường nhập — màn xem trước hợp nhất:

| Vùng | Chứa | Hành vi |
|---|---|---|
| **Cột cấu hình** (trái, 344 px) | Phạm vi (điều khiển đoạn ba lựa chọn, danh sách Chương cao tối đa 5 hàng) · Định dạng (bốn thẻ) · Nội dung (bốn hộp kiểm một dòng) · Ảnh (điều khiển đoạn hai lựa chọn) · Ghi nguồn (công tắc) | Dài hơn khung thì tự cuộn riêng; tổ hợp dài nhất trên mockup (Nhiều Chương + theo link gốc có ảnh thiếu link + bật ghi nguồn) tràn 44 px |
| **Cột xem trước** (phải) | Tiêu đề *Xem trước · Chương N* và tên tệp; trang kiểu Word hoặc khối chữ đơn cách theo định dạng | Dựng lại ngay khi đổi bất kỳ lựa chọn nào; cuộn riêng |
| **Chân dính** | Dòng tóm tắt · `Huỷ` · `Xuất N Chương ra {đuôi} ⌘↵` · sau khi xuất: *Đã lưu … vào {đường dẫn}* | Luôn hiện. 🔵 2026-11-16 (Ice): bỏ *Ghi vào …* và `Đổi thư mục…`; bấm Xuất mới mở hộp chọn thư mục, huỷ hộp thì không ghi gì |

**Bản xem trước thay cho câu mô tả.** Tuỳ chọn Nội dung, Ảnh và Ghi nguồn không còn câu mô tả bên dưới: bật Đánh số câu thì cột trái bản xem trước hiện `[n]`; bật Glossary thì phụ lục hiện ở đầu trang; bật ghi nguồn thì khối ghi nguồn hiện ở đầu trang; đánh dấu câu chưa xác nhận hiện đúng dòng sẽ ghi vào tệp. Cạnh mỗi tuỳ chọn chỉ còn số đếm của nó (*1 thuật ngữ*, *5 câu*). Ghi nguồn tắt thì ghi *mặc định tắt*; bật thì ghi *Người dịch: {tên} · Toàn cục*, chưa đặt tên thì ghi điều đó và chỗ đặt.

**Định dạng là bốn thẻ một dòng:** tên · đuôi · nhãn. Nhãn là *nhập lại được* cho bảng hai cột và *chỉ để đăng* cho ba định dạng kia, nên FR121 được nói rõ ngay lúc chọn. Chỉ thẻ đang chọn mở thêm một câu mô tả. Bật Đánh số câu hoặc Đánh dấu câu chưa xác nhận thì nhãn bảng hai cột đổi thành *không nhập lại được* (màu `error`), và câu mô tả của thẻ nói vì sao và cách gỡ.

**Lựa chọn không áp dụng thì làm mờ, không ẩn** (Ice 2026-11-16). Ô kiểm viền đứt, chữ mờ, giữ nguyên chỗ, và bên phải ghi lý do bằng vài chữ: *chỉ một khối, .txt* cho ngoặc cong, *chỉ bảng hai cột* cho đánh dấu câu chưa xác nhận. Ẩn làm danh sách co giãn khi đổi định dạng và làm tuỳ chọn biến mất mà không nói vì sao.

**Mọi cảnh báo gom vào dòng tóm tắt của chân dính:** *N Chương · M câu*, rồi theo sau tuỳ trường hợp *K câu chưa xác nhận* (định dạng để đăng thêm *, tệp không phân biệt*), *L câu chưa dịch*, *không nhập lại được*, *P ảnh thiếu link*. Dòng này thay ba biến thể cảnh báo câu chưa xác nhận, hai dòng đếm và câu *tệp này không nhập lại được* của bản cũ. Cảnh báo vẫn nằm trước lúc xuất như FR121 đòi, và nằm ngay cạnh nút.

**FR130 không gấp.** Chọn *Theo link gốc* thì danh sách ảnh thiếu link mở sẵn ngay dưới điều khiển đoạn, mỗi ảnh một dòng *{Chương}, ảnh thứ {n} ({alt})*. Không ảnh nào có link gốc thì lựa chọn *Theo link gốc* làm mờ theo luật trên, lý do *không ảnh nào có link gốc*.

**Không thêm token, không dùng `primary` cho trạng thái chọn.** Điều khiển đoạn là `ui-seg` sẵn có, hộp kiểm và nút chọn là `ui-check`; thẻ định dạng đang chọn dùng viền `on-surface` như mục đang chọn của `ui-seg`. Nhãn *nhập lại được* / *chỉ để đăng* là chữ `on-surface-variant` trên `surface-sunken`; chỉ *không nhập lại được* mang `error`, vì nhập ngược tệp đó sẽ lệch cột. Trang kiểu Word dùng họ token xem trước `.docx` đã có (Decision 2026-10-07 của epic Cầu nối Reviewer).

**Nhiều Chương:** bản xem trước dựng Chương đầu của phạm vi, tiêu đề ghi *(Chương đầu của phạm vi)*.

🔵 2026-11-16 (Ice): nhóm Ghi nguồn không có nhãn nhóm, công tắc *Ghi nguồn đầu mỗi Chương* tự nói đủ. Khung có viền (thẻ định dạng, danh sách Chương, điều khiển đoạn) đứng ở mép ngoài cột; ô kiểm và chữ hai bên của hàng lùi vào bằng mép trong của thẻ. Chữ bên phải mỗi hàng chung baseline với nhãn của hàng đó.

## Sao chép bản dịch — FR163

*(Mục bổ sung 2026-12-08, Ice chốt.)* Nội dung chép, phạm vi và luật ghi nguồn đã chốt ở FR163; mục này chỉ đặt chỗ cho nút và chữ của thông báo. Không thêm token, không thêm lớp phủ.

| Bề mặt | Chỗ | Nhãn | Hành vi |
|---|---|---|---|
| Chế độ đọc | Thanh công cụ, ngay sau `Xuất Chương…` | Sao chép Chương | `ui-btn--quiet` như nút bên cạnh; tắt khi chưa có Chương nào để đọc; `@mousedown` trao tiêu điểm (WebKit) |
| Workspace | Thanh trạng thái, ngay sau hai nút chuyển Chương ‹ › | Sao chép | Theo luật đặt chỗ của `ux-san-chuot`: lệnh cho Chương đang mở nằm ở thanh trạng thái |
| Màn Xuất | Chân dính, giữa `Huỷ` và nút Xuất chính | Sao chép N Chương | Nút phụ, không mang `primary`; chép đúng phạm vi và công tắc ghi nguồn đang chọn; màn không đóng sau khi chép |

- **Một lệnh, ba lối vào.** Chế độ đọc và Workspace gọi cùng một lệnh cho Chương đang mở; lệnh có trong bảng lệnh `Mod+K` và gán được phím (FR22), không có phím mặc định.
- **Workspace chép cả chữ đang gõ.** Bấm Sao chép khi con trỏ còn trong ô bản dịch thì nội dung chép có câu vừa gõ, không phải bản cũ trong kho.
- **Chương chưa có câu nào đã dịch: nút vẫn bấm được** để thông báo nói lý do. Làm mờ nút thì người dùng không biết vì sao.
- **Màn Xuất: bản xem trước vẫn theo định dạng đang chọn, bản chép luôn là chữ thuần.** Nút Sao chép mang `title` *Chép chữ thuần, không theo định dạng đang chọn*. Các tuỳ chọn Nội dung (đánh số câu, phụ lục, đánh dấu câu chưa xác nhận) không áp cho bản chép và không bị làm mờ vì nút này, vì chúng vẫn áp cho nút Xuất.

**Thông báo.** Ở Chế độ đọc và Workspace, thông báo hiện ở thanh trạng thái và tắt như các thông báo khác của thanh này; ở màn Xuất, nó hiện ở chỗ dòng *Đã lưu …* của chân dính. Câu vô nhân xưng (§Voice and Tone). Phần đuôi chỉ hiện các số khác 0, nối bằng ` · `.

| Ca | Chữ |
|---|---|
| Đã chép một Chương | *Đã chép Chương {n} vào clipboard* |
| Đã chép nhiều Chương (màn Xuất) | *Đã chép {k} Chương vào clipboard* |
| Đuôi | *{a} câu chưa xác nhận* · *{b} câu chưa dịch không được chép* · *{c} ảnh không có link* |
| Không có câu nào đã dịch | *Chương {n} chưa có câu nào đã dịch, không có gì để chép.* Ở màn Xuất: *Phạm vi chưa có câu nào đã dịch, không có gì để chép.* |
| Clipboard từ chối | *Không chép được — clipboard từ chối.* Dùng màu `error`, cùng câu với `ai.prompt_inspector.copy_failed`. |

Hai ca cuối không thay đổi gì trong clipboard, và không bao giờ đi kèm chữ *Đã chép*.

## Quy ước chữ Việt — FR159

Người dịch có những quy ước về chính chữ Việt (*đảm bảo → bảo đảm*, *thập kỷ → thập niên*) không neo vào câu nguồn, nên Glossary không bắt được; Proofreader bắt được nhưng tốn token và không tất định. Quy ước chạy cục bộ, tất định, 0 lời gọi AI, và không đường nào đổi bản dịch khi người dùng chưa nhận (R10). Mockup: [`mockups/quy-uoc-chu-viet.html`](mockups/quy-uoc-chu-viet.html).

*(Quyết định 2026-11-03, Ice, trừ chỗ ghi Sally đặt mặc định.)*

### Component Patterns

**Dấu quy ước — gạch chân chấm, không thêm màu.** Gạch chân `dotted` 2px màu `on-surface-variant`, `text-underline-offset: 4px` như dấu Proofreader, vẽ dưới đúng cụm cần tránh trong ô bản dịch và trên gợi ý ở panel AI Translation. Không thêm màu nào vào bảng: hai họ dấu trên cùng một câu phân biệt bằng **hình nét** (lượn sóng 1px là Proofreader, chấm 2px là quy ước), và dải bên dưới mang tên họ bằng chữ nên màu không phải kênh duy nhất (WCAG 1.4.1). Trong ô bản dịch, nền tô cụm bị loại như với Proofreader. Hai dấu chồng lên nhau thì dấu Proofreader thắng khi vẽ, dấu quy ước vẽ lại khi dấu Proofreader biến.
- Trên gợi ý ở panel AI Translation chỉ có dấu và lời chú khi rê chuột; không dải, không nút thay (R4). Gợi ý đang chảy chưa có dấu, dấu hiện khi gợi ý đã trọn.
- Glossary thắng (R12): chỗ khớp nằm trọn trong bản dịch của một mục Glossary đã chốt thì không có dấu. Thuật ngữ Glossary đã chốt vẫn đọc ở cột nguồn bằng màu chữ `primary`, nên ba họ chưa bao giờ cùng một kênh.

**Dải quy ước — loại dải mới `convention`.** Cùng vỏ với dải Proofreader: dải đẩy văn bản xuống, viền trên 1px `outline`, vạch trái 3px, nền `surface`, đầu mục cùng chiều cao; vạch trái mang `on-surface-variant` thay cho `error`, tên dải là *Quy ước chữ Việt*. Thứ tự trong luật "một dải một lúc": Glossary chốt, Proofreader, **quy ước**, gợi ý TM. Quy ước không chặn hệ thống nhưng đang chờ một quyết định về chính câu này, nên đứng sau Glossary chốt và Proofreader, trước gợi ý TM vốn chỉ gợi ý.
- Nội dung: dòng *Tránh: {cụm}* kèm nhãn tầng của luật (*Luật Toàn cục* hoặc *Luật Tác phẩm*) và vị trí *i / n*; dòng *Đề xuất: Đảm bảo → Bảo đảm* ghi cụm thay đã theo kiểu hoa của chỗ bị thay (R5).
- Nút: **Nhận thay** (hành động chính của dải) · **Bỏ qua** (không ghi nhớ; dấu vẫn ở đó, dải sang chỗ kế) · **Không phải lỗi** (ghi nhớ theo Tác phẩm, R8) · **Thay cả Chương (N chỗ)** · **Chỗ đánh dấu trước** / **kế** (đi qua cả dấu Proofreader) · liên kết **Quản lý quy ước** và **Ẩn**.
- Sau khi nhận: khay hoàn lại trong bộ nhớ cửa sổ, *Đã thay một chỗ ở câu này. Có thể hoàn lại.* với nút **Hoàn lại chỗ vừa thay**; trên câu đã xác nhận có thêm dòng nêu hệ quả: câu giữ xác nhận, bản trước tra lại ở Lịch sử phiên bản. Mất khay (đóng Tác phẩm) là ngoại lệ có tên của AD-67.
- Luật không có cụm thay thế (R1): dấu vẫn hiện; dải **không có** Nhận thay (nút khoá, viền đứt, để các nút không nhảy chỗ) và không có Thay cả Chương; có thêm **Mở luật** để sang Quản lý quy ước.
- **Dải không tự mở khi con trỏ đi ngang một câu có dấu.** Dải đẩy văn bản xuống, nên tự mở trên mọi câu có dấu sẽ làm cả cột bản dịch nhảy theo từng phím mũi tên. Dải mở khi người dùng bấm vào dấu, bấm F8 / Shift+F8, hoặc gọi lệnh từ bàn phím. *(Sally đặt mặc định, chờ Ice xem mockup.)*

**Quản lý quy ước — lớp phủ riêng.** Cùng khuôn với Quản lý Glossary: lớp phủ theo DESIGN.md §Lớp phủ — một bề rộng, một vùng cuộn (trước 2026-11-17 là 1099px), thanh phạm vi đoạn chọn **Toàn cục · Tác phẩm · Cả hai** kèm số luật, ô tìm, hai thẻ **Luật** và **Không phải lỗi**. Mở từ `Công cụ ▾` mục *Quản lý quy ước chữ Việt* (`Mod+Alt+A`) và từ liên kết trong dải. Cài đặt không có mục này.
- Hàng luật: *Cụm cần tránh → Cụm thay thế · Tầng · Trạng thái · thao tác*. Cụm thay trống ghi chữ nghiêng *không dùng*. Hàng tầng Tác phẩm có vạch trái 2px `confirmed`, như Glossary.
- **Tắt ở Tác phẩm này** nằm trên hàng Toàn cục; luật không bị xoá, hàng chuyển sang trạng thái chữ *Đã tắt ở Tác phẩm này* kèm nút **Bật lại ở Tác phẩm này**, và các Tác phẩm khác không đổi (R2).
- Luật Tác phẩm cùng cụm cần tránh che luật Toàn cục: hàng Toàn cục vẫn hiện, thụt vào, nhãn *Đang bị che*, màu `on-surface-variant`, cùng khuôn "Đang bị che" của Glossary.
- Thêm luật trong một hàng ở đầu bảng (cụm cần tránh, cụm thay thế, tầng lưu; mặc định tầng Tác phẩm khi có Tác phẩm mở). Xoá hai bước theo khuôn *Xác nhận xoá luật*; xoá luật Toàn cục nói rõ các Tác phẩm khác cũng mất luật này.
- **Xuất CSV/TSV** và **Nhập CSV/TSV** theo khuôn Glossary, hai cột *avoid, replacement*, cột hai trống là *không dùng* (R9). Nhập có bước xem trước với số luật mới, luật giống hệt (bỏ qua) và luật bất đồng; mặc định giữ luật đang có.
- Thẻ **Không phải lỗi**: các chỗ đã ghi nhớ của riêng Tác phẩm này, mỗi hàng là cụm cần tránh và ngữ cảnh *…trước [cụm] sau…*, nút **Bỏ ghi nhớ** (chỗ đó được đánh dấu lại ở lần quét kế, nên không cần hỏi lại) và **Xoá toàn bộ ghi nhớ** hai bước. Chưa mở Tác phẩm thì thẻ nói rõ cần mở một Tác phẩm.

**Màn xác nhận thay cả Chương.** Lớp phủ theo DESIGN.md §Lớp phủ — một bề rộng, một vùng cuộn (trước 2026-11-17 là 917px với danh sách cuộn riêng), phạm vi là **mọi luật đang dùng** trong Chương đang mở. Mở từ nút **Thay cả Chương (N chỗ)** của dải thì bộ lọc luật đứng sẵn ở luật đang xem; mở từ `Công cụ ▾` hoặc lệnh `command.convention.replace_chapter_open` thì đứng ở *Tất cả luật*. Mở màn là ghi bản dịch đang gõ xuống đĩa rồi quét lại bản đã lưu, nên số N trong nút và số trong màn có thể chênh nhau và màn luôn đúng.
- Đầu màn: tên Chương, *{N} chỗ trong {M} câu · đã chọn {K}* (tính trên mọi luật, không theo bộ lọc), hai nút **Chọn tất cả** và **Bỏ chọn tất cả**.
- **Bộ lọc luật** là một đoạn chọn dưới đầu màn: *Tất cả luật {n}* và mỗi luật có cụm thay một mục kèm số chỗ của nó. Bộ lọc chỉ đổi cái đang hiện; trạng thái chọn và bỏ chọn của từng chỗ giữ nguyên khi đổi bộ lọc, **Chọn tất cả** / **Bỏ chọn tất cả** chỉ tác động lên các chỗ đang hiện. Luật không có cụm thay thế không có mục (không có gì để thay). Hai luật khớp chồng nhau đã được bộ quét phân xử (luật dài hơn thắng, chỗ thua đếm vào *bị luật dài hơn che*), nên danh sách không bao giờ có hai cụm thay trên cùng một khoảng.
- Danh sách nhóm theo câu, **mọi chỗ chọn sẵn**. Mỗi nhóm có đầu mục *Câu {số}* và nhãn: câu nháp *Bản nháp — không hoàn tác được* (chữ `error`, đậm), câu đã xác nhận *Đã xác nhận — hoàn lại được ở Lịch sử phiên bản*. Mỗi chỗ là một hàng có ô chọn 14px trong vùng bấm 28×28px, câu đầy đủ với chỗ khớp ở dạng diff (chữ cũ nền `diff-del-bg`, chữ mới nền `diff-add-bg`, như Review Mode). Chỗ bỏ chọn hiện câu nguyên với dấu chấm quy ước, chữ `on-surface-variant`.
- Nút chính **Thay {K} chỗ đã chọn**, K đếm mọi chỗ đã chọn của mọi luật kể cả chỗ đang bị bộ lọc ẩn. Không có câu nháp trong số đã chọn: một lần bấm là ghi. Có K' câu nháp đã chọn (đếm trên mọi luật, kể cả câu đang bị bộ lọc ẩn): lần bấm đầu đổi nút thành **Xác nhận thay {K} chỗ** và hiện dòng *Bấm lại để thay — thao tác này không hoàn tác được trên K' câu nháp: câu 14.* (khuôn "bấm lại" sẵn có, không hộp thoại thứ hai). Đổi bất kỳ ô chọn nào thì nút về bước một, vì K' có thể đã đổi. K = 0 thì nút khoá.
- **Chân màn nêu bằng chữ số chỗ không hiện trong danh sách:** *{a} chỗ đã đánh dấu không phải lỗi · {b} chỗ nằm trong bản dịch Glossary đã chốt · {c} chỗ bị luật dài hơn che · {d} câu đã cắt hoặc đã về hưu nên không quét.* Cả bốn số luôn có mặt khi khác 0; cả bốn bằng 0 thì chân ghi *Không có chỗ nào bị lọc.* ("0 chỗ" không bao giờ im lặng che chỗ bị lọc.)
- Cả lượt, mọi luật cùng nhau, là **một giao dịch**: nếu một câu đã đổi từ lúc quét, không câu nào được ghi. Màn hiện khung `role="alert"` nêu câu nào đã đổi và nói rõ 0 câu bị ghi, cùng nút **Quét lại**; quét lại giữ các chỗ đã bỏ chọn khi chỗ đó còn nguyên ngữ cảnh.

### State Patterns

| Trạng thái | Dấu | Dải | Màn thay cả Chương |
|---|---|---|---|
| **Đang quét khi mở Chương** | chưa có dấu; không chữ báo, không vòng quay | chưa mở | thanh mảnh sau 250ms, *Đang quét {done}/{total} câu…* |
| **Chưa có luật nào** | không dấu | không mở | không mở được; Quản lý quy ước hiện *Chưa có luật nào ở tầng này…* kèm đường thêm và nhập |
| **0 chỗ khớp** | không dấu | F8 báo ở thanh trạng thái *Chương này không có chỗ nào được đánh dấu.* | *Không còn chỗ nào để thay trong Chương này.* kèm chân số chỗ bị lọc |
| **Mọi chỗ đã bị ẩn** (ghi nhớ, Glossary, bị che) | không dấu | như 0 chỗ khớp | chân màn nêu từng số; danh sách rỗng không được là câu trả lời duy nhất |
| **Lỗi quét** | dấu cũ giữ nguyên nếu đã có, không dấu mới | *Chưa quét được quy ước chữ Việt. Bản dịch không bị đổi.* ở thanh trạng thái, thử lại do người dùng bấm | khung lỗi trong màn, nút **Quét lại** |
| **Câu đang gõ (cũ sau khi gõ)** | dấu của câu đó biến ngay ở phím đầu tiên và hiện lại sau lượt lưu kế tiếp, khoảng 2 giây sau khi ngừng gõ; không dấu cũ, không vòng quay | dải của câu đó thu lại | mở màn thì lưu trước, quét sau |
| **Câu bị cắt / đã về hưu** | không dấu, không quét | — | đếm vào chân màn |
| **Gợi ý AI đang chảy** | không dấu | — | — |

Dấu vắng không phải lời khẳng định câu đạt quy ước: mọi con số (N trong nút, *đã quét* ở chân) chỉ tính bản đã lưu, và F8 khi câu đang gõ báo *Câu đang gõ chưa quét lại; dấu hiện sau lượt lưu kế tiếp.* ở thanh trạng thái.

### Interaction Primitives

**F8 / Shift+F8 đi tới chỗ đánh dấu kế / trước của cả hai họ dấu** (Proofreader và quy ước) theo thứ tự văn bản trong Chương. Chỗ đến là dải của họ tương ứng. Hết chỗ thì dừng, báo trên thanh trạng thái, không quay vòng (như chuyển Chương). Cần một cặp lệnh dùng chung cho hai họ; hai lệnh `ai.proofread.next` / `prev` giữ id và phím người dùng đã gán, nhưng F8 / Shift+F8 mặc định chuyển sang cặp mới. *(Winston chốt id.)*

| Việc | Phím | Chuột |
|---|---|---|
| Mở Quản lý quy ước | `Mod+Alt+A` | `Công cụ ▾` › *Quản lý quy ước chữ Việt*; liên kết trong dải |
| Mở dải ở chỗ đánh dấu | `F8` / `Shift+F8` | bấm vào dấu (một cú bấm không có vùng chọn, để không va Auto-Lookup) |
| Nhận thay · Bỏ qua · Không phải lỗi · Hoàn lại · Ẩn | không phím mặc định (người dùng tự gán); `Esc` ẩn dải | nút trong dải |
| Thay cả Chương | không phím mặc định | nút trong dải (lọc sẵn theo luật đang xem) · `Công cụ ▾` › *Thay cả Chương theo quy ước* (Tất cả luật) |
| Chọn tất cả · Bỏ chọn tất cả · Chọn một chỗ | nút / `Space` trên hàng | nút / ô chọn |
| Thay N chỗ đã chọn | Tab tới nút rồi `Enter` hoặc `Space` | nút |

- **Tab** đi từ ô bản dịch vào nút đầu của dải, theo thứ tự nút trong dải; Shift+Tab về ô. Trong lớp phủ Quản lý: thanh tầng · ô tìm · thẻ · hàng thêm luật · bảng · Xuất / Nhập · Đóng.
- **Trong màn thay cả Chương** tiêu điểm đầu vào là hàng đầu tiên của danh sách. Thứ tự Tab: bộ lọc luật (một điểm dừng, `←` `→` đổi mục) · **Chọn tất cả** · **Bỏ chọn tất cả** · danh sách (một điểm dừng, `↑` `↓` đi giữa các chỗ, `Space` chọn hoặc bỏ chọn, vì Chương có thể có hàng trăm chỗ) · nút chính · **Huỷ**. Không có `Enter` mặc định toàn lớp phủ.
- **Esc** trong màn thay cả Chương: lần đầu huỷ bước xác nhận đang chờ (nếu có), lần sau đóng màn mà không ghi gì. Esc trong Quản lý đóng lớp phủ, trừ khi một hàng đang chờ xác nhận xoá thì Esc huỷ bước đó trước.
- **Trả tiêu điểm** (UX-DR17): đóng Quản lý trả về nút đã mở; đóng màn thay cả Chương trả về nút **Thay cả Chương** nếu dải còn, nếu không thì về ô bản dịch của câu có con trỏ. Sau khi thay xong, thanh trạng thái ghi *Đã thay {N} chỗ trong {M} câu…* nêu cả hệ quả với câu đã xác nhận và câu nháp.
- Nút trong dải không cướp tiêu điểm khỏi ô khi bấm chuột (`@mousedown.prevent` như nút Ẩn của dải Proofreader), trừ khi mở lớp phủ.

### Accessibility

- Mọi hành động là lệnh đăng ký trong `CommandRegistry` (AD-34), đường chuột chỉ `dispatch` lệnh (NFR20); lệnh chưa có phím mặc định liệt kê được tự động. Phím `Mod+Alt+A` đo trên `src/commands/index.ts`: họ `Mod+Alt+<chữ>` hiện dùng 1 2 3 B C E F G H J K L M N O P Q R S T U V W X và các mũi tên, ngoặc vuông, Enter; **A chưa ai dùng**, nhớ là *Avoid*. `Mod` có mặt nên hợp âm đi qua luật nuốt `Alt` trần trong ô bản dịch (§Phím).
- Hai họ dấu khác nhau bằng hình nét, không chỉ màu; tên họ nằm bằng chữ trong dải (WCAG 1.4.1). Tương phản của nét chấm đã đo ở DESIGN §Dấu quy ước.
- Ô chọn 14px trong vùng bấm 28×28px (WCAG 2.5.8); nhãn câu nháp và câu đã xác nhận là **chữ**, không chỉ màu `error`.
- `role="dialog" aria-modal="true"`, bẫy Tab, `role="status"` cho dòng trạng thái, `role="alert"` cho lỗi và cho "chưa thay chỗ nào". Không hiệu ứng trên đường nóng: dấu hiện lại bằng 90ms mờ dần 0,4→1, `prefers-reduced-motion` tắt hẳn.
- Trình đọc màn hình đầy đủ vẫn ngoài phạm vi v1 (PRD §3.2); mỗi ô chọn mang `aria-label` nêu cụm cũ, cụm mới và số câu.

### KF-5 · Linh thay “đảm bảo” trong một Chương đã xác nhận

`FR159 → FR117 → FR101`

1. Linh mở Chương 47 đã xác nhận từ tuần trước. Sau chừng một phần giây, năm chỗ “đảm bảo” có dấu chấm trong ô bản dịch; Linh chưa bấm gì.
2. Linh bấm vào dấu đầu tiên. Dải *Quy ước chữ Việt* mọc dưới câu, ghi *Đảm bảo → Bảo đảm*. Linh bấm **Thay cả Chương (5 chỗ)**.
3. Màn xác nhận mở với bộ lọc đứng ở luật “đảm bảo”, năm chỗ đều đã chọn. Câu 22 ghi “nhằm bảo đảm bảo vệ”; chỗ khớp là “đảm bảo” giữa hai chữ “bảo”. Linh dùng `↓` tới câu đó, `Space` bỏ chọn. Nút đổi thành **Thay 4 chỗ đã chọn**.
4. Câu 14 là bản nháp Linh chưa ký. Linh bấm nút chính: nút đổi thành **Xác nhận thay 4 chỗ**, dòng dưới nói thao tác không hoàn tác được trên 1 câu nháp, câu 14. Chân màn nói thêm 3 chỗ đã đánh dấu không phải lỗi và 2 chỗ bị luật dài hơn che; Linh không cần mở thêm gì để tin danh sách đủ.
5. Linh bấm lại. Thanh trạng thái ghi 4 chỗ trong 4 câu đã thay; 3 câu đã xác nhận giữ xác nhận và bản trước tra lại được ở Lịch sử phiên bản, câu 14 không hoàn tác được. Câu 22 vẫn mang dấu chấm.
6. Linh bấm **Không phải lỗi** ở câu 22 từ dải. Chỗ đó không bị đánh dấu lại trong Tác phẩm này, kể cả sau khi đóng và mở lại.

**Vì sao bước 4 là nhịp then chốt:** đây là chỗ thao tác hàng loạt chạm vào thứ không lấy lại được. Màn không hỏi hai lần cho mọi thứ; nó chỉ hỏi lại khi có câu nháp đã chọn, và nêu đúng câu nào.

### Khoá i18n mới

Khoá phẳng, chấm, `snake_case`; lệnh dùng `command.convention.*`, lỗi dùng `err.convention.*`, biến thể aria hậu tố `_aria_label`.

| Khoá | Chữ |
|---|---|
| `command.convention.manage_open` | Quản lý quy ước chữ Việt |
| `command.convention.accept` | Nhận thay quy ước |
| `command.convention.skip` | Bỏ qua chỗ quy ước |
| `command.convention.ignore` | Đánh dấu không phải lỗi (quy ước) |
| `command.convention.revert` | Hoàn lại chỗ quy ước vừa thay |
| `command.convention.hide` | Ẩn dải quy ước |
| `command.convention.replace_chapter_open` | Thay cả Chương theo quy ước |
| `command.convention.replace_chapter_select_all` | Chọn mọi chỗ cần thay |
| `command.convention.replace_chapter_select_none` | Bỏ chọn mọi chỗ cần thay |
| `command.convention.replace_chapter_confirm` | Thay các chỗ đã chọn |
| `command.convention.replace_chapter_rescan` | Quét lại để thay cả Chương |
| `command.marks.next` | Chỗ đánh dấu kế |
| `command.marks.prev` | Chỗ đánh dấu trước |
| `convention.mark.title_with_replacement` | Quy ước: tránh “{avoid_phrase}”, đề xuất “{replacement_phrase}” |
| `convention.mark.title_no_replacement` | Quy ước: tránh “{avoid_phrase}” |
| `convention.strip.title` | Quy ước chữ Việt |
| `convention.strip.title_position` | Quy ước chữ Việt — chỗ {spot_index} trên {spot_count} |
| `convention.strip.hint` | {chord} kế tiếp · {chord} trước · Esc ẩn |
| `convention.strip.avoid` | Tránh: {avoid_phrase} |
| `convention.strip.position` | {spot_index} / {spot_count} |
| `convention.strip.tier_global` | Luật Toàn cục |
| `convention.strip.tier_work` | Luật Tác phẩm |
| `convention.strip.suggestion` | Đề xuất: {from_phrase} → {to_phrase} |
| `convention.strip.no_replacement` | Luật này chưa có cụm thay thế nên không có thao tác thay. Sửa tay trong ô, hoặc thêm cụm thay ở Quản lý quy ước. |
| `convention.strip.accept` | Nhận thay |
| `convention.strip.skip` | Bỏ qua |
| `convention.strip.ignore` | Không phải lỗi |
| `convention.strip.replace_chapter` | Thay cả Chương ({spot_count} chỗ) |
| `convention.strip.prev` | Chỗ đánh dấu trước |
| `convention.strip.next` | Chỗ đánh dấu kế |
| `convention.strip.hide` | Ẩn |
| `convention.strip.manage_link` | Quản lý quy ước |
| `convention.strip.open_rule` | Mở luật |
| `convention.strip.revert_note` | Đã thay một chỗ ở câu này. Có thể hoàn lại. |
| `convention.strip.revert` | Hoàn lại chỗ vừa thay |
| `convention.strip.confirmed_note` | Câu đã xác nhận vẫn giữ xác nhận. Bản trước tra lại được ở Lịch sử phiên bản. |
| `convention.status.accepted` | Đã thay “{from_phrase}” bằng “{to_phrase}”. |
| `convention.status.ignored` | Đã ghi nhớ: chỗ này không bị đánh dấu lại trong Tác phẩm này. Bỏ ghi nhớ ở Quản lý quy ước, thẻ Không phải lỗi. |
| `convention.status.no_marks` | Chương này không có chỗ nào được đánh dấu. |
| `convention.status.no_next` | Không còn chỗ đánh dấu nào phía sau trong Chương này. |
| `convention.status.no_prev` | Không còn chỗ đánh dấu nào phía trước trong Chương này. |
| `convention.status.sentence_pending` | Câu đang gõ chưa quét lại; dấu hiện sau lượt lưu kế tiếp. |
| `convention.status.replaced` | Đã thay {replaced_count} chỗ trong {sentence_count} câu. {confirmed_count} câu đã xác nhận giữ xác nhận, bản trước tra lại được ở Lịch sử phiên bản; {draft_count} câu nháp không hoàn tác được. |
| `convention.manage.title` | Quy ước chữ Việt |
| `convention.manage.title_work` | Quy ước chữ Việt · {work_title} |
| `convention.manage.close` | Đóng |
| `convention.manage.tier_label` | Tầng đang xem |
| `convention.manage.tier_global` | Toàn cục {rule_count} |
| `convention.manage.tier_work` | Tác phẩm {rule_count} |
| `convention.manage.tier_both` | Cả hai |
| `convention.manage.tab_rules` | Luật |
| `convention.manage.tab_ignored` | Không phải lỗi {ignored_count} |
| `convention.manage.search_placeholder` | Tìm cụm cần tránh hoặc cụm thay thế… |
| `convention.manage.counts` | {rule_count} luật · {disabled_count} đang tắt ở Tác phẩm này · {shadowed_count} đang bị che |
| `convention.manage.col_avoid` | Cụm cần tránh |
| `convention.manage.col_replacement` | Cụm thay thế |
| `convention.manage.col_tier` | Tầng |
| `convention.manage.col_state` | Trạng thái |
| `convention.manage.col_actions` | Thao tác |
| `convention.manage.replacement_none` | không dùng |
| `convention.manage.state_on` | Đang dùng |
| `convention.manage.state_off_work` | Đã tắt ở Tác phẩm này |
| `convention.manage.shadowed` | Đang bị che |
| `convention.manage.shadowed_hint` | Hàng thụt vào là luật Toàn cục bị che, không phải luật trùng. Khi một cụm cần tránh có ở cả hai tầng thì luật tầng Tác phẩm thắng; luật Toàn cục vẫn nguyên ở các Tác phẩm khác. |
| `convention.manage.disable_in_work` | Tắt ở Tác phẩm này |
| `convention.manage.enable_in_work` | Bật lại ở Tác phẩm này |
| `convention.manage.add` | Thêm luật |
| `convention.manage.add_avoid` | Cụm cần tránh |
| `convention.manage.add_replacement` | Cụm thay thế (trống là không dùng) |
| `convention.manage.add_tier` | Lưu vào tầng |
| `convention.manage.edit` | Sửa |
| `convention.manage.delete` | Xoá |
| `convention.manage.delete_confirm` | Xác nhận xoá luật |
| `convention.manage.delete_hint_work` | Bấm “Xác nhận xoá luật” một lần nữa để xoá — thao tác này không hoàn tác được. |
| `convention.manage.delete_hint_global` | Bấm “Xác nhận xoá luật” một lần nữa để xoá — thao tác này không hoàn tác được, và các Tác phẩm khác cũng mất luật này. |
| `convention.manage.export` | Xuất CSV/TSV |
| `convention.manage.import` | Nhập CSV/TSV |
| `convention.manage.exchange_tier_label` | Tầng xuất/nhập |
| `convention.manage.import_summary` | {new_count} luật mới · {same_count} luật giống hệt (bỏ qua) · {conflict_count} luật bất đồng |
| `convention.manage.import_keep_mine` | Giữ của tôi |
| `convention.manage.import_take_file` | Lấy của file |
| `convention.manage.import_apply` | Nhập {new_count} luật mới · giữ {kept_count} luật đang có |
| `convention.manage.import_cancel` | Huỷ |
| `convention.manage.loading` | Đang đọc danh sách… |
| `convention.manage.empty_rules` | Chưa có luật nào ở tầng này. Thêm luật, hoặc nhập từ tệp CSV/TSV hai cột. |
| `convention.manage.no_match` | Không luật nào khớp “{query}”. |
| `convention.manage.work_locked` | Chưa mở Tác phẩm nào — chỉ sửa được tầng Toàn cục. |
| `convention.manage.ignored_empty` | Chưa có chỗ nào được ghi nhớ là không phải lỗi trong Tác phẩm này. |
| `convention.manage.ignored_needs_work` | Mở một Tác phẩm để xem các chỗ đã ghi nhớ. |
| `convention.manage.ignored_context` | …{context_before}[{phrase}]{context_after}… |
| `convention.manage.ignored_forget` | Bỏ ghi nhớ |
| `convention.manage.ignored_forget_done` | Đã bỏ ghi nhớ {forgotten_count} chỗ. Lần quét kế sẽ đánh dấu lại những chỗ đó. |
| `convention.manage.ignored_clear` | Xoá toàn bộ ghi nhớ |
| `convention.manage.ignored_clear_confirm` | Xác nhận xoá {ignored_count} chỗ đã ghi nhớ |
| `convention.manage.ignored_clear_hint` | Bấm lại để xoá toàn bộ {ignored_count} chỗ đã ghi nhớ của Tác phẩm này — thao tác này không hoàn tác được. |
| `convention.manage.ignored_clear_done` | Đã xoá {ignored_count} chỗ đã ghi nhớ. Lần quét kế sẽ đánh dấu lại những chỗ đó. |
| `convention.replace.title` | Thay theo quy ước trong {chapter_title} |
| `convention.replace.summary` | {match_count} chỗ trong {sentence_count} câu · đã chọn {selected_count} |
| `convention.replace.select_all` | Chọn tất cả |
| `convention.replace.select_none` | Bỏ chọn tất cả |
| `convention.replace.list_aria_label` | Các chỗ cần thay, nhóm theo câu |
| `convention.replace.sentence` | Câu {segment_number} |
| `convention.replace.draft_label` | Bản nháp — không hoàn tác được |
| `convention.replace.confirmed_label` | Đã xác nhận — hoàn lại được ở Lịch sử phiên bản |
| `convention.replace.match_aria_label` | Thay “{avoid_phrase}” bằng “{replacement_phrase}” trong câu {segment_number} |
| `convention.replace.apply` | Thay {selected_count} chỗ đã chọn |
| `convention.replace.apply_none` | Chưa chọn chỗ nào |
| `convention.replace.apply_again` | Xác nhận thay {selected_count} chỗ |
| `convention.replace.apply_again_hint` | Bấm lại để thay — thao tác này không hoàn tác được trên {draft_count} câu nháp: {segment_list}. Câu đã xác nhận hoàn lại được ở Lịch sử phiên bản. |
| `convention.replace.cancel` | Huỷ |
| `convention.replace.scanning` | Đang quét {done_count}/{total_count} câu… |
| `convention.replace.empty` | Không còn chỗ nào để thay trong Chương này. |
| `convention.replace.empty_rule` | Luật “{avoid_phrase}” không còn chỗ nào để thay trong Chương này. |
| `convention.replace.filter_label` | Lọc theo luật |
| `convention.replace.filter_all` | Tất cả luật {match_count} |
| `convention.replace.filter_rule` | {avoid_phrase} {match_count} |
| `convention.replace.hidden_title` | Không có trong danh sách: |
| `convention.replace.hidden_ignored` | {ignored_count} chỗ đã đánh dấu không phải lỗi |
| `convention.replace.hidden_glossary` | {glossary_count} chỗ nằm trong bản dịch Glossary đã chốt |
| `convention.replace.hidden_overlapped` | {overlapped_count} chỗ bị luật dài hơn che |
| `convention.replace.hidden_not_scanned` | {not_scanned_count} câu đã cắt hoặc đã về hưu nên không quét |
| `convention.replace.hidden_none` | Không có chỗ nào bị lọc. |
| `convention.replace.rescan` | Quét lại |
| `convention.replace.rescan_kept` | Đã quét lại, giữ {kept_count} chỗ đã bỏ chọn. |
| `err.convention.scan_failed` | Chưa quét được quy ước chữ Việt. Bản dịch không bị đổi. |
| `err.convention.flush_failed` | Chưa lưu được bản dịch nên chưa quét hay thay. Bản dịch vẫn còn trên màn hình. |
| `err.convention.text_changed` | Câu số {segment_number} đã đổi so với lúc quét nên chưa thay chỗ nào. Quét lại để có danh sách theo bản hiện tại. |
| `err.convention.chapter_changed` | Chưa thay chỗ nào: {changed_count} câu đã đổi từ lúc quét ({segment_list}). Cả lượt được giữ nguyên, 0 câu bị ghi. |
| `err.convention.rule_changed` | Luật “{avoid_phrase}” đã đổi hoặc đã bị xoá từ lúc quét nên chưa thay chỗ nào. Quét lại để có danh sách theo luật hiện tại. |
| `err.convention.empty_result` | Câu số {segment_number} sẽ rỗng sau khi thay nên chưa thay chỗ nào. |
| `err.convention.rule_duplicate` | Đã có luật cho “{avoid_phrase}” ở tầng này. Sửa luật đó thay vì thêm mới. |
| `err.convention.avoid_empty` | Cụm cần tránh không được để trống. |
| `err.convention.no_work` | Chưa mở Tác phẩm nào, nên chưa dùng được tầng Tác phẩm. Chọn tầng Toàn cục, hoặc mở một Tác phẩm trước. |
| `err.convention.import_failed` | Chưa nhập được tệp: {reason}. Danh sách luật không bị đổi. |

## Dịch nhanh

*(Mục bổ sung 2026-11-01 cho FR153–FR158, AD-64. Ice chọn: câu dịch nằm dưới chữ gốc, công tắc tự dịch chỉ ở Cài đặt, cấu hình nằm trong `AI và mô hình`.)*

Dịch nhanh giúp đọc để quyết định, không tạo ra bản dịch. Mọi bề mặt phải nói rõ điều đó, và chữ gốc luôn còn trên màn hình.

Hình mẫu: [`mockups/dich-nhanh.html`](mockups/dich-nhanh.html). Khi lệch nhau, mục này thắng mockup.

### Một khuôn cho mọi câu dịch

Câu dịch đứng ngay dưới chữ gốc, không mở lớp phủ, không cần di chuột. Dưới câu dịch là một dòng nguồn. Bề mặt không hiện chỗ trống khi chưa có câu dịch.

| Trạng thái | Hiện gì |
|---|---|
| Đang tra Tác phẩm và bộ đệm, hoặc tự dịch đang chờ con trỏ dừng | Không hiện gì, để hàng không nhảy |
| Có bản dịch trong Tác phẩm (chỉ Bảng chờ Glossary) | Bản dịch · `Bản dịch trong Chương` |
| Có trong bộ đệm | Câu dịch · `AI dịch để tham khảo, chưa vào văn bản` · `<mô hình> · Dịch lại`. Tầng khối bỏ câu đầu vì đầu tầng đã nói |
| Chưa có, tự dịch tắt | Nút `Dịch thử` |
| Đang dịch | Chữ chảy dần · `Đang dịch…` · nút `Huỷ` |
| Xong lượt vừa chạy | Thêm số token và chi phí ước tính (FR76) cạnh dòng nguồn |
| Lỗi hoặc thiếu kết quả | Câu lỗi · nút `Dịch thử`. Tự dịch bỏ qua chỗ này trong phiên (FR75) |
| Chưa cấu hình | `Chưa cấu hình AI nên chưa dịch thử được.` · nút tắt · `Mở Cài đặt AI` |
| Câu có thể bị cắt | Phần đã nhận · `Câu dịch có thể bị cắt, chưa lưu.` · `Dịch lại` |
| Lô chỉ xong một phần | Khối đã đóng hiện bình thường; khối thiếu ghi `Thiếu kết quả ở khối này.` kèm `Dịch thử` |
| Đang bận | `Đang dịch ở màn khác.` · nút tắt, tự bật lại khi lượt kia xong |
| Lô dịch thật đang chạy, tự dịch bật | `Lô dịch đang chạy nên tự dịch tạm dừng.` · nút `Dịch thử` vẫn bấm được |
| Kho dịch nhanh không mở được | `Không mở được kho dịch nhanh.` · nút tắt |

`Dịch lại` thay bản cũ và tốn một lượt gọi, nên nó là nút chìm ở dòng nguồn, không phải nút chính. Dịch nhanh không có nút đưa sang Editor.

Trạng thái `auto_off` từ Rust về hàng `Chưa có`. Dọn huỷ lượt đang chạy thì bề mặt cũng về hàng đó. Dấu "đã lỗi, tự dịch bỏ qua" sống tới khi đóng màn. Chữ chảy dần không có vùng đọc tự động; dòng nguồn mang `role="status"`.

**Phím.** Nút `Huỷ` nhận tiêu điểm khi `Dịch thử` đổi thành nó, và trả tiêu điểm về nút mới khi xong, không rơi xuống `body`. Đang có lượt chạy thì `Esc` đầu tiên huỷ lượt, `Esc` sau mới đóng lớp phủ.

### Bảng chờ Glossary

Câu dịch nằm trong khối `Ngữ cảnh` của hàng đang mở, như bản đã có. Tự dịch bật thì `Dịch thử` không xuất hiện: dừng ở hàng là câu dịch tới, lướt qua nhanh thì không tốn lượt nào.

### Tầng khối ở màn xem trước nhập URL

- Mỗi khối đoạn văn hoặc chú thích ảnh mang câu dịch dưới chữ gốc. Khối ảnh không dịch.
- Khối đã loại vẫn dịch khi đang thấy, vì người dùng có thể đổi ý. Độ lùi của khối giữ nguyên.
- Đầu tầng có một dòng: `Câu dịch chỉ để tham khảo, không vào văn bản.` Tự dịch tắt thì cạnh đó có nút `Dịch các khối đang thấy`. Đang chạy thì là `Đang dịch N khối` và `Huỷ`.
- Khối đang có con trỏ đứng yên trên màn hình: chiều cao mọc ở bất kỳ khối nào phía trên nó được bù bằng vị trí cuộn, nên nút `Giữ`, `Loại` dưới chuột không bị dời.
- `J` `K` và `Space` giữ nguyên hành vi. Mọi nút dịch ở tầng này không giữ tiêu điểm khi bấm chuột, như các nút của khối, để `Space` không bấm lại một lượt tốn tiền. Câu dịch không nhận tiêu điểm riêng.

### Cài đặt › AI và mô hình

Khối `Dịch nhanh` nằm dưới cấu hình chính, ngăn bằng một nét, có dòng phụ `Dùng chung mọi Tác phẩm`. Khối này chỉ ở tầng Toàn cục: đang xem tầng Tác phẩm thì nó hiện giá trị toàn cục ở dạng khoá, kèm `Sửa ở tầng Toàn cục.`, vì thanh tầng của mục đang hứa thay đổi không chạm tới Tác phẩm khác. `Thử kết nối` của khối này có trạng thái riêng.

Các ô giống cấu hình chính: nhà cung cấp, endpoint, mô hình, khoá API, `Thử kết nối`. Dưới cùng là công tắc `Tự dịch`, mặc định tắt.

| Tình huống | Dòng dưới cùng |
|---|---|
| Để trống endpoint và mô hình | `Để trống thì bấm tay dùng cấu hình chính ở tầng Toàn cục. Tự dịch cần cấu hình riêng.` Công tắc tắt |
| Khai một trong hai | `Cần cả endpoint và mô hình.` Công tắc tắt |
| Đủ | `Tự dịch chữ đang hiện ở Bảng chờ Glossary và màn xem trước nhập URL.` |

Đang bật mà xoá cấu hình thì công tắc tự về tắt, không giữ một trạng thái bật không chạy được.

### Cài đặt › Dữ liệu

Hàng `Dịch nhanh` mang một dòng số liệu: `12.480 câu · 8,4 MB`, và dưới đó mỗi mô hình một dòng số câu. Kho rỗng thì `Chưa có câu nào.` và hai nút tắt. Kho lỗi thì hiện `tError` và hai nút tắt.

- `Dọn câu đã dịch hơn [30] ngày`: ô số `ui-field--short`, số nguyên từ 1, mặc định 30, nhớ giá trị đã nhập. Bên cạnh là `Sẽ xoá 1.204 câu.`, đếm lại khi đổi số. Số không hợp lệ thì ô báo lỗi và nút `Dọn` tắt.
- `Dọn tất cả`: nút Nguy hiểm. Bấm lần đầu thì nút đổi thành `Xoá 12.480 câu?` cạnh `Thôi`, không mở hộp thoại, vì đây là thao tác không hoàn tác được.
- Dọn xong, dòng số liệu cập nhật ngay. Câu trạng thái nêu hệ quả: `Đã xoá 1.204 câu, lấy lại 2,1 MB. Lần sau dịch lại sẽ gọi AI.` Xoá được hàng mà không thu nhỏ được tệp thì: `Đã xoá 1.204 câu nhưng chưa thu nhỏ được tệp.` kèm `tError`.
- Đang dọn thì hai nút tắt, kèm `Đang dọn…`. Dọn huỷ lượt đang chạy ở mọi bề mặt.

### Ngoài giao diện này

Không có phím tắt cho `Dịch thử` và `Tự dịch`. Ai muốn thì tự gán, vì lệnh đã đăng ký (AD-34). Hai nút dịch và huỷ vào bằng chuột theo NFR20, và bằng `Tab` theo NFR17.

## Chế độ đọc — đặc tả typography

PRD bàn giao mục này có chủ ý. Bound đã chốt:

| Mức | Chiều rộng | Cỡ chữ | Giãn dòng |
|---|---|---|---|
| Thoáng | 62ch | 19px | 1.95 |
| **Cân (mặc định)** | **68ch** | **17,5px** | **1.8** |
| Đặc | 76ch | 16px | 1.66 |

**Giãn dòng 1.66 là sàn cứng** — dấu tiếng Việt chồng cả trên lẫn dưới, dưới mức đó `ườ` chạm `ộ`. Lý do đầy đủ ở `DESIGN.md`.

Điều khiển hai tầng: **ba preset trên thanh công cụ**, thanh trượt cỡ chữ và giãn dòng chi tiết **sau một lần bấm**. Người dịch chỉnh một lần rồi dùng mãi — nhưng FR11 bắt buộc chỉnh được nên không được giấu hẳn. 🔵 2026-10-29 (Ice): giãn dòng hiển thị nhảy theo bậc 7px (bội 7 nhỏ nhất ≥ cỡ chữ × tỉ số đã lưu, `DESIGN.md` §Lưới 7px); giá trị lưu không đổi. 🔵 2026-11-02 (Ice): bỏ nút Tinh chỉnh và khối thanh trượt; thanh công cụ có sáu nút icon, cỡ chữ `A⁻ A A⁺` mỗi bước 1px, giãn dòng mỗi bước 7px, nút giữa về mặc định; thanh trượt chi tiết còn ở Cài đặt.

Mặc định **chỉ hiển thị bản dịch tiếng Việt**; công tắc song ngữ đặt nguyên văn **ở lề trái**, cỡ nhỏ, màu `on-surface-variant` — **không chen giữa dòng đọc**, vì một khối chữ Hán trên mỗi đoạn làm gãy nhịp đọc tiếng Việt. Hình nhúng hiển thị **đúng vị trí trong văn bản** (FR43). **Chú thích hiện dưới ảnh là `caption` đã dịch (FR129) — không phải alt-text.** Alt-text (FR44) cũng được dịch nhưng **không hiện trên trang**: nó là thứ trình đọc màn hình đọc lên, không phải thứ mắt nhìn. Ảnh không có caption thì **không chừa chỗ trống** dưới ảnh. Cuối trang là chuyển Chương liền mạch — đọc nhiều Chương không phải quay về Library.

> **Sửa 2026-08-03.** Câu cũ viết *"chú thích là alt-text đã dịch"* — gộp hai thứ làm một. Vô hại khi mọi ảnh đến từ `.docx` của người dùng; **sai ngay khi nhập bài báo từ web**, nơi caption ghi bối cảnh và nguồn ảnh còn alt-text mô tả cái đang có trong ảnh. AD-42 chốt cả hai là `Segment` mang trường **vai**, và `ASSET` mang **neo vị trí riêng** — vì ảnh web thường không có `alt` nào để giữ chỗ.

Chiều rộng đo bằng `ch` chứ không bằng `px`, nên số ký tự mỗi dòng giữ nguyên khi đổi cỡ chữ.

🔵 2026-10-29 (Ice): **tra cứu bằng popup ở Chế độ đọc.** Khi song ngữ bật, double-click một từ trong nguyên văn chữ Hán ở lề thì tra từ đó; kết quả hiện trong một popup bám ngay cạnh từ, lật lên trên khi bên dưới thiếu chỗ. Popup có từ được tra, âm đọc, nghĩa theo từng từ điển, tra từng chữ khi không thấy cả từ, nút ghim, và dòng mở Concordance (chuyển sang Workspace, tab Concordance của từ đó). Không có dải tab, menu chọn nguồn hay lịch sử. Lượt tra đi chung đường với Workspace (`lookup.lookup_selection`), nên vẫn vào Lịch sử và Đã ghim của Panel Lookup. Kéo chuột bôi đen nguyên văn không tra (Auto-Lookup tắt ở đây); double-click bản dịch tiếng Việt cũng không tra, vì từ điển chỉ có đầu mục chữ Hán và tiếng Anh. Popup đóng bằng `Esc`, bấm ra ngoài, tắt song ngữ (`B`) hoặc rời Chế độ đọc. Chế độ đọc vẫn không có Panel Lookup (FR11).

## Key Flows

### KF-1 · Ice nhập một bộ truyện 2000 chương

Luồng PRD đánh dấu **nhiều chỗ dễ hỏng nhất**. `FR13 → FR14 → FR52 → FR53`

1. Ice có một file `.txt` 40MB tải từ diễn đàn, toàn bộ 2000 chương trong một file. Từ Library, chọn **Nhập tài liệu**.
2. Chọn file. Hệ thống nhận ra đây là file lớn và mời **tách thành nhiều Chương** thay vì tạo một Chương khổng lồ.
3. Ice nhập mẫu phân tách — mẫu tiêu đề hoặc biểu thức chính quy. Màn hình **xem trước** hiện ngay: đã nhận ra bao nhiêu Chương, ba Chương đầu và ba Chương cuối trông thế nào, và **những chỗ mẫu không khớp**.
4. **Nhịp then chốt:** Ice thấy mẫu bắt nhầm 14 chỗ — có dòng "Chương trình luyện khí" bị nhận là tiêu đề chương. Ice sửa mẫu, xem trước cập nhật, xác nhận. *Không có bước nào ghi xuống đĩa trước khi Ice xác nhận màn hình này.*
5. Nhập chạy. 2000 Chương vào Library ở trạng thái **Chưa bắt đầu** — không phải *Tạm ngưng*, vì *Tạm ngưng* nghĩa là đã làm dở rồi bỏ (FR5).
6. Quét ứng viên Glossary chạy nền, kết quả vào **bảng chờ**. Ice mở bảng chờ: 340 ứng viên xếp theo tần suất, mỗi dòng có số lần xuất hiện và ví dụ ngữ cảnh.
7. Ice duyệt bằng một phím mỗi mục — nhận, bỏ, nhận, bỏ. Không gõ chữ nào. Sau mười phút, 90 tên riêng đã vào Glossary Tác phẩm với xuất xứ *"đề xuất khi nhập tài liệu"*.

**Chỗ dễ hỏng nhất:** bước 4. Nếu xem trước không hiện chỗ không khớp, Ice phát hiện ra 14 chương sai sau khi đã dịch 200 chương.

### KF-2 · Một vòng dịch trọn một Chương

`FR12 → FR21 → FR58 → FR70 → FR24 → FR5`

1. Từ Library, Ice mở Chương 47. Vào Workspace, **đúng câu đang dở lần trước**, cuộn đúng chỗ.
2. Câu đầu đã có sẵn bản dịch với vạch lề nâu vàng — TM khớp 100% từ một Chương trước. Ice đọc, thấy đúng, bấm xác nhận. Vạch chuyển xanh ô liu.
3. Câu tiếp có chữ `走廊` Ice không chắc. Ice bôi đen. Panel Lookup hiện ngay — **ba nguồn xếp chồng; CVDICT và Thiều Chửu ghi khác nhau**. Ice đọc cả hai, chọn "hành lang".
4. Ice bấm gọi AI. Kết quả chảy dần ở panel Đề xuất, kèm dòng "Đã chèn 2 thuật ngữ Glossary và 3 câu TM tương tự". Ice mở **Xem prompt** để kiểm — đúng là tên nhân vật đã chốt được đưa vào.
5. **Nhịp then chốt:** bản dịch AI dùng đúng thuật ngữ nhưng ngắt câu theo kiểu Trung. Ice bấm `⌘⇧↵` đưa sang Bản dịch rồi **viết lại thành một câu Việt gộp hai câu Trung** — gõ tự do, xoá luôn ranh giới. Hệ thống gộp ngầm, báo một dòng ở lề: *"Đã gộp hai câu. Câu mới chưa xác nhận — lịch sử của hai câu cũ vẫn tra lại được."*
6. Ice xác nhận. Cặp TM mới được ghi ngay tại chuyển tiếp đó (AD-31).
7. Hết Chương, trạng thái Chương tự chuyển **Đã xong**; tiến độ Tác phẩm ở Library cập nhật theo.

**Nhịp then chốt là bước 5** vì đó là chỗ toàn bộ sản phẩm được quyết: người dịch tự do như đang viết, mà sổ sách segment vẫn sạch.

### KF-3 · Nhận bản review về và hấp thụ bài học

`FR90 → FR91 → FR92 → FR54`

1. Reviewer trả về `chuong-40-50.docx` đã sửa. Reviewer **không cài AuraTranslate** — file là cầu nối duy nhất.
2. Ice nhập file vào đúng Tác phẩm. Hệ thống khớp cấu trúc đoạn với dữ liệu sẵn có.
3. **7 đoạn không khớp được** — reviewer đã gộp vài đoạn. Chúng hiện ra thành danh sách để Ice nối tay. *Máy khớp, người sửa* — không có khớp im lặng.
4. Workspace chuyển sang **Review Mode**: hai cửa sổ side-by-side, nguyên văn ẩn đi, chỉ còn bản của Ice và bản reviewer, bôi màu phần thêm/xoá/sửa.
5. Ice lướt, chấp nhận từng thay đổi mình đồng ý.
6. **Nhịp then chốt:** hệ thống báo *"Reviewer đổi «Bắc Lương vương» thành «vương Bắc Lương» ở 23/24 lần xuất hiện. Thêm vào Glossary?"* — và **báo này xuất hiện dù Ice có mở Review Mode hay không** (FR95). Ice nhận. Từ chương sau, Smart RAG Injector ép AI dùng đúng cách gọi đó.

**Vì sao bước 6 tách rời khỏi bước 4-5:** nguyên nhân gốc của việc người dịch không xem lại bản review vẫn chưa xác định (Q1). Nếu Ice không bao giờ mở Review Mode, công sức của reviewer **vẫn** phải chuyển hoá thành giá trị.

### KF-4 · Ice dán 50 link và gặp một file mã GBK

`FR122 → FR126 → FR123 → FR124 → FR128`

*(Hành trình bổ sung 2026-08-03. Đây là **lần đầu tiên** Ice chạm vào sản phẩm với một bộ truyện mới — nên nó cũng là chỗ ấn tượng đầu tiên được quyết.)*

1. Ice mở một trang truyện, copy 50 link chương vào clipboard. Từ Library, chọn **Nhập từ website**, dán.
   🔵 2026-11-15: không còn màn *Nhập từ website* riêng; Ice mở **Nhập tài liệu**, chọn tab **URL** rồi dán (§Đường nhập — màn nhập). Tên để trống thì lấy tiêu đề bài đầu tiên.
2. Dưới ô dán hiện hai con số: **50 link · sẽ tạo 50 Chương**, kèm câu *"Chỉ tải đúng 50 link này. Không tìm thêm link nào khác."* Ice liếc qua, thấy hai số bằng nhau, bấm **Tải**.
3. Màn xem trước mở ra ở Chương 1. Đầu màn hình: **7 Chương cần xem · 43 Chương sạch**.
4. **Nhịp then chốt.** Ice bấm `⌥W` để lọc về nhóm cần xem, và Chương 3 hiện ra với chữ `ç¬¬ä¸€ç«`. Ngay trên văn bản là một dải năm ô — cùng đoạn đầu Chương dựng bằng năm bảng mã. Ice **không đọc chữ nào**; mắt chạm ô thứ hai thấy `第一章 雪`, bấm. Cả màn hình dựng lại. Chữ Hán hiện đúng ở cả ba tầng.
5. Ở tầng 2, thuật toán bóc đã cắt mất đoạn cuối Chương. Ice bấm `K` xuống khối cuối, `Space` — khối chuyển từ *đã loại* sang *giữ*, vạch lề đổi từ `ornament` sang `confirmed`.
6. Ở tầng 3, một luật đang xoá `【本站首发】` ở 91 chỗ trong cả 50 Chương. Ice nhìn hai con số, để nguyên. Một luật khác định xoá `求推荐票` — Ice tắt nó vì có Chương dùng cụm đó trong lời thoại thật.
7. Ice bấm `⌘↵`. 50 Chương vào Library ở trạng thái **Chưa bắt đầu**, mỗi Chương mang sẵn tác giả và URL bài gốc.
8. Chân màn hình ghi *"Đã gọi 2 domain · xem"*. Ice bấm vào, thấy `truyen-example.com` nhãn **Tài liệu** và `img-cdn-example.net` nhãn **Ảnh** — và một dòng giải thích vì sao domain thứ hai được phép.

**Vì sao bước 4 là climax chứ không phải bước 7:** đây là khoảnh khắc một lỗi vốn **không báo gì cả** trở thành một câu hỏi trả lời được trong một giây. Không có dải đối chiếu, Ice sẽ thấy *"tách được 1 chương"* ở bước 7 và không đời nào đoán ra nguyên nhân nằm ở bảng mã.

## Mockups

Bản dựng là minh hoạ của spine, không phải nguồn sự thật — **khi mâu thuẫn, `DESIGN.md` và `EXPERIENCE.md` thắng.** Toàn bộ dùng token đã kiểm tương phản.

| Bề mặt | File | Neo tới |
|---|---|---|
| Workspace 2×2 nền sáng, Editor liền mạch | [`mockups/key-screen-workspace.html`](mockups/key-screen-workspace.html) | KF-2 |
| **Bảng chờ Glossary** — duyệt 340 ứng viên một phím | [`mockups/glossary-queue.html`](mockups/glossary-queue.html) | KF-1 · FR52–FR55 |
| **Chốt bản dịch lần đầu gặp** — dải mọc, không phải hộp thoại | [`mockups/glossary-confirm-inline.html`](mockups/glossary-confirm-inline.html) | FR114 · FR50 |
| **Xem prompt đã gửi** — kèm phần bị loại và lý do | [`mockups/prompt-inspector.html`](mockups/prompt-inspector.html) | FR71 · AD-14 |
| Workspace 2×2 **nền tối** + so sánh cơ chế phân tách | [`mockups/workspace-dark.html`](mockups/workspace-dark.html) | Elevation & Depth |
| Panel Lookup ở **mật độ thật** (打 · 22 nghĩa · 5 nguồn), sáng và tối | [`mockups/lookup-real-density.html`](mockups/lookup-real-density.html) | Component Patterns |
| **Chuyển động** Auto-Lookup — trang tự chạy | [`mockups/motion-auto-lookup.html`](mockups/motion-auto-lookup.html) | DESIGN.md § Motion |
| Library + màn hình xem trước kết quả tách | [`mockups/library-and-import.html`](mockups/library-and-import.html) | KF-1 |
| **Nhập tài liệu song ngữ** + nối câu lệch | [`mockups/bilingual-import.html`](mockups/bilingual-import.html) | FR115 · FR116 · FR117 |
| Nối đoạn · Review Mode diff · thu hoạch thuật ngữ | [`mockups/review-mode.html`](mockups/review-mode.html) | KF-3 |
| Trạng thái rỗng và trạng thái lỗi | [`mockups/empty-states.html`](mockups/empty-states.html) | State Patterns |
| **Chế độ đọc trọn vẹn** — đánh dấu, biên giới, mục lục, song ngữ ở lề | [`mockups/reading-mode.html`](mockups/reading-mode.html) | FR119 · FR120 · FR11 |
| Ba mức typography Chế độ đọc, sáng và tối | [`mockups/reading-mode-typography.html`](mockups/reading-mode-typography.html) | Chế độ đọc — tham chiếu chữ nghĩa |
| **Nhập từ URL + màn xem trước hợp nhất** — dán link, đối chiếu bảng mã, sửa ranh giới bóc, luật làm sạch, nhật ký domain; sáng và tối | [`mockups/web-import.html`](mockups/web-import.html) | KF-4 · FR122–FR128 · NFR19 |
| **Màn xem trước nhập ở quy mô thật** — hiện trạng dựng lại, Phương án 1 (đã chọn) và 2, đo khoảng cuộn tới nút Nhập | [`mockups/import-preview-gon.html`](mockups/import-preview-gon.html) | FR122–FR128 · §Bố cục: cột cấu hình, cột văn bản, chân dính |
| **Xem trước lượt nhập: phân cấp** — hiện trạng, Phương án A (đã chọn) và B; dán, tệp nhiều Chương, link, link hỏng, bảng mã kém tin cậy; sáng và tối | [`mockups/import-preview-phan-cap.html`](mockups/import-preview-phan-cap.html) | FR122–FR128 · §Phân cấp: phần chính mở, phần phụ gập |
| **Màn nhập** — khối chung một lần, tab Dán · Tệp · URL, tệp lẫn loại bị từ chối, đang kéo tệp vào, thêm vào Tác phẩm đã có; chỉ nền sáng | [`mockups/import-entry.html`](mockups/import-entry.html) | §Đường nhập — màn nhập · KF-1 · KF-4 |
| **Xuất — bố cục gọn**: cột cấu hình, cột xem trước, chân dính; hiện trạng và hai phương án | [`mockups/export-gon.html`](mockups/export-gon.html) | §Màn Xuất · FR121 · FR130 · FR131 |
| **Xuất — cách xuất ảnh và khối ghi nguồn**, kèm danh sách ảnh không có link gốc | [`mockups/export-images-attribution.html`](mockups/export-images-attribution.html) | FR130 · FR131 · FR128 |

### Bổ sung 2026-08-03 — bề mặt của Giai đoạn 1 và 2

Đợt rà soát ngày 2026-08-03 đối chiếu toàn bộ 120 FR với các bề mặt đã dựng và tìm ra **5 trên 10 nhóm năng lực chưa có bề mặt nào**. Sáu file dưới đây đóng phần thuộc **Giai đoạn 1 và 2** theo trình tự xây dựng ở PRD §10 — phần còn lại nằm ở mục *Còn thiếu*.

| Bề mặt | File | Neo tới |
|---|---|---|
| **Nguồn từ điển** — bật/tắt, màn hình Attribution, chứng minh gỡ lớp | [`mockups/sources-attribution.html`](mockups/sources-attribution.html) | FR36 · FR37 · FR38 · FR109 · FR112 |
| **Lịch sử tra cứu và mục đã ghim** — tab thứ ba của Panel Lookup | [`mockups/lookup-history-pins.html`](mockups/lookup-history-pins.html) | FR41 · A9 |
| **Cài đặt** — hai tầng scope, AI/BYOK, phím tắt, bố cục, cập nhật | [`mockups/settings.html`](mockups/settings.html) | FR22 · FR65–FR68 · FR17 · FR18 · FR103 · FR111 |
| **Quản lý Glossary** — hai tầng, xuất xứ, chờ chốt, trộn CSV | [`mockups/glossary-manage.html`](mockups/glossary-manage.html) | FR46–FR51 · FR114 |
| **Bộ prompt theo thể loại** — soạn, biến chèn động, chia sẻ | [`mockups/prompt-library.html`](mockups/prompt-library.html) | FR69 · FR79 |
| **Dịch theo lô** — huỷ giữa chừng, lỗi, token và chi phí | [`mockups/ai-batch-translate.html`](mockups/ai-batch-translate.html) | FR73–FR76 · FR72 · FR77 |

### Bổ sung 2026-08-03 — bề mặt của Giai đoạn 3

| Bề mặt | File | Neo tới |
|---|---|---|
| **Tìm kiếm xuyên Library** — hai chế độ dấu, và màu khớp đổi theo độ chắc chắn | [`mockups/library-search-results.html`](mockups/library-search-results.html) | FR8 · FR9 · FR10 · NFR8. 🔵 2026-10-28: nút `Chính xác dấu \| Khoan dung không dấu` vẽ trong mockup này đã bỏ (AD-61); dải trạng thái và màu khớp theo độ chắc chắn vẫn giữ |
| **Danh sách Chương** — bốn trạng thái ở quy mô 2000 Chương, ghi đè trạng thái, gộp/tách | [`mockups/chapter-list.html`](mockups/chapter-list.html) | FR5 · FR6 · FR7 · FR12 · FR15. 🔵 2026-10-29 (Ice duyệt): bố cục trang Tác phẩm thay bằng [`mockups/trang-tac-pham.html`](mockups/trang-tac-pham.html): khung phải cho hành động một Chương và xuất xứ, nút Dịch · Đọc trên mỗi hàng, Đọc ẩn ở Chương chưa xong. Bốn nhóm trạng thái và hộp gộp ở mockup này vẫn giữ |
| **Tầng dữ liệu** — quét lại, mục mồ côi, lịch sử phiên bản, sao lưu bằng copy thư mục | [`mockups/data-integrity.html`](mockups/data-integrity.html) | FR96–FR102 · FR63 · NFR18 |

### Bổ sung 2026-08-03 — bề mặt của Giai đoạn 4

| Bề mặt | File | Neo tới |
|---|---|---|
| **Khớp mờ TM** — dải mọc dưới câu đang sửa, phần trăm và diff hai phía, thuật toán theo ngôn ngữ | [`mockups/tm-fuzzy-match.html`](mockups/tm-fuzzy-match.html) | FR58 · FR59 · FR61 · FR40. 🔵 2026-10-28: vị trí dải trong mockup này không còn hiệu lực, gợi ý TM là popup (xem §Dải mọc dưới câu đang sửa) |
| **Quản lý Translation Memory** — xuất xứ, nhiều bản dịch, TMX, dải sức khoẻ TM | [`mockups/tm-manage.html`](mockups/tm-manage.html) | FR56 · FR57 · FR62 · FR63 · FR64 · FR117 · FR118 |

### Bổ sung 2026-08-03 — bề mặt của Giai đoạn 5

| Bề mặt | File | Neo tới |
|---|---|---|
| **Xuất cho Reviewer** — phạm vi, **bốn** định dạng, hình dạng file thật, vòng khứ hồi | [`mockups/export-share.html`](mockups/export-share.html) | FR87 · FR88 · FR89 · FR44 · FR91 · FR95 · **FR121** |

### Bổ sung 2026-08-03 — Giai đoạn 6 và bố cục màn hình hẹp

| Bề mặt | File | Neo tới |
|---|---|---|
| **AI Proofreader** — gạch chân tại chỗ, hai loại phát hiện, bỏ qua có ghi nhớ, tỷ lệ báo động giả | [`mockups/proofreader.html`](mockups/proofreader.html) | FR80–FR86 |
| **Quy ước chữ Việt** — dấu chấm cạnh dấu Proofreader, dải nhận, quản lý luật hai tầng, thay cả Chương; sáng và tối | [`mockups/quy-uoc-chu-viet.html`](mockups/quy-uoc-chu-viet.html) | FR159 |
| **Bố cục màn hình hẹp** — ngưỡng và thứ tự hy sinh | [`mockups/narrow-layout.html`](mockups/narrow-layout.html) | FR16 · FR17 · FR18 · FR20 · FR21 |

**Bản đồ năng lực nay đã phủ kín: cả 10 nhóm C1–C10 đều có bề mặt.**

> **Ngoại lệ token có chủ ý.** Khối xem trước `.docx` — trong `export-share.html` và `export-images-attribution.html` — dùng màu viết cứng (`#fff`, `#1e1c19`, `#f2efe8`…) vì nó **mô phỏng một tài liệu Word**, không phải bề mặt của ứng dụng. Áp token giấy ngà vào đó sẽ nói dối về thứ reviewer thật sự nhìn thấy. Các màu này vẫn đã kiểm đạt AA. Đừng "sửa" chúng về token.

**Đã kiểm toán 2026-08-03.** Cả **29 file** dùng token hiện hành: không màu nào trượt WCAG AA, không biến nào đã bị bỏ, không chỗ nào dùng `opacity` để làm mờ chữ, tất cả khai `Source Serif 4` / `Noto Serif CJK` / `Source Sans 3` (giữ chuỗi dự phòng phía sau để render được khi máy chưa cài font). *(Cập nhật cùng ngày: tên họ chữ Hán đổi từ `Source Han Serif` sang `Noto Serif CJK` khi Ice chốt lấy font qua kênh Google — **cùng một font, hai nhãn**, không đổi một nét chữ nào. **Cập nhật 2026-08-03 sau rà soát:** Story 1.1 đã chốt **TC**, và chuỗi `--read` của cả 29 file đã bỏ hẳn `Noto Serif CJK SC` cho khớp `DESIGN.md`. Trước lần rà này, 29 file vẫn khai `SC` **đứng trước** `TC` — tức mockup dựng trên máy có cài SC sẽ hiện đúng biến thể vừa bị bác bỏ, kể cả vị trí dấu câu, chính là điểm khác biệt mà Story 1.1 lấy làm lý do quyết định. Xem `DESIGN.md` §Typography.)*

> **Lần kiểm toán ngày 2026-08-02 đã bỏ sót.** Nó tuyên bố *"cả 8 file"* trong khi bảng đã có 13, và tuyên bố không màu nào trượt AA trong khi sáu chỗ dùng `ornament` hoặc `tm-rule` làm màu chữ ở **2,5:1** — kể cả một câu văn bản dịch nguyên vẹn ở `key-screen-workspace.html`. Đã sửa hết ngày 2026-08-03. **Lỗ hổng đứng sau nó** là `DESIGN.md` chỉ đặt luật cho *token màu* mà không đặt luật cho `opacity`, nên bảng chờ Glossary lùi hàng đã duyệt bằng `opacity: 0.4` mà vẫn qua được mọi lần kiểm. Luật `opacity` nay đã có trong `DESIGN.md § Sàn tương phản`.

Bốn file **không nằm trong bảng này** và đã rút về `.working/` — chúng là **dấu vết quyết định**, không phải tài liệu để dựng: `direction-ban-tho.html`, `direction-ke-thua.html`, `direction-ban-viet-DA-CHON.html` (hướng thị giác nào thắng) và `layout-2x2-variants.html` (cách ghép 2×2 nào thắng). Để chúng trong `mockups/` sẽ khiến người dựng tưởng là tham chiếu, trong khi chúng cố tình giữ nguyên hiện trạng lúc quyết định.

Ngoài bốn file đó, `.working/` còn **sáu bản cũ từng trùng tên với mockup hiện hành** — hai trong số đó mang màu `#7d766c` đã bị loại vì trượt AA. Ngày 2026-08-03 chúng được đổi tên thành `superseded-*` và `.working/README.md` ghi rõ file nào là gì. Trước đó, mở nhầm `.working/key-screen-workspace.html` là dựng theo bản sai mà không có gì báo.

🔵 2026-11-17 (Ice): [`mockups/lop-phu-mot-be-rong.html`](mockups/lop-phu-mot-be-rong.html) vẽ trước/sau cho menu `Công cụ ▾` theo nhóm, màn Xem trước lượt nhập bộ prompt ở 1120px với một vùng cuộn, và Cài đặt › AI và mô hình với ô chữ giãn, ô số giữ nguyên.

## Trạng thái rỗng

Người dùng là dịch giả chuyên nghiệp. Trạng thái rỗng nêu **vì sao rỗng** và **làm gì tiếp** — không minh hoạ to, không dấu chấm than, không xin lỗi.

- **Lookup không có kết quả** khác **Lookup chưa tra gì**: hai câu khác nhau, hai gợi ý khác nhau. Không tìm thấy thì gợi ý tra từng chữ và trỏ sang Concordance; chưa tra thì dạy thao tác bôi đen.
- **Library lần đầu** giải thích Tác phẩm là gì và là một thư mục mang đi được, rồi mới mời nhập.
- **TM trống** giải thích **cơ chế** — TM tự đầy khi xác nhận câu. Không có nút "thêm vào TM", nên nếu không nói ra người dùng sẽ đi tìm nó.
- **Chưa cấu hình AI không phải trạng thái lỗi.** Panel mời cấu hình và nói rõ mọi thứ khác vẫn chạy đầy đủ (FR77).

### Phạm vi và thao tác — FR119, FR120

**Chỉ đọc phần đã xong.** Đọc liên tục qua các Chương *Đã xong* rồi dừng ở **mốc biên giới** tường minh, kèm đường sang Workspace để dịch tiếp. Chương chưa dịch **không hiện nguyên văn** — tiếng Trung xen giữa trang đọc tiếng Việt là phá trải nghiệm, không phải bổ sung thông tin. Câu **chưa xác nhận** trong Chương đã xong vẫn hiện nhưng **gạch chấm nhẹ**: Chương có thể được đánh dấu xong bằng tay (FR6) trong khi còn câu chưa xác nhận, và hiện chúng như đã hoàn chỉnh là nói dối về trạng thái công việc.

**Đánh dấu là chính, nhảy thẳng là phụ.** `M` đánh dấu câu rồi **đọc tiếp ngay**; `↵` nhảy sang Workspace khi muốn sửa ngay. Affordance **ẩn hoàn toàn**, chỉ hiện khi con trỏ chuột hoặc tiêu điểm bàn phím chạm câu — trang đọc vẫn sạch, và FR11 vẫn đúng vì một dấu và một đường điều hướng không sửa gì cả. Các chỗ đánh dấu gom thành **một danh sách theo Tác phẩm**, sửa một lượt sau khi đọc xong.

**Mọi thao tác có phím** (NFR17, AD-34): `B` song ngữ · `1 2 3` ba mức chữ · `⌘,` tinh chỉnh · `D` sáng/tối · `⌘L` mục lục · `M` danh sách đánh dấu.

## Open Questions

### ✅ Mâu thuẫn `FR47` / `FR53` — đã đóng 2026-08-02

Xung đột phát hiện khi dựng bảng chờ: `FR53` bắt duyệt một phím không gõ, `FR47` bắt mỗi mục Glossary phải có bản dịch đã chốt — nhưng ứng viên do máy quét ra chưa có bản dịch nào.

`bmad-prd` đã giải bằng **hai FR mới**, và lời giải **tốt hơn** đề xuất ban đầu của thiết kế:

- **`FR113`** — với ứng viên tiếng Trung, hệ thống **đề xuất sẵn bản dịch bằng âm Hán Việt** lấy từ dữ liệu đã nhúng (`FR33`), chạy hoàn toàn ngoại tuyến. Một phím nhận cả thuật ngữ lẫn bản dịch; mục vào Glossary ở trạng thái **đã chốt**. Với danh từ riêng tiếng Trung, âm Hán Việt *chính là* bản dịch quy ước — `北涼` → *Bắc Lương*. Đây là tra cứu một dữ kiện đã có, không phải phỏng đoán của máy.
- **`FR114`** — phần không đề xuất được (tiếng Anh, hoặc Hán Việt không phù hợp) vào Glossary ở trạng thái **chờ chốt bản dịch**, chốt lần đầu gặp trong Workspace.

Hệ quả cho thiết kế đã áp vào mockup: thẻ quyết định hiện **bản dịch đề xuất** khi có; `FR50` đánh dấu cả mục chờ chốt nhưng **phân biệt được**; `FR70` chỉ chèn mục đã chốt vào prompt.

### Còn thiếu

- ~~**Chưa dựng bố cục ở màn hình hẹp**~~ — ✅ **đóng 2026-08-03.** Ngưỡng đo theo **vùng làm việc** (chiều cao cửa sổ trừ thanh tiêu đề 38px và thanh trạng thái 32px), không theo kích thước màn hình: **≥ 1100×820** giữ 2×2 · **< 820 cao** gộp hàng dưới thành một panel có tab · **< 1100 rộng hoặc < 700 cao** chỉ còn Nguyên văn | Bản dịch, Tra cứu rút về ngăn kéo · **< 860 rộng** báo không hỗ trợ. Thứ tự hy sinh: Đề xuất AI trước, Tra cứu sau (nhưng rút về thanh trạng thái chứ **không bao giờ mất hẳn**), cặp Nguyên văn | Bản dịch **không bao giờ nhường**. Ngưỡng là điểm khởi đầu, cần hiệu chỉnh trên máy thật — cùng loại với A6/A7/A8. Xem [`mockups/narrow-layout.html`](mockups/narrow-layout.html).
- ~~**Font thật chưa đo**~~ — ✅ **đóng 2026-08-03** (Story 1.1, mũi thăm dò kỹ thuật). Cả ba câu hỏi đã có số: **dung lượng** — chênh lệch `.dmg` do font là **20,300 MiB = 21,29 MB**, tổng với database 130 MB hiện tại là **151,29 MB**, dưới trần `NFR6`; **giấy phép** — **SIL OFL 1.1** cả ba, tương thích `GPL v3` theo diện gộp gói, đã ghi ba hàng vào bảng Stack; **biến thể vùng** — chốt **`Noto Serif CJK TC`**. Hai việc mang theo, **không chặn thiết kế**, cả hai nay đã thành AC thật: `.msi` chưa đo được trên macOS (Story 1.3), và dư địa dưới trần chỉ còn **~47 MB** cho các nguồn từ điển còn lại **cộng toàn bộ mã sản phẩm chưa viết** (Story 1.9) — cả hai thuộc tầng PRD/kỹ thuật, không đổi một quyết định thiết kế nào. 🔄 **CẬP NHẬT 2026-08-05:** con số *dư địa ~47 MB* là bản ghi tại thời điểm, không còn sống. NFR6 sửa lần hai — trần **400.000.000 byte**, payload thật **343.991.430 byte** với bảy nguồn (ĐẠT, dư 56.008.570). Vẫn không đổi một quyết định thiết kế nào. Số đo và ảnh chụp: [`research/font-spike-results-2026-08-03.md`](../tickets/epic-nen-mong-ung-dung-va-tra-cuu-ngoai-tuyen-tuc-thi/research-font-spike-results/research-font-spike-results.md).

  **Một điều bất ngờ đáng ghi cho tầng thiết kế.** Bàn giao cho mũi thăm dò nói khác biệt TC/SC là *"dáng chữ ưu tiên ở mã dùng chung"* — đúng, nhưng **không phải phần quan trọng nhất**. Bản dựng thật cho thấy khác biệt lớn hơn nằm ở **vị trí dấu câu**: TC đặt 「，」 và 「。」 giữa ô chữ, SC đặt chúng ở góc dưới bên trái. Dáng chữ chỉ khác ở một nhúm mã; dấu câu khác ở **mọi câu**. Bài học: khi so hai biến thể font, đừng chỉ so bảng ký tự — dựng một **đoạn văn thật** rồi nhìn.
- ~~**`AD-39` thiếu bước tách Chương của `FR14`**~~ — ✅ **đóng 2026-08-03.** Phát hiện khi dựng màn xem trước, bàn giao ngược cho `bmad-architecture`, Winston sửa Rule của AD-39 tại chỗ (không thêm AD mới, 43 AD giữ nguyên ID). Chuỗi pipeline nay có bước **tách Chương theo mẫu phân tách**, đặt **sau chuẩn hoá (FR125), trước xem trước** — đúng vị trí và đúng lý do đã nêu: màn xem trước của FR14 hiện *"đã nhận ra N Chương"* nên bước này phải xong trước khi màn đó dựng. `Prevents` của AD-39 nhận thêm ca hỏng cụ thể: đặt tách Chương **trước** bước giải mã bảng mã thì mẫu chạy trên chữ rác, cả file 40 MB ra **đúng một Chương**, không lỗi nào được ném — đúng lỗi thất bại im lặng mà FR126 tồn tại để chặn.

  **Bản chốt khác đề xuất ban đầu của tầng thiết kế ở một chỗ, và bản chốt là bản đúng.** Tôi đề nghị khai điều kiện áp dụng theo **danh sách đường nhập** (*áp cho file, không áp cho URL*); Winston khai theo **hình dạng đầu vào** — đầu vào đến thành **một dòng chưa chia Chương** thì có tách, đầu vào **đã một đơn vị một Chương** thì không. Danh sách sai ngay khi có đường nhập thứ tư; hình dạng thì đúng mãi. Người đọc mục này về sau: **bản chốt là tiêu chí hình dạng.**

  **Hệ quả tôi đọc sai và nay đã sửa:** tôi bàn giao rằng FR115 (nhập song ngữ) *không* cần tách Chương. Sai — một `.docx` hai cột chứa cả bộ truyện cũng đến thành một dòng chưa chia Chương, nên theo tiêu chí hình dạng nó **có** cần. Và [`mockups/bilingual-import.html`](mockups/bilingual-import.html) dựng **từ hôm trước** vốn đã có sẵn trường *"Mẫu nhận diện đầu Chương — **áp lên cột nguồn**"*: tầng thiết kế đã trả lời câu hỏi này trước khi nó được đặt ra.

- ~~**`FR115` chưa nói mẫu phân tách khớp vào cột nào**~~ — ✅ **đóng 2026-08-03.** `bilingual-import.html` chọn **cột nguồn**, và cả hai tầng trên đã phê chuẩn lựa chọn đó thành chữ: **PRD §6.1 `FR115`** nay ghi *"Ranh giới Chương lấy từ mẫu phân tách của FR14, và mẫu đó áp lên **cột nguồn**"*, và **`ARCHITECTURE-SPINE.md` AD-39** ghi *"Mẫu phân tách áp lên cột nguồn (PRD chốt 2026-08-03)"*. Lý do giữ nguyên như tầng thiết kế đã nêu: đầu Chương gốc mang dạng `第N章` ổn định và máy khớp được, còn cột đích do người khác dịch có thể ghi *"Chương 5"*, ghi khác đi, hoặc bỏ hẳn dòng tiêu đề — khớp vào cột đích là đặt độ tin cậy của cả lần nhập vào thói quen của một người dịch mà người dùng không kiểm soát được.

  **Ảnh hưởng tới giao diện: không.** Màn xem trước song ngữ đã có sẵn trường mẫu phân tách và dòng *"N Chương nhận ra"*.

  > *(Mục này từng được ghi là 🟡 còn mở với việc cần làm **"PRD nên phê chuẩn lựa chọn này thành chữ"**. Việc đó đã xong ở cả PRD lẫn Architecture trước khi mục này được rà lại; đánh dấu đóng ngày 2026-08-03 trong đợt rà mức sẵn sàng triển khai.)*
- ~~**Mâu thuẫn giãn dòng `ui` trong `DESIGN.md`**~~ — ✅ **đóng 2026-08-03.** Sàn 1.66 áp cho **chữ nội dung họ `read`**; họ `ui` được phép ở **1.4 và 1.5** cho nhãn một dòng, nhưng **quay lại 1.66 khi chuỗi có khả năng xuống dòng** (mô tả dưới ô thiết lập, câu trạng thái, hộp giải thích). Ranh giới là *chữ có chạy thành đoạn hay không*, không phải cỡ chữ. Xem `DESIGN.md § Giãn dòng`. 🔵 2026-10-29: giãn dòng nay là bội 7px, chữ `ui` 21px (`DESIGN.md` §Lưới 7px).

- ~~**Dò `.docx` song ngữ trước pipeline**~~ — ✅ **đóng 2026-11-15 (Winston, Ice ký):** nằm trong AD-39, Rule sửa tại chỗ, không AD mới. Một `.docx` có trong lượt nhiều tệp chỉ biết loại khi Rust dò lúc mở xem trước; lẫn loại thì câu từ chối hiện lúc bấm Xem trước, không phải ngay trong danh sách. *(mở 2026-11-15, cho Winston)*. §Đường nhập — màn nhập để app tự dò bảng hai cột trong `.docx`, và màn xem trước đổi qua lại giữa văn bản thường và song ngữ. Cần Winston xác nhận phép dò này nằm trong tiêu chí hình dạng đầu vào của AD-39, hay phải viết AD mới, trước khi story chạm vào nó.

### ✅ Bề mặt theo bản đồ năng lực — đã phủ kín 2026-08-03

Đợt rà soát ngày 2026-08-03 tìm ra **5 trên 10 nhóm năng lực chưa có bề mặt nào**. Toàn bộ đã được dựng theo trình tự xây dựng ở PRD §10. **Cả C1–C10 nay đều có bề mặt**, và bố cục màn hình hẹp đã có ngưỡng.

### ✅ Yêu cầu mới đã vào PRD — đóng 2026-08-03

**`FR121` — xuất `.docx` một khối, đối xứng theo đoạn.** Chủ dự án yêu cầu ngày 2026-08-03. Bảng hai cột, **một hàng duy nhất cho cả Chương**, không đường kẻ ngang, hai ô giữ đúng số lần xuống đoạn như nhau. Mục đích: **bôi đen cột phải là copy được trọn bản dịch sang trình soạn thảo của website**, ra văn bản liền mạch không kèm mảnh vụn bảng biểu.

Đã dựng ở [`mockups/export-share.html`](mockups/export-share.html) §2b, nhưng **PRD chưa có yêu cầu này**:

- `FR87` nói `.docx` hai cột **đối xứng theo segment**. Định dạng mới đối xứng theo **đoạn** — khác đơn vị, khác mục đích, nên là một FR riêng chứ không phải một tuỳ chọn của FR87.
- Nó **không nhập lại được** (không có số câu, không có ranh giới câu), nên nó nằm **ở cuối vòng khứ hồi chứ không nằm trong vòng**. Cùng nhóm với `.txt`.
- Kéo theo một quyết định phụ đã chốt ở tầng thiết kế: **câu chưa xác nhận không được đánh dấu** ở định dạng này — một nền vàng hay dòng ghi chú xen giữa văn xuôi sẽ đi thẳng vào bài đăng. Thay vào đó màn hình xuất **cảnh báo trước khi bấm**.

> **✅ Đã làm 2026-08-03.** `bmad-prd` đưa `FR121` vào PRD §6.8 (dải C8), đặt ngay sau `FR87` theo đúng quy ước không đánh số lại; bản đồ năng lực §5.1 và tổng số FR (120 → 121) đã cập nhật. Cả hai ràng buộc của tầng thiết kế được nâng vào PRD thành điều kiện nghiệm thu: **không nhập lại được** (màn hình xuất phải nói ngay lúc chọn định dạng) và **câu chưa xác nhận không đánh dấu trong file, cảnh báo trước lúc xuất**.
>
> **✅ Câu hỏi rộng hơn cũng đã đóng 2026-08-03.** Chủ dự án xác nhận: **chỉ cần đúng định dạng file để đăng, không cần gì thêm.** Không mở nhóm năng lực riêng cho việc đăng bài — không xuất hàng loạt thành nhiều file, không theo dõi Chương nào đã đăng, không tiêu đề/ghi chú đầu bài. `FR121` là toàn bộ phạm vi, và nó ở lại trong C8.
