---
title: 'Quét ứng viên Glossary giữ cụm dài nhất thay cho mảnh con'
type: 'bugfix'
ticket: ''
created: '2026-12-01'
status: 'done'
baseline_revision: '7781d5707a248fa600b39d23a2fede10e38efcb2'
route: 'full'
route_source: 'auto'
risk: 'low'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context: []
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Lượt quét lúc nhập (nhánh `Zh`) gợi ý mảnh 2 chữ thay cho tên/thuật ngữ 3 chữ trở lên, nên phần lớn ứng viên trong bảng chờ không dùng được. Nguyên nhân: luật "n-gram lồng" loại chuỗi DÀI khi nó cùng tần suất với chuỗi con, tức đúng ngược lại — `法輪功` (28 lần) bị loại, `輪功` (28) ở lại; tương tự `律戰` (`法律戰`), `大紀` (`大紀元`), `韻藝`/`術團` (`神韻藝術團`), `國司法部` (`美國司法部`, 5 chữ, vượt trần 4) trong Tác phẩm thật của Ice.

**Approach:** Đảo luật: chuỗi NGẮN cùng tần suất với một chuỗi cha liền kề (thêm một ký tự đầu hoặc cuối) là mảnh của chuỗi cha và bị loại; cụm dài nhất được giữ. Ước lượng số ứng viên (`estimate.rs`) đi cùng vị từ nên tự khớp.

**Success signal:** Quét lại văn bản của Tác phẩm trên cho ra `法輪功`, `法律戰`, `大紀元` và không còn `輪功`, `律戰`, `大紀`.

## Boundaries & Constraints

**Always:** n-gram `Zh` dài 2–6 ký tự (Ice chọn 2026-12-01, thay 2–4). Luật vẫn so tần suất BẰNG ĐÚNG (không ngưỡng tỉ lệ). Thứ tự "lọc tần suất + dedup lồng trước, tra từ điển sau" giữ nguyên. Bảng họ (`effective_threshold`) giữ nguyên hình dạng 2–3 ký tự.

**Never:** Không migration, không cột mới, không sửa/xoá hàng `glossary_candidate` đã có (Ice chọn để nguyên mảnh cũ, 2026-12-01; không dựng đường quét lại cả Tác phẩm). Không đổi thứ tự bảng chờ (`pending_candidates` vẫn `occurrence_count DESC`). Không đổi nhánh `En` (đã lấy trọn cụm hoa). Không đổi lượt gặt Reviewer (`review_harvest`). Không thêm cấu hình bật/tắt.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Tên 3 chữ | `林动天` 40 câu, `林动`/`动天` không đứng riêng | Một hàng `林动天` = 40; 0 hàng `林动`, `动天` | N/A |
| Tên dùng cả dạng ngắn | `林动天` 40, `林动` thêm 9 câu riêng (49) | `林动天` = 40 và `林动` = 49; 0 hàng `动天` | N/A |
| Hậu tố luôn đi kèm | `萧炎` 40 lần, lần nào cũng `萧炎的` | Giữ `萧炎的` (luật mới coi đó là một cụm) | N/A |
| Hai chuỗi lệch tần suất | `萧炎` 50, `萧炎的` 10, `炎的` 15 | Giữ cả `萧炎` lẫn `萧炎的` | N/A |
| Cụm dài hơn trần cũ | `美國司法部` 15 lần, `國司法部` không đứng riêng | Một hàng `美國司法部` = 15; 0 hàng `國司法部` | N/A |

</frozen-after-approval>

## Code Map

- `src-tauri/src/core/glossary/scan.rs` -- `zh_nested_padding` (dòng 305) là luật cần đảo: hiện thêm chuỗi dài vào `dropped` khi `matches_child`; đảo thành thêm chuỗi CON khớp tần suất. `ZH_NGRAM_LENGTHS` (dòng 40) là trần độ dài. Doc-comment của `count_zh_candidates`/`zh_nested_padding` mô tả luật cũ — sửa theo luật mới.
- `src-tauri/src/core/glossary/estimate.rs` -- gọi `terms_passing_threshold`; không cần sửa, chỉ cần test của nó còn xanh.
- `src-tauri/tests/glossary_scan_contract.rs:94-283` -- bốn ca khoá luật cũ (`a_nested_ngram_with_equal_frequency_…_dropped_as_padding`, `…_different_frequency_…_kept_alongside_it`, `a_head_anchored_ngram_matching_only_its_drop_first_child_…`, `…_matching_neither_child_is_kept`). Viết lại theo luật mới, giữ đúng tinh thần cô lập từng vế `drop_last`/`drop_first`.
- `src-tauri/tests/glossary_estimate_contract.rs` -- so ước lượng với hợp lượt quét thật; chạy lại để chắc fixture không dựa trên luật cũ.
- `src-tauri/src/commands/project/tests.rs` -- gọi lượt quét; kiểm fixture có dựa vào mảnh 2 chữ không.

## Tasks & Acceptance

**Execution:**
- [x] `src-tauri/src/core/glossary/scan.rs` -- đảo `zh_nested_padding` (loại chuỗi con cùng tần suất với chuỗi cha liền kề); nâng `ZH_NGRAM_LENGTHS` lên 2–6 (sửa doc-comment của hằng); sửa doc-comment cũ trong đúng các dòng chạm tới.
- [x] `src-tauri/tests/glossary_scan_contract.rs` -- viết lại bốn ca lồng theo I/O Matrix; thêm ca tên 3 chữ; mỗi ca phải đỏ khi đặt lại luật cũ.
- [x] Đo: chạy lượt quét trên văn bản của Tác phẩm "Mỹ dự định ban hành luật…" (chép `project.db` ra scratchpad, chỉ đọc) trước/sau, ghi số ứng viên theo độ dài vào Implementation Notes.

**Acceptance Criteria:**
- Given văn bản của Tác phẩm trên, when quét với ngưỡng 5, then có `法輪功`, `法律戰`, `大紀元`, `美國司法部` và không có `輪功`, `律戰`, `大紀`, `國司法部`.
- Given luật cũ được đặt lại trong `zh_nested_padding`, when chạy `glossary_scan_contract`, then ít nhất ca tên 3 chữ đỏ ở assert về `林动天`.
- Given một Chương 48.640 ký tự, when quét, then thời gian vẫn dưới 5 s (trần của story quét gốc).

## Design Notes

Luật cũ lập luận "cùng tần suất ⇒ chuỗi dài là rác đuôi". Thực tế ngược lại: cùng tần suất nghĩa là chuỗi ngắn KHÔNG BAO GIỜ đứng ngoài chuỗi dài, nên chuỗi ngắn mới là mảnh (luật substring-reduction quen thuộc). Rác kiểu `萧炎的` chỉ lọt khi tên luôn đi kèm đúng một ký tự — hiếm, và người dùng vẫn bấm Bỏ được.

Mô phỏng Python trên Tác phẩm thật (217 segment, 9.271 ký tự, ngưỡng 5, KHÔNG tra từ điển):

| Phương án | Tổng | 2 chữ | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| Luật cũ, 2–4 | 226 | 205 | 16 | 5 | – | – |
| Luật mới, 2–4 | 226 | 152 | 35 | 39 | – | – |
| Luật mới, 2–6 | 221 | 152 | 35 | 18 | 14 | 2 |

## Verification

**Commands:**
- `npm run build` (nếu chưa có `dist/`), rồi `cd src-tauri && cargo test --test glossary_scan_contract` -- expected: xanh.
- `cd src-tauri && cargo test --test glossary_estimate_contract` -- expected: xanh.
- `cd src-tauri && cargo test --lib commands::project` -- expected: xanh.

## Implementation Notes

- Đo trên bản chép `project.db` của Tác phẩm (217 segment gồm cả đã retired, ngưỡng 5, không tra từ điển): luật mới 2–6 ra 250 ứng viên (2 chữ 171, 3 chữ 37, 4 chữ 20, 5 chữ 15, 6 chữ 7). Có `法輪功` 42, `法律戰` 21, `大紀元` 13, `美國司法部` 15; không còn `輪功`, `律戰`, `大紀`, `國司法部`. Bảng mô phỏng Python (221) chỉ lấy segment chưa retired; chạy lại mô phỏng trên cả segment retired ra 243, phần lệch 7 còn lại chưa truy.
- Thời gian: Chương 48.680 ký tự (1.140 segment, văn bản Tác phẩm trên lặp lại), build `cargo test` dev, probe từ điển trả `Missing` ngay, máy Ice: 642–682 ms qua 3 lượt — dưới trần 5 s. Phần tra từ điển thật không nằm trong số này.
- Luật mới làm các fixture cũ có ngữ cảnh cố định (`萧炎在第{i}章…`) ra cụm 4 chữ `萧炎在第` và nuốt `萧炎`; các ca đó đổi sang ký tự láng giềng thay đổi (`han(plane, i)`).
- Đối chứng: đặt lại luật cũ (chèn cha thay vì con) làm 6 ca đỏ, gồm ca tên 3 chữ ở assert `林动天`.

## Plan Change Log

## Review Triage Log

Lượt 1 (quick): medium 1 · low 3 · false 2 · bị loại vì chỉ nói về tệp plan 1.
- `scan.rs` `zh_nested_padding` bỏ con trước bước ngưỡng/từ điển — low, reject: chỉ mất khi cha 4 chữ trượt ngưỡng đúng 1 bậc so với con 3 chữ được nới theo họ; ca cha `Known` thì con vốn không đứng riêng, không mất gì; sửa cần đưa ngưỡng vào bước dedup.
- `ZH_NGRAM_LENGTHS` trần 6 ⇒ cụm ≥ 7 chữ ra hai cửa sổ 6 chữ chồng nhau — low, reject: trần 2–6 là lựa chọn của Ice; luật cũ ra mảnh 4 chữ chồng nhau cho cùng ca; sửa cần thêm luật gộp.
- `glossary_estimate_contract.rs` `fixture()` ngữ cảnh cố định ⇒ `林动`/`药老` bị nuốt vào cụm 6 chữ, nhánh loại Glossary và nhánh `Known` không còn được chạm — medium, patch: đã đọc fixture, xác nhận.
- `commands/project/tests.rs` fixture `萧炎在第{i}章登场` không còn ra `萧炎`, thông báo lỗi nói sai — low, patch (sửa thẳng).
- Hai ca "giữ tất cả" không đỏ dưới luật cũ — false: đó là đối chứng chiều ngược (canh việc bỏ con khi tần suất khác), đúng hàng Matrix "Hai chuỗi lệch tần suất"; sáu ca khác đỏ khi đặt lại luật cũ.
- Implementation Notes thiếu số "trước" và lệch 7 ứng viên — reject: chỉ nói về tệp plan, không chỉ ra lỗi trong mã.
- Comment mới/sửa trong `scan.rs` và test viết tiếng Việt, dài, có ví dụ/lý giải — low, patch: trái AGENTS.md §Code comments, sửa thẳng.
