---
title: 'Dịch một câu trả về ba bản diễn đạt khác nhau'
type: 'feature'
ticket: ''
created: '2026-11-29'
status: 'done'
baseline_revision: '98a0e83fa8fb418e8bb053d009e9010503cfdbe9'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context:
  - '{project-root}/src/AGENTS.md'
  - '{project-root}/src-tauri/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Lệnh "Dịch" một câu chỉ trả về một bản. Muốn so cách diễn đạt khác, người dịch phải dịch lại, và lượt sau xoá kết quả lượt trước.

**Approach:** Một lần bấm "Dịch" trả về ba bản cùng nghĩa, khác cách diễn đạt, hiện cạnh nhau ở panel AI. Người dịch đưa bản mình chọn sang Editor.

**Quyết định của Ice (2026-11-29):**
- Một lượt gọi trả ba khối, không gọi ba lượt.
- Nút và lệnh "Dịch" một câu luôn ra ba bản; không có nút riêng.
- Ba bản khác nhau tự do về từ ngữ và cấu trúc câu, giữ đúng sắc thái nguồn; không có văn phong đặt tên.
- Đổi giữa các bản của cùng lượt không hỏi ghi đè khi ô đang giữ nguyên văn một bản khác của lượt đó; sửa dù một chữ thì vẫn hỏi.

## Boundaries & Constraints

**Always:**
- Trước dòng mã đầu tiên: AD mới (số 70) do Winston viết, đổi AD-65 mục 5 và thêm 🔵 ở đó; correct-course thêm một FR (162) và 🔵 ở FR72/FR73.
- Chữ chỉ lấy từ khối đã đánh dấu, không bao giờ lấy chữ ngoài khối hay khối `CONTEXT` (AD-65 Prevents 3).
- Ba bản dùng chung câu kề, Glossary và TM; không bản nào được bỏ thuật ngữ đã chốt.
- Chỉ dẫn ba bản viết bằng tiếng Việt, dạng mẫu nhiều dòng (xem Design Notes).
- Phép so "ô còn nguyên văn một bản" chạy ở Rust, trong cùng transaction với lượt ghi.
- Không tự ghi vào Editor (FR72), không tự thử lại (AD-22), huỷ được, chữ hiện dần (FR74). Đưa sang Editor giữ AD-47.
- Nhận được ít hơn ba bản là một trạng thái có tên, không im lặng.
- Màn Xem prompt và "Gửi lại" dùng đúng chuỗi đã gửi (FR71, FR145).

**Never:**
- Không đổi dịch vùng chọn, cả Chương, thử lại của lô, dịch nhanh (AD-64), Proofreader.
- Không dùng tham số `n` của API: nhà cung cấp tương thích OpenAI không hỗ trợ đồng đều.
- Không lưu các bản không chọn vào `.atproj` hay TM.
- Không gộp nội dung mới vào `BLOCK_FORMAT_INSTRUCTION` (lô và dịch nhanh đang dùng).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Đủ ba | khối 1, 2, 3 đóng | ba thẻ theo thứ tự, mỗi thẻ đưa sang Editor được | — |
| Thiếu | chỉ 1 hoặc 2 khối hợp lệ | hiện bản có, dòng "Nhận được N trên 3 bản" | không phải lỗi |
| Không có khối nào | chữ trơn, hoặc mọi khối rỗng | không hiện chữ nào | `ai_translate.result_missing` |
| Lặp chỉ số | khối 2 xuất hiện hai lần | bỏ riêng bản 2 | như "Thiếu" |
| Chỉ số lạ | khối 4 | bỏ | như "Thiếu" |
| Bản còn chữ Hán | nguồn có chữ Hán, bản 2 còn chữ Hán (`has_han`) | thẻ 2 mang cờ còn chữ Hán, vẫn đưa sang được | — |
| Hai bản trùng | chữ bản 1 và 2 giống hệt | giữ một | như "Thiếu" |
| Luồng dừng giữa khối 3 | bản 3 chưa đóng, hoặc `finish_reason` khác `stop` | giữ cả ba; chỉ bản cuối mang cờ có thể bị cắt | — |
| Huỷ giữa chừng | đã có bản 1, đang chảy bản 2 | giữ chữ đã nhận, đưa sang được | — |
| Lỗi mạng giữa chừng | đã có bản 1 | chữ ở lại trên màn, không đưa sang được (như hôm nay) | `role="alert"` |
| Đổi câu | tiêu điểm sang câu khác | thẻ ẩn, không đưa sang nhầm câu | — |
| Đổi bản, chưa sửa | ô bằng đúng bản 1, đưa bản 2 sang | ghi ngay, không hỏi | — |
| Đổi bản, đã sửa | ô khác mọi bản của lượt | hỏi ghi đè như hôm nay | chưa ghi byte nào |
| Phím cũ | `Mod+Shift+Enter` | đưa bản đầu tiên hợp lệ; kết quả lô mới hơn vẫn thắng | — |

</frozen-after-approval>

## Code Map

- `architecture-auratranslate/architecture-auratranslate.md` §AD-70 (grep `### AD-70`, khoảng 106 dòng) -- hợp đồng chi tiết và ca test (a)–(s); bắt buộc đọc, không đọc phần còn lại của spine.
- Ba pha, mỗi pha một agent mới, bàn giao qua `handoff-dich-mot-cau-ra-ba-ban-phases.md` (đã xoá 2026-12-26 sau khi plan được ký, còn trong git ở `6c2f340f`): (1) Rust gồm mã và test Rust; (2) Webview gồm mã, i18n, command; (3) test webview, e2e và đối chứng đỏ bằng phép gỡ thật. Không commit.
- `tests/frontend/`, `e2e/specs/` -- nút `data-ai-translate-promote` giữ nguyên (cũng là đường chuột của kết quả lô).

- `src-tauri/src/core/ai/batch.rs:38-49` -- `BLOCK_FORMAT_INSTRUCTION`, `system_with_block_format`; thêm chỉ dẫn và hàm riêng cạnh đó. `BlockStream` đã đọc mọi chỉ số, không đổi.
- `src-tauri/src/commands/aiprompt.rs:525-651` -- `assemble_and_record_prompt_with_tm` dựng system của đường một câu (`:617`); lô dựng system ở `aitranslate.rs:2449`, không chạm.
- `src-tauri/src/commands/aitranslate.rs:804-896` -- `run_translate_call`, `SingleRun`: đang lọc khối 1. `:2654` `single_run_outcome_wire`; `:2703`, `:2800` hai lệnh wire (`Channel<String>`).
- `src-tauri/src/commands/segment/targets.rs:378-445` -- `promote_inner`, câu hỏi ghi đè (`is_unsigned_draft`).
- `src-tauri/tests/ai_boundary.rs:523-546` -- danh sách tên được mượn từ `core::ai::batch`.
- `src/config/aitranslate.ts` -- kiểu `AiTranslateOutcomeWire`, hai adapter một câu.
- `src/aiTranslateState.ts` -- chủ duy nhất của chữ một câu. `src/aiTranslateHandlers.ts:79-107` -- đưa sang Editor. `src/panels/AiTranslationPanel.vue:638-667` -- thẻ kết quả.
- Nơi đọc chữ khác: `src/conventionSuggestionMarks.ts:48` (một mục mỗi câu, nay phải quét ba bản: một lượt gọi mỗi bản vì wire khoá theo `segment_id`), `src/AiPromptInspectorOverlay.vue:248`, `src/panels/editorPanelState.ts:428`.
- `src/commands/index.ts:5430,6040` -- `@click` chỉ được là `dispatch('<id>')` (Kiểm A), nên mỗi bản một command, có điểm chuột (AD-62).

## Tasks & Acceptance

**Execution:**
- [x] spine, PRD -- AD-70 (Winston), FR162 (correct-course) -- AGENTS.md bắt buộc, trước mã
- [x] `src-tauri/src/core/ai/batch.rs`, `commands/aiprompt.rs` -- chỉ dẫn ba bản và system của đường một câu
- [x] `src-tauri/src/commands/aitranslate.rs` -- mảnh chữ mang số bản; kết quả `Done` mang danh sách bản cuối cùng (chỉ số, chữ, cờ cắt, cờ chữ Hán)
- [x] `src-tauri/src/commands/segment/{targets,wire}.rs`, `src/config/segment.ts`, `src/panels/editorPanelState.ts` -- `promote_ai_translation` nhận thêm danh sách bản cùng lượt; `is_unsigned_draft` bỏ qua khi chữ đang lưu bằng đúng một bản
- [x] `src-tauri/tests/ai_translate_contract.rs`, `ai_prompt_contract.rs`, `ai_boundary.rs`, test của `promote` -- mọi hàng của ma trận
- [x] `src/config/aitranslate.ts`, `src/aiTranslateState.ts` -- ba ô chữ; `Done` thay chữ đã chảy bằng danh sách của Rust
- [x] `src/aiTranslateHandlers.ts`, `src/commands/index.ts`, `src/main.ts`, `src/i18n/vi.json` -- ba command `ai.translate.promote_variant_1..3`
- [x] `src/panels/AiTranslationPanel.vue`, `src/conventionSuggestionMarks.ts`, `src/AiPromptInspectorOverlay.vue` -- ba thẻ, dấu quy ước từng thẻ, tab Kết quả đủ ba bản
- [x] `tests/frontend/` -- aiTranslate, conventionSuggestionMarks, aiPromptInspectorScreen; một ca e2e dựng panel thật

**Acceptance Criteria:**
- Given một câu đang chọn, when bấm "Dịch", then đúng một dòng token/chi phí hiện cho cả lượt và bằng tổng thật nhà cung cấp trả.
- Given ba thẻ, when bấm "Đưa sang bản dịch" ở thẻ 2, then Editor nhận nguyên văn bản 2 và hai thẻ kia còn trên màn.
- Given một lượt lô hoặc cả Chương, when so prompt với trước thay đổi, then giống từng byte.
- Given seam đọc khối 2 và 3 bị gỡ thật, when chạy test hợp đồng, then đỏ vì thiếu bản.

## Implementation Notes

- Câu chỉ dẫn trong mã là nguyên văn câu đã đo; agent pha 1 từng viết lại, điều phối trả về. Đổi câu này thì phải đo lại.
- `state` phải gán sau `variants`: watcher đồng bộ của dấu quy ước đọc danh sách ngay khi `state` thành `done`.
- `SIBLING_TEXTS_MAX` ở `core/segment`, vì AD-13 cấm `commands/segment` phụ thuộc `core::ai`.
- Thẻ xếp lưới `auto-fit` cột tối thiểu 210px: cạnh nhau khi đủ chỗ, xếp dọc khi panel hẹp.
- Đối chứng bằng phép gỡ thật: Rust, webview và e2e đều đỏ đúng ca; ca (p) chỉ đứng ở cấu trúc, đã ghi nợ.
- AD-70 bản đầu đặt hàm so bản nhận `&Transaction` trong `core/segment`, trái AD-1; `segment_files_boundary` bắt được, nay hàm thuần ở core và phép đọc ở `targets.rs`.

## Plan Change Log

## Review Triage Log

Lượt 1 (2026-11-30, lens quick): high 0, medium 0, low 3, false 1, maybe-false 0.

| Phát hiện | Verdict | Route | Bằng chứng |
|---|---|---|---|
| `POINTER_FLOOR` 292 → 313 đếm hai lần | false | bác | cổng in 368 điểm chuột; 313 = ceil(0,85 × 368); sàn cũ vừa chạm 80% của 365 nên ba lệnh mới làm `judgeFloor` đòi nâng |
| Huỷ thì thẻ cuối hiện "nhà cung cấp không báo kết thúc" | low | patch | `98a0e83f` chỉ bật cờ khi `done`; panel nay chỉ hiện khi `done`, dây giữ nguyên theo AD-70 mục 4 |
| Cờ cắt rơi vào bản đã đóng khi khối 3 mở mà rỗng | low | bác | đúng AD-70 mục 4; ca hiếm, và chữa phải thêm nhánh |
| `aiTranslateVariants` xuất ref trần | low | patch | bọc `shallowReadonly` như các export khác |

## Design Notes

Đo 2026-11-29 bằng client và cấu hình thật của app (Gemini `gemini-3.5-flash-lite`, nhiệt độ mặc định), câu Trung thật của một Tác phẩm kèm 3 câu kề, bộ prompt rút gọn, không Glossary/TM, 160 lượt gọi:
- Một lượt ba khối: 480 token vào, 226 ra. Ba lượt riêng: 1.188 vào, 229 ra; 2/10 câu có hai bản trùng hệt, độ giống từ trung bình 0,81 (một lượt: khoảng 0,42).
- Chỉ dẫn tiếng Anh dạng liệt kê một dòng: mô hình chép cả dấu phẩy, 2/10 đúng định dạng. Dạng mẫu nhiều dòng: 9/10 đến 10/10.
- Chỉ dẫn tiếng Anh có lúc ra bản diễn đạt lại bằng chữ Hán (1/10 tự do, 18/30 ba văn phong). Chỉ dẫn tiếng Việt, tự do: 29/30 đủ ba bản, 0/30 có chữ Hán ⇒ chỉ dẫn ba bản viết bằng tiếng Việt, theo mẫu nhiều dòng.
- Ba văn phong, tiếng Việt: 10/10 đủ, 1/10 có chữ Hán; bản "văn chương" thêm sắc thái nguồn không có ("tội ác", "kẻ ngoại quốc").
- Giới hạn: một mô hình, một Tác phẩm, 10 câu nguồn (30 lượt là 10 câu × 3).

## Verification

**Commands:**
- `npm run build` -- expected: 0 lỗi kiểu
- `cargo test --test ai_translate_contract --test ai_prompt_contract --test ai_boundary` (trong `src-tauri/`) -- expected: xanh
- `npx vitest run tests/frontend/aiTranslate.test.ts tests/frontend/conventionSuggestionMarks.test.ts tests/frontend/aiPromptInspectorScreen.test.ts` -- expected: xanh, 0 Errors
- `npm run check:commands && npm run check:i18n && npm run check:tokens` -- expected: xanh

**Manual checks (if no CLI):**
- Dịch một câu thật bằng nhà cung cấp của Ice: ba bản khác nhau thật, không bản nào sai thuật ngữ.
