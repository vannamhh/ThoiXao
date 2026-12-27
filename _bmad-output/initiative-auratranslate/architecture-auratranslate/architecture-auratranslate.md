---
title: "AuraTranslate"
skill: bmad-architecture
name: 'AuraTranslate'
type: architecture-spine
purpose: build-substrate
altitude: feature
paradigm: 'Hexagonal liều thấp (ports & adapters) trong Rust core, webview mỏng'
scope: 'Toàn bộ AuraTranslate v1 — mười nhóm năng lực C1–C10, 131 FR, 19 NFR'
status: final
created: '2026-08-02'
updated: '2026-12-24'
binds: [C1, C2, C3, C4, C5, C6, C7, C8, C9, C10]
sources:
  - '_bmad-output/initiative-auratranslate/prd-auratranslate/prd-auratranslate.md'
  - '_bmad-output/initiative-auratranslate/prd-auratranslate/addendum.md'
  - '_bmad-output/initiative-auratranslate/brief-auratranslate/brief-auratranslate.md'
  - '_bmad-output/initiative-auratranslate/research-technical-auratranslate-tauri-rust-local-first/research-technical-auratranslate-tauri-rust-local-first.md'
  - '_bmad-output/initiative-auratranslate/research-phase-0-spike-results/research-phase-0-spike-results.md'
  - '_bmad-output/initiative-auratranslate/tickets/epic-nen-mong-ung-dung-va-tra-cuu-ngoai-tuyen-tuc-thi/research-font-spike-results/research-font-spike-results.md'
companions:
  - '.memlog.md'
---

# Architecture Spine — AuraTranslate

## Design Paradigm

**Hexagonal liều thấp trong Rust core; webview là một adapter mỏng.**

Toàn bộ quy tắc nghiệp vụ sống trong Rust. Frontend Vue chỉ render và giữ state UI. Hexagonal áp ở **đúng ba cổng** — nơi ba yêu cầu khó nhất của sản phẩm trở thành hệ quả của cấu trúc thay vì lời hứa trong tài liệu:

| Cổng | Adapter | Biến FR nào thành hệ quả cấu trúc |
|---|---|---|
| `DictionarySource` | mỗi file `.db` từ điển | FR36 — gỡ lớp không làm hỏng tra cứu |
| `TranslationProvider` | endpoint tương thích OpenAI (cloud BYOK / Ollama / LM Studio) | FR77 — chạy đầy đủ khi không cấu hình AI |
| `ProjectStore` | `.atproj` trên đĩa | FR96–FR98 — nguồn sự thật vs chỉ mục dẫn xuất |

Ngoài ba cổng đó là module Rust thường, **không trait hoá**. Một người duy trì không nuôi nổi một rừng trait, và mười nhóm năng lực C1–C10 chồng lấn nhau quá nặng để làm ranh giới kỹ thuật.

```mermaid
graph LR
  subgraph webview["Webview — Vue 3 (adapter trình bày)"]
    UI["panels · layout · state UI"]
  end
  subgraph rust["Rust core"]
    CMD["commands (bề mặt IPC)"]
    CORE["domain: segment · matching · glossary · tm · library · export"]
    WEBIMP["webimport: Fetcher | Extractor<br/>(không phải port — AD-40)"]
    AI["ai (C6, C7)"]
    PORTS["ports: DictionarySource · TranslationProvider · ProjectStore"]
  end
  subgraph out["Adapter ra ngoài"]
    DICT[("dict *.db")]
    PROJ[("*.atproj/")]
    LLM["endpoint OpenAI-compatible"]
    WEB["website người dùng dán link<br/>(điểm ra mạng thứ ba — AD-15, AD-41)"]
  end
  UI -->|"IPC command + Channel"| CMD
  CMD --> CORE
  CMD --> AI
  CMD --> WEBIMP
  AI --> CORE
  WEBIMP --> CORE
  CORE --> PORTS
  AI --> PORTS
  PORTS --> DICT
  PORTS --> PROJ
  PORTS --> LLM
  WEBIMP -.->|"chỉ Fetcher, chỉ khi người dùng bấm"| WEB
```

`webimport` **không đi qua cổng** — nó nạp nội dung vào `core`, và `core` mới ghi qua `ProjectStore`. Đó là hình dạng của quyết định ở AD-40: ba cổng giữ nguyên, điểm ra mạng thứ ba được **đặt tên và cô lập** thay vì được trait hoá.

## Invariants & Rules

### AD-1 — Mọi quy tắc nghiệp vụ nằm ở Rust; webview mỏng

- **Binds:** tất cả
- **Prevents:** hai bản cài đặt của cùng một quy tắc (tách câu, khớp ngôn ngữ) lệch nhau qua các giai đoạn → TM khớp sai âm thầm; quy tắc nghiệp vụ nằm trong vùng Tauri v2 mặc định coi là không đáng tin.
- **Rule:** frontend chỉ render và giữ state UI (focus, cuộn, vùng chọn, bố cục panel). Không cài đặt lại bất kỳ quy tắc nghiệp vụ nào ở TypeScript. Ngoại lệ duy nhất, tường minh: văn bản đang gõ trong Editor là state cục bộ frontend, chỉ qua IPC khi auto-save, xác nhận segment, hoặc rời segment.

### AD-2 — Đúng ba cổng, không hơn

- **Binds:** tất cả
- **Prevents:** FR36 và FR77 thoái hoá thành kỷ luật cá nhân; đồng thời tránh trait hoá tràn lan.
- **Rule:** chỉ `DictionarySource`, `TranslationProvider`, `ProjectStore` là port. Thêm port thứ tư là một quyết định kiến trúc, phải ghi thành `AD` mới.

  **Đường nhập từ URL (FR122) đã được xét theo thủ tục này và KHÔNG nâng thành cổng** — xem AD-40. Số cổng giữ nguyên **ba**.

  🔵 2026-12-12: đọc giá mô hình (AD-75) cũng không nâng thành cổng; số cổng vẫn ba.

### AD-3 — Segment mang ID bền, không bao giờ tái dùng

- **Binds:** C2, C5, C7, C9
- **Prevents:** định danh theo vị trí → tách một segment làm lịch sử phiên bản và ghi nhớ proofreader của mọi segment sau nó trỏ sai chỗ, không có thông báo lỗi. Định danh theo băm nội dung → trong truyện dài, câu lặp hàng trăm lần dùng chung danh tính.
- **Rule:** `segment.id` bất biến, không tái dùng sau khi về hưu. Thứ tự trong Chương là cột riêng (`ord`), sắp lại được mà không đụng `id`. Mọi dữ liệu gắn theo segment (lịch sử phiên bản, ghi nhớ proofreader, trạng thái xác nhận) tham chiếu `id`, không bao giờ tham chiếu vị trí. 🔵 2026-10-10: ghi nhớ proofreader rời danh sách này — nó khoá theo chữ ký phát hiện trong phạm vi Tác phẩm, không theo `id`, để sống sót qua gộp/tách (AD-53 mục 7).

### AD-4 — Ranh giới segment tính một lần lúc nhập, không bao giờ tính lại

- **Binds:** C2, C5, C7, C9
- **Prevents:** một lần cải thiện quy tắc tách câu (FR23 `[A4]`) âm thầm tách lại toàn bộ Thư viện, làm lịch sử phiên bản, trạng thái xác nhận và ghi nhớ proofreader của mọi Chương cũ trỏ sai chỗ. 🔵 2026-10-10: ghi nhớ proofreader không trỏ vào segment (AD-53 mục 7); tái tách chỉ làm báo lại các phát hiện theo ngữ cảnh có điểm tách rơi trong vùng ngữ cảnh.
- **Rule:** tách segment chạy khi nhập Chương và kết quả **lưu xuống** `.atproj`. Đường nhập song ngữ (FR115) tính ranh giới ở **cả hai phía** cùng lúc — khác đường nhập thường vốn chỉ tạo phía nguồn — nhưng vẫn đúng bất biến: tính **một lần** lúc nhập, không bao giờ tính lại. Không có đường mã nào tính lại ranh giới lúc nạp Chương. Quy tắc tách câu mới chỉ áp dụng qua thao tác **tái tách chủ động** của người dùng trên từng Chương, kèm cảnh báo về dữ liệu sẽ về hưu.

  **Văn bản đưa vào bước tách là văn bản đã đi hết pipeline nhập (AD-39)** — đã giải mã bảng mã (FR126), đã làm sạch (FR124), đã chuẩn hoá đoạn và khoảng trắng (FR125). Không bước nào trong ba bước đó được cài thành lớp hiển thị đắp lên sau: ranh giới đã lưu sẽ không khớp thứ người dùng nhìn thấy, và không có gì báo.

### AD-5 — Gộp/tách segment là về hưu + tạo mới

- **Binds:** C2, C5, C7, C9
- **Prevents:** segment ghép từ hai segment đã xác nhận tự nhận là đã xác nhận dù chưa ai đọc nó.
- **Rule:** segment cũ đánh dấu về hưu (lịch sử phiên bản của nó vẫn tra lại được); segment mới bắt đầu ở trạng thái **chưa xác nhận** với lịch sử rỗng. Cặp TM đã ghi ở lại nguyên. Cùng triết lý FR58: hệ thống không bao giờ tự coi một segment là đã xong.

  **Không áp cho FR116.** Thao tác nối câu lúc nhập song ngữ xảy ra **trước khi segment được ghi xuống đĩa**, trong màn xem trước — chưa có segment nào tồn tại để cho về hưu. Cài FR116 thành thao tác gộp *sau khi* nhập sẽ tạo rồi cho về hưu ngay hàng nghìn segment.

  **Chỗ đánh dấu khi đọc (FR119) trỏ tới segment về hưu thì ở lại, không bị xoá im lặng** — hiện kèm ghi chú *câu này đã đổi*, vẫn mở được về đúng vị trí trong Chương. Cùng triết lý FR58 mà quy tắc này đang mang: hệ thống không tự quyết thay người dùng rằng một thứ đã hết giá trị.

### AD-6 — Translation Memory khoá theo cặp văn bản, không theo segment

- **Binds:** C5, C2, C6, C8
- **Prevents:** TM vỡ mỗi khi segment bị gộp, tách hay tái tách.
- **Rule:** một mục TM là `(văn bản nguồn, văn bản đích) + metadata`, độc lập hoàn toàn với `segment.id`. Sửa bản dịch của một segment đã xác nhận thì **ghi thêm** cặp mới, không sửa cặp cũ (khớp FR63). Đây cũng là điều kiện để xuất TMX (FR64) có nghĩa.

### AD-7 — Năm loại kho, ranh giới sở hữu cứng

- **Binds:** tất cả
- **Prevents:** bảy giai đoạn xây dựng cách nhau nhiều tháng chọn lệch nhau về nơi dữ liệu sống.
- **Rule:**

  | Kho | Vai trò | Quyền lúc chạy |
  |---|---|---|
  | `dict-core.db` + mỗi `<lớp gỡ rời>.db` | dữ liệu từ điển | **chỉ đọc**, luôn luôn |
  | `<Tên>.atproj/` | **nguồn sự thật** của một Tác phẩm | đọc + ghi |
  | `global.db` | nguồn sự thật của tầng Global | đọc + ghi |
  | `library-index.db` | **dẫn xuất** | đọc + ghi, chỉ bởi Indexer |
  | `quick-translation.db` *(🔵 2026-11-01, AD-64)* | **bộ đệm, xoá được** | đọc + ghi, chỉ bởi `core/quick_translation` |
  | OS keychain | chỉ API key | đọc + ghi, chỉ bởi Rust |

### AD-8 — Chỉ mục Library là dẫn xuất, một đường ghi duy nhất

- **Binds:** C1, C9
- **Prevents:** có chỗ ghi thẳng vào chỉ mục cho nhanh → FR98 và NFR10 mất hiệu lực; hoặc thao tác sửa chữa hiển nhiên nhất (xoá chỉ mục hỏng rồi dựng lại) xoá luôn Glossary/TM toàn cục người dùng tích luỹ hàng năm.
- **Rule:** 🔵 2026-11-01: `quick-translation.db` của AD-64 dùng cùng khuôn file riêng, xoá luôn an toàn.

  `library-index.db` là **file riêng**, không nằm chung `global.db`. Chỉ component `Indexer` được ghi vào nó, và chỉ ghi **sau khi** `.atproj` đã ghi xong. Xoá `library-index.db` phải luôn là thao tác an toàn. Danh sách, lọc, sắp xếp và tìm kiếm của Library **đọc từ `library-index.db`**; `meta.json` là thứ `Indexer` đọc khi quét (FR99) và là đường dựng lại khi chỉ mục vắng mặt — không phải nguồn Library đọc trực tiếp lúc chạy.

### AD-9 — `.atproj` là một thư mục

- **Binds:** C1, C2, C9
- **Prevents:** Library phải mở hàng trăm database chỉ để lấy tên, bìa và tiến độ (đe doạ NFR4 `< 3 s` với 5.000 Chương); ảnh phải qua IPC mỗi lần render (FR42, FR43).
- **Rule:** `<Tên>.atproj/` chứa `meta.json` (metadata Library đọc được **không cần mở SQLite**), `project.db`, và `assets/` (ảnh là file thật, hiển thị qua asset protocol). Sao lưu = copy thư mục (FR102, đúng nguyên văn).

  **Ảnh tải từ web (FR127) là file thật trong `assets/` như mọi ảnh khác** — không có loại ảnh thứ hai chỉ mang link. URL gốc là **metadata đi kèm** trong `project.db`, có thể rỗng với ảnh người dùng tự thêm. Đây là điều kiện để FR45 (mang đi được) và mệnh đề *không ảnh ngoài* của AD-15 cùng đúng.

### AD-10 — Mỗi lớp từ điển gỡ rời là một file `.db` độc lập

- **Binds:** C3, C10
- **Prevents:** FR112 (chính sách gỡ bỏ) biến thành thay đổi mã nguồn + dựng lại toàn bộ payload; FR36 chỉ nghiệm thu được bằng suy luận thay vì bằng test thật.
- **Rule:** năm nguồn nền sạch gộp trong `dict-core.db`; Thiều Chửu, Cổ hán văn, VietPhrase, HVTĐTD mỗi nguồn một file riêng. Runtime **không có mã riêng cho từng nguồn** — mọi nguồn đi qua cùng một adapter `DictionarySource`. Gỡ một lớp = xoá một file. Nghiệm thu FR36 bằng test thật: xoá file, chạy lại bộ test tra cứu. Mỗi file `.db` **tự mang metadata giấy phép và ghi công của chính nó**; màn hình Attribution (FR109) và ghi công trong bản phát hành (FR38) dựng từ các file có mặt — nên gỡ một lớp cũng gỡ luôn ghi công của nó, không để lại ghi công mồ côi khi thực thi FR112. Trường giấy phép phải biểu diễn được **cả giấy phép mở** (CC-BY-SA, Unicode License) **lẫn phép sử dụng riêng do tác giả cấp** — HVTĐTD thuộc loại thứ hai và **không thuộc GPL v3**; mô hình hoá trường này thành enum các giấy phép mở sẽ khiến nó bị gán nhãn sai ngay trên màn hình Attribution.

  → chi tiết & bằng chứng: `spine-evidence.md#AD-10`

### AD-11 — Một writer duy nhất cho mỗi kho ghi được

- **Binds:** mọi module ghi dữ liệu
- **Prevents:** writer starvation và gai trễ không dự đoán được → NFR2 mất hiệu lực mà không lần ra được nguyên nhân.
- **Rule:** mỗi kho ghi được (`project.db`, `global.db`, `library-index.db`, 🔵 2026-11-01 `quick-translation.db` của AD-64) có **đúng một** kết nối ghi, đặt sau một hàng đợi nối tiếp. Đọc dùng pool nhiều kết nối song song (WAL). **Không module nào được tự mở kết nối ghi.**

### AD-12 — Thời điểm checkpoint là quyết định của ứng dụng

- **Binds:** C9, C2
- **Prevents:** auto-checkpoint mặc định (1000 trang) rơi đúng lúc người dùng đang gõ → vi phạm NFR2.
- **Rule:** `PRAGMA journal_mode = WAL`, `PRAGMA wal_autocheckpoint = 0`, `PRAGMA busy_timeout` đặt tường minh. Một luồng nền trên **kết nối riêng** gọi `wal_checkpoint(PASSIVE)` khi người dùng ngừng gõ một khoảng, và `wal_checkpoint(TRUNCATE)` khi đóng Tác phẩm hoặc thoát ứng dụng. Phải có ngưỡng kích thước WAL buộc checkpoint để `.db-wal` không phình vô hạn khi gõ liên tục hàng giờ.

  → chi tiết & bằng chứng: `spine-evidence.md#AD-12`

### AD-13 — Không module nào ngoài `ai/` được phụ thuộc `ai/`

- **Binds:** tất cả
- **Prevents:** FR77 thoái hoá thành kỷ luật cá nhân qua bảy giai đoạn; lỗi chỉ lộ ra khi một người dùng không có API key thử.
- **Rule:** chiều phụ thuộc một chiều, có **test tự động** cưỡng chế (hoặc `ai/` là crate riêng để trình biên dịch cưỡng chế). Chiều ngược lại hợp lệ: `ai/` đọc `glossary/`, `tm/`, `segment/` để phục vụ FR70.

```mermaid
graph TD
  ai["ai/ — C6, C7"]
  glossary["glossary/ — C4"]
  tm["tm/ — C5"]
  segment["segment/ — C2"]
  dict["dict/ — C3"]
  library["library/ — C1"]
  exp["export/ — C8"]
  matching["matching/ — dùng chung"]
  store["store/ — writer + reader"]

  ai --> glossary
  ai --> tm
  ai --> segment
  glossary --> matching
  glossary --> dict
  tm --> matching
  dict --> matching
  library --> segment
  exp --> segment
  exp --> glossary
  glossary --> store
  tm --> store
  segment --> store
  library --> store
  dict --> store
```

### AD-14 — Lắp prompt là một hàm thuần

- **Binds:** C6, C7
- **Prevents:** FR71 (xem prompt cuối cùng đã gửi) trở thành công việc đắt và không bao giờ chính xác 100% — mà đó lại là công cụ chẩn đoán duy nhất khi AI không tuân thủ Glossary.
- **Rule:** Smart RAG Injector là một hàm thuần nhận (câu nguồn, scope, Glossary, TM) và trả về **prompt đã lắp hoàn chỉnh**. Lời gọi AI nhận prompt đã lắp làm đầu vào. Không nối chuỗi rải rác ở chỗ gọi.

  🔵 2026-10-27: dịch lô lắp **một** prompt cho cả lượt nhiều câu (AD-60 mục 3). Hàm vẫn thuần; đầu vào là danh sách câu của lượt, cộng khối ngữ cảnh và Glossary/TM quét theo từng câu.

  🔵 2026-11-03: đường dịch một câu nay cũng lắp bằng hàm lắp prompt của lượt, và mọi lượt mang 3 câu đứng ngay trước làm khối ngữ cảnh (AD-65).

### AD-15 — Đúng ba điểm ra mạng trong toàn bộ ứng dụng

- **Binds:** tất cả
- **Prevents:** NFR12 (không telemetry) bị vi phạm vô tình qua crash reporter, thư viện analytics, hoặc một font CDN trong frontend.
- **Rule:** (1) adapter `TranslationProvider`; (2) kiểm tra phiên bản mới (FR111, chỉ kiểm tra và thông báo); (3) `Fetcher` của đường nhập từ URL (FR122, AD-40). **Không có điểm thứ tư.**

  🔵 2026-11-01: dịch nhanh ở điểm (1) được tự chạy cho chữ đang hiện khi người dùng đã bật tuỳ chọn; phạm vi ở AD-64 mục 1.

  🔵 2026-12-07: điểm (2) kiểm, tải và cài bản mới qua `tauri-plugin-updater`, vẫn chỉ theo cú bấm; host đổi từ `api.github.com` sang `github.com` (AD-74, chờ FR111 mới).

  🔵 2026-12-12: thêm điểm (4), đọc giá mô hình từ trang giá của chính hãng theo cú bấm tải danh sách mô hình (AD-75). Câu "không có điểm thứ tư" ở trên hết hiệu lực; số điểm nay là bốn.

  **Cả ba chỉ chạy theo một thao tác người dùng.** Điểm thứ ba mang thêm ràng buộc của NFR19: **không tải nền, không prefetch, không kiểm tra ngầm, không tải lại ảnh đã có** *(khoá so sánh khai ở AD-41)*, và danh sách domain đã gọi phải **xem được trong ứng dụng**. Cưỡng chế ở AD-41.

  CSP của Tauri **giữ nguyên, không nới**: cấm mọi origin từ xa — không CDN, không font ngoài, **không ảnh ngoài**. Mọi tài nguyên frontend đóng gói trong bản cài. Mệnh đề *không ảnh ngoài* chính là lý do FR127 tải ảnh về `.atproj` thay vì giữ link, nên điểm ra mạng thứ ba **củng cố** CSP chứ không xin ngoại lệ khỏi nó.

  > **Điểm thứ ba khác hai điểm kia ở một chỗ:** đích đến của (1) và (2) là **host do ứng dụng biết trước**; đích đến của (3) là **host do người dùng dán vào lúc chạy**. Khác biệt này là toàn bộ lý do AD-41 tồn tại.

### AD-16 — Nội dung nhập từ ngoài không bao giờ render thành HTML

- **Binds:** C8, C1, C2
- **Prevents:** XSS trong một webview có quyền gọi IPC — mối đe doạ thật đứng sau đề xuất tách cửa sổ của research.
- **Rule:** **mọi** nội dung từ ngoài — `.docx`, `.md`, `.txt` từ reviewer, **và HTML tải từ internet (FR122)** — được Rust phân tích thành **mô hình dữ liệu có cấu trúc**; Vue render từ mô hình đó. Không tồn tại đường nào đưa chuỗi từ nguồn ngoài vào `v-html` hoặc tương đương.

  **HTML từ internet là ca nặng nhất và được siết thêm một bậc.** File từ reviewer đến từ một người quen biết; trang web đến từ một host bất kỳ người dùng dán vào. Ba ràng buộc bổ sung:

  1. **Phân tích và bóc chạy trọn ở Rust** (`Extractor`, AD-40). Không byte HTML thô nào đi qua IPC — thứ đi qua IPC là mô hình đã bóc.
  2. **Mô hình nội dung không có nhánh nào mang HTML.** Nó mang đoạn, câu, ảnh, caption — không mang chuỗi đánh dấu. Không có trường nào để một giai đoạn sau nhét HTML vào rồi render.
  3. **Ảnh trong nội dung tham chiếu file trong `assets/`, không bao giờ tham chiếu URL từ xa** — cùng một hàng rào với mệnh đề *không ảnh ngoài* của AD-15, phát biểu ở tầng mô hình dữ liệu.

### AD-17 — Một component Matcher dùng chung

- **Binds:** C3, C4, C5, C6
- **Prevents:** ba lần cài đặt riêng ở ba giai đoạn khác nhau → Glossary bắt được biến thể mà TM không bắt được, không ai biết vì sao.
- **Rule:** FR40 (từ điển), FR51 (Glossary), FR61 (TM) dùng **chung một** component. Tiếng Trung: khớp chính xác + n-gram ký tự, tách từ qua `jieba-rs` khi cần. Tiếng Anh: stemming rồi token n-gram. Giới hạn đã tuyên bố: là stemming, không phải lemmatization (FR40).

  🔵 **Sửa 2026-11-01 (AD-63):** tiếng Trung nay so sau khi gấp phồn/giản ở Glossary (FR51) và ở khớp mờ, Concordance, gợi ý thuật ngữ của TM (FR61), qua cùng một hàm gấp. Điền sẵn FR58 và các đường cố ý nguyên văn liệt kê ở AD-63 mục 5.

  ⚠️ **AD này nói *mọi nơi cần khớp ngôn ngữ dùng chung MỘT cài đặt* — nó KHÔNG nói mọi đường đều phải gọi Matcher.** Đường tra cứu **từ điển** tiếng Anh không gọi, và AD-44 ③ ghi số đo làm lý do: đầu ra stemmer không phải một từ nên nó khớp vào hư không, trong khi corpus từ điển đã có sẵn mọi dạng biến thể làm đầu mục riêng. Glossary (FR51) và TM (FR61) thì **có** — ở đó thuật ngữ do **người dùng tự viết**, corpus không mang tính chất đó, và stemming thật sự đáng tiền. Phân biệt này không nới lỏng AD-17: vẫn **đúng một** cài đặt, chỉ là không phải đường nào cũng là người tiêu thụ nó.

### AD-18 — Một ScopeResolver, ngữ nghĩa khai báo tường minh

- **Binds:** C4, C5, C6, C9
- **Prevents:** FR103 phát biểu chung là *"tầng dự án ghi đè tầng toàn cục"* → mỗi giai đoạn cài lại theo cách hiểu riêng, và TM toàn cục không bao giờ được dùng tới.
- **Rule:** mọi phân giải hai tầng đi qua một component. Ngữ nghĩa khai báo theo từng loại dữ liệu:

  | Loại | Ngữ nghĩa | FR |
  |---|---|---|
  | Glossary | **ghi đè** — tầng Tác phẩm thắng theo từng thuật ngữ | FR46 |
  | Prompt | **ghi đè**, trong từng loại bộ (`translate`, `proofread`) — 🔵 2026-11-04, AD-68 mục 1 | FR69 |
  | Cấu hình AI | **ghi đè** — *theo từng **trường**, không theo cả struct* | FR68 |
  | Translation Memory | **hợp nhất** — trả kết quả cả hai tầng | FR57 |
  | Luật làm sạch khi nhập | **hợp nhất** — luật toàn cục **cộng** luật Tác phẩm cùng áp | FR124 |
  | Quy ước chữ Việt | **ghi đè** theo khoá luật; hàng tầng Tác phẩm có cờ tắt là cách tắt luật Global — 🔵 2026-11-03, AD-67 mục 2 | FR159 |
  | Tên người dịch | **ghi đè** | FR131 |
  | Phím tắt | **chỉ toàn cục** | FR103 |
  | Preset bố cục | **chỉ toàn cục** | FR103 |
  | Lựa chọn ứng dụng (theme, chế độ cuối) | **chỉ toàn cục** | FR103 |

  > **Ngữ nghĩa thứ ba — *chỉ toàn cục*.**
  > FR103 đặt phím tắt và preset bố cục ở tầng Global **và không cho chúng đối ứng ở tầng
  > Tác phẩm**; Khai chúng bằng một trong
  > hai ngữ nghĩa cũ đều sai, và sai **im lặng**: *ghi đè* mở một tầng Tác phẩm mà UX đã
  > cấm, *hợp
  > nhất* thì vô nghĩa. Một tầng Tác phẩm cho các loại này trả lỗi, không bị bỏ qua im
  > lặng — bỏ qua im lặng là cách một tầng bị cấm vẫn được ghi xuống đĩa rồi không bao giờ
  > có tác dụng.
  >
  > **`ngôn ngữ nguồn` KHÔNG phải một loại ở bảng này.** FR103 liệt kê nó ở tầng Tác
  > phẩm, nhưng nó là trường **bất biến** trong `meta.json` — đặt lúc tạo, không đổi được —
  > **không có đối ứng ở tầng Global**, nên không có gì để ghi đè. Nó là thuộc tính của `Work`,
  > không phải cấu hình hai tầng.
  >
  > **Cưỡng chế:** bảng này sống bằng máy ở `src-tauri/src/core/scope/kinds.rs`, sinh từ
  > macro `scope_kinds!` — **không tồn tại cú pháp nào khai được một loại mà không kèm ngữ
  > nghĩa**. `tests/scope_contract.rs::the_semantics_table_matches_ad_18_row_by_row` đối
  > chiếu từng hàng; `tests/scope_boundary.rs` cấm mọi module ngoài `core/scope/**` mang từ
  > vựng phân giải hai tầng.

  > **Vì sao luật làm sạch là *hợp nhất* chứ không *ghi đè*:** rác web chia làm hai loại có vòng đời khác nhau — loại chung cho mọi nguồn (dòng *"nguồn: xxx"*, lời nhắn người đăng) thuộc tầng toàn cục, loại riêng của một site hay một bộ truyện thuộc tầng Tác phẩm. Ngữ nghĩa *ghi đè* buộc người dùng chép lại toàn bộ luật chung vào từng Tác phẩm chỉ để thêm một mẫu riêng. Đây là loại dữ liệu **cộng dồn**, giống TM chứ không giống Glossary.

  **Thứ tự sắp xếp kết quả TM có hai khoá, khai tường minh vì hai chiều này chồng lên nhau:** khoá **chính** là **xuất xứ** (cặp *của tôi* trước, FR118); khoá **phụ** là **tầng** (Tác phẩm trước Global). Xuất xứ thắng vì một cặp TM toàn cục do **chính người dùng** dịch vẫn giống văn phong của họ hơn một cặp Tác phẩm do người khác dịch — mà mục đích của FR70 là học văn phong. Không khai thứ tự này thì Giai đoạn 4 và Giai đoạn 6 sẽ cài lệch nhau.

  🔵 2026-10-13: Tác phẩm bật `tm_only_mine` thì khoá chính chỉ còn một giá trị — cặp người khác bị lọc trước khi xếp hạng, ở một chỗ trong `core/tm` (AD-57). Bảng ngữ nghĩa không thêm hàng.

  Xác nhận segment (FR56) **chỉ** ghi vào TM Tác phẩm. TM toàn cục chỉ nhận qua thao tác chủ động (nhập TMX, hoặc đẩy lên tầng toàn cục).

  → chi tiết & bằng chứng: `spine-evidence.md#AD-18`

  🔵 2026-11-01 (AD-63): `apply_override` vẫn khoá theo `source_term` nguyên văn. Thứ tự tầng ở `resolve_overlaps` chỉ phân xử các lượt khớp cùng span trên kết quả đã phân giải, không phải lượt phân giải thứ hai; mục khớp nguyên văn đứng trước tầng.

### AD-19 — Không tồn tại bước hợp nhất nguồn từ điển

- **Binds:** C3
- **Prevents:** ai đó thêm một bước khử trùng lặp cho gọn UI và làm mất FR31/FR32 — nguyên tắc nền, không phải tuỳ chọn hiển thị.
- **Rule:** đường tra cứu trả về **kết quả theo từng nguồn**, giữ nguyên bất đồng. Trong toàn bộ hệ thống không có hàm nào hợp nhất nghĩa giữa các nguồn. Cột `source` bắt buộc trên mọi bản ghi nghĩa.

### AD-20 — Đề xuất tự động vào bảng chờ, không bao giờ vào Glossary

- **Binds:** C4, C8
- **Prevents:** FR55 (*không cơ chế nào được tự ghi vào Glossary*) thoái hoá thành kỷ luật — đây là trụ định vị #1 phát biểu dưới dạng cấu trúc dữ liệu.
- **Rule:** FR52 (quét khi nhập) và FR54 (thu hoạch từ bản review) ghi vào **bảng chờ riêng**. Chỉ thao tác duyệt của người dùng mới chuyển một mục từ bảng chờ sang Glossary, và mục đó mang trường xuất xứ (FR47).

### AD-21 — Rust không bao giờ trả về văn bản hiển thị

- **Binds:** tất cả
- **Prevents:** NFR16 (*chuỗi giao diện ngoài mã nguồn ngay từ dòng code đầu tiên*) bị thủng ở tầng lỗi — chỗ dễ quên nhất và đắt nhất để sửa sau.
- **Rule:** mọi lỗi và thông báo qua IPC có hình dạng `{ code, message_key, params, retryable }`. Frontend phân giải `message_key` trong file tài nguyên chuỗi. Không có chuỗi tiếng Việt nào trong mã Rust hay mã Vue.
- 🔵 2026-10-27: một ngoại lệ có tên cho câu "`params` không mang câu": tham số `provider_message` của hai họ lỗi AI, xem AD-59.

### AD-22 — Streaming AI qua Channel, không tự kết nối lại

- **Binds:** C6, C7
- **Prevents:** auto-reconnect tạo ra một yêu cầu mới hoàn toàn → với BYOK, người dùng bị tính phí hai lần và nhận về văn bản trùng lặp.
- **Rule:** dùng Tauri Channel API (không dùng event rời) cho luồng token. Không dùng client SSE tự kết nối lại. Đứt luồng là quyết định tường minh của ứng dụng; thử lại **do người dùng chủ động** (FR75). Mọi lời gọi AI huỷ được giữa chừng (FR73).

### AD-23 — Phạm vi filesystem hai tầng, cưỡng chế bởi Tauri

- **Binds:** tất cả
- **Prevents:** *"không ai đọc được tài liệu của bạn"* thoái hoá thành lời hứa thay vì ràng buộc do framework cưỡng chế.
- **Rule:** scope **tĩnh** khai trong capabilities — `$RESOURCE/dict/**` (chỉ đọc), `$RESOURCE/fonts/**` (chỉ đọc, font nhúng), `$APPDATA/**` (đọc + ghi, cho `global.db` và `library-index.db`). Scope **động** cấp lúc chạy chỉ khi người dùng chọn qua hộp thoại — thư mục gốc Library (mặc định `~/Documents/AuraTranslate/`) và đường dẫn export từng lần. Không đường mã nào chạm path ngoài scope.

  **Phạm vi mạng không nằm ở đây và không cưỡng chế được bằng cùng cơ chế** — xem AD-41.
- 🔵 2026-12-07: thư mục gốc Library mặc định thành `~/Documents/ThoiXao/`, `$APPDATA` theo `identifier` `com.ztavi.thoixao`; đường di trú từ hai thư mục cũ là ngoại lệ có tên (AD-73 Rule 7).

### AD-24 — Một cửa sổ OS, ba chế độ

- **Binds:** C1, C2, C8
- **Prevents:** tách cửa sổ để lấy bảo mật là trả bằng chính thứ sản phẩm bán (FR16 — *một cửa sổ thay cho bốn năm cửa sổ*). Mối đe doạ thật đã được AD-15 và AD-16 bịt đúng chỗ.
- **Rule:** Library, Workspace và Chế độ đọc là ba **chế độ** trong cùng một cửa sổ. Review Mode (FR92) là một bố cục dockview, không phải cửa sổ thứ hai.

### AD-25 — Dữ liệu từ điển là artifact có phiên bản và checksum

- **Binds:** C3, C9, C10
- **Prevents:** nguồn thô 1,13 GB hoặc `.db` lọt vào git; đồng thời giữ FR107 (build công khai, kiểm chứng được).
- **Rule:** build tool chạy tay sinh các file `.db` và đẩy lên một GitHub Release riêng có phiên bản. Repo chứa **mã build tool** + `dict-manifest.toml` ghi URL, SHA-256 và phiên bản nguồn thô của từng file. CI tải theo manifest, đối chiếu checksum, rồi đóng gói. **Parser định dạng từ điển chỉ nằm trong build tool, không vào bản phát hành** — nên giấy phép parser không ràng buộc sản phẩm.

- 🔵 2026-11-14: lược đồ lên v4 (`dict_entry.reading_key`, `dict_source.gloss_lang`), release `dict-v4`; `MINIMUM_SCHEMA_VERSION` giữ 3 nên tệp v3 vẫn nạp (AD-69 mục 2).

  → chi tiết & bằng chứng: `spine-evidence.md#AD-25`

### AD-26 — Ba nhánh truy vấn tiếng Trung `[ADOPTED]`

- **Binds:** C3, C1
- **Prevents:** truy vấn 1–2 ký tự trả về rỗng trong 0,01 ms mà **không báo lỗi** — biểu hiện thành *"tra từ không ra kết quả"*, rất khó lần ra nguyên nhân.
- **Rule:** tra chính xác đầu mục → chỉ mục B-tree (đường nóng Auto-Lookup). Chuỗi con 1–2 ký tự → bảng đảo ngược `char_idx`. Chuỗi con 3+ ký tự → FTS5 `trigram`. `LIKE` **cấm** trên đường nóng.

  🔴 **Phạm vi là TIẾNG TRUNG, và mệnh đề này thuộc Rule chứ không chỉ thuộc tiêu đề.** Cả ba nhánh là cơ chế cho chữ Hán; nhánh `char_idx` **không** áp được cho tiếng Anh. Đường tiếng Anh và vị từ điều phối giữa hai đường: **AD-44**.

  → chi tiết & bằng chứng: `spine-evidence.md#AD-26`

### AD-27 — Chỉ mục FTS chính phân biệt dấu `[ADOPTED]`

- **Binds:** C1, C3
- **Prevents:** `unicode61` mặc định gộp `má / ma / mà / mả / mã / mạ` thành một kết quả — lỗi phá vỡ độ chính xác của toàn bộ tìm kiếm trong một công cụ dịch tiếng Việt.
- **Rule:** chỉ mục FTS **chính** dùng `remove_diacritics 0`. Chỉ mục xoá dấu chỉ tồn tại như chỉ mục **phụ** cho chế độ khoan dung (FR9), **không bao giờ là mặc định**. Hệ thống thử chế độ chính xác trước, chỉ nới lỏng khi không có kết quả hoặc người dùng yêu cầu. Chi phí đã biết: ~17 MB mỗi chỉ mục.
- 🔵 2026-10-28: ở tìm kiếm Library, "người dùng yêu cầu" nay là gõ một truy vấn không mang dấu nào, không còn nút chọn (AD-61). Quy tắc chỉ mục chính và phần C3 không đổi.
- 🔵 2026-11-14: Việt→Trung của tra nhanh dùng cùng phép phân loại dấu của AD-61 để chọn `sense_fts` hay `sense_fts_nd`; gõ có dấu thì không tự nới (AD-69 mục 5).

### AD-28 — Tác phẩm mang UUID; Chương và Segment mang id cục bộ

- **Binds:** C1, C9
- **Prevents:** nhân bản một `.atproj` làm hai mục đụng nhau trong chỉ mục Library.
- **Rule:** `work.id` là UUID sinh lúc tạo, lưu trong `meta.json` (vì `library-index.db` tham chiếu xuyên `.atproj`, và người dùng copy `.atproj` sang máy khác — FR97). `chapter.id` và `segment.id` là số nguyên **cục bộ** trong `project.db`. Indexer phải phát hiện và cảnh báo hai Tác phẩm trùng UUID (FR99).

### AD-29 — Khoá API chỉ tồn tại trong Rust

- **Binds:** C6
- **Prevents:** một bề mặt tấn công tự tạo ra; vi phạm NFR11/FR67.
- **Rule:** dùng crate `keyring` **trực tiếp trong Rust**, không dùng `tauri-plugin-keyring` — một Tauri plugin tồn tại để phơi API ra JavaScript, đúng thứ NFR11 cấm. Khoá không bao giờ đi qua IPC. Frontend chỉ biết trạng thái *"đã cấu hình / chưa cấu hình"* và nhận token đang stream.
- 🔵 2026-12-06: "đã cấu hình" hỏi sự tồn tại của mục qua `keyring_core::Entry::search`, không đọc bí mật (AD-72).
- 🔵 2026-12-07: service keychain là `com.ztavi.thoixao`; mục của service cũ `com.auratranslate.desktop` được chuyển ở lượt đọc khoá đầu tiên (AD-73 Rule 4).

### AD-30 — Lược đồ có phiên bản; mở tiến, không bao giờ mở lùi

- **Binds:** C9, C1, tất cả
- **Prevents:** trụ định vị #3 (*dữ liệu phải sống lâu hơn phần mềm*) chết ở đúng chỗ nó được kiểm chứng. Một `.atproj` sống qua bảy giai đoạn xây dựng và hai đến ba năm; FR97 hứa copy sang máy khác mở được — nhưng máy đó chạy bản khác. Không có quy tắc, mỗi giai đoạn sẽ đổi lược đồ theo cách riêng và làm hỏng dữ liệu cũ **im lặng**.
- **Rule:** 🔵 2026-11-01: `quick-translation.db` (AD-64) ngoài luật này, lệch phiên bản thì xoá rồi dựng lại như `library-index.db`.

  `meta.json`, `project.db` và `global.db` mỗi cái mang một số **phiên bản lược đồ**. Khi mở, ứng dụng chạy các bước di trú **chỉ tiến** cho tới phiên bản hiện tại, trong một giao dịch, sau khi đã sao lưu. Gặp phiên bản **mới hơn** ứng dụng thì **từ chối mở** và báo rõ, không bao giờ ghi vào. `library-index.db` không di trú — xoá và dựng lại (AD-8).

### AD-31 — Vòng đời trạng thái segment là một máy trạng thái tường minh

- **Binds:** C2, C5, C7, C9
- **Prevents:** hai hố thật. (1) Nếu mỗi lần auto-save đều tạo một `SegmentVersion`, gõ một giờ sinh hàng trăm phiên bản và FR101 thành vô dụng; nếu không bao giờ tạo thì FR101 không có gì để khôi phục. (2) Nếu sửa văn bản của một segment **đã xác nhận** mà nó vẫn ở trạng thái đã xác nhận, thì không lần xác nhận nào nữa xảy ra và **cặp TM mới không bao giờ được ghi** (AD-6 nói ghi thêm, nhưng không nói cái gì kích hoạt).
- **Rule:**

  | Sự kiện | Trạng thái | `SegmentVersion` |
  |---|---|---|
  | Auto-save (FR100) | không đổi | **không** tạo |
  | Xác nhận segment (FR24) | → đã xác nhận | **tạo một** phiên bản |
  | Sửa văn bản của segment đã xác nhận | → **chưa xác nhận** | không tạo |
  | Điền sẵn từ TM khớp 100% (FR58) | chưa xác nhận, gắn nhãn *gợi ý* | không tạo |
  | Chấp nhận thay đổi từ Review Mode (FR94) | → chưa xác nhận | không tạo |
  | Về hưu do gộp/tách (AD-5) | về hưu | không tạo |
  | Nhận thay quy ước chữ Việt trên segment đã xác nhận (FR159) | **giữ** đã xác nhận, ghi thêm một cặp TM | **tạo một** phiên bản — 🔵 2026-11-03: ngoại lệ có tên, AD-67 mục 7 |

  **Xuất xứ (FR117) ghi cùng lúc với cặp TM, tại đúng chuyển tiếp sang đã xác nhận:**

  | Trạng thái văn bản đích lúc xác nhận | Xuất xứ ghi vào segment và vào cặp TM |
  |---|---|
  | Khác bản lúc nạp segment | **tôi dịch** |
  | Y hệt bản lúc nạp segment | **người khác dịch** hoặc **nhập từ tài liệu song ngữ**, giữ nguyên xuất xứ nạp vào |

  🔵 2026-10-01: *"bản lúc nạp segment"* là cột `baseline_target_text` và *"xuất xứ nạp vào"* là cột `baseline_translation_origin`, cả hai lưu trên `segment` (AD-47 ①, AD-50); bảng trên giữ nguyên chữ.

  **Hợp đồng phụ bắt buộc:** hệ thống so **văn bản đích hiện tại với bản lúc nạp segment**, không dùng cờ *dirty*. Hai cách này cho kết quả khác nhau ở ca người dùng gõ rồi hoàn tác về nguyên trạng — cờ dirty nói *đã sửa*, so sánh văn bản nói *không đổi*, và so sánh văn bản mới đúng ý nghĩa "câu này là chữ của ai".

  Cặp TM (FR56) ghi **đúng tại chuyển tiếp sang đã xác nhận**, không ở chỗ nào khác.

### AD-32 — Gộp/tách Chương giữ nguyên segment

- **Binds:** C1, C2, C5, C9
- **Prevents:** FR15 (gộp/tách Chương) được cài như "tạo lại segment", phá sạch lịch sử phiên bản và trạng thái xác nhận của những Chương đã dịch xong — trong khi FR15 chỉ là thao tác **tổ chức**.
- **Rule:** gộp hoặc tách Chương **chỉ** đổi `chapter_id` và `ord` của các segment liên quan. `segment.id`, lịch sử phiên bản, trạng thái xác nhận và mọi dữ liệu gắn theo segment **giữ nguyên**. Đây là điểm khác biệt cố ý so với AD-5: gộp/tách *segment* đổi ranh giới văn bản nên phải về hưu; gộp/tách *Chương* không đụng tới văn bản của segment nào.

### AD-33 — `meta.json` là bản cache dẫn xuất, một đường ghi

- **Binds:** C1, C9
- **Prevents:** hai chủ sở hữu cho cùng một dữ liệu. Tiến độ (FR7) suy ra từ trạng thái các Chương trong `project.db`, nhưng `meta.json` giữ một bản cho Library đọc nhanh (AD-9) — nếu để ngỏ, Library sẽ hiện tiến độ cũ và không ai biết bản nào đúng.
- **Rule:** `meta.json` là **dẫn xuất từ `project.db`**, dựng lại được hoàn toàn. Nó được ghi bởi **chính** `store::Writer` của Tác phẩm đó, trong cùng thao tác logic với thay đổi sinh ra nó. Không thành phần nào khác ghi vào `meta.json`, và không thành phần nào coi `meta.json` là nguồn sự thật.

### AD-34 — Sàn khả năng tiếp cận là cấu trúc, không phải kỷ luật

- **Binds:** C1, C2, C8, toàn bộ frontend
- **Prevents:** NFR17 thoái hoá thành kỷ luật cá nhân qua bảy giai đoạn xây dựng — đúng cách AD-13 phải cưỡng chế FR77 và AD-21 phải cưỡng chế NFR16. Lỗi loại này chỉ lộ ra khi có người thử dùng bằng bàn phím, và tới lúc đó đã quá muộn để sửa rẻ.
- **Rule:**
  1. **Mọi thao tác đi qua một `CommandRegistry` duy nhất.** Handler chuột chỉ được `dispatch` một command đã đăng ký, không được tự cài đặt thao tác tại chỗ. Nhờ vậy "thao tác nào chưa gán được phím" trở thành câu hỏi **liệt kê được tự động**, và FR22 (phím tắt cấu hình lại được) là hệ quả của cấu trúc thay vì một danh sách phải bảo trì tay.
     🔵 2026-10-30: chiều ngược lại, mọi command là chức năng độc lập phải có một điểm chuột, do AD-62 giữ.
  2. **Mỗi chế độ và mỗi panel khai báo điểm vào focus.** Chuyển panel trong dockview phải **dời focus DOM tường minh**; không chế độ nào được để focus rơi về `body`.
  3. **Màu chỉ đến từ bộ token đã kiểm tương phản** ở cả hai theme. Cấm giá trị màu viết thẳng trong component — cùng hình dạng với AD-21: thứ cần kiểm tra tập trung thì không được rải rác.

  Command id dùng **khoá chấm có tiền tố miền**, cùng hình dạng với khoá chuỗi i18n (`lookup.search_selection`, `review.accept_change`) — hai giai đoạn cách nhau nhiều tháng đăng ký trùng id trần sẽ ghi đè nhau âm thầm.

  Trình đọc màn hình **ngoài phạm vi v1** (PRD §3.2). AD này không đòi ARIA đầy đủ; nó chỉ bảo đảm sàn bàn phím và tương phản không thể bị đánh mất trong im lặng.

### AD-35 — Hợp đồng flush của Editor

- **Binds:** C2, C9
- **Prevents:** AD-1 cho phép văn bản đang gõ là state cục bộ frontend nhưng **không định nghĩa nhịp flush**. Giai đoạn 2 dựng Editor và chọn debounce thuần — mà **debounce thuần bị reset bởi mỗi phím gõ nên không bao giờ kích hoạt khi người dùng gõ liên tục**, mất không giới hạn công việc trong khi vẫn "đúng đặc tả auto-save". NFR18 chết ở đúng chỗ không ai nhìn.
- **Rule:** văn bản Editor flush xuống Rust khi: (a) người dùng **ngừng gõ khoảng 2 giây**; (b) **trần cứng 5 giây** kể từ lần flush trước — **đồng hồ trần không được reset bởi phím gõ**; (c) xác nhận segment; (d) rời segment; (e) đóng Tác phẩm hoặc thoát ứng dụng. Flush đi qua **đúng `store::Writer` nối tiếp của AD-11**, không mở kết nối riêng. Một flush chỉ được coi là xong **sau khi đã ghi vào WAL** — nếu chỉ vào hàng đợi trong bộ nhớ thì ngưỡng 5 giây của NFR18 không bảo đảm gì. Không tạo `SegmentVersion` (AD-31).

  **Thao tác rời rạc ghi ngay, không đi qua bộ đệm gõ:** chấp nhận thay đổi từ Review Mode (FR94) và điền sẵn từ TM khớp 100% (FR58) là **một hành động dứt khoát của người dùng**, không phải văn bản đang soạn — định tuyến chúng qua bộ đệm gõ sẽ khiến một thao tác đã hoàn tất nằm chờ tới 5 giây và biến mất nếu app sập, dù người dùng thấy nó đã xong trên màn hình.

### AD-36 — Vòng đời mục Glossary ba trạng thái; chỉ trạng thái cuối được chèn vào prompt

- **Binds:** C4, C6, C3
- **Prevents:** (1) một giai đoạn sau truy vấn thẳng bảng Glossary rồi chèn cả mục *chờ chốt* vào prompt — FR70 gửi đi một trường trống, và tệ hơn là gợi ý cho mô hình rằng thuật ngữ đó **không có** bản dịch quy ước; (2) âm Hán Việt bị cài lại lần thứ hai bên trong `glossary/` thay vì đọc qua cổng `DictionarySource`, sinh hai nguồn sự thật cho cùng một dữ kiện.
- **Rule:** ba trạng thái, một chiều: **ứng viên** (bảng chờ riêng, AD-20) → **chờ chốt bản dịch** (FR114) → **đã chốt**. Trường bản dịch **nullable** cho tới khi chốt.

  🔵 2026-10-13: *một chiều* có đúng một ngoại lệ — lệnh gỡ chốt, chỉ trên mục mà lượt chốt FR114 đưa lên đã chốt, khoá bằng cột `pending_confirmed_at` và trigger ở cả hai kho (AD-54).

  `glossary/` phơi ra **đúng một** truy vấn trả về mục **đủ điều kiện chèn**; `ai/` không có đường nào khác chạm dữ liệu Glossary. Điều kiện chèn nằm ở `glossary/` — nơi sở hữu dữ liệu — chứ không nằm ở chỗ gọi.

  Âm Hán Việt cho đề xuất bản dịch (FR113) đọc **qua cổng `DictionarySource`**, không cài lại. Thêm cạnh `glossary/ → dict/` vào đồ thị phụ thuộc; không tạo chu trình.

  🔵 2026-11-03: truy vấn mục đủ điều kiện chèn trả thêm `note`, và mục được chèn mang ghi chú của nó vào prompt (AD-66).

### AD-37 — Cấu trúc đoạn là dữ liệu được lưu, không phải thứ suy ra lúc xuất

- **Binds:** C1, C2, C8, C9
- **Prevents:** FR121 hứa hai ô của bảng giữ **đúng số lần xuống đoạn như nhau**, nhưng không có gì trong mô hình dữ liệu biết đoạn nằm ở đâu — segment là câu. Giai đoạn 5 sẽ tự đoán ranh giới đoạn từ văn bản gốc lúc xuất, và cột phải **không có văn bản gốc để đoán** nên phải suy ngược qua segment bằng một quy tắc thứ hai. Hai quy tắc đoán trên cùng một Chương cho ra số đoạn lệch nhau, và nghiệm thu của FR121 hỏng ở chỗ không ai nhìn. Đồng thời một lần cải thiện quy tắc đoán sẽ **đổi im lặng** kết quả xuất của mọi Chương cũ — đúng loại hành vi AD-4 tồn tại để cấm.
- **Rule:** `SEGMENT` mang **cờ kết đoạn**, tính lúc nhập **cùng lượt** với ranh giới câu và **lưu xuống** `.atproj`. Không đường mã nào suy ra đoạn từ nội dung lúc xuất, lúc nạp hay lúc render.

  **Một cờ duy nhất dùng chung cho cả nguyên văn và bản dịch.** Đây là thứ làm cho lời hứa của FR121 đúng **theo định nghĩa** thay vì nhờ hai đường mã tình cờ đồng ý với nhau.

  Đường nhập song ngữ (FR115) lấy cờ từ **ranh giới hàng** của bảng nguồn, không đoán lại từ nội dung — nhất quán với AD-4, vốn đã cho đường này tính ranh giới ở cả hai phía cùng lúc.

  Cờ mô tả *"sau câu này là xuống dòng"*. Ba ca biên phải khai, vì cả ba đều là chỗ hai giai đoạn chọn khác nhau mà vẫn tin mình đúng:

  | Ca | Cờ đi đâu |
  |---|---|
  | **Gộp** segment (AD-5) | Theo **câu cuối** của nhóm gộp. Chỗ xuống dòng cũ nay nằm giữa câu mới nên nó mất thật; giữ lại sẽ sinh đoạn rỗng lúc xuất |
  | **Tách** segment (AD-5) | Theo **mảnh cuối**; mọi mảnh trước nhận cờ **tắt**. Một đoạn tách làm ba câu vẫn là một đoạn |
  | **Segment cuối Chương** | Cờ **tắt**, luôn luôn. Đoạn cuối kết thúc vì hết Chương, không vì một lần xuống dòng. Không khai điều này thì một giai đoạn sẽ bật cờ và mỗi Chương xuất ra thừa một dòng trống ở cuối — nhân với 2000 Chương |

### AD-38 — Nhập `.docx` phân biệt hai hình dạng bảng trước khi chạy alignment

- **Binds:** C8
- **Prevents:** bản `.docx` một khối (FR121) và bản `.docx` theo segment (FR87) **cùng phần mở rộng, cùng là bảng hai cột**. Xuất một khối để đăng bài rồi vài tháng sau kéo lại vào app: FR91 chạy alignment trên một hàng chứa hàng trăm câu và **ghi đè cả Chương đã xác nhận bằng một khối văn bản duy nhất** — không báo lỗi, vì đó vẫn là một bảng hai cột hợp lệ. Hỏng dữ liệu im lặng, không phải bất tiện.
- **Rule:** kiểm hình dạng là **cổng vào** của đường nhập `.docx` trong `core/export/` — module sở hữu cả phân tích `.docx` lẫn alignment — chạy ở Rust **trước** alignment và trước **mọi** lệnh ghi. Bảng có **đúng một hàng** *và* ô chứa **nhiều hơn một đoạn** → **từ chối** kèm câu giải thích rằng đây là bản dành cho đăng bài và không nhập lại được; không chạy alignment, không ghi gì. Mọi hình dạng khác đi tiếp qua FR91.

  Nhận dạng bằng **hình dạng**, không bằng metadata hay tên file: file do người khác tạo không mang dấu của ta, và tên file thì ai cũng đổi được.

  **Ca sót lại, chấp nhận có ý thức:** Chương ngắn chỉ có **một đoạn** nhưng nhiều câu — hai hình dạng không phân biệt được. Hẹp hơn hẳn ca gốc và hậu quả nhẹ vì đúng là một đoạn thật.

  🔵 2026-12-24: đường nhập bản reviewer có thêm một phép từ chối, đứng trước phép kiểm hình dạng (FR152, Story 12.17, Ice chọn 2026-10-16).
  - **Vì sao:** số câu `[n]` và dòng *câu chưa xác nhận* ghép thẳng vào chữ trong ô. Bảng vẫn đúng hình dạng hai cột nên phép kiểm hình dạng cho qua: cột trái không còn khớp nguyên văn, và chữ ghép ở cột phải bị đọc như chữ của bản dịch, không báo lỗi.
  - **Bên xuất:** bật số câu hoặc dấu chưa xác nhận thì tệp mang dấu máy đọc được: thuộc tính tuỳ chỉnh `aura.export_annotated` = `1` trong `.docx`, dòng đầu `<!-- aura:export-annotated -->` trong `.md`. Chỉ kèm phụ lục thuật ngữ thì không ghi dấu, và tệp vẫn nhập lại được. `.txt` không có đường nhập lại nên không mang dấu. Tuỳ chọn xuất nào về sau chèn chữ vào ô nguyên văn hay ô bản dịch của bản nhập lại được cũng phải bật dấu này.
  - **Bên nhập:** gặp dấu ⇒ `export.annotated_copy_not_reimportable`, trước alignment, không ghi gì. Không đoán từ tiền tố `[n]` trong chữ.
  - **Quan hệ với luật hình dạng:** dấu chỉ dùng để từ chối. Tệp không có dấu không được coi là an toàn, vẫn qua phép kiểm hình dạng như cũ; câu *"không bằng metadata"* ở trên giữ nguyên cho việc nhận ra bản một khối.
  - **Ca sót lại:** chép nội dung sang tệp mới, hoặc lưu bằng trình soạn không giữ thuộc tính tuỳ chỉnh, làm mất dấu. Chưa đo Word và LibreOffice có giữ thuộc tính đó khi lưu hay không.

### AD-39 — Đường nhập là một pipeline có thứ tự cố định, dùng chung cho mọi nguồn

- **Binds:** C1, C2, C9
- **Prevents:** FR126 (bảng mã), FR125 (chuẩn hoá đoạn) và **tách Chương theo mẫu phân tách** (FR14) đều phải chạy **trước** bước tính ranh giới segment, mà AD-4 lại nói ranh giới tính **một lần** lúc nhập rồi **lưu xuống**. Một giai đoạn đặt chuẩn hoá *sau* bước tách, hoặc cài nó thành lớp hiển thị, thì ranh giới đã lưu không khớp thứ người dùng nhìn thấy — và **không có gì báo**. Đồng thời ngăn ba đường nhập (file, URL, song ngữ) mỗi đường tự chọn một thứ tự riêng.

  **Ca hỏng cụ thể nhất, và là ca dễ viết test nhất:** một giai đoạn đặt bước **tách Chương trước bước giải mã bảng mã**. Mẫu phân tách khi đó chạy trên chữ rác, không khớp gì, và cả file 40 MB ra **đúng một Chương**. Không lỗi nào được ném; màn xem trước hiện *"đã nhận ra 1 Chương"* và người dùng không có đường nào lần ra nguyên nhân. Đây **chính là** lỗi thất bại im lặng mà FR126 tồn tại để chặn — để hở nó trong chuỗi này là AD-39 tự mâu thuẫn với lý do nó ra đời.
- **Rule:** **một** chuỗi duy nhất, cùng thứ tự cho mọi nguồn:

  ```text
  byte thô
    → giải mã bảng mã            (FR126 — nguồn KHÔNG mang khai báo bảng mã)
    → bóc nội dung chính         (FR123 — chỉ nguồn là trang web)
    → làm sạch theo luật         (FR124 — mọi nguồn)
    → chuẩn hoá đoạn & khoảng trắng  (FR125 — mọi nguồn)
    → TÁCH CHƯƠNG theo mẫu phân tách (FR14 — chỉ nguồn đến thành MỘT dòng chưa chia Chương)
    → XEM TRƯỚC + sửa tay        (FR14, FR115, FR123, FR126)
    → tách segment + cờ kết đoạn (AD-4, AD-37)
    → ghi xuống .atproj          (AD-11)
  ```

  Các đường nhập chỉ khác nhau ở **bước đầu vào** và ở việc **bỏ qua** bước không áp dụng — không đường nào **đổi thứ tự** hay chèn bước sau lệnh ghi.

  **Điều kiện áp dụng của bước tách Chương phát biểu theo *hình dạng đầu vào*, không theo danh sách đường nhập** — danh sách sẽ sai ngay khi có đường thứ tư, hình dạng thì đúng mãi:

  | Đầu vào đến dưới dạng | Tách Chương |
  |---|---|
  | **Một dòng văn bản chưa chia Chương** — file `.txt`/`.md`/`.docx`, văn bản dán tay | **Có.** Đây là FR14 |
  | **Đã một đơn vị một Chương** — mỗi link trong danh sách của FR122 | **Không.** Một link đã là một Chương |

  > **Đường song ngữ (FR115) rơi vào hàng trên theo đúng tiêu chí hình dạng** — một file `.docx` hai cột chứa cả bộ truyện cũng đến thành một dòng chưa chia Chương. **Mẫu phân tách áp lên cột nguồn**: đầu Chương ở cột gốc mang dạng ổn định máy khớp được, còn cột đích do người khác dịch nên có thể ghi khác đi hoặc bỏ hẳn dòng tiêu đề.

  🔵 **2026-11-15 (Ice ký):** một `.docx` có thể là văn bản (FR13) hoặc bảng song ngữ (FR115). **Chọn giữa hai hình dạng là việc của bước đầu vào**, không phải một đường nhập mới.

  - **Rust dò từ nội dung, trong một hàm**, trên kết quả `read_docx` đã đọc một lần. Có bảng cấp cao rộng từ hai cột thì ra `PipelineShape::BilingualTables`; không có thì ra `Blob`, không ném lỗi. Ngưỡng dò (một bảng nhỏ trong tiểu thuyết vẫn là văn bản) do story quyết.
  - **Webview không chọn hình dạng của `.docx`.** Mở xem trước một `.docx` là một lời gọi; phản hồi mang hình dạng Rust đã chọn cùng bản xem trước của hình dạng đó, và webview mở màn xem trước theo hình dạng trong phản hồi, cùng khuôn cờ `already_chaptered`. Đuôi tệp chỉ dùng để quyết khi nó không mơ hồ: `.csv`/`.tsv` luôn là song ngữ, `.txt`/`.md` luôn là văn bản.
  - **Luật một lượt một loại tệp dùng hình dạng Rust trả**, sau dò và sau ghi đè. Một lượt nhiều tệp lẫn hình dạng thì Rust từ chối bằng lỗi có kiểu, không mở màn xem trước.
  - **Người dùng ghi đè ở màn xem trước.** Rust dựng lại chuỗi từ bước một, trong bộ nhớ, như khi đổi bảng mã, và trước khi có segment nào. Ghi đè chỉ đổi bước đầu vào, không đổi thứ tự. `PendingImportSourceState` là nơi duy nhất giữ nguồn của lượt nhập: bước đầu vào cất vào đó đủ để dựng hình dạng còn lại, và ghi đè không đọc lại đường dẫn tệp.

  **Tách Chương và tách segment là hai bước khác nhau, và chúng nằm hai phía của màn xem trước** — khác đơn vị (Chương và câu), khác điều kiện áp dụng, khác quyền của người dùng. Người dùng **sửa được mẫu phân tách** ngay trên màn xem trước và thấy kết quả tách Chương đổi theo; người dùng **không sửa ranh giới câu** ở đó. Gộp hai bước làm một sẽ hoặc mất đường sửa mẫu, hoặc mở một đường sửa ranh giới câu mà AD-4 không cho phép.

  **Chuỗi này sống ở `core/segment/`**, module vốn đã sở hữu tách/gộp/về hưu (AD-3, AD-4, AD-5). Các module nguồn — `webimport/` cho URL (AD-40), `export/` cho `.docx` (AD-38), đọc file thuần cho `.txt`/`.md` — chỉ **cung cấp bước đầu vào** rồi trao lại; không module nào giữ bản sao của các bước dùng chung. Hai bản cài đặt của chuỗi này là hai kết quả chuẩn hoá trên cùng một văn bản, và vi phạm luôn AD-1.

  **Bước giải mã bảng mã áp cho nguồn không tự khai bảng mã** — `.txt`, `.md`, và phản hồi HTTP (nơi khai báo có thể sai hoặc vắng). `.docx` **bỏ qua bước này**: nó là zip chứa XML đã khai encoding, chạy bộ dò thống kê trên byte zip cho ra kết quả vô nghĩa.

  **Màn xem trước luôn hiển thị kết quả sau toàn bộ chuỗi**, không phải sau một bước giữa chừng. Đây là điều kiện để nghiệm thu FR126 (*sửa bảng mã mà không phải nhập lại từ đầu*) có nghĩa: đổi bảng mã chạy lại chuỗi từ bước một, trong bộ nhớ, **trước khi** có bất kỳ segment nào tồn tại.

  Hệ quả cho FR116: thao tác nối câu lúc nhập song ngữ nằm **trong bước xem trước**, đúng như AD-5 đã khai — chưa có segment nào để cho về hưu.

  → chi tiết & bằng chứng: `spine-evidence.md#AD-39`

### AD-40 — `Fetcher` và `Extractor` tách rời; không nâng thành cổng thứ tư

- **Binds:** C1
- **Prevents:** hai thứ trái ngược nhau. **(a)** Gộp HTTP với phân tích HTML thành một khối → khi bộ đọc riêng theo site xuất hiện thì phải gỡ dính trước khi thêm được gì, và điểm ra mạng của AD-15 nằm lẫn trong một module cũng phân tích HTML nên NFR19 không kiểm chứng được bằng test. **(b)** Nâng ngay thành port thứ tư → AD-2 vừa tuyên *"đúng ba cổng, không hơn"* đã lên bốn, và lên vì một thứ v1 tuyên bố **không làm** (FR123: không có bộ đọc riêng theo site).
- **Rule:** hai module Rust thường trong `core/webimport/`, **không trait hoá**:

  | Module | Trách nhiệm | Số cài đặt |
  |---|---|---|
  | `Fetcher` | URL → byte + `content-type` + charset khai báo | **Đúng một, mãi mãi.** Đây là điểm ra mạng thứ ba của AD-15 và là chỗ duy nhất AD-41 phải canh |
  | `Extractor` | byte → **mô hình nội dung có cấu trúc** | **Điểm mở rộng đã đặt tên.** v1 có đúng một cài đặt dùng chung (FR123) |

  `Fetcher` **không bao giờ** phân tích nội dung; `Extractor` **không bao giờ** chạm mạng. Ranh giới này là thứ làm NFR19 nghiệm thu được: mọi lời gọi mạng nằm trong một module không biết gì về HTML.

  🔵 2026-12-12: đọc giá mô hình không đi qua `Fetcher`; nó có module riêng `core/ai/pricefetch/` cùng khuôn tách mạng/phân tích (AD-75).

  **Khi bộ đọc riêng theo site xuất hiện**, nó thay `Extractor` tại chỗ. **Chỉ lúc đó** mới xét nâng `Extractor` thành cổng thứ tư, theo đúng thủ tục AD-2 — không xét trước.

  > Ba cổng hiện có mỗi cái biến **một FR khó** thành hệ quả cấu trúc: FR36 (gỡ lớp), FR77 (chạy không cần AI), FR96–FR98 (nguồn sự thật). Một cổng thứ tư hôm nay không phục vụ FR nào đang tồn tại. Đó là lý do nó chưa được dựng, chứ không phải vì nó sai về nguyên tắc.

### AD-41 — Phạm vi mạng cưỡng chế ở tầng ứng dụng, và yếu hơn phạm vi filesystem

- **Binds:** C1, C9, C10
- **Prevents:** NFR19 thoái hoá thành lời hứa; và tệ hơn — người ta tưởng nó **cứng ngang** AD-23 rồi thôi không viết test.
- **Rule:** allowlist sống **đúng một lần nhập**; hết lần nhập thì hết hiệu lực. `Fetcher` từ chối mọi host ngoài allowlist, **kể cả khi gặp chuyển hướng**. Mọi lời gọi ghi `(thời điểm, domain, tầng, kết quả)` vào một nhật ký **người dùng xem được trong ứng dụng** (NFR19).

  **Allowlist có hai tầng, và phải phân biệt được với nhau:**

  | Tầng | Nguồn | Cho phép tải gì |
  |---|---|---|
  | **Tầng 1 — người dùng cấp** | Host của các link trong danh sách vừa dán | Tài liệu |
  | **Tầng 2 — dẫn xuất** | Host của tài nguyên **được tham chiếu từ trang đã tải ở tầng 1**, trong **cùng lần nhập** | **Chỉ ảnh.** Không bao giờ tài liệu |

  > **Vì sao bắt buộc có tầng 2:** bài ở `example.com` nhưng ảnh nằm ở `cdn.example.net` hoặc một CDN ảnh dùng chung. Chỉ có tầng 1 thì FR127 **hỏng trên phần lớn website thật** — và hỏng im lặng, vì Chương nhập vào trông bình thường, chỉ thiếu ảnh.
  >
  > **Vì sao tầng 2 không được tải tài liệu:** đó là ranh giới giữa *"lấy tài nguyên của trang bạn đã chọn"* và *"tự đi tìm nội dung"* — thứ FR122 cấm tuyệt đối. Tầng 2 hiện trong nhật ký **dưới nhãn riêng** để người dùng thấy được nó đã mở tới đâu.

  **Không tải lại ảnh đã có**, so theo `source_url` **trong phạm vi cùng một Tác phẩm**. Băm nội dung là tối ưu lưu trữ, không phải điều kiện tải — hai bản cài dùng hai khoá khác nhau sẽ cho số lời gọi mạng khác nhau, và bộ test dưới đây mất tính xác định.

  **Nói thẳng chỗ yếu, vì giấu nó mới nguy hiểm:** capabilities của Tauri là khai báo **tĩnh lúc build**, nên **không diễn đạt được** *"chỉ các domain trong danh sách vừa dán lúc chạy"*. AD-23 được framework cưỡng chế; AD-41 **không** — nó là hàng rào trong mã ứng dụng. Hệ quả bắt buộc: **AD-41 phải có bộ test riêng** — từ chối host ngoài hai tầng; từ chối chuyển hướng ra ngoài; từ chối tài liệu ở tầng 2; không lời gọi nào khi người dùng không bấm — vì không có framework nào bắt lỗi thay.

  Ràng buộc *không tự đi tìm link* của FR122 là thứ khiến hàng rào này khả thi: tầng 1 **hữu hạn và biết trước** ngay khi người dùng bấm, và tầng 2 chỉ mở ra từ những trang tầng 1 đã tải.

### AD-42 — Caption và alt-text là hai `Segment` khác vai, không phải trường của `ASSET`

- **Binds:** C1, C2, C8
- **Prevents:** một giai đoạn mô hình hoá caption thành **cột text trên `ASSET`** vì rẻ hơn, giai đoạn khác thành `Segment`. Cột text **không tham gia** Translation Memory, Glossary hay luồng xác nhận — nên FR129 hỏng **im lặng**, đúng ở chỗ không ai nhìn: caption vẫn hiện ra, vẫn dịch được bằng tay, chỉ là không bao giờ vào TM.
- **Rule:** cả alt-text lẫn caption là `Segment` bình thường mang thêm một trường **vai** (`alt` \| `caption`). Cả hai tham gia TM, Glossary và luồng xác nhận như mọi segment khác.

  **`ASSET` mang neo vị trí của chính nó trong Chương** — độc lập với việc có hay không có segment đi kèm. Segment alt và caption **treo vào neo đó**:

  | Vai | Vị trí | Vì sao |
  |---|---|---|
  | `alt` | tại neo của ảnh | Quy ước cũ (FR42–FR44), nay phát biểu theo neo thay vì theo `ord` trần |
  | `caption` | ngay sau neo của ảnh | Caption là chữ người đọc **nhìn thấy dưới ảnh** — thứ tự đọc phải đúng ở cả Chế độ đọc lẫn khi xuất |

  > **Vì sao neo phải ở `ASSET` chứ không ở segment alt-text:** ảnh trên web **thường không có thuộc tính `alt`**. Quy ước cũ giả định *ảnh nào cũng có alt-text* nên để segment alt giữ vị trí — giả định đó đứng được khi mọi ảnh đến từ `.docx` của người dùng, và **gãy ngay khi nhập từ web**. Không có neo riêng thì một ảnh không alt không caption sẽ mất vị trí, và FR42 với FR43 hỏng ở đúng chỗ không ai kiểm.

  Một ảnh có **nhiều nhất một** segment mỗi vai. Ảnh không có caption thì **không sinh segment rỗng** — segment rỗng sẽ trôi vào TM và vào bộ đếm tiến độ.

### AD-43 — Xuất xứ là dữ liệu ở `CHAPTER`; khối ghi nguồn dựng lúc xuất

- **Binds:** C1, C8, C9
- **Prevents:** lưu sẵn **chuỗi ghi nguồn đã định dạng** thì sửa một trường ở FR128 không lan sang bản xuất kế tiếp, và cùng một dữ kiện có hai nguồn sự thật. Cùng loại lỗi mà AD-33 đã bịt cho `meta.json`.
- **Rule:** bốn trường xuất xứ của FR128 là **dữ liệu trên `CHAPTER`** trong `project.db` — nguồn sự thật duy nhất. Khối ghi nguồn của FR131 **dựng lúc xuất** từ bốn trường đó cộng tên người dịch (cấu hình toàn cục, qua `ScopeResolver` theo AD-18). Không lưu chuỗi đã định dạng ở bất kỳ đâu.

  **Đường xuất kiểm trước, không bỏ qua trong im lặng.** Khi FR130 chọn *theo link gốc*, đường xuất phải **quét phạm vi xuất trước** và **liệt kê ảnh không có `source_url`**. Không đường mã nào được bỏ ảnh thiếu URL mà không báo — cùng hạng ràng buộc với *"không nhập lại được"* của FR121 và cảnh báo câu chưa xác nhận: thông tin xuất hiện **lúc chọn**, không nằm trong tài liệu hướng dẫn.

### AD-44 — Đường tra cứu tiếng Anh: điều phối theo **hình dạng truy vấn**, và khoá chữ hoa **thay cho** stemming

- **Binds:** C3, C4, C1
- **Prevents:** năm cách tách rời nhau để đường tiếng Anh hỏng, và **cả năm đều cho một lượt CI xanh**.
  1. **AD-26 bị đọc như thể áp cho mọi ngôn ngữ.** Tiêu đề nó nói *"tiếng Trung"*, thân Rule thì không — nên một giai đoạn sẽ cho tiếng Anh đi qua `char_idx`. Truy vấn 1–2 ký tự trả rỗng trong 0,01 ms, không lỗi nào được ném — **đúng lớp lỗi AD-26 ra đời để chặn, tái sinh ở ngôn ngữ khác**.
  2. **Điều phối theo ngôn ngữ của Tác phẩm.** Bôi đen `API` trong một truyện tiếng Trung ⇒ lọc `lang='zh'` ⇒ **0 hàng**, dù mục `API` có thật ở `lang='en'`. Rỗng im lặng, sinh ra bởi chính hàng rào chống rỗng im lặng.
  3. **Chữ HOA.** `headword = 'running'` ⇒ **1** hàng; `headword = 'Running'` ⇒ **0**. Bôi đen một từ ở **đầu câu** là thao tác thường ngày, và nó trả rỗng không báo gì.
  4. **Một giai đoạn "vá thiếu sót FR40"** bằng cách nhét stemming vào đường nóng — đổi một phụ thuộc lấy **0 recall đo được** *(xem `spine-evidence.md#AD-44`)*, rồi ai đọc lại cũng tưởng đó là cải thiện.
  5. **Adapter `DictionarySource` theo NGÔN NGỮ thay vì theo TỆP.** Nó phá mệnh đề *"gỡ một lớp = xoá một file"* của AD-10 và làm FR36 không nghiệm thu được bằng test thật nữa.
- **Rule:**

  **① Vị từ điều phối là hình dạng CHUỖI TRUY VẤN, không phải ngôn ngữ của Tác phẩm.**

  Truy vấn chứa **bất kỳ ký tự Hán nào** → đường tiếng Trung (AD-26), lọc `dict_entry.lang = 'zh'`. Ngược lại → đường tiếng Anh, lọc `lang = 'en'`.

  > Điều này **không** mâu thuẫn quy tắc *"chế độ tra do chỗ gọi quyết, không đoán từ nội dung"*: `LookupMode` *(chính xác / chuỗi con)* là một luật về **ý định người dùng** và phải do chỗ gọi khai; script của chuỗi là một **thuộc tính của dữ liệu**, deterministic và kiểm được không cần một Tác phẩm nào tồn tại.

  🔴 **Định nghĩa *"ký tự Hán"* là MỘT, và nó là định nghĩa mà `char_idx` được dựng theo** — `tools/dict-build/src/char_idx.rs::is_han`. Hai workspace tách rời có chủ ý và không có cổng kiểm chéo; hai định nghĩa lệch nhau sẽ định tuyến một truy vấn sang đường tiếng Trung rồi tra vào một `char_idx` chưa bao giờ lập chỉ mục ký tự đó ⇒ rỗng, không lỗi.

  🔴 **Vị từ chạy ĐÚNG MỘT LẦN cho mỗi lượt tra, và chạy TRÊN tầng gom — không bên trong adapter của từng tệp `.db`.** Adapter nhận về một nhánh **đã quyết** cộng bộ lọc `lang`; nó không tự quyết lại. Để vị từ chạy trong adapter là để mỗi tệp tự phân xử một câu hỏi thuộc về **cả lượt tra**, và hai tệp sẽ trả lời khác nhau ngay khi định nghĩa `is_han` của chúng lệch nhau.

  🔴 **Không tồn tại sổ đăng ký *"tệp `.db` nào chứa ngôn ngữ nào"*.** Mọi tệp đang gắn đều được tra; `lang` lọc **trong SQL**. Một sổ đăng ký là **nguồn sự thật thứ hai cho một dữ kiện đã nằm trong dữ liệu** — cùng lớp lỗi mà AD-8 và AD-33 tồn tại để chặn — và nó sai **im lặng** vào đúng ngày một lớp gỡ rời được thêm hay gỡ đi (FR112).

  **Vị từ là NHỊ PHÂN, không có nhánh thứ ba.** Truy vấn không chứa ký tự Hán nào — kể cả rỗng, toàn chữ số, toàn dấu câu, hay một hệ chữ viết thứ ba — đi đường tiếng Anh. Một kết quả rỗng ở đó là **"không có kết quả"** thật, không phải một trạng thái không-hỗ-trợ; trạng thái không-hỗ-trợ chỉ tồn tại ở đúng ca ④.

  **② Đường tiếng Anh có HAI nhánh, không phải ba.**

  | Chế độ | Độ dài *(ký tự)* | Nhánh | Chỉ mục |
  |---|---|---|---|
  | Tra chính xác đầu mục | bất kỳ | B-tree | `idx_entry_headword` |
  | Chuỗi con | **≥ 3** | FTS5 `trigram` | `entry_fts` |
  | Chuỗi con | **1–2** | 🔴 **không có nhánh** — xem ④ | — |

  **③ Tập khoá của nhánh tra chính xác = `{nguyên văn, dạng hạ chữ thường}`, trong MỘT truy vấn.**

  `headword IN (?1, ?2)` — một lượt qua B-tree. **Không fallback dây chuyền** *(tra nguyên văn, rỗng thì tra lại dạng hạ chữ thường)*: nó làm mỗi lượt tra chạy hai truy vấn, tức số đo NFR1 mất nghĩa, và làm nhánh trả về nói dối về đường đã đi.

  🔴 Hạ chữ thường là **THÊM** một khoá, **không phải THAY** khoá gốc. Phép hạ chữ thường **không phụ thuộc locale** *(`I` luôn ra `i`)*: một phép fold theo locale làm cùng một truy vấn cho hai kết quả trên hai máy cài ngôn ngữ hệ điều hành khác nhau.

  🔴 **Stemming KHÔNG nằm trên đường nóng tra từ điển** — ghi ra để một giai đoạn sau không "vá" nó vào.

  ⚠️ **Giới hạn phải khai kèm:** dữ kiện mạnh là tính chất của **nguồn hôm nay**, không phải của mọi nguồn tiếng Anh. Một nguồn thứ hai nghèo dạng biến thể hơn **mở lại** câu hỏi này — xem hàng Deferred.

  **④ Chuỗi con 1–2 ký tự tiếng Anh khai là KHÔNG HỖ TRỢ, và trả một trạng thái PHÂN BIỆT ĐƯỢC với *"không có kết quả"*.**

  Không làm tràn qua nhánh tra chính xác *(nhánh trả về sẽ nói dối)*; không hạ ngưỡng trigram xuống 1 *(FTS5 `trigram` không lập chỉ mục token ngắn hơn ba ký tự — đo: `entry_fts MATCH '"山"'` ⇒ **0** hàng)*. Tinh thần AD-26 giữ nguyên và đây là chỗ nó được phát biểu tổng quát: **rỗng im lặng bị cấm; rỗng có lý do thì không.** Panel Lookup (FR41) nói *"truy vấn quá ngắn"*, không hiện một khung rỗng.

  **⑤ Ranh giới *"mã riêng cho từng ngôn ngữ"* — được phép ĐÚNG MỘT CHỖ.**

  | Chỗ | Mã riêng theo ngôn ngữ |
  |---|---|
  | **Chiến lược truy vấn** *(chọn nhánh · SQL · tập khoá)* trong `core/dict/` | ✅ **Được phép** — đây là toàn bộ nội dung của AD này |
  | Cổng `DictionarySource` | **Cấm.** Một adapter cho mỗi **tệp `.db`** (AD-10), không bao giờ cho mỗi **ngôn ngữ** |
  | Hình dạng bản ghi kết quả | **Cấm.** `lang` là một **trường**, không phải một **kiểu** — không tồn tại bản ghi kết quả thứ hai dành riêng cho tiếng Anh |
  | Hợp nhất kết quả `zh` với `en` | **Cấm** — cùng luật AD-19, không có bước hợp nhất nào ở bất kỳ đâu |

  **⑥ NFR1 đo TRÊN đường tiếng Anh, không suy ra từ số đo tiếng Trung.** Hai đường đi qua chỉ mục khác nhau trên phân bố dữ liệu khác nhau; một con số mượn là một con số không ai đo.

- 🔵 2026-11-14: ở lối vào tra nhanh của bảng Mod+K, đường `En` chạy thêm hai nhóm kết quả (pinyin, Việt→Trung) cạnh nhóm Anh→Việt. Vị từ ① vẫn nhị phân, vẫn chạy đúng một lần ở tầng gom, và không nhóm nào được gộp với nhóm khác (AD-69 mục 1).

  → chi tiết & bằng chứng: `spine-evidence.md#AD-44`

### AD-45 — Bản phát hành không mở một cổng LẮNG NGHE nào

- **Binds:** tất cả
- **Prevents:** AD-15 đếm **điểm RA** mạng và không nói một chữ nào về chiều ngược lại. Nên một máy chủ nghe trên `localhost` đi thẳng vào bản người dùng cài mà **không phạm AD-15** — một bề mặt mới không có luật, đúng lớp lỗi kho này tồn tại để săn.

  Cái bẫy cụ thể, vì nó phản trực giác: một `#[cfg(debug_assertions)]` đơn độc **không đủ**. Nó loại **mã**, không loại **phụ thuộc** — crate vẫn nằm trong cây Cargo và trong nhị phân phát hành. Ai đọc lướt sẽ tưởng một `cfg` là đủ, và không cổng nào hôm nay sẽ cãi lại nếu AD này vắng mặt.
- **Rule:** bản phát hành mở **0** cổng lắng nghe. Một công cụ cần máy chủ phải đi qua **hai** lớp chặn cùng lúc, vì mỗi lớp một mình đều thủng:

  1. `optional = true` cộng một feature Cargo **không** nằm trong `default` — giữ phụ thuộc khỏi cây, tức khỏi cả `cargo tree` lẫn `tauri build`;
  2. `#[cfg(debug_assertions)]` ở chỗ nối — giữ nó khỏi bản `release` kể cả khi ai đó bật feature.

  **Cưỡng chế bằng lệnh, không bằng kỷ luật:** `scripts/check-deps.mjs` **Kiểm 1b** khẳng định `tauri-plugin-wdio-webdriver` và `axum` **vắng mặt** khỏi `cargo tree` của bộ feature mặc định.

  ⚠️ Danh sách canh **không** gồm `tokio` — nó đã nằm trong cây mặc định từ trước qua `tauri`. Canh nó là dựng một cổng đỏ oan ngay ở lượt chạy đầu.

  Thêm một cổng lắng nghe thứ hai là một **quyết định kiến trúc**, phải ghi thành `AD` mới — cùng thủ tục mà AD-2 áp cho cổng thứ tư.

  → chi tiết & bằng chứng: `spine-evidence.md#AD-45`

### AD-46 — Cấu trúc đoạn của bản dịch là dữ liệu riêng của bản dịch

- **Binds:** C2, C8, C9
- **Prevents:** AD-37 khai *"một cờ duy nhất dùng chung cho cả nguyên văn và bản dịch"*, và mệnh đề đó **cấm** một đoạn Trung dài tách thành hai đoạn Việt — một quyền người dịch có thật và dùng thường xuyên. Mở quyền đó bằng cách **nới AD-37** thì FR121 mất tiền đề ở Epic 8, cách đây sáu epic, và mất **im lặng**: bản `.docx` một khối vẫn xuất ra, vẫn là bảng hai cột hợp lệ, chỉ hai ô thôi không còn đối xứng — và **không đường nghiệm thu nào của Epic 2 nhìn thấy điều đó**.

- **Rule:** `SEGMENT` mang **cờ kết đoạn thứ hai**, thuộc bản dịch. AD-37 **không sửa một chữ** và tiếp tục sở hữu cờ của nguyên văn.

  **Cấu trúc đoạn của bản dịch được chở bởi HAI thứ**, và cả hai đều là dữ liệu được lưu:

  | Ranh giới nằm | Chở bằng |
  |---|---|
  | **Giữa** hai segment *(một đoạn nguồn nhiều câu → hai đoạn dịch)* | **Cờ đích** |
  | **Trong** một segment *(một câu nguồn → hai đoạn dịch)* | **Ký tự xuống dòng trong `target_text`** |

  Đường xuất đọc **cả hai**. Không đường mã nào suy cấu trúc đoạn của bản dịch từ nội dung nguồn — cùng luật AD-37, cùng lý do.

  Cờ đích **mặc định bằng cờ nguồn** lúc nhập: bản dịch soi gương bản gốc cho tới khi người dùng tự đổi. Ba ca biên của AD-37 *(gộp → theo câu cuối · tách → theo mảnh cuối, các mảnh trước tắt · segment cuối Chương → tắt, luôn luôn)* áp **y nguyên** cho cờ thứ hai.

  **FR121 đổi lời hứa, không đổi nghiệm thu.** Vế *"hai ô giữ đúng số lần xuống đoạn như nhau"* thay bằng *"mỗi cột giữ cấu trúc đoạn của chính nó"*. Nghiệm thu thật của FR121 — bôi đen **cột phải** rồi dán sang trình soạn thảo website ra văn bản liền mạch — **chỉ đọc cột phải**, nên nó không bị chạm một chữ nào.

  ⚠️ **Cái mất, ghi ra thay vì để người sau tự phát hiện:** đối xứng thị giác của bản `.docx` một khối. Hai cột lệch số đoạn thì càng xuống dưới càng lệch xa nhau, và **không có gì sai** — đó là bản dịch đúng ý người dịch. Ai mở file đó ra để **đối chiếu bằng mắt** sẽ thấy nó khó đọc hơn bản cũ. Đường đối chiếu thật là **lưới hai cột của Workspace** (UX-DR13), không phải file xuất.

  → chi tiết & bằng chứng: `spine-evidence.md#AD-46`

### AD-47 — Mốc so xuất xứ là lượt ghi KHÔNG-PHẢI-NGƯỜI-DÙNG gần nhất, không phải lượt nạp

- **Binds:** C2, C5, C7, C8, C9
- **Prevents:** AD-31 phân xử xuất xứ bằng cách so văn bản đích hiện tại với **bản lúc nạp segment**. Mốc đó là một **thế thân** cho câu hỏi thật — *"người dùng có gõ chữ này không"* — và nó chỉ đúng chừng nào **lượt nạp là cơ chế duy nhất** đặt văn bản vào một segment. Ba cơ chế đã có đặc tả phá thế thân đó, mỗi cái ghi `target_text` mà người dùng **không gõ một ký tự nào**:

  | Cơ chế | Đọc AD-31 theo đúng chữ hôm nay |
  |---|---|
  | Chấp nhận thay đổi từ Review Mode (FR94) | khác bản lúc nạp ⇒ **tôi dịch** cho chữ của reviewer |
  | Điền sẵn từ TM khớp 100% (FR58) | khác bản lúc nạp ⇒ **tôi dịch** cho chữ lấy từ kho |
  | Đưa đề xuất AI sang Editor | khác bản lúc nạp ⇒ **tôi dịch** cho chữ của máy |

  Cả ba cho **đúng lớp hỏng mà FR117 sinh ra để chống**: cặp TM ghi ở lượt xác nhận mang nhãn *của tôi*, `RagInjector` ưu tiên nó theo AD-18, và AI học một văn phong không phải của người dùng. Hỏng **im lặng tuyệt đối** — không cổng nào đỏ, không lỗi nào ném, và biểu hiện lộ ra sau hàng trăm câu dưới dạng *"AI dịch không còn giống giọng tôi"*, không lần ngược được về một dòng nào.

  🔴 **Và nó không sửa được bằng ba lượt vá ở ba Epic cách nhau nhiều tháng.** Ba chỗ vá riêng là ba cách hiểu riêng về cùng một câu hỏi, trên dữ liệu nằm **trên đĩa người dùng**.

  Im lặng thứ hai, cùng hạng: **AD-5** định nghĩa segment sinh ra từ gộp/tách là *"chưa xác nhận, lịch sử rỗng"* và **không một chữ** về xuất xứ ⇒ Story 2.8 sẽ tự chọn, im lặng, cũng trên đĩa người dùng.

- **Rule:**

  **① Định nghĩa mốc.** Một **lượt ghi không-phải-người-dùng** là lượt ghi `target_text` mà văn bản **không đến từ bộ đệm gõ của Editor**. Flush theo AD-35 **không** thuộc loại này — nó chở đúng bộ đệm gõ, và một mốc chạy theo từng lượt flush phá đúng ca *gõ rồi hoàn tác*.

  Mỗi lượt ghi không-phải-người-dùng làm **hai** việc trong **cùng một thao tác logic**:

  - **(a)** đặt lại **mốc so sánh** của segment đó về đúng văn bản vừa ghi;
  - **(b)** ghi **cột xuất xứ trên `SEGMENT`** bằng xuất xứ của **nguồn** lượt ghi đó (bảng ③).

  **② Phép phân xử lúc xác nhận KHÔNG đổi — vẫn là phép so văn bản, vẫn hai kết quả.** Bảng xuất xứ của AD-31 đọc y nguyên, với *"bản lúc nạp segment"* hiểu theo ①. 🔵 2026-10-01: câu *"lượt nạp là lượt ghi không-phải-người-dùng duy nhất đã cài"* hết đúng — nhập song ngữ, đưa đề xuất AI sang Editor và gộp/tách đã cài, và AD-50 rút lượt nạp khỏi danh mục; mốc nay là hai cột lưu trên `segment`.

  **③ Mỗi cơ chế khai xuất xứ nó mang. Danh mục ĐÓNG — thêm một cơ chế là sửa bảng này.**

  | Lượt ghi không-phải-người-dùng | Xuất xứ nó đặt |
  |---|---|
  | ~~Nạp Chương từ đĩa~~ | 🔵 2026-10-01: không còn là lượt ghi — không chạm mốc, không chạm xuất xứ (AD-50) |
  | Nhập song ngữ (FR115) | **nhập từ tài liệu song ngữ** |
  | Chấp nhận thay đổi từ Review Mode (FR94) | **người khác dịch** |
  | Điền sẵn từ TM khớp 100% (FR58) | xuất xứ của **cặp TM nguồn** |
  | Đưa đề xuất AI sang Editor | **người khác dịch** |
  | Nhận gợi ý TM khớp mờ (FR59) | **người khác dịch** — 🔵 2026-10-02: hàng thêm bởi AD-51 mục 8 |
  | Chấp nhận hoặc hoàn lại đề xuất proofreader (FR83) | theo loại phát hiện: chính tả, ngữ pháp ⇒ xuất xứ phân xử (AD-50 mục 4) của văn bản **trước** lượt ghi; loại đối chiếu của 9.2 ⇒ **người khác dịch** — 🔵 2026-10-10: hàng thêm bởi AD-53 mục 2 |
  | Nhận thay quy ước chữ Việt, từng chỗ hoặc cả Chương (FR159) | xuất xứ phân xử (AD-50 mục 4) của văn bản **trước** lượt ghi — 🔵 2026-11-03: hàng thêm bởi AD-67 mục 7 |
  | Gộp/tách segment (AD-5) | xem ④ |
  | Khôi phục phiên bản (FR101) | 🔴 **KHÔNG đặt** — ngoại lệ có tên, xem ⑤ |

  **④ Gộp/tách segment.** Mọi mảnh mang **cùng một** giá trị ⇒ segment mới giữ giá trị đó. **Bất kỳ bất đồng nào** ⇒ **người khác dịch**. Tách là ca tầm thường của luật này (một nguồn ⇒ mọi mảnh cùng giá trị). 🔵 2026-10-01: câu trên sai với mã — tách giữ văn bản ở mảnh đầu, các mảnh sau rỗng và mang `''`; giá trị của mỗi segment nguồn là kết quả hàm phân xử của AD-50, không phải `translation_origin` đang lưu.

  Luật chọn chiều nói dối, không chọn chiều đúng — vì ở ca bất đồng **không có** giá trị đúng. Hai chiều không cân giá: khai *tôi dịch* cho chữ pha của người khác **đầu độc kho TM vĩnh viễn** (đúng thứ FR117 tồn tại để chống); khai *người khác dịch* cho chữ pha của chính mình chỉ làm **một** cặp TM bị `RagInjector` xếp sau. ⇒ chọn chiều rẻ. ⚠️ **Cái mất, ghi ra:** gộp một câu `''` *(chưa dịch)* với một câu *tôi dịch* cũng rơi vào nhánh bất đồng. Segment mới là **chưa xác nhận** (AD-5) nên nhãn sai chỉ sống sót nếu người dùng xác nhận nó mà **không sửa một ký tự** — chạm vào một chữ là ② ghi đè thành *tôi dịch*.

  **⑤ Khôi phục (FR101) làm (a) mà KHÔNG làm (b).** Đây là **hệ quả bắt buộc** của chữ ký #1(a): `segment_version` không mang xuất xứ, nên **không có gì để trả về**. 🔵 2026-10-01: mốc nay là `baseline_target_text` phía Rust (AD-50) — lượt khôi phục ghi cột đó và không ghi `baseline_translation_origin`, thay cho việc `replaceEditorSegment` định nghĩa lại mốc trong webview.

  🔵 2026-10-13: `segment_version` nay mang xuất xứ (AD-55); lượt khôi phục đặt `baseline_translation_origin` bằng xuất xứ của phiên bản, chỉ phiên bản `NULL` (có trước bậc đó) còn ra *người khác dịch*. Lượt khôi phục vẫn không ghi `translation_origin`.

  ⚠️ **Chỗ yếu, ghi ra thay vì để người sau tự phát hiện:** khôi phục văn bản của một phiên bản cũ rồi xác nhận mà không sửa ⇒ giữ nguyên xuất xứ **hiện tại**, thứ có thể thuộc về một phiên bản khác. 🔵 2026-10-01: AD-50 đóng chiều đắt của chỗ yếu này — lượt khôi phục đặt mốc xuất xứ *người khác dịch*, nên ký không sửa ra *người khác dịch*; cái còn lại là chiều rẻ, khi văn bản khôi phục là của chính người dùng.

  **⑥ Tập giá trị FR117 giữ ĐÚNG BA, cộng `''`. `AD` này KHÔNG nới nó.** Lý do đo được: tập giá trị nằm **trên đĩa người dùng**, nên mỗi lượt nới là **một bước di trú nữa** cho mọi `.atproj` đã tồn tại. Thứ giữ cho tập ba giá trị đủ dùng là **phép chiếu xuống trục nhị phân của FR118** — trục duy nhất mà hành vi thật đọc tới:

  | Giá trị FR117 | Chiếu xuống FR118 | Nơi trục nhị phân được đọc |
  |---|---|---|
  | *tôi dịch* | **của tôi** | AD-18 khoá chính · FR62 bộ lọc · AD-14 `RagInjector` |
  | *người khác dịch* | của người khác | nt |
  | *nhập từ tài liệu song ngữ* | của người khác | nt |
  | `''` *(chưa có bản dịch)* | không cặp TM nào được ghi | — |

  🔴 **Mọi giá trị thêm vào sau này phải khai nó rơi về vế nào của trục nhị phân, trong cùng lượt.** Một giá trị không khai vế là một giá trị mà AD-18 sắp xếp theo thứ tự không xác định.

  ⚠️ **Cái mất của quyết định giữ ba giá trị, ghi ra:** FR62 lọc TM **không phân biệt được** *từ AI* với *từ reviewer* với *từ người dịch trước* — cả ba là *người khác dịch*. FR62 khai mục đích của bộ lọc là *"rà lại hoặc dọn sạch phần không phải văn phong của mình"*, tức đúng trục nhị phân, nên nó **không hụt gì**. Ai muốn phân biệt ba nguồn đó phải mở một `AD` mới **và** một bước di trú.

  **⑦ AD-31 và AD-5 đổi cái gì / không đổi cái gì** *(khuôn AD-46)*:

  - **AD-31 §bảng máy trạng thái** (sáu hàng) — **không sửa một chữ**.
  - **AD-31 §bảng xuất xứ** (hai hàng) — **không sửa một chữ**. `AD` này chỉ định nghĩa chính xác *"bản lúc nạp segment"* nghĩa là gì khi có nhiều hơn một cơ chế đặt văn bản vào segment.
  - **AD-31 §Hợp đồng phụ** — **nới, không thay**. *"So văn bản đích hiện tại với mốc, không dùng cờ dirty"* giữ nguyên hiệu lực, và ca **gõ rồi hoàn tác về nguyên trạng vẫn cho *không sửa*** — vì hoàn tác đưa văn bản về đúng mốc, bất kể mốc do lượt ghi nào đặt. Phép so văn bản vẫn là **trọng tài duy nhất**; thứ đổi là **nó so với cái gì**.
  - **AD-5** — ba đoạn hiện có **không sửa một chữ**. `AD` này viết vào chỗ AD-5 **im lặng**: một câu về xuất xứ của segment mới (④).
  - **AD-18, AD-14, AD-6** — không sửa. ⑥ chỉ khai bằng chữ phép chiếu mà AD-18 §thứ tự hai khoá **đã giả định**.

  **⑧ Story 7.4 hết là một giả định.** AC *"xác nhận một segment điền sẵn từ TM mà không sửa ⇒ giữ nguyên xuất xứ của cặp TM nguồn"* thêm ở Epic 7 **trước khi** có `AD` nào chốt hình dạng. Nó nay là **hệ quả** của ③ cộng ②, không phải một luật rời.

  → chi tiết & bằng chứng: `spine-evidence.md#AD-47`

  🔵 2026-10-27: với dịch lô, "đưa đề xuất AI sang Editor" chỉ nhận chữ của sự kiện `Received`, và chỉ khi `source_text` vẫn khớp ảnh chụp của lượt (AD-60 mục 10).

### AD-48 — Hộp thoại chọn tệp gọi TỪ RUST; không một quyền plugin nào ra JavaScript

- **Binds:** C4, C8 — mọi năng lực cần một đường dẫn do NGƯỜI DÙNG chọn (Glossary CSV/TSV FR49; xuất bản cho reviewer qua `core/export/`).
- **Prevents:** hai lớp hỏng khác nhau, và chúng đòi hai lớp chặn khác nhau.

  **① Lớp hỏng của người dùng.** Trước `AD` này, kho **không có đường nào** cho người dùng chọn một tệp để ghi ra. FR49/NFR9 hứa *"chia sẻ không cần server hay tài khoản"*; lời hứa đó không thực hiện được bằng một hàm không ai gọi tới.

  **② Lớp hỏng của kiến trúc, và đây là chỗ phản trực giác.** Cài `tauri-plugin-dialog` là **cần** nhưng **không đủ** để giữ AD-1. Plugin dùng được theo hai cách, và chỉ một cách giữ được *"frontend chỉ render và giữ state UI"*. Cấp `dialog:default` — bộ quyền **mặc định** của plugin, thứ mọi hướng dẫn Tauri sẽ bảo dán vào — phơi `allow-open` · `allow-save` · `allow-message` ra JavaScript, tức frontend cầm một năng lực hệ thống. Không dòng nào trong `tauri.conf.json` cãi lại, và một người đọc lướt sẽ tưởng "đã cài plugin thì cấp quyền mặc định là đúng bài".

- **Rule:** hộp thoại chọn tệp là **API phía Rust**, và JavaScript **không bao giờ** chạm tới nó.

  1. **Gọi qua `DialogExt::dialog().file()` trong Rust.** Frontend `dispatch` một command đã đăng ký (AD-34); vỏ `wire` mỏng mở hộp thoại, nhận `PathBuf`, rồi gọi thẳng xuống `core/**`. Đường dẫn **không** đi ngược ra webview trừ khi có một lý do viết ra — nội dung tệp thì không bao giờ (AD-1/AD-16).
  2. **`capabilities/main.json` giữ ĐÚNG ba quyền.** Không `dialog:*`, không `fs:*`. 🔴 **Đây là cơ chế cưỡng chế thật, không phải một lời dặn:** thiếu quyền thì lệnh `dialog` **không tồn tại** với JavaScript — ACL của Tauri từ chối ở tầng dưới `invoke`. Và nó **đã có cổng canh sẵn**: `src-tauri/tests/config_invariants.rs::main_capability_grants_the_minimum_and_no_plugin_permission` khoá đúng ba chuỗi đó bằng `assert_eq!`, kèm câu *"Mọi quyền `<plugin>:…` ở đây là một bề mặt IPC mới — phải là một AD mới trước đã"*. `AD` này **không** nới cổng đó; nó xác nhận cổng đó đang canh đúng thứ, và một `AD` tương lai muốn nhánh JavaScript phải đi qua nó.

     🔵 2026-10-25: *đúng ba* thành *đúng năm* theo AD-58 Rule 2 (thêm `core:window:allow-start-dragging` và `core:window:allow-internal-toggle-maximize` cho vùng kéo thanh tiêu đề). Vẫn không `dialog:*`, không `fs:*`; nhánh Rust-only của hộp thoại không đổi.
  3. **`tauri_plugin_fs::init()` KHÔNG được đăng ký.** `tauri-plugin-fs` vào cây phụ thuộc như một phụ thuộc **cứng** của `tauri-plugin-dialog` (`Cargo.toml`, không `optional`, không feature gate) — nhưng crate trong cây **không** bằng lệnh trên dây. `tauri-plugin-dialog-2.7.2/src/commands.rs:162` gọi `window.try_fs_scope()` trả `Option`: không đăng ký thì nó trả `None`, hộp thoại **vẫn chạy**, và **0** lệnh `fs:*` được phơi ra.

- **Vì sao `tauri-plugin-dialog` chứ không `rfd` thẳng — và cái giá, ghi ra thay vì giấu.**

  Ice chốt 2026-08-24, hai lượt, lượt sau sau khi đã đọc trọn số đo. Đường `rfd` thẳng thêm **1** crate; đường plugin thêm **9**. Ở nhánh Rust-only mà `Rule` trên khoá lại, tám crate kia **không mua một năng lực nào** — plugin bọc chính `rfd`, và lớp bọc bị bỏ không.

  🔵 **2026-08-25 (Story 3.10b) — con số CHÍN ở đoạn ngay trên HẾT ĐÚNG, và nó sai theo hướng ĐẮT hơn thực tế.** Đo trên cây sau lượt thêm thật: đường plugin thêm **3** crate (`tauri-plugin-dialog` · `tauri-plugin-fs` · `rfd`), không phải chín — `notify` và họ hàng của nó nằm sau feature `watch` của `tauri-plugin-fs`, mà feature đó không mặc định và `tauri-plugin-dialog` không bật (`tauri-plugin-fs-2.5.1/Cargo.toml:51-54`; `grep` trong `Cargo.lock` cho **0** cả sáu tên). ⇒ Chênh lệch thật giữa hai đường là **2 crate**, không phải 8, và cái giá *"dung lượng lấy bảo trì"* đo được là **156.392 byte** — 15% ngưỡng xét lại. **Quyết định của Ice không đổi; nó chỉ rẻ hơn lúc chốt.** Đoạn gốc ở lại vì lịch sử một quyết định là bằng chứng cho quyết định kế tiếp — nhưng đừng trích lại con số chín.

  Cái chúng mua là **thứ khác**: kiểu `FilePath` chung với hệ sinh thái Tauri, và việc các trục trặc theo nền tảng do thượng nguồn Tauri duy trì thay vì dự án tự gánh. Đó là một đánh đổi hợp lệ, không phải một lỗi — nhưng nó là đánh đổi **dung lượng lấy bảo trì**, và phải đọc được như vậy.

  🔴 **Điều kiện xét lại, viết ra để nó kiểm được:** dư địa NFR6 hôm nay là **3.104.634 byte** (`deferred-work.md:777`), và `prd.md:946` đã dành chỗ đó cho **HVTĐTD** + **Cổ hán văn**. Nếu phép đo `cargo tree` lúc thi hành cho thấy chín crate này ăn quá **1 MB** payload, đó **không** là lý do phá `Rule` trên — nó là lý do **đổi `tauri-plugin-dialog` sang `rfd` thẳng**, một lượt thay thế không chạm một chữ nào của ba mệnh đề `Rule`. `Rule` nói về **cách gọi**, không về **crate nào**.

- ⚠️ **Vị từ của `check-deps.mjs` Kiểm 1 rộng hơn lý do nó tự khai — sửa LÝ DO, giữ VỊ TỪ**. Cổng đó canh *"tên có mặt trong `cargo tree`"*, trong khi chú thích khai lý do là *"plugin tồn tại để phơi API ra JavaScript"*. Hai mệnh đề đó **không trùng nhau** — §Rule ③ ngay trên là bằng chứng: `tauri-plugin-fs` ở trong cây mà **không** phơi một lệnh nào. Vị từ **ở lại** vì nó cưỡng chế được bằng máy; chú thích phải nói thật rằng nó canh **mã trong nhị phân** (NFR6 + bề mặt tấn công), còn **bề mặt IPC** (NFR11) do `config_invariants.rs` canh. Hai cổng, hai mệnh đề, không cái nào thay được cái kia.

  ⇒ `tauri-plugin-dialog` và `tauri-plugin-fs` rời `BANNED_CRATES`; **bốn** tên còn lại (`tauri-plugin-stronghold` · `tauri-plugin-keyring` · `tauri-plugin-sql` · `tauri-wire`) đứng nguyên, lý do không đổi một chữ.

  → chi tiết & bằng chứng: `spine-evidence.md#AD-48`

### AD-49 — Không có ngăn xếp hoàn tác; mỗi thao tác rời rạc tự mang đường lui của nó

- **Binds:** tất cả — mọi thao tác ghi rời rạc (AD-35) và mọi binding `Mod+Z` · `Mod+Shift+Z` trong `CommandRegistry` (AD-34).
- **Prevents:** (1) mỗi epic tự trả lời lại câu *"`⌘Z` làm gì"* — thành một ngăn xếp undo trong TypeScript (phá AD-1), hoặc một nghịch đảo gộp/tách cho `segment.id` đã về hưu sống lại (phá AD-3); (2) một command `Mod+Z` đăng ký vì lý do khác bắn cả trong ô bản dịch — hợp âm có phím mod chính **không** nhường vùng gõ — rồi `preventDefault` giết `⌘Z` gốc của trình duyệt, mà vẫn biên dịch và vẫn xanh; (3) một thao tác rời rạc mới ghi đè hoặc xoá văn bản người dùng không còn bản sao nào, không hỏi.
- **Rule:** v1 **không** có ngăn xếp hoàn tác cấp ứng dụng, không bảng nhật ký thao tác, không trạng thái hoàn tác nào sống qua một lượt ghi. Thêm một cái là một `AD` mới. 🔵 2026-10-10: ngoại lệ có tên duy nhất là ngăn hoàn lại của proofreader — chỉ trong bộ nhớ webview, LIFO mỗi segment (AD-53 mục 3).

  1. **`⌘Z` duy nhất là `⌘Z` gốc của trình duyệt trong một vùng gõ.** Nó sửa văn bản trong đúng một editing host và xuống đĩa qua bộ đệm gõ như một lượt gõ (AD-35, AD-47). Lịch sử của nó hết khi một lượt ghi rời rạc viết lại chính ô đó; không thao tác nào được hứa khôi phục lịch sử ấy. Mọi binding `Mod+Z` · `Mod+Shift+Z` phải **nhường vùng gõ** — không `preventDefault` ở đó — và vùng gõ là đúng vị từ `keys.ts::isTypingZone`, không vị từ thứ hai.
  2. **Mỗi thao tác ghi rời rạc thuộc đúng một lớp**, khai trong spec của story dựng nó:
     **(i) có lệnh nghịch đảo đi cặp** — đường lui là gọi lệnh kia, và lệnh kia trả lại **mọi** nội dung người dùng (mục 3) mà lệnh đi đã đổi; không trả đủ thì thao tác thuộc lớp (iii) (cắt bỏ ↔ khôi phục câu FR133, ngắt ↔ nối đoạn FR134, dời Chương lên ↔ xuống, gộp ↔ tách Chương). 🔵 2026-10-13: thêm cặp chốt ↔ gỡ chốt bản dịch Glossary (AD-54);
     **(ii) không phá byte nội dung người dùng nào** — bản trước vẫn tra lại được (gộp/tách segment theo AD-5, xác nhận theo AD-31); đường lui là người dùng gọi lại lệnh gộp/tách, hoặc sửa văn bản của câu đã xác nhận để đưa nó về chưa xác nhận (AD-31); không có nghịch đảo tự động;
     **(iii) phá nội dung người dùng không còn bản sao** — hỏi trước khi ghi: bấm hai lần kèm chữ *"không hoàn tác được"*, hoặc khuôn `needs_confirmation`/`force` của FR101. 🔵 2026-10-10: ngoại lệ có tên duy nhất — chấp nhận đề xuất proofreader không hỏi dù cụm gốc mất bản sao khi ngăn hoàn lại mất (AD-53 mục 3). 🔵 2026-11-03: ngoại lệ thứ hai cùng khuôn — nhận thay một chỗ quy ước chữ Việt (AD-67 mục 8). 🔵 2026-11-29: ngoại lệ thứ ba — đổi giữa các bản của cùng một lượt dịch một câu không hỏi khi Rust chứng minh ô là chữ chưa ai gõ và bằng một bản đang hiện trên thẻ (AD-70 mục 6). Phép thử là *"cái sắp mất có bản sao ở đâu không"* (hợp đồng phụ của AD-31), không phải một cờ `dirty`.
  3. **Nội dung người dùng** ở lớp (iii) = `segment.target_text` và các hàng người dùng soạn trọn một thực thể (`glossary_entry`, `prompt_set`, `import_cleanup_rule`, `convention_rule` — 🔵 2026-11-03, AD-67). **Không** gồm: siêu dữ liệu Chương (`title`, `origin_*` — AD-43), giá trị ghi đè cấu hình của các tầng AD-18 (`config_value`, `ai_config` — xoá = trả về kế thừa), dữ liệu dẫn xuất (`library_*`). Bảng hoặc cột mới mang văn bản người dùng tự soạn thì vào danh sách này, khai trong spec của story dựng nó.
  4. AD-3, AD-5, AD-31 **không đổi một chữ**.

  → bằng chứng: `ad-brief-2026-08-17-mo-hinh-hoan-tac.md` §11 · `sprint-change-proposal-2026-08-18b-mo-hinh-hoan-tac.md` · `.memlog.md`.

### AD-50 — Mốc so xuất xứ lưu trên `segment`; chỉ lượt ghi không-phải-người-dùng đặt nó, và nó không đi qua IPC

- **Binds:** C2, C5, C7, C8, C9 — mọi lượt ghi không-phải-người-dùng của AD-47 ③ (kể cả FR94 và Story 7.4 khi chúng được dựng), `confirm_segment`, gộp/tách (AD-5), khôi phục (FR101), bước 28 của `project.db`.
- **Prevents:** (1) mốc AD-47 ① sống trong ảnh chụp của webview, nên mỗi lượt nạp Chương đặt lại nó: người dùng viết lại một câu song ngữ hay một câu AI, flush, đổi Chương hoặc mở lại app, rồi ký ⇒ văn bản trùng mốc ⇒ cặp TM mang nhãn *người khác dịch* cho chữ của chính họ — im lặng, trên một thao tác thường nhật; (2) Rust tin một mốc do webview khai, nên một chỗ gọi `confirm_segment` gửi sai mốc là ghi sai xuất xứ vĩnh viễn vào TM mà không cổng nào ở tầng Rust thấy; (3) gộp/tách lấy `translation_origin` đang lưu của segment nguồn, nên một câu viết lại chưa ký truyền xuất xứ của chính văn bản nó đã thay — lỗ (1) qua một cửa khác; (4) một người ghi bị quên để mốc ở `''`/`''`, và phép phân xử đọc mốc rỗng là *tôi dịch* — chiều nói dối đắt, không cổng nào đỏ.
- **Rule:**

  1. **Hình dạng.** Mốc là hai cột trên `segment`: `baseline_target_text` và `baseline_translation_origin`, cả hai `TEXT NOT NULL DEFAULT ''`. `baseline_translation_origin` mang cùng tập giá trị đóng với `translation_origin` (AD-47 ⑥), và phép kiểm tập đó lúc mở kho phủ **cả hai** cột. Mốc xuất xứ là cột riêng vì lượt xác nhận ghi đè `translation_origin`, còn chuỗi ký → sửa → ký → sửa ngược → ký lại phải trả về xuất xứ **lúc đặt mốc**. Văn bản mốc lưu nguyên văn, không băm: phép chuẩn hoá (`trim` + NFC) áp lúc so, không đóng băng trên đĩa.
  2. **Ai ghi hai cột mốc.** Danh mục người ghi vẫn là bảng AD-47 ③; trên hai cột mốc nó đọc là:

     | Lượt | `baseline_target_text` | `baseline_translation_origin` |
     |---|---|---|
     | Nạp Chương | không phải lượt ghi — không chạm | không chạm |
     | Flush (AD-35) · xác nhận (AD-31) | không chạm | không chạm |
     | Khôi phục phiên bản (FR101) | văn bản phiên bản | ~~**người khác dịch** — `segment_version` không mang xuất xứ, nên chọn chiều rẻ (AD-47 ④)~~ 🔵 2026-10-13: xuất xứ của phiên bản; phiên bản `NULL` ⇒ **người khác dịch** (AD-55) |
     | Mọi hàng còn lại của AD-47 ③ | văn bản vừa ghi | đúng giá trị vừa ghi vào `translation_origin` |

     Lượt khôi phục **không** ghi `translation_origin` (AD-47 ⑤); nhánh hỏi lại (`needs_confirmation`) không ghi cột nào.
  3. **Một đường ghi, có cổng canh.** Mọi `UPDATE` ghi `target_text` không-phải-người-dùng đi qua **một** hàm Rust ghi `target_text`, hai cột mốc, `translation_origin` và `status` trong **một** câu lệnh; mọi `INSERT INTO segment` mang `target_text` ghi đủ hai cột mốc. Một cổng đọc dòng mã đỏ khi một câu SQL ghi `target_text` mà không ghi `baseline_target_text` — miễn trừ có tên duy nhất: flush.
  4. **Một hàm phân xử duy nhất** — hàm thuần trong `core/segment/`, `commands/` chỉ gọi nó; không chỗ nào khác so văn bản với mốc. Đầu vào: `target_text`, hai cột mốc đọc trong cùng giao dịch với lượt ghi nó phục vụ. Kết quả: `target_text` rỗng sau `trim` ⇒ `''`; khác `baseline_target_text` sau `trim` + NFC, **hoặc** `baseline_translation_origin` rỗng ⇒ *tôi dịch*; còn lại ⇒ `baseline_translation_origin`, và một giá trị ngoài tập ⇒ từ chối, không ghi gì. Bảng xuất xứ của AD-31 lúc xác nhận **và** giá trị mỗi segment nguồn đưa vào ④ của AD-47 — cả gộp lẫn tách — đều là kết quả hàm này; một mảnh mới có văn bản rỗng mang `''`.
  5. **Hai cột mốc không đi qua IPC, theo cả hai chiều.** `confirm_segment` nhận đúng `segment_id`; webview không giữ, không gửi, không nhận mốc; không DTO nào mang khoá `baseline_*` — `ipc_contract` ghim cả hai vế. `translation_origin` trên dây chỉ để hiển thị, không bao giờ được gửi ngược về. Ngoại lệ *"văn bản đang gõ"* của AD-1 không đổi; Quyết định #2(b) hết hiệu lực.
  6. **Bước 28 của `project.db`** thêm hai cột rồi gán `baseline_target_text = target_text`, `baseline_translation_origin = translation_origin` cho **mọi** hàng, kể cả hàng về hưu — chụp mốc đúng như lượt nạp Chương trước `AD` này đã chụp; không `NULL`. ⚠️ **Cái mất, ghi ra:** câu viết lại mà chưa ký trước bước 28 vẫn ra *người khác dịch*; câu đã ký *tôi dịch* rồi sửa ngược đúng về văn bản không-phải-người-dùng gốc mà chưa ký lại trước bước 28 ra *tôi dịch*. Văn bản gốc đó chưa từng được lưu, nên không bước di trú nào lấy lại được.
  7. **Đổi gì / không đổi gì.** AD-47: hàng *"Nạp Chương"* của ③ thay theo mục 2; ⑤ đặt mốc xuất xứ *người khác dịch*; ④ giữ luật đồng thuận/bất đồng, chỉ được khoá đầu vào (mục 4). AD-31: hai bảng và hợp đồng phụ giữ nguyên chữ — *"bản lúc nạp segment"* nay là `baseline_target_text`, và nhánh *"mốc xuất xứ rỗng ⇒ tôi dịch"* là hệ quả của AD-47 ①(b), không phải hàng thứ ba. AD-35, AD-5, AD-1 không sửa một chữ.

  → bằng chứng: `ad-brief-2026-10-01-moc-so-xuat-xu-luu-phia-rust.md` · `reviews/review-ad-50-*-2026-10-01.md` · `.memlog.md`.

### AD-51 — Diff nguồn của gợi ý khớp mờ tính phía Rust trong `core/matching`, một hàm thuần cho cả Epic 7 và Epic 8; nhận một gợi ý là lượt ghi *người khác dịch*

- **Binds:** C3, C5, C6 (như AD-17) · C7, C9 (như AD-47) — Story 7.5, `core/matching`, `commands/segment.rs::write_non_user_target`, Diff Viewer của Epic 8, bảng Stack, hàng Deferred.
- **Prevents:** (1) hai cài đặt diff — một cho dải TM ở Epic 7, một cho Review Mode ở Epic 8 — tô hai kiểu cho cùng một cặp văn bản; đúng lớp hỏng mà AD-17 chặn cho Matcher; (2) Rust trả offset byte còn webview chỉ số theo UTF-16, nên diff tiếng Trung tô lệch ký tự mà không lỗi nào ném; (3) một cơ chế ghi `target_text` thứ tư (nhận gợi ý khớp mờ) không khai xuất xứ, và `write_non_user_target` ghi nó thành xuất xứ của lượt gần nhất — đúng im lặng mà AD-47 sinh ra để chặn; (4) hàng Deferred *"`similar` vs `dissimilar`"* bị đóng bằng mô tả trên trang crate thay vì bằng dữ liệu (NFR15).
- **Rule:**

  1. **Diff tính phía Rust, trong `core/matching`, một hàm thuần** cạnh hàm chấm điểm, không I/O (AD-13/15). Chữ ký ý định: `diff_spans(old: &str, new: &str, lang: MatchLang) -> Vec<DiffSpan>`. Không crate diff nào được `use` ngoài module này; webview không tính diff.
  2. **Hình dạng trên dây.** `DiffSpan { kind: equal | delete | insert, text }` — **văn bản, không offset** (mỗi ký tự Hán là 3 byte UTF-8 nhưng 1 đơn vị UTF-16, nên hai hệ chỉ số lệch ngay ở câu tiếng Trung bình thường). `text` là dữ liệu người dùng (AD-21 không bị chạm); webview render nó như văn bản thuần (AD-16).
  3. **Chiều và bất biến dựng lại.** `old` = nguồn của cặp TM, `new` = nguồn của segment đang mở. Ghép `equal` + `delete` ra đúng `old`; ghép `equal` + `insert` ra đúng `new`; một ca kiểm khoá bất biến này trên mọi cặp của bộ đo.
  4. **Chuẩn hoá đầu vào: `trim` + NFC cả hai vế**, cùng phép AD-50 mục 4 dùng khi so mốc, nên diff và phép phân xử không bất đồng về "hai chuỗi này có giống nhau không". Sau NFC dấu thanh hợp vào chữ gốc, nên không cần diff cấp grapheme và không bật feature `unicode`.
  5. **Crate và độ mịn (phương án A, Ice chọn 2026-10-02).** `similar` =3.1.1 (Apache-2.0), feature mặc định, Myers. `MatchLang` Trung ⇒ `diff_chars`; Anh/Latin ⇒ `diff_words`. **Bước gộp do dự án viết, cùng module:** mỗi thay đổi `equal` mà `similar` trả ra (một ký tự ở đường Trung, một token từ hoặc khoảng trắng ở đường Anh/Latin) dài **≤ 2 ký tự** và kẹp giữa hai thay đổi bị gộp vào vùng đổi — đúng phép đã đo; bước gộp bảo toàn bất biến mục 3. Độ mịn và bước gộp là chi tiết bên trong hàm: đổi chúng không đổi `DiffSpan`.
  6. **Chỉ diff hàng được hiển thị:** lệnh đọc gợi ý chấm điểm mọi cặp, chỉ tính diff cho tối đa 3 hàng đã chọn (spec 7.5); không diff cho cặp dưới ngưỡng.
  7. **Một thư viện cho Story 7.5 *và* Diff Viewer của Epic 8** (Review Mode truyền ngôn ngữ đích, độ mịn theo từ cho chữ Latin). Crate nằm sau một hàm và một kiểu trên dây ⇒ lật crate chỉ thay thân một hàm, webview không đổi.
  8. **AD-47 ③ thêm đúng một hàng, danh mục vẫn ĐÓNG:** *Nhận gợi ý TM khớp mờ (FR59)* ⇒ **người khác dịch**. Hệ quả theo AD-50 mục 2 (không phải luật mới): hai cột mốc và `translation_origin` = văn bản cặp vừa nhận / `other`, `status` = `draft`, không `SegmentVersion`. Sửa một ký tự rồi ký ⇒ hàm phân xử cho *tôi dịch*; ký không sửa ⇒ *người khác dịch* **kể cả khi cặp gốc là của tôi** (Ice nhận hệ quả này 2026-10-02: chiều rẻ theo AD-47 ④ — khai *người khác dịch* cho chữ của chính mình chỉ làm một cặp TM bị `RagInjector` xếp sau, chiều ngược đầu độc kho). Khác Story 7.4 (khớp 100% giữ xuất xứ cặp): dưới 100% văn bản đã bị người dịch coi là *chưa đúng*.
  9. **Hàng Deferred và Story 8.1.** Hàng *"`similar` vs `dissimilar`"* chuyển từ "chưa chốt" sang **"đã chốt cho nguồn TM bằng số đo; còn một phép xác nhận trên chữ đích tiếng Việt"**. Story 8.1 **không bị xoá**: AC *"chạy cả hai trên bản review thật"* và *"văn bản tiếng Việt nhiều dấu"* vẫn đúng và chưa thoả — bộ đo không có câu đích tiếng Việt nào. 8.1 co lại thành xác nhận hoặc lật crate trên bản review thật. AC giấy phép của 8.1 được AD này thoả (mục 10). 🔵 2026-10-08: Story 8.1 giữ `similar` sau khi đo trên câu tiếng Việt thật với vết sửa tạo bằng mã; không có cặp review thật, Ice chấp nhận (`ad-51-draft.md` Phần 7).
  10. **Giấy phép (NFR15), đã đọc trong mã nguồn ĐÃ TẢI.** `similar-3.1.1`: `Cargo.toml` `license = "Apache-2.0"`, `LICENSE` là Apache 2.0 nguyên văn, không `NOTICE`, không header riêng từng tệp, không Exhibit B; feature mặc định không kéo gói nào; `edition = "2024"`, `rust-version = "1.85"` khớp dự án. Apache-2.0 → GPL-3.0-or-later hợp lệ. Bảng Stack ghi đúng một hàng cho `similar` trước khi `Cargo.toml` thêm nó.
  11. **Đổi gì / không đổi gì** *(khuôn AD-46/50)*: AD-47 ③ — đúng một hàng (mục 8), các hàng khác và ④⑤⑥ không đổi chữ; ⑥ — hàng mới rơi về vế *của người khác*, tập giá trị FR117 không nới. AD-50, AD-17, AD-18 — không sửa chữ.

- **Phương án bị loại (B):** `dissimilar` =1.0.11 (Apache-2.0; MIT chỉ cho phần riêng của bản Rust), 0 mã dự án nhưng không chọn được độ mịn. Đo trên `en_real` (22 cặp): 35 điểm cắt giữa từ, 15 đoạn đổi 1 ký tự, 8 đảo `equal` ≤ 2, so với 0 / 0 / 0 của `similar` theo từ + gộp; trên tiếng Trung hai bên gần như hoà. Loại vì tiếng Anh là chỗ hai crate thực sự khác nhau, và Epic 8 cần đường diff theo từ cho chữ Việt. Còn chấp nhận được nếu phạm vi chỉ là tiếng Trung. ⚠️ Giới hạn số đo: `zh_real` chỉ 18 cặp tiêu đề/chân trang, `zh_edit` có vết sửa nhân tạo, chưa đo tiếng Việt; thời gian đo trên máy tải nặng, không dùng làm ngưỡng NFR.

  → bằng chứng: `ad-51-draft-2026-10-02.md` (Phần 3 số đo, Phần 4 giấy phép) · `ad-brief-2026-10-02-diff-khop-mo-tm.md`.

### AD-52 — Bản reviewer đã nhập lại sống trong `project.db`, mỗi Chương tối đa một bản, chỉ lượt xác nhận nhập ghi, bất biến sau khi nhập

- **Binds:** C8, C9 — Story 8.9 (nhập lại), 8.10 (alignment), 8.11–8.13 (Review Mode, chấp nhận từng thay đổi), 8.14–8.15 (thu hoạch, FR95); `core/export/`, `core/store/schema.rs`, mọi đường gộp hoặc tách Chương trong `commands/chapter.rs`.
- **Prevents:**
  1. Mỗi story của Epic 8 tự đặt một chỗ lưu riêng cho cùng một bản reviewer.
  2. Nhập lại lần hai sinh ra hai bản sống của một Chương, khiến Review Mode và thu hoạch chọn hai bản khác nhau và FR54 đếm trùng.
  3. Gộp hoặc tách Chương để lại bản reviewer trỏ vào một ranh giới không còn tồn tại, hoặc vào một Chương đã bị xoá, rồi alignment hay thu hoạch chạy trên đó mà không báo gì.
  4. Hai người ghi hiểu khác nhau về hình dạng một hàng (một ô hay một đoạn; `NULL` hay `''`).
  5. Lượt nhập ghi vào `segment`, tức một người ghi `target_text` ngoài danh mục đóng AD-47 ③.
- **Rule:**

  1. **Hai bảng trong `project.db`, chỉ chứa văn bản thuần (AD-16).**
     - `review_chapter`: mỗi Chương một hàng. Cột: `chapter_id` **`UNIQUE`**, `file_name`, `file_kind` (`docx` | `md`), `imported_at`, `stale_at` (`NULL` nghĩa là còn dùng được). Hai cột thời điểm dùng cùng định dạng với `chapter.created_at`.
     - `review_row`: nội dung đọc được từ tệp, theo thứ tự. Cột: `review_chapter_id`, `ord`, `kind` (`text` | `alt` | `caption`), `source_text`, `target_text`.
     - Đơn vị sống là **Chương**, không phải lần nhập: một tệp mới có thể thay bản reviewer của vài Chương trong khi bản của các Chương khác vẫn đến từ tệp cũ.
  2. **Hợp đồng của một hàng `review_row`.**
     - **Hạt:** một hàng là một đơn vị của tệp, tức một hàng bảng `.docx` hoặc một đoạn `.md`. Mỗi dòng alt-text và mỗi dòng chú thích trong dòng ảnh `.md` là một hàng riêng (`kind` = `alt` hoặc `caption`). Bản `.docx` hai cột đưa alt-text và chú thích ra thành hàng văn bản thường, nên mọi hàng `.docx` đều là `kind = 'text'`.
     - **Đoạn bên trong:** một ô có nhiều đoạn thì nối các đoạn bằng đúng một `\n`, cùng ký hiệu AD-46 dùng trong `target_text`.
     - **Thứ tự:** `ord` bắt đầu từ 0, liền mạch, `UNIQUE(review_chapter_id, ord)`.
     - **Nguồn:** `source_text` là `NULL` khi và chỉ khi tệp là `.md` (tệp đó không mang nguồn). Ô trái rỗng của `.docx` ghi `''`.
     - **Đích:** `target_text` là `NOT NULL`, và `''` nghĩa là reviewer đã xoá chữ.
     - Hàng ảnh không được lưu: tham chiếu ảnh không phải chữ reviewer sửa.
  3. **Một người ghi duy nhất.** Lượt xác nhận nhập (FR90) trong `core/export/` làm mọi việc trong **một** giao dịch:
     - Khớp lại tệp với Tác phẩm ngay trong giao dịch. Tập Chương ra khác bản xem trước thì huỷ, không ghi gì.
     - Xoá bản cũ của mỗi Chương bị thay, cùng mọi hàng phụ thuộc theo mục 6.
     - Chèn `review_chapter` và `review_row`. Thay bản luôn là `DELETE` rồi `INSERT` với id `AUTOINCREMENT` mới, không bao giờ `REPLACE`.

     Trước khi người dùng xác nhận thì không ghi gì cả. Lượt nhập không chạm `segment`, nên AD-47 ③ giữ nguyên.
  4. **Nhập lần hai thay bản cũ.**
     - `UNIQUE(chapter_id)` là phép cưỡng chế, không phải quy ước, nên không có vị từ "bản mới nhất" nào cho người đọc tự cài.
     - Bản xem trước phải nêu Chương nào đang có bản reviewer sắp bị thay, kèm phần việc nối tay hay chấp nhận nào sẽ mất cùng nó.
     - `review_row` **bất biến sau khi nhập**: hàng chỉ mất đi khi bản của Chương bị thay hoặc bị xoá theo mục 5. Alignment, chấp nhận thay đổi và thu hoạch đều không sửa nó.
  5. **Đổi ranh giới Chương.**
     - **Gộp B vào A:** trong chính giao dịch gộp, bản reviewer của B bị **xoá** cùng mọi hàng phụ thuộc, theo khuôn `chapter_position`. A nhận `stale_at`.
     - **Tách A:** A nhận `stale_at`, không xoá gì và không mang bản sang Chương mới.
     - **Lời báo:** Review Mode nói rõ Chương đã đổi sau lúc nhập (và khi có, một bản reviewer của Chương bị gộp đã bị bỏ), rồi mời nhập lại tệp.
     - **Cổng canh:** một cổng quét dòng mã đỏ khi một chỗ nào đó `DELETE FROM chapter` hoặc ghi `segment.chapter_id` mà cùng hàm không chạm `review_chapter`. Đối chứng: gỡ câu ghi `review_chapter` khỏi đường gộp hoặc tách thì đúng ca đó đỏ.
  6. **Hàng phụ thuộc và người đọc.**
     - Mọi bảng trỏ vào bản reviewer (kết quả alignment, trạng thái chấp nhận) khoá theo `review_chapter_id` và bị xoá trong cùng giao dịch xoá bản đó.
     - Mọi người đọc (alignment, Review Mode, chấp nhận, thu hoạch) đi qua **một hàm đọc** trong `core/export/`. Hàm này trả lỗi có kiểu, *lỗi thời* hoặc *không có bản*, chứ không bao giờ trả danh sách rỗng thay cho hai trạng thái đó.
  7. **Alignment (FR91) và các trạng thái sau nó.**
     - Phần máy của alignment chạy ngay sau lượt xác nhận nhập, không chờ Review Mode. Kết quả của nó, kể cả phần người dùng nối tay, được lưu bền trong một thực thể do 8.10 sở hữu và thiết kế. Thực thể đó không ghi đè `review_row`.
     - Liên kết tới segment không được trỏ im lặng vào segment đã về hưu. Nó được dời trong cùng giao dịch gộp hoặc tách segment, theo khuôn `navigation_segment_id` trong `write_regroup`.
     - Trạng thái chấp nhận hoặc bỏ qua từng thay đổi (FR94) do 8.13 sở hữu và khoá theo hàng reviewer.
     - Thu hoạch (FR95) đọc các cặp alignment đã khớp, nên chạy được khi Review Mode chưa từng mở.
     - Thuật toán alignment vẫn ở hàng Deferred.
  8. **Đổi gì / không đổi gì:**
     - Sơ đồ ER thêm `REVIEW_CHAPTER` và `REVIEW_ROW`.
     - Bản đồ năng lực C8 thêm AD-52.
     - AD-38, AD-16, AD-46 và AD-47 không sửa chữ nào.

- **Phương án bị loại:**
  - **Một cột `segment_id` trên `review_row`:** sai với `.md`. Một đoạn `.md` gom nhiều segment theo cờ kết đoạn (AD-46), và reviewer có thể gộp đoạn, nên quan hệ là nhiều–nhiều.
  - **Một blob JSON mỗi Chương:** SQL không đếm hay lọc được, và 8.10 cùng 8.14 sẽ phải tự giải JSON.
  - **Mang bản reviewer theo khi gộp hoặc tách:** trước alignment không biết cắt ở đâu.
  - **Xoá bản của Chương còn sống khi gộp hoặc tách:** mất bản đang review mà không có lời báo.
  - **Giữ bản của Chương đã bị xoá ở trạng thái lỗi thời:** bản đó vô hình vĩnh viễn, không đường nào đọc tới.
  - **Giữ lịch sử mọi lần nhập:** FR54 đếm trùng, và mỗi người đọc phải tự cài vị từ "bản mới nhất".
  - **Dấu vân tay ranh giới** (số segment sống, min/max `segment.id`): gộp hay tách câu trong Editor cũng đổi dấu vân tay, nên báo lỗi thời giả.

  → bằng chứng: `ad-brief-luu-ban-reviewer.md` · `reviews/review-ad-52-{rubric,reality,adversarial}-2026-10-08.md` · memlog 2026-10-08.

### AD-53 — Chấp nhận đề xuất proofreader là lượt ghi không-phải-người-dùng mang xuất xứ theo loại phát hiện; ghi nhớ "không phải lỗi" khoá theo chữ ký, không theo segment

- **Binds:** C7, C9 — Story 9.4 (chấp nhận, hoàn lại, bỏ qua trong phiên), 9.6 (ghi nhớ bền), 9.2 (loại phát hiện mới), 9.3 (phạm vi quét rộng); `commands/segment/`, `commands/proofread.rs`, `core/ai/proofread.rs`, `core/segment/`, thực thể `PROOF_IGNORE` trong `project.db`.
- **Prevents:**
  1. Proofreader đặt văn bản vào `target_text` mà không khai xuất xứ, đúng im lặng AD-47 chặn. Ba lối dễ dãi đều sai nhãn có hệ thống: chép khuôn FR94 (*người khác dịch*) thì mọi câu của chính người dùng có một lỗi được sửa bị hạ trong TM; đi qua bộ đệm gõ thì câu AI hay câu song ngữ sửa một ký tự thành *tôi dịch*; giữ xuất xứ cho mọi loại thì một bản model dịch lại (đề xuất của 9.2) đặt vào câu người dùng gõ cũng thành *tôi dịch*. Hai lối sau là chiều đắt của AD-47 ④.
  2. Lệnh chấp nhận áp đề xuất vào văn bản đã khác văn bản lúc quét, hay vào sai lần xuất hiện của một cụm lặp, và thay nhầm một khoảng; hoặc lượt flush kế tiếp ghi đè lượt chấp nhận trong khi dải vẫn báo *đã chấp nhận*.
  3. 9.4 và 9.6 mỗi bên tự định nghĩa "cùng một phát hiện" và tự viết phép kiểm. Khoá theo `segment.id` thì ghi nhớ chết khi gộp/tách. Khoá có giải thích hay đề xuất của model thì lần quét sau nói khác đi là báo lại, FR84 hỏng. Khoá theo cụm trần cho mọi loại thì một lần bỏ qua giấu luôn lỗi thật ở câu khác.
  4. Mỗi lượt chấp nhận hỏi *"không hoàn tác được"* theo AD-49 (iii), vì chỉ lượt ký tạo `segment_version`: trên một câu đã ký, mọi lượt chấp nhận sau lượt đầu đều hỏi.
  5. Kết quả quét nói *"0 phát hiện"* khi thật ra phát hiện đã bị lọc, bị gộp vào cụm lặp, hay đến muộn sau khi người dùng đã đổi Chương.
- **Rule:**

  1. **Loại phát hiện là một tập đóng trong `core/segment/`.** `core/ai/` gán loại; `commands/segment/` đọc nó mà không import `core::ai` (AD-13 không đổi). Mỗi loại khai hai thuộc tính, trong cùng lượt thêm loại đó:

     | Loại | Chữ ký ghi nhớ (mục 7) | Xuất xứ khi chấp nhận hoặc hoàn lại (mục 2) |
     |---|---|---|
     | chính tả | theo cụm | phân xử văn bản trước lượt ghi |
     | ngữ pháp | theo cụm và ngữ cảnh | phân xử văn bản trước lượt ghi |
     | mọi loại đối chiếu của 9.2 | theo cụm và ngữ cảnh | **người khác dịch** — đề xuất là bản model dịch lại có nhìn bản gốc |

     Chuỗi trên dây của mọi loại định nghĩa ở đây; `core/ai/proofread.rs` ánh xạ nhãn trong phản hồi của model vào tập này, nhãn lạ đếm vào `unlocated`. Webview gửi lại đúng loại nó nhận trên dây; một loại ngoài tập ⇒ từ chối, không ghi gì.

     ⚠️ **Cái mất, ghi ra:** loại do model gán, nên cùng một cụm bị gọi là chính tả ở lượt quét này và ngữ pháp ở lượt sau thì đổi khoá và báo lại; chữ ký của loại 9.2 chỉ mang văn bản đích, không mang cụm nguồn. 9.8 đo cả hai qua tỷ lệ báo động giả.
  2. **Lượt ghi.** Chấp nhận một đề xuất là lượt ghi không-phải-người-dùng (AD-47 ①): một command rời trong `commands/segment/`. Webview flush segment trước, theo khuôn của mọi lượt ghi rời. Trong một giao dịch, sau phép kiểm ở mục 4:
     - văn bản mới là văn bản cũ với khoảng `[start, end)` thay bằng chữ đề xuất, **nguyên văn** (không chuẩn hoá);
     - `write_non_user_target` ghi mốc bằng văn bản mới, và ghi cả `baseline_translation_origin` lẫn `translation_origin` bằng xuất xứ theo loại (mục 1). *Phân xử văn bản trước lượt ghi* nghĩa là kết quả hàm phân xử AD-50 mục 4 chạy trên văn bản **cũ** cùng hai cột mốc đang lưu; nó báo giá trị ngoài tập ⇒ từ chối;
     - `status` về `draft`, không tạo `SegmentVersion`;
     - văn bản mới rỗng sau `trim` ⇒ `ai_proofread.text_would_be_empty`, không ghi gì.

     **AD-47 ③ thêm đúng một hàng, danh mục vẫn ĐÓNG:** *Chấp nhận hoặc hoàn lại đề xuất proofreader (FR83)* ⇒ xuất xứ theo loại. Hàng này chỉ dùng giá trị đã có trong tập, nên không thêm vế nào vào AD-47 ⑥. Ký ngay sau khi chấp nhận, không sửa thêm:

     | Câu trước lượt chấp nhận | Chính tả, ngữ pháp | Loại của 9.2 |
     |---|---|---|
     | Người dùng đã gõ, kể cả câu đã ký | *tôi dịch* | *người khác dịch* |
     | Câu AI, FR59 hay FR94 chưa sửa | *người khác dịch* | *người khác dịch* |
     | Câu nhập song ngữ chưa sửa | *nhập từ tài liệu song ngữ* | *người khác dịch* |
     | Câu TM 100% chưa sửa | xuất xứ của cặp TM | *người khác dịch* |

     ⚠️ **Cái mất, ghi ra:** một đề xuất ngữ pháp viết lại cả một mệnh đề trong câu của người dùng vẫn mang *tôi dịch*. Khi văn bản trước lượt ghi là chữ người dùng gõ đè lên một lượt ghi không-phải-người-dùng, mốc cũ mất: gõ lại đúng nguyên văn lượt ghi gốc rồi ký ra *tôi dịch*, không còn ra xuất xứ gốc.
  3. **Đường lui: ngăn hoàn lại, ngoại lệ có tên duy nhất của AD-49.** Lệnh hoàn lại là cùng phép thay khoảng với tham số đảo: khoảng `[start, start + độ dài UTF-16 của chữ đề xuất)` thay lại bằng cụm gốc, cùng phép kiểm, cùng luật xuất xứ theo loại. Mỗi segment có một ngăn hoàn lại trong bộ nhớ webview, chỉ hoàn lại được lượt chấp nhận sau cùng (LIFO), không hỏi. Cả hai lệnh là command trong `CommandRegistry` (AD-34), đăng ký phía Rust trong `lib.rs`. 🔵 2026-10-13: lệnh hoàn lại mang thêm `decision_id` của lượt chấp nhận (AD-56). Đây là đường duy nhất từ proofreader tới `target_text` (FR85); 9.4 dựng cổng canh vế đó.
     - Chính tả và ngữ pháp: ký ngay sau khi hoàn lại ra cùng kết quả như trước lượt chấp nhận, và `target_text` về đúng byte cũ. Gõ thêm rồi mới ký thì không bảo đảm (mục 2 ⚠️).
     - Loại của 9.2: hoàn lại để câu mang *người khác dịch* kể cả khi câu cũ là của người dùng — chiều rẻ; xuất xứ cũ không đi qua IPC (AD-50 mục 5) nên không có gì để trả về.
     - Lớp AD-49: chấp nhận thuộc lớp (i) chừng nào ngăn hoàn lại còn mục của nó. Khi ngăn mất (mục 5), cụm gốc không còn bản sao nào mà lượt chấp nhận đã không hỏi — đây là ngoại lệ có tên thứ hai, của lớp (iii). Đã nhận để không hỏi ở mỗi lượt chấp nhận: cái bị thay là một cụm do model chỉ ra, không phải cả câu.
  4. **Một hàm kiểm, dùng chung.** Chấp nhận, hoàn lại và *không phải lỗi* (mục 7) mang `segment_id`, văn bản mong đợi, `start`, `end` (UTF-16) và cụm mong đợi; webview cắt cụm từ `scanned_text`. Cả ba gọi **một** hàm `pub(crate)` trong `commands/segment/`, chạy trong giao dịch ghi, trả lỗi có kiểu theo thứ tự, và lỗi nào cũng không ghi gì:
     - segment về hưu ⇒ `segment.retired`;
     - segment ngoài Chương đang mở ⇒ `segment.not_in_open_chapter`;
     - văn bản khác văn bản mong đợi (so bằng byte) ⇒ `ai_proofread.text_changed`;
     - khoảng nằm ngoài chuỗi, rỗng, hoặc cắt đôi một cặp surrogate ⇒ `ai_proofread.range_invalid`;
     - `text[start..end)` khác cụm mong đợi ⇒ `ai_proofread.text_changed`.

     Không chỗ nào khác so văn bản mong đợi của proofreader với `target_text`; 9.4 dựng cổng canh vế đó cùng cổng ở mục 3.
  5. **Phát hiện sống bao lâu.** Phát hiện chỉ đúng khi `target_text` bằng byte với `scanned_text` — không chuẩn hoá, vì vị trí là đơn vị UTF-16 trên đúng chuỗi đó.
     - `scanned_text` luôn là **cả** segment, kể cả khi quét theo vùng chọn (9.3).
     - Mỗi lượt quét mang một thế hệ; kết quả mang thế hệ cũ hơn lượt reset gần nhất bị bỏ, kể cả lô đến muộn của một lượt quét cả Chương.
     - Webview xoá phát hiện và ngăn hoàn lại của một segment khi: người dùng gõ vào nó; webview nhận văn bản mới của segment từ bất kỳ lượt ghi rời nào khác hay từ gộp/tách; segment về hưu. Đổi Chương hay Tác phẩm thì reset tất cả. Phép kiểm ở webview chỉ để vẽ; bên quyết định là mục 4.
     - Cụm trích xuất hiện hơn một lần trong segment, với loại theo ngữ cảnh, thì không được đặt vị trí: đếm vào `ambiguous`, hiện trên dải, không chấp nhận được. Với chính tả, đặt ở lần xuất hiện đầu chưa bị chiếm như 9.1.
     - Kết quả quét mang `unlocated`, `ambiguous`, `filtered` (mục 7) và `not_scanned` — số segment trong phạm vi mà lô của nó lỗi hay bị huỷ — để *"0 phát hiện"* không đứng thay cho một trong bốn trạng thái đó. Hình dạng một phát hiện trên dây của 9.1 không đổi; `Done` thêm `ambiguous` (9.4), `filtered` (9.6) và `not_scanned` (9.3).
  6. **Đua với ô đang soạn, và nhiều phát hiện trên một segment.** Ô của segment khoá gõ trong lúc lệnh chấp nhận hay hoàn lại đang chạy. Webview chỉ áp văn bản Rust trả qua `replaceEditorSegment`, đường mọi lượt ghi rời dùng; lượt flush kế tiếp vì thế chở đúng văn bản đã chấp nhận. Sau lượt ghi, webview dời vị trí các phát hiện còn lại và các mục trong ngăn hoàn lại của segment đó, với `[s, e)` là khoảng vừa bị thay trong văn bản cũ: phát hiện có `end ≤ s` giữ nguyên; có `start ≥ e` dời đúng chênh lệch độ dài UTF-16; còn lại là chồng lên, bỏ. Văn bản mong đợi mới là văn bản Rust trả. Phép kiểm cụm ở mục 4 giữ cho một lần dời sai không ghi sai. Không quét lại sau mỗi lần chấp nhận (FR82).
  7. **"Bỏ qua" và "không phải lỗi" là hai thao tác.** *Bỏ qua* (FR83, 9.4) đóng một phát hiện trong bộ nhớ webview, không gọi Rust, không lưu gì. 🔵 2026-10-13: *Bỏ qua* nay gọi một command Rust và lưu một hàng `proof_decision`, vẫn không ghi nhớ (AD-56). *Không phải lỗi* (FR84, 9.6) là ghi nhớ bền: một command trong `commands/proofread.rs`, gọi hàm kiểm ở mục 4, ghi `PROOF_IGNORE` trong `project.db` — phạm vi Tác phẩm là cấu trúc, không phải một cột lọc. Chữ ký **không** chứa `segment.id`, vị trí, giải thích hay đề xuất; lưu văn bản thuần, không băm.
     - **Cụm:** `text[start..end)` sau `trim` + NFC, cùng phép AD-50 mục 4 dùng.
     - **Theo cụm (chính tả):** khoá `(loại, cụm)`, khớp khi bằng nhau, im trong cả Tác phẩm.
     - **Theo cụm và ngữ cảnh (ngữ pháp, loại của 9.2):** khoá `(loại, cụm, ngữ cảnh trước, ngữ cảnh sau)`. Ngữ cảnh trước là tối đa N ký tự Unicode cuối của NFC(`text[..start]`), ngữ cảnh sau là tối đa N ký tự đầu của NFC(`text[end..]`). Khớp khi `loại` và `cụm` bằng nhau và, ở mỗi phía: phía đã lưu **rỗng** chỉ khớp phía hiện tại cũng rỗng; phía đã lưu không rỗng khớp khi nó là đuôi (phía trước) hoặc đầu (phía sau) của phía hiện tại. Gộp segment chỉ làm ngữ cảnh dài ra nên ghi nhớ sống sót, trừ khi cụm nằm sát biên segment (phía rỗng); tách hay sửa chữ trong vùng N quanh cụm thì báo lại.
     - Chữ ký và phép khớp là **một** hàm thuần trong `core/ai/proofread.rs`, dùng chung cho lệnh *không phải lỗi* và bước lọc.
     - **N** là một hằng số trong `core/ai/proofread.rs`, 9.6 chốt trước khi hàng đầu tiên được lưu. Sau đó N chỉ được tăng; giảm N làm chết ghi nhớ đã lưu và phải đi cùng một bước di trú.
     - Lọc là một hàm thuần trong `core/ai/proofread.rs`, nhận danh sách ghi nhớ đọc trong bước chuẩn bị lượt quét, chạy trước khi kết quả ra dây; webview không nhận phát hiện đã ghi nhớ.
     - 9.6 sở hữu: bước di trú thêm `PROOF_IGNORE`, đường dẫn thứ sáu trong danh sách cho phép của `ai_boundary` cho hàm lọc, và ngoại lệ có tên cho phép thử *"`commands/proofread.rs` không ghi `project.db`"*.
  8. **Đổi gì / không đổi gì:** AD-3 — ghi nhớ proofreader rời danh sách dữ liệu tham chiếu `segment.id` (🔵 tại chỗ); AD-4 — câu Prevents nhắc ghi nhớ proofreader nhận 🔵. AD-47 ③ — đúng một hàng (mục 2); ①②④⑤⑥ không đổi chữ. AD-49 — câu *"không trạng thái hoàn tác nào sống qua một lượt ghi"* và lớp (iii) nhận 🔵 nêu hai ngoại lệ có tên ở mục 3; lớp (i)(ii) không đổi chữ. AD-50, AD-35, AD-13, AD-15, AD-1 — không đổi chữ. Consistency Conventions: dòng *Ghi nhớ proofreader* trỏ AD-53. Bản đồ năng lực C7 thêm AD-47, AD-49, AD-50, AD-53.

- **Phương án bị loại:**
  - **Ghi rời, xuất xứ *người khác dịch* cho mọi loại (khuôn FR94):** hạ hàng loạt câu của chính người dùng trong TM khi proofreader chạy trên cả Chương trước lúc bàn giao; theo đúng khuôn FR94 thì hỏi k−1 lần cho k lượt chấp nhận trên một câu đã ký, k lần trên câu nháp chưa ký.
  - **Giữ xuất xứ cho mọi loại:** bản model dịch lại của 9.2 đặt vào câu người dùng gõ ký thành *tôi dịch*, chiều đắt.
  - **Đi qua bộ đệm gõ rồi flush (AD-35):** câu AI hay câu song ngữ sửa một ký tự rồi ký thành *tôi dịch*; phải sửa AD-35 đoạn 2 (thao tác dứt khoát không đi qua bộ đệm gõ); phép từ chối khi văn bản đã khác nằm ở webview, trái AD-1; và văn bản không do người dùng gõ đi qua bộ đệm gõ, làm mờ định nghĩa ở AD-47 ①.
  - **Bỏ lệnh hoàn lại, hỏi theo AD-49 (iii):** k−1 hoặc k lần hỏi như trên.
  - **Ghi nhớ theo cụm cho mọi loại:** một lần bỏ qua một cụm chung, hay một phát hiện đối chiếu, giấu luôn lỗi thật của cụm đó ở câu khác.
  - **Ghi nhớ theo cụm và ngữ cảnh cho mọi loại:** tên riêng bị báo lại ở mọi câu khác chứa nó, đúng lớp báo động giả FR84 sinh ra để diệt.
  - **Quét lại sau mỗi lượt chấp nhận:** một lượt gọi AI cho mỗi lần bấm, trái FR82.
  - ⚠️ Giới hạn số đo: không có dữ liệu dùng thật — 47 `.atproj` trên máy Ice là bản thử, nhiều nhất 17 segment. Bảng xuất xứ ở mục 2 suy từ mã của hàm phân xử, không chạy thử; reviewer đối chiếu mã đã đi tay qua cặp chấp nhận rồi hoàn lại. Cột gộp/tách của chữ ký suy từ hình dạng khoá.

  → bằng chứng: `.memlog.md` 2026-10-10 · `reviews/review-ad-53-{rubric,reality,adversarial}-2026-10-10.md` · mã đọc: `commands/segment/targets.rs::write_non_user_target`, `commands/segment/review_accept.rs`, `core/segment/translation_origin.rs::arbitrate`, `commands/segment/confirm.rs` (lượt chèn `segment_version` duy nhất), `commands/proofread.rs` (dây 9.1).

### AD-54 — Gỡ chốt bản dịch Glossary là lệnh nghịch đảo của lượt chốt; vòng đời một chiều trừ đúng lệnh đó, khoá bằng cột `pending_confirmed_at`

- **Binds:** C4, C9 — Story 12.20 (FR147), `core/glossary/store.rs`, `core/glossary/candidate_store.rs`, `commands/glossary.rs`, `glossary_entry` ở **cả** `global.db` lẫn `project.db`, dải chốt bản dịch (FR114).
- **Prevents:**
  1. FR147 dựng bằng cách bỏ trigger `glossary_entry_lifecycle_is_one_way`, rồi một `UPDATE translation = NULL` sơ ý ở chỗ khác đưa mục đã chốt về chờ chốt, và mục đó rời prompt trong im lặng.
  2. FR147 dựng bằng xoá rồi chèn lại cùng id để lách trigger: AD-36 nói *một chiều* trong khi mã đi ngược.
  3. Lượt chốt bị giữ trong webview chờ ghi để hoàn tác được: prompt không thấy thuật ngữ trong lúc chờ, đóng app là mất, trái AD-1.
  4. Bốn đường ghi `translation` hiện có (sửa thủ công, thu hoạch review, nhập tệp nhánh `TakeTheirs`, sửa mục đã chốt qua `confirm_translation`) mỗi đường phải tự nhớ xoá dấu gỡ chốt; đường nào quên thì ABORT trên đúng các hàng vừa chốt, mà test dùng hàng không có dấu vẫn xanh.
  5. Một nút gỡ chốt còn sót gỡ nhầm một lượt chốt khác cùng chữ, hay một mục cùng id ở Tác phẩm khác.
  6. Glossary gắn `Mod+Z` và nuốt `⌘Z` gốc của ô bản dịch: sau lượt chốt, tiêu điểm trở về chỗ cũ (`glossaryConfirmStripState.ts::restoreFocusAndSelection`), thường là ô đó.
- **Rule:**

  1. **Vòng đời.** Ba trạng thái của AD-36, một chiều, **trừ đúng một** chiều lùi: *đã chốt → chờ chốt* qua lệnh gỡ chốt, chỉ trên mục mà **lượt chốt FR114** đưa lên đã chốt và bản dịch chưa đổi từ đó. Ứng viên không lùi: `glossary_candidate.resolution` giữ `approved`; mục gỡ chốt quay lại dải chờ chốt, không quay lại bảng chờ (AD-20).
  2. **Hình dạng.** `glossary_entry` thêm `pending_confirmed_at TEXT NULL` ở cả hai kho, cùng một hằng DDL, kèm `CHECK (pending_confirmed_at IS NULL OR translation IS NOT NULL)`. Nghĩa: thời điểm lượt chốt FR114 ghi bản dịch đang có. `NULL` = không gỡ chốt được — mục không lên đã chốt bằng lượt đó, bản dịch đã đổi sau đó, hoặc hàng có trước bậc này. Cột là dữ kiện về **lượt ghi**, không phải trạng thái: `translation IS NULL` vẫn là vị từ duy nhất của *chờ chốt*, đọc qua `is_confirmed()`.
  3. **Ai ghi cột.** Đặt khác `NULL`: chỉ nhánh *chờ chốt → đã chốt* của `confirm_translation`, một câu `UPDATE … SET translation = ?, pending_confirmed_at = <now> WHERE id = ? AND translation IS NULL`; nhánh sửa mục đã chốt của cùng hàm là câu lệnh khác, không đặt cột. Đặt `NULL`: lệnh gỡ chốt (mục 5) và trigger tự xoá (mục 4). Không người ghi `translation` nào khác phải biết cột tồn tại; mọi `INSERT` để nó `NULL`, kể cả `promote_to_global`.
  4. **Trigger, cả hai kho.** Thân mới thay thân cũ của `glossary_entry_lifecycle_is_one_way`:
     - `BEFORE UPDATE OF translation, pending_confirmed_at` `RAISE(ABORT)` khi chiều lùi (`OLD.translation IS NOT NULL AND NEW.translation IS NULL`) không kèm `OLD.pending_confirmed_at IS NOT NULL AND NEW.pending_confirmed_at IS NULL`; và khi `pending_confirmed_at` đi từ `NULL` sang khác `NULL` mà `OLD.translation IS NOT NULL`.
     - `AFTER UPDATE OF translation` khi `OLD.translation IS NOT NULL AND NEW.translation IS NOT OLD.translation AND NEW.pending_confirmed_at IS NOT NULL` ⇒ `UPDATE glossary_entry SET pending_confirmed_at = NULL WHERE id = NEW.id`. Sửa bản dịch đã chốt bằng bất kỳ đường nào xoá quyền gỡ chốt mà không ABORT. Sửa mỗi `note` hay `category` (bản dịch không đổi) không chạm cột.

     Một `UPDATE translation = NULL` không kèm cột mới vẫn bị chặn như hôm nay. Với trigger tự xoá, ABORT chỉ còn bắn ở lỗi lập trình, nên nó ra lỗi kho thô, không ánh xạ sang lỗi có kiểu.
  5. **Lệnh gỡ chốt.** `glossary_unconfirm_translation(tier, id, expected_translation, expected_pending_confirmed_at)`, cả hai giá trị mong đợi là chuỗi bắt buộc, không `Option`; lượt chốt trả `pending_confirmed_at` nó vừa ghi để webview gửi lại. Cùng tầng mã và cùng phép chọn kho theo tầng với lệnh chốt; tầng Work đọc kho từ `OpenWorkState`. Trong một giao dịch, lỗi có kiểu theo thứ tự, lỗi nào cũng không ghi gì:
     - không có hàng ⇒ `glossary.entry_missing`;
     - `translation` khác `expected_translation` (so bằng byte) ⇒ `glossary.translation_changed`;
     - `pending_confirmed_at` khác `expected_pending_confirmed_at`, kể cả `NULL` ⇒ `glossary.not_unconfirmable`.

     🔵 2026-12-24: ca không có hàng trước đây ghi `glossary.not_found`. Story 12.20 dùng lại `glossary.entry_missing`, mã mà lệnh xoá và lệnh đẩy lên Global đã trả cho cùng ca này (Ice chọn); không có mã `glossary.not_found`.

     Thành công ⇒ `SET translation = NULL, pending_confirmed_at = NULL`, không chạm cột nào khác. Truy vấn chèn của AD-36 đọc sống nên mục rời prompt từ lượt lắp kế tiếp; dấu thuật ngữ trên trình soạn làm mới bằng đúng đường làm mới sau lượt chốt.
  6. **Lối vào và vòng đời của nút.** Lối vào duy nhất là nút trên thông báo *Đã chốt* của dải. Nút chết khi dải chuyển sang mục khác hay đóng, khi đổi Chương hay Tác phẩm, và sau bất kỳ lượt ghi Glossary nào khác. Rust không đặt cửa sổ thời gian: điều kiện cho phép là trạng thái hàng ở mục 5. Lệnh là command trong `CommandRegistry` (AD-34), **không có phím mặc định** — `Mod+Z` thuộc vùng gõ (AD-49 ①), người dùng gán phím qua FR22; thông báo hiện phím thật của lệnh khi có, không in cứng `⌘Z`. Mục vừa gỡ chốt vào tập *Để sau* của dải trong phiên, để dải không mọc lại ngay trên chính thuật ngữ đó.
  7. **Lớp AD-49.** Chốt ↔ gỡ chốt là một cặp lớp (i): lượt chốt chỉ đổi `translation` từ `NULL` sang chữ, gỡ chốt trả đúng cột đó về `NULL`. Có đường lui hay không do **trạng thái hàng trên đĩa** quyết, nên đây không phải ngoại lệ của câu *"không trạng thái hoàn tác nào sống qua một lượt ghi"*; webview chỉ nhớ mục vừa chốt để vẽ nút.

     ⚠️ **Cái mất, ghi ra:** chữ người dùng vừa gõ trong dải mất khi gỡ chốt, không bản sao — gỡ chốt là chủ ý huỷ đúng chữ đó, vài giây sau khi gõ. Mục đẩy lên Global (`promote_to_global`) không gỡ chốt được ở cả hai tầng.
  8. **Di trú.** Một bậc trong `GLOBAL_MIGRATIONS` và một bậc trong `PROJECT_MIGRATIONS`, sau bậc của Story 12.19 (thứ tự ở AD-57 mục 9). Story 12.20 thêm một phép kiểm lược đồ trên cả hai kho sau bậc cuối: cột và cả hai trigger có mặt. Mọi bậc dựng lại bảng `glossary_entry` sau này chép cột và dựng lại cả hai trigger; phép kiểm đó đỏ nếu quên.
  9. **Đổi gì / không đổi gì.** AD-36: câu *"ba trạng thái, một chiều"* nhận một dòng cập nhật trỏ AD-54; mục *đúng một truy vấn chèn* không đổi. AD-49: danh sách ví dụ lớp (i) nhận một dòng cập nhật; mục ①③④ không đổi chữ. AD-20, AD-18 không đổi.

- **Phương án bị loại:**
  - **Chốt trễ trong webview** (giữ N giây, `⌘Z` huỷ trước khi ghi): Prevents 3.
  - **Không làm chiều lùi**, hoàn tác là sửa bản dịch đã chốt: FR147 phải viết lại; không có đường về *chờ chốt*.
  - **Xoá rồi chèn lại cùng id:** Prevents 2.
  - **Bỏ trigger, canh bằng cổng đọc mã:** `update_manual_term` nhận `Option<String>`, một giá trị `None` lúc chạy không đọc ra được từ dòng mã.
  - **Mỗi người ghi tự xoá cột, trigger ABORT khi quên:** Prevents 4.

  → bằng chứng: `.memlog.md` 2026-10-13 · `phan-loai-loai-5-b.md` hàng 18 · `reviews/review-ad-54-57-{rubric,reality,adversarial}-2026-10-13.md` (trigger chạy thật trên SQLite 3.53.2 đóng gói và 3.43.2) · mã đọc: `core/store/schema.rs` (`GLOSSARY_ENTRY_DDL`, hai bậc dựng lại trigger), `core/glossary/store.rs` (`confirm_translation`, `update_manual_term`, nhánh `TakeTheirs`, `promote_to_global`), `core/glossary/candidate_store.rs`, `src/glossaryConfirmStripState.ts`.

### AD-55 — Mỗi phiên bản segment mang xuất xứ của lượt ký tạo ra nó; diff với bản đang dùng tính phía Rust

- **Binds:** C2, C9 — Story 12.19 (FR141), `segment_version`, `commands/segment/confirm.rs`, `commands/segment/history.rs`, `core/segment/`, khôi phục FR101, `SegmentHistoryOverlay.vue`.
- **Prevents:**
  1. Xuất xứ phiên bản suy lúc đọc: từ `segment.translation_origin` hiện tại (đúng cho một phiên bản, sai cho mọi phiên bản khác), hay nối với `tm_unit` theo thời điểm (hàng TM sửa và xoá được). Nhãn sai trong im lặng.
  2. Hàng cũ được điền `''` hay *tôi dịch* lúc di trú: `''` đọc là *chưa có bản dịch*; *tôi dịch* là chiều nói dối đắt của AD-47 ④.
  3. Tập giá trị bị nới để vẽ đủ nhãn *từ AI · từ TM · từ bản review* của mockup, trong khi AD-47 ⑥ đòi một AD mới và một bước di trú cho việc đó.
  4. Webview tự diff bằng một thư viện JS, lệch phép chuẩn hoá với `core::matching` (AD-51).
  5. Nhãn *đang dùng* khớp theo nội dung và sáng nhiều hàng trùng chữ; hoặc nhãn chỉ một phiên bản trong khi lượt ký sau khôi phục mang xuất xứ của phiên bản khác cùng chữ.
- **Rule:**

  1. **Hình dạng.** `segment_version.translation_origin TEXT NULL`, `CHECK (translation_origin IS NULL OR translation_origin IN ('self','other','bilingual_import'))`: tập AD-47 ⑥ trừ `''`, vì lượt ký từ chối văn bản rỗng (`confirm.rs`, `Arbitrated::Unsigned`). `NULL` = không rõ, chỉ hàng có trước bậc này mang nó; không suy ngược, không điền. Trigger `BEFORE INSERT ON segment_version` `RAISE(ABORT)` khi `NEW.translation_origin IS NULL`, tạo sau mọi lượt chép hàng trong bậc, nên hàng mới không bao giờ *không rõ*. Câu `INSERT` ở `confirm.rs` và mọi câu chèn `segment_version` trong test (`alignment_contract.rs`, `segment_contract.rs`, `project_contract.rs`) đổi trong cùng bậc. Phép kiểm tập lúc mở kho (AD-50 mục 1) thêm một nhánh cho cột này: tập ba giá trị, `NULL` được phép, `''` thì không.
  2. **Người ghi.** Lượt chèn duy nhất ở `confirm_segment` ghi đúng giá trị nó ghi vào `segment.translation_origin` trong cùng giao dịch, tức kết quả hàm phân xử AD-50 mục 4.
  3. **Một phép chọn phiên bản.** Một hàm thuần trong `core/segment/`: cho một văn bản, trả id lớn nhất trong các phiên bản của segment có `target_text` bằng văn bản đó sau `trim` + NFC (phép so của AD-50 mục 4); không phiên bản nào bằng ⇒ `None`. Cả nhãn *đang dùng* (mục 5) lẫn xuất xứ lượt khôi phục đặt (mục 4) gọi hàm này, nên hai thứ luôn chỉ cùng một phiên bản. Hai phép so bằng byte sẵn có trong `restore_segment_version` (không ghi khi văn bản đã bằng; hỏi lại khi bản nháp không có bản sao) trả lời câu hỏi khác — *có ghi không* — và giữ nguyên.
  4. **Khôi phục (FR101).** `baseline_translation_origin` = xuất xứ của phiên bản mà mục 3 chọn cho văn bản vừa khôi phục; phiên bản đó `NULL` ⇒ *người khác dịch*, chiều rẻ như cũ. `baseline_target_text`, nhánh `needs_confirmation` và việc không ghi `translation_origin` giữ nguyên. Ký ngay sau khi khôi phục, không sửa ⇒ ra đúng xuất xứ nhãn *đang dùng* chỉ.
  5. **Đọc lịch sử.** Mở lịch sử là thao tác rời: webview flush segment trước (AD-35). Lệnh đọc trả `current_version_id` = mục 3 trên `segment.target_text`, và cho mỗi phiên bản dãy span của `core::matching::diff_spans(văn bản phiên bản, target_text hiện tại, MatchLang::En)`: đích tiếng Việt tách theo từ, cùng hàm và cùng phép chuẩn hoá của AD-51. Webview chỉ vẽ span theo khuôn `ReviewSpans.vue`, không thư viện diff JS, không so văn bản để chọn hàng.

     ⚠️ Chưa đo: diff tính cho mọi phiên bản mỗi lần mở. Story 12.19 đo trên một segment ≥ 50 phiên bản; lệnh đọc quá 50 ms (ngưỡng frame của NFR2) thì chuyển sang tính theo phiên bản được mở, cùng hàm.
  6. **Nhãn.** Webview ánh xạ đúng bốn giá trị sang bốn nhãn: `self` · `other` · `bilingual_import` · `NULL` (*không rõ*), cùng nghĩa với nhãn xuất xứ đang dùng ở chỗ khác; không nhãn thứ năm. Mọi phiên bản đều là bản đã ký, nên *đã xác nhận* không phải nhãn riêng. Segment sinh từ gộp/tách bắt đầu với lịch sử rỗng (AD-5).
  7. **Dây.** `SegmentVersionRow` thêm `translation_origin: Option<String>` (chỉ để hiển thị, không gửi ngược, AD-50 mục 5) và dãy span; `ipc_contract` ghim cả hai. Không DTO nào mang khoá `baseline_*`.
  8. **Đổi gì / không đổi gì.** AD-47 ⑤ nhận một dòng cập nhật: lượt khôi phục đặt mốc xuất xứ theo phiên bản, chỗ yếu của ⑤ chỉ còn với phiên bản `NULL`. AD-47 ⑥ không đổi: ba cơ chế *từ AI · từ TM · từ bản review* của mockup thành lệch có chủ đích. AD-50 mục 2: hàng *Khôi phục phiên bản* nhận một dòng cập nhật theo mục 4. Consistency Conventions, dòng *Xuất xứ bản dịch*, nhận một dòng về cột này. AD-31, AD-35, AD-51 không đổi chữ. Chú thích *"không thêm cột"* quanh `SEGMENT_STATUS_AND_VERSION_DDL` ở `schema.rs` hết đúng; story thay nó trong lượt sửa chính dòng đó.

- **Phương án bị loại:**
  - **Trục thứ hai *cơ chế ghi*** trên `segment` và `segment_version`: hai cột, sửa mọi chỗ gọi `write_non_user_target`, AD-47 ③ phải khai cơ chế cho từng hàng, và thêm một tên giống *origin* thứ năm vào Consistency Conventions.
  - **Suy ngược hàng cũ bằng nối `tm_unit`:** Prevents 1; dữ liệu thật hôm nay chỉ là `.atproj` thử.
  - **`NOT NULL DEFAULT ''`:** Prevents 2.
  - **Khôi phục lấy xuất xứ của phiên bản người dùng bấm, nhãn lấy phiên bản mới nhất cùng chữ:** Prevents 5.

  → bằng chứng: `.memlog.md` 2026-10-13 · `phan-loai-loai-5-a.md` hàng 17 · `reviews/review-ad-54-57-*-2026-10-13.md` · mã đọc: `core/store/schema.rs` (`SEGMENT_STATUS_AND_VERSION_DDL`), `commands/segment/confirm.rs`, `commands/segment/history.rs`, `core/matching/mod.rs::diff_spans`, `src/SegmentHistoryOverlay.vue`.

### AD-56 — Mỗi quyết định trên một phát hiện proofreader là một hàng `proof_decision`; tỉ lệ FR150 đếm từ đó, mẫu số là số quyết định

- **Binds:** C7, C9 — Story 12.15 (FR150), `commands/segment/` (chấp nhận, hoàn lại), `commands/proofread.rs` (không phải lỗi, bỏ qua, đọc tỉ lệ), `core/ai/proofread.rs`, `project.db`.
- **Prevents:**
  1. Tỉ lệ dựng từ dữ liệu không mang quyết định: `proof_ignore` gộp chữ ký trùng nên đếm thiếu *không phải lỗi*, lượt chấp nhận chỉ để lại văn bản đã đổi, *bỏ qua* không để lại gì. Ra một con số trông hợp lệ mà sai.
  2. Bộ đếm cộng dồn mà hoàn lại phải trừ: một lần trừ hụt là trôi vĩnh viễn, không tính lại được.
  3. *Bỏ qua* và *để yên* lẫn nhau trên đĩa.
  4. Story 12.15 chia cho `proof_scan.reported` theo phép đo FR81, trong khi ba phần của mockup cộng lại 100%: hai con số cùng tên, khác mẫu.
  5. Hiện 0% khi chưa có quyết định nào.
  6. Lệnh hoàn lại xoá nhầm một hàng quyết định khác vì id bị tái dùng.
- **Rule:**

  1. **Hình dạng.** Bảng `proof_decision` trong `project.db`, phạm vi Tác phẩm là cấu trúc như bảng `proof_ignore`: `id INTEGER PRIMARY KEY AUTOINCREMENT`, `kind TEXT NOT NULL` với cùng `CHECK` tập loại của `proof_ignore` (AD-53 mục 1; thêm một loại là sửa cả hai `CHECK` trong cùng bậc), `outcome TEXT NOT NULL CHECK (outcome IN ('accepted','not_error','skipped'))`, `decided_at TEXT NOT NULL`. Không văn bản, không `segment_id`, không vị trí (AD-3), không khoá ngoại tới `proof_scan`.
  2. **Người ghi**, mỗi người trong giao dịch của chính thao tác:
     - *accepted*: `ai_proofread_accept` chèn sau phép kiểm AD-53 mục 4 và lượt ghi văn bản. Kết quả của lệnh chấp nhận là kiểu riêng mang `decision_id`, không còn dùng chung kiểu với lệnh hoàn lại; webview cất `decision_id` trong mục của ngăn hoàn lại.
     - *hoàn lại*: `ai_proofread_revert` nhận `decision_id`. Phép kiểm AD-53 mục 4 chạy trước; rồi `DELETE … WHERE id = ? AND outcome = 'accepted' AND kind = ?` cùng giao dịch với lượt ghi văn bản; xoá 0 hàng ⇒ `ai_proofread.decision_missing` và không ghi gì, kể cả văn bản. Ngăn hoàn lại mất (AD-53 mục 5) ⇒ hàng ở lại, vì lượt chấp nhận đứng.
     - *not_error*: `proofread_ignore_add` chèn một hàng cùng giao dịch với `INSERT OR IGNORE INTO proof_ignore`, kể cả khi chữ ký đã có.
     - *skipped*: *Bỏ qua* thành một command trong `commands/proofread.rs` nhận đúng `kind`, kiểm tập, chèn một hàng. Không chạm segment nên không gọi hàm kiểm AD-53 mục 4; không tạo ghi nhớ.

     Không có hàng: phát hiện chưa ai xử lý, phát hiện bị xoá vì gõ, đổi Chương hay quét lại, phát hiện bị lọc (`filtered`), không đặt được vị trí (`ambiguous`, `unlocated`). Ngoài lệnh hoàn lại, không đường nào sửa hay xoá `proof_decision`; gỡ ghi nhớ `proof_ignore` không xoá hàng *not_error* — bảng là lịch sử quyết định, không phải trạng thái ghi nhớ. Lệnh hoàn lại sống nhờ câu đó, nên Story 12.15 dựng một cổng đọc dòng mã đỏ khi `DELETE FROM proof_decision` hay `UPDATE proof_decision` xuất hiện ngoài lệnh hoàn lại.
  3. **Đọc.** Một command trả số đếm theo `outcome` và theo `kind` của mọi hàng trong Tác phẩm đang mở, cộng dồn, không theo lượt quét, không đặt lại; đếm bằng một hàm thuần trong `core/ai/proofread.rs`. Mẫu số FR150 = *accepted + not_error + skipped*; tổng 0 ⇒ không có tỉ lệ, webview hiện *chưa có quyết định*, không 0%. Phần trăm do webview định dạng từ số đếm (AD-21).
  4. **Hai đại lượng không thay nhau.** FR150 đếm **quyết định**, không đếm phát hiện: một phát hiện bỏ qua ở hai lượt quét là hai hàng. Tỉ phần *không phải lỗi* của FR150 chia cho số quyết định; tỉ lệ báo động giả của FR81 (`scripts/measure-proofread-false-alarm.mjs`) chia cho `proof_scan.reported` và không đổi theo AD này. Nhãn giao diện nêu mẫu số của con số nó hiện.

     ⚠️ **Cái mất, ghi ra:** `kind` của *skipped* là lời khai của webview, Rust không có phát hiện để đối chiếu. Đổi Chương làm mất ngăn hoàn lại, nên một lượt chấp nhận người dùng tự gõ ngược sau đó vẫn đếm là *accepted*.
  5. **Đổi gì / không đổi gì.** AD-53 mục 7: câu *"Bỏ qua … không gọi Rust, không lưu gì"* nhận một dòng cập nhật — gọi Rust, lưu một hàng quyết định, vẫn không ghi nhớ. AD-53 mục 3: lệnh hoàn lại mang thêm `decision_id`. AD-53 mục 7 gọi tên một ngoại lệ cho phép thử *"`commands/proofread.rs` không ghi `project.db`"*; phép thử đó chưa được dựng (`proofread_write_boundary.rs` chỉ canh `write_non_user_target`), và AD này không dựng nó. AD-53 mục 1, 2, 4, 5, 6 và AD-3, AD-13 không đổi chữ.

- **Phương án bị loại:**
  - **Bộ đếm cộng dồn** theo (loại × kết quả): Prevents 2; không cắt được theo thời gian.
  - **Lưu cụm hay chữ ký trên mỗi hàng:** FR150 không cần, và nó chép văn bản người dùng sang một bảng thứ hai.
  - ***Bỏ qua* = phát hiện còn lại lúc reset:** đếm cả thứ người dùng chưa nhìn tới; Prevents 3.

  → bằng chứng: `.memlog.md` 2026-10-13 · `phan-loai-loai-5-c.md` hàng 14 · `reviews/review-ad-54-57-*-2026-10-13.md` · mã đọc: `core/store/schema.rs` (`PROOFREAD_MEMORY_DDL`), `commands/segment/proofread_accept.rs`, `commands/segment/wire.rs`, `commands/proofread.rs`, `src/proofreadState.ts`, `scripts/lib/falseAlarm.mjs`.

### AD-57 — "Chỉ dùng cặp TM của tôi" là thuộc tính của Tác phẩm; chính sách phía đi vào tầng đọc của `core/tm`, đọc một lần mỗi thao tác

- **Binds:** C5, C6, C9 — Story 12.14 (FR149), Story 12.10 (FR146), bảng `work` của `project.db`, các hàm đọc công khai của `core/tm` (`read_tier_rows`, `pairs_for_source`, `core/tm/tmx.rs::distinct_tier_pairs`) và mọi chỗ gọi chúng: `commands/segment/chapter_read.rs::fill_exact_tm_matches`, `commands/segment/tm_match.rs`, `core/ai/rag.rs` (cả `commands/aiprompt.rs` và dịch lô `commands/aitranslate.rs` đi qua nó), đề xuất TM của dải chốt Glossary, `commands/tm.rs::tm_export_tier`.
- **Prevents:**
  1. Mỗi bên tiêu thụ tự lọc theo cách hiểu riêng: điền sẵn lọc mà Smart RAG quên, AI vẫn nhận cặp người khác làm *tham khảo* khi người dùng đã bật công tắc.
  2. Một chỗ gọi mới quên đọc công tắc, hay tự gõ *ưu tiên của tôi* cho khỏi nghĩ, và rơi im lặng về hành vi cũ.
  3. Công tắc khai thành một loại AD-18 cần tầng Global mà FR149 không đòi, hoặc nhét vào `config_value`, nơi chỉ nhận loại chỉ-toàn-cục.
  4. *Của tôi* định nghĩa lại theo Tác phẩm nguồn thay vì theo xuất xứ: cặp tầng Global không mang work id.
  5. Lọc ở webview: Rust vẫn gửi cặp người khác qua IPC, và Smart RAG không đi qua webview.
  6. Bật công tắc mà mọi bề mặt rỗng không lời giải thích: không phân biệt được *TM không có* với *công tắc ẩn hết*.
  7. Công tắc đổi giữa một lô dịch: nửa lô dùng cặp người khác, nửa sau không, không dấu vết.
- **Rule:**

  1. **Hình dạng.** `work.tm_only_mine INTEGER NOT NULL DEFAULT 0 CHECK (tm_only_mine IN (0, 1))` trong `project.db`, bằng `ALTER TABLE work ADD COLUMN` như `status_override` (cột đó không có ràng buộc; cột này có). Đây là thuộc tính của Tác phẩm, như ngôn ngữ nguồn ở AD-18: không phải loại trong bảng ngữ nghĩa, không tầng Global, không đi qua `ScopeResolver`, không vào `meta.json`.
  2. **Người ghi.** Một command đặt cờ cho Tác phẩm đang mở (`OpenWorkState`), không nhận work id qua IPC.
  3. **Kiểu chính sách.** `TmSidePolicy` chỉ dựng được qua hai hàm: một hàm đọc cờ của Tác phẩm đang mở (không Tác phẩm nào mở ⇒ *ưu tiên của tôi*), và `browse()` (*ưu tiên của tôi*). Biến thể không dựng thẳng được từ ngoài `core/tm`. `read_tier_rows` và `pairs_for_source` nhận nó làm **tham số bắt buộc**; ảnh chụp `TierRows` mang chính sách nó được đọc dưới đó. Một cổng đọc dòng mã đỏ khi `browse()` được gọi ngoài đúng hai **hàm** `prepare_tm_concordance` và `prepare_tm_list` (hạt là hàm, không phải tệp: `tm_match.rs` chứa cả bề mặt áp lẫn concordance); đối chứng đỏ bằng cách đổi chỗ gọi của điền sẵn sang `browse()`.
  4. **Một chỗ lọc, sau khi khớp.** Một vị từ duy nhất trong `core/tm` quyết cặp nào là *của tôi*, bằng phép chiếu AD-47 ⑥; không bên tiêu thụ nào tự lọc theo `side`. Ảnh chụp giữ đủ cặp. Mỗi hàm khớp của `core/tm` (khớp 100%, khớp mờ, khớp cho Smart RAG) chạy trên đủ cặp rồi áp chính sách của ảnh chụp ở bước cuối, qua một hàm trả kiểu kết quả `{ cặp giữ lại, số cặp khớp bị ẩn }` mà chỉ hàm đó dựng được. *Chỉ của tôi* bỏ mọi cặp *người khác* ở cả hai tầng; *ưu tiên của tôi* là thứ tự hai khoá của AD-18 hôm nay, số bị ẩn là 0. Số bị ẩn vì thế đếm đúng các cặp đáng lẽ khớp với bề mặt đó, không phải cả kho. Các hàm đọc phục vụ ghi và quản lý (`existing_pair_keys`, `pair_by_id`, `live_copies`) không nhận chính sách; `fuzzy_pairs_for_source` không ai gọi, Story 12.14 xoá nó.
  5. **Ai áp.**
     - Áp: điền sẵn khớp 100% (FR58) — không có cặp của tôi ⇒ không điền; dải khớp mờ (FR59); đề xuất TM của dải chốt Glossary (FR146); Smart RAG (FR70), gồm dịch lô.
     - Không áp, dùng `browse()`: concordance và danh sách quản lý TM, vì đó là tra cứu và quản lý, không phải *dùng*.
  6. **Đọc một lần mỗi thao tác; đếm cái bị ẩn.** Chính sách đọc một lần ở đầu mỗi thao tác — một lượt nạp Chương, một lượt chuẩn bị gợi ý, một lô dịch — và đi xuống cùng ảnh chụp; đổi cờ có hiệu lực từ thao tác kế tiếp. Kết quả của mỗi bề mặt *áp* mang số cặp người khác bị ẩn, và bề mặt rỗng vì công tắc nói điều đó thay cho *không có*; prompt ghi số đó vào sổ chèn TM của nó.
  7. **Ghi không đổi.** Xác nhận segment vẫn ghi cặp TM với xuất xứ phân xử (AD-31, AD-50) bất kể cờ; cờ chỉ đổi đường đọc. Bật cờ không viết lại chữ đã điền sẵn từ cặp người khác trước đó. Tắt cờ ⇒ mọi cặp người khác quay lại ngay.
  8. **Xuất riêng.** `tm_export_tier` nhận bộ lọc xuất `all | mine`, một kiểu riêng, không phải `TmSidePolicy`, độc lập với cờ; `distinct_tier_pairs` lọc bằng cùng vị từ ở mục 4, trên tầng đang xuất; `x-aura-origin` không đổi.
  9. **Thứ tự di trú của Epic 12.** Bốn story thêm bậc theo đúng chuỗi `after` của epic: 12.14 (cột này) → 12.15 (`proof_decision`, AD-56) → 12.19 (`segment_version`, AD-55) → 12.20 (`glossary_entry`, AD-54, cả hai thang). Mỗi story lấy số bậc kế tiếp có thật lúc dựng.
  10. **Đổi gì / không đổi gì.** AD-18 §thứ tự hai khoá nhận một dòng cập nhật: khi `tm_only_mine` bật, khoá chính chỉ còn một giá trị; bảng ngữ nghĩa và `scope_kinds!` không đổi. AD-47, AD-14 không đổi chữ. FR118 *ưu tiên* vẫn là hành vi khi cờ tắt.

     ⚠️ **Cái mất, ghi ra (Ice chọn 2026-10-13):** AD-47 ④, AD-53 và AD-55 gọi *người khác dịch* là chiều rẻ vì cặp đó chỉ bị xếp sau. Khi cờ bật nó bị **loại**: khôi phục phiên bản `NULL` rồi ký, đề xuất proofreader loại 9.2, và mọi cặp *nhập song ngữ* — kể cả bản người dùng tự dịch rồi nhập — vắng khỏi điền sẵn, gợi ý và prompt. Phép chiếu giữ nguyên; nhãn công tắc nói rõ nó không gồm bản nhập song ngữ, và mục 6 cho người dùng thấy bao nhiêu cặp bị ẩn.

- **Phương án bị loại:**
  - **Loại thứ 10 trong bảng AD-18, ngữ nghĩa ghi đè:** Prevents 3; cần bảng tầng Work mới cho một mặc định toàn cục không ai yêu cầu.
  - **Tham số chính sách có mặc định, hay biến thể dựng thẳng được:** Prevents 2.
  - **Lọc ở từng bên tiêu thụ hay ở webview:** Prevents 1, 5.
  - **Thêm giá trị *không rõ* mà *chỉ của tôi* coi là của tôi:** AD-47 ⑥ buộc mỗi giá trị chiếu về đúng một vế cố định, và nó chỉ chữa ca phiên bản `NULL`.

  → bằng chứng: `.memlog.md` 2026-10-13 · `phan-loai-loai-5-c.md` hàng 9 · `reviews/review-ad-54-57-*-2026-10-13.md` · mã đọc: `core/store/schema.rs` (bảng `work`), `core/scope/kinds.rs`, `core/tm/mod.rs`, `core/tm/tmx.rs`, `core/ai/rag.rs`, `commands/tm.rs`.

### AD-58 — Thanh tiêu đề macOS phủ lên webview; kéo cửa sổ qua đúng hai quyền `core:window`, một vùng kéo chỉ trên macOS

- **Binds:** C1, C2 — cửa sổ `main` (AD-24): khối cửa sổ trong `tauri.conf.json`, `capabilities/main.json`, `<header class="titlebar">` của `src/App.vue`, mọi lớp phủ toàn cửa sổ, mọi listener bấm-ra-ngoài trên `document`; `src-tauri/tests/config_invariants.rs`, `src-tauri/SECURITY-NOTES.md`.
- **Prevents:**
  1. Bộ `core:window:default` (hay `core:default`) lọt vào vì đó là thứ hướng dẫn Tauri bảo dán, phơi hàng chục lệnh cửa sổ khi chỉ cần kéo.
  2. Hai chỗ dựng vùng kéo theo hai cách: một chỗ dùng thuộc tính của Tauri, một chỗ tự gọi `startDragging()`, lệch nhau ở chuyện phần tử nào chặn kéo và bấm đúp xử lý ở `mousedown` hay `mouseup`.
  3. Tắt `decorations` rồi tự vẽ ba nút cửa sổ: mất hành vi gốc của macOS (rê chuột hiện ký hiệu, giữ nút xanh để xếp ô), và Windows phải vẽ theo.
  4. Lề chừa cho ba nút viết thành số cứng, hoặc áp cả trên Windows, nơi thanh tiêu đề hệ điều hành vẫn còn.
  5. `drag.js` nuốt `mousedown` trên vùng kéo (`stopImmediatePropagation`), nên menu đóng bằng listener bubble trên `document` không đóng khi bấm vào thanh tiêu đề, và một phần tử bấm được kiểu `div @click` trong header biến thành tay kéo.
  6. Lớp phủ trùm cả cửa sổ đặt nội dung ở góc trên trái, nằm dưới ba nút của macOS.
- **Rule:**

  1. **Hình dạng cửa sổ.** `main` giữ `decorations: true` và thêm `titleBarStyle: "Overlay"`, `hiddenTitle: true`, `trafficLightPosition`; không khai `acceptFirstMouse`. Ba khoá này chỉ có tác dụng trên macOS; Windows giữ thanh tiêu đề hệ điều hành. Một test trong `config_invariants.rs` khoá khối cửa sổ: đúng một cửa sổ `main`, `decorations` không `false`, `titleBarStyle` = `Overlay`, `hiddenTitle` = `true`, `trafficLightPosition` có mặt, `acceptFirstMouse` vắng hoặc `false`.
  2. **Đúng năm quyền.** `capabilities/main.json` = ba quyền cũ + `core:window:allow-start-dragging` + `core:window:allow-internal-toggle-maximize`. Không quyền `core:window:*` nào khác, không bộ `default` nào. `config_invariants.rs::main_capability_grants_the_minimum_and_no_plugin_permission` khoá đúng năm chuỗi bằng `assert_eq!`, đổi cùng commit với `tauri.conf.json`. ACL này là cưỡng chế thật; các test frontend ở mục 3 chỉ là lưới phụ. Mọi chỗ còn ghi *ba* đổi cùng commit: thông điệp assert đó (câu *"quyền `<plugin>:…` là một bề mặt IPC mới — phải là một AD mới trước đã"* giữ nguyên, thêm một dòng nêu người cần mỗi quyền `core:window`), `description` của `main.json`, `SECURITY-NOTES.md` dòng *"đúng BA quyền"*, tiêu đề §`capabilities/main.json` và bảng của mục đó (thêm hai hàng).
  3. **Một vùng kéo, một bên gọi, chỉ macOS.**
     - Chỉ `<header class="titlebar">` của `App.vue` mang `data-tauri-drag-region="deep"`, và chỉ khi bộ dò nền tảng (`detectIsMac`, `src/commands/index.ts`) trả macOS. Trên Windows header không mang thuộc tính, nên không có vùng kéo thứ hai dưới thanh tiêu đề hệ điều hành.
     - Bên gọi hai lệnh đó duy nhất là `drag.js` Tauri tự tiêm. Mã của app không chứa `plugin:window|`, không import `@tauri-apps/api/window` hay `@tauri-apps/api/webviewWindow`, không tự viết handler kéo.
     - Mọi phần tử bấm được trong header là phần tử `drag.js` nhận là bấm được: thẻ `button`/`a`/`input`/`select`/`textarea`/`label`/`summary`, hoặc `role` trong danh sách của nó, hoặc `tabindex` khác `-1`. Không `div @click`. Header `user-select: none`, vì trên macOS bấm đúp không `preventDefault`.
     - Test frontend (`tests/frontend/titlebarDragRegion.test.ts`): đọc `App.vue`, đúng một thuộc tính đó, giá trị `deep`, nằm trên `header.titlebar`, gắn theo nền tảng; quét `src/` không có ba mẫu bị cấm ở trên. Đối chứng đỏ: chuyển thuộc tính lên phần tử bao ngoài header.
  4. **Listener bấm-ra-ngoài ở pha capture.** Mọi listener `mousedown`/`pointerdown` trên `document` dùng để đóng menu hay lớp nổi đăng ký với `capture: true`, để chạy trước `drag.js`. Hôm nay là ba chỗ: `TitlebarToolsMenu.vue`, `DropdownMenu.vue`, `panels/LookupSourcesMenu.vue`. Test của mỗi menu bấm vào header trống và thấy menu đóng; đối chứng đỏ bằng cách bỏ `capture`. 🔵 2026-10-29: chỗ thứ tư là `modes/ReadingLookupPopup.vue` (popup tra cứu ở Chế độ đọc), cùng phép thử header trống.
  5. **Lề cho ba nút.** Lề trái của header, và phần đệm trên-trái của mọi lớp phủ toàn cửa sổ (`inset: 0`) có nội dung nằm trong dải `--space-titlebar-height` ở mép trái, dùng cùng một token khoảng cách mới, khoá trong `check-tokens.mjs` như `titlebar-height`, chỉ áp trên macOS. Lớp phủ vẫn trùm thanh tiêu đề; khi lớp phủ mở thì không kéo và không bấm đúp phóng to được, đúng như một hộp thoại modal. Một ca Vitest chạy `detectIsMac` cả hai chiều và thấy lề có trên macOS, vắng trên nền khác. Toàn màn hình giữ nguyên lề, vì biết đến lúc vào toàn màn hình phải nghe sự kiện cửa sổ, tức thêm quyền.
  6. **Đo trên máy thật, ghi nợ.** Chiều cao dải tiêu đề của macOS đổi theo phiên bản (doc của `Overlay`), nên `trafficLightPosition` và token lề là số đo trên máy của Ice cho thanh 40px. Story thi hành ghi một mục nợ `Chủ:` epic của nó để Ice kiểm một lượt app thật: ba nút nằm giữa thanh, kéo, bấm đúp, menu đóng khi bấm thanh tiêu đề, góc trên trái của các lớp phủ. Windows: một mục `B7`, header không kéo và không đổi gì. 🔵 2026-10-29: thanh tiêu đề lên 42px theo lưới 7px (`DESIGN.md` §Lưới 7px), token lề `traffic-light-inset` 88 → 91px; `trafficLightPosition` và token lề là số đo lại trên máy Ice cho thanh 42px, cùng mục nợ kiểm app thật như trên. Luật của AD này không đổi.
  7. **Giới hạn chấp nhận.** Theo doc của Tauri, cửa sổ không được chọn thì cú bấm đầu chỉ chọn cửa sổ, chưa kéo (tauri issue #4316); chưa đo trên app này. `acceptFirstMouse` không bật, vì nó làm cú bấm vào cửa sổ ở nền kích hoạt luôn nút bên dưới. Bấm đúp luôn phóng to hoặc thu lại (`internal_toggle_maximize`), không theo lựa chọn *bấm đúp thanh tiêu đề* trong Cài đặt hệ thống của macOS, và chỉ chạy khi chuột không di giữa hai lần nhấn nhả.
  8. **Đổi gì / không đổi gì.** AD-48 Rule 2 nhận một dòng cập nhật: ba thành năm, theo AD-58; nhánh Rust-only của hộp thoại và lệnh cấm `dialog:*`/`fs:*` không đổi. AD-24 (một cửa sổ, label `main`) không đổi; nhờ nó, tham số `label` của hai lệnh không chỉ được sang cửa sổ nào khác.

- **Phương án bị loại:**
  - **Lệnh riêng của app gọi `start_dragging` từ Rust (khuôn AD-48):** mở đúng cùng năng lực trên cùng cửa sổ, nên không giảm bề mặt; đổi lại phải tự viết lại logic của `drag.js`. Lý do của AD-48 là phạm vi đường dẫn của quyền `dialog` phía JS, không áp ở đây.
  - **`titleBarStyle: "Transparent"`:** 0 quyền mới, nhưng tab vẫn ở hàng thứ hai, không đạt mockup.
  - **`decorations: false` và tự vẽ nút:** Prevents 3.
  - **Lớp phủ bắt đầu dưới thanh tiêu đề:** thanh tiêu đề còn bấm được sau một hộp thoại `aria-modal`; làm nó `inert` thì cũng chặn luôn kéo, nên không mua được gì.

  → bằng chứng: `.memlog.md` 2026-10-25 · `ad-brief-keo-cua-so-thanh-tieu-de/` · `reviews/review-ad-58-*-2026-10-25.md` · mã đọc: `tauri-utils-2.9.3/src/config.rs:2060-2071`, `tauri-utils-2.9.3/src/lib.rs:160-180`, `tauri-2.11.5/src/window/scripts/drag.js`, `tauri-2.11.5/src/window/plugin.rs:220-262`, `src-tauri/gen/schemas/desktop-schema.json`, `src/TitlebarToolsMenu.vue:69`, `src/DropdownMenu.vue:69`, `src/panels/LookupSourcesMenu.vue:79`.

### AD-59 — Lời từ chối của nhà cung cấp AI đi tới người dùng nguyên văn, sau khi che khoá, ở đúng một tham số

- **Binds:** C6 — `core/ai/client.rs` (`OpenAiClientError::NonSuccessStatus`, `translate`, `check_connection`), `commands/aitranslate.rs` (`openai_client_error_family`, `From<OpenAiClientError> for IpcError`, `batch_stopped_error`, `connection_check_error`), `core/i18n/mod.rs` (doc-comment của `IpcError`), `src/i18n/vi.json`, mọi chỗ frontend hiện lỗi `ai_translate.*` / `ai_config.test_*`.
- **Prevents:**
  1. Người dùng nhận một câu đổ lỗi sai chỗ. Hôm nay `translate()` vứt thân phản hồi non-2xx, nên 402 (hết tiền), 429 (hết hạn mức hoặc gọi quá nhanh) và 5xx đều ra câu "kiểm lại endpoint và khoá API", trong khi nhà cung cấp đã gửi đúng nguyên nhân.
  2. Rẽ nhánh theo `error.code` của nhà cung cấp. Mã này không ổn định giữa các nhà và giữa tài liệu với thực tế: tài liệu Gemini ghi chuỗi `payment_required`, phản hồi đo được là số `402` cộng `status: "RESOURCE_EXHAUSTED"`; OpenAI báo hết tiền bằng 429.
  3. Khoá API quay lại qua IPC (AD-29) khi một endpoint tự dựng lặp lại khoá trong câu lỗi.
  4. Một trang HTML của proxy, hay một thân lỗi vài MB, lên màn hình hoặc nằm trong bộ nhớ.
- **Rule:**

  1. **Một tham số, hai họ lỗi.** Ngoại lệ duy nhất cho câu "`params` không mang câu" của AD-21 là tham số `provider_message`, chỉ đi kèm hai khoá `AiTranslateProviderRefused` và `AiConfigTestRefused` (cùng các khoá tách ra từ chúng theo mã trạng thái). Tham số này **không bắt buộc**: thiếu nó, câu tiếng Việt vẫn đủ nghĩa. Mọi khoá khác vẫn chỉ mang dữ liệu.
  2. **Chỉ đọc từ JSON, có trần.** Client đọc tối đa 16 KiB thân phản hồi non-2xx. Chấp nhận đúng ba hình dạng: `{"error":{"message":"…"}}`, mảng một phần tử bọc chính nó (Gemini tương thích OpenAI trả `[{"error":…}]`, đo 2026-10-27), và `{"error":"…"}`. Mọi hình dạng khác, JSON hỏng hay vượt trần ⇒ `None`, không bao giờ dùng thân thô. Chuỗi lấy được bỏ ký tự điều khiển, gộp khoảng trắng, cắt ở 300 ký tự Unicode.
  3. **Che khoá trong `ai/`, trước khi rời client.** `client.rs` là nơi duy nhất cầm khoá lúc gọi, nên phép che nằm ở đó, trong một hàm thuần: thay mọi lần xuất hiện của khoá đầy đủ bằng `***`; sau đó nếu chuỗi vẫn còn một đoạn con dài từ 12 ký tự trở lên của khoá thì bỏ cả câu (`None`). Khoá rỗng (Ollama, LM Studio) thì bỏ qua bước che. `OpenAiClientError::NonSuccessStatus` mang `status` và `provider_message: Option<String>` đã che; không biến thể nào khác mang thân phản hồi.
  4. **Không vào log.** `Display`/`Debug` của `OpenAiClientError` không in `provider_message`; không `eprintln!` nào in nó. Đường duy nhất của nó là `IpcError.params`.
  5. **Câu tiếng Việt quyết nghĩa, lời nhà cung cấp là trích dẫn.** Câu chính chọn theo mã trạng thái: 401/403 khoá, 402 thanh toán, 404 endpoint hoặc mô hình, 429 hạn mức, 5xx phía nhà cung cấp, còn lại câu chung. Frontend hiện `provider_message` ở một dòng riêng dưới câu chính, nguyên văn, không dịch, chỉ bằng nội suy văn bản (không `v-html`), dưới một nhãn i18n cho biết đây là lời của nhà cung cấp.
  6. **Test canh.** (a) Test thuần của hàm che: khoá đầy đủ, khoá lặp hai lần, đoạn 12 ký tự còn sót ⇒ `None`, khoá rỗng. (b) Test qua cổng nghe cục bộ: một endpoint giả trả 402 với câu chứa khoá đã cấu hình ⇒ `IpcError` không chứa khoá ở bất kỳ trường nào; đối chứng đỏ bằng cách GỠ lời gọi hàm che trong `translate()`. (c) Endpoint giả trả HTML 502 ⇒ không có `provider_message`. (d) Một ca cho hình dạng mảng của Gemini.
  7. **Đổi gì / không đổi gì.** AD-21 nhận một dòng 🔵 trỏ về đây; hình dạng `{ code, message_key, params, retryable }` không đổi. Doc-comment "`params` cũng không được mang văn bản hiển thị" của `IpcError` nêu ngoại lệ này theo tên. AD-29 không đổi: khoá vẫn không qua IPC, Rule 3 là thứ giữ điều đó. AD-22 không đổi: `retryable` chỉ bật nút thử lại do người dùng bấm.

- **Phương án bị loại:**
  - **(a) Chỉ đổi câu theo mã trạng thái:** không cần ngoại lệ AD-21, nhưng cùng một nguyên nhân mang mã khác nhau giữa các nhà (hết tiền: Gemini 402, OpenAI 429), nên người dùng lại nhận câu chung. Ice chọn (b) ngày 2026-10-27.
  - **Đưa thân phản hồi thô:** HTML của proxy, kích thước không chặn, và không có ranh giới để che khoá.
  - **Rẽ nhánh theo `error.code`:** Prevents 2.
  - **Dịch lời nhà cung cấp sang tiếng Việt:** cần thêm một lượt gọi AI ngay khi gọi AI vừa thất bại.

  → bằng chứng: lượt đo 2026-10-27 bằng khoá Gemini của Ice: ba lời gọi (`/v1beta/openai/chat/completions` với `gemini-2.5-flash`, `gemini-flash-latest`, và `generateContent` gốc) cùng trả 402 `RESOURCE_EXHAUSTED` "Your prepayment credits are depleted…", thân đường tương thích OpenAI là mảng một phần tử, câu không chứa khoá · https://ai.google.dev/gemini-api/docs/api-errors · https://ai.google.dev/gemini-api/docs/billing · https://developers.openai.com/api/docs/guides/error-codes · mã đọc: `src-tauri/src/core/ai/client.rs:395`, `:544`, `src-tauri/src/commands/aitranslate.rs:126`, `:752`, `src-tauri/src/core/i18n/mod.rs:1039`.

  🔵 2026-10-27: với dịch lô theo lượt, `batch_stopped_error` mang `call_index`, `first_segment_id` và `last_segment_id` thay cho một `segment_id` đơn (AD-60 mục 8).

### AD-60 — Dịch lô gom các câu liền nhau thành lượt gọi tối đa 100 câu; chữ chỉ được nhận khi khối của nó đóng đúng, câu thiếu thành *thiếu kết quả AI* chờ người dùng thử lại

- **Binds:** C6, C7. Các chỗ trong mã:
  - `core/ai/`: hàm thuần lập kế hoạch lượt, hàm lắp prompt của lượt (gọi lại phần mở rộng thân của `assemble_prompt`), bộ đọc khối, và các hằng số `TRANSLATE_CALL_MAX_SEGMENTS = 100`, `CONTEXT_GAP_MAX = 3`, `TM_PAIRS_PER_SEGMENT = 3`, cùng hằng định nghĩa dấu khối.
  - `core/ai/client.rs`: `translate` trả `finish_reason: Option<String>` ra ngoài và không tự phán.
  - `commands/aitranslate.rs`: lệnh dịch lô, `AiTranslateBatchEventWire`, `batch_stopped_error`.
  - `commands/aiprompt.rs`: `AssembledPromptRecord`.
  - `commands/segment/targets.rs`: `promote_ai_translation`.
  - Frontend: `src/config/aitranslate.ts`, `src/aiTranslateBatchState.ts`.
- **Prevents:**
  1. **Cắt ngang im lặng.** Đo ngày 2026-10-27 với `gemini-3.5-flash-lite` qua endpoint tương thích OpenAI có streaming. Gửi cả Chương 667 câu trong một lượt thì cả 3/3 lần chạy đều kết thúc giữa câu mà không có `finish_reason`, mất 292–525 câu. Lần thứ ba, lần duy nhất script có ghi `[DONE]`, xác nhận luồng có `[DONE]`. Đây là hành vi đo được, không phải điều nhà cung cấp cam kết: trang tài liệu của Google không nói gì về `finish_reason` trên đường này. `translate` ở `7bd1f90` coi "`[DONE]` có chữ" là xong, nên các câu đó biến mất mà không có lỗi nào.
  2. **Rơi câu khi mô hình báo `stop`.** Mỗi lượt zh 356 câu rơi 1–2 câu (đếm cả khối thiếu `<<<` là đã nhận). Lượt en 200 câu cuối cùng có `stop` mà vẫn thiếu câu cuối Chương. Lỗi này hiện ra thành "lô đã xong".
  3. **Chữ không đáng tin lọt vào Editor.** Rủi ro này suy ra, chưa đo. Nửa câu đã stream trước chỗ bị cắt, hoặc hai khối dính nhau vì trùng chỉ số, được đưa sang Editor với xuất xứ `other` (AD-47) mà không cổng nào đỏ.
  4. **Tự gửi lại câu thiếu.** Mỗi lượt gọi là tiền của người dùng (AD-22, FR75).
  5. **Ngữ cảnh giả.** Hai đoạn chọn rời nhau được gửi đi như một văn bản liền mạch; câu người dùng đã đánh dấu bỏ qua bị gửi ra ngoài.
  6. **Lệch nhau giữa các tầng.** Hai tầng cùng chia lượt, cùng cộng usage, hoặc cùng mở rộng marker theo hai cách khác nhau.
  7. **Mất phần định dạng.** Người dùng sửa system prompt (FR69) và xoá mất phần dặn định dạng khối mà bộ đọc cần.
- **Rule:**

  1. **Rust lập kế hoạch lượt và là chủ vòng lặp.**
     - Một lệnh nhận thao tác (vùng chọn, hoặc cả Chương) và một Channel. Một hàm thuần trong `core/ai/` lập kế hoạch lượt **một lần** ở đầu thao tác, trên ảnh chụp các câu của Chương. Webview không biết ranh giới lượt cho tới khi nhận sự kiện.
     - *Cần dịch*: với cả Chương, là câu có `target_text` rỗng sau khi cắt khoảng trắng và không `is_omitted`. Với vùng chọn, là mọi câu đã chọn không `is_omitted`; câu đã có bản dịch vẫn được dịch lại.
     - Câu `is_omitted` vô hình với kế hoạch: không bao giờ được gửi, và không làm đứt tính liền nhau.
     - Một lượt là một khoảng liền nhau trong thứ tự `ord` của các câu không `is_omitted` trong một Chương, chứa tối đa `TRANSLATE_CALL_MAX_SEGMENTS` câu cần dịch.
     - Vùng chọn gồm nhiều đoạn rời thì mỗi đoạn đi một hoặc nhiều lượt, và không có khối ngữ cảnh nào bắc qua chỗ rời.
       🔵 2026-11-03: mọi lượt nay mang câu kề ở đầu lượt, kể cả ở chế độ vùng chọn. Không lượt nào chứa khối `SEGMENT` của hai đoạn, nhưng câu kề có thể thuộc đoạn chọn đứng trước (AD-65 mục 4).
     - Các lượt chạy tuần tự. Huỷ được kiểm trước mỗi lượt và giữa các khung SSE.
     - `segment_id` đã về hưu khi tới lượt của nó thì không được gửi, và thành *thiếu kết quả AI*.
  2. **Khối ngữ cảnh (chỉ ở chế độ cả Chương).**
     🔵 2026-11-03: khối ngữ cảnh nay có ở mọi chế độ. Lượt đầu Chương và lượt cắt vì trần cũng mang tối đa 3 câu đứng trước; phần cắt theo khe giữ nguyên (AD-65 mục 1–3).
     - Câu đã dịch nằm giữa hai câu cần dịch của cùng lượt thì đi kèm thành khối ngữ cảnh chỉ đọc: nguồn, cộng `target_text` đã lưu.
     - Khối ngữ cảnh không đánh số, không phát sự kiện, và không tính vào trần.
     - Một đoạn liền dài hơn `CONTEXT_GAP_MAX` câu đã dịch thì cắt sang lượt mới. Lượt mới mang theo tối đa `CONTEXT_GAP_MAX` câu đã dịch đứng ngay trước làm ngữ cảnh.
     - Chỉ trường hợp cắt ở trên mới có khối ngữ cảnh ở đầu lượt. Lượt đầu tiên của Chương, và lượt bị cắt vì chạm trần câu cần dịch, không mang khối ngữ cảnh ở đầu.
  3. **Lắp prompt (AD-14 🔵).**
     - Glossary đã phân giải (AD-18, AD-36) và chính sách TM của Tác phẩm (AD-57) được đọc **một lần mỗi thao tác** và dùng cho mọi lượt. Mỗi câu cần dịch được quét Glossary và TM riêng, theo đúng đường hiện có.
     - Thân bộ prompt mở rộng một lần bằng khâu mở rộng thân của `assemble_prompt`. Không có hàm thứ hai viết lại khâu này. Ba marker của bộ prompt (`glossary_terms`, `tm_similar_segments`, `source_segment`, viết trong hai cặp ngoặc nhọn) giữ nghĩa cũ:
       - Marker `glossary_terms` thành Glossary đã gộp của lượt: đi qua phân giải ghi đè hai tầng trước, rồi bỏ trùng theo thuật ngữ nguồn.
       - Marker `tm_similar_segments` bật TM. Mỗi câu mang tối đa `TM_PAIRS_PER_SEGMENT` cặp, nằm **trong khối của chính câu đó**, giữ thứ tự ưu tiên của AD-18. Chỗ của marker trong thân là một dòng dẫn cố định.
       - Marker `source_segment` thành chuỗi khối của lượt.
       - Thân thiếu marker nào thì phần của marker đó không được chèn, và sổ chèn ghi "không hỏi" cho phần đó (FR69, FR70). Thân không có marker `source_segment` thì chuỗi khối đi sau thân và cờ `source_segment_missing` được bật như hiện nay.
     - Sổ chèn là sổ của lượt: đếm theo từng câu rồi cộng lại.
     - Phần dặn định dạng khối là hằng số trong `core/ai/`, nối sau system prompt đã phân giải (Work, rồi Global, rồi mặc định) trong cùng message system. Khi system prompt trống, nó là toàn bộ message system. System prompt mặc định không đổi.
  4. **Ngữ pháp khối là một đặc tả đóng, đặt ở một nơi.** Prompt và bộ đọc dùng chung một hằng định nghĩa dấu.
     - Tập dấu gồm: mở `<<<SEGMENT n` (bộ đọc nhận cả dạng lỏng `SEGMENT n`), đóng `SEGMENT>>>`; khối ngữ cảnh `<<<CONTEXT` … `CONTEXT>>>`; khối TM con `<<<TM` … `TM>>>`, nằm bên trong khối của câu.
     - Chữ nằm trong khối TM con mà mô hình chép lại thì bị bỏ, không tính vào bản dịch.
     - Một dòng chỉ là dấu khi nó là **toàn bộ** nội dung dòng đó, sau khi cắt khoảng trắng hai đầu.
     - Chữ của khối là mọi thứ giữa dòng mở và dòng đóng, cắt khoảng trắng hai đầu. Chữ nằm ngoài mọi khối SEGMENT bị bỏ, kể cả khối ngữ cảnh mà mô hình chép lại.
     - Gặp dấu mở n+1 khi khối n chưa đóng thì khối n bị loại với lý do `unclosed`.
     - Lúc lắp prompt, một dòng của nguồn, của ngữ cảnh hoặc của cặp TM mà trùng một dấu trong tập trên (kể cả dạng lỏng) thì được chèn U+200B vào giữa dấu.
     - Bộ đọc bỏ U+200B chỉ ở những dòng mà sau khi bỏ nó thì dòng đó trùng một dấu. Dòng đó vẫn được giữ là chữ, không phải dấu. U+200B ở mọi chỗ khác được giữ nguyên.
  5. **Sự kiện trên dây (AD-22: một Channel cho cả thao tác).** Mọi sự kiện mang `call_index`, đếm từ 1:
     - `Planned { calls: [{ call_index, segment_ids }] }`: phát một lần ở đầu thao tác, mang toàn bộ kế hoạch. Webview đặt hàng thành `queued` từ sự kiện này và không bao giờ tự tính ranh giới lượt.
     - `CallStarted { call_index }`.
     - `Token { call_index, segment_id, text }`: chỉ để hiển thị tiến trình (FR74).
     - `Received { call_index, segment_id, text, has_han, source_hash }` và `Discarded { call_index, segment_id, reason }`: phát **sau khi luồng của lượt kết thúc**, ngay trước `CallDone`, mỗi câu của lượt đúng một sự kiện. Lúc đó mới biết một chỉ số có bị trùng hay không. `source_hash` là hash của `source_text` trong ảnh chụp của kế hoạch.
     - `reason` thuộc: `duplicate_index`, `unclosed`, `empty`, `missing`, `no_finish`, `interrupted`, `retired`. Khối chưa đóng khi luồng kết thúc lấy `no_finish` nếu `finish_reason` vắng mặt hoặc khác `"stop"`, ngược lại lấy `unclosed`.
     - `CallDone { call_index, finish_reason, usage }`: luôn được phát khi lượt kết thúc, kể cả khi bị huỷ hoặc hỏng, với usage nếu có.
     - Usage là của lượt. Tổng của thao tác cộng theo `call_index`, mỗi lượt một lần (FR76).
     - Thao tác kết thúc khi lệnh trả kết quả: `Ok` khi xong hoặc bị huỷ, `Err` mang `params` của mục 8 khi nhà cung cấp lỗi.
  6. **Trạng thái một hàng lô** (dữ liệu phiên của panel, AD-21; không bao giờ ghi vào `target_text`):
     - `queued` → `streaming` → `received`, hoặc `missing(reason)`. Câu thuộc lượt chưa từng được gửi khi thao tác dừng thì thành `not_sent`.
     - Nút đưa sang Editor của một hàng chỉ bật khi hàng đó ở `received`.
     - Nhãn hiển thị của `missing` là *thiếu kết quả AI*, không dùng chữ "chưa dịch" của Editor.
     - Khi nhận `Discarded`, webview xoá chữ đã stream của hàng đó. Chữ của hàng chỉ lấy từ `Received.text`.
  7. **Đối chiếu, ở mọi lượt.** Bộ chạy lô phán; `translate` không phán.
     - Một khối được nhận khi và chỉ khi: nó đã đóng, chỉ số nằm trong 1..k, chỉ số đó chỉ xuất hiện một lần, và chữ khác rỗng.
     - Chỉ số trùng thì không lần nào được giữ. Chỉ số ngoài khoảng 1..k thì bị bỏ.
     - Lượt kết thúc với `finish_reason == "stop"` (so khớp đúng chuỗi viết thường của endpoint tương thích OpenAI): mọi câu không được nhận thành `missing`.
     - `finish_reason` vắng mặt hoặc khác `"stop"` (kể cả `length`, chưa đo thấy): khối đã nhận được giữ, câu còn lại thành `missing(no_finish)`. Với nhà cung cấp cục bộ không gửi `finish_reason`, mục này giữ được mọi khối đã đóng.
     - Khớp **chỉ theo chỉ số**, không bao giờ theo độ dài hay nội dung.
     - ⚠️ Mô hình bỏ câu 5 rồi đánh số 5 cho bản dịch câu 6, đủ chỉ số và có `stop`: luật này **không** bắt được. Người duyệt ở FR72 là lớp canh, và lượt đo chưa thấy ca này.
  8. **Khi hỏng và khi huỷ.**
     - Lỗi từ nhà cung cấp (non-2xx theo AD-59, hoặc luồng đóng mà không có `[DONE]`) dừng thao tác. Khối hợp lệ đã đóng của lượt đó được giữ; câu còn lại của lượt đó thành `missing(interrupted)`; mọi lượt sau thành `not_sent`.
     - Lỗi mang `params` dạng dữ liệu `call_index`, `first_segment_id`, `last_segment_id` (AD-59 🔵).
     - Huỷ giữ các khối hợp lệ đã đóng; câu còn lại của lượt đang chạy thành `missing(interrupted)`; các lượt sau thành `not_sent`.
     - `missing` không dừng thao tác.
  9. **Không tự thử lại (AD-22, FR75).** Thử lại chỉ chạy khi người dùng bấm. Đó luôn là một thao tác **chế độ vùng chọn** trên tập `missing` ∪ `not_sent`, kể cả khi thao tác gốc là cả Chương, nên câu đã có bản dịch trong tập vẫn được dịch lại.
  10. **Đưa sang Editor (AD-47 🔵).**
      - Chỉ chữ của `Received` mới được đưa sang.
      - Lệnh đưa sang nhận `segment_id`, chữ và `source_hash`, rồi tính lại hash từ `source_text` hiện tại phía Rust. `segment_id` đã về hưu, hoặc hash không khớp, thì từ chối và không ghi gì, như AD-53 làm với Proofreader.
      - Bản nháp chưa ký mà người dùng gõ sau khi lượt bắt đầu đi qua đúng phép hỏi ghi đè `needs_confirmation` hiện có của `promote_ai_translation`.
      - Hai cờ `has_han` và `maybe_truncated` không chặn lượt đưa sang.
  11. **Cờ chữ Hán theo hình dạng chuỗi (AD-44).** `has_han` bật khi bản dịch chứa ít nhất một ký tự mà `core/dict::is_han` nhận, *và* nguồn của câu đó cũng chứa ký tự như vậy. Định nghĩa duy nhất của *ký tự Hán* là của AD-44; AD-60 không định nghĩa lại. Cờ không bao giờ loại câu.
  12. **Đường dịch một câu và Proofreader.**
      - Dịch một câu tại con trỏ giữ `assemble_prompt` và luồng hiện có. Khi `finish_reason` vắng mặt hoặc khác `"stop"`, kết quả mang cờ dữ liệu `maybe_truncated` (Ice 2026-10-27).
      - Mọi lô, kể cả lô chỉ có một câu, đi đường khối.
      - Proofreader không đổi và không phán `finish_reason`.
      - 🔵 2026-11-03: đường dịch một câu nay lắp và đọc theo ngữ pháp khối, mang câu kề, và vẫn giữ `maybe_truncated` (AD-65 mục 5).
      - 🔵 2026-11-29: `maybe_truncated` nay là cờ của từng bản trong ba bản, không phải cờ của kết quả (AD-70 mục 4).
  13. **FR71, FR145.**
      - Bản ghi prompt khoá theo `(thao tác, call_index)`: prompt, system, `segment_ids` theo thứ tự n, `sent_usage` của lượt, và sổ chèn của lượt.
      - Màn xem prompt của một câu hiện bản ghi mới nhất có câu đó là khối cần dịch, đánh dấu khối của nó. Nếu câu chỉ là ngữ cảnh thì màn ghi rõ điều đó.
      - Gửi lại (FR145) gửi đúng prompt của lượt và đọc kết quả theo các mục 4–8.
  14. **Test canh.** Mọi ca đi qua cổng nghe cục bộ với các khung viết tay; mỗi ca đỏ có đối chứng bằng phép GỠ thật nêu trong ngoặc:
      - (a) Luồng có `[DONE]` mà không có `finish_reason`, dừng giữa khối k ⇒ câu k..n là `missing(no_finish)`, ô k rỗng, nút đưa sang tắt. (Gỡ phép kiểm `finish_reason`.)
      - (b) `finish_reason: length` ⇒ giống (a).
      - (c) Có `stop` nhưng thiếu khối k ⇒ chỉ câu k thành `missing`, và lượt sau vẫn được gửi.
      - (d) Hai khối cùng chỉ số ⇒ không lần nào được giữ, không chữ nào của k được đưa sang. (Gỡ phép kiểm trùng.)
      - (e) Khối rỗng ⇒ `empty`.
      - (f) Dòng mở thiếu `<<<` ⇒ khối vẫn được nhận.
      - (g) Nguồn có một dòng `SEGMENT>>>` ⇒ không khối nào đóng sớm. (Gỡ bước chèn U+200B.)
      - (h) Huỷ giữa hai lượt ⇒ đúng k lượt đã gửi, và `CallDone` của lượt đang chạy vẫn được phát.
      - (h2) Khối k đóng sớm rồi một khối k thứ hai xuất hiện sau ⇒ không có `Received` nào cho k, và chưa từng có sự kiện nào cho phép đưa k sang Editor. (Gỡ việc hoãn `Received` tới cuối luồng.)
      - (i) Vùng chọn gồm hai đoạn rời ⇒ hai lượt, không có khối ngữ cảnh bắc qua. 🔵 2026-11-03: thay bằng AD-65 test (f).
      - (j) 250 câu cần dịch ⇒ ba lượt: 100, 100, 50.
      - (k) Đoạn 4 câu đã dịch nằm giữa ⇒ cắt lượt, lượt mới mang 3 câu ngữ cảnh.
      - (l) Câu `is_omitted` không có trong prompt nào.
      - (m) Câu ngữ cảnh có trong prompt, nhưng không có sự kiện nào mang `segment_id` của nó.
      - (n) Có ký tự Hán trong bản dịch ⇒ `has_han` bật, câu vẫn `received`.
      - (o) System prompt không rỗng ⇒ phần dặn định dạng đứng **sau** nó; system prompt rỗng ⇒ phần dặn là toàn bộ message system.
      - (p) Thân không có marker `glossary_terms` ⇒ không có Glossary nào trong prompt lượt, sổ chèn ghi "không hỏi". (Gỡ phép kiểm marker.)
      - (q) Lỗi non-2xx ở lượt 2 ⇒ thao tác dừng, lượt 1 được giữ, `params` mang `call_index = 2`.
      - (r) Thử lại chỉ gửi các câu `missing` và `not_sent`; một câu đã có bản dịch trong tập vẫn được dịch lại, không thành khối ngữ cảnh.
      - (s) Người dùng sửa nguồn của câu k giữa chừng ⇒ lệnh đưa sang từ chối k. (Gỡ phép so hash.)
      - (s2) `Planned` mang đủ mọi lượt, và webview không chứa hằng số trần lượt nào.
      - (t) Tổng usage của thao tác bằng tổng các `CallDone`.
      - (u) Chính sách TM được đọc đúng một lần mỗi thao tác.
  15. **Đổi gì, không đổi gì.**
      - Đổi: AD-14, AD-47 và AD-59 mỗi chỗ nhận một dòng 🔵 trỏ về đây. Quy tắc "lỗi đầu tiên dừng lô và nêu tên câu" của spec 4.9 nhường chỗ cho mục 7 và 8; story thi hành ghi 🔵 vào spec đó.
      - Không đổi: system prompt mặc định; AD-15, AD-22, AD-29, AD-36. AD-57 được áp theo đúng "một lần mỗi thao tác". Proofreader giữ khuôn của nó (commit `dc8b39d`).

- **Phương án bị loại:**
  - **Cả Chương trong một lượt:** 0/3 lần chạy trọn ở Chương 667 câu.
  - **Trần 200 hoặc 300 câu:** đều cho `stop` ở 7/7 lượt, cùng tiền và cùng thời gian; lượt 200 thiếu câu cuối. Ice chọn 100 ngày 2026-10-27.
  - **Webview chia lượt:** logic miền lọt sang Vue (AD-1), và hai tầng có thể chia lệch nhau.
  - **Phát chữ vào hàng mà không có `Received` / `Discarded`:** Prevents 3.
  - **Gửi câu `is_omitted` làm ngữ cảnh:** Ice chọn không gửi ngày 2026-10-27.
  - **Mỗi câu một request, thêm câu kề vào prompt (phương án C):** Ice chọn gom câu.
  - **Batch API:** không hợp khi người dùng đang chờ, và cần thêm một điểm mạng (AD-15).
  - **Để phần dặn định dạng trong text người dùng sửa được:** Prevents 7.

  → bằng chứng:
  - Lượt đo 2026-10-27 với một mô hình (`gemini-3.5-flash-lite`), mỗi cấu hình chạy một lần, trên văn bản công cộng: `_bmad-output/initiative-auratranslate/ad-brief-dich-ca-chuong-mot-luot/do-m2.md`, gồm script và JSON từng lượt.
    - zh 356 câu một lượt: rơi 1–2 câu, có `stop`.
    - en 667 câu một lượt: cắt 3/3.
    - en chia lượt 100, 200 và 300 câu: 14/14 lượt có `stop`, thiếu 0, 1 và 0 câu; mỗi cách khoảng $0,06 và 100–114 giây.
  - `gemini-3.8-flash` (preset của app) và nhà cung cấp cục bộ chưa được đo.
  - Hồ sơ: `ad-brief-dich-ca-chuong-mot-luot.md`.
  - Review: `reviews/review-ad-60-{rubric,reality,adversary}-2026-10-27.md`.
  - Mã đọc: `src-tauri/src/core/ai/client.rs:468 (translate) @ 7bd1f90`, `src-tauri/src/commands/aitranslate.rs:1034 (run_batch_call) @ 7bd1f90`.
  - Lịch sử: `915f1af` (dịch lô mỗi câu một request), `dc8b39d` (Proofreader gom câu).

### AD-61 — Tìm kiếm Library suy chế độ dấu từ truy vấn: gõ không dấu thì khoan dung, gõ có dấu hoặc chữ Hán thì chính xác; không còn nút chọn

- **Binds:** C1. Các chỗ trong mã:
  - `core/library/indexer.rs`: `Indexer::search`, `SearchMode`, `SearchReport`, hàm thuần phân loại truy vấn, `fold_diacritics_case_preserving`.
  - `commands/library.rs`: `search_library`, `search_library_scoped`.
  - Frontend: `src/config/library.ts` (`searchLibrary`, `SearchReport`), `src/modes/librarySearch.ts`, `src/modes/LibraryMode.vue`, `src/commands/index.ts`, `src/main.ts`, `src/i18n/vi.json`.
- **Prevents:**
  1. Người dùng phải biết có hai chế độ và bấm đúng nút trước khi tìm. Gõ "chi" mà chỉ mục có một chữ "chi" thì hôm nay không ra "chỉ/chí/chì", và không có gì báo rằng còn kết quả khác.
  2. Gõ có dấu mà nhận lẫn mọi biến thể dấu ("má" ra cả ma/mà/mả): đúng lỗi AD-27 sinh ra để chặn.
  3. Hai tầng cùng phân loại truy vấn theo hai cách khác nhau.
  4. Một hit khớp đúng chữ rơi khỏi danh sách vì trần cắt danh sách khoan dung theo thứ hạng của chỉ mục `_nd`.
  5. Chạy thêm một lượt trigram `_nd` cho truy vấn chữ Hán: phép gấp dấu không đổi chữ Hán, nên lượt đó ra đúng tập kết quả của lượt chính xác mà tốn thêm thời gian.
- **Rule:**

  1. **Một chỗ phân loại, ở Rust.** Một hàm thuần trong `core/library/indexer.rs` nhận truy vấn đã cắt khoảng trắng và trả `SearchMode`. Kết quả là `Lenient` khi và chỉ khi truy vấn có ít nhất một chữ ASCII `[A-Za-z]` **và** `fold_diacritics_case_preserving(q) == q`, tức không có `đ`/`Đ` và không có dấu nào, dù ở dạng dựng sẵn (NFC) hay dấu tổ hợp (NFD). Mọi truy vấn khác cho `Exact`: có dấu, chữ Hán, hoặc chỉ có số và dấu câu. `search_library` và `search_library_scoped` bỏ tham số `mode`. Webview không phân loại và không gửi chế độ. `SearchMode::from_wire` và khoá `err.library.unknown_search_mode` mất người dùng nên bị xoá.
  2. **Chính xác vẫn chạy trước, tự nới giữ nguyên.** Lượt chính xác luôn chạy trước, kể cả khi phân loại ra `Lenient`; tập rowid của nó vẫn là nguồn duy nhất cho nhãn `match_kind`. Phân loại ra `Exact`, lượt chính xác trả 0 hàng, chỉ mục không rỗng thì tự nới như hôm nay (`widened = true`).
  3. **Hit khớp đúng chữ đứng trước và không bị trần cắt.** Ở lượt khoan dung, mỗi nửa (bản dịch, nguyên văn) trả các hit của lượt chính xác theo thứ tự của nó, rồi mới tới các hit `_nd` có rowid ngoài tập đó, tất cả cắt chung ở trần của nửa đó. Hôm nay danh sách `_nd` thay hẳn danh sách chính xác, nên một hit khớp đúng chữ có thể bị cắt mất (Prevents 4).
  4. **Báo cáo nói được vì sao.** `SearchReport.mode` nay mang chế độ phân loại từ truy vấn, không còn là chế độ người dùng chọn. `effective_mode`, `widened` và bất biến `widened == (mode == Exact && effective_mode == Lenient)` không đổi. Dòng trạng thái tách ba trường hợp, mỗi trường hợp một khoá i18n riêng: chính xác; khoan dung vì gõ không dấu (câu nói rõ đã tìm cả các biến thể dấu); khoan dung vì tự nới (câu có sẵn). Tám trạng thái của `librarySearch.ts` thêm hai giá trị cho trường hợp thứ hai, cả lúc có kết quả lẫn lúc không có; story thi hành đặt tên.
  5. **Bỏ nút chọn.** Bỏ khối `ui-seg` "Chế độ dấu" ở `LibraryMode.vue`, hai lệnh `library.search_mode_exact` và `library.search_mode_lenient` (đăng ký, cổng tiêm, handler), cùng các khoá i18n của chúng. Một phím tắt người dùng đã gán cho hai id này không được làm hỏng lượt nạp Cài đặt; một ca test canh việc đó.
  6. **Test canh.**
     - (a) Bảng phân loại thuần: `ma cua toi` cho `Lenient`; `má` cho `Exact`; `di` cho `Lenient`; `đi` cho `Exact`; `a` + U+0301 (NFD) cho `Exact`; `分久必合` cho `Exact`; `brown fox` cho `Lenient`; `2500` cho `Exact`; `分久 ab` cho `Lenient`.
     - (b) Ca qua lệnh `search_library`, không gọi thẳng hàm phân loại. Fixture có **cả** một segment chứa đúng chữ "chi" **và** một segment chứa "chỉ". Truy vấn `chi` ra cả hai, hit "chi" mang `Exact` và đứng trước. Truy vấn `chỉ` chỉ ra "chỉ". ⚠️ Nếu thiếu segment "chi" đúng chữ, lượt chính xác ra 0 và tự nới cũng ra kết quả y hệt, nên ca đó xanh ở cả hai nhánh và không canh gì. Đối chứng đỏ: GỠ lời gọi phân loại trong `Indexer::search` (chế độ cố định `Exact`) thì ca `chi` đỏ vì thiếu "chỉ".
     - (c) Trần: trần nhỏ, hit đúng chữ có thứ hạng thấp trong `_nd` vẫn có mặt. Đối chứng đỏ: trả lại danh sách `_nd` trần.
  7. **Đo.** Truy vấn chữ Hán không đổi đường đi (đo 10.9: p95 ≤ 183,9 ms). Story thi hành thêm vào bộ đo `6-18-ban-do` hai ca chưa từng đo: một truy vấn Latin không dấu làm cắt trần ở nửa nguyên văn tiếng Anh, chế độ khoan dung, và một truy vấn trộn Hán với Latin. Cả hai phải đạt NFR3 (p95 < 500 ms); đỏ thì quay lại AD này, không nới ngưỡng.
  8. **Đổi gì, không đổi gì.**
     - Đổi: AD-27 nhận một dòng 🔵 trỏ về đây. Spec Story 5.10 nhận 🔵 do story thi hành ghi. FR9 ("hai chế độ… chỉ nới lỏng khi… người dùng yêu cầu") cần John sửa qua correct-course: hai chế độ vẫn còn, nhưng "người dùng yêu cầu" nay là gõ không dấu, không phải bấm nút. Mục L5 của `ux-auratranslate/library-nghiem-thu-thi-giac.md` (hàng điều khiển có `Chính xác dấu | Không dấu`) cần Sally sửa.
     - NFR8, cách đọc của AD này, chờ John xác nhận: NFR8 đứng nguyên. Chỉ mục chính vẫn phân biệt dấu, và là chỉ mục duy nhất quyết kết quả cho mọi truy vấn có dấu. Chỉ mục phụ chỉ chạy cho truy vấn không mang dấu nào, nơi không có dấu để phân biệt. Lỗi NFR8 chặn ("má" gộp với ma/mà) không thể xảy ra.
     - 🔵 2026-10-28: John đã sửa FR9 và xác nhận cách đọc NFR8, mỗi chỗ một dòng 🔵 trong PRD. Còn lại mục L5 (Sally).
     - Không đổi: hai chỉ mục `_nd`, các cột `*_text_fold`, phép gấp dấu, sàn 3 ký tự của nửa nguyên văn, AD-27 ở C3 (tra từ điển).
  9. **Giới hạn chấp nhận.** Không còn cách tìm *chỉ* đúng chữ không dấu: gõ "chi" luôn ra cả "chỉ/chí". Hit đúng chữ đứng trước và mang nhãn, nên vẫn tìm được, nhưng danh sách dài hơn. Trên thư viện của Ice, 9 trong 59 từ không dấu có hit đúng chữ bị ảnh hưởng.

- **Phương án bị loại:**
  - **(A) Luôn chạy cả hai, gấp cả truy vấn có dấu:** gõ "má" ra mọi biến thể (Prevents 2), và mọi truy vấn chữ Hán trả thêm một lượt trigram trùng (Prevents 5). Ice chọn (B) ngày 2026-10-28.
  - **Giữ hai nút (hiện trạng):** Prevents 1.
  - **Webview phân loại truy vấn:** Prevents 3; logic miền lọt sang Vue (AD-1).
  - **Coi mọi truy vấn có `fold(q) == q` là không dấu, kể cả chữ Hán:** Prevents 5. Ca Hán ở chế độ khoan dung chưa đo; ước lượng thô là gấp đôi lượt nguyên văn, p95 khoảng 360 ms.

  → bằng chứng:
  - Bộ đo NFR3 của Story 10.9 (`_bmad-output/implementation-artifacts/6-18-ban-do/nfr3-raw.tsv`, bản release, macOS, 5.000 Chương / 50.000 segment, 3 phiên × 200 mẫu), p95 theo phiên: chính xác `má của tôi` 102,0–103,3 ms; tự nới `ma cua toi` 100,6–103,6 ms; khoan dung chọn tay `ma cua toi` 102,5–103,6 ms; chữ Hán chính xác `分久必合` 180,4–183,9 ms.
  - Thư viện thật của Ice ngày 2026-10-28 (`library-index.db`, 103 segment, 14 Tác phẩm, 306 từ trong chỉ mục bản dịch, đọc qua `fts5vocab`, chỉ đọc): 59 từ ASCII có hit đúng chữ; 9 từ có thêm hit ở `_nd` (`hoan` 1→5, `chi` 1→4, `cung` 2→5, `bang` 1→3, `phong` 3→5, `ba` 2→3, `du` 2→3, `dung` 1→2, `quan` 2→3). Bảy truy vấn có dấu (`là`, `có`, `của`, `một`, `người`, `mà`, `đã`) cho số hit chính xác bằng số hit khoan dung.
  - Mã đọc: `src-tauri/src/core/library/indexer.rs:1084` (tự nới), `:1111-1145` (lượt khoan dung thay danh sách), `:1251` (`fold_diacritics_case_preserving`), `:1402` (`SearchMode`), `src-tauri/src/commands/library.rs:828`, `:848`, `src/modes/LibraryMode.vue:405-422`, `src/commands/index.ts:2579-2595`.

### AD-62 — Mọi command là chức năng độc lập phải có một điểm chuột; ngoại lệ là một trong năm loại khai trên chính command; cổng là Kiểm M của `check:commands`, hạ kèm một sổ nợ chỉ được co lại

- **Binds:** C1, C2, C8, toàn bộ frontend. Các chỗ trong mã: `src/commands/registry.ts` (`CommandSpec`), mọi lượt `register()` trong `src/commands/index.ts`, mọi `.vue` dưới `src/`, `scripts/check-commands.mjs`, `scripts/lib/commands-scan.mjs`, `src/commands/README.md`, `src/AGENTS.md`.
- **Prevents:**
  1. Một chức năng chỉ dùng được bằng phím. Ở baseline, 15 command có hợp âm mặc định mà không có đường chuột nào (`editor.confirm_segment`, `review.open`, `history.open`, `glossary.add_term`…); người không nhớ phím không biết chức năng có tồn tại.
  2. Command không có hợp âm mặc định và không chỗ nào gọi (9 ở baseline): chỉ tới được khi người dùng tự gán phím.
  3. Mỗi story tự quyết "lệnh này không cần nút" theo một tiêu chí riêng.
  4. Miễn trừ sống lâu hơn lý do của nó: command đã bị xoá hoặc đã có nút mà dòng miễn trừ vẫn còn.
  5. Sổ nợ thành chỗ đẩy command mới vào để gỡ đỏ.
  6. Cổng xanh trên một cây đọc ra 0 thuộc tính hoặc 0 command.
- **Rule:**

  1. **Điểm chuột.** Điểm chuột của `<id>` là một thuộc tính `@click`, `@dblclick`, `@submit` hoặc `@contextmenu` (có thể kèm modifier; `v-on:` tương đương) trong template của một `.vue` dưới `src/`, có giá trị đúng là `dispatch('<id>')` literal, cùng hình dạng Kiểm A cưỡng chế cho `@click`. Không tính: `@mousedown`/`@pointerdown`, listener trên `document`, lời gọi qua một hàm. Ở kho này `@mousedown` là cửa nhắm mục và đặt caret, không phải cửa thao tác (`onCellMouseDown`, `src/panels/GridPanel.vue:962`). Một `@submit` đang gọi hàm viết lại thành `dispatch` literal. Nếu hàm đó truyền chỉ số hàng (`src/TmManageOverlay.vue:723`, `src/PromptLibraryOverlay.vue:691,707`), hàng phải được nhắm trước bằng `@mousedown`, rồi command đọc con trỏ đã nhắm, theo khuôn `src/GlossaryHarvestOverlay.vue:163`. `src/PromptLibraryOverlay.vue:763` viết lại thẳng được.
  2. **Sàn.** Mỗi command đã đăng ký thuộc **đúng một** trong ba nhóm: có ít nhất một điểm chuột; khai `pointer` (mục 3); nằm trong sổ nợ (mục 5). Có điểm chuột mà vẫn khai `pointer` hoặc vẫn ở sổ nợ là đỏ; vừa khai vừa ở sổ nợ cũng đỏ.
  3. **Năm loại không phải chức năng độc lập: tập đóng, khai trên `CommandSpec`.**
     - Trường tuỳ chọn `pointer?: { kind, reason, at?, via? }` trên `CommandSpec`, khai ngay ở lượt `register()`, kể cả trong các vòng tuple. `kind` là union chuỗi, không `enum` (`registry.ts` phải nạp được bằng Node thuần). `reason` là một câu không rỗng. `at` (một đường dẫn `.vue`/`.ts` dưới `src/`) bắt buộc với `aim` và `auto`, cấm với loại khác. `via` (một id) bắt buộc khi và chỉ khi `kind` là `via`. `frozen()` ở `registry.ts` hôm nay chép từng trường một, nên nó phải chép cả `pointer` (đóng băng sâu); một ca hành vi của Kiểm C khẳng định `pointer` còn nguyên sau `register()`.
     - `focus`: chỉ dời focus hoặc caret tới một đích tự bấm được (`focus.next_panel`, `tm.fuzzy.focus`, `editor.next_segment`).
     - `aim`: bước con trỏ trên một danh sách mà chuột nhắm thẳng được từng mục (`glossary.harvest.next`, `library.work_next`). Cổng đòi tệp `at` có ít nhất một thuộc tính `@mousedown` hoặc `@pointerdown`.
     - `gesture`: thay cho một cử chỉ chuột gốc của nền tảng (`selection.extend_*` thay kéo bôi đen).
     - `auto`: app tự dispatch khi có một sự kiện chuột (`lookup.lookup_selection` khi thả chuột, `at: src/main.ts`, dòng 1302; `reading.lookup_close` khi bấm ra ngoài popup, `at: src/modes/ReadingLookupPopup.vue`). Cổng đòi một `dispatch('<id>')` literal trong mã của tệp `at`, ngoài template và ngoài comment. `at` không được là `src/commands/**`. `reason` nêu tên sự kiện chuột.
     - `via`: cùng kết quả là điểm chuột của command khác (`shortcuts.open` qua `settings.open`). Cổng đòi `via` là một command đã đăng ký, có điểm chuột, và không tự khai `pointer`, nên không có chuỗi `via`.
     - Mọi command ngoài năm loại là một chức năng độc lập cần dùng, kể cả 9 command không chỗ nào gọi: mỗi cái có điểm chuột, khai một loại, vào sổ nợ, hoặc bị xoá. Command không ai cần thì xoá, không khai. Thêm loại thứ sáu là sửa AD này.
     - ⚠️ Cổng không kiểm được ngữ nghĩa: đích của `focus` có bấm được không; danh sách ở tệp `at` của `aim` có đúng là danh sách command đó bước không; `via` có thật cùng kết quả không; `dispatch` trong tệp `at` của `auto` có nằm trong handler chuột không. Đó là việc của review.
  4. **Kiểm M trong `check:commands`.**
     - Đọc bộ command thật mà Kiểm E đã nạp (`commandRegistry.list()`, trường `pointer` đọc lúc chạy) và thuộc tính từ `scanVueAttrs` trên tập `parsed` sẵn có. Không parse cây lần hai, không cổng thứ mười lăm; ba danh sách cổng và `check:gates` không đổi.
     - Đỏ khi: một command không thuộc nhóm nào ở mục 2, hoặc thuộc hai nhóm; `kind` ngoài tập; `reason` rỗng; `at`/`via` thiếu, thừa, hoặc không đạt điều kiện ở mục 3; sổ nợ vi phạm mục 5.
     - Thuộc tính `@submit` và `@dblclick` hôm nay nằm dưới bảng handler của Kiểm K (`HANDLER_ATTR_RE`, `scripts/check-commands.mjs:2355`). Story nào viết một `@submit` thành `dispatch` literal thì gỡ hàng của hàm cũ khỏi bảng đó trong cùng commit.
     - Một sàn quần thể qua `judgeFloor`, cùng khuôn `COMMAND_FLOOR`, trên số command có điểm chuột (259 ở baseline).
  5. **Sổ nợ chỉ co lại.**
     - Hai mảng id hằng trong `scripts/check-commands.mjs`, cạnh Kiểm M. `POINTER_DEBT_BASELINE` là đúng tập id đỏ lúc hạ cổng, viết một lần trong commit hạ cổng và sau đó chỉ được gỡ id. `POINTER_DEBT` là nợ còn mở. Đỏ khi: `POINTER_DEBT` có id trùng, có id ngoài `POINTER_DEBT_BASELINE`, hoặc có id không còn được đăng ký.
     - Command mới không bao giờ vào sổ: nó có điểm chuột hoặc khai `pointer`. Story vá gỡ id khỏi `POINTER_DEBT`, và khỏi `POINTER_DEBT_BASELINE` khi id đó bị xoá hẳn.
     - ⚠️ Cả hai mảng ở cùng một tệp, nên một commit vẫn có thể thêm id vào cả hai. Cổng chặn lượt thêm lẳng lặng vào `POINTER_DEBT`; lượt thêm vào baseline chỉ hiện ra trong diff để review bắt.
     - Chủ của nợ nằm ở `deferred-work.md`, mỗi bề mặt một mục, `Chủ:` là story vá có trong cây vé, nên `check:debt-owner` canh được. Cổng không đọc `_bmad-output`.
  6. **Test canh.** Mỗi đối chứng đỏ là một phép gỡ thật.
     - (a) Xoá thuộc tính `@click="dispatch('mode.reading')"` ở `src/App.vue`, giữ nút: Kiểm M đỏ với đúng id `mode.reading`.
     - (b) Khai `pointer` cho một command đã có điểm chuột: đỏ vì miễn trừ chết.
     - (c) Gỡ một id khỏi `POINTER_DEBT` mà không thêm nút: đỏ với đúng id đó.
     - (d) Gỡ điểm chuột của command mà một `via` đang trỏ tới (hôm nay `settings.open` ở `src/TitlebarToolsMenu.vue`): đỏ ở `via`, không chỉ ở chính command đó.
     - (e) Gỡ lượt `dispatch` trong tệp `at` của một `auto` (hôm nay `src/main.ts:1302`, chuyển sang tệp khác): đỏ ở `auto`.
     - (f) Gỡ thuộc tính `@mousedown` trong tệp `at` của một `aim`: đỏ ở `aim`.
     - (g) Gỡ lượt `register()` của một id còn trong `POINTER_DEBT`: đỏ vì id nợ không còn được đăng ký.
     - (h) Self-check trên fixture giả, cùng khuôn Kiểm C/D, cho các nhánh không thể là phép gỡ trên cây thật: miễn trừ chết (khai `pointer` mà có điểm chuột); id nợ mà có điểm chuột; `kind` ngoài tập; `reason` rỗng; `at`/`via` thừa hoặc thiếu; `POINTER_DEBT` có id trùng hoặc ngoài baseline; `@dblclick`/`@submit`/`@contextmenu` có modifier được tính; `@mousedown` và `@submit="fn()"` không được tính. Các ca này canh bộ phân loại, không canh dây nối; dây nối do (a)–(g) canh.
     - (i) Mỗi id rời `POINTER_DEBT` kèm một ca Vitest mount bề mặt chứa nút mới, bấm nút, và khẳng định `dispatch('<id>')` đã chạy. Đối chứng đỏ: gỡ thuộc tính khỏi nút. Kiểm M chỉ chứng minh văn bản tồn tại, ca này chứng minh nút bấm được. 🔵 2026-10-30 (Ice): id rời sổ sau khi khai `pointer` không có nút để bấm. Nó kèm một ca Vitest bắn sự kiện chuột thật vào bề mặt và khẳng định con trỏ hoặc vùng chọn đổi đúng. Đối chứng đỏ: gỡ handler chuột khỏi bề mặt.
  7. **Số lúc hạ cổng.** Baseline `44573b6e`, phân loại đề xuất, story thi hành xếp lại từng id: 329 command; 259 có điểm chuột; 70 không. Trong 70 đó, đề xuất 29 khai `pointer` (`focus` 9 · `aim` 10 · `gesture` 4 · `auto` 2 · `via` 4) và 41 vào sổ nợ. `library.list_works` và `library.list_chapters` không đạt `auto`: Thư viện gọi thẳng `loadWorks()` (`src/modes/LibraryMode.vue:154,169,189`), không `dispatch`. Hai id này được đề xuất là `via` (`mode.library`, `library.open_work`); story thi hành chọn giữa `via` và đổi lời gọi thẳng thành `dispatch` + `auto`. Hai nhóm nợ lớn nhất: lưới Editor (xác nhận, gộp/tách, bỏ/khôi phục, đoạn đích, chọn nhiều đoạn) và tầng khối của nhập URL. Chỗ đặt nút cho từng nợ là việc của Sally. 🔵 2026-10-30 (Story 14.1, Ice duyệt): cổng thật đọc 258 command có điểm chuột, 71 không; số 259 đếm nhầm comment ở `src/PromptLibraryOverlay.vue:18` nên `prompt.library.close` không có điểm chuột thật. Lúc hạ cổng: 27 khai `pointer`, 44 vào sổ nợ, `POINTER_FLOOR` 220.
  8. **Đổi gì / không đổi gì.**
     - Đổi: AD-34 nhận một dòng 🔵 trỏ về đây. `src/commands/README.md` §*Thêm một command* và `src/AGENTS.md` §Conventions mỗi chỗ thêm một dòng luật. PRD chưa có yêu cầu sàn chuột (NFR17 chỉ nói bàn phím); sau khi Ice ký, John thêm một NFR qua correct-course.
     - Không đổi: Kiểm A, AD-34 §1 (mọi thao tác đi qua một registry), `unbound()`, màn hình phím tắt.
  9. **Giới hạn chấp nhận.**
     - Kiểm M không kiểm tầm với. Một điểm chuột nằm trong lớp phủ mà chỉ một id nợ mở được (lớp phủ lịch sử, mở bằng `history.open`), trong một `v-if` không bao giờ đúng, hoặc trên nút `:disabled` mãi mãi vẫn được tính. Ca (i) ở mục 6 bù cho từng nút mới; nút cũ không được rà lại.
     - Theo lựa chọn của Ice ở Q2, `@dblclick` và `@contextmenu` là điểm chuột dù người dùng khó tự tìm ra. Ở baseline, 2 command chỉ có điểm `@dblclick` và 5 command chỉ có điểm `@submit`.
     - Cổng chỉ thấy các command mà `installCommands({ setMode, isMac: true })` đăng ký dưới Node. Một lượt đăng ký có điều kiện theo nền tảng hoặc theo dữ liệu thì cổng không thấy.

- **Phương án bị loại:**
  - **Chỉ command có hợp âm mặc định (32 đỏ):** bỏ lọt tầng khối nhập URL, cắt cặp ở nhập song ngữ và 9 command không ai gọi. Ice chọn mọi command, 2026-10-30.
  - **Tính cả `@mousedown` và lời gọi qua hàm:** làm mờ ranh giới thao tác/nhắm mục mà Kiểm A dựng.
  - **Miễn trừ trong một danh sách ở `scripts/`:** người thêm command không thấy câu hỏi ngay chỗ đăng ký; đổi tên id chỉ bị bắt qua phép kiểm miễn trừ chết. Ice chọn trường trên `CommandSpec`, 2026-10-30.
  - **Cổng riêng `check:pointer`:** sửa ba danh sách cổng và `check:gates`, phải tách `maskFile` (chưa export) ra `scripts/lib/`, parse lại toàn cây thêm một lần. Ice chọn Kiểm M, 2026-10-30.
  - **Chỉ hạ cổng khi các story vá đã xong:** trong lúc chờ, không gì chặn một command mới thiếu nút.
  - **Một trần số (`POINTER_DEBT_CEILING`):** gỡ một id để lại một chỗ trống, và một commit có thể nâng trần cùng lúc thêm id. Tập con của baseline chặn cả hai.
  - **Trần số lượng cho từng loại miễn trừ:** trần nằm cùng tệp với khai báo nên nâng được trong cùng commit; nó không mạnh hơn chính dòng `pointer` hiện trong diff.
  - **Mount và bấm thử cho cả 259 điểm chuột:** rà lại mọi nút cũ, giá quá lớn so với lỗi nó bắt. Chỉ nút mới phải có ca (mục 6 (i)).

  → bằng chứng: `.memlog.md` 2026-10-30 · `ad-brief-san-chuot/` · `reviews/review-ad-62-{rubric,reality,adversary}-2026-10-30.md` · đo trên máy Ice, một lượt, cache ấm: `node scripts/check-commands.mjs` 1,00 s, `node -e 0` 0,08 s; người rà thực tế đo lại độc lập ra 329 / 259 / 70 / 32 · mã đọc: `src/commands/registry.ts:45`, `:135` (`frozen`), `src/commands/index.ts:5391` (`installCommands`), `scripts/check-commands.mjs:238` (`COMMAND_FLOOR`), `:449-533` (Kiểm A), `:1371` (Kiểm E nạp bộ command), `:2355` (`HANDLER_ATTR_RE`), `scripts/lib/commands-scan.mjs:362` (`scanVueAttrs`).

### AD-63 — So khớp tiếng Trung gấp phồn/giản bằng một bảng biên dịch vào binary; chữ lưu, ranh giới token và điền sẵn FR58 giữ nguyên văn

- **Binds:** C4, C5, C6, C8. Các chỗ trong mã:
  - `core/matching/mod.rs` (`ZH_FOLD`, `fold_char`, `fold_zh`, `find_terms` nhánh `Zh`, `SimilarityScorer::units`), `core/matching/zh_fold.txt`, `scripts/gen-zh-fold.mjs`.
  - `core/glossary/store.rs` (`resolve_overlaps`, `filter_import_scan_candidates_by_scope`, `variant_term_for_quick_add`), `core/glossary/estimate.rs` (`estimate_import_candidates`, `EstimateExclusions`), `commands/project/wire.rs` (`estimate_import_glossary`), `commands/glossary.rs` (`QuickAddLookup.variant_term`).
  - `core/tm/mod.rs` (`concordance_key`, `target_suggestions_for_term`, `load_same_length_pair_rows`).
  - Đi qua `find_terms`, không đổi mã: `core/glossary/candidate_store.rs` (`chapter_span_counts_in`), `core/export/harvest.rs` (`harvest_work`).
  - Frontend: `src/config/glossary.ts`, `src/glossaryQuickAddState.ts`, `src/GlossaryQuickAdd.vue`.
- **Prevents:**
  1. Glossary giữ `大纪元` (giản thể), Tác phẩm viết `大紀元` (phồn thể): nhánh `Zh` tìm chuỗi nguyên văn nên 0 lượt khớp, prompt không nhận thuật ngữ và không báo lỗi. Đo trên 10 câu thật: dạng giản 0 lượt, dạng phồn 13 lượt.
  2. TM không tìm được câu khác dạng chữ và dải chốt không có gợi ý TM: Glossary bắt được biến thể mà TM không bắt được, đúng lỗi AD-17 chặn.
  3. Quét import đề xuất lại `大紀元` khi Glossary đã có `大纪元`, và quick-add mở chế độ thêm mà không báo mục kia.
- **Rule:**
  1. `find_terms` nhánh `Zh` gấp cả văn bản lẫn thuật ngữ qua một hàm gấp theo lớp tương đương: mỗi ký tự về điểm mã nhỏ nhất của lớp, nên hàm tự lũy đẳng. Ranh giới token của jieba tính trên văn bản GỐC; span trả về là byte vào chuỗi gốc.
  2. Mọi cặp trong bảng cùng dài 3 byte UTF-8 (U+3400..U+FFFF), nên văn bản đã gấp giữ nguyên offset byte. `load_same_length_pair_rows` lọc theo độ dài byte ở SQL cũng dựa vào bất biến này. Bảng nạp vào `Vec<u16>`, nên một dòng ngoài BMP sẽ bị bỏ qua im lặng.
  3. `find_terms` trả mọi lượt khớp và không phân xử. Cùng một span, `resolve_overlaps` (`core/glossary/store.rs`) chọn: mục khớp nguyên văn trước, rồi tầng Work trước Global, rồi `term_index`; mục đã chốt thua mục chờ chốt vẫn vào `suppressed_by_pending_overlap`. `source_term` của mục Glossary vẫn đi vào prompt và ledger. `chapter_span_counts_in` và `harvest_work` đọc thẳng `find_terms`, không qua `resolve_overlaps`, nên mọi mục cùng lớp đều được tính trên cùng span.
  4. Bảng là dữ liệu sinh ra (`node scripts/gen-zh-fold.mjs`) từ cặp một ký tự `headword`/`headword_simp` của `unihan`, `cc-cedict`, `cvdict` trong `dict-core.db`: 6.835 ký tự, 3.179 lớp, lớn nhất 8 chữ. Không đọc từ điển lúc chạy, không thêm crate. `MatchLang::En` của `find_terms` và `SimilarityScorer` không đổi; năm đường chuỗi ở mục 5 gấp không theo `MatchLang`, nên gấp ở mọi Tác phẩm, vô hại vì bảng chỉ chứa chữ Hán. Bảng chỉ là quan hệ tương đương của ký tự, không mang nghĩa và không phải bản ghi từ điển, nên AD-19 và AD-25 không áp cho nó; đổi `dict-core.db` không tự đổi bảng. Bảng chỉ lấy từ ba nguồn nền, không từ lớp gỡ rời, nên AD-10 và FR112 không đổi.
  5. Đầu ra hàm gấp chỉ dùng để so sánh trong bộ nhớ, không ghi xuống đĩa và không qua IPC, nên đổi bảng không cần migration. Mọi đường dưới đây gọi hàm gấp của `core::matching` (`fold_zh` cho chuỗi, `fold_char` cho từng ký tự, cùng một bảng): khớp mờ TM (`SimilarityScorer::units` qua `fold_char`, câu chỉ khác dạng chữ tối đa 99%), Concordance và tìm trong màn quản lý TM (`concordance_key`, màn quản lý so cả nguồn lẫn đích), gợi ý bản dịch cho thuật ngữ (`target_suggestions_for_term`), lọc ứng viên quét import (`filter_import_scan_candidates_by_scope`), ước lượng FR137 với phần Glossary (`estimate_import_candidates`, phần hàng chờ vẫn nguyên văn như `ON CONFLICT` của lượt quét thật), và dòng báo mục khác dạng chữ của quick-add (`variant_term_for_quick_add`, không chặn lưu). Cố ý nguyên văn: `ngrams` (đầu ra thành `source_term` ứng viên), `pairs_for_source` (điền sẵn FR58 chỉ cho câu y hệt), `similarity_percent`, `diff_spans`, khoá ghi `live_copies`/`update_copies_target`, và khoá `source_term` của Glossary (`发` và `髮` vẫn là hai mục). Ice chốt 2026-11-01.
  6. **Test canh.** Mỗi đối chứng đỏ là một phép gỡ thật.
     (a) Bảng và offset (mục 1, 2): `the_fold_table_is_three_byte_idempotent_and_large_enough`, `folding_keeps_byte_spans_on_the_original_text`. Gỡ thân `fold_zh` đỏ năm ca của `matching_contract`.
     (b) Ranh giới trên văn bản gốc (mục 1): `a_folded_term_cutting_a_jieba_token_is_still_rejected`, `jieba_splits_traditional_text_by_character_so_a_short_term_matches_inside_a_word`. Đổi tokenize sang văn bản đã gấp đỏ ca đầu.
     (c) Phân xử (mục 3): `find_terms_returns_both_a_verbatim_and_a_fold_only_term_on_the_same_span`, `the_verbatim_entry_gets_the_one_mark_when_a_simplified_and_a_traditional_entry_coexist`, `the_work_tier_wins_between_two_fold_only_entries_of_different_tiers`, `a_verbatim_global_entry_beats_a_fold_only_work_entry`, `a_confirmed_fold_only_term_losing_to_a_pending_verbatim_term_is_listed_as_suppressed`. Gỡ tie-break tầng đỏ ca tầng; đảo nguyên văn và tầng đỏ ca Global.
     (d) `En` không đổi (mục 4): `english_matching_does_not_fold_han_forms`, `english_terms_on_one_span_keep_term_order_without_a_verbatim_preference`. Gỡ chặn `lang == Zh` đỏ ca thứ hai.
     (e) TM (mục 5): `glossary_and_tm_catch_exactly_the_same_variants_in_both_directions`, `a_sentence_differing_only_by_han_form_is_a_99_percent_fuzzy_match_and_not_a_prefill`, `concordance_finds_a_source_written_in_the_other_han_form`, `term_suggestions_count_pairs_whose_source_differs_only_by_han_form`. Gỡ gấp ở `units`, `concordance_key`, `target_suggestions_for_term` đỏ đúng ca của đường đó.
     (f) Glossary và nhập (mục 5): `two_different_words_sharing_a_fold_class_can_both_be_added`, `a_candidate_in_another_han_form_of_a_global_term_is_counted_as_skipped`, `a_glossary_term_in_the_other_han_form_is_excluded_but_a_verbatim_pending_one_is_too`. So Glossary nguyên văn, hoặc gấp hàng chờ, hoặc bỏ hàng chờ ở ước lượng đều đỏ ca cuối.
     (g) Diện gọi hàm gấp (mục 5): `only_the_listed_comparison_paths_call_the_fold_functions`. Ca này chặn nơi gọi mới, không chứng minh bất biến bên trong ba tệp được phép; gọi `fold_zh` từ một tệp ngoài danh sách thì đỏ.
- **Giới hạn chấp nhận:** khớp thừa theo lớp (mục một chữ `后` khớp `後`). Thấy được trên lưới, khác thiếu thuật ngữ không ai biết.
  `apply_override` vẫn khoá theo `source_term` nguyên văn, nên mục Global nguyên văn thắng mục Work ở dạng chữ kia; giữa hai mục chỉ khớp sau gấp thì tầng Work thắng. Ghi đè Tác phẩm vì thế chỉ hiệu lực trên một dạng chữ; Ice chốt 2026-11-01 để giữ `发`/`髮` là hai từ.
  Từ điển jieba gần như không có dạng phồn (trong 28.868 cặp hai chữ của cc-cedict có dạng giản nằm trong từ điển jieba, 28.803 cặp thiếu dạng phồn), nên văn bản phồn tách ra gần như từng chữ và chặn cắt ngang từ không còn tác dụng ở đó: `国` khớp trong `國家` nhưng không khớp trong `国家`. Đo trên Tác phẩm phồn thể thật của Ice, 200 câu, 9.031 ký tự, bản `test`, so với bản chuyển giản gần đúng bằng cặp một chữ của `cc-cedict`, số đọc theo thứ tự phồn rồi giản: token một chữ 4.814/5.935 và 1.386/3.999; mục `国` 259 và 1 lượt; `法` 66 và 2; `国家` 18 và 17; `美国` 111 và 84. Mục một chữ khớp thừa nặng; hai mục hai chữ chênh +6% và +32%. Ice chốt giữ 2026-11-01.
  Cặp có một vế ngoài BMP (3.701 trên 7.362 cặp một chữ phân biệt) không vào bảng vì sẽ phá mục 2, nên hai dạng đó vẫn 0 lượt khớp.
  Lọc ứng viên so với Glossary hai tầng, không so với hàng chờ `glossary_candidate`, nên hai dạng chữ của cùng một từ vẫn có thể cùng nằm trong hàng chờ.
- **Phương án bị loại:** gấp một chiều phồn sang giản (23 khoá phồn có nhiều dạng giản, `託` về `讬` và không gặp `托`); chỉ dùng Unihan (thiếu `週 祕 佈 遊 臥 佔 僱 兇`, và `託` chỉ nối `讬` nên không gặp `托`); gấp `ngrams` (`source_term` ứng viên mang dạng đã gấp, `傢` thay `家`); điền sẵn FR58 sau gấp (FR58 chỉ cho câu y hệt, `diff_spans` vẫn tô `紀`/`纪` là chỗ khác); khoá `source_term` theo dạng gấp (`发` và `髮` không còn là hai mục, phải migration); quick-add chặn lưu (cùng lý do). Ice chốt 2026-11-01.

  → bằng chứng: `plan-gap-phon-gian-matcher.md` · đo A/B bản `test` chưa tối ưu trên máy Ice, tải 15–19, Tác phẩm thật 9.031 ký tự, 200 câu, 500 thuật ngữ, hai lượt mỗi bản: cả Chương 79,6/99,4 ms trước và 91,9/91,6 ms sau; từng câu một trọn 200 câu 137/252 ms trước và 550/411 ms sau, tức ~2–2,8 ms mỗi câu (trước ~0,7–1,3 ms), dưới trần 50 ms của NFR2 ở bản chưa tối ưu; đo trên `ZH_FOLD` bản băm, chưa đo lại sau khi đổi sang bảng chỉ số · `plan-gap-phon-gian-tm-va-quick-add.md`: bản `test`, 20.000 hàng tổng hợp, `fuzzy_pairs_in_candidates` ~368–404 ms mỗi truy vấn khi tắt gấp, ~395–400 ms khi bật, khoảng +6%; `target_suggestions_for_term` 2,2–7,1 ms ở tầng Global, không có lượt trúng · `reviews/review-ad-63-winston-2026-11-01.md`.

### AD-64 — Dịch nhanh chạy bằng cấu hình riêng, được tự chạy cho chữ đang hiện, kết quả giữ trong `quick-translation.db` tới khi dọn

- **Binds:** C1, C4, C6, C9. Các chỗ trong mã:
  - `core/aiconfig/keychain.rs` (`entry`, `read`, `set`, `delete`, `configured` nhận ô khoá), `core/aiconfig/mod.rs` (trường cấu hình nhanh).
  - `core/quick_translation/` (mới): `quick_key`, đọc, ghi, đếm, dọn. Không phụ thuộc `core::ai` (AD-13).
  - `core/store/` (`StoreKind::QuickTranslation`, đường `VACUUM` của `Writer`).
  - `core/ai/rag.rs` (`assemble_context_reference_prompt`, hàm lắp prompt của lô khối), `core/ai/batch.rs` (`guard_text`, `BlockStream`, `reconcile`).
  - `commands/aitranslate.rs` (`resolve_quick_call_config`, `prepare_context_reference_call`, `QuickTranslateGeneration` thay `ContextReferenceGeneration`), `commands/glossary.rs` (`glossary_context_translation`), `lib.rs`.
  - Frontend: `src/glossaryQueueState.ts`, `src/GlossaryQueueOverlay.vue`, `src/ImportPreviewOverlay.vue`, `src/importPreviewState.ts`, `src/SettingsDataSection.vue`, mục cấu hình AI ở Cài đặt.
- **Prevents:**
  1. Duyệt 91 ứng viên hoặc một trang web nhiều khối bằng model dịch chính: tiền của người dùng chảy theo từng cú chuyển hàng mà không có một cú bấm nào (AD-22, FR75).
  2. Hai bề mặt tự chạy với hai điều kiện khác nhau, hoặc cổng chỉ nằm ở webview, nên tắt tuỳ chọn rồi mà lời gọi vẫn đi.
  3. Bộ đệm nằm trong `project.db` thì tầng khối nhập URL không có chỗ lưu, vì lúc đó chưa có Tác phẩm. Nằm trong `global.db` thì dữ liệu bỏ được đi chung cấu hình và Glossary (AD-8, AD-30).
  4. Câu dịch tham khảo lọt vào văn bản, TM hoặc Glossary mà không qua xác nhận (AD-47).
  5. Hai bề mặt băm cùng một câu theo hai cách, nên một câu thành hai hàng và trả tiền hai lần.
  6. Khoá API chính bị gửi tới endpoint của cấu hình nhanh khai dở.
  7. Bản dịch cắt ngang được lưu thành bản dịch của câu đó, hoặc lượt đã trả tiền bị bỏ trắng khi người dùng cuộn tiếp.
  8. Người dùng bấm Dọn mà ổ đĩa không lấy lại được chỗ, hoặc lượt muộn ghi lại hàng ngay sau khi dọn.
- **Rule:**
  1. **Phạm vi nới AD-15.** Điểm ra mạng vẫn là adapter `TranslationProvider`, không có điểm thứ tư. Dịch nhanh là đường duy nhất được gọi mạng mà không cần một cú bấm riêng, khi đủ hai điều kiện: `app_config` `quick_translate_auto` bật (mặc định tắt) và cấu hình nhanh đã khai endpoint cùng model của chính nó. Tự chạy chỉ dịch chữ đang hiện: hàng đang mở ở Bảng chờ Glossary và các khối đang thấy ở tầng Giữ/Loại khối. Không chạy nền, không dịch trước, không chạy khi lớp phủ đã đóng, không bắt đầu khi lô dịch thật đang chạy. Lệnh nhận `trigger` là `auto` hoặc `manual`; với `auto`, Rust tự đọc lại hai điều kiện ngay lúc gọi và trả `auto_off`, không gọi mạng. Cổng ở webview chỉ để đỡ một lượt IPC.
  2. **Cấu hình.** Cấu hình nhanh gồm `provider`, `endpoint`, `model`, chỉ ở tầng Global và do `resolve_quick_call_config` đọc qua `ScopeResolver::global_only()`, không cần `OpenWork`. Khoá ở account keychain `ai_quick_provider_api_key`. Thiếu cả endpoint lẫn model thì cú bấm tay dùng trọn cấu hình chính ở tầng Global: nhà cung cấp, endpoint, model và khoá đi cùng nhau, không theo tầng Work. Khai một nửa là `not_configured`, không mượn phần còn lại. Tự chạy không bao giờ dùng cấu hình chính.
  3. **Kho.** `quick-translation.db` ở `$APPDATA` là file riêng theo tiền lệ AD-8, xoá luôn an toàn, mất nó chỉ tốn tiền dịch lại. Có đúng một hàm mở kho, dùng lại `delete_if_schema_version_differs`, và thêm nhánh xoá rồi dựng lại khi tệp hỏng. Mở thất bại thì ghi log, app chạy tiếp và dịch nhanh báo lỗi. Một kết nối ghi (AD-11).
  4. **Khoá và bảng.** `quick_key(text)` chuẩn hoá NFC rồi cắt khoảng trắng hai đầu, là nơi duy nhất sinh khoá. Bảng `quick_translation`: `id` (rowid), `source_hash` BLOB `UNIQUE` là sha256 của `quick_key`, `source_text`, `translated_text`, `model`, `created_at`. Một chuỗi nguồn một hàng, chung mọi Tác phẩm. `model` và phiên bản prompt không nằm trong khoá, nên đổi model không dịch lại. `context_example` đã cắt ở 200 ký tự là một chuỗi nguồn như mọi chuỗi khác: bản dịch của nó đúng cho chính chuỗi cắt đó và không được dùng cho câu đầy đủ.
  5. **Chỉ lưu kết quả trọn vẹn.** Một lượt một câu chỉ lưu khi `state` là `done` và `maybe_truncated` là `false`. Lô khối lưu từng khối đóng đúng ngay khi đọc được, kể cả khi lượt sau đó bị huỷ, vì tiền đã trả. Ghi thường là `INSERT OR IGNORE`, chỉ `Dịch lại` mới `REPLACE`. Câu ghi nằm trong job của `Writer` và kiểm lại `generation` ở đó, nên lượt đã bị huỷ hoặc đã bị Dọn không ghi được. Không đường nào của dịch nhanh ghi `target_text`, TM hay Glossary.
  6. **Thứ tự đọc.** Bảng chờ Glossary: bản dịch có sẵn trong Tác phẩm, rồi bộ đệm, rồi mới gọi mạng. Tầng khối: bộ đệm, rồi gọi mạng. Trúng bộ đệm thì không có lời gọi mạng nào. Câu dịch hiển thị như chữ thuần (AD-16), kèm nhãn nguồn và model thật đã dịch.
  7. **Lô khối.** Tuỳ chọn tắt thì tầng khối có nút dịch các khối đang thấy. Một lượt gom các khối đang thấy mà bộ đệm chưa có, tối đa `QUICK_BATCH_MAX_BLOCKS` khối và `QUICK_BATCH_MAX_CHARS` ký tự. Dùng lại `guard_text`, `BlockStream`, `reconcile` và dấu khối của AD-60, không dùng `run_translate_operation` hay `plan_calls` vì chúng gắn `segment_id`. Chữ trang web luôn qua `guard_text`. Prompt cố định do hàm thuần lắp (AD-14). Khối đang nằm trong một lượt chạy không được gửi lại.
  8. **Một lượt chạy.** Cả app có một lượt dịch nhanh tại một thời điểm, không đụng `AiTranslateGeneration`. Webview cấp `run_id`, và lệnh huỷ phải đúng `run_id` mới có tác dụng, nên đóng một bề mặt không huỷ lượt của bề mặt kia và lệnh huỷ muộn không giết lượt mới. Lượt mới cùng bề mặt thay lượt cũ; khác bề mặt thì trả `busy`, không gọi mạng. Rời hàng, rời màn, đóng lớp phủ hoặc tắt tuỳ chọn thì huỷ. Cuộn không huỷ lô đang chạy; khối mới chờ lô đó xong. Tự chạy chờ con trỏ hoặc cuộn dừng rồi mới gọi; đổi tuỳ chọn thì xoá bộ đếm giờ đang chờ.
  9. **Lỗi không tự gửi lại.** Hàng hoặc khối vừa lỗi hay thiếu kết quả được đánh dấu trong phiên; tự chạy bỏ qua nó, chỉ cú bấm mới thử lại (AD-22, FR75).
  10. **Dọn.** Cài đặt → Dữ liệu hiện số câu, dung lượng và số câu theo model. `Dọn tất cả` và `Dọn câu đã dịch hơn N ngày` (tính theo `created_at`) đều huỷ lượt đang chạy, xoá hàng, rồi `VACUUM` và `wal_checkpoint(TRUNCATE)`. Không xoá tệp vì Windows không xoá được tệp đang có kết nối ghi. `Writer` bọc mọi job trong transaction nên cần thêm một đường không transaction; `VACUUM` lỗi thì báo lỗi, hàng đã xoá vẫn xoá. Không tự dọn, không trần dung lượng.
  11. **FR71 và FR76.** Prompt cố định, phần thay đổi duy nhất là chữ đang hiện trên màn hình, nên FR71 không áp dụng: dịch nhanh không ghi `AiCallRecords`, không đổi `LastAssembledPromptState`. FR76 vẫn áp dụng: mỗi bề mặt hiện số token và chi phí ước tính của lượt vừa chạy bằng `aiUsageLine`, không lưu xuống đĩa.
  12. **Test canh.** Mỗi đối chứng đỏ là một phép gỡ thật.
     (a) Mục 1: gọi lệnh thật với `trigger: auto` khi tuỳ chọn tắt và khi cấu hình nhanh trống đều trả `auto_off`, 0 lời gọi mạng, ở cả hai bề mặt; tắt tuỳ chọn trong lúc chờ không có lời gọi nào.
     (b) Mục 2: cấu hình khai một nửa không đọc khoá chính; bấm tay khi đang mở Tác phẩm có tầng Work vẫn đọc tầng Global.
     (c) Mục 4: một câu đi qua hai bề mặt ra đúng một hàng.
     (d) Mục 5: huỷ, lỗi, `maybe_truncated` không để lại hàng; lô huỷ giữa chừng giữ các khối đã đóng; ảnh chụp `segment`, `tm_unit`, `glossary_entry` không đổi qua lệnh thật.
     (e) Mục 6: trúng bộ đệm thì 0 lời gọi tới `TranslationProvider`.
     (f) Mục 8: huỷ sai `run_id` không dừng lượt đang chạy; huỷ dịch nhanh không đổi `AiTranslateGeneration`; bề mặt thứ hai nhận `busy`.
     (g) Mục 10: dung lượng tệp giảm sau khi dọn; lượt đang chạy không ghi hàng sau khi dọn.
     (h) Mục 3 và AD-13: một ca ranh giới kiểu `tests/library_index_boundary.rs` đòi đúng một chỗ mở kho, `ai_boundary` đòi `core/quick_translation` không phụ thuộc `core::ai`.
  13. **Đổi gì, không đổi gì.** AD-8, AD-11, AD-15, AD-30 và dòng `Ra mạng` của bảng Consistency nhận dòng 🔵 trỏ về đây. `prepare_context_reference_call` chuyển sang `resolve_quick_call_config`, nên `Dịch thử` không còn đọc tầng Work và không còn cần `OpenWork`. Hai lời hứa của `plan-cau-dich-tham-khao-bang-cho-glossary.md` về giữ trong bộ nhớ và không tự gọi khi chuyển hàng hết hiệu lực khi AD này được thi hành. Thêm một phụ thuộc trực tiếp `sha2`, đã có sẵn trong `Cargo.lock`. Rust mở tệp trực tiếp nên không đổi capability. PRD §Kết nối mạng và FR mới thuộc lượt correct-course của John.
- **Chưa chốt:** `QUICK_BATCH_MAX_BLOCKS`, `QUICK_BATCH_MAX_CHARS`, thời gian chờ của tự chạy và giá trị N chưa có số đo; story đo trước khi chốt. Không có trần số lượt mỗi phiên, vì tự chạy chỉ theo chữ người dùng đang xem.

### AD-65 — Mọi lượt dịch AI mang 3 câu đứng ngay trước dưới dạng khối ngữ cảnh; đường dịch một câu chuyển sang ngữ pháp khối của AD-60

- **Binds:** C6. Các chỗ trong mã:
  - `core/ai/batch.rs`: `plan_calls` thêm câu kề vào đầu mỗi lượt; hằng số mới `CONTEXT_BEFORE = 3`. `CONTEXT_GAP_MAX` giữ nguyên.
  - `core/ai/rag.rs`: `assemble_call_prompt` dựng khối ngữ cảnh cho câu kề chưa dịch.
  - `commands/aitranslate.rs`: `prepare_translate_call`, `prepare_resend_call`, `ai_translate_segment` lắp và đọc theo khối.
  - Không đổi: `core/promptset/vars.rs`, `PromptVariable::ALL`.
- **Prevents:**
  1. **Dịch một câu mà không có câu kề.** Đại từ, xưng hô và tên trôi giữa các câu. Theo báo cáo LLM (R2, nguồn [1]), 3 cặp nguồn–đích đứng trước đã đem lại phần lớn lợi ích. Chiều hướng này chưa đo trên zh→vi và en→vi.
  2. **Câu thử lại có ít ngữ cảnh hơn lần dịch đầu.** AD-60 mục 9 đưa thử lại sang chế độ vùng chọn, và chế độ đó không mang ngữ cảnh.
  3. **Mô hình chép câu kề vào kết quả.** Đường dịch một câu đọc chữ thường, nên chữ của câu kề mà mô hình chép lại sẽ lọt thẳng vào panel AI mà không có gì lọc ra.
  4. **Hai cơ chế ngữ cảnh lệch nhau** (AD-60 Prevents 6).
  5. **Câu `is_omitted` bị gửi đi làm ngữ cảnh** (Ice 2026-10-27).
- **Rule:**

  1. **Câu kề ở đầu mỗi lượt.**
     - Sau khi chia lượt theo AD-60 mục 1, `plan_calls` thêm vào đầu mỗi lượt tối đa `CONTEXT_BEFORE` câu đứng ngay trước khối đầu tiên của lượt. Không có câu kề nào đứng sau khối cuối.
     - Câu kề lấy theo thứ tự `ord` của các câu không `is_omitted`, trong cùng Chương. Câu kề không bao giờ lấy từ Chương khác.
     - Áp dụng cho mọi chế độ: một câu, vùng chọn, thử lại, và cả Chương.
     - Gần đầu Chương thì có ít câu kề hơn. Không lấy câu nào thay cho phần thiếu.
  2. **Nội dung khối ngữ cảnh.**
     - Câu kề đã có bản dịch thì khối mang nguồn và `target_text` như hôm nay.
     - Câu kề chưa có bản dịch thì khối chỉ mang nguồn, không có mũi tên và không có dòng đích rỗng.
     - Chữ của câu kề đọc từ ảnh chụp của kế hoạch, và đi qua `guard_text`.
     - Câu kề không được quét Glossary hay TM, không tính vào trần `TRANSLATE_CALL_MAX_SEGMENTS`, và không phát sự kiện nào (giữ AD-60 mục 2).
  3. **Chế độ cả Chương.**
     - Phần cắt lượt theo khe của AD-60 mục 2 giữ nguyên: khe tối đa `CONTEXT_GAP_MAX` câu đã dịch đi trọn trong lượt; khe dài hơn thì cắt, và lượt mới mang 3 câu cuối khe làm câu kề.
     - Lượt đầu tiên của Chương, và lượt bị cắt vì chạm trần, nay cũng mang câu kề.
     - Khi lượt bị cắt vì chạm trần, câu kề của lượt mới là những câu lượt trước vừa gửi đi dịch. Ảnh chụp lấy ở đầu thao tác nên chúng chưa có bản dịch, và khối chỉ mang nguồn.
  4. **Vùng chọn gồm nhiều đoạn rời.**
     - Mỗi đoạn vẫn đi lượt riêng, và không lượt nào chứa khối `SEGMENT` của hai đoạn khác nhau.
     - Câu kề lấy theo thứ tự trong văn bản, nên có thể là một câu thuộc đoạn chọn đứng trước. Câu đó chỉ là ngữ cảnh của lượt này. Đây là cách đọc mới của câu "không có khối ngữ cảnh nào bắc qua chỗ rời" ở AD-60 mục 1.
  5. **Đường dịch một câu.**
     - `ai_translate_segment` lập kế hoạch như một vùng chọn có đúng một câu. Prompt lắp bằng `assemble_call_prompt`, và system message mang phần dặn định dạng khối (AD-60 mục 3).
     - Kết quả đọc bằng `BlockStream`. Channel chỉ chuyển chữ của khối `SEGMENT 1`, nên webview không bao giờ thấy dấu khối hay chữ ngữ cảnh mà mô hình chép lại.
     - Lệnh, trạng thái của panel AI, `LastAssembledPromptState` và hình dạng `AiTranslateOutcomeWire` giữ nguyên.
     - Khối 1 đã đóng: kết quả là chữ của khối. `maybe_truncated` bật khi `finish_reason` vắng mặt hoặc khác `"stop"`, giữ đúng quyết định của Ice ngày 2026-10-27.
     - Khối 1 chưa đóng khi luồng kết thúc: kết quả là chữ đã nhận của khối 1, với `maybe_truncated` bật. Đây là chỗ đường một câu khác dịch lô: người dùng vẫn tự quyết có đưa sang Editor hay không (FR72).
     - Không có khối 1, hoặc khối 1 xuất hiện hai lần, hoặc chữ rỗng: kết quả là *thiếu kết quả AI*. Không bao giờ lấy chữ nằm ngoài khối thay vào.
     - ⚠️ Mô hình cục bộ kém tuân định dạng có thể ra *thiếu kết quả AI* ở câu mà hôm nay vẫn dịch được. Đây là cái giá có chủ ý để đổi lấy Prevents 3. Đường một câu không có đường lùi về chữ thường.
     - Gửi lại (FR145) gửi đúng prompt đã ghi, kể cả câu kề, và đọc kết quả theo mục này.
     🔵 2026-11-29: mục này chỉ còn đúng cho phần lắp prompt và việc chữ chỉ lấy từ khối. Đường một câu nay xin ba khối, đọc ba bản, system message mang chỉ dẫn ba bản thay cho phần dặn định dạng khối, Channel mang số bản, và `AiTranslateOutcomeWire` đổi hình dạng (AD-70 mục 1–5). Hai dòng đọc khối 1 và cờ `maybe_truncated` cấp kết quả ở trên nhường chỗ cho AD-70 mục 3–4.
  6. **Không có biến prompt nào cho câu kề.**
     - Câu kề luôn được gửi, mở rộng tại marker `source_segment` cùng chuỗi khối.
     - `{{chapter_context}}` vẫn là marker lạ, giữ nguyên chữ, như `core/promptset/vars.rs` quy định.
     - Bộ prompt không bật hay tắt được câu kề.
  7. **FR71.** Prompt ghi lại chứa nguyên các khối ngữ cảnh. Màn xem prompt đánh dấu câu nào là câu kề, theo AD-60 mục 13.
  8. **Test canh.** Mỗi ca đỏ có đối chứng bằng phép GỠ thật, ghi trong ngoặc:
     - (a) Dịch một câu ở giữa Chương ⇒ prompt có đúng 3 khối `CONTEXT` đứng trước khối `SEGMENT 1`, theo thứ tự `ord`, và không có khối `CONTEXT` nào đứng sau. Một câu `is_omitted` liền trước bị bỏ qua và câu trước nữa lấp chỗ. (Gỡ bước thêm câu kề.)
     - (b) Dịch một câu, mô hình chép lại một khối `CONTEXT` trước khối `SEGMENT 1` ⇒ kết quả và mọi chữ đi qua Channel chỉ có chữ của khối 1. (Gỡ `BlockStream`, đọc chữ thường như cũ.)
     - (c) Dịch một câu, luồng dừng giữa khối 1 mà không có `finish_reason` ⇒ hiện chữ đã nhận, `maybe_truncated` bật. Luồng không có khối 1 ⇒ *thiếu kết quả AI*.
     - (d) Câu đầu Chương ⇒ 0 khối ngữ cảnh. Câu thứ hai của Chương ⇒ đúng 1 khối.
     - (e) Câu kề chưa dịch ⇒ khối chỉ có nguồn, không có `→`. (Gỡ nhánh chưa dịch.)
     - (f) Vùng chọn gồm hai đoạn rời ⇒ hai lượt, mỗi lượt có câu kề riêng, và không lượt nào có khối `SEGMENT` của cả hai đoạn. Ca này thay AD-60 test (i).
     - (g) Thử lại một câu `missing` ⇒ prompt có câu kề như lần dịch đầu.
     - (h) Cả Chương: lượt đầu mang tối đa 3 câu kề; lượt cắt vì trần mang 3 câu kề chỉ có nguồn. AD-60 test (k) giữ nguyên.
     - (i) Câu kề có trong prompt, nhưng không có sự kiện nào mang `segment_id` của nó, và nó không được quét Glossary hay TM. Ca này mở rộng AD-60 test (m).
     - (j) Một dòng của câu kề trùng dấu khối ⇒ được chèn U+200B.
     - (k) Gửi lại (FR145) ở đường một câu ⇒ gửi đúng prompt có câu kề.
     - (l) Test `chapter_context_is_excluded_from_the_ratified_vocabulary_and_reads_as_unknown` giữ nguyên và vẫn xanh.
     🔵 2026-11-29: ca (b), (c) và (k) viết lại theo AD-70 mục 8: chữ qua Channel và `Done.variants` chỉ có chữ của các khối 1..=3, và gửi lại đọc ba bản.
  9. **Đổi gì, không đổi gì.**
     - Đổi: AD-60 mục 1, mục 2, mục 12 và test (i), cùng AD-14 và dòng `Gọi AI` của bảng Consistency, mỗi chỗ nhận một dòng 🔵 trỏ về đây.
     - Không đổi: system prompt mặc định; bộ ba biến prompt; Proofreader; dịch nhanh (AD-64); AD-22 (không tự thử lại); AD-47 (đường đưa sang Editor); phần cắt lượt theo khe của AD-60 mục 2.
     - PRD: FR70 hiện chỉ kể Glossary và TM là phần chèn động. Thêm câu kề vào FR70 thuộc lượt correct-course của John.
- **Phương án bị loại:**
  - **Biến `{{chapter_context}}` làm công tắc bật/tắt câu kề theo từng bộ prompt:** Ice bỏ ngày 2026-11-03. Khi trình bày, phương án này đi kèm hai cái giá. Một là thân prompt không có biến thì câu kề tắt mà không ai hay. Hai là bộ prompt đã lưu sẽ mất cả khối ngữ cảnh ở khe mà AD-60 đang gửi.
  - **Đưa câu kề vào đường một câu dưới dạng chữ thường:** Prevents 3.
  - **2 câu trước và 2 câu sau, như mockup `prompt-library.html` vẽ:** Ice chọn lúc đầu rồi đổi sang 3 câu trước ngày 2026-11-03. Số 3 khớp với R2 và với `CONTEXT_GAP_MAX`, nên phần cắt lượt theo khe của AD-60 không phải đổi.
  - **Giữ nguyên, ai cần ngữ cảnh thì dịch cả Chương:** không đóng được Prevents 1 và 2.
  - **Không thêm câu kề ở chế độ cả Chương:** Ice giữ câu kề ngày 2026-11-03. Trong một lượt, các câu đã nhìn thấy nhau, nên câu kề chỉ có tác dụng ở chỗ cắt lượt. Chỗ cắt ở trần 100 câu thường rơi giữa một cảnh. Chương 667 câu có 6 chỗ cắt, tức thêm khoảng 18 câu, khoảng 2–3% token vào (mô hình tính).
  - **Câu kề vượt ranh Chương:** không chọn ngày 2026-11-03. Nó chỉ giúp vài câu đầu Chương. Sự nhất quán giữa các Chương đi qua Glossary (AD-66).

  → bằng chứng:
  - Chi phí là số mô hình tính, chưa đo. Ở đường một câu, mô hình của R2 (3 cặp trước) cho khoảng +200 token vào mỗi lượt, tức khoảng +64%. Với dịch lô, phần thêm không đáng kể so với một lượt 100 câu. Ice quyết định không đo trước ngày 2026-11-03.
  - Hồ sơ: `research-llm-translation-cost-and-quality/research-llm-translation-cost-and-quality.md` §R2.
  - Mã đọc ở `d5bd6af4`: `src-tauri/src/core/ai/batch.rs` (`plan_calls`), `src-tauri/src/core/ai/rag.rs` (`assemble_call_prompt`).

### AD-66 — Mục Glossary được chèn vào prompt mang theo ghi chú của nó

- **Binds:** C4, C6. Các chỗ trong mã:
  - `core/glossary/`: truy vấn duy nhất trả mục đủ điều kiện chèn (AD-36) trả thêm `note`.
  - `core/ai/rag.rs`: `InjectedGlossaryTerm` thêm trường `note`; `render_glossary_pairs` in ghi chú. Đây là chỗ in duy nhất, dùng chung cho đường một câu và đường lô.
  - Frontend: ô ghi chú của mục Glossary.
- **Prevents:**
  1. **Chương sau "lạc" so với Chương trước.** Xưng hô, giới tính và cách gọi của nhân vật trôi giữa các Chương. Glossary chỉ gửi `nguồn → bản dịch`, nên mô hình biết tên nhưng không biết nhân vật xưng "ta" hay gọi người kia là "sư muội". Theo báo cáo LLM (D1, DelTA), độ nhất quán tên đến từ bảng tên tường minh, không đến từ ngữ cảnh gần.
  2. **Ghi chú riêng bị gửi đi mà người dùng không biết.** Trước AD này, trường `note` chỉ người dùng đọc.
  3. **Hai đường lắp prompt in Glossary theo hai cách** (AD-60 Prevents 6).
- **Rule:**
  1. **Mục nào mang ghi chú.** Mọi mục đã được chọn để chèn theo luật hiện có (đã chốt theo AD-36, có mặt trong câu, đã phân giải hai tầng theo AD-18), có `note` khác rỗng sau khi cắt khoảng trắng, thuộc mọi loại.
     - Mục *chờ chốt* và ứng viên không bao giờ được gửi, nên ghi chú của chúng cũng không.
     - Ghi chú đi cùng mục thắng ở phân giải hai tầng. Ghi chú không bao giờ được ghép từ hai tầng; mục tầng Tác phẩm có ghi chú rỗng thì không gửi ghi chú nào, kể cả khi mục tầng Global có.
  2. **Cách in.** Mỗi mục một dòng: `nguồn → bản dịch — ghi chú`. Mục không có ghi chú giữ nguyên dạng `nguồn → bản dịch`. Xuống dòng và khoảng trắng liên tiếp trong ghi chú được gộp thành một dấu cách. Ghi chú được gửi trọn, không có trần độ dài (Ice 2026-11-03); người dùng thấy chi phí qua FR76.
  3. **Đường lô.** Glossary của lượt vẫn bỏ trùng theo thuật ngữ nguồn (AD-60 mục 3). Mục giữ lại mang ghi chú của chính nó, nên mỗi ghi chú xuất hiện tối đa một lần mỗi lượt.
  4. **Người dùng phải biết ghi chú được gửi đi.** Ô ghi chú của mục Glossary nói rõ rằng ghi chú được gửi cho AI kèm thuật ngữ, qua một khoá i18n. Câu chữ cụ thể thuộc story.
  5. **FR71.** Ghi chú có mặt trong prompt đã ghi và trên màn xem prompt, như mọi phần chèn khác.
  6. **Không đổi:** thân prompt mặc định, bộ ba biến prompt, Proofreader (không chèn Glossary), dịch nhanh (AD-64, prompt cố định), cách quét và chọn mục của AD-36.

     🔵 2026-11-04: Proofreader nhận chỉ dẫn tuỳ chỉnh từ thư viện prompt, loại `proofread` (AD-68). Proofreader vẫn không chèn Glossary.
  7. **Test canh.** Mỗi ca đỏ có đối chứng bằng phép GỠ thật, ghi trong ngoặc:
     - (a) Mục đã chốt có ghi chú, thuật ngữ có trong câu ⇒ prompt có dòng `nguồn → bản dịch — ghi chú`, ở cả đường một câu lẫn đường lô. (Gỡ phần in ghi chú.)
     - (b) Mục *chờ chốt* có ghi chú ⇒ ghi chú không có trong prompt nào.
     - (c) Tầng Tác phẩm có ghi chú rỗng, tầng Global có ghi chú ⇒ không có ghi chú nào trong prompt.
     - (d) Ghi chú nhiều dòng ⇒ in trên đúng một dòng.
     - (e) Lượt lô có hai câu cùng chứa một thuật ngữ ⇒ ghi chú xuất hiện đúng một lần.
     - (f) Thân prompt không có marker `glossary_terms` ⇒ không có ghi chú nào trong prompt, sổ chèn ghi "không hỏi".
  8. **Đổi gì.** AD-36 nhận một dòng 🔵 trỏ về đây. PRD: FR70(a) đổi "kèm bản dịch đã chốt" thành "kèm bản dịch đã chốt và ghi chú", thuộc lượt correct-course của John.
- **Phương án bị loại:**
  - **Trần độ dài ghi chú (ví dụ 200 ký tự), ô ghi chú báo rằng AI chỉ nhận phần đầu:** Ice chọn không có trần ngày 2026-11-03. ⚠️ Cái giá: một ghi chú dài trên nhân vật chính, tên có ở gần như mọi câu, tốn token ở mỗi lượt dịch một câu.
  - **Thêm trường riêng "ghi chú cho AI":** Ice chọn dùng `note` hiện có ngày 2026-11-03. Cái giá là ghi chú nháp cũng được gửi đi; Rule mục 4 làm cho việc đó hiện ra với người dùng.
  - **Tóm tắt Chương do AI viết, gửi kèm khi dịch Chương sau:** không chọn ngày 2026-11-03. Mỗi Chương thêm một lượt gọi trả tiền, và một bản tóm tắt sai sẽ lan sang các Chương sau. Để lại cho tới khi ghi chú Glossary chưa đủ.
  - **Câu kề vượt ranh Chương:** xem AD-65.

  → bằng chứng:
  - Hồ sơ: `research-llm-translation-cost-and-quality/research-llm-translation-cost-and-quality.md` §D1 (DelTA: bảng tên riêng góp +3,95 LTCR-1; chỉ có ngữ cảnh gần thì LTCR-1 giảm từ 80,27 xuống 77,89).
  - Mã đọc ở `d5bd6af4`: `src-tauri/src/core/ai/rag.rs` (`render_glossary_pairs`, `InjectedGlossaryTerm`), `src-tauri/src/core/glossary/entry.rs` (`GlossaryEntry::note`).

### AD-67 — Quy ước chữ Việt là một thực thể riêng ngoài `core::ai`, quét văn bản đã lưu; nhận thay giữ xuất xứ, câu đã ký giữ chữ ký và ghi thêm phiên bản cùng cặp TM

- **Binds:** C4, C2, C5, C9 — Epic 16 (FR159). Các chỗ trong mã:
  - `core/convention/` (mới): luật, khoá luật, bộ khớp, kiểu hoa, chữ ký ghi nhớ. Hàm thuần, không phụ thuộc `core::ai`.
  - `commands/convention.rs` (mới): quét, quản lý luật hai tầng, ghi nhớ "không phải lỗi", xuất nhập.
  - `commands/segment/`: hai lệnh ghi (nhận một chỗ, thay cả Chương) và hàm ghi `write_convention_target`.
  - Thực thể `CONVENTION_RULE` trong `global.db` và `project.db`, thực thể `CONVENTION_IGNORE` trong `project.db`.
  - Frontend: lớp dấu riêng trong ô bản dịch và trên gợi ý ở panel AI Translation, dải nhận, màn xác nhận thay cả Chương.
- **Prevents:**
  1. **Nhãn xuất xứ bị thổi phồng hàng loạt.** Thay một chữ trong câu AI mà ghi *tôi dịch* thì "thay cả Chương" biến hàng trăm câu AI thành văn phong của người dùng, và FR118 ưu tiên chèn chúng vào prompt.
  2. **Thay cả Chương làm tụt tiến độ.** Đi qua khuôn AD-53 mục 2 thì mọi câu đã ký về nháp; một Chương đã xong quay lại "đang dịch" vì một quy ước chính tả.
  3. **Sửa mà vẫn đã ký thì TM không bao giờ có cặp mới** (AD-31 Prevents 2).
  4. **Quy ước sống nhờ AI.** Đặt bộ khớp hay ghi nhớ trong `core::ai` thì người không cấu hình AI mất tính năng (FR77, AD-13).
  5. **Lượt quét mới trên đường gõ.** Đường gõ ở Chương 9.850 câu đã tốn 43–75 ms p95 mỗi phím; thêm một vòng IPC mỗi phím là đẩy nó qua trần.
  6. **"0 chỗ khớp" che chỗ bị lọc.** Một chỗ bị ẩn vì ghi nhớ hay vì Glossary phải được đếm, không biến mất im lặng (bài học AD-53 Prevents 5).
  7. **Ghi hỏng chữ khi thay hàng loạt.** Ranh giới âm tiết không phải ranh giới từ: luật *đảm bảo* khớp vào *bảo đảm bảo vệ*.
- **Rule:**
  1. **Thực thể riêng, không là loại phát hiện của AD-53.** Tập loại của AD-53 mục 1, bảng `proof_ignore`, `proof_decision` và tỉ lệ FR150 không đổi. `core/convention/` không import `core::ai`; `core::ai` không import `core/convention/`. Một test biên mới canh cả hai chiều.
  2. **Luật và hai tầng.** Một luật = cụm cần tránh + cụm thay thế có thể rỗng + cờ bật. Khoá luật = cụm cần tránh sau NFC và chữ thường Unicode, không gộp *i/y*. Cùng một hằng DDL cho `global.db` và `project.db`, `UNIQUE` trên khoá trong mỗi tầng.
     - AD-18 thêm loại `convention_rule`, ngữ nghĩa **ghi đè theo khoá**: hàng tầng Tác phẩm cùng khoá thắng; hàng tầng Tác phẩm có cờ tắt là cách tắt một luật Global cho riêng Tác phẩm đó (R2). Không cơ chế thứ hai cho việc tắt.
     - Luật là nội dung người dùng ở lớp (iii) của AD-49 mục 3.
  3. **Bộ khớp.** Một hàm thuần trong `core/convention/`, dựng một lần từ danh sách luật đã phân giải hai tầng và giữ theo Tác phẩm đang mở; dựng lại khi danh sách đổi.
     - So trên NFC và chữ thường của cả văn bản lẫn luật; khoảng trả về là UTF-16 trên đúng `target_text` đã lưu, kể cả khi văn bản không ở dạng NFC.
     - Chỗ khớp bắt đầu và kết thúc ở đầu, cuối văn bản hoặc cạnh một ký tự không phải chữ cái hay chữ số Unicode.
     - Hai luật khớp chồng nhau thì luật dài hơn thắng, bằng nhau thì luật đứng trước theo khoá; chỗ thua đếm vào `overlapped`.
     - Kiểu hoa của cụm thay do Rust tính từ chữ bị thay (R5); webview không gửi cụm thay.
  4. **Bộ quét chỉ đọc văn bản đã lưu.** Không lệnh quét nào nhận chữ đang gõ từ webview; AD-1 không đổi chữ.
     - Mở Chương: một lượt quét mọi câu chưa về hưu và chưa bị cắt (FR133), chạy ngoài main thread; đọc văn bản trong một giao dịch đọc rồi nhả khoá `OpenWork` trước khi khớp.
     - Sau mỗi lượt flush thành công (AD-35), webview xin quét lại đúng các câu vừa flush; Rust đọc từ đĩa. Dấu của một câu chết khi người dùng gõ vào nó (như AD-53 mục 5) và hiện lại sau lượt flush kế tiếp, tối đa khoảng 2 s sau khi ngừng gõ.
     - Gợi ý ở panel AI Translation: quét chữ của gợi ý khi gợi ý đã trọn; chỉ đánh dấu, không có lệnh ghi nào nhận khoảng của gợi ý.
     - Mỗi kết quả mang thế hệ quét; kết quả cũ hơn lượt đổi Chương, đổi Tác phẩm hay đổi danh sách luật bị bỏ.
  5. **Glossary thắng, chỉ kiểm trên câu có chỗ khớp.** Câu không có chỗ khớp nào thì không chạm Glossary. Câu có chỗ khớp: một `GlossarySnapshot` cho cả lượt, `confirmed_terms` trên câu nguồn; chỗ khớp nằm trọn trong một lần xuất hiện của bản dịch đã chốt trong `target_text` (so trên NFC và chữ thường) thì bị bỏ và đếm vào `glossary_suppressed`. Phép kiểm này ở `commands/convention.rs`, không ở `core/convention/`.
  6. **Kết quả quét không im lặng.** Mỗi lượt trả, ngoài các chỗ khớp: `ignored` (bị ghi nhớ), `glossary_suppressed`, `overlapped`, `not_scanned` (câu bị cắt hay về hưu).
  7. **Lượt ghi.** Nhận một chỗ và thay cả Chương là lượt ghi không-phải-người-dùng (AD-47 ①). Webview flush câu trước, theo khuôn mọi lượt ghi rời. Trong một giao dịch:
     - phép kiểm dùng chung với AD-53 mục 4 (câu về hưu, ngoài Chương đang mở, văn bản khác, khoảng sai, cụm khác), cộng phép kiểm khoá luật còn hiệu lực ở cả hai tầng;
     - văn bản mới = văn bản cũ với từng khoảng thay bằng cụm thay theo kiểu hoa, áp từ phải sang trái trên văn bản **trước** lượt ghi; chữ vừa thay không bị khớp lại;
     - xuất xứ = phân xử (AD-50 mục 4) trên văn bản **trước** lượt ghi, như nhánh chính tả của AD-53 mục 2, kể cả các lỗi nó trả;
     - `write_convention_target`: câu đang nháp ⇒ như `write_non_user_target` (mốc, hai cột xuất xứ, nháp). Câu **đã ký** ⇒ ghi mốc và hai cột xuất xứ, **giữ `confirmed`**, chèn một `segment_version` và một cặp TM (`insert_pair`) với văn bản mới và xuất xứ phân xử. Cặp TM cũ giữ nguyên. Không chạy điền sẵn câu trùng nguồn (lượt này không phải cú ký);
     - văn bản mới rỗng sau `trim` ⇒ từ chối, không ghi gì.
     Thay cả Chương là **một** giao dịch cho mọi chỗ được chọn: một câu không qua phép kiểm thì cả lượt bị từ chối, trả danh sách câu đã đổi, không ghi gì.
  8. **Đường lui (AD-49).** Nhận một chỗ: lớp (i), lệnh hoàn lại cùng khuôn AD-53 mục 3, khay hoàn lại trong bộ nhớ webview; mất khay là ngoại lệ có tên thứ hai của lớp (iii), như AD-53. Thay cả Chương: câu đã ký thuộc lớp (ii) vì bản trước nằm trong `segment_version`; câu nháp thuộc lớp (iii), và màn xác nhận liệt kê từng chỗ (R6) là lượt hỏi, ghi rõ *"không hoàn tác được"* trên các câu nháp.
  9. **Ghi nhớ "không phải lỗi" theo chỗ.** `CONVENTION_IGNORE` trong `project.db`, phạm vi Tác phẩm là cấu trúc. Chữ ký = (khoá luật, ngữ cảnh trước, ngữ cảnh sau), ngữ cảnh lấy tối đa N ký tự NFC mỗi bên, cùng phép so đầu/đuôi của AD-53 mục 7; không `segment.id`, không vị trí. N là hằng trong `core/convention/`, chỉ được tăng. Hàm chữ ký và hàm lọc là một cặp hàm thuần dùng chung cho lệnh ghi nhớ và cho bộ quét.
  10. **Xuất nhập.** CSV/TSV hai cột `avoid`, `replacement`; cột hai rỗng là "không dùng". Dùng lại bộ tách dòng, tách trường và gỡ BOM của `core/glossary/exchange.rs` qua một hàm `pub(crate)` dời sang chỗ dùng chung; định dạng sáu cột của Glossary không đổi.
  11. **Ngân sách hiệu năng** (bản release, Tác phẩm thật lớn nhất 9.850 câu, 2.000 luật):
      - quét một câu ở đường flush ≤ 1 ms p95;
      - quét cả Chương ≤ 250 ms p95, chạy ngoài main thread, và không frame nào vượt 50 ms trong lúc nó chạy;
      - dựng bộ khớp ≤ 20 ms;
      - 0 lời gọi IPC mới trên đường gõ.
  12. **Test canh.** Mỗi ca có đối chứng bằng phép GỠ thật, ghi trong ngoặc:
      - (a) *kỷ* không khớp *kỉ*; *an* không khớp trong *toàn*; văn bản NFD trả khoảng UTF-16 đúng trên chuỗi đã lưu. (Gỡ chuẩn hoá NFC.)
      - (b) Nhận thay trên câu AI ⇒ xuất xứ vẫn *người khác dịch*. (Thay phân xử bằng *tôi dịch*.)
      - (c) Nhận thay trên câu đã ký ⇒ vẫn `confirmed`, thêm đúng một `segment_version` và một `tm_unit` mang văn bản mới. (Gỡ lượt chèn TM.)
      - (d) Thay cả Chương với một chỗ bỏ chọn ⇒ chỗ đó giữ nguyên từng byte; `bảo đảm bảo vệ` chỉ đổi khi chỗ đó được chọn.
      - (e) Một câu trong lượt thay cả Chương đã đổi văn bản ⇒ cả lượt bị từ chối, 0 hàng đổi. (Gỡ phép kiểm ở một câu.)
      - (f) Chỗ khớp nằm trong bản dịch Glossary đã chốt ⇒ không có dấu, `glossary_suppressed` = 1. (Gỡ phép kiểm Glossary.)
      - (g) Luật Global tắt ở Tác phẩm A ⇒ 0 chỗ khớp trong A, vẫn khớp ở B.
      - (h) `core/convention/` không import `core::ai`. (Thêm một import và thấy test biên đỏ.)
      - (i) Chỗ đã ghi nhớ không hiện lại sau khi đóng mở Tác phẩm, cùng cụm ở câu khác vẫn hiện.
  12b. 🔵 2026-11-03 (UX `7b643e44`, EXPERIENCE §Quy ước chữ Việt — FR159):
      - **Dải.** `InlineStripKind` thêm đúng một loại `convention`, ưu tiên ngay sau `proofreader`, trước `tm_fuzzy`; danh sách vẫn đóng. Dải chỉ mở khi người dùng bấm vào dấu hoặc nhấn F8/Shift+F8, không mở theo vị trí con trỏ.
      - **Đi giữa các chỗ đánh dấu.** Một cặp lệnh dùng chung `marks.next` / `marks.prev` (AD-34) đi qua dấu của cả Proofreader lẫn quy ước theo thứ tự văn bản trong Chương đang mở; phím mặc định F8/Shift+F8 chuyển sang cặp này. `ai.proofread.next/prev` giữ nguyên id và phím người dùng đã gán, chỉ mất phím mặc định. Hết chỗ thì dừng và báo, không quay vòng.
      - **Nhập có bước xem trước** theo khuôn Glossary (AD-48, kế hoạch giữ ở Rust): luật mới · giống hệt (bỏ qua) · bất đồng (mặc định giữ luật đang có); ghi trong một giao dịch sau khi người dùng xác nhận.
      - **Thay cả Chương gom mọi luật đang hiệu lực**, bộ lọc theo luật chỉ là bộ lọc hiển thị; lệnh ghi nhận danh sách chỗ đã chọn của mọi luật, vẫn một giao dịch (mục 7).
  13. **Đổi gì / không đổi gì.** AD-47 ③ thêm đúng một hàng; ①②④⑤⑥ không đổi chữ. AD-31 thêm một hàng ngoại lệ có tên. AD-18 thêm loại `convention_rule`. AD-34: hai lệnh `marks.next` / `marks.prev` (mục 12b). AD-49 mục 3 thêm `convention_rule` vào nội dung người dùng; lớp (iii) nêu ngoại lệ có tên của mục 8. AD-53, AD-35, AD-1, AD-13, AD-50 không đổi chữ. Bản đồ năng lực C4 thêm AD-67.
- **Phương án bị loại:**
  - **Loại `convention` trong tập đóng của AD-53, dùng chung `PROOF_IGNORE`:** phải dựng lại bảng `proof_ignore` vì CHECK, dời hàm chữ ký ra khỏi `core::ai`, tách FR150; chữ ký chính tả của AD-53 theo cụm còn FR159 cần theo chỗ. Ice chọn thực thể riêng ngày 2026-11-03. ⚠️ Cái giá: hai danh sách "không phải lỗi", và khoảng 40 dòng chữ ký lặp lại (mới hai chỗ dùng).
  - **Quét qua IPC sau 150 ms ngừng gõ:** cần ngoại lệ AD-1, vòng IPC thật chưa từng được đo, đường gõ ở 9.850 câu đã 43–75 ms p95 mỗi phím. Ice chọn quét sau flush ngày 2026-11-03. ⚠️ Cái giá: dấu hiện chậm tới khoảng 2 s.
  - **Bộ khớp viết bằng JS ở webview:** trái AD-1, hai bản luật khớp sẽ lệch nhau.
  - **Nhận thay là lượt sửa của người dùng (đi qua bộ đệm gõ):** đúng phương án AD-53 đã loại; thổi phồng nhãn *tôi dịch* (Prevents 1).
  - **Khuôn AD-53 mục 2 nguyên vẹn (về nháp, không phiên bản):** Ice chọn giữ chữ ký ngày 2026-11-03 (Prevents 2).
  - **Sửa tại chỗ cặp TM cũ:** `tm_unit` không gắn với câu; sửa theo cặp (nguồn, đích) có thể chạm cặp của câu khác.
  - **Kiểm Glossary cho mọi câu:** `confirmed_terms` tốn 2–2,8 ms mỗi câu (bản `test`), tức 20–28 s cho 9.850 câu.
  - **Thay cả Chương từng câu một, câu hỏng thì bỏ qua:** để lại một Chương nửa thay nửa không mà màn xác nhận đã hứa khác.

  → bằng chứng:
  - Đo 2026-11-03, `/tmp/fr159-bench` (release, ký ad hoc, `unicode-normalization 0.1.25`, `aho-corasick 1.1.4`; Intel i9-9980HK; load 1 phút 5,99 → 9,23, máy bận nên p95 nhiễu; 98 câu văn xuôi thật lặp thành Chương; luật rút ngẫu nhiên từ VietPhrase nên rất ít chỗ khớp). Aho-corasick, gồm NFC và chữ thường: một câu 4,5 µs trung vị / 7,0 µs p95 (câu dài nhất 14 / 18 µs) ở 2.000 luật; Chương 9.850 câu 56 / 65 ms ở 200 luật, 71 / 98 ms ở 2.000 luật; dựng bộ khớp 3,1 ms ở 2.000 luật. Chưa đo: chi phí vẽ dấu, vòng IPC thật, Chương có nhiều chỗ khớp.
  - Dữ kiện mã: `_bmad-output/initiative-auratranslate/ad-brief-quy-uoc-chu-viet/facts.md` (đọc ở `e85f8b13`).

### AD-68 — Proofreader nhận chỉ dẫn tuỳ chỉnh từ thư viện prompt, loại `proofread`; hợp đồng trả lời là hằng số luôn đứng sau chỉ dẫn

- **Binds:** C6, C7, C9. Các chỗ trong mã:
  - `core/store/schema.rs`: cột loại của `prompt_set` ở cả hai kho; hai cột chọn trên `work`; hai cột vết trên `proof_scan`.
  - `core/promptset/`: loại bộ, phân giải hai tầng theo loại, đổi tên và xoá, định dạng và tên tệp `.prompt.md`.
  - `core/scope/store.rs`: khoá `app_config` cho lựa chọn tầng Global.
  - `core/ai/rag.rs`, `core/ai/batch.rs`: `assemble_proofread_batch_prompt` nhận chỉ dẫn; bộ chèn U+200B biết dấu khối của lượt quét.
  - `commands/proofread.rs`: đọc lựa chọn và phân giải bộ, một lần mỗi lượt quét.
  - Frontend: thư viện prompt và màn nhập theo loại; chỗ chọn bộ proofread ở tầng Global và ở Tác phẩm.
- **Prevents:**
  1. **Người dùng làm gãy bộ đọc.** `locate_batch_findings` cần trả lời dạng JSON, năm loại lỗi, và `quote` chép từ TEXT. Prompt sửa tự do mà mất một luật trong số đó thì mọi phát hiện thành không định vị được hoặc biến mất. Đường dịch đã gặp đúng chuyện này (AD-60 Prevents 7).
  2. **Bộ của loại này bị dùng cho loại kia.** Hai loại cùng nằm trong một bảng và một thư viện. Nếu loại không đi theo hàng và theo tệp, một bộ dịch có thể lọt vào lượt quét, hoặc chỉ dẫn proofread có thể thành thân prompt dịch.
  3. **Hai đơn vị chọn bộ đang dùng theo hai cách.** Webview truyền tên còn Rust đọc tên, hoặc một bên rơi về chỉ dẫn gốc khi tên mất trong khi bên kia báo lỗi.
  4. **Lựa chọn trỏ vào một bộ không còn mà không ai biết.** Lựa chọn lưu bằng tên. Đổi tên, xoá, hay chép `.atproj` sang máy khác đều có thể để lại một tên không phân giải được, hoặc phân giải sang một bộ khác.
  5. **Mỗi Tác phẩm phải chọn lại.** Người dùng muốn viết chỉ dẫn một lần và áp cho mọi Tác phẩm.
  6. **Không tách được kết quả theo chỉ dẫn.** Tỉ lệ quyết định (AD-56) trộn các lượt quét chạy bằng những chỉ dẫn khác nhau.
- **Rule:**
  1. **Loại bộ prompt.**
     - `prompt_set` ở cả `global.db` và `project.db` có cột `kind TEXT NOT NULL DEFAULT 'translate'`, `CHECK (kind IN ('translate','proofread'))`. Hàng có sẵn thành `translate`.
     - Tên là duy nhất theo cặp `(kind, name)` trong cùng tầng. Chỉ mục duy nhất trên `name` được thay bằng chỉ mục trên cặp đó.
     - Phân giải hai tầng (AD-18, hàng Prompt: ghi đè cả bộ theo tên) chạy riêng trong từng loại. Bộ tầng Work chỉ che bộ tầng Global cùng tên và cùng loại.
     - Mọi đường đọc, tạo, đổi tên, xoá, nhập và xuất đều nhận loại làm tham số bắt buộc, không có giá trị mặc định ở tầng Rust. Đường dịch chỉ thấy `translate`; lượt quét chỉ thấy `proofread`.
  2. **Thân bộ `proofread` là chữ thuần.**
     - Không marker nào được mở rộng: ba marker của `core/promptset/vars.rs` chỉ có nghĩa với `translate`. Chữ trông giống marker được gửi nguyên văn.
     - Màn soạn không cảnh báo marker cho loại này.
     - Thân rỗng sau khi cắt khoảng trắng nghĩa là không có chỉ dẫn.
  3. **Bộ đang dùng do Rust tự đọc; webview không truyền tên.**
     - **Tầng Global:** một hằng khoá `app_config` mới trong `core/scope/store.rs` (`proofread_prompt_set`), cùng khuôn với các khoá đã có. Không có hàng nghĩa là không chọn.
     - **Tầng Tác phẩm** (`project.db`, đi theo `.atproj`, FR97): hai cột trên `work`, cho ba trạng thái.
       - `chosen_proofread_prompt_set_name TEXT NULL`.
       - `proofread_instruction_off INTEGER NOT NULL DEFAULT 0 CHECK (proofread_instruction_off IN (0,1))`.
       - `off = 1` nghĩa là không dùng chỉ dẫn nào, kể cả khi Global có chọn.
       - `off = 0` và tên `NULL` nghĩa là theo Global.
       - `off = 0` và có tên nghĩa là dùng bộ mang tên đó.
       - Một lệnh duy nhất ghi cả hai cột trong một câu `UPDATE`. Bật `off` thì tên về `NULL`. Không chuỗi rỗng nào mang nghĩa đặc biệt.
     - **Lệnh ghi:** mỗi tầng có một lệnh IPC ghi lựa chọn. Lệnh tầng Global đi qua kho `config_value`; lệnh tầng Tác phẩm đi qua `core/promptset/store.rs`, theo khuôn `write_chosen_name`. Ghi `NULL` ở tầng Global là bỏ chọn.
     - **Thứ tự phân giải:**
       1. Tác phẩm `off = 1` thì không có chỉ dẫn.
       2. Không thì lấy tên của Tác phẩm nếu có; không có thì lấy tên Global; không có nữa thì không có chỉ dẫn.
       3. Tên được phân giải trong loại `proofread` qua hai tầng như mục 1. Một tên Tác phẩm chọn mà chỉ có ở tầng Global vẫn phân giải được.
     - **Tên không phân giải được** (bị xoá, bị đổi ở một Tác phẩm đang đóng, hay `.atproj` chép sang máy thiếu bộ Global đó): lượt quét dừng trước mọi lời gọi mạng.
       - Lỗi mang một `MessageKey` mới, có tham số tên bộ và cho biết tầng đặt lựa chọn đó. Không dùng lại `no_set_selected`: khoá đó không có tham số và gộp "chưa chọn" với "không tìm thấy".
       - Không rơi về chỉ dẫn gốc mà không báo.
       - Ô chọn hiện tên đã mất kèm dấu thiếu, không hiện ô trống.
     - Lựa chọn và thân bộ được đọc một lần lúc bắt đầu lượt quét và dùng cho mọi lô của lượt.
  4. **Đổi tên và xoá một bộ `proofread`.**
     - Đổi tên trong cùng một lệnh:
       - Lựa chọn của Tác phẩm đang mở mà bằng tên cũ thì ghi theo tên mới.
       - Lựa chọn Global chỉ được ghi theo khi bộ được đổi tên ở tầng Global.
       - Kho của bộ được ghi trước, lựa chọn ghi sau. Tác phẩm đang đóng giữ tên cũ và gặp lỗi của mục 3 ở lượt quét kế tiếp.
     - Xoá một bộ mà lựa chọn của Tác phẩm đang mở hoặc lựa chọn Global đang phân giải tới thì cần xác nhận. Màn xác nhận nói đúng một trong hai hậu quả:
       - lượt quét sau sẽ báo thiếu bộ;
       - bộ Global cùng tên sẽ thay vào (khi xoá một bộ tầng Work đang che bộ Global cùng tên).
     - Xoá không tự bỏ chọn.
  5. **Lắp prompt (AD-14).**
     - `assemble_proofread_batch_prompt` nhận thêm chỉ dẫn (có thể không có) và vẫn là hàm thuần.
     - Thứ tự trong prompt:
       1. câu giới thiệu khối cố định (`PROOFREAD_INSTRUCTION` hoặc `PROOFREAD_INSTRUCTION_WITH_SOURCE`);
       2. chỉ dẫn của người dùng;
       3. hợp đồng trả lời: `PROOFREAD_FORMAT`, luật loại, `PROOFREAD_QUOTE_RULE`, `PROOFREAD_EXPLANATION_RULE`;
       4. các khối câu.
     - Hợp đồng trả lời là hằng số trong `core/ai/`, luôn đứng sau chỉ dẫn, và không đường nào để người dùng sửa nó.
     - Không có chỉ dẫn thì prompt trùng từng byte với prompt trước AD này.
     - Bộ chèn U+200B của AD-60 mục 4 (`core/ai/batch.rs`) nhận thêm các dấu khối của lượt quét: mở và đóng của SEGMENT, SOURCE và TEXT. Mỗi dòng của chỉ dẫn trùng một dấu trong tập đó được chèn U+200B vào giữa dấu.
     - Prompt vẫn đi trong một message user; `system` vẫn để trống.
     - Chỉ dẫn không đổi cách chia lô: `plan_batches` vẫn chỉ đếm nguồn cộng bản dịch. ⚠️ Chỉ dẫn được gửi lại ở mỗi lô, nên chỉ dẫn dài làm tăng token của cả lượt. Token đó vào tổng sử dụng của lượt như mọi phần khác, và không có trần độ dài, như AD-66 mục 2.
  6. **Trả lời không đọc được vẫn là "chưa quét".** Một chỉ dẫn làm model trả văn xuôi thay vì JSON thì lô đó đi nhánh `ProofreadReplyError::Malformed` hiện có: các câu của lô được đếm vào số chưa quét, không bao giờ thành câu sạch.
  7. **Vết trên `proof_scan`.**
     - Mỗi hàng `proof_scan` mới ghi `instruction_set_name TEXT NULL` và `instruction_set_tier TEXT NULL CHECK (instruction_set_tier IN ('global','work'))`. Cả hai `NULL` nghĩa là không có chỉ dẫn; hàng cũ giữ `NULL`.
     - Giá trị là đúng bộ Rust đã phân giải lúc bắt đầu lượt. Webview không dựng giá trị này.
     - Tỉ lệ FR150 (AD-56) chưa đổi cách đếm.
  8. **Tệp `.prompt.md`.**
     - Bộ `translate` giữ đúng ba dòng cố định của Story 4.5, trùng từng byte với tệp cũ, và giữ tên tệp xuất cũ.
     - Bộ `proofread` có bốn dòng cố định: `---`, `name: <tên>`, `kind: proofread`, `---`, rồi thân nguyên văn. Tên tệp xuất mang đuôi `.proofread.prompt.md`, nên hai bộ cùng tên khác loại không ghi đè nhau.
     - Bộ đọc: dòng 3 là `---` thì loại `translate`. Dòng 3 là `kind: proofread` và dòng 4 là `---` thì loại `proofread`. `kind:` mang giá trị khác thì cả tệp bị từ chối với một lỗi riêng.
     - Tệp được nhập vào loại ghi trong tệp, không theo màn đang mở. Va chạm tên chỉ xét trong cùng loại.
     - Đây là ngoại lệ duy nhất cho Quyết định #1 của Story 4.5 ("một bộ prompt là TÊN + THÂN"). Bản app cũ từ chối tệp `proofread` (`MissingClosingDelimiter`), nên tệp đó không thể bị nhập nhầm thành bộ dịch.
  9. **Di trú.**
     - `global.db` có một bước mới: thêm cột `kind`, bỏ chỉ mục duy nhất cũ, tạo chỉ mục trên `(kind, name)`.
     - `project.db` có một bước mới: cùng ba việc trên cho `prompt_set`, cộng hai cột của `work` và hai cột của `proof_scan`.
     - Mỗi bước chạy trong một giao dịch, theo khuôn `migrate` của `schema.rs`. SQLite đóng gói (`libsqlite3-sys` 0.38.1, SQLite 3.53.2) chạy được hình này.
  10. **Không đổi:** năm loại lỗi, `locate_batch_findings`, ghi nhớ "không phải lỗi" theo chữ ký (AD-53), cách đếm quyết định (AD-56), cách chia lô, mọi prompt của đường dịch.
  11. **Test canh.** Mỗi ca đỏ có đối chứng bằng phép GỠ thật, ghi trong ngoặc:
      - (a) Không chọn bộ nào ở cả hai tầng ⇒ prompt trùng từng byte với bản ghi vàng lấy trước AD này. (Chèn chỉ dẫn rỗng thành một dòng trống.)
      - (b) Có chỉ dẫn ⇒ chỉ dẫn đứng trước `PROOFREAD_FORMAT`, và hợp đồng trả lời nằm nguyên vẹn sau nó. (Đảo thứ tự hai phần.)
      - (c) Phân giải:
        - Tác phẩm chọn A, Global chọn B ⇒ A.
        - Tác phẩm tên `NULL` ⇒ B.
        - Tác phẩm `off = 1` ⇒ không có chỉ dẫn dù Global chọn B.
        - Tác phẩm chọn một tên chỉ có ở Global ⇒ bộ Global đó.
        - Bộ Work cùng tên che bộ Global ⇒ thân của bộ Work.
        - (Bỏ lần lượt nhánh đọc tầng Tác phẩm, rồi nhánh đọc cờ `off`.)
      - (d) Tên đã chọn không còn ⇒ lỗi mang tên bộ và 0 lời gọi mạng. (Thay lỗi bằng rơi về chỉ dẫn gốc.)
      - (e) Ranh giới loại:
        - Bộ `translate` trùng tên với bộ `proofread` đã chọn ⇒ lượt quét dùng bộ `proofread`.
        - Danh sách và đường lắp của đường dịch không bao giờ thấy bộ `proofread`.
        - (Bỏ điều kiện loại trong truy vấn đọc.)
      - (f) Tệp `.prompt.md`:
        - Tệp ba dòng ⇒ `translate`; tệp bốn dòng `kind: proofread` ⇒ `proofread`; `kind:` mang giá trị lạ ⇒ từ chối.
        - Xuất rồi nhập lại cho ra đúng bộ đó, ở cả hai loại.
        - Hai bộ cùng tên khác loại xuất ra hai tệp khác tên.
        - (Bỏ nhánh đọc dòng `kind:`.)
      - (g) Chỉ dẫn có một dòng trùng dấu mở hoặc đóng của SEGMENT, SOURCE hay TEXT ⇒ byte của prompt có U+200B chèn trong dòng đó, và không dòng nào của prompt ngoài các dấu thật bằng đúng một dấu. (Bỏ các dấu của lượt quét khỏi tập chèn.)
      - (h) Thân bộ `proofread` chứa marker `source_segment` ⇒ marker được gửi nguyên văn, không mở rộng. (Gọi khâu mở rộng thân của `assemble_prompt`.)
      - (i) Lượt quét có chỉ dẫn, model trả văn xuôi ⇒ các câu của lô vào số chưa quét, không câu nào thành sạch. (Đổi nhánh `Malformed` thành kết quả rỗng.)
      - (j) Đổi tên bộ đang được Tác phẩm mở chọn ⇒ lượt quét sau dùng đúng bộ đó dưới tên mới. (Bỏ bước ghi lựa chọn theo tên mới.)
      - (k) Di trú: một kho có sẵn bộ `translate` qua bước mới ⇒ bộ vẫn đọc được với loại `translate`; một bộ `proofread` cùng tên chèn được. Một `.atproj` cũ ⇒ hàng `work` có `off = 0`, tên `NULL`. (Bỏ bước di trú.)
  12. **Đổi gì.**
      - AD-66 mục 6 và AD-18 (hàng Prompt) nhận một dòng 🔵 trỏ về đây. Map C6, C7 và C9 thêm AD-68.
      - PRD: một FR mới cho chỉ dẫn Proofreader, và FR79 thêm loại bộ prompt. Hai việc này thuộc lượt correct-course của John.
- **Phương án bị loại** (Ice chọn ngày 2026-11-04):
  - **Cho sửa toàn bộ prompt:** xem Prevents 1.
  - **Ô soạn riêng trong Cài đặt, không qua thư viện:** Ice chọn dùng chung thư viện prompt, để nhập và xuất dùng lại đường FR79.
  - **Bảng riêng cho chỉ dẫn proofread:** bị loại vì phải lặp lại toàn bộ đường tạo, đổi tên, xoá, nhập và xuất mà thư viện đã có.
  - **Giữ tệp ba dòng và chọn loại lúc nhập:** nhập nhầm chỗ thì chỉ dẫn proofread thành prompt dịch mà không có báo lỗi nào.
  - **Chỉ chọn theo Tác phẩm như đường dịch:** mỗi Tác phẩm mới phải chọn lại; quên chọn thì lượt quét chạy bằng chỉ dẫn gốc mà không ai hay.
  - **Đặt chỉ dẫn sau hợp đồng trả lời, sát các khối câu:** một chỉ dẫn trái với định dạng dễ thắng, rồi cả lô thành chưa quét.
  - **Cấm đổi tên hay xoá bộ đang được chọn:** app chỉ biết lựa chọn của tầng Global và của Tác phẩm đang mở, nên Tác phẩm đang đóng vẫn gãy và vẫn cần lỗi của mục 3.
  - **Chép thân bộ Global vào tầng Work khi Tác phẩm chọn nó:** `.atproj` sẽ tự đủ, nhưng sửa bộ Global sau đó không còn ăn vào các Tác phẩm đã chọn.
  - **Tắt chỉ dẫn Global bằng một bộ có thân rỗng:** bộ "tắt" nằm lẫn trong thư viện, xuất được, và ý nghĩa tắt không hiện ra ở đâu.
  - **Chưa ghi vết chỉ dẫn trên `proof_scan`:** các lượt quét đã chạy sẽ không bao giờ tách lại được theo chỉ dẫn.

  → bằng chứng:
  - Ca thúc đẩy (2026-11-04): ở Tác phẩm "Mỹ dự định ban hành luật…", seg 163 (nguồn 5.2萬美元, bản dịch 52.000 USD) bị báo dịch lệch nghĩa với lời giải thích trích "25萬美元". Chuỗi đó thuộc nguồn của seg 162, nằm cùng lô. Prompt ghép đúng nguồn của từng khối, nên lỗi là model trộn khối kề. Chỉ dẫn tuỳ chỉnh là chỗ người dùng thử được luật "chỉ so với nguồn trong cùng khối" mà không phải đổi mã.
  - Mã đọc ở `fb652559`:
    - `src-tauri/src/core/ai/rag.rs`: `assemble_proofread_batch_prompt` và các hằng `PROOFREAD_*`.
    - `src-tauri/src/core/ai/batch.rs`: `classify_line` chỉ biết dấu SEGMENT, CONTEXT và TM.
    - `src-tauri/src/core/ai/proofread.rs`: `locate_batch_findings` trả `Malformed` khi trả lời không phải JSON.
    - `src-tauri/src/commands/proofread.rs`: `system: None`; nhánh `Malformed` cộng vào số chưa quét.
    - `src-tauri/src/core/store/schema.rs`: `PROMPT_SET_DDL`, `CONFIG_VALUE_DDL`, `chosen_prompt_set_name`.
    - `src-tauri/src/core/promptset/exchange.rs` (`render`, `parse`) và `exchange_io.rs` (`export_file_name` chỉ nhận tên).
    - `src-tauri/src/commands/aiprompt.rs`: `no_set_selected` không có tham số.
  - SQLite: `libsqlite3-sys` 0.38.1 đóng gói SQLite 3.53.2 (`sqlite3.h` trong registry). Hình `ALTER TABLE … ADD COLUMN kind … NOT NULL DEFAULT 'translate' CHECK (…)`, rồi đổi chỉ mục duy nhất sang `(kind, name)`, đã chạy thử trên bảng có hàng bằng SQLite 3.43.2 của máy.
  - Duyệt: `reviews/review-ad-68-{rubric,reality,adversary}-2026-11-04.md`.

### AD-69 — Tra nhanh trong bảng Mod+K: một lệnh Rust trả các nhóm theo hình dạng câu tra; pinyin dò qua khoá `reading_key` ở schema v4, Việt→Trung dò FTS nghĩa lọc cả `lang` lẫn `gloss_lang`; xem trước không ghi lịch sử

- **Binds:** C3, C10. Các chỗ trong mã:
  - `tools/dict-build/src/schema.rs` (`SCHEMA_VERSION`, `DICT_ENTRY_DDL`, `DICT_SOURCE_DDL`, `ENTRY_INDEXES_DDL`), `sources_meta.rs` (`gloss_lang` mỗi nguồn), một hàm `pinyin_key` mới ở dict-build, `tests/fixtures/pinyin_key.tsv`.
  - `dict-manifest.toml`: bốn sha256 mới, lịch sử dựng.
  - `src-tauri/src/core/dict/layer.rs` (`SUPPORTED_SCHEMA_VERSION`; `MINIMUM_SCHEMA_VERSION` giữ nguyên), `core/dict/pinyin.rs` (`pinyin_key` bản thứ hai), `core/dict/query.rs` (SQL), `core/dict/mod.rs` (`quick_lookup`).
  - `commands/dict.rs` và đăng ký ở `lib.rs`: một lệnh `quick_lookup` theo khuôn hai lớp của `src-tauri/AGENTS.md`.
  - Frontend: `src/config/dict.ts` (`quickLookup`), `src/paletteLookupState.ts`, `src/paletteState.ts`, `src/PaletteOverlay.vue`, lệnh `palette.lookup_mode` trong `src/commands/index.ts`.
- **Prevents:**
  1. **Webview phân loại câu tra.** Tách âm tiết, đoán pinyin hay tiếng Việt, gấp dấu ở TypeScript thì Rust và Vue phân loại cùng một câu theo hai cách (cùng lớp lỗi AD-61 Prevents 3) và luật miền rơi khỏi AD-1.
  2. **Dò pinyin bằng quét hay `LIKE`.** Quét cột `reading` mất 0,37 s trên 247.354 mục mang pinyin của cvdict và cc-cedict (đo 2026-11-14), gấp ba ngân sách NFR1. `LIKE` cấm trên đường nóng (AD-26).
  3. **Hai bản `pinyin_key` lệch nhau.** dict-build ghi cột, `src-tauri` tính khoá của câu tra, hai workspace không chung crate. Lệch một ký tự thì `nihao` dò vào một cột chưa bao giờ chứa khoá đó và trả rỗng, không lỗi. Đây là `is_han` của AD-44 ① ở một chỗ khác.
  4. **Coi cột `reading` là pinyin sạch.** Đo trên `dict-core.db` v3: 247.303 hàng mang số thanh ASCII (`ni3 hao3`), 2.404 hàng mang `u:`, 14.219 hàng có ngoặc đơn lặp lại âm bằng số thanh (`nǚ (nü³)`), 14.946 hàng mang số thanh chữ mũ (`hua¹ ban⁴ banr⁴⁻¹`), 3.284 hàng có dấu lược, 59.284 hàng có chữ hoa. Nối chuỗi tay thì `nǚ (nü³)` thành `nvnv`, và hàng đó không bao giờ tra ra.
  5. **Việt→Trung lẫn tiếng Anh.** `sense_fts` phủ nghĩa của mọi nguồn. Lọc chỉ bằng `gloss_lang = 'vi'` lấy cả `viwiktionary-en` (190.543 nghĩa tiếng Việt gắn vào đầu mục tiếng Anh `lang = 'en'`); lọc chỉ bằng `lang = 'zh'` lấy cả cc-cedict và en-wiktionary (nghĩa tiếng Anh). Mỗi vế chỉ chặn một trong hai, và cả hai cho kết quả trông hợp lý.
  6. **Tệp v3 gãy giữa đường.** `MINIMUM_SCHEMA_VERSION` giữ 3 nên tệp v3 vẫn được nạp, và `reading_key` không có trong đó. Câu SQL chạm cột mới ném `no such column`, đúng bẫy `layer.rs` đã ghi cho tệp v2.
  7. **Rỗng im lặng ở bảng.** Nhóm 0 mục vì không khớp, nhóm không chạy được vì tệp cũ, vì lỗi hay vì chưa trả lời đều trông giống nhau nếu cùng bị ẩn. Người dùng thấy "không có nghĩa" cho một từ mà bộ từ điển có.
  8. **Xem trước ghi lịch sử.** Mỗi lần mũi tên đổi dòng thêm một mục vào lịch sử (FR41), và lịch sử đầy các từ người dùng chưa từng chọn.
  9. **Phản hồi cũ thay phản hồi mới; IME gửi nửa chữ.** Gõ nhanh hai phím cho hai phản hồi về sai thứ tự. Một composition đang mở gửi truy vấn cho âm tiết chưa gõ xong.
  10. **Gộp nhóm thành một danh sách.** Cùng một đầu mục xuất hiện ở nhóm pinyin và nhóm Việt→Trung, và một nghĩa tiếng Anh trộn vào nghĩa tiếng Việt thì mất nguồn (AD-19).
- **Rule:**

  1. **Một lệnh Rust, một chỗ phân loại; vị từ AD-44 vẫn nhị phân.**
     - `quick_lookup(query)` nằm ở `core/dict/`. Webview gửi chuỗi đã cắt khoảng trắng, không phân loại, không gấp dấu, không tách âm tiết.
     - `pick_route` chạy đúng một lần, ở tầng gom (AD-44 ①). Route `Zh` trả đúng một nhóm Trung→Việt, cùng đường tra và cùng kết quả với panel Lookup. Route `En` trả ba nhóm, cố định thứ tự: pinyin, Việt→Trung, Anh→Việt.
     - Ba nhóm là phần mở rộng của đường `En` ở lối vào này, không phải nhánh thứ ba của vị từ. Nhóm Anh→Việt là đường `En` có sẵn (AD-44 ②③), không đổi.
     - Mỗi nhóm có một định danh trên dây (`pinyin`, `vi_zh`, `en_vi`, `zh_vi`) theo khuôn `QueryRoute`: `serde(rename)` từng biến thể, không `rename_all`.
     - Không bước nào gộp hàng giữa các nhóm (AD-19, AD-44 ⑤). Một đầu mục có thể có mặt ở hai nhóm.
  2. **Schema v4 thêm đúng hai cột.**
     - `dict_entry.reading_key TEXT`, `NULL` khi `reading` là `NULL`; chỉ mục `idx_entry_reading_key`. Khoá tính cho mọi hàng có `reading`, bất kể `lang`; câu tra lọc `lang = 'zh'` trong SQL.
     - `dict_source.gloss_lang TEXT`, một trong `'vi'`, `'en'`, hoặc `NULL` khi nguồn không có nghĩa (`en-wiktionary-vi`). Giá trị khai trong `SourceMeta` của từng nguồn, không đo lúc dựng: ngôn ngữ của nghĩa là thuộc tính của cách nguồn được viết, không suy ra bằng một truy vấn rẻ như `lang`. Đo mẫu 2026-11-14 trên bốn tệp v3 (bốn nghĩa ngẫu nhiên mỗi nguồn): `vi` cho cvdict, viwiktionary, viwiktionary-en, thieu-chuu, vietphrase, tran-van-chanh; `en` cho cc-cedict, en-wiktionary, unihan.
     - `SCHEMA_VERSION` và `SUPPORTED_SCHEMA_VERSION` lên 4. 🔴 `MINIMUM_SCHEMA_VERSION` **giữ 3**, đây là ngoại lệ có chủ ý của quy tắc "nâng cả hai" ghi ở `layer.rs`: tệp v3 vẫn nạp, vẫn tra Trung→Việt và Anh→Việt, vẫn hiện bảng ghi công.
     - Câu SQL nào chạm `reading_key` hay `gloss_lang` chỉ chạy sau khi phiên bản của chính tệp đó được đọc và so với 4. Tệp v3 cho nhóm cần cột mới một giá trị `OutdatedDictionary` có tên, không bao giờ một lỗi SQL và không bao giờ một nhóm rỗng.
     - Lược đồ vẫn không di trú (AD-25): đổi lược đồ là dựng lại cả bốn `.db` bằng `--layer all`, bốn sha256 mới trong `dict-manifest.toml`, một release `dict-v4`. Agent dựng tệp, cập nhật manifest và đo; tải lên GitHub Release là việc của Ice. `.db` không vào git.
  3. **`pinyin_key` là một hàm thuần có hai bản và một bảng đối chiếu chung.**
     - Bản ở dict-build ghi cột; bản ở `src-tauri/src/core/dict/pinyin.rs` tính khoá của câu tra. Cả hai test đọc cùng `tools/dict-build/tests/fixtures/pinyin_key.tsv` bằng văn bản, không import chéo crate, theo khuôn `han_ranges_are_verbatim_from_dict_build_char_idx`.
     - Quy tắc, theo thứ tự:
       1. Cắt từ dấu `(` đầu tiên tới hết chuỗi: phần trong ngoặc lặp lại âm bằng số thanh.
       2. Hạ chữ thường, không phụ thuộc locale (AD-44 ③).
       3. Đổi nguyên âm mang dấu thanh về chữ gốc bằng **một bảng đóng** các chữ pinyin có dấu (bốn thanh của `a e i o u ü`, cộng `ḿ ń ň ǹ ê`). `ü`, `ǖ ǘ ǚ ǜ` và `u:` thành `v`. Không thêm crate chuẩn hoá Unicode vào dict-build (NFR15).
       4. Bỏ chữ số thanh `0-5`, các chữ số mũ `⁰¹²³⁴⁵`, khoảng trắng và dấu câu (dấu lược, gạch nối, dấu phẩy, `·`, `^`, `→`, `⁻`).
       5. Còn lại phải chỉ gồm `a-z`. Một ký tự ngoài bảng (ví dụ `ă`, `ơ`, chữ Hán) thì cả khoá là `NULL`: đó không phải một câu pinyin, nhóm pinyin không chạy.
     - Số thanh trong câu tra bị bỏ qua khi dò. Cột pinyin của dòng kết quả vẫn hiện dấu thanh, nên người dùng phân biệt bằng mắt.
     - 🔴 Một hàng có `reading` không rỗng mà `reading_key` `NULL` là một hàng không bao giờ tra ra bằng pinyin, và là rỗng im lặng. dict-build đếm các hàng đó; số đếm phải là 0, hoặc từng hàng ngoại lệ được kê tên trong test.
     - ⚠️ Cắt ở `(` làm rơi phần chữ sau `)` ở hai hàng đo được (`靠背兒椅子`, `筷兒筒`) và để khoá của 47 hàng ngoặc không đóng. Test kê tên chúng.
       🔵 2026-11-14: trên bản v4 dựng mới, đếm `(` và `)` theo từng hàng ra 0 hàng ngoặc không đóng; con số 47 không tái hiện được. 70 hàng của `dict-core.db` không ra khoá vì âm phương ngữ (`ȵ`, `ɡ`…) và dấu kết hợp NFD, khai trong `reading_key_real_data.rs`.
  4. **Nhóm pinyin: hai lượt có `LIMIT`, không `LIKE`.**
     - Lượt một: `reading_key = ?`. Lượt hai: khoảng B-tree `reading_key >= ?1 AND reading_key < ?1 || '{'` (khoá chỉ gồm `a-z`, `{` đứng ngay sau `z`), loại các hàng lượt một đã có. Khớp hẳn đứng trước, khớp tiền tố đứng sau.
     - Một dòng là một đầu mục (`headword`) mang số nguồn có nó, không phải một nghĩa. Trong cùng hạng: đầu mục ngắn trước, rồi theo thứ tự điểm mã, để thứ tự không đổi giữa hai lần chạy.
  5. **Nhóm Việt→Trung: lọc cả hai vế, chọn chỉ mục theo dấu, xếp ba hạng.**
     - Điều kiện trong SQL, không sổ đăng ký (AD-44 ①): `dict_entry.lang = 'zh'` **và** `dict_source.gloss_lang = 'vi'`. Bỏ một vế thì rơi vào Prevents 5.
       🔵 2026-11-15: nhóm Việt→Trung chỉ chạy khi mọi chữ của câu tra, sau khi gấp dấu, là một âm tiết tiếng Việt đúng cấu tạo (phụ âm đầu, cụm nguyên âm, phụ âm cuối; chữ cuối được phép đang gõ dở). Vì vậy `earth`, `hello` không mở nhóm này dù một nghĩa tiếng Việt có chèn chữ đó. Ice chọn luật theo cấu tạo, bỏ luật "trùng hẳn đầu mục tiếng Anh thì ẩn", vì trên dict-v4 có 136 trong 434 âm tiết pinyin (31%) cũng là đầu mục tiếng Anh. Nhóm pinyin không cần chốt: mọi `reading_key` là chuỗi âm tiết ghép lại, nên câu nào khớp tiền tố khoá cũng tách được thành âm tiết; một chốt như thế chỉ ẩn nhóm vốn đã rỗng, mà nhóm rỗng thì webview đã ẩn. Mã ở `core/dict/syllables.rs`.
     - Câu tra có dấu, hoặc không có chữ ASCII nào, dò `sense_fts`, phân biệt dấu (AD-27). Câu không mang dấu nào dò `sense_fts_nd` một lượt. Việc phân loại dùng **chính** `classify_query` và `fold_diacritics_case_preserving` của AD-61 mục 1, không bản chép; story thi hành dời chúng xuống một mô-đun trung lập mà `library` và `dict` cùng dùng, không để `dict` import `library`.
     - Gõ có dấu thì không tự nới sang `_nd`: ở đây dấu là chủ ý, khác ô tìm Library (AD-61 mục 2).
     - Hạng: ① toàn bộ nghĩa bằng câu tra (cắt khoảng trắng, hạ chữ, gấp dấu theo cùng chế độ) → ② nghĩa bắt đầu bằng câu tra, theo ranh giới từ → ③ còn lại. Hạng ①② lấy bằng truy vấn neo đầu `gloss : ^"câu tra"` (đã chạy thử trên SQLite 3.43.2 của máy), lấy đủ tập rồi phân hạng ở Rust; hạng ③ là khớp thường với `LIMIT` còn lại.
     - Nguồn không bao giờ gộp: dòng mang nguồn của nghĩa đầu khớp (AD-19). Gỡ một lớp rời (FR36, FR112) thì nhóm chỉ mất hàng của lớp đó.
  6. **Mỗi nhóm `LIMIT 20` và biết mình bị cắt.**
     - Mỗi nhóm lấy 21 hàng, trả 20 và cờ `has_more`. Giao diện nói "còn nữa"; một nhóm bị cắt không bao giờ trông như một nhóm đủ.
  7. **Bốn trạng thái có tên, theo nhóm.** Mỗi nhóm trả một trong: có hàng, rỗng thật, `OutdatedDictionary`, lỗi (`IpcError`, hiện qua `tError()`). Webview ẩn nhóm chỉ ở trạng thái rỗng thật. Cả ba nhóm cùng rỗng thật thì hiện một trạng thái "không có kết quả" có tên. Trạng thái đang tải có tên riêng ở webview.
  8. **Bảng Mod+K.**
     - Vào chế độ tra bằng `/` gõ ở ô trống; `/` không thuộc câu tra. Thoát bằng Backspace khi ô trống. Lệnh `palette.lookup_mode` (`palette: true`) có một nút trong khung (AD-62), nên dùng được bằng chuột.
     - Composition đang mở thì không gửi truy vấn. Mỗi truy vấn mang một số thứ tự tăng dần; chỉ phản hồi của số lớn nhất được nhận.
     - Dòng đang chọn được xem trước bằng `lookupDictionary(headword)` (đường không ghi lịch sử, cùng chỗ với `LookupCharPopup`), vẽ bằng `LookupRecord`. `LookupCharPopup.vue` không được mount ở bảng.
     - 🔴 `recordLookup` chỉ được gọi từ `runLookup`, tức từ Enter. Enter đóng bảng, chờ `nextTick`, rồi gọi `runLookup(headword)`, cùng thứ tự với lệnh khác của bảng. Mở panel Lookup bằng đường khác không thêm mục lịch sử.
     - 🔵 2026-12-27: ô gõ ở tab Từ điển của Panel Tra cứu là lối vào thứ hai của `quick_lookup` (`src/panels/lookupSearchState.ts`). Hai lối vào dùng chung `src/quickLookupState.ts` và `src/QuickLookupResults.vue`, mỗi lối giữ trạng thái riêng, cùng mục 6, 7 và hai gạch đầu dòng về composition và lịch sử ở trên.
  9. **NFR1 đo trên chính `quick_lookup`.** p95 < 100 ms trên `dict-core.db` v4 thật, 200 câu tra trộn bốn hình dạng (chữ Hán, pinyin, Việt có dấu, Latin không dấu), ghi kèm bản build và tải máy. Không suy từ số đo đường tra có sẵn (AD-44 ⑥). Đỏ thì quay lại AD này, không nới ngưỡng.
     - Kích thước cũng đo, không đoán: thêm một cột và một chỉ mục cho 438.001 hàng có `reading` của `dict-core.db`. Story thi hành ghi kích thước bốn tệp v4 và của bản cài so với NFR6 (trần 500.000.000 byte; macOS 432.363.050 byte đo 2026-10-21). ⚠️ Chưa có số đo; không ước lượng nào ở đây là bằng chứng.
  10. **Không đổi:** `MINIMUM_SCHEMA_VERSION`; ba nhánh AD-26 cho chữ Hán; hai nhánh AD-44 ② cho tiếng Anh; hai chỉ mục FTS và phép gấp dấu; port `DictionarySource` (không thêm port, AD-2); cổng `DictionarySource` vẫn một adapter mỗi tệp `.db`.
  11. **Test canh.** Mỗi ca đỏ có đối chứng bằng phép GỠ thật, ghi trong ngoặc:
      - (a) `pinyin_key` theo bảng đối chiếu, ở cả hai crate: `ni3 hao3`, `nǐ hǎo`, `nǐhǎo`, `NI3HAO3` cùng ra `nihao`; `nǚ (nü³)`, `nu:3` và `nǚ` cùng ra `nv`; `yuè'ěr` ra `yueer`; `hua¹ ban⁴ banr⁴⁻¹` ra `huabanbanr`. (Gỡ nhánh `ü → v` ở một crate: crate đó đỏ đúng các dòng `nv`.)
      - (b) Đếm trên bốn tệp v4 dựng thật: số hàng có `reading` mà `reading_key` `NULL` bằng số hàng ngoại lệ đã kê; mọi nguồn có `dict_sense` đều có `gloss_lang` khác `NULL`; nghĩa của `你好` ở cvdict là tiếng Việt và ở cc-cedict là tiếng Anh. (Bỏ khai `gloss_lang` của một nguồn.)
      - (c) Hình dạng nhóm: câu có chữ Hán ra đúng một nhóm `zh_vi`; câu Latin ra ba nhóm theo thứ tự cố định; `pick_route` được gọi một lần cho mỗi lượt. (Cho `quick_lookup` luôn chạy cả ba nhóm.)
      - (d) Hàng của Matrix trong plan: `nihao`, `ni hao`, `ni3hao3`, `nǐhǎo` cùng một tập; `你好` đứng đầu; khớp hẳn trước khớp tiền tố; `an` ra ba nhóm, nhóm 0 mục bị ẩn, cả ba rỗng ra trạng thái "không có kết quả".
      - (e) Hai vế của Prevents 5, mỗi vế một ca, fixture có **cả** một đầu mục `lang = 'en'` mang nghĩa tiếng Việt khớp **và** một đầu mục `lang = 'zh'` mang nghĩa tiếng Anh khớp: cả hai không có mặt. (Gỡ vế `lang = 'zh'`: ca thứ nhất đỏ. Gỡ vế `gloss_lang`: ca thứ hai đỏ.) ⚠️ Thiếu một trong hai hàng thì ca xanh ở cả hai nhánh và không canh gì.
      - (f) Dấu: fixture có nghĩa `ăn` và nghĩa `an`. Truy vấn `ăn` ra riêng `ăn`; truy vấn `an` ra cả hai, nghĩa trùng khít `an` đứng trước. (Cho `ăn` đi qua `sense_fts_nd`.)
      - (g) Tệp v3: pinyin và Việt→Trung ra `OutdatedDictionary`, Anh→Việt vẫn ra hàng, không lỗi SQL nào. (Bỏ phép so phiên bản: ca đỏ bằng `no such column`.)
      - (h) Cờ `has_more`: 21 hàng khớp ra 20 hàng và `has_more = true`; đúng 20 hàng ra `false`. (Đổi lấy 20 thay vì 21.)
      - (i) Xem trước không ghi: đổi dòng chọn n lần không gọi `recordLookup`; Enter gọi đúng một lần với đúng đầu mục. (Đổi đường xem trước sang đường có ghi.)
      - (j) Phản hồi cũ và IME: hai truy vấn, phản hồi thứ nhất về sau thì không hiện; composition mở thì không có lời gọi IPC. (Bỏ phép so số thứ tự; bỏ cờ composition.)
      - (k) Gỡ `dict-vietphrase.db`: các nhóm còn lại vẫn có hàng (FR36). (Cho nhóm đọc cứng tên tệp đó.)
      - (l) Số đo NFR1 ở mục 9.
  12. **Đổi gì.**
      - AD-44 ①, AD-25, AD-27 và dòng `Tra cứu` của bảng Consistency nhận mỗi chỗ một dòng ghi chú cập nhật trỏ về đây. Map C3 và C10 thêm AD-69.
      - PRD: §3.2 nhận tra ngược Việt→Trung trên dữ liệu Trung→Việt, và một FR mới (FR161). Hai việc này thuộc lượt correct-course của John.
      - Giao diện của khung (dòng, nhóm, khung xem trước, nút "Tra từ") thuộc Sally; story thuộc Sofia.
  13. **Giới hạn chấp nhận.**
      - Gõ `nu` không ra `nǚ` (khoá `nv`): người gõ `ü` phải gõ `v` hoặc `u:`. Người gõ `nu` vẫn thấy `奴`, nên không rỗng, nhưng không thấy `女`.
      - Câu có dấu tiếng Việt mà mọi chữ đều nằm trong bảng dấu pinyin (ví dụ `chào`) vẫn chạy nhóm pinyin, vì `à` là một dấu thanh hợp lệ. Nhóm có thể ra hàng không liên quan; người dùng thấy nhãn nhóm và bỏ qua.
      - Bộ từ điển v3 trên máy người dùng mất hai nhóm tới khi họ cập nhật; không có đường nâng tự động ngoài release (AD-25).

- **Phương án bị loại:**
  - **Quét hoặc `LIKE` trên `reading`:** Prevents 2. Đo 0,37 s.
  - **Dựng bảng khoá pinyin trong RAM lúc khởi động (Ice chọn cột và chỉ mục, 2026-11-14):** thêm nguồn sự thật thứ hai cho một dữ kiện đã nằm trong dữ liệu, cùng lý do AD-44 ① loại sổ đăng ký tệp; và mỗi lần mở app trả giá dựng lại.
  - **Nâng `MINIMUM_SCHEMA_VERSION` lên 4:** tệp v3 bị từ chối cả lớp, mất cả Trung→Việt lẫn Anh→Việt chỉ vì thiếu một cột phụ. Ice chọn giữ 3 (plan, 2026-11-14).
  - **Lọc Việt→Trung chỉ bằng `gloss_lang`, hoặc chỉ bằng `lang`:** Prevents 5.
  - **Suy `gloss_lang` lúc dựng bằng cách nhận dạng chữ:** một bộ nhận dạng là một phụ thuộc và một nguồn sai số; khai trên `SourceMeta` rồi canh bằng mẫu dữ liệu (ca (b)) rẻ và kiểm được.
  - **Một danh sách phẳng, không nhóm (Ice chọn nhóm, 2026-11-14):** Prevents 10.
  - **Webview gửi riêng ba lời gọi, mỗi nhóm một lệnh:** webview phải biết nhóm nào chạy cho câu nào, tức phân loại ở TypeScript (Prevents 1).
  - **Tách âm tiết để dò pinyin:** range B-tree trên khoá nối liền dưới 1 ms, nhóm 0 mục thì ẩn; tách âm tiết thêm một bảng âm tiết phải giữ đồng bộ với dữ liệu mà không mua thêm kết quả nào.
  - **Xem trước bằng `LookupCharPopup`:** popup đó là bề mặt của Chế độ đọc và của "Tra riêng", có state riêng; mount nó trong bảng kéo theo hai đích ghim và hai đường đóng.

  → bằng chứng:
  - Đo 2026-11-14 trên `tools/dict-build/out/dict-core.db` (dict-v3, sqlite3 3.43.2, cache nóng, tải máy 4,2–6,5):
    - 247.354 mục mang pinyin trong cvdict (122.596) và cc-cedict (124.758); 90.160 khoá bỏ thanh khác nhau; quét mất 0,37 s.
    - Chuỗi `reading` bất thường: 14.219 hàng có `(`; 14.946 hàng có số thanh chữ mũ, 732 trong số đó không có ngoặc; 2.404 hàng `u:`; hai hàng có chữ sau `)`; 47 hàng `(` không đóng.
    - `sense_fts` cho `"ăn"` ra 3.142 hàng, `^"ăn"` ra 474; sau khi lọc `lang = 'zh'` và hai nguồn `vi` của lớp nền là 1.267 và 194, trong 0,02 s. `"người"` ra 17.629 hàng, 6.865 sau lọc, 0,03 s; `^"người"` ra 10.016 hàng, 2.655 sau lọc. `^"xin chào"` ra 6 hàng.
    - ⚠️ Các số này mới chỉ gồm `dict-core.db`; `dict-vietphrase.db` (679.302 nghĩa tiếng Việt) chưa đo. Ca (l) đo lại trên cả bốn tệp.
  - Mã đọc: `tools/dict-build/src/schema.rs:34` (`SCHEMA_VERSION = 3`), `:94` (`DICT_ENTRY_DDL`), `:171-189` (FTS); `src-tauri/src/core/dict/layer.rs` (`SUPPORTED_SCHEMA_VERSION`, `MINIMUM_SCHEMA_VERSION`, cảnh báo tệp v2); `core/dict/mod.rs` (`pick_route`, `pick_branch`, `priority_order`); `core/library/indexer.rs` (`classify_query`, `fold_diacritics_case_preserving`); `sense_fts` hiện chỉ được dict-build ghi, chưa có dòng nào của `src-tauri/src` đọc nó.
  - Quyết định của Ice 2026-11-14: ghi ở `plan-tra-tu-nhanh-trong-bang-mod-k.md` §Intent.

### AD-70 — Dịch một câu trả ba bản diễn đạt trong một lượt gọi; mỗi bản được nhận riêng theo chỉ số khối, Done mang danh sách cuối cùng, và đổi giữa các bản của cùng lượt không hỏi ghi đè khi Rust chứng minh ô chưa ai gõ

- **Binds:** C6. Các chỗ trong mã:
  - `core/ai/batch.rs`: hằng `SINGLE_VARIANTS = 3`, chỉ dẫn ba bản và `system_with_variant_format`, đặt cạnh `BLOCK_FORMAT_INSTRUCTION` mà không sửa nó. Hàm thuần đọc danh sách bản từ các khối của `BlockStream`.
  - `commands/aiprompt.rs`: `assemble_and_record_prompt_with_tm` chọn system của đường một câu; `AssembledPromptRecord` thêm `source_text`.
  - `commands/aitranslate.rs`: `run_translate_call`, `SingleRun`, `single_run_outcome_wire`, `AiTranslateOutcomeWire`, và hai vỏ `ai_translate_segment`, gửi lại.
  - `commands/segment/targets.rs`: `promote_ai_translation`, `promote_inner`. `core/segment/`: hàm thuần so bản cùng lượt, đứng cạnh `arbitrate` (AD-50 mục 4), không nhắc `store` hay `scope` (`segment_files_boundary.rs`, AD-1).
  - Frontend: `src/config/aitranslate.ts`, `src/config/segment.ts`, `src/aiTranslateState.ts`, `src/aiTranslateHandlers.ts`, `src/panels/AiTranslationPanel.vue`, `src/commands/index.ts`.
  - Không đổi: `BlockStream`, `BLOCK_FORMAT_INSTRUCTION`, `system_with_block_format`, `core/promptset/vars.rs`.
- **Prevents:**
  1. **Muốn so cách diễn đạt phải dịch lại, và lượt sau xoá lượt trước.** Ba lượt gọi riêng đắt hơn và cho bản giống nhau (xem Phương án bị loại).
  2. **Chữ ngoài khối hay khối `CONTEXT` lọt vào một trong ba thẻ.** Prevents 3 của AD-65 nhân ba chỗ vào: nếu mỗi thẻ đọc chữ thường thì chữ câu kề mô hình chép lại hiện thành một "bản".
  3. **Thiếu bản mà không ai biết.** Mô hình trả hai bản, hoặc hai bản trùng hệt, mà panel hiện như đủ. Đo cho thấy chỉ dẫn tiếng Việt vẫn có 1/30 lượt không đủ ba bản, nên trạng thái này có thật.
  4. **Một chỉ số hỏng kéo cả lượt đi theo.** Một khối 2 lặp hai lần mà bỏ luôn bản 1 và 3 là mất chữ đã trả tiền.
  5. **Hợp đồng định dạng của lô bị đổi.** `BLOCK_FORMAT_INSTRUCTION` đòi "một khối trả lời cho mỗi khối vào" và "không gộp, không bỏ"; gộp luật ba bản vào đó đổi từng byte prompt của lô, của Chương và của dịch nhanh (AD-64).
  6. **Hỏi ghi đè cho chữ người dùng chưa từng gõ.** Mỗi lần đổi bản đều bật câu hỏi, vì bản dịch đang ở ô là chữ nháp chưa ký và `segment_version` không giữ bản sao (AD-49 iii). Ngược lại, nới câu hỏi bằng một cờ do webview khai thì một chữ người dùng gõ vào ô bị ghi đè im lặng.
  7. **Webview phán ô có bị sửa hay không.** Đó là chuyện của AD-50 mục 5: mốc không đi qua IPC.
  8. **Đưa nhầm bản.** Bản 2 bị loại, các thẻ đánh số lại, lệnh "bản 2" đưa chữ của bản 3.
- **Rule:**

  1. **Một lượt gọi, ba khối.**
     - `ai_translate_segment` vẫn lập kế hoạch như một vùng chọn có đúng một câu và lắp prompt bằng `assemble_call_prompt` (AD-65 mục 5). Câu kề, Glossary và TM dùng chung cho cả ba bản. Không bản nào được bỏ thuật ngữ đã chốt.
     - Không gọi ba lượt. Không dùng tham số `n` của API. Không có nút "Dịch" thứ hai: mọi lượt dịch một câu đều ra ba bản.
     - Ba bản khác nhau tự do về từ ngữ và cấu trúc câu, cùng giữ sắc thái nguồn. Không có văn phong đặt tên.
     - Ba bản không được lưu vào `.atproj` hay TM. Chữ nằm ở dữ liệu phiên của panel (AD-21). Khi con trỏ rời câu, kết quả bị ẩn vì cũ và hiện lại khi con trỏ quay về, cho tới lượt dịch kế hoặc lúc đặt lại (`isAiTranslateResultStale`, `resetAiTranslate`).
  2. **Chỉ dẫn và system message của đường một câu.**
     - Chỉ dẫn ba bản là một hằng riêng trong `core/ai/batch.rs`. Nó viết bằng tiếng Việt, dạng mẫu nhiều dòng có ba cặp dấu `<<<SEGMENT 1` … `SEGMENT>>>` đến `3`, và dặn sáu điều: ba bản cùng nghĩa nhưng khác cách diễn đạt; giữ nguyên sắc thái nguồn; không viết gì ngoài các khối; khối `CONTEXT` chỉ để đọc, không dịch, không chép; cả ba bản viết hoàn toàn bằng tiếng Việt; mọi tên riêng và thuật ngữ được dịch giống nhau ở cả ba bản. Hai điều sau là điều kiện của kết quả 0/30 có chữ Hán trong lượt đo.
     - Lời chỉ dẫn chính xác thuộc về mã, và test hợp đồng ghim sáu tính chất trên, không ghim từng chữ.
     - System message của đường một câu là system đã phân giải (Work, Global, mặc định) cộng chỉ dẫn ba bản đứng sau, hoặc chỉ dẫn ba bản khi system trống. Nó thay `BLOCK_FORMAT_INSTRUCTION` ở đường này, không đứng cạnh nó: hai chỉ dẫn mâu thuẫn nhau ở "một khối cho mỗi khối vào".
     - `AssembledPromptRecord` thêm trường `source_text`: nguồn của câu đúng như lúc lắp, bắt buộc, không `Option`, không bao giờ lên dây. Lượt đầu và gửi lại tính `has_han` (mục 4) từ nguồn này, nên gửi lại dùng nguồn đã gửi chứ không phải nguồn hiện tại của câu.
     - Ghi chú ghi lại system đã gửi (FR71). Gửi lại (FR145) gửi đúng prompt và đúng system đã ghi, rồi đọc kết quả theo mục 3, 4. Bản ghi của `LastAssembledPromptState` luôn là bản ghi đường một câu, nên không cần một cờ phân biệt; bản ghi của lô ở `AiCallRecordsState` vẫn đọc theo AD-60.
     - Người dùng sửa system prompt (FR69) không làm mất chỉ dẫn này (cùng lý do AD-60 Prevents 7).
  3. **Đọc trả lời: mỗi bản nhận riêng.** `BlockStream` đọc mọi chỉ số như hôm nay; hàm đọc danh sách bản chạy trên các khối nó trả ra, theo thứ tự:
     - Chỉ số ngoài 1..=3 thì bị bỏ, và không tính vào phép đếm trùng. Chữ ngoài khối và khối `CONTEXT` bị bỏ (AD-65 Prevents 3).
     - Chỉ số trong 1..=3 xuất hiện từ hai lần trở lên, ở bất kỳ trạng thái đóng nào, thì cả hai lần bị bỏ (cùng luật AD-60 mục 7). Chỉ bản có chỉ số đó bị bỏ; các bản khác ở lại.
     - Khối bị `Superseded` thì bị bỏ. Khối đóng, hoặc chưa đóng khi luồng kết thúc (`StreamEnd`), được giữ nếu chữ khác rỗng; khối chưa đóng đó mang cờ ở mục 4. Đây là chỗ khác dịch lô và giữ đúng AD-65 mục 5: người dùng tự quyết đưa sang (FR72).
     - Chữ rỗng thì bị bỏ.
     - Hai bản có chữ giống hệt (sau cắt khoảng trắng hai đầu, so từng byte) thì giữ bản đứng trước trong luồng, bỏ bản sau.
     - Các bản còn lại giữ **chỉ số của mô hình**, không đánh số lại, và xếp theo chỉ số tăng dần. Bản 2 bị bỏ thì còn bản 1 và 3.
     - Không bản nào còn lại: kết quả là *thiếu kết quả AI* (`ai_translate.result_missing`), không có chữ nào hiện, gồm cả khi mô hình trả chữ trơn. Ít hơn ba: kết quả bình thường, panel nói "Nhận được N trên 3 bản" (N là số bản còn lại). Đó là trạng thái có tên, không phải lỗi.
  4. **Cờ theo từng bản.**
     - `has_han` tính riêng cho từng bản: chữ của bản có ký tự `core/dict::is_han` nhận *và* `source_text` của bản ghi prompt (mục 2) có ký tự đó (AD-60 mục 11). Nguồn không bao giờ vắng, nên không có ca "không rõ" lặng lẽ thành "không có chữ Hán". Cờ không loại bản nào.
     - `maybe_truncated` bật cho đúng **một** bản: bản còn lại có khối mở sau cùng trong luồng, khi luồng kết thúc giữa một khối hoặc khi `finish_reason` vắng mặt hay khác `"stop"`. Các bản khác không mang cờ. Cờ tính sau khi lọc ở mục 3, nên bản cuối bị bỏ vì trùng thì cờ chuyển sang bản đứng sau cùng trong số còn lại.
     - Huỷ được coi như `finish_reason` vắng mặt: bản có khối mở sau cùng mang cờ.
     - Hai cờ không chặn đưa sang Editor.
     - Cờ `maybe_truncated` cấp kết quả của AD-65 mục 5 bị thay bằng cờ từng bản: một sự thật, một chỗ.
  5. **Trên dây (AD-22: vẫn một Channel cho cả thao tác).**
     - Mảnh chữ không còn là chuỗi trần mà là `{ variant, text }`, với `variant` thuộc 1..=3. Mảnh của chỉ số khác, hoặc của lần mở thứ hai trở đi của cùng một chỉ số, không được gửi: webview không bao giờ thấy dấu khối hay chữ ngữ cảnh.
     - Chữ chảy trong lúc đọc chỉ để hiển thị (FR74). Nó chưa phải kết quả, và chưa được đưa sang Editor.
     - `AiTranslateOutcomeWire::Done { usage, variants }` với `variants` là danh sách cuối cùng của mục 3 và 4, mỗi phần tử `{ index, text, maybe_truncated, has_han }`. Cờ `maybe_truncated` ở cấp `Done` bị bỏ.
     - Khi nhận `Done`, webview **thay** chữ đã chảy bằng danh sách này. Bản đã chảy mà không có trong danh sách thì bị xoá. Không bản nào đưa sang được trước `Done`.
     - `Cancelled { variants }` mang danh sách tính cùng hàm đọc, với luồng dừng ở chỗ huỷ, nên chữ đã nhận (cả bản đang chảy) ở lại và đưa sang được như hôm nay.
     - Lỗi mạng giữa chừng là `Err` như hôm nay: chữ đã chảy ở lại trên màn, không đưa sang được, `role="alert"`.
     - Usage là của cả lượt: một dòng token và chi phí, bằng usage nhà cung cấp trả (FR76).
     - Không tự thử lại (AD-22). Không tự ghi vào Editor (FR72).
  6. **Đổi giữa các bản của cùng lượt: Rust so, trong transaction của lượt ghi.**
     - `promote_ai_translation` nhận thêm `sibling_texts: Option<Vec<String>>`, là chữ mọi bản của lượt đang hiện trên thẻ. Đưa sang kết quả lô, và mọi nơi gọi không có lượt một câu, gửi `None` và chạy đúng như hôm nay. Khi là `Some`, chữ cần đưa sang phải nằm trong danh sách, danh sách có 1..=3 phần tử và không phần tử rỗng. Vi phạm thì từ chối, không ghi byte nào.
     - Trong **cùng** `store.write` với lượt ghi, nơi `is_unsigned_draft` đang chạy, phép hỏi ghi đè bị bỏ qua khi và chỉ khi cả ba điều đúng: chữ đang lưu của ô bằng **từng byte** một phần tử của danh sách ("nguyên văn": một khoảng trắng thừa cũng là sửa); chữ đang lưu bằng `baseline_target_text` theo phép chuẩn hoá của AD-50 mục 4 (cắt khoảng trắng, NFC); `baseline_translation_origin` là *người khác dịch*. Bằng nhau từng byte chỉ hẹp hơn, nên lệch byte chỉ rơi về phép hỏi. Phép so là một hàm thuần ở `core/segment/` nhận (chữ đang lưu, `baseline_target_text`, `baseline_translation_origin`, danh sách bản) và trả `bool`; nó gọi `arbitrate` cho phần mốc. Việc đọc ba cột của ô nằm ở `commands/segment/targets.rs`, trong **cùng** closure `store.write` với lượt ghi, cạnh `is_unsigned_draft` (AD-50 mục 4: đọc mốc trong cùng giao dịch với lượt ghi nó phục vụ).
     - Thiếu một điều thì đi đúng phép hỏi `needs_confirmation` hiện có, chưa ghi byte nào. Sửa dù một chữ thì chữ đang lưu khác mọi bản và mốc, nên vẫn hỏi.
     - **Vì sao không mất chữ người dùng.** (a) Chữ bằng mốc là chữ chưa ai gõ từ lượt ghi không-phải-người-dùng gần nhất (AD-47 ①); gõ rồi hoàn tác về đúng mốc vẫn là "không sửa", như AD-31. (b) Mốc xuất xứ *người khác dịch* nghĩa là lượt ghi đó không phải của người dùng. (c) Chữ bằng một bản của lượt nghĩa là bản sao của nó đang nằm trên một thẻ. Danh sách đó do webview khai, nhưng một danh sách khai sai cũng chỉ bỏ qua được câu hỏi cho chữ mà (a) và (b) đã chứng minh không phải của người dùng. Người dùng tự gõ đúng chữ của một bản vào ô thì mốc khác chữ, nên vẫn hỏi.
     - ⚠️ **Cái mất, ghi ra:** bản sao ở thẻ là dữ liệu phiên (AD-21), không lên đĩa, và không phải bản sao `segment_version`. Chữ máy đang ở ô có thể mất nếu một lượt dịch kế hoặc lúc đặt lại panel xoá các thẻ trước khi người dùng cần lại bản đó. AD-49 iii coi đây là ngoại lệ có tên thứ ba, cùng khuôn AD-53 và AD-67, vì phép thử của iii là "cái sắp mất có bản sao ở đâu không" và cái sắp mất ở đây không phải chữ người dùng. Ice đã trả lời "Không hỏi nếu chưa sửa" ngày 2026-11-29.
     - Cờ `force` và nhánh xác nhận đang chờ (`ai.translate.confirm_promote`) giữ nguyên: chúng ghi chữ đã chọn và không quan tâm danh sách.
     - Đưa sang vẫn qua AD-47: ghi chữ, mốc, `translation_origin` = *người khác dịch* và `status` trong một lượt (AD-50 mục 3). Mỗi lần đưa chỉ một bản; thẻ khác còn nguyên trên màn.
  7. **Lệnh.**
     - Mỗi bản một command: `ai.translate.promote_variant_1`, `_2`, `_3`, không phím mặc định. Điểm chuột của chúng là `@click="dispatch('<id>')"` literal trên từng thẻ; vì Kiểm A và AD-62 mục 1 đòi literal, template viết ba dòng, không `v-for` ghép id.
     - Command của một bản không có trong danh sách thì không làm gì (thẻ đó không tồn tại).
     - `ai.translate.promote` giữ `Mod+Shift+Enter` và đưa **bản đầu tiên còn lại**. Kết quả lô mới hơn vẫn thắng như hôm nay. Nút `data-ai-translate-promote` ở thanh tác vụ giữ nguyên và vẫn `dispatch('ai.translate.promote')`: đó cũng là điểm chuột để đưa kết quả **lô** của câu ở con trỏ sang Editor (`promoteAiTranslate`, `canPromoteAiTranslate`). Command này không khai `pointer`.
  8. **Test canh.** Mọi ca đi qua cổng nghe cục bộ với khung viết tay, trừ khi ghi khác. Mỗi ca đỏ có phép GỠ thật trong ngoặc, giữ nguyên chữ ký hàm:
     - (a) Ba khối đóng ⇒ `Done.variants` có ba bản theo thứ tự, đúng một usage cho cả lượt. (Đưa lại lọc `index == 1` ở bộ đọc.)
     - (b) Khối 2 xuất hiện hai lần ⇒ chỉ bản 2 bị bỏ, bản 1 và 3 còn. (Gỡ phép kiểm trùng.)
     - (c) Khối 4 và khối 0 ⇒ bị bỏ; một khối `CONTEXT` mô hình chép lại không thành bản. (Nhận mọi chỉ số từ 1 trở lên.)
     - (d) Mọi khối rỗng, hoặc chữ trơn không có khối ⇒ `ai_translate.result_missing`, không chữ nào qua Channel. (Gỡ phép kiểm không còn bản nào.)
     - (e) Hai bản chữ giống hệt ⇒ giữ bản trước, "Nhận được 2 trên 3". (Gỡ bước gộp.)
     - (f) Luồng dừng giữa khối 3 ⇒ cả ba bản còn, chỉ bản 3 mang `maybe_truncated`. `finish_reason: length` khi cả ba khối đóng ⇒ chỉ bản có khối sau cùng mang cờ. (Đặt cờ lên mọi bản, hoặc không bản nào.)
     - (g) Nguồn có chữ Hán, bản 2 còn chữ Hán, bản 1 và 3 không ⇒ chỉ bản 2 mang `has_han`. (Tính cờ trên cả trả lời.)
     - (h) Huỷ khi bản 1 đã đóng và bản 2 đang chảy ⇒ `Cancelled` mang cả hai, bản 2 mang `maybe_truncated`. (Trả `Cancelled` không danh sách.)
     - (i) Mảnh chữ mang `variant`; mảnh của khối 4 và của lần mở khối 2 lần hai không đi qua Channel; chữ đã chảy bị thay bằng `Done.variants`. (Gửi mảnh không số, hoặc gửi mọi chỉ số.)
     - (j) System của đường một câu là system đã phân giải cộng chỉ dẫn ba bản, không chứa chữ của `BLOCK_FORMAT_INSTRUCTION`; bản ghi prompt mang đúng system đó, và gửi lại gửi nguyên văn. System trống ⇒ chỉ dẫn là toàn bộ. (Cho đường một câu gọi `system_with_block_format`.)
     - (k) Prompt và system của lô, của cả Chương, của thử lại, của dịch nhanh và của Proofreader giống từng byte một bản chụp trước thay đổi. (Gộp luật ba bản vào `BLOCK_FORMAT_INSTRUCTION`.)
     - (l) Yêu cầu gửi đi không có khoá `n`. Danh sách tên mượn từ `core::ai::batch` ở `ai_boundary` được cập nhật đúng.
     - (m) Đưa bản 1 sang rồi đưa bản 2 ⇒ ghi ngay, không hỏi, `needs_confirmation` sai. (Gỡ nhánh bỏ qua trong `promote_inner`.)
     - (n) Hàm thuần: bằng từng byte một bản + mốc khớp + xuất xứ *người khác dịch* ⇒ `true`; lệch một byte, mốc khác chữ, xuất xứ rỗng hoặc *tôi dịch* ⇒ `false`; xuất xứ ngoài tập ⇒ `false`. Qua `promote_inner`: ô đã sửa một chữ rồi đưa bản 2 ⇒ hỏi, chưa ghi byte nào. Ô đúng chữ bản 2 nhưng người dùng gõ tay (mốc khác) ⇒ hỏi. (Gỡ điều kiện `baseline_target_text`, ca thứ hai đỏ.)
     - (o) Chữ cần đưa không có trong `sibling_texts`, danh sách 4 phần tử, hoặc có phần tử rỗng ⇒ từ chối, không ghi. `None` ⇒ chạy đúng như trước, kể cả đưa kết quả lô. Ô chỉ lệch bản đúng một khoảng trắng ⇒ hỏi. (Gỡ phép kiểm danh sách; so bằng sau chuẩn hoá.)
     - (o2) Gửi lại sau khi nguồn của câu đã đổi ⇒ `has_han` tính từ `source_text` của bản ghi, không từ nguồn hiện tại. (Đọc nguồn hiện tại.)
     - (p) Ba cột được đọc trong closure `store.write` của chính lượt ghi: một lượt flush đã xong trước closure làm chữ khác mốc ⇒ hỏi, chưa ghi. Phép GỠ: chuyển phần đọc ba cột ra một `store.read` đứng trước `store.write`. Ca chỉ đỏ nếu story dựng được một chỗ chen (flush giữa đọc và ghi); chưa dựng được thì story khai (p) chỉ là ca cấu trúc và ghi nợ có chủ.
     - (q) `check:commands` Kiểm M xanh với ba command mới; `dispatch('ai.translate.promote_variant_n')` literal có mặt ba lần trong panel và `ai.translate.promote` vẫn có điểm chuột ở nút `data-ai-translate-promote`, không khai `pointer`. Đưa kết quả lô qua nút đó vẫn chạy. `Mod+Shift+Enter` đưa bản đầu tiên còn lại, và kết quả lô mới hơn vẫn thắng.
     - (r) Gửi lại ở đường một câu ⇒ đọc ba bản như lượt đầu.
     - (s) Ca e2e dựng panel thật: ba thẻ, đưa thẻ 2, hai thẻ kia còn.
  9. **Đổi gì, không đổi gì.**
     - Đổi: AD-65 mục 5 (🔵 trỏ về đây), AD-60 mục 12, và AD-49 iii (ngoại lệ thứ ba). Dòng `Gọi AI` của bảng Consistency và AD-14 vẫn đúng, nên không sửa.
     - Không đổi: `BlockStream`; `BLOCK_FORMAT_INSTRUCTION` và mọi prompt của lô, Chương, thử lại, dịch nhanh (AD-64), Proofreader; bộ ba biến prompt; AD-22; AD-47 (đường đưa sang Editor); AD-50 (mốc vẫn không qua IPC, webview chỉ khai danh sách bản của lượt). `AssembledPromptRecord` chỉ thêm `source_text`; các trường khác và hình dạng `AssembledPromptWire` giữ nguyên.
     - PRD: thêm FR162 và 🔵 ở FR72/FR73 thuộc lượt correct-course của John.
- **Phương án bị loại:**
  - **Ba lượt gọi riêng:** đo ngày 2026-11-29 với `gemini-3.5-flash-lite`, câu Trung thật của một Tác phẩm kèm 3 câu kề, bộ prompt rút gọn không Glossary hay TM, 160 lượt. Một lượt ba khối: 480 token vào, 226 ra. Ba lượt riêng: 1.188 vào, 229 ra, tức token vào gấp 2,5 lần mà token ra gần bằng nhau. 2/10 câu có hai bản trùng hệt; độ giống từ trung bình 0,81, so với khoảng 0,42 của một lượt. Giới hạn: một mô hình, một Tác phẩm, 10 câu nguồn, nhiệt độ mặc định; chưa đo khi có Glossary và TM, nên tỉ số token ở cấu hình thật chưa biết. Ice chọn một lượt ngày 2026-11-29.
  - **Tham số `n` của API:** Ice loại vì nhà cung cấp tương thích OpenAI không hỗ trợ đồng đều. Chưa đo trên nhà cung cấp nào, và nó không cho bộ đọc khối một ranh giới nào để canh.
  - **Chỉ dẫn bằng tiếng Anh:** cùng lượt đo. Dạng liệt kê một dòng: mô hình chép cả dấu phẩy, 2/10 đúng định dạng; dạng mẫu nhiều dòng 9/10 đến 10/10. Bản diễn đạt lại bằng chữ Hán xuất hiện 1/10 lượt tự do và 18/30 lượt ba văn phong. Chỉ dẫn tiếng Việt, tự do: 29/30 đủ ba bản, 0/30 có chữ Hán. Giới hạn: một mô hình, 10 câu nguồn, 30 lượt là 10 câu nhân 3.
  - **Ba văn phong đặt tên:** tiếng Việt, 10/10 đủ ba bản, 1/10 có chữ Hán; bản "văn chương" thêm sắc thái nguồn không có ("tội ác", "kẻ ngoại quốc"), trái ý Ice là giữ sắc thái. Giới hạn: 10 câu, một mô hình. Ice chọn khác nhau tự do ngày 2026-11-29.
  - **Gộp luật ba bản vào `BLOCK_FORMAT_INSTRUCTION`:** Prevents 5.
  - **Đánh số lại các bản còn lại 1..N:** Prevents 8.
  - **Webview khai "ô chưa sửa" bằng một cờ:** Prevents 7. Phép so ở Rust, trong transaction, là chỗ duy nhất đọc được mốc.
  - **Giữ lại câu hỏi ghi đè cho mọi lần đổi bản:** Ice loại ngày 2026-11-29, vì chữ ở ô là bản mà chính lượt đó đã ghi.

  → bằng chứng:
  - Ý định đã ký và số đo: `plan-dich-mot-cau-ra-ba-ban.md` (khối frozen, §Design Notes).
  - Mã đọc ở `98a0e83f`: `src-tauri/src/commands/aitranslate.rs` (`run_translate_call`, `single_run_outcome_wire`), `src-tauri/src/commands/segment/targets.rs` (`promote_inner`, `is_unsigned_draft`, `write_non_user_target`), `src-tauri/src/core/ai/batch.rs` (`BLOCK_FORMAT_INSTRUCTION`, `BlockEnd`).

### AD-71 — Thứ tự ưu tiên giữa các nguồn từ điển là tường minh: mỗi tệp gỡ rời mang hạng của nó trong dữ liệu làm mặc định, thứ tự người dùng kéo thả ghi đè, và cùng một thứ tự quyết cả cuộc đua âm Hán Việt lẫn thứ tự hiển thị

- **Binds:** C3, C10. Các chỗ trong mã:
  - `tools/dict-build/src/build.rs`: `DETACHABLE_LAYERS` mang thêm hạng `priority` cho mỗi lớp; lượt dựng ghi `dict_meta('priority')` vào tệp của lớp đó. Hạng chỉ sống ở bảng này.
  - `src-tauri/src/core/dict/layer.rs`: `order_key` đọc hạng từ `dict_meta` thay vì chỉ dựa vào mã.
  - `src-tauri/src/core/dict/mod.rs`: `priority_order` và tầng gom âm Hán Việt nhận thứ tự người dùng (`order` từ `commands/dict.rs::source_order`), cùng nguồn mà `order_by_user` đang dùng cho nhóm bản ghi.
  - Không đổi: đường ghi `dict_sources_order` và menu Nguồn của webview (Ice chốt 2026-12-01: không thêm dòng giải thích).
- **Prevents:**
  1. **Mã chữ cái quyết âm Hán Việt.** Thêm lớp `dao-duy-anh` làm âm riêng của sách (dá 駕, phiền 繁) đè âm Thiều Chửu cho mọi chữ đơn, chỉ vì `d` đứng trước `t`. Thứ tự sai im lặng vào đúng ngày một lớp được thêm hay đổi tên.
  2. **Hai thứ tự khác nhau cho cùng một câu hỏi "nguồn nào trước".** Hôm nay menu Nguồn xếp nhóm bản ghi theo thứ tự người dùng, còn tab Hán Việt chọn âm theo chữ cái: người dùng kéo Trần Văn Chánh lên đầu mà âm vẫn của Thiều Chửu.
  3. **Viết cứng tên lớp vào runtime để sửa thứ tự.** `dict_boundary.rs` cấm; thứ tự phải đến từ dữ liệu hoặc từ người dùng.
- **Rule:**
  1. **Hạng mặc định nằm trong dữ liệu.** Mỗi tệp gỡ rời mang `dict_meta('priority')`, một số nguyên, nhỏ hơn là ưu tiên hơn. `dict-build` ghi nó từ `DETACHABLE_LAYERS`; không chỗ nào khác giữ giá trị này. Mặc định (Ice chốt 2026-12-01): `thieu-chuu` 10 · `dao-duy-anh` 20 · `tran-van-chanh` 30 · `vietphrase` 40. Hạng cách nhau 10 để chèn lớp sau mà không đánh số lại.
  2. **Thứ tự mặc định giữa các tệp** = (hạng tăng dần, rồi mã lớp, rồi đường dẫn). Tệp không có khoá `priority` (tệp dựng trước AD này) đứng sau mọi tệp có khoá, giữa chúng theo mã — tra cứu không gãy khi người dùng còn một tệp cũ.
  3. **Lớp nền đứng cuối theo mặc định** trong cuộc đua âm Hán Việt, như luật cũ của `priority_order`: nó là chỗ FR36 rơi về khi mọi lớp gỡ rời bị xoá, không phải nguồn được chọn trước.
  4. **Thứ tự người dùng ghi đè, theo mã nguồn.** Mã nào có trong `dict_sources_order` xếp theo vị trí của nó trong danh sách đó, trước mọi mã không có; phần còn lại giữ thứ tự mặc định của mục 2–3. Áp cho mọi nguồn, kể cả nguồn của lớp nền: menu Nguồn xếp thế nào, âm Hán Việt thắng theo đúng thế ấy.
  5. **Một thứ tự cho mọi chỗ cần "nguồn nào trước"**: cuộc đua âm Hán Việt (hàng đầu tiên thắng, như cũ), thứ tự nhóm bản ghi trong Panel Lookup và tra nhanh, bảng ghi công. Không chỗ nào được tự sắp lại theo luật riêng.
  6. **Không đổi:** nguồn đang tắt vẫn bị bỏ trước cuộc đua, nên ký tự rơi về nguồn kế (Story 1.19). Gỡ một lớp vẫn là xoá một tệp (AD-10); một khoảng trống trong dãy hạng là bình thường. Không bước hợp nhất nào giữa nguồn (AD-19). `dict_meta` thêm một khoá, lược đồ bảng không đổi.
- **Hệ quả:** cả bốn tệp gỡ rời phải dựng lại để mang khoá `priority`, nên sha256 của chúng đổi trong bản `dict-v5`. Bản này vốn đã phải phát hành để thêm lớp `dao-duy-anh`. `dict-core.db` không cần khoá này.
- **Phương án bị loại:**
  - **Chỉ theo thứ tự người dùng (không hạng trong dữ liệu):** khi người dùng chưa sắp, mặc định vẫn là chữ cái — Prevents 1 xảy ra ngay với mọi bản cài mới.
  - **Chỉ hạng trong dữ liệu:** muốn đổi thứ tự phải dựng lại tệp, và Prevents 2 còn nguyên vì thứ tự kéo thả không chạm tới âm.
  - **Chỉ ghi âm Hán Việt cho từ ghép của `dao-duy-anh`:** chữa triệu chứng cho một lớp, để luật chữ cái lại cho lớp sau; Ice loại ngày 2026-12-01.

  → bằng chứng:
  - Dữ kiện mã và ràng buộc: `ad-brief-thu-tu-uu-tien-lop-tu-dien/facts.md`.
  - Ý định đã ký: `plan-lop-go-roi-dao-duy-anh.md` (khối frozen, Decisions 2026-12-01).
  - Mã đọc ở `11aeaa480fd4ab9057888436b5b046df629795a0`: `src-tauri/src/core/dict/layer.rs` (`order_key`), `src-tauri/src/core/dict/mod.rs` (`priority_order`, tầng gom âm Hán Việt), `src-tauri/src/commands/dict.rs` (`source_order`, `order_by_user`), `src-tauri/src/core/scope/store.rs` (`KEY_DICT_ORDER`).

### AD-72 — "Đã cấu hình" là câu hỏi *có mục khoá hay không*, hỏi bằng `search` của `keyring-core`, không bao giờ đọc bí mật

- **Binds:** C6. Các chỗ trong mã:
  - `src-tauri/src/core/aiconfig/keychain.rs`: `configured_account` (và `configured`) đổi từ `get_password` sang `keyring_core::Entry::search` với spec `service` + `user`. `read`, `set`, `delete` không đổi, vẫn qua `keyring::Entry`.
  - `src-tauri/Cargo.toml`: `keyring-core = "=1.0.0"` chuyển từ `[dev-dependencies]` sang `[dependencies]`, 0 gói mới vào `Cargo.lock`.
  - `src-tauri/tests/aiconfig_contract.rs`: `keyring_core::mock::Store::search` trả mọi credential đã từng dựng cho cặp (service, user), kể cả khi đã xoá khoá, và bỏ qua lỗi tiêm bằng `set_error` (`mock.rs:274`). Test lắp một kho bọc quanh mock: `search` chỉ giữ credential còn khoá và chuyển lỗi tiêm thành lỗi của search, như kho thật chỉ liệt kê mục có thật.
  - Không đổi: vỏ `ai_config_get` dò keychain trước khi lấy khoá `OpenWorkState`; `key_configured: Option<bool>` qua IPC giữ hình dạng.
- **Prevents:**
  1. **Đọc bí mật chỉ để trả một bit.** `get_password` là lượt đọc dữ liệu, nên macOS soát ACL của mục theo danh tính mã. Binary khác danh tính với binary đã tạo mục (mỗi lần dựng lại bản debug) chờ 2,12–2,23 s rồi nhận -128 "User canceled the operation", và lượt `ai_config_get` đầu tiên sau khi mở Tác phẩm chậm đúng bấy nhiêu.
  2. **"Chưa rõ" giả.** Cùng lỗi đó làm `key_configured` thành `None` dù khoá có trong keychain.
  3. **Mã riêng từng nền tảng chạy song song với kho của `keyring`.** Gọi thẳng `security-framework` phải tự chép lựa chọn keychain (miền User) của `apple-native-keyring-store`, và trôi lặng lẽ khi `keyring` đổi kho.
- **Rule:**
  1. **Nghĩa của "đã cấu hình"** (Ice chốt 2026-12-06): keychain có mục mang đúng `service` = `KEYCHAIN_SERVICE` và `account` của `KeyAccount`. Có mục nhưng không đọc được vẫn là đã cấu hình; lỗi đọc lộ ra ở lượt gọi AI, qua đường lỗi keychain hiện có.
     🔵 2026-12-07: Rule 1 và Rule 4 xét cả service cũ `com.auratranslate.desktop` khi service mới không có mục (AD-73 Rule 4).
  2. **Phép kiểm không bao giờ đọc dữ liệu của mục.** Đường này chỉ gọi `keyring_core::Entry::search`; không `get_password`, không `get_secret`, không lượt đọc dữ liệu nào khác.
  3. **Kho thật được lắp trước lượt search.** `search` dùng kho mặc định của tiến trình, mà kho thật chỉ được lắp bởi `LazyLock` của lượt `keyring::Entry::new` đầu tiên (`keyring-4.1.6/src/v1.rs:108-121`). Phép kiểm dựng `keyring::Entry` trước rồi mới search. Không có kho (`NoDefaultStore`) là lỗi keychain, không bao giờ là `false`.
  4. **Ánh xạ kết quả:** một mục trở lên là `Ok(true)`; danh sách rỗng là `Ok(false)`; lỗi khác (trừ `NotSupportedByStore`, mục 5) là `Err(KeychainUnavailable)` như cũ, ghi log qua `log_keyring_error`.
  5. **Kho không hỗ trợ search thì quay về `get_password`.** Trait `CredentialStoreApi` của `keyring-core` mặc định trả `NotSupportedByStore` (`keyring-core-1.0.0/src/api.rs:220`). Kho Windows và Secret Service chưa được đọc nguồn trên máy macOS; đường quay về giữ hành vi cũ ở đó cho tới khi có lượt kiểm trên Windows (`B7`).
     🔵 2026-12-06: đọc nguồn đã tải thì spec của `search` khác theo kho: `windows-native-keyring-store` 1.1.0 chỉ nhận khoá `pattern` (khoá khác trả `Invalid("unknown key")`, tức "chưa rõ" giả), `zbus-secret-service-keyring-store` 1.0.0 gắn tài khoản vào thuộc tính `username` (spec `user` trả rỗng, tức "chưa cấu hình" giả). Phép kiểm bằng search chỉ chạy trên macOS (`cfg(target_os = "macos")`); Windows và Linux đọc khoá như trước AD này.
  6. **Không đổi:** khoá không đi qua IPC (AD-29); `read`, `set`, `delete` vẫn qua crate `keyring`; `keyring-core` chỉ được gọi cho `search` và cho `mock::Store` của test.
- **Hệ quả:** `keyring-core` thành phụ thuộc production, đảo §Never của spec 4.3 ("production không khai tên nó"); hàng Stack sửa theo. Khoá hỏng hay bị macOS chặn không còn lộ ra lúc mở Tác phẩm, chỉ ở lượt gọi AI đầu tiên.
- **Phương án bị loại:**
  - **Gọi thẳng `security-framework` trên macOS** (cold 12,2–12,9 ms, đo cùng điều kiện): nhanh hơn ~6 ms nhưng mắc Prevents 3, thêm một hàng Stack, và nhánh đó đi vòng qua kho mock nên `cargo test` trên macOS hỏi keychain thật của máy. Ice loại 2026-12-06.
  - **Không sửa mã** (chỉ bản debug dựng lại mới chậm): để nguyên Prevents 2. Bản phát hành chưa có `signingIdentity`, nên một lượt cập nhật có thể chịu cùng lỗi; chưa đo.
  - **Dò trước lúc khởi động rồi nhớ kết quả:** vẫn đọc bí mật, chỉ dời 2 s sang luồng nền, và giữ kết quả cũ khi người dùng đổi khoá ngoài app. Ice không chọn.

  → bằng chứng:
  - Ý định đã ký: `plan-ai-config-get-cho-keychain.md` (khối frozen).
  - Đo (macOS, bản debug của app qua `e2e/measure/continue-translation-cold.e2e.mjs`): `keychain::configured()` 2,12–2,23 s, `PlatformFailure` -128.
  - Đo (macOS, crate tạm ký ad-hoc, mục thật `com.auratranslate.desktop`/`ai_provider_api_key` do binary khác tạo, 3 lượt): `keyring_core::Entry::search` cold 17,8–18,5 ms, các lượt sau ~0,3 ms; `security-framework` trực tiếp cold 12,2–12,9 ms; không lượt nào bật hộp thoại; account không tồn tại trả rỗng.
  - Mã đọc ở `b43cac15ddc13da9432ef86a2bcec1dedc5cb529`: `src-tauri/src/core/aiconfig/keychain.rs` (`configured_account`), `src-tauri/src/commands/aiconfig.rs` (`ai_config_get`). Nguồn đã tải: `keyring-core-1.0.0/src/lib.rs:182` (`Entry::search`), `src/mock.rs:274`, `apple-native-keyring-store-1.0.1/src/keychain.rs:251-286` (search chỉ `load_attributes`).

### AD-73 — Định danh là `com.ztavi.thoixao`; dữ liệu mang định danh cũ được đưa sang một lần, theo một thứ tự cố định lúc khởi động, và không bao giờ để người dùng thấy một kho rỗng thay cho kho cũ

- **Binds:** C1, C6, C10 và vỏ khởi động `lib.rs`. Các chỗ trong mã:
  - `src-tauri/tauri.conf.json` `identifier`: `com.auratranslate.desktop` → `com.ztavi.thoixao` (Ice chốt 2026-12-07, đảo ngược tên miền `thoixao.ztavi.com`). Kéo theo thư mục `$APPDATA`, `CFBundleIdentifier`, thư mục WebKit/WebView2, và `System.AppUserModel.ID` của lối tắt Windows (`wix/main.wxs:207`, `{{bundle_id}}`).
  - `src-tauri/src/core/aiconfig/keychain.rs` `KEYCHAIN_SERVICE` → `com.ztavi.thoixao`; service cũ thành hằng `LEGACY_KEYCHAIN_SERVICE`.
  - `src-tauri/src/commands/project/mod.rs` `DOCUMENTS_SUBFOLDER`: `AuraTranslate` → `ThoiXao`; tên cũ thành hằng riêng.
  - `src/config/shortcutsState.ts` `FILE_FORMAT`: `auratranslate-shortcuts` → `thoixao-shortcuts`, không nhận chuỗi cũ (Ice 2026-12-07: chưa tệp phím tắt nào được xuất).
  - `src-tauri/Cargo.toml` `package.name` `auratranslate` → `thoixao` (kéo theo `[lib] name`, tên binary, `CFBundleExecutable`, tên exe trong MSI). `upgradeCode` đã ghim (`tauri.conf.json`, `wix`) nên MSI vẫn nâng cấp tại chỗ.
  - Đổi cơ học không dính dữ liệu (danh sách ở brief §2) nằm trong cùng story, không thuộc AD này.
- **Prevents:**
  1. **Người dùng cũ mở bản mới thấy app trống.** Đổi thẳng `identifier` làm `app_data_dir()` trỏ thư mục mới rỗng: `global.db` (cấu hình, Glossary chung, mục đã ghim, `library_orphan`) và `quick-translation.db` biến mất mà không có lỗi nào. Đây là lớp lỗi *im lặng rỗng*.
  2. **Mọi Tác phẩm thành mồ côi.** Đổi thẳng `DOCUMENTS_SUBFOLDER` làm `resolve_library_root` trả một gốc không tồn tại, và `Indexer::rebuild` đi nhánh `mark_all_orphaned_for_missing_root`.
  3. **"Chưa cấu hình" giả cho khoá API.** Đổi thẳng service keychain làm `search`/`get_password` không thấy mục cũ.
  4. **Thứ tự lệch giữa hai builder.** Nếu đổi tên thư mục Library chạy sau lượt `rebuild` đầu tiên, hoặc chép `$APPDATA` chạy sau `open_global_store`, kết quả là Prevents 1 hoặc 2 dù mỗi mảnh đều đúng.
  5. **Bản cũ còn cài mất dữ liệu.** Ice chọn chép (không dời) để `AuraTranslate.app` cũ, nếu còn, vẫn mở được kho của nó.
- **Rule:**
  1. **Thứ tự khởi động cố định trong `setup()`:** (a) di trú `$APPDATA` → (b) `open_global_store` → (c) đổi tên thư mục Library mặc định → (d) `open_library_index` (lượt `rebuild` đầu) → (e) `open_quick_translation`. (a) và (c) không có `AppHandle` nào khác chạy song song. Móc e2e (`data_dir_override`, `library_root_override`, AD-45) đặt thì bỏ qua (a) hay (c) tương ứng.
  2. **Di trú `$APPDATA` (Ice ký: chép, không dời).** Thư mục cũ là `data_dir()/com.auratranslate.desktop`, tính bằng cùng `data_dir()` mà Tauri dùng cho `app_data_dir()`, không ghép chuỗi tay.
     - Chép khi và chỉ khi thư mục mới **không** có `global.db` và thư mục cũ **có** `global.db`. Thư mục mới đã có `global.db` thì không chép, không hỏi, không đọc thư mục cũ.
     - Tệp SQLite (`global.db`, `quick-translation.db`) được chép bằng ảnh nhất quán của SQLite (`VACUUM INTO` hoặc backup API) qua kết nối **chỉ đọc**, không bao giờ qua `Store::open`: `Store::open` chạy migration (AD-30) và sẽ nâng lược đồ kho của bản cũ. Không chép tệp `-wal`/`-shm` rời: bản cũ có thể đang chạy. Các tệp `global.db.bak-v*` chép nguyên byte.
     - `library-index.db` **không** chép: nó dẫn xuất (AD-8), lượt `rebuild` (d) dựng lại. Thư mục WebKit/WebView2, `~/Library/Caches/<id>` và plist `NSUserDefaults` không chép (Hệ quả, số đo).
     - Chép vào thư mục tạm cạnh đích rồi đổi tên một lần thành thư mục mới; thư mục mới đã tồn tại (không có `global.db`) thì chuyển từng tệp vào, `global.db` sau cùng, vì sự có mặt của nó là dấu "đã xong". Thư mục tạm còn sót từ lượt trước bị xoá và chép lại. Không bao giờ có một `global.db` mới chép dở.
     - Chép thất bại ⇒ lượt chạy này dùng **thư mục cũ** làm thư mục dữ liệu (một dòng log), lần mở sau thử lại. Không bao giờ mở một `global.db` mới rỗng khi thư mục cũ có `global.db`.
     - Thư mục cũ không bị sửa, không bị xoá.
  3. **Đổi tên thư mục Library mặc định (Ice ký: đổi tên).** Chỉ áp cho gốc **mặc định**: `resolve_configured_library_root` trả giá trị (người dùng đã chọn, kể cả chọn đúng `~/Documents/AuraTranslate`) thì không đụng thư mục nào.
     - Cũ tồn tại, mới chưa có ⇒ `fs::rename` cũ thành mới (cùng ổ đĩa, một thao tác).
     - Cả hai tồn tại và thư mục mới rỗng hoàn toàn ⇒ xoá thư mục mới rỗng rồi đổi tên như trên. Cả hai tồn tại và thư mục mới có nội dung ⇒ không đổi tên, gốc là thư mục mới, một dòng log; thư mục cũ để nguyên.
     - Đổi tên thất bại (Windows: một tệp bên trong đang mở bởi bản cũ) ⇒ không lỗi ra người dùng, lần mở sau thử lại.
     - `default_library_root` từ đây trả: thư mục mới nếu tồn tại, ngược lại thư mục cũ nếu tồn tại, ngược lại thư mục mới. Nhờ vậy đổi tên thất bại không bao giờ đưa `rebuild` vào nhánh gốc vắng mặt.
     - Không ghi `library_root` vào cấu hình: gốc mặc định vẫn là *chưa cấu hình*.
  4. **Keychain (Ice ký: chuyển sang service mới; chuyển lười, ở lượt đọc khoá).**
     - `read`: đọc service mới; không có mục ⇒ đọc service cũ; đọc được ⇒ ghi sang service mới, đọc lại thành công rồi mới xoá mục cũ, trả khoá. Đọc service cũ lỗi (người dùng từ chối hộp thoại quyền) ⇒ lỗi keychain qua đường hiện có, không ghi, không xoá gì, lần đọc sau thử lại. Ghi mới hay xoá cũ thất bại chỉ ghi log (`log_keyring_error`) và vẫn trả khoá đã đọc.
     - "Đã cấu hình" (AD-72): trên macOS, `search` service mới, rỗng thì `search` service cũ; vẫn không đọc bí mật (AD-72 Rule 2). Trên Windows/Linux (AD-72 Rule 5): đọc service mới, không có thì đọc service cũ, không chuyển ở đây.
     - `set` ghi service mới. `delete` xoá **cả hai** service; thiếu một bên không phải lỗi. Không như vậy thì mục cũ còn sót làm "đã cấu hình" trả `true` sau khi người dùng đã xoá khoá.
     - Không lượt keychain nào chạy lúc khởi động.
  5. **Đường di trú sống vô thời hạn.** Không có số liệu ai còn bản cũ (34 lượt tải bản cài, đo 2026-12-07, không telemetry), nên ba hằng tên cũ và ba nhánh trên không có hạn gỡ. Gỡ chúng là một AD mới.
  6. **Giữ nguyên:** văn bản giấy phép trong `tools/dict-build/assets/licenses/*.txt` (`include_str!` vào `.db`, Ice ký: không đăng `dict-v6`, sửa ở lần dựng từ điển sau); chuỗi `AuraTranslate.exe.app.x64` làm đầu vào UUID `upgradeCode`; các sự thật lịch sử liệt kê ở brief §2.
  7. **Ngoại lệ có tên của AD-23.** Hai đường đọc ngoài scope tĩnh, chỉ cho Rule 2 và Rule 3: thư mục `$APPDATA` cũ (đọc) và `~/Documents/AuraTranslate` (đổi tên). Không đường mã nào khác chạm chúng.
- **Hệ quả:**
  - Ai còn `AuraTranslate.app` cũ (máy Ice: bản 1.2.0 ở `/Applications`, bundle id cũ) sẽ có hai kho tách rời từ lần mở bản mới đầu tiên; thay đổi ở bản cũ sau đó không sang bản mới. Đổi tên thư mục Library thì không tách: bản cũ, nếu mở lại, thấy gốc mặc định của nó vắng mặt và đánh dấu mồ côi trong kho riêng của nó.
  - macOS coi bản mới là app khác: Gatekeeper hỏi lại lần mở đầu (bản chưa ký vốn đã vậy ở mỗi lượt tải), trạng thái hộp thoại mở tệp trong plist cũ mất.
  - Windows: lối tắt Start menu mang AppUserModelID mới; ghim taskbar cũ có thể không nhận bản mới (`B7`).
  - Tiến trình đổi tên thành `thoixao`: `e2e/wdio.conf.mjs`, `ci.yml`, `check-scope*.mjs` đổi cùng story.
- **Phương án bị loại:**
  - **Dời `$APPDATA` thay vì chép:** không để lại đường lui cho bản cũ còn cài. Ice loại 2026-12-07.
  - **Giữ service keychain cũ mãi:** người dùng không thấy tên service, nhưng hằng `KEYCHAIN_SERVICE` khác `identifier` mãi mãi. Ice loại.
  - **Chuyển khoá lúc khởi động:** đường đọc chỉ biết một service, nhưng người có khoá gặp hộp thoại quyền macOS ngay khi mở app, trước khi biết nó để làm gì. Ice chọn chuyển lười 2026-12-07.
  - **Giữ `~/Documents/AuraTranslate` cho người đã có thư viện, chỉ đổi mặc định cho cài mới:** hai giá trị mặc định cùng sống, mỗi máy một kiểu. Ice loại.
  - **`identifier` nguyên văn `thoixao.ztavi.com`:** cú pháp hợp lệ nhưng ngược quy ước tên miền đảo ngược của Apple và Tauri. Ice chọn `com.ztavi.thoixao`.

  → bằng chứng:
  - Ý định đã ký: `ad-brief-doi-dinh-danh-thoixao.md` §3 (năm câu), Ice chốt `identifier` và thời điểm chuyển khoá 2026-12-07.
  - Đo (máy Ice, macOS x86_64, 2026-12-07): `~/Library/Application Support/com.auratranslate.desktop` 2,6 MB gồm `global.db` (+`-wal`/`-shm`), 14 tệp `global.db.bak-v*`, `library-index.db`, `quick-translation.db`. `~/Library/WebKit/com.auratranslate.desktop/WebsiteData/LocalStorage` và `IndexedDB` 0 B (`localStorage` bị cấm, Story 1.19 Quyết định #1c). Plist `com.auratranslate.desktop` chỉ giữ trạng thái `NSOpenPanel`. `codesign -dv /Applications/AuraTranslate.app`: *code object is not signed at all* (bản 1.2.0, `CFBundleIdentifier` `com.auratranslate.desktop`). Mục keychain `svce` `com.auratranslate.desktop`, `acct` `ai_provider_api_key`, đọc thuộc tính bằng `security find-generic-password` không kèm `-g`.
  - Mã đọc ở `0967b3bb`: `src-tauri/src/lib.rs` (`setup()`: `open_global_store` → `open_library_index` → `open_quick_translation`), `src-tauri/src/commands/project/mod.rs` (`default_library_root`, `resolve_library_root_from`), `src-tauri/src/core/library/indexer.rs` (`rebuild`, `mark_all_orphaned_for_missing_root`, nhận Tác phẩm dời chỗ theo `work_id`), `src-tauri/src/core/store/schema.rs` (`library_orphan.atproj_path` tuyệt đối), `src-tauri/wix/main.wxs:207`.
  - **Chưa đo, thuộc nghiệm thu của story:** (i) macOS, bản mới đọc mục keychain service cũ do bản chưa ký tạo: có bật hộp thoại quyền không, và xoá mục cũ có bật lần nữa không; (ii) nâng một bản 1.4.0 đã cài lên bản mới trên macOS, đủ ba di trú; (iii) cùng lượt đó trên Windows: `%APPDATA%`, thư mục Library, Credential Manager, exe đổi tên dưới `upgradeCode` ghim, ghim taskbar (`B7`).

### AD-74 — Cập nhật trong app qua `tauri-plugin-updater`, gọi từ Rust, chỉ theo cú bấm; `latest.json` ký minisign là nguồn duy nhất cho câu "có bản mới không"

- **Binds:** C10 (Cài đặt → Cập nhật), vỏ `lib.rs`, `release.yml`, `tauri.release.conf.json`. Chờ John sửa FR111 (*"chỉ kiểm tra và thông báo"*) bằng correct-course; AD này không có hiệu lực trước khi FR mới được ký.
  - `src-tauri/Cargo.toml`: `tauri-plugin-updater = "=2.12.0"`, bản mới nhất giải được với `tauri = "=2.11.5"` (2.13.0 và 2.14.x đòi `tauri` mới hơn). Thêm 10 gói vào `Cargo.lock`, ghi ở §Stack.
  - `src-tauri/src/core/update/`: lượt kiểm hiện có (đọc danh sách release theo id repo) được thay bằng `UpdaterExt::updater()?.check()`; so phiên bản do plugin làm.
  - `tauri.conf.json` `plugins.updater`: `pubkey` (khoá công khai minisign) và một endpoint `https://github.com/vannamhh/ThoiXao/releases/latest/download/latest.json`.
  - `release.yml`: `bundle.createUpdaterArtifacts: true` trong cấu hình release; thêm `.app.tar.gz` (universal) + `.sig`, `.msi.sig`, và `latest.json` với ba khoá nền tảng `darwin-x86_64`, `darwin-aarch64` (cùng một tệp universal) và `windows-x86_64`. Chúng được tải lên cùng release và có tên trong `SHA256SUMS.txt`.
- **Prevents:**
  1. **Hai câu trả lời cho "có bản mới không".** Lượt kiểm theo danh sách release và `latest.json` có thể lệch nhau, ví dụ release đã đăng mà thiếu `latest.json`: app báo có bản mới, rồi nút Cập nhật lỗi.
  2. **Một bề mặt JS mới.** Quyền `updater:*` trong capabilities cho webview tự tải và cài, ngược với AD-48.
  3. **Mất chữ chưa lưu khi cài trên Windows.** Plugin chạy `msiexec` rồi thoát bằng `std::process::exit(0)` (`tauri-plugin-updater-2.12.0/src/updater.rs:333`), nên `Drop` của `OpenWork`/`Store` không chạy và bộ đệm Editor (AD-35) chưa flush bị mất.
  4. **Cài một gói không phải của Ice.** Plugin chỉ cài khi chữ ký minisign khớp `pubkey`. Không có khoá thì không có cập nhật trong app.
- **Rule:**
  1. **Chỉ theo cú bấm** (AD-15 điểm 2): không kiểm lúc khởi động, không kiểm định kỳ, không tải trước. Kiểm, tải, cài là ba bước người dùng thấy; tải chỉ bắt đầu khi người dùng bấm Cập nhật sau khi đã thấy phiên bản mới.
  2. **Gọi từ Rust.** Plugin đăng ký trong `lib.rs`; webview gọi lệnh của ta, không lệnh nào của plugin. `capabilities/*.json` không có quyền `updater:*`. Tiến độ tải đi qua `Channel` như AD-22.
  3. **Trước khi cài:** chạy đúng đường đóng của lúc thoát app: flush Editor (AD-35), đóng Tác phẩm đang mở, checkpoint các kho (AD-12). Trên Windows đường này gắn vào `UpdaterBuilder::on_before_exit`; trên macOS nó chạy trước `app.restart()`. Đóng thất bại thì không cài, báo lỗi.
  4. **Windows:** `installMode` `passive` (thanh tiến độ, không hỏi gì ngoài UAC vì cài vào `C:\Program Files\ThoiXao\`). `upgradeCode` đã ghim nên MSI nâng cấp tại chỗ.
  5. **macOS:** plugin thay bundle ở đúng đường đang chạy. Không ghi được (ví dụ `/Applications` do người dùng khác cài) thì plugin hỏi quyền quản trị qua AppleScript (`osakit`, `updater.rs:1349-1359`); từ chối thì báo lỗi, giữ bản cũ.
  6. **Khoá ký minisign:** Ice tự tạo bằng `tauri signer generate`, có mật khẩu. Khoá riêng và mật khẩu chỉ nằm ở secret `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` của repo và một bản sao ngoại tuyến của Ice; không bao giờ vào git. Mất khoá thì mọi bản đã cài không cập nhật qua nút được nữa, phải tải tay một lần sang bản mang khoá mới.
  7. **Đường lui luôn còn:** lỗi ở bất kỳ bước nào (mạng, chữ ký, quyền) hiện nguyên văn kèm liên kết trang phát hành, để người dùng tải tay như hôm nay.
  8. **Host mạng của điểm (2):** `github.com` và host tải tệp release mà nó chuyển hướng tới. Client của plugin đi theo chuyển hướng (`reqwest` mặc định), nên đổi tên repo không làm hỏng endpoint như lỗi mà `0ff99ef8` đã sửa. `api.github.com` không còn được gọi.
- **Hệ quả:**
  - Bản đầu tiên có nút vẫn phải tải tay một lần: 0.1.0–1.4.0 không có plugin, và từ khi đổi tên repo chúng đã không còn thấy bản mới.
  - Mỗi lần cập nhật tải lại đủ bản cài: `.dmg` 202 MB, `.msi` 487 MB (release `v1.4.0`) vì từ điển nằm trong bản cài. Plugin không có cập nhật từng phần.
  - Bản phát hành vẫn chưa ký mã Apple, nên sau mỗi lần cập nhật macOS vẫn có thể hỏi quyền keychain (AD-72, AD-73).
  - `Cargo.lock` mang hai bản `zip` (8.6.0 của `core::docx`, 4.6.1 của plugin, chỉ dựng trên Windows).
- **Phương án bị loại:**
  - **Tải bản cài trong app, người dùng tự cài** (`reqwest` và `opener` sẵn có, 0 gói mới, không khoá ký): bỏ được bước mở trình duyệt, nhưng macOS vẫn phải kéo vào Applications và Windows vẫn bấm qua trình cài. Ice chọn plugin 2026-12-07.
  - **Giữ lượt kiểm theo danh sách release, dùng plugin chỉ để tải và cài:** mắc Prevents 1.
  - **Kiểm tự động lúc khởi động:** ngược AD-15 và NFR12.

  → bằng chứng:
  - Lựa chọn của Ice: hội thoại 2026-12-07 (phương án A).
  - Đo trên bản sao manifest ở scratchpad, không đụng `Cargo.toml` thật: `cargo add tauri-plugin-updater@=2.14.0`/`2.13.0` báo xung đột với `tauri = "=2.11.5"`, `=2.12.0` giải được. Lockfile 632 → 642 gói, 0 gói bị đổi phiên bản.
  - Giấy phép đọc trong nguồn đã tải (`~/.cargo/registry/src/index.crates.io-*/`): xem §Stack.
  - Nguồn plugin đã đọc: `updater.rs:333` (`on_before_exit`, `exit(0)` trên Windows), `:497`/`:691` (`ClientBuilder::new()` không đặt chính sách chuyển hướng), `:857-918` (`msiexec`, `installMode`), `:1335-1365` (AppleScript khi thiếu quyền), `config.rs:107-116` (`endpoints`, `pubkey`). Không thấy mã nào đặt hay gỡ thuộc tính quarantine.
  - Kích thước bản cài: `gh api repositories/1321111283/releases/latest`, 2026-12-07.
  - **Chưa đo, thuộc nghiệm thu của story:** (i) macOS: bản do plugin thay có bị Gatekeeper hỏi lại không; (ii) nâng thật từ bản có plugin lên bản sau trên macOS, kể cả trường hợp `/Applications` không ghi được; (iii) Windows: `passive` + UAC, app tự mở lại, dữ liệu Editor còn nguyên (`B7`).

### AD-75 — Giá mô hình đọc từ trang giá của chính hãng: điểm ra mạng thứ tư, chỉ theo cú bấm

- **Binds:** C10 (Cài đặt › AI và Dịch nhanh), `core/ai/pricefetch/`, `core/ai/pricing.rs`, `core/webimport/domain_log.rs`. Ice ký 2026-12-12 (phương án A, câu hỏi mở 1a 2a 3a). Hồ sơ: `ad-brief-gia-mo-hinh-tu-trang-hang/`.
- **Prevents:**
  1. **Điểm ra mạng giấu trong adapter AI.** Trang giá là host khác endpoint AI (Gemini: `generativelanguage.googleapis.com` gọi API, `ai.google.dev` đăng giá). Gộp vào điểm (1) làm câu "ba điểm" sai mà không ai thấy, và trộn gọi API với phân tích HTML như AD-40 (a) cấm.
  2. **Giá 0 thay cho "không biết".** Bộ đọc HTML gãy khi hãng đổi giao diện; nếu kết quả rỗng đi thẳng ra giao diện thì người dùng thấy mô hình "miễn phí" hoặc danh sách không giá mà không lỗi nào.
  3. **Lời gọi không do người dùng bấm.** Mở Cài đặt mà tải giá là kiểm ngầm, ngược AD-15 và NFR12.
- **Rule:**
  1. **Chỗ đặt.** `core/ai/pricefetch/`, module Rust thường, không trait hoá; AD-2 vẫn ba port. `fetch` chỉ chạm mạng; mỗi hãng một hàm thuần `parse_<hãng>` chỉ đọc byte, ra danh sách `(model_id, USD vào, USD ra)` cho 1M token. Dùng `reqwest` và crate đã có trong §Stack, không thêm phụ thuộc.
  2. **Allowlist cố định lúc build**, mỗi hãng một cặp `(host, path)`: `platform.claude.com/docs/en/about-claude/pricing`, `developers.openai.com/api/docs/pricing`, `ai.google.dev/gemini-api/docs/pricing`, `docs.x.ai/docs/models`. Chuyển hướng ra ngoài cặp ⇒ từ chối. Không gửi khoá API, cookie hay dữ liệu Tác phẩm; User-Agent là tên chung. Trần 10 s và 4 MiB.

     🔵 2026-12-12: hai cặp Gemini và xAI ở trên là URL đã chuyển hướng: `ai.google.dev/gemini-api/docs/pricing` trả 301 sang `aistudio.google.com/docs/pricing`, `docs.x.ai/docs/models` trả 301 rồi 308 tới `docs.grok.com/developers/models`. Số đo gốc dùng `curl -L` nên không thấy. Ice chọn gọi thẳng URL đích: allowlist nay là `aistudio.google.com/docs/pricing` và `docs.grok.com/developers/models`; luật từ chối chuyển hướng giữ nguyên.
  3. **OpenRouter** lấy giá từ chính response `/models` ở điểm (1), không gọi thêm. **Mistral** không đọc trang (giá do JavaScript vẽ) và dùng bảng đóng gói. Ollama, LM Studio, Endpoint khác không có giá.
  4. **Chỉ theo cú bấm:** một lượt đọc giá cho mỗi lần người dùng tải danh sách mô hình. Mở Cài đặt, `ai_config_get` hay mở Tác phẩm không gọi `fetch`. Không làm mới định kỳ.
  5. **Đọc trượt phải hiện ra.** Mô hình không có trên trang ⇒ "chưa có giá". Bộ đọc ra 0 hàng cho cả trang ⇒ câu riêng "Không đọc được bảng giá của <hãng>", khác lỗi mạng. Giá ≤ 0 hoặc không phải số ⇒ `None`. Không chỗ nào hiện 0 thay cho "không biết".
  6. **Bảng đóng gói `pricing.rs` ở lại làm dự phòng**, giữ `PRICES_AS_OF`; khi không có giá đọc được thì danh sách hiện giá bảng kèm ngày của bảng. `estimate_cost_usd` (dòng chi phí sau lượt dịch) vẫn chỉ đọc bảng đóng gói.
  7. **Giá đọc được chỉ nhớ trong bộ nhớ của phiên**, không ghi đĩa, hiện kèm "Giá đọc lúc HH:MM từ <host>".

     🔵 2026-12-12 (Ice, sau khi dùng thử): thay mục 6 và 7.
     - **Lưu.** Kết quả một lượt tải (id đã lọc, giá, nguồn giá, thời điểm đọc) ghi vào `global.db`, khoá theo `(provider, endpoint)`, lượt sau ghi đè lượt trước. Đây là dữ liệu dẫn xuất (không vào danh sách nội dung người dùng của AD-50); xoá thì chỉ mất bản lưu.
     - **Hiện.** Mở Cài đặt đọc bản lưu của `(provider, endpoint)` đang hiệu lực, không gọi mạng, và ghi "Cập nhật lúc <ngày giờ>".
     - **Tải mới** chỉ khi người dùng bấm Cập nhật, hoặc ngay sau khi lưu khoá thành công mà `(provider, endpoint)` đó chưa có bản lưu. Lỗi khi tải mới giữ nguyên bản lưu cũ.
     - **Dòng chi phí.** Tầng `commands` tra giá của `(provider, model)` trong bản lưu trước, rồi tới bảng đóng gói, và đưa giá đã tra vào lượt gọi; `client` không tự đọc bảng nào. Không tra được thì chi phí là `None`, không phải 0.
  8. **Nhật ký "Đã gọi ra mạng"** ghi mỗi lượt `fetch` với loại riêng "Bảng giá", cùng các cột như đường nhập URL.
- **Hệ quả:**
  - Bốn bộ đọc HTML gãy khi hãng đổi giao diện; Rule 5 làm chỗ gãy lộ ra, sửa vẫn cần một bản phát hành.
  - Giá ở danh sách và giá ở dòng chi phí có thể khác nhau cho tới khi `estimate_cost_usd` đọc giá vừa đọc (story sau, cần migration).
  - Mỗi lần tải danh sách thêm một request 159–805 KB.
  - Câu "ghi mọi lần gọi" của nhật ký vẫn chưa đúng hẳn: lời gọi AI ở điểm (1) không vào nhật ký. AD này không sửa điều đó.
- **Phương án bị loại:** gộp vào adapter `TranslationProvider` (Prevents 1); dùng lại `Fetcher` của nhập URL (allowlist của nó sống theo một lần nhập, AD-40 "đúng một, mãi mãi"); danh mục OpenRouter cho mọi hãng (bên thứ ba, trái ý Ice); chỉ bảng đóng gói (Ice bác 2026-12-12).
- **Cưỡng chế:** test allowlist (host lạ và chuyển hướng ra ngoài bị từ chối); test chỉ theo cú bấm (mở Cài đặt và `ai_config_get` gây 0 lượt `fetch`, đếm qua seam); mỗi `parse_<hãng>` chạy trên fixture lưu ngày 2026-12-12 và ra đúng giá của ít nhất một mô hình đối chiếu tay, fixture "trang đổi giao diện" ra 0 hàng; giá ≤ 0 ra `None`. Đối chứng đỏ: gỡ thật phép kiểm host trong `fetch` thì test allowlist đỏ vì host lạ được gọi.

  → bằng chứng: curl 2026-12-12 không đăng nhập. Kích thước và mã API có trong trang: Anthropic 805 KB (`claude-haiku-5-5` ×16), OpenAI developers 615 KB (`gpt-6.1-sol` ×9), Gemini 159 KB (`gemini-3.8-flash` ×13), xAI 229 KB (`grok-4.7` ×24). `openai.com/api/pricing/` 860 KB không có mã API nào ⇒ không dùng. `mistral.ai/pricing` 657 KB chỉ 11 số tiền trong HTML. OpenRouter `/models`: 466 mô hình, 443 có giá, 927 KB.

## Consistency Conventions

| Concern | Convention |
|---|---|
| **Đặt tên thực thể** | Thuật ngữ §5.2 PRD ánh xạ cố định sang định danh tiếng Anh trong mã: Tác phẩm → `Work` · Chương → `Chapter` · Segment → `Segment` · Chế độ đọc → `ReadingMode` · Review Mode → `ReviewMode` · Panel Lookup → `LookupPanel` · Smart RAG Injector → `RagInjector` · Chỉ mục Library → `LibraryIndex` · Lớp nền / lớp gỡ rời → `BaseLayer` / `DetachableLayer` · Hán Việt → `HanViet` · Segment alignment → `Alignment`. Cấm dùng `Project`, `Book`, `Novel`, `Document` cho `Work` *(đuôi file `.atproj` là ngoại lệ lịch sử, không kéo theo tên thực thể)* |
| **Module Rust** | Một module cho một khái niệm miền, không phải cho một nhóm năng lực: `segment/ matching/ glossary/ tm/ dict/ library/ export/ webimport/ ai/ store/ scope/ i18n/`. Nhóm năng lực C1–C10 là từ vựng sản phẩm, không xuất hiện trong tên module |
| **File & thư mục** | Rust `snake_case`; Vue component `PascalCase.vue`; tài nguyên chuỗi `vi.json` phẳng theo khoá chấm (`lookup.empty_result`) |
| **Định danh** | `Work` = UUID v4 · `Chapter`, `Segment`, mục Glossary, mục TM = số nguyên cục bộ trong database chứa nó. Id đã về hưu không bao giờ tái dùng |
| **Ghi nhớ proofreader** | Khoá theo `(work, chữ ký phát hiện)`, **không** theo `segment.id` — FR84 nói phạm vi là *"trong cùng Tác phẩm"*, và nhờ vậy ghi nhớ sống sót qua gộp/tách segment. Hình dạng chữ ký theo loại phát hiện: AD-53 mục 7 |
| **Xuất xứ bản dịch** | Ghi **chỉ** ở hai chỗ: lượt ghi không-phải-người-dùng đặt mốc (AD-47 ③④), và chuyển tiếp sang **đã xác nhận** (AD-31). Không đường mã nào khác chạm cột đó. Hai cột mốc `baseline_target_text` · `baseline_translation_origin` chỉ lượt ghi không-phải-người-dùng ghi, theo bảng AD-50 mục 2, qua một đường ghi có cổng canh, và không đi qua IPC (AD-50). Ba giá trị FR117 cộng `''`; mọi giá trị mới phải khai vế của nó trên trục nhị phân FR118. 🔵 2026-10-13: `segment_version.translation_origin` chép giá trị của lượt ký, chỉ ở lượt chèn trong `confirm_segment`; tập ba giá trị không `''`, cộng `NULL` cho phiên bản có trước bậc của nó (AD-55) |
| **Chữ "xuất xứ" chỉ BỐN thực thể rời nhau** | Bản dịch (FR117, AD-47) · mục Glossary (FR47, AD-36) · tài liệu nguồn (FR128/FR131, AD-43) · trích dẫn từ điển (FR30). Định danh trong mã phải **tự phân biệt được**; `origin` trần thì không — chữ đó đã đông nghĩa ở frontend (`WorkspaceDock.vue:416` dùng `origin === 'user'` cho lượt kích hoạt panel) |
| **Segment của ảnh** | Alt-text và caption đều là `Segment` bình thường mang trường **vai**, không phải danh sách rời và không phải cột trên `ASSET` (AD-42). `alt` mang `ord` **đúng vị trí ảnh**; `caption` mang `ord` **ngay sau ảnh** (FR42–FR44, FR129) |
| **Đường nhập** | Mọi nguồn đi qua **cùng một pipeline, cùng thứ tự** (AD-39). Xem trước luôn hiện kết quả **sau toàn bộ chuỗi** |
| **Ra mạng** | Đúng ba điểm, cả ba theo thao tác người dùng (AD-15). 🔵 2026-11-01: dịch nhanh được tự chạy trong phạm vi AD-64 mục 1. Điểm nhập từ URL đi qua `Fetcher` và chỉ `Fetcher` (AD-40), canh bởi allowlist một-lần-nhập (AD-41) |
| **Cổng lắng nghe** | Bản phát hành mở **0** cổng nghe. Công cụ cần máy chủ đi qua hai lớp chặn của AD-45 — `optional` + feature ngoài `default`, **và** `debug_assertions`; `check-deps.mjs` Kiểm 1b canh vế đó |
| **Ngày giờ** | Lưu ISO-8601 UTC trong database; định dạng hiển thị chỉ ở frontend |
| **Thao tác giao diện** | Luôn đăng ký trong `CommandRegistry` rồi mới bind vào chuột/phím (AD-34). Không thao tác nào chỉ tồn tại trong một handler chuột |
| **Màu** | Chỉ từ token đã kiểm tương phản WCAG AA ở cả hai theme; không giá trị màu trong component (AD-34) |
| **Flush Editor** | Luôn theo hợp đồng AD-35 — idle 2 s, trần cứng 5 s không reset, xác nhận, rời segment, đóng Tác phẩm |
| **Hình dạng lỗi** | `{ code, message_key, params, retryable }` qua mọi ranh giới IPC. Không văn bản hiển thị trong Rust (AD-21) |
| **Chuỗi giao diện** | Toàn bộ nằm trong file tài nguyên từ dòng code đầu tiên (NFR16). Không chuỗi tiếng Việt trong `.rs` hay `.vue` |
| **Ghi dữ liệu** | Mọi ghi qua `store::Writer` của kho tương ứng (AD-11). `.atproj` ghi trước, `library-index.db` ghi sau (AD-8) |
| **Tra cứu** | Kết quả luôn mang `source`; không hợp nhất giữa nguồn (AD-19). Đường zh hay en chọn theo **hình dạng chuỗi truy vấn**, không theo ngôn ngữ Tác phẩm; mọi nhánh lọc `dict_entry.lang` tường minh (AD-44) 🔵 2026-11-14: tra nhanh trả các nhóm tách rời theo hình dạng câu tra; Việt→Trung lọc cả `lang = 'zh'` lẫn `gloss_lang = 'vi'` (AD-69) |
| **Phân giải hai tầng** | Luôn qua `ScopeResolver`; ngữ nghĩa ghi đè hay hợp nhất tra ở AD-18 |
| **Gọi AI** | Luôn qua prompt đã lắp bởi `RagInjector` (AD-14); luôn huỷ được; không bao giờ tự thử lại. Dịch lô chia thành các lượt tối đa 100 câu; chữ chỉ được nhận khi khối của nó đóng đúng, và thử lại chỉ gửi câu thiếu (AD-60). 🔵 2026-11-03: mọi lượt, kể cả dịch một câu, mang 3 câu đứng ngay trước dưới dạng khối ngữ cảnh (AD-65) |
| **Nội dung ngoài** | Luôn phân tích thành mô hình dữ liệu trước khi render (AD-16) |
| **Giấy phép** | Mỗi phụ thuộc mới phải rà tương thích GPLv3 **trước khi** thêm vào (NFR15) và ghi vào bảng Stack |

## Stack

Kiểm chứng trên crates.io và tài liệu chính thức ngày 2026-08-02.

| Name | Version | Giấy phép |
|---|---|---|
| Rust | edition 2024 | — |
| `tauri` *(feature `protocol-asset`; dev-dependency thêm feature `test`, rỗng, 0 crate mới)* | 2.11.5 | Apache-2.0 OR MIT ✓ |
| `tauri-build` | 2.6.3 | Apache-2.0 OR MIT ✓ |
| `serde` *(feature `derive`)* | 1.0.229 | MIT OR Apache-2.0 ✓ |
| `serde_json` | 1.0.151 | MIT OR Apache-2.0 ✓ |
| Vue | 3.5.40 | MIT ✓ |
| TypeScript | **5.9.3** *(dải 5.x)* | Apache-2.0 ✓ |
| `dockview-vue` | 7.0.4 *(peer `vue ^3.4.0`)* | MIT ⚠️ |
| Vite | 8.2.0 | MIT ✓ |
| `@vitejs/plugin-vue` | 6.0.8 | MIT ✓ |
| `vue-tsc` | 3.3.9 | MIT ✓ |
| `@tauri-apps/api` | 2.11.1 | Apache-2.0 OR MIT ✓ |
| `@tauri-apps/cli` | **2.11.4** *(≠ số crate)* | Apache-2.0 OR MIT ✓ |
| `rusqlite` *(feature `bundled`)* | 0.40.1 | MIT ✓ |
| `libsqlite3-sys` | 0.38.1 | MIT ✓ |
| `jieba-rs` | 0.10.3 | MIT ⚠️ |
| `zh_fold.txt` *(dữ liệu sinh ra, không phải crate; AD-63)* | — | CC-BY-SA-4.0 (cc-cedict, cvdict) · Unicode-3.0 (unihan) ✓ |
| `tantivy-stemmers` | 0.4.0 | BSD-3-Clause ✓ |
| `docx-rs` | 0.4.22 | MIT ⚠️ |
| `sha2` *(🔵 2026-11-01, AD-64; `Cargo.toml` phụ thuộc trực tiếp, đã có sẵn trong `Cargo.lock`; đọc `LICENSE-MIT`, `LICENSE-APACHE` trong nguồn đã tải)* | 0.10.9 | MIT OR Apache-2.0 ✓ |
| `keyring` *(provenance sửa lại — xem ngay dưới)* | 4.1.6 | MIT OR Apache-2.0 ✓ |
| `keyring-core` *(🔵 2026-12-06, AD-72: phụ thuộc production, chỉ cho `Entry::search` của phép kiểm "đã cấu hình"; test vẫn cài `keyring_core::mock::Store`; giấy phép đã rà ở lượt chín bên dưới, 0 gói mới)* | 1.0.0 | MIT OR Apache-2.0 ✓ |
| `reqwest` *(feature `blocking` bật — 0 crate mới)* | **0.13.4** | MIT OR Apache-2.0 ✓ |
| `dom_smoothie` *(core::webimport::Extractor)* | 0.18.0 | MIT ✓ |
| `chardetng` *(core::webimport — dò bảng mã)* | 1.0.0 | Apache-2.0 OR MIT ✓ |
| `encoding_rs` *(core::webimport — giải mã theo bảng mã đã dò; khai tường minh thêm 0 byte)* | 0.8.35 | (Apache-2.0 OR MIT) AND BSD-3-Clause ✓ |
| `regex` *(core::cleanup — luật làm sạch dạng biểu thức chính quy; khai tường minh thêm 0 byte)* | =1.13.1 | MIT OR Apache-2.0 ✓ |
| `aho-corasick` *(core::convention — bộ khớp nhiều cụm của AD-67; nâng từ bắc cầu qua `regex` thành phụ thuộc trực tiếp, 0 gói MỚI vào `Cargo.lock`; đọc `COPYING`, `UNLICENSE`, `LICENSE-MIT` và `license` trong `Cargo.toml` của nguồn đã tải)* | =1.1.4 | Unlicense OR MIT ✓ |
| `dom_query` *(core::webimport::Extractor — nâng từ bắc cầu thành phụ thuộc trực tiếp; 0 gói MỚI vào `Cargo.lock`)* | =0.28.0 | MIT ✓ |
| `unicode-normalization` *(commands::segment — NFC hoá cả hai vế phép so mốc FR117 trong `confirm_segment`; đã bắc cầu qua `Cargo.lock`, khai tường minh thêm 0 gói MỚI)* | =0.1.25 | MIT OR Apache-2.0 ✓ |
| `zip` *(core::docx — đọc kho zip của `.docx`; thêm 0 gói MỚI, chỉ đổi từ bắc cầu sang trực tiếp)* | =8.6.0 | MIT ✓ |
| `quick-xml` *(core::docx — phân tích `word/document.xml`/rels; khai đúng **0.41.0** để không thêm một phiên bản thứ ba)* | =0.41.0 | MIT ✓ |
| `base64` *(core::webimport — giải mã ảnh `data:` URI; đã bắc cầu qua `docx-rs`/`reqwest`/`tauri` từ trước — `cargo tree -i base64@0.22.1` xác nhận, khai tường minh ở đây thêm 0 gói MỚI)* | =0.22.1 | MIT OR Apache-2.0 ✓ |
| `similar` *(core::matching — `diff_spans`, diff nguồn gợi ý khớp mờ và Diff Viewer; feature mặc định, 0 gói MỚI được biên dịch — `Cargo.lock` có thêm dòng `bstr` 1.13.1, phụ thuộc tuỳ chọn sau feature `bytes` đang tắt, `cargo tree -i bstr` rỗng; AD-51. 🔵 2026-10-02: thay hàng "`similar` hoặc `dissimilar`"; `dissimilar` bị loại, và hàng cũ ghi sai giấy phép của nó là "Apache-2.0 OR MIT" — `Cargo.toml` của `dissimilar` 1.0.11 ghi `Apache-2.0`)* | =3.1.1 | Apache-2.0 ✓ |
| `uuid` *(feature `v4`)* | 1.24.0 | MIT OR Apache-2.0 ✓ |
| `tauri-plugin-wdio-webdriver` *(`optional`, feature `wdio`, chỉ debug — AD-45)* | 1.3.0 | MIT ✓ |
| `eslint` | 10.8.1 | MIT ✓ |
| `eslint-plugin-vue` | 10.10.0 | MIT ✓ |
| `typescript-eslint` | 8.67.0 | MIT ✓ |
| `@wdio/cli` · `@wdio/local-runner` · `@wdio/mocha-framework` · `@wdio/spec-reporter` | 9.30.1 | MIT ✓ |
| `@wdio/tauri-service` | 1.3.0 | MIT ✓ |
| `webdriverio` *(nâng từ bắc cầu thành phụ thuộc trực tiếp — `wdio.conf.mjs` `import`s `SevereServiceError` từ đây, và `@wdio/cli`'s `instanceof` chỉ khớp khi cả hai resolve về CÙNG một module; 0 gói MỚI vào `package-lock.json`)* | 9.30.1 | MIT ✓ |
| `vitest` *(bộ chạy test frontend)* | 4.1.10 | MIT ✓ |
| `@vue/test-utils` | 2.4.11 | MIT ✓ |
| `happy-dom` | 20.11.2 | MIT ✓ |
| `displayplacer` *(công cụ dòng lệnh macOS, chỉ cài trong job `e2e` của `ci.yml` để đặt độ phân giải màn hình runner; không liên kết vào mã, không vào sản phẩm; rà NFR15 2026-10-01 trên nguồn đã tải `v1.4.0.tar.gz`, sha256 `54b239359dbf9dc9b3a25e41a372eafb1de6c3131fe7fed37da53da77189b600`, đọc tệp `LICENSE` ở gốc: văn bản MIT khớp nhãn)* | 1.4.0 | MIT ✓ |
| `Noto Serif CJK TC` *(Regular; = Source Han Serif 2.003R đổi nhãn. 🔵 2026-10-30 (Ice): thêm `NotoSerifCJKtc-Bold.otf` 25.520.284 byte, sha256 `a4441a76dbf56719600c5dcbd5b5e5a068a20944cc41c959487a657133576ee6`, cho chữ Hán đậm ở kiểu Song song; lấy từ cùng asset `10_NotoSerifCJKtc.zip` thẻ `Serif2.003` (sha256 khớp phép đo font spike), `LICENSE` trong zip trùng từng byte `LICENSE-notoserifcjk.txt`, bảng `name` không khai Reserved Font Name. 🔵 2026-11-04 (Ice): gỡ lại tệp Bold, chữ Hán ở kiểu Song song về nét 400 nên không còn chỗ nào dùng nó)* | 2.003 | SIL OFL 1.1 |
| `Source Serif 4` *(kênh Google, font biến thiên)* | 4.004 | SIL OFL 1.1 |
| `Source Sans 3` *(kênh Google, font biến thiên)* | 3.052 | SIL OFL 1.1 |
| `tauri-plugin-opener` *(Library `Mở thư mục` — gọi từ Rust qua `workId`; đăng ký `Builder::new().open_js_links_on_click(false)`, không quyền `opener:*` trong `capabilities/main.json`; giấy phép đọc trong nguồn đã tải: `LICENSE_MIT` · `LICENSE_APACHE-2.0` · `LICENSE.spdx`, không Exhibit B)* | 2.5.4 | Apache-2.0 OR MIT ✓ |
| `open` *(bắc cầu của `tauri-plugin-opener`; `LICENSE.md` MIT, không Exhibit B)* | 5.4.0 | MIT ✓ |
| `tauri-plugin-updater` *(🔵 2026-12-07, AD-74: cập nhật trong app, gọi từ Rust, không quyền `updater:*`; 2.12.0 là bản cuối giải được với `tauri` 2.11.5; `LICENSE_MIT` · `LICENSE_APACHE-2.0` · `LICENSE.spdx`, không Exhibit B)* | 2.12.0 | Apache-2.0 OR MIT ✓ |
| `minisign-verify` *(bắc cầu của updater, AD-74; `LICENSE`)* | 0.2.5 | MIT ✓ |
| `tar` *(bắc cầu của updater, AD-74; `LICENSE-MIT` · `LICENSE-APACHE`)* | 0.4.46 | MIT OR Apache-2.0 ✓ |
| `filetime` *(bắc cầu của `tar`, AD-74; `LICENSE-MIT` · `LICENSE-APACHE`)* | 0.2.30 | MIT OR Apache-2.0 ✓ |
| `xattr` *(bắc cầu của `tar`, AD-74; `LICENSE-MIT` · `LICENSE-APACHE`)* | 1.6.1 | MIT OR Apache-2.0 ✓ |
| `osakit` *(bắc cầu của updater, chỉ macOS, AD-74; `LICENSE-MIT` · `LICENSE-APACHE`)* | 0.3.1 | MIT OR Apache-2.0 ✓ |
| `objc2-osa-kit` *(bắc cầu của `osakit`, AD-74; không tệp `LICENSE`, không header theo tệp: giấy phép chỉ ở trường `license` của `Cargo.toml` đã tải; cùng họ với 20 gói `objc2*` đã có trong `Cargo.lock` qua `tauri`)* | 0.3.2 | Zlib OR Apache-2.0 OR MIT ✓ |
| `zip` *(bắc cầu của updater, chỉ Windows, AD-74; bản thứ hai cạnh 8.6.0; `LICENSE`)* | 4.6.1 | MIT ✓ |
| `arbitrary` · `derive_arbitrary` *(bắc cầu của `zip` 4.6.1, AD-74; `LICENSE-MIT` · `LICENSE-APACHE`)* | 1.5.0 | MIT OR Apache-2.0 ✓ |
| `is-wsl` · `is-docker` *(bắc cầu của `open`; `LICENSE` MIT mỗi gói, đọc trong nguồn đã tải)* | 0.4.0 · 0.2.0 | MIT ✓ |
| `tauri-plugin-dialog` *(AD-48 — hộp thoại chọn tệp gọi từ Rust; kéo `tauri-plugin-fs` và `rfd` bắc cầu, bảng rà AD-48 bên dưới)* | =2.7.2 | Apache-2.0 OR MIT ✓ |

Tương thích GPL v3 theo diện **gộp gói** — font nằm cạnh mã, không liên kết vào mã. Ràng buộc kèm theo: ~~**chỉ `Source Sans 3` khai Reserved Font Name `'Source'`** — subset riêng tệp đó thì bắt buộc đổi tên font nội bộ; hai tệp kia không khai nên subset thoải mái.~~ 🔵 2026-10-21 (Story 10.5): name ID 0 của cả hai tệp `SourceSerif4` cũng khai Reserved Font Name `'Source'` (tệp `OFL-sourceserif4.txt` thì không), nên subset bất kỳ tệp Source nào cũng phải đổi tên font nội bộ. Cả ba tệp giấy phép gốc phải đi kèm bản phát hành (FR38, FR109).

Cột `Giấy phép` ở trên nay mang dấu: **✓** = đã tự tay mở tệp và văn bản khớp nhãn; **⚠️** = nhãn đúng nhưng **bằng chứng yếu hơn**, ghi ra để không ai tưởng cả bảng cùng một độ chắc.

> Mọi giấy phép của các hàng trực tiếp trong bảng đều thuộc nhóm dễ dãi (MIT · Apache-2.0 · BSD-3-Clause · BSD-2-Clause · ISC · OFL 1.1) và **tương thích GPL v3 theo chiều đi vào**. Cây BẮC CẦU có giấy phép khác nhóm đó, xem dòng rà 2026-10-21 ngay dưới.

⚠️ **Hai chỗ phải nói thẳng, cả hai nằm ở phần BẮC CẦU chứ không phải hàng Stack.** Quét toàn cây: `@promptbook/utils` mang **CC-BY-4.0** *(đòi ghi công)* và `css-value@0.0.1` **không khai giấy phép**. Cả hai chỉ là devDependency và **không đi vào sản phẩm** — nhưng chúng là hai mục duy nhất trong 530 gói không thuộc nhóm dễ dãi, nên ghi ra thay vì để một lượt rà sau tự phát hiện. `check-deps.mjs` Kiểm 2 quét `PATTERN` analytics/telemetry và `AUTH_PATTERN` trên **toàn** cây đó: cả hai **rỗng**.

🔵 **Rà cây bắc cầu — 2026-10-21, Story 10.5** (quét một lần, không có cổng): `cargo metadata --locked` trên `src-tauri/Cargo.lock` (611 gói, mọi nền tảng và cả phụ thuộc dev, trường `license`) và trường `license` trong `node_modules/**/package.json` (522 gói, cả devDependency). Giấy phép KHÔNG thuộc nhóm dễ dãi ở Rust: **MPL-2.0** — `cssparser` · `cssparser-macros` · `selectors` (hai phiên bản mỗi gói) · `dtoa-short` · `option-ext` (copyleft theo tệp, GPLv3-tương thích; đã grep nguồn tải về `~/.cargo/registry/src/…` của cả năm gói: dòng "Incompatible With Secondary Licenses" chỉ nằm trong văn bản `LICENSE` chuẩn, không tệp nguồn nào mang thông báo Exhibit B); `r-efi` 2 bản `MIT OR Apache-2.0 OR LGPL-2.1-or-later` (chọn MIT); `CDLA-Permissive-2.0` 1 gói; `Zlib`, `Unicode-3.0`, `Unlicense OR MIT`, `CC0-1.0 OR MIT-0 OR Apache-2.0` (`dunce`) là dễ dãi. Ở npm: **MPL-2.0** — `lightningcss` · `lightningcss-darwin-x64` (devDependency); **CC-BY-4.0** `@promptbook/utils`; **CC-BY-3.0** `spdx-exceptions`; **GPL-3.0-or-later** chỉ như một lựa chọn trong `(MIT OR GPL-3.0-or-later)` của `jszip`; `Python-2.0` `argparse`; `css-value@0.0.1` không khai giấy phép; `config-chain` khai giấy phép dạng đối tượng `{type: MIT}`. Chỉ các gói Rust đi vào nhị phân phát hành; toàn bộ npm là công cụ build. Câu "mọi giấy phép permissive" cũ sai với nhóm MPL-2.0 nên đã sửa ở trên.

🔵 **Rà NFR15 cuối — 2026-10-21, Story 10.9** (một lượt, không thêm cổng — Q3). Rust: `cargo metadata --locked --offline` trên `src-tauri/Cargo.lock`, cây `dependencies` + `build-dependencies` của gói gốc, mọi nền tảng, tính năng mặc định = **610** gói, 0 gói thiếu trường `license`; mọi biểu thức SPDX đều tương thích GPLv3 (hoặc có một nhánh tương thích), nhóm ngoài dễ dãi thường lệ là **MPL-2.0** (8 gói: `cssparser` · `cssparser-macros` · `selectors` hai phiên bản mỗi gói, `dtoa-short`, `option-ext`; năm gói có `LICENSE`, grep "Exhibit B" chỉ trúng văn bản chuẩn, `selectors` không có `LICENSE` và 0 tệp mang Exhibit B), `CDLA-Permissive-2.0` (`webpki-root-certs`, dữ liệu chứng chỉ gốc) và `r-efi` `… OR LGPL-2.1-or-later` (chọn MIT). `tauri-plugin-wdio-webdriver` (optional, tắt mặc định nên không nằm trong 610) đọc tệp `Cargo.toml` đã tải: MIT. npm: `package-lock.json`, gói không `dev` = **27** gói đi vào `dist/` (MIT 23 · Apache-2.0 OR MIT 1 · BSD-2-Clause 1 · BSD-3-Clause 1 · ISC 1), 0 gói thiếu `license`. Đối chiếu Stack: 25 tên phụ thuộc trực tiếp của `Cargo.toml` (kể cả `[dev-dependencies]`, `[build-dependencies]`, `base64`) và 20 trong `package.json` đều có đúng một hàng với phiên bản trùng `Cargo.lock`/`package-lock.json`; hàng không phải phụ thuộc trực tiếp (`libsqlite3-sys` · `open` · `is-wsl` · `is-docker` bắc cầu, `displayplacer` ở `ci.yml`, ba font ở `resources/fonts/`) đều có thật. Không hàng nào lệch; sửa duy nhất là câu đếm "37 hàng" ở dưới.

**Rà NFR15 lượt bốn — 2026-08-12, Story 2.3.** Ba hàng `vitest` · `@vue/test-utils` · `happy-dom` ở trên là hệ quả của một lượt Ice **lật** vế *"dự án không có bộ chạy test frontend"* của NFR15. 🔴 **Lượt lật đó KHÔNG bác bỏ luật cũ — nó đi qua đúng cái cửa mà luật cũ dựng.** Luật cũ chưa bao giờ nói *"không chạy được test"*; nó nói *"mở tệp giấy phép trong nguồn đã tải, rồi vào bảng Stack, **trước khi** thêm"*. Cửa đó **vẫn đứng** cho gói thứ tư.

**Rà NFR15 lượt năm — 2026-08-25, AD-48 (hộp thoại chọn tệp).** Lượt rà **TRƯỚC khi thêm**, cùng khuôn lượt bốn. Bảng dưới rà **chín** crate mà lượt khảo sát trước khi thêm dự đoán sẽ vào cây; **cả chín tệp giấy phép đã được mở trong `~/.cargo/registry/src/…` mà đọc**, không tin trường `license`.

| Crate | Trường `license` | Tệp đã mở | Ghi chú |
|---|---|---|---|
| `tauri-plugin-dialog` 2.7.2 | `Apache-2.0 OR MIT` | `LICENSE_MIT` (20 dòng) · `LICENSE.spdx` | ✅ **TRONG CÂY.** `LICENSE.spdx` khai **một** gói (`tauri`), không gộp gói vendor |
| `tauri-plugin-fs` 2.5.1 | `Apache-2.0 OR MIT` | `LICENSE_MIT` · `LICENSE_APACHE-2.0` | ✅ **TRONG CÂY.** Phụ thuộc **cứng** của plugin trên; **không** `init()` (AD-48 §Rule ③) |
| `rfd` 0.16.0 | `MIT` | `LICENSE` (21 dòng, MIT trần) | ✅ **TRONG CÂY.** Lõi thật của hộp thoại; cả 9 phụ thuộc của nó **đã có sẵn** trong `Cargo.lock` |
| `notify` 8.2.0 | **`CC0-1.0`** | `LICENSE-CC0` (40 dòng) | 🔵 **KHÔNG TRONG CÂY** (feature `watch`, không mặc định). Nếu một ngày vào: hạng giấy phép khác cả bảng — hiến tặng phạm vi công cộng, tương thích GPLv3 chiều đi vào |
| `notify-debouncer-full` 0.6.0 | `MIT OR Apache-2.0` | `LICENSE-MIT` · `LICENSE-APACHE` | 🔵 **KHÔNG TRONG CÂY** (feature `watch`) |
| `notify-types` 2.0.0 | `MIT OR Apache-2.0` | `LICENSE-MIT` · `LICENSE-APACHE` | 🔵 **KHÔNG TRONG CÂY** (bắc cầu qua `notify`) |
| `flume` 0.12.0 | `Apache-2.0/MIT` | `LICENSE-MIT` · `LICENSE-APACHE` | 🔵 **KHÔNG TRONG CÂY** (bắc cầu qua `notify`) |
| `file-id` 0.2.3 | `MIT OR Apache-2.0` | `LICENSE-MIT` · `LICENSE-APACHE` | 🔵 **KHÔNG TRONG CÂY** (bắc cầu qua `notify-debouncer-full`) |
| `fsevent-sys` 4.1.0 | `MIT` | `LICENSE` (22 dòng, MIT trần) | 🔵 **KHÔNG TRONG CÂY** — nó đi qua `notify`, mà `notify` không vào |

Không tệp nào gộp giấy phép của gói khác — khác hẳn ca `vitest` ở lượt bốn. Cả chín đều dễ dãi và tương thích GPL v3 theo chiều đi vào.

Lượt rà **TRƯỚC khi thêm**, cùng khuôn lượt bốn/năm: tải tạm ba crate ứng viên bằng `cargo fetch` (không sửa `Cargo.toml` bản thật), mở tệp giấy phép **trong `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/…` mà đọc**, ghi bảng này, rồi mới ghim ba dòng thật vào `Cargo.toml`. `encoding_rs` 0.8.35 đã có sẵn trong `Cargo.lock` từ trước (bắc cầu qua `reqwest`/`quick-xml`) nên phần rà của nó là xác nhận lại, không phải một lượt tải mới.

| Crate | Trường `license` | Tệp đã mở | Dòng đầu |
|---|---|---|---|
| `dom_smoothie` 0.18.0 | `MIT` | `LICENSE` (21 dòng) | `MIT License` |
| `chardetng` 1.0.0 | `Apache-2.0 OR MIT` | `LICENSE-MIT` (25 dòng) · `LICENSE-APACHE` (202 dòng) | `Copyright Mozilla Foundation` (MIT) · *(dòng 1 trống, dòng 2)* `Apache License` (APACHE) |
| `encoding_rs` 0.8.35 | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | `LICENSE-MIT` (25 dòng) · `LICENSE-APACHE` (202 dòng) · `LICENSE-WHATWG` (26 dòng) | `Copyright Mozilla Foundation` (MIT) · *(dòng 1 trống, dòng 2)* `Apache License` (APACHE) · `Copyright © WHATWG (Apple, Google, Mozilla, Microsoft).` (WHATWG — văn bản BSD-3-Clause, đúng vế `AND BSD-3-Clause` của trường `license`) |

Cả ba dễ dãi và tương thích GPL v3 theo chiều đi vào; `chardetng`/`encoding_rs` là công trình chung Mozilla (chia sẻ nguyên văn MIT/Apache giữa hai crate, không phải trùng lặp nhầm).

⚠️ **`dom_smoothie` kéo theo một cây con 10 gói bắc cầu MỚI, ba trong số đó KHÔNG dễ dãi.** 🔵 **Sửa số đếm 2026-09-03 (lượt rà đối kháng) — bản trước gộp nhầm `chardetng` vào cây con này và đếm sai (12 thay vì 10).** `chardetng` là một crate ứng viên RIÊNG của story này, không phải phụ thuộc của `dom_smoothie` — chính `Cargo.toml` ghi rõ nó *"KHÔNG kéo thêm gói bắc cầu nào"* (`dependencies` của nó trong `Cargo.lock` chỉ gồm `cfg-if` và `encoding_rs`, cả hai đã có sẵn từ trước). 12 hàng MỚI trong `Cargo.lock` = `dom_smoothie` + `chardetng` (hai crate ứng viên khai tường minh) **cộng** 10 gói bắc cầu của riêng `dom_smoothie`, đo bằng `cargo metadata` trước/sau (593 → 605 gói): `cssparser` 0.37.0, `cssparser-macros` 0.7.0, `dom_query` 0.28.0, `flagset` 0.4.7, `gjson` 0.8.1, `html-escape` 0.2.15, `html5ever` 0.39.0, `markup5ever` 0.39.0, `nom` 8.0.0, `selectors` 0.38.0. Ba gói `cssparser` · `cssparser-macros` · `selectors` khai **MPL-2.0** (Mozilla Public License), không nằm trong nhóm dễ dãi thường lệ của bảng này (MIT · Apache-2.0 · BSD-3-Clause · BSD-2-Clause · ISC · OFL 1.1). MPL-2.0 **vẫn tương thích GPLv3 chiều đi vào** — điều khoản 3.3 của chính văn bản MPL 2.0 cho phép kết hợp mã MPL vào một "Larger Work" phát hành dưới GPL/LGPL/AGPL, và FSF liệt MPL-2.0 vào danh sách *"GPL-compatible"* trên trang giấy phép của họ — nhưng đây là hạng giấy phép copyleft-yếu đầu tiên lọt vào cây, khác hẳn mọi crate khác trong bảng Stack. 🔵 **Sửa 2026-09-03 (lượt rà đối kháng) — bảy, không phải chín.** Bảy gói còn lại (`dom_query` · `flagset` · `gjson` · `html-escape` · `html5ever` · `markup5ever` · `nom`) đều MIT hoặc Apache-2.0/MIT, không hàng mới; bản trước gọi nhóm này là "chín gói" trong khi chỉ liệt bảy tên — lỗi đếm cùng đợt với lỗi gộp `chardetng` ở trên.

🔵 **Đo bổ sung 2026-09-03 — mệnh đề "MPL-2.0 tương thích GPLv3" ở trên vốn được KHẲNG ĐỊNH, nay được ĐO.** Điều 3.3 chỉ áp khi tệp KHÔNG mang thông báo Exhibit B (*"Incompatible With Secondary Licenses"*) — một tệp mang Exhibit B thì kết hợp vào GPL bị chặn, và khác biệt ấy nằm ở HEADER TỪNG TỆP chứ không ở trường `license`. `grep` chuỗi đó trên nguồn đã tải chỉ khớp **văn bản mẫu** của chính MPL 2.0 bên trong hai tệp `LICENSE` còn sót (mô tả HÌNH DẠNG một thông báo Exhibit B trông ra sao, không phải một thông báo thật áp lên mã) — không khớp ở đâu khác. ⇒ Không gói nào trong ba gói mang Exhibit B thật; kết luận GPL-compatible đứng, và nay kiểm được thay vì chỉ khẳng định. Bảng dưới đây ghi đường dẫn tệp/`grep` đã chạy, đúng khuôn bảng rà AD-48 (`:877-886`):

| Crate | Trường `license` | Tệp đã mở | Ghi chú |
|---|---|---|---|
| `cssparser` 0.37.0 | `MPL-2.0` | `LICENSE` (373 dòng, văn bản MPL 2.0 đầy đủ) | Exhibit A chuẩn ở đầu văn bản; **13/13** tệp `.rs` mang header *"This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0"*; `grep -r "Incompatible With Secondary Licenses"` khớp đúng vị trí văn bản mẫu trong `LICENSE`, không khớp header nào |
| `cssparser-macros` 0.7.0 | `MPL-2.0` | `LICENSE` (373 dòng, giống hệt văn bản của `cssparser`) | **1/1** tệp `.rs` (`lib.rs`) mang cùng header Exhibit A; không Exhibit B |
| `selectors` 0.38.0 | `MPL-2.0` | **KHÔNG có tệp `LICENSE*` nào trong bản `.crate`** — bằng chứng giấy phép duy nhất là header từng tệp nguồn | **16/16** tệp `.rs` mang header Exhibit A giống hai hàng trên; không Exhibit B. NFR15 điều 1 nói "mở tệp giấy phép mà đọc" — với gói này, thứ mở được là HEADER, không phải một tệp `LICENSE`, và điều đó phải ghi ra thay vì để người sau tưởng đã có một tệp riêng được đọc |

Theo đúng AC "bảng Stack có 37 hàng (34+3)" *(🔵 2026-10-21, Story 10.9: con số đã cũ — bảng nay có 50 hàng, đếm lại ở lượt rà NFR15 cuối bên trên)*, mười gói bắc cầu này (bảy dễ dãi + ba MPL-2.0 ở trên) **không** có hàng riêng trong bảng Stack — ba tên gốc (`dom_smoothie`/`chardetng`/`encoding_rs`) là thứ Story 6.1 khai tường minh; bảng con này ghi ra để rà giấy phép của ba gói MPL-2.0 là một PHÉP KIỂM (đường dẫn + `grep` đã chạy), không chỉ một đoạn văn xuôi kể lại.

Lượt rà **TRƯỚC khi thêm dòng vào `Cargo.toml`**, cùng khuôn các lượt trước: mở tệp giấy phép **trong `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/regex-1.13.1/` mà đọc**, không tin trường `license`. `Cargo.lock` (trước khi sửa `Cargo.toml`) đã ghim sẵn `regex 1.13.1` — bắc cầu qua `jieba-rs`/`tantivy-stemmers` (cả hai dùng `regex` cho vị từ khớp mẫu nội bộ của chúng) — nên khai tường minh ở đây **0 byte payload mới**; `regex-automata` 0.4.16/0.4.18, `regex-syntax` 0.8.11 và `regex-lite` 0.1.9 cũng đã có sẵn, không phải hàng mới của lượt này.

Dễ dãi, tương thích GPL v3 theo chiều đi vào. Ghim bằng `=` (`regex = "=1.13.1"`) trong `Cargo.toml` của `core::cleanup` — lock chỉ giữ đúng số này tới lần `cargo update` đầu tiên, đúng quy ước ghim của cả bảng.

Lượt rà **TRƯỚC khi sửa `Cargo.toml`**, cùng khuôn mọi lượt trước: mở tệp giấy phép **trong `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/…` mà đọc**, không tin trường `license`. `cargo tree -i zip` và `cargo tree -i quick-xml@0.41.0` (đo 2026-09-09) xác nhận cả hai vào cây qua ĐÚNG `docx-rs` — khai tường minh ở đây thêm **0 gói, 0 phiên bản** (chỉ đổi từ bắc cầu sang trực tiếp).

Cả hai dễ dãi, tương thích GPL v3 theo chiều đi vào. Ghim bằng `=` trong `Cargo.toml` của `core::docx` — lock chỉ giữ đúng số này tới lần `cargo update` đầu tiên, đúng quy ước ghim của cả bảng. `quick-xml` 0.38.4 (qua `tauri`→`plist`) vẫn ở lại trong `Cargo.lock`, không đổi — khai `0.41.0` tường minh để không thêm một phiên bản thứ ba, không thay thế phiên bản kia.

**Rà NFR15 lượt chín — 2026-09-17, Story 4.3 (khoá API trong keychain, FR67/NFR11).** Sửa lại
provenance của hàng `keyring` ở trên: dấu ✓ cũ đến từ nhãn crates.io ngày 2026-08-02 (dòng mở
đầu §Stack: *"Kiểm chứng trên crates.io và tài liệu chính thức"*) — thứ `AGENTS.md:12` cấm dùng
làm bằng chứng — và hàng đó được ghi TRƯỚC KHI có bất kỳ mã nào gọi `keyring`, nên chưa từng có
lượt rà thật nào đứng sau nó. Rà lại đúng phương pháp mọi lượt trước: mở tệp giấy phép **trong
nguồn ĐÃ TẢI** (`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/…`) mà đọc, không tin
trường `license`. `cargo tree -p keyring` trên macOS (đo 2026-09-16) thêm ĐÚNG BA gói mà không gì
khác trong cây kéo tới: `keyring` 4.1.6 · `apple-native-keyring-store` 1.0.1 · `keyring-core`
1.0.0 — `log`/`security-framework` đã có sẵn qua `tauri`/`reqwest` từ trước. `Cargo.lock` khoá
thêm hai gói của hai nền tảng khác không lên cây macOS (`windows-native-keyring-store` 1.1.0,
`zbus-secret-service-keyring-store` 1.0.0) vì nó giải cho MỌI nền tảng đích, không riêng nền
đang build — cả năm hàng của họ `keyring` đều rà dưới đây, kể cả hai hàng không build trên máy
Ice.

| Crate | Trường `license` | Tệp đã mở | Dòng đầu |
|---|---|---|---|
| `keyring` 4.1.6 | `MIT OR Apache-2.0` | `LICENSE-MIT` · `LICENSE-APACHE` | `Copyright (c) 2016 keyring Developers` (MIT) · `Apache License` (APACHE) |
| `keyring-core` 1.0.0 | `MIT OR Apache-2.0` | `LICENSE-MIT` · `LICENSE-APACHE` | `Copyright (c) 2016 keyring Developers` (MIT) · `Apache License` (APACHE) |
| `apple-native-keyring-store` 1.0.1 | `MIT OR Apache-2.0` | `LICENSE-MIT` · `LICENSE-APACHE` | `Copyright (c) 2016 keyring Developers` (MIT) · `Apache License` (APACHE) |
| `windows-native-keyring-store` 1.1.0 | `MIT OR Apache-2.0` | `LICENSE-MIT` · `LICENSE-APACHE` | `Copyright (c) 2016 keyring Developers` (MIT) · `Apache License` (APACHE) |
| `zbus-secret-service-keyring-store` 1.0.0 | `MIT OR Apache-2.0` | `LICENSE-MIT` · `LICENSE-APACHE` | `Copyright (c) 2016 keyring Developers` (MIT) · `Apache License` (APACHE) |

Cả năm dễ dãi, tương thích GPLv3 chiều vào — hàng `keyring` ở bảng Stack trên nay mang dấu ✓
đúng nghĩa (nguồn đã tải, không nhãn registry); số phiên bản không đổi, đã ghim `=4.1.6` từ
trước Story 4.3. `keyring-core` gia nhập bảng Stack làm một hàng riêng, khai trong
`[dev-dependencies]` — nhánh production KHÔNG khai tên nó ở bất cứ đâu (§Never spec 4.3); mục
đích duy nhất là cài `keyring_core::mock::Store` trong `tests/aiconfig_contract.rs`, SAU khi
lượt gọi `keyring::Entry::new` thật đầu tiên đã khởi tạo xong `LazyLock` của bản `v1` — thứ tự
đó là bắt buộc, không phải tuỳ chọn (đo trong nguồn đã tải: `keyring-4.1.6/src/v1.rs:108-121` +
`keyring-core-1.0.0/src/lib.rs:65-71`, xem doc-comment `[dev-dependencies]` trong `Cargo.toml`
và §Design Notes spec 4.3). `Cargo.lock` không thêm `[[package]]` nào ở lượt này — cả năm tên
đã có mặt từ trước qua nhánh production bắc cầu; chỉ tên `"keyring-core"` gia nhập danh sách
phụ thuộc của gói `auratranslate` (trước đó nó chỉ bắc cầu, chưa khai tường minh ở bất cứ đâu).

SQLite đến từ `libsqlite3-sys` feature `bundled` — phiên bản do crate ghim, không phải SQLite của hệ điều hành. Sàn tối thiểu mà kiến trúc cần: FTS5 `trigram` (≥ 3.34) và `remove_diacritics 0` (≥ 3.27); mọi bản `bundled` hiện hành đều vượt xa.

Ngoài các cờ `-D` mà `build.rs` của `libsqlite3-sys` luôn đặt cho bản `bundled` (trong đó có `SQLITE_DEFAULT_FOREIGN_KEYS=1`), repo chỉ thêm một cờ: `SQLITE_DEFAULT_MEMSTATUS=0`, đặt bằng `LIBSQLITE3_FLAGS` (`force = true`, nên biến cùng tên trong shell không đè được) trong `[env]` của `.cargo/config.toml` ở gốc repo. Cờ tới app, test và `release.yml`; nó cũng tới `tools/dict-build`, nhưng ở đó không guard nào kiểm. Nó bỏ mutex toàn cục mà mọi lần cấp phát của SQLite phải lấy; đổi lại `sqlite3_memory_used`, `sqlite3_memory_highwater`, `sqlite3_soft_heap_limit64`, `sqlite3_hard_heap_limit64` và `sqlite3_status64` ngừng hoạt động, mà app không gọi hàm nào trong số đó. Guard: ca `sqlite_is_built_without_memory_statistics` của `tests/store_contract.rs` đọc `PRAGMA compile_options` qua `Store::open` (Story 11-9).

**Không dùng, đã loại có lý do:** `tauri-plugin-stronghold` (đã khai tử) · `tauri-plugin-keyring` (AD-29) · `tauri-wire` (payload 679 byte) · **`tauri-plugin-sql`** (AD-11 — `rusqlite` trực tiếp, writer nối tiếp trong Rust) · WAL2 (không phải tính năng đã phát hành) · `LIKE` trên đường nóng tra cứu (AD-26).

**Bốn** tên `tauri-*` trên được **cưỡng chế bằng lệnh**, không bằng kỷ luật: `scripts/check-deps.mjs` chạy `cargo tree` và trả mã thoát khác 0 nếu bất kỳ tên nào xuất hiện.

⚠️ **Cổng đó canh MÃ TRONG NHỊ PHÂN, không canh BỀ MẶT IPC** — vị từ của nó là *"tên có mặt trong `cargo tree`"*, và AD-48 §Rule ③ là bằng chứng hai thứ đó khác nhau: `tauri-plugin-fs` ở trong cây mà phơi **0** lệnh. Bề mặt IPC do `src-tauri/tests/config_invariants.rs::main_capability_grants_the_minimum_and_no_plugin_permission` canh, bằng một `assert_eq!` trên đúng ba chuỗi quyền. Hai cổng, hai mệnh đề; đừng đọc cái này như bằng chứng cho cái kia.

⚠️ **Mệnh đề *"kho có 0 plugin Tauri"* hết đúng — sửa ở đây thay vì để nó lặng lẽ sai.** Bốn `tauri-plugin-*` liệt kê ở trên vẫn **cấm nguyên vẹn**, lý do AD-1 + AD-29 không đổi một chữ. `tauri-plugin-wdio-webdriver` là **ngoại lệ đầu tiên và duy nhất**, và nó khác cả bốn ở đúng chỗ quyết định: bốn cái kia tồn tại để **phơi API ra JavaScript trong bản người dùng cài**, còn cái này là một **công cụ đo** mà AD-45 giữ hoàn toàn ngoài bản phát hành bằng hai lớp chặn có cổng canh. Ngoại lệ này **không** nới luật cũ; nó đi qua một luật mới, và luật mới đó đắt hơn chứ không rẻ hơn.

→ chi tiết & bằng chứng: `spine-evidence.md#Stack`

## Structural Seed

### Bản đồ container & vỏ vận hành

```mermaid
graph TB
  subgraph dev["Máy Ice — chạy tay"]
    RAW["nguồn thô: CVDICT · Unihan · CC-CEDICT<br/>viwiktionary · en.wiktionary (1,13 GB)<br/>Thiều Chửu · Cổ hán văn · VietPhrase"]
    TOOL["tools/dict-build<br/>(parser sống ở đây, không vào bản phát hành)"]
    RAW --> TOOL
  end
  subgraph gh["GitHub"]
    REL["Release 'dict-vN'<br/>dict-core.db + mỗi lớp gỡ rời một .db"]
    REPO["repo: mã nguồn + dict-manifest.toml (URL + SHA-256)"]
    CI["GitHub Actions — build công khai (FR107)"]
    RELAPP["Release ứng dụng<br/>.dmg / .msi + SHA-256 (FR105, FR106)<br/>KHÔNG ký số"]
    REPO --> CI
    REL --> CI
    CI --> RELAPP
  end
  subgraph user["Máy người dùng"]
    APP["AuraTranslate — một cửa sổ, ba chế độ"]
    RES[("$RESOURCE/dict/*.db — chỉ đọc")]
    APPD[("$APPDATA — global.db · library-index.db · quick-translation.db")]
    LIB[("thư mục gốc Library — *.atproj/")]
    KC[("OS keychain — API key")]
    APP --> RES
    APP --> APPD
    APP --> LIB
    APP --> KC
  end
  TOOL --> REL
  RELAPP -->|"tải tay + đối chiếu checksum<br/>không tự cập nhật (FR111)"| APP
```

Không có server, không có môi trường staging, không có hạ tầng chạy. "Vận hành" của dự án này gồm đúng ba thứ: **pipeline dữ liệu từ điển**, **CI phát hành**, và **hướng dẫn vượt Gatekeeper/SmartScreen** (FR108).

### Thực thể lõi

```mermaid
erDiagram
  WORK ||--o{ CHAPTER : "chứa"
  WORK ||--o{ GLOSSARY_ENTRY : "tầng Tác phẩm — mang trạng thái bản dịch"
  WORK ||--o{ GLOSSARY_CANDIDATE : "bảng chờ"
  WORK ||--o{ TM_UNIT : "tầng Tác phẩm — cặp mang xuất xứ"
  WORK ||--o{ PROMPT : "tầng Tác phẩm"
  WORK ||--o{ ASSET : "ảnh — file thật trong assets/, mang source_url tuỳ chọn"
  CHAPTER ||--o{ ASSET : "neo vị trí ảnh — độc lập với segment đi kèm"
  CHAPTER ||--o{ SEGMENT : "chứa — segment mang xuất xứ, mốc so và cờ kết đoạn"
  CHAPTER ||--o| SOURCE_ORIGIN : "xuất xứ tài liệu — tác giả · site · URL · ngày đăng"
  WORK ||--o{ READING_MARK : "chỗ đánh dấu khi đọc, phạm vi Tác phẩm"
  READING_MARK }o--|| SEGMENT : "trỏ tới — sống sót khi segment về hưu"
  SEGMENT ||--o{ SEGMENT_VERSION : "lịch sử"
  WORK ||--o{ PROOF_IGNORE : "không phải lỗi, phạm vi Tác phẩm"
  SEGMENT }o--|| ASSET : "alt-text hoặc caption — phân biệt bằng trường vai"
  GLOSSARY_CANDIDATE }o--|| GLOSSARY_ENTRY : "được duyệt thành"
  CHAPTER ||--o| REVIEW_CHAPTER : "bản reviewer sống — tối đa một, lỗi thời khi gộp/tách (AD-52)"
  REVIEW_CHAPTER ||--|{ REVIEW_ROW : "nội dung tệp theo thứ tự — bất biến sau nhập"
  DICT_ENTRY ||--o{ DICT_SENSE : "nhiều từ loại"
  DICT_SENSE ||--o{ DICT_EXAMPLE : "ví dụ theo từ loại"
  DICT_SENSE ||--o{ DICT_CITATION : "trích dẫn có xuất xứ"
  DICT_ENTRY ||--o{ CHAR_IDX : "chỉ mục đảo ngược"
  LIBRARY_INDEX_ROW }o--|| WORK : "dẫn xuất từ"
```

`SOURCE_ORIGIN` là **nguồn sự thật** của xuất xứ tài liệu (FR128); khối ghi nguồn khi xuất (FR131) dựng từ nó lúc chạy, không lưu sẵn (AD-43). `meta.json` vẫn chỉ là cache dẫn xuất (AD-33).

`DICT_*` và `CHAR_IDX` nằm trong các file từ điển chỉ đọc. `WORK` và mọi thứ dưới nó nằm trong `.atproj`. Bản sao tầng Global của `GLOSSARY_ENTRY`, `TM_UNIT`, `PROMPT` nằm trong `global.db`. `LIBRARY_INDEX_ROW` nằm trong `library-index.db` và **dẫn xuất hoàn toàn**.

### Cây nguồn

```text
AuraTranslate/
  src-tauri/
    src/
      commands/        # bề mặt IPC — adapter, không chứa quy tắc nghiệp vụ
      core/
        segment/       # tách, gộp, tách đôi, về hưu (AD-3, AD-4, AD-5)
        matching/      # jieba + stemmer — DÙNG CHUNG (AD-17)
        glossary/      # + bảng chờ đề xuất (AD-20)
        tm/            # khoá theo cặp văn bản (AD-6)
        dict/          # ba nhánh zh (AD-26) + hai nhánh en và vị từ điều phối (AD-44)
                       # không hợp nhất nguồn, không hợp nhất zh với en (AD-19)
        library/       # chỉ mục + quét lại (AD-8)
        export/        # docx/md/TMX + alignment + khối ghi nguồn (AD-43)
        webimport/     # fetcher.rs — ĐIỂM RA MẠNG THỨ BA, không phân tích nội dung
                       # extractor.rs — điểm mở rộng đã đặt tên, v1 một cài đặt
                       # pipeline nhập theo thứ tự cố định (AD-39, AD-40, AD-41)
        ai/            # C6, C7 — KHÔNG module nào khác import (AD-13)
        scope/         # ScopeResolver (AD-18)
        store/         # Writer nối tiếp + Reader pool + checkpoint (AD-11, AD-12)
      ports/           # DictionarySource · TranslationProvider · ProjectStore (AD-2)
    capabilities/      # scope tĩnh (AD-23) — ĐÚNG một tệp main.json, có cổng canh
    resources/dict/    # dict-core.db + mỗi lớp gỡ rời một .db (AD-10)
    tests/             # test tích hợp — hợp đồng, ranh giới, bất biến cấu hình
  src/                 # Vue 3 — chỉ render + state UI (AD-1)
    modes/             # Library · Workspace · ReadingMode · ReviewMode (AD-24)
    panels/            # Source · Lookup · AiTranslation · Editor
    layout/            # dockview: dock/undock/tab/preset (FR17, FR18)
    commands/          # CommandRegistry — MỌI thao tác đăng ký ở đây (AD-34, FR22)
    config/            # adapter IPC phía webview — KHÔNG một khái niệm miền nào
    selftest/          # mũi thăm dò chạy trong webview (scope, sự kiện, fallback font)
    tokens/            # token màu đã kiểm tương phản WCAG AA cả hai theme (AD-34)
    i18n/vi.json       # toàn bộ chuỗi giao diện (NFR16, AD-21)
  scripts/             # TẦNG CƯỠNG CHẾ — 11 cổng `check:*`, mã thoát là phán quyết
  e2e/                 # bộ lái WebDriver trong webview THẬT (AD-45) — chạy tay
  .githooks/pre-push   # cổng chặn lúc push; danh sách cổng thứ ba, canh bởi check:gates
  tools/dict-build/    # parser sống ở đây, không vào bản phát hành (AD-25)
  dict-manifest.toml   # URL + SHA-256 + phiên bản nguồn thô (AD-25)
```

> **Ba nhánh `scripts/` · `e2e/` · `.githooks/` là *tầng cưỡng chế*, không phải mã sản phẩm** — chúng không mang một quy tắc nghiệp vụ nào và không đi vào bản phát hành. Ghi vào cây nguồn vì một lượt rà soát đọc cây này trước khi đọc bất cứ thứ gì khác, và ba nhánh vô hình là ba nhánh không ai bảo trì. `src/config/` và `src/selftest/` cũng vắng mặt tới lượt này: cả hai sinh ra ở Story 1.5/1.8 kèm lý do ghi ở `deferred-work.md`, nhưng lý do nằm trong sổ nợ thì không thay được một dòng trong cây nguồn.

## Capability → Architecture Map

| Nhóm năng lực | Lives in | Governed by |
|---|---|---|
| **C1** Library | `core/library/`, `core/segment/`, `core/webimport/`, `src/modes/Library`, `ReadingMode` | AD-7, AD-8, AD-9, AD-24, AD-27, AD-28, AD-32, AD-33, AD-34, AD-37, AD-39, AD-40, AD-41, AD-42, AD-43, AD-58, AD-61 |
| **C2** Workspace | `core/segment/`, `src/panels/`, `src/layout/` | AD-1, AD-3, AD-4, AD-5, AD-24, AD-31, AD-32, AD-34, AD-35, AD-37, AD-39, AD-42, AD-55, AD-58 |
| **C3** Dictionary & Lookup | `core/dict/`, `ports/DictionarySource`, `resources/dict/` | AD-2, AD-10, AD-19, AD-25, AD-26, AD-27, AD-44, AD-69, AD-71 |
| **C4** Glossary | `core/glossary/`, `core/scope/`, `core/matching/`, `core/dict/`, `core/convention/` | AD-17, AD-18, AD-20, AD-36, AD-44, AD-48, AD-49, AD-54, AD-57, AD-63, AD-66, AD-67 |
| **C5** Translation Memory | `core/tm/`, `core/matching/`, `core/scope/` | AD-6, AD-17, AD-18, AD-31, AD-51, AD-57, AD-63 |
| **C6** AI & Smart RAG Injector | `core/ai/`, `ports/TranslationProvider` | AD-2, AD-13, AD-14, AD-15, AD-22, AD-29, AD-36, AD-57, AD-63, AD-64, AD-65, AD-66, AD-68 |
| **C7** AI Proofreader | `core/ai/`, `core/segment/` | AD-3, AD-13, AD-14, AD-22, AD-47, AD-49, AD-50, AD-53, AD-56, AD-68 |
| **C8** Cầu nối Reviewer | `core/export/`, `src/modes/ReviewMode` | AD-6, AD-16, AD-20, AD-24, AD-31, AD-34, AD-37, AD-38, AD-42, AD-43, AD-48, AD-51, AD-52, AD-63 |
| **C9** Dự án & dữ liệu | `core/store/`, `ports/ProjectStore`, `core/scope/` | AD-7, AD-8, AD-9, AD-11, AD-12, AD-23, AD-28, AD-30, AD-31, AD-32, AD-33, AD-35, AD-37, AD-39, AD-41, AD-43, AD-54, AD-55, AD-56, AD-57, AD-68 |
| **C10** Phát hành & tin cậy | `tools/dict-build/`, `dict-manifest.toml`, GitHub Actions | AD-10, AD-15, AD-25, AD-41, AD-69, AD-71 |

## Deferred

| Hoãn cái gì | Vì sao chờ được | Điều kiện mở lại |
|---|---|---|
| **Thư viện cho đường ĐỌC `.docx`** | `docx-rs` 0.4.22 (ghim, tương thích GPLv3) **có** `read_docx` và đủ kiểu `Table` · `TableRow` · `TableCell` · `TableCellContent`, nên AD-38 khả thi về nguyên tắc. Nhưng crate này **định vị là bộ ghi**, tài liệu nội tuyến chỉ 5,53%, và hệ sinh thái đã sinh ra fork chuyên đọc (`docx-reader`) — dấu hiệu đường đọc là phần yếu. AD-37 và AD-38 **không ràng buộc crate nào**: bất biến là *cấu trúc đoạn được lưu* và *kiểm hình dạng ở cổng vào trước mọi lệnh ghi*, đúng với bất kỳ thư viện nào | **Mũi thăm dò trước Giai đoạn 5:** đọc thử một `.docx` bảng hai cột thật, lấy được số hàng và số đoạn trong từng ô. Không đạt thì rà `docx-reader` hoặc `rdocx` — **cả hai chưa xác nhận giấy phép**, phải rà GPLv3 (NFR15) trước khi đưa vào Stack, cùng khuôn với hàng SSE |
| ~~**Thư viện bóc nội dung chính** (FR123)~~ | ✅ **ĐÃ ĐÓNG 2026-09-03 (Story 6.1)** — xem `deferred-work.md` | — |
| ~~**Thư viện phát hiện bảng mã** (FR126)~~ | 🟡 **Đã ghim 2026-09-03 (Story 6.1), CHƯA đo được** — `chardetng` 1.0.0 GHIM cùng lượt. `fixtures/encoding/` **0 mẫu**: Story 6.1 không tự sinh fixture GBK/Big5 (cấm tường minh — mã hoá ngược từ UTF-8 rồi tự đọc lại là một vòng tròn) và Ice chưa cấp tệp `.txt` thật. Bàn đo (`chardetng_records_the_true_and_guessed_label_of_every_encoding_fixture_or_fails_loudly_on_zero_samples`) xác nhận hành vi đúng cho ca 0 mẫu: thoát mã **101** (khác 0), phân biệt được với "đã đo, tỉ lệ 0%". Nợ chuyển sang `deferred-work.md`, chủ **Ice** — cấp fixture rồi chạy `cargo test --test webimport_probe -- --ignored --nocapture` | Ice cấp `.txt` GBK/Big5 thật vào `6-1-ban-do/fixtures/encoding/` (quy ước tên ở `README.md` của thư mục đó), rồi chạy lại bàn đo — không mở lại câu hỏi crate, chỉ còn thiếu số đo |
| ~~**HTTP client cho `Fetcher`**~~ | ✅ **ĐÃ ĐÓNG 2026-09-03 (Story 6.1)** — xem `deferred-work.md` | — |
| ~~**Ranh giới Chương ở đường nhập song ngữ** (FR115)~~ | ✅ **ĐÃ ĐÓNG 2026-08-03** — xem `deferred-work.md` | — |
| ~~**Hành vi khi một link trong danh sách hỏng** (404, timeout, tường chặn)~~ | ✅ **ĐÃ ĐÓNG 2026-09-06 (Story 6.7)** — xem `deferred-work.md` | — |
| ~~**`similar` vs `dissimilar`** cho Diff Viewer~~ | ✅ **ĐÃ ĐÓNG 2026-10-08 (Story 8.1)** — giữ `similar`; số đo chữ Việt dày dấu ở `ad-51-draft.md` Phần 7, không có cặp review thật (Ice chấp nhận); độ mịn theo AD-51 mục 7 | — |
| **Thuật toán segment alignment** (FR91) | Mẫu ngành đã chốt (*máy khớp, người sửa*); chi tiết thuật toán không tạo ra divergence giữa các đơn vị khác | Giai đoạn 5 |
| **Ngưỡng kích thước WAL buộc checkpoint** (AD-12) **+ nhịp flush cụ thể** (AD-35) | Chỉ dò được bằng đo trên Editor thật, giống cách Giai đoạn 0 xử lý trigram. Hai thứ này đo trên **cùng một** Editor và đánh đổi lẫn nhau — phải dò cùng lúc sao cho đạt NFR18 (mất ≤ 5 s) mà không phạm NFR2 (không frame nào vượt 50 ms) | Giai đoạn 2 |
| **Ngưỡng NFR3, NFR4, NFR5** (`[A6] [A7] [A8]`) | Ngưỡng tạm đã đủ để nghiệm thu; PRD đã ghi đường đóng | Q4 — đo trên thư viện thật ở Giai đoạn 3 |
| ~~**HVTĐTD** (Q3)~~ | ✅ **ĐÃ ĐÓNG 2026-08-02** — xem `deferred-work.md` | — |
| **Thư viện editor cho cột bản dịch của lưới** | Editor theo segment, không phải rich text tự do — yêu cầu hẹp hơn nhiều so với dự đoán ban đầu. AD-31 đã cố định hợp đồng trạng thái mà editor phải tuân, nên lựa chọn thư viện không lan ra ngoài module | Giai đoạn 2 |
| **Cách phân tích khung SSE** | `reqwest` đã ghim; các crate SSE mà research nêu (`reqwest-sse`, `sseer`) **chưa xác nhận giấy phép** — không được đưa vào Stack khi chưa rà GPLv3 (NFR15). Phân tích khung SSE bằng tay cũng là phương án hợp lệ và tránh hẳn một phụ thuộc chưa vetted. AD-22 đã cố định phần bất biến (Channel, không auto-reconnect, huỷ được) | 🔵 **Giai đoạn 2c** — rà giấy phép trước khi thêm. |
| **Chiến lược ảo hoá danh sách dài** (2000 Chương, Chương nhiều nghìn segment) | Là quyết định trình bày trong một module, không phải hợp đồng giữa các module. 🔵 2026-10-23 (Ice chọn, không thành AD): lưới đối chiếu chia khối khoảng 200 hàng, giữ subgrid trong mỗi khối, không ảo hoá; thay quyết định #1 của Story 2.5b. Trên trang tổng hợp 9.850 hàng, một phím tốn 10 / 15 / 3 ms (WKWebView hệ điều hành / WebKit 627 / Chromium) so với 468 / 998 / 172 ms khi dùng một subgrid nguyên khối (`research-go-cham-luoi-subgrid-webkit/`, mục D4). Ngoài lưới vẫn chỉ đọc vùng chọn theo segment id; cách bề mặt vùng chọn và Kiểm F đổi theo nhiều khối do story chia khối của Epic 2 quyết, sau khi prototype trong app đạt số | Story chia khối lưới, Epic 2 |
| ~~**Dung lượng và giấy phép font nhúng**~~ | ✅ **ĐÃ ĐÓNG 2026-08-03 (Story 1.1)** — xem `deferred-work.md` | — |
| ~~**Biến thể vùng cho Source Han Serif**~~ | ✅ **ĐÃ ĐÓNG 2026-08-03 (Story 1.1)** — xem `deferred-work.md` | — |
| **Stemming trên đường tra cứu TỪ ĐIỂN tiếng Anh** (AD-44 ③) | Đo thật 2026-08-05: nó mua được **~0 recall**. Đầu ra Porter không phải một từ *(`dictionari` · `studi` · `happi` đều ⇒ **0** hàng)*, còn thứ thật sự phủ FR40 là một **tính chất của corpus** — Wiktionary đã có sẵn mọi dạng biến thể làm đầu mục riêng, **16/16** mẫu thử gồm cả bất quy tắc. Một phụ thuộc trên đường nóng đổi lấy 0 là một phép đánh đổi âm. AD-44 không cấm stemming vĩnh viễn — nó ghi **số đo** làm lý do để lần mở lại là một quyết định có bằng chứng, không phải một lượt "vá thiếu sót" | **Nguồn từ điển tiếng Anh THỨ HAI** vào bản phát hành: đo lại tỉ lệ đầu mục là dạng biến thể trên nguồn đó *(hôm nay: 7.656 `-ing` · 8.855 `-ed` · 19.616 `-s` · 228 `-est` trên 119.039)*. Nghèo hơn hẳn ⇒ mở lại, và lúc đó cân **cả** phương án đánh chỉ mục stem lúc build *(đắt: đổi `schema.rs`, dựng lại `dict-core.db`, điền lại `[base].sha256`, đo lại NFR6)* |
| **Cụm từ nhiều chữ ở đường tra cứu tiếng Anh** | **8.283** đầu mục tiếng Anh chứa dấu cách. Chúng đi nhánh tra chính xác như mọi đầu mục khác và AD-44 không cần một nhánh riêng cho chúng — nhưng hành vi khi người dùng bôi đen một **cụm** thì chưa đo, và đó là câu hỏi về *chọn gì để tra* chứ không phải về *tra thế nào*, tức thuộc Auto-Lookup | Story 1.18 (Auto-Lookup) — đo trên văn bản tiếng Anh thật cùng lượt với ngưỡng bôi đen |
| **Nhiều thư mục gốc Library** | AD-23 đã cho phép về mặt cấu trúc; có cần hay không là câu hỏi sản phẩm | Sau khi dùng thật |
| **Cấu trúc chi tiết chỉ mục FTS cho tìm kiếm Library** | AD-27 đã cố định phần bất biến (phân biệt dấu là chính); phần còn lại là hình dạng bảng mà code sở hữu | Giai đoạn 3 |
| **Nguyên nhân gốc vòng phản hồi đứt** (Q1) | PRD để ngỏ có chủ ý; FR95 + AD-20 khiến câu trả lời không chặn tiến độ | — |
| **FR71 cho lượt quét Proofreader** (xem prompt cuối cùng đã gửi) | AD-68 giữ prompt quét là hàm thuần (AD-14), nên dựng lại được từ thân bộ đã ghi trên `proof_scan` cộng hằng số; chưa ai cần màn đó để chẩn đoán | Ice cần xem prompt của một lượt quét có chỉ dẫn tuỳ chỉnh để tìm vì sao kết quả sai |
| **Chèn U+200B vào nguồn và bản dịch của lượt quét** | AD-68 mục 5 chỉ chèn cho dòng của chỉ dẫn; `rag.rs` chưa chèn cho nguồn và bản dịch từ trước AD-68. Một câu có dòng đúng bằng một dấu SOURCE hay TEXT là hiếm | Gặp một lượt quét lệch khối vì chữ của câu trùng dấu |

→ chi tiết & bằng chứng: `spine-evidence.md#Deferred`

## Tệp anh em

- `spine-evidence.md` — bằng chứng và lý do của từng AD, trỏ từ spine bằng `spine-evidence.md#…`
- `.memlog.md` — nhật ký phiên viết spine
- `reviews/` — các lượt review spine (`review-ad-44`, `review-ad-49-*`, `review-ad-50-*`, ba lượt `review-*-2026-08-03b`, `review-ad-54-57-*-2026-10-13`, và `review-ad-58-*-2026-10-25`)
