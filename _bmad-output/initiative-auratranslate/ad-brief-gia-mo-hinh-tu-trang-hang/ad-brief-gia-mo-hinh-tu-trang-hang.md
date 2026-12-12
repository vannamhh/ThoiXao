---
title: "AD-75 (nháp) — Đọc giá mô hình từ trang giá của chính hãng: điểm ra mạng thứ tư"
type: ad-brief
template: decision-record
status: final
created: 2026-12-12
updated: 2026-12-12
sources:
  - _bmad-output/initiative-auratranslate/plan-chon-nha-cung-cap-va-mo-hinh-chi-nhap-khoa.md
  - _bmad-output/initiative-auratranslate/architecture-auratranslate/architecture-auratranslate.md (§AD-2, §AD-15, §AD-40, §AD-41)
  - _bmad-output/initiative-auratranslate/prd-auratranslate/prd-auratranslate.md (bảng NFR, hàng "Kết nối mạng")
  - src-tauri/src/core/ai/pricing.rs
  - src-tauri/src/core/webimport/domain_log.rs
---

# AD-75 (nháp) — Đọc giá mô hình từ trang giá của chính hãng

## Status

**accepted**: Winston soạn, Ice ký ngày 2026-12-12 (phương án A; câu hỏi mở 1a, 2a, 3a). Đã viết vào spine ở §AD-75, kèm dòng 🔵 ở §AD-2, §AD-15, §AD-40 và hàng "Kết nối mạng" của PRD. Không qua Reviewer Gate riêng.

## Context

- **Quyết định của Ice (2026-12-12):** danh sách mô hình ở Cài đặt › AI hiện giá. Giá đọc qua mạng từ trang giá chính thức của chính hãng, theo cùng thao tác tải danh sách (`GET {endpoint}/models`). Quyết định này thay quyết định ngày 2026-09-22, tức câu "không bao giờ fetch giá" ở đầu `pricing.rs`.
- **AD-15** khai đúng ba điểm ra mạng: adapter `TranslationProvider`, kiểm tra bản mới, `Fetcher` của đường nhập URL. AD-15 ghi "không có điểm thứ tư". Hàng "Kết nối mạng" của PRD cũng ghi "đúng ba chỗ".
- **AD-2** khai đúng ba port. **AD-40** khai `Fetcher` là "đúng một, mãi mãi" cho đường nhập URL, với allowlist sống theo một lần nhập (AD-41).
- **Trang giá là một host khác endpoint AI.** Ví dụ: endpoint Gemini là `generativelanguage.googleapis.com`, còn trang giá là `ai.google.dev`. Vì vậy lời gọi này không nằm trong điểm (1).
- **Số đo 2026-12-12** (curl không đăng nhập, User-Agent chung; mã mô hình đếm bằng `grep -oF`):

| Hãng | URL | Kích thước | Giá có trong HTML | Mã API có trong trang |
|---|---|---|---|---|
| Anthropic | `platform.claude.com/docs/en/about-claude/pricing` | 805 KB | có | `claude-haiku-5-5` ×16 |
| OpenAI | `developers.openai.com/api/docs/pricing` | 615 KB | có | `gpt-6.1-sol` ×9 |
| OpenAI (trang tiếp thị) | `openai.com/api/pricing/` | 860 KB | có | `gpt-5.4-nano` ×0 ⇒ không dùng được |
| Gemini | `ai.google.dev/gemini-api/docs/pricing` | 159 KB | có | `gemini-3.8-flash` ×13 |
| xAI | `docs.x.ai/docs/models` | 229 KB | có | `grok-4.7` ×24 |
| Mistral | `mistral.ai/pricing` | 657 KB | chỉ 11 số tiền, giá do JavaScript vẽ | `mistral-large` ×1 |
| OpenRouter | không cần trang riêng: response `/models` mang giá | 927 KB | 443/466 mô hình | id chính là khoá |

- **Nhật ký mạng của app:** Cài đặt › Quyền riêng tư hiện "Đã gọi ra mạng". Câu mở đầu của nó ghi "ghi mọi lần gọi". Nhật ký sống theo phiên, ở `core/webimport/domain_log.rs`, và hiện chỉ có hai loại `page` và `image` của đường nhập URL.

## Decision drivers

1. Có thể kiểm bằng test rằng app chỉ gọi host đã khai, và chỉ khi người dùng bấm (cùng lý do với AD-41).
2. Không có trường hợp "rỗng im lặng": đọc trượt phải hiện ra cho người dùng, không bao giờ thành giá 0.
3. Đúng ý Ice: giá lấy từ trang của chính hãng, không qua bên thứ ba.
4. Không gửi khoá API hay dữ liệu người dùng tới host trang giá.
5. Giữ các ranh giới đã có: ba port của AD-2, `Fetcher` dành riêng cho nhập URL (AD-40).

## Options considered

| Phương án | Ưu | Nhược |
|---|---|---|
| **A. Điểm (4) mới: module `core/ai/pricefetch/`.** Tách đôi như AD-40: `fetch` chỉ chạm mạng; mỗi hãng một hàm `parse_<hãng>` thuần, chỉ đọc byte. Không trait hoá. | Allowlist cố định lúc build, test được. Không đụng `Fetcher`. Số port vẫn là ba. | Thêm một điểm ra mạng. Cần sửa AD-15 và PRD. Bốn bộ đọc HTML sẽ gãy khi hãng đổi giao diện. |
| **B. Gộp vào điểm (1): adapter `TranslationProvider` gọi luôn trang giá.** | Không tăng số điểm trên giấy. | Adapter hiện chỉ biết endpoint của người dùng. Gộp vào thì nó vừa gọi API vừa phân tích HTML, đúng kiểu dính mà AD-40 (a) cấm. Câu "ba điểm" thành sai một cách khó thấy. |
| **C. Dùng lại `Fetcher` của nhập URL.** | Có sẵn allowlist, nhật ký và các giới hạn. | Allowlist của `Fetcher` sống theo một lần nhập, tầng 1 do người dùng dán. Thêm tầng "trang giá" làm sai luật "đúng một, mãi mãi" và trộn hai mục đích trong một nhật ký. |
| **D. Danh mục OpenRouter cho mọi hãng.** | Một bộ đọc JSON thay cho bốn bộ đọc HTML. Có giá cho 443 mô hình. | Trái quyết định của Ice: đây là bên thứ ba, không phải trang của hãng. Vẫn là một điểm ra mạng mới. |
| **E. Không làm: chỉ dùng bảng đóng gói có ngày.** | Không cần AD nào. Không có gì gãy theo giao diện của hãng. | Ice đã bác ngày 2026-12-12. |

## Decision

Winston nghiêng về **phương án A**. Ice quyết khi ký.

1. **Chỗ đặt.** `core/ai/pricefetch/` có hai phần.
   - **`fetch`:** chỉ chạm mạng.
   - **`parse_<hãng>`:** mỗi hãng một hàm thuần, chuyển byte thành `Vec<(model_id, giá vào, giá ra)>` theo USD cho 1M token.

   `fetch` không phân tích nội dung; `parse_*` không chạm mạng. Đây không phải port, nên AD-2 vẫn là ba port. AD-15 thành **bốn** điểm ra mạng.
2. **Allowlist** là một hằng số lúc build, mỗi hãng một cặp `(host, path)`: `platform.claude.com`, `developers.openai.com`, `ai.google.dev`, `docs.x.ai`.
   - Gặp chuyển hướng ra ngoài cặp đó ⇒ từ chối.
   - Không gửi khoá API, cookie hay dữ liệu Tác phẩm. User-Agent là tên chung.
   - Trần 10 s và 4 MiB, cùng khuôn với lượt thử kết nối.
3. **OpenRouter:** giá đọc từ chính response `/models` ở điểm (1), không gọi thêm. Ollama, LM Studio và Endpoint khác không đọc giá.
4. **Chỉ theo cú bấm.** Đọc giá chạy đúng một lượt cho mỗi lần tải danh sách mô hình, và tải danh sách chỉ xảy ra khi người dùng bấm.
   - Mở Cài đặt không gọi mạng.
   - Không tải nền, không làm mới định kỳ.
5. **Đọc trượt hiện ra cho người dùng.** Có ba trường hợp:
   - Một mô hình không có trên trang ⇒ "chưa có giá".
   - Bộ đọc ra 0 hàng cho cả trang ⇒ câu riêng "Không đọc được bảng giá của <hãng>", phân biệt với lỗi mạng.
   - Giá đọc được ≤ 0 hoặc không phải số ⇒ coi như không có giá.

   Không chỗ nào hiện 0 thay cho "không biết".
6. **Bảng đóng gói ở lại làm dự phòng.** Bảng giữ `PRICES_AS_OF`. Khi không đọc được giá mới, danh sách hiện giá bảng kèm nhãn ngày của bảng. Đầu `pricing.rs` bỏ câu "không bao giờ fetch" và trỏ về AD-75.
7. **Nhớ giá và hiện tuổi.** Giá đọc được nằm trong bộ nhớ của phiên. Danh sách ghi "Giá đọc lúc HH:MM từ <host>". `estimate_cost_usd` (dòng chi phí sau mỗi lượt dịch) vẫn đọc bảng đóng gói ở bản này. Đổi nó sang giá vừa đọc là câu hỏi mở 2.

## Consequences

- **Dễ hơn:**
  - Người dùng thấy giá hiện hành mà không phải chờ bản phát hành mới.
  - Bảng đóng gói không cần cập nhật tay mỗi lần hãng đổi giá.
- **Khó hơn:**
  - Có bốn bộ đọc HTML sẽ gãy khi hãng đổi giao diện. Mục 5 làm chỗ gãy hiện ra, nhưng sửa vẫn cần một bản phát hành.
  - Mistral chưa có nguồn đọc được (câu hỏi mở 1).
- **Chi phí:**
  - Mỗi lần tải danh sách tốn thêm một request 159–805 KB.
  - Fixture HTML cho test, khoảng 1,8 MB nếu giữ nguyên trang; chỉ giữ đoạn bảng giá thì nhỏ hơn nhiều.
- **Việc kéo theo:**
  - Sửa AD-15 (bốn điểm), thêm dòng 🔵 vào AD-2 và AD-40.
  - John chạy correct-course cho hàng "Kết nối mạng" của PRD và NFR19.
  - Viết lại đầu `pricing.rs`.
  - Thêm loại mới vào nhật ký mạng (câu hỏi mở 3).
- **Người kế thừa sẽ cần biết:** ngày chụp fixture, URL chính xác của từng trang, và lý do trang tiếp thị `openai.com/api/pricing/` bị loại (không có mã API).

## Confirmation

Bốn test canh quyết định này:

1. **Allowlist:** `fetch` từ chối host ngoài hằng số, và từ chối chuyển hướng ra ngoài.
2. **Chỉ theo cú bấm:** mở Cài đặt và `ai_config_get` không gây lượt `fetch` nào. Đếm qua seam `fetch`.
3. **Bộ đọc:** mỗi `parse_<hãng>` chạy trên fixture lưu ngày 2026-12-12 và ra đúng giá của ít nhất một mô hình đã đối chiếu tay. Một fixture "trang đổi giao diện" ra 0 hàng và dẫn tới câu "Không đọc được bảng giá".
4. **Giá ≤ 0:** ra `None`, không bao giờ `Some(0.0)`.

Đối chứng đỏ: gỡ thật phép kiểm host trong `fetch` thì test (1) phải đỏ, và đỏ đúng vì host lạ được gọi.

## Links

- §AD-15, §AD-2, §AD-40, §AD-41 trong [spine](../architecture-auratranslate/architecture-auratranslate.md)
- Plan đang chờ: [plan-chon-nha-cung-cap-va-mo-hinh-chi-nhap-khoa.md](../plan-chon-nha-cung-cap-va-mo-hinh-chi-nhap-khoa.md)
- Bảng đóng gói và quyết định 2026-09-22: `src-tauri/src/core/ai/pricing.rs`

## Open questions

✅ Cả ba đã đóng ngày 2026-12-12, Ice chọn theo đề xuất:
1. Mistral: dùng giá bảng đóng gói kèm ngày, không đọc trang.
2. Dòng chi phí sau lượt dịch: vẫn đọc bảng đóng gói; ghi giá vừa đọc xuống `global.db` là story sau.
3. Nhật ký "Đã gọi ra mạng": ghi lượt đọc giá với loại "Bảng giá".
