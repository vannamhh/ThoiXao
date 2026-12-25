---
title: 'Glossary: quét lại cả Tác phẩm, ẩn mảnh của thuật ngữ đã có, lọc hư từ và chữ Latin'
type: 'feature'
ticket: ''
created: '2026-12-01'
status: 'done'
baseline_revision: '7be3f72055c5f19f195590707deea28f92b4b932'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context: []
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sau bản vá giữ cụm dài (`7be3f720`), bảng chờ của Tác phẩm cũ vẫn đầy mảnh do lượt quét 2026-10-31 sinh ra (`輪功` 28, `大紀` 11), vì luật mới chỉ chạy khi nhập Chương. `大紀` vẫn hiện dù `大纪元` đã nằm trong Glossary toàn cục, và lượt quét vẫn sinh rác: cụm có hư từ ở đầu/cuối (`在美國`, `法輪功的`, `對法輪功`, `中共的`) và mảnh chữ Latin (`an`, `ng`, `in`).

**Approach:** Ba việc, Ice chọn 2026-12-01: (1) lệnh **Quét lại** chạy lượt quét luật mới trên mọi Chương của Tác phẩm đang mở và thay các ứng viên chờ duyệt do lượt quét sinh ra; (2) bảng chờ **luôn ẩn** ứng viên nằm trong một thuật ngữ Glossary đã có (cả hai tầng, gộp giản/phồn thể); (3) lượt quét bỏ n-gram có hư từ ở đầu hoặc cuối và n-gram toàn chữ Latin.

**Success signal:** Trên Tác phẩm "Mỹ dự định ban hành luật…", bấm Quét lại xong thì bảng chờ có `法輪功`, không còn `輪功`, `大紀`, `在美國`, `法輪功的`, `an`.

## Boundaries & Constraints

**Always:**
- Hư từ (so sau `fold_char`, đủ cả giản lẫn phồn): 的 了 在 是 和 与 对 为 被 受 把 将 也 都 就 而 及 或 之 其 这 那 一 个 们 从 向 给 让. Một n-gram bị bỏ khi ký tự CUỐI là hư từ, hoặc ký tự ĐẦU là hư từ mà không nằm trong bảng họ (`和`, `从` đang có trong `COMMON_SURNAMES` nên được đứng đầu). `于`/`於` không có trong danh sách.
- Lọc hư từ/Latin chạy TRƯỚC bước dedup lồng, trong hàm đếm dùng chung, nên ước lượng lúc nhập (`estimate.rs`) và lượt quét cho cùng một tập.
- Ẩn mảnh: chỉ nhánh `Zh`; ứng viên bị ẩn khi `fold_zh(term)` là chuỗi con THẬT SỰ của `fold_zh` một thuật ngữ Glossary bất kỳ tầng nào. Chỉ ẩn khi đọc, không xoá hàng. Ước lượng lúc nhập loại theo cùng vị từ.
- Quét lại: chỉ xoá hàng `candidate_origin = 'import_scan'` và `resolution IS NULL` mà lượt quét lại KHÔNG sinh ra, và chỉ khi MỌI Chương quét xong `Completed`. Có Chương nào `DictionaryInconclusive`/lỗi/huỷ thì không xoá gì và báo kết quả đó ra. Hàng đã Nhận/Bỏ không đổi một cột nào.
- Quét lại trả về số đã thêm, số đã xoá, và kết quả; bảng chờ tải lại sau đó.

**Never:** Không migration, không cột mới. Không đổi luật quét tiếng Anh ngoài việc ẩn mảnh (nhánh `En` giữ nguyên). Không đổi hàng `review_harvest`. Không tự quét lại khi mở Tác phẩm. Không cấu hình bật/tắt bộ lọc.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Hư từ ở cuối | `萧炎` 40 lần, lần nào cũng `萧炎的` | `萧炎` = 40; 0 hàng `萧炎的` | N/A |
| Hư từ ở đầu | `在美國` 17 lần | 0 hàng `在美國` | N/A |
| Họ trùng hư từ | `和林峰` 9 lần, `和` trong bảng họ | được đếm như cụm thường (không bị bỏ vì ký tự đầu) | N/A |
| Hư từ ở giữa | `陳軍和林峰` 5 lần | không bị bỏ bởi bộ lọc | N/A |
| Latin | `an` 8 lần trong văn bản Zh | 0 hàng | N/A |
| Mảnh của Glossary | pending `大紀`; Glossary toàn cục có `大纪元` | `大紀` không hiện trong bảng chờ, hàng vẫn còn trong DB | N/A |
| Trùng nguyên văn | pending `大紀元`; Glossary có `大纪元` | không hiện (hành vi cũ giữ nguyên) | N/A |
| Quét lại thành công | pending `輪功` (cũ), văn bản ra `法輪功` | `法輪功` thêm, `輪功` bị xoá; hàng `國鎮` đã Nhận không đổi | N/A |
| Quét lại gặp lớp từ điển lỗi | một Chương `DictionaryInconclusive` | không xoá hàng nào; kết quả báo `dictionary_inconclusive` | hiện lý do, không im lặng |
| Không mở Tác phẩm | gọi Quét lại khi chưa mở | lỗi IPC, không ghi gì | `IpcError` có mã |

</frozen-after-approval>

## Code Map

- `src-tauri/src/core/glossary/scan.rs` -- bộ lọc n-gram ở `count_zh_candidates` (dòng ~267, cạnh `is_alphanumeric`/`has_numeric_char`); hằng hư từ đặt cạnh `ZH_NGRAM_LENGTHS`; `fold_char` ở `core/matching/mod.rs:174`; bảng họ: `COMMON_SURNAMES` + `TRADITIONAL_SURNAME_ALIASES` (cách tra như `effective_threshold`, cần truyền `surnames` vào hàm đếm).
- `src-tauri/src/core/glossary/estimate.rs` -- `EstimateExclusions.glossary_terms` đang so bằng `fold_zh`; đổi sang vị từ "bằng hoặc là chuỗi con" dùng chung với bảng chờ (chỉ `Zh`).
- `src-tauri/src/commands/glossary.rs:397-430` -- `glossary_pending_candidates` (thuần) / `read_pending_snapshot` đã lọc lúc đọc (`retain(!has_numeric_char)`); thêm lọc mảnh ở đây. Cần đọc thuật ngữ cả hai tầng: dùng `entry_source_terms` (`estimate.rs:75`, export ở `glossary/mod.rs:301`) trên `project.db` và `global.db`; vỏ `wire` (dòng ~1379) đã có `app.try_state::<Store>()` cho global — truyền xuống hàm thuần dạng `Option<&Store>`. Chữ ký đổi ⇒ sửa `tests/glossary_commands_contract.rs:238-417`, `tests/glossary_wire.rs:113`, các chỗ gọi trong `commands/project/tests.rs`.
- `src-tauri/src/commands/project/mod.rs` -- đường quét nhập: `spawn_import_scan` (646-710, có `ImportScanGeneration`), `run_one_chapter_import_scan` (719-834), `read_chapter_segment_texts` (501), `scan_with_configured_threshold` (439), `filter_and_enqueue_current_import_scan` (541), `dictionary_probe_from_grouped` (386). Quét lại tái dùng các mảnh này cho mọi Chương (đọc id Chương theo `ord`), lấy một thế hệ `ImportScanGeneration` mới để lượt quét nhập đang chạy của cùng Tác phẩm bị thay thế, gom tập term sinh ra rồi mới dọn. `GLOSSARY_IMPORT_SCAN_EVENT` (343) không được đổi chỗ/tên (`tests/meta_write_boundary.rs:83` trích nguyên dòng).
- `src-tauri/src/core/glossary/candidate_store.rs` -- thêm hàm xoá pending `import_scan` không thuộc một tập term, trong MỘT `store.write`; khuôn xoá có sẵn ở `enqueue_review_harvest` (416, 484-494). Không trigger nào chặn DELETE (`schema.rs:491` chỉ canh UPDATE `resolution`).
- `src-tauri/src/lib.rs:1357-1396` -- đăng ký lệnh IPC mới cạnh các lệnh Glossary. `tests/ipc_argument_contract.rs` đòi một `invoke()` khớp tên khoá trong `src/**/*.ts`.
- `src/config/glossary.ts:528-536` -- thêm hàm gọi lệnh Quét lại cạnh `pendingGlossaryCandidates`.
- `src/glossaryQueueState.ts:451` -- `openGlossaryQueue` thoát sớm khi lớp phủ đã mở; thêm hàm chạy Quét lại rồi tải lại danh sách, có trạng thái đang quét.
- `src/GlossaryQueueOverlay.vue:330-335` -- nút "Quét lại" ở đầu lớp phủ, gọi `dispatch('<id>')` (`npm run check:commands`); vô hiệu khi đang quét; hiện số thêm/xoá hoặc lý do không dọn.
- `src/commands/index.ts:4717-4790` -- lệnh mới cạnh `glossary.queue.open`, `palette: true`; cổng xử lý trên `CommandDeps` (~1068), nối ở `src/main.ts:1052`. Nhãn trong `src/i18n/vi.json` (~804).

## Tasks & Acceptance

**Execution:**
- [x] `src-tauri/src/core/glossary/scan.rs` -- lọc hư từ hai đầu (ngoại lệ họ ở đầu) và n-gram toàn ASCII, trước dedup; sửa ca `a_suffix_that_always_accompanies_…` trong `tests/glossary_scan_contract.rs` theo Matrix mới và thêm ca cho các hàng hư từ/Latin.
- [x] `src-tauri/src/core/glossary/` + `estimate.rs` -- vị từ dùng chung "là mảnh của thuật ngữ Glossary" (fold, chuỗi con thật sự); ước lượng dùng nó; test trong `tests/glossary_estimate_contract.rs`.
- [x] `src-tauri/src/commands/glossary.rs` -- lọc mảnh trong bảng chờ, đọc cả hai tầng; sửa chữ ký + test hợp đồng.
- [x] `src-tauri/src/core/glossary/candidate_store.rs` + `src-tauri/src/commands/project/mod.rs` + `lib.rs` -- lệnh Quét lại (hai lớp: hàm thuần `Option<&Store>`/`Option<&OpenWork>` + vỏ `wire`), trả `{inserted, removed, outcome}`; test các hàng Quét lại của Matrix.
- [x] `src/config/glossary.ts`, `src/glossaryQueueState.ts`, `src/GlossaryQueueOverlay.vue`, `src/commands/index.ts`, `src/main.ts`, `src/i18n/vi.json` -- nút + lệnh bảng Mod+K, tải lại danh sách, hiện kết quả; test vitest cho trạng thái và nút.
- [x] Đo: chép `project.db` của Tác phẩm trên ra scratchpad (chỉ đọc), chạy lượt quét mới trên từng Chương, ghi số ứng viên theo độ dài và danh sách còn lại vào Implementation Notes.

**Acceptance Criteria:**
- Given Tác phẩm trên và Glossary toàn cục có `大纪元`, when mở bảng chờ, then không thấy `大紀`.
- Given bộ lọc hư từ được gỡ khỏi hàm đếm, when chạy `glossary_scan_contract`, then ca hư từ ở cuối và ca `在美國` đỏ.
- Given lượt quét lại có một Chương `DictionaryInconclusive`, when lệnh trả về, then số hàng pending `import_scan` trước và sau bằng nhau.
- Given lớp phủ bảng chờ đang mở, when bấm Quét lại, then nút bị vô hiệu tới khi xong và danh sách hiện kết quả mới mà không phải đóng/mở lại.

## Design Notes

Dọn sau, không dọn trước: xoá pending rồi mới quét sẽ để bảng chờ rỗng im lặng nếu một lớp từ điển lỗi. Gom tập term của mọi Chương rồi xoá phần không còn trong tập, trong một giao dịch, giống `enqueue_review_harvest` xoá cặp không còn đếm được.

Lọc hư từ trước dedup làm `萧炎的` không còn tồn tại để nuốt `萧炎`, nên tên luôn đi kèm `的` lại ra đúng `萧炎` — gỡ được điểm đánh đổi của bản vá trước.

Số đo mô phỏng (văn bản Tác phẩm trên, luật hiện tại 2–6, ngưỡng 5, chưa tra từ điển): 221 ứng viên, trong đó 59 có hư từ ở đầu/cuối và 5 toàn chữ Latin; khoảng 16 trong 59 là từ có trong từ điển (`以及`, `他們`…), vốn đã bị bước từ điển loại.

## Verification

**Commands:**
- `cd src-tauri && cargo test --test glossary_scan_contract --test glossary_estimate_contract --test glossary_commands_contract --test glossary_wire --test ipc_argument_contract --test ipc_contract --test meta_write_boundary` -- expected: xanh.
- `cd src-tauri && cargo test --lib commands::project commands::glossary` -- expected: xanh.
- `npx vitest run` cho các tệp test của `glossaryQueueState`, `GlossaryQueueOverlay`, `commands/index` -- expected: xanh.
- `npm run check:commands && npm run check:i18n` -- expected: xanh.
- `lib.rs` đổi đăng ký lệnh ⇒ theo AGENTS.md chạy trọn bộ một lần trước khi báo xong.

**Manual checks:**
- Ice mở Tác phẩm trên trong app thật, bấm Quét lại, xem bảng chờ (một lượt dùng thật).

## Implementation Notes

- Lọc hư từ/Latin nằm trong `count_zh_candidates` (nhận thêm `surnames`), trước `zh_nested_padding`; hư từ so sau `fold_char`, ca họ ở đầu dùng chung `is_listed_surname` với `effective_threshold`.
- Vị từ chung là `GlossaryCoverage::covers` (`estimate.rs`): `Zh` = bằng hoặc chuỗi con sau fold, `En` = bằng sau fold. Bảng chờ lọc ở `read_pending_snapshot(open, global)`, hàng vẫn nằm trong DB.
- Quét lại = `rescan_open_work_glossary` (`commands/project/mod.rs`): quét mọi Chương, chỉ khi tất cả `Completed` mới chèn rồi gọi `delete_pending_import_scan_except` (một giao dịch); `dictionary_inconclusive`/`cancelled` không ghi gì. Lệnh IPC `glossary_rescan_import_candidates` lấy một thế hệ `ImportScanGeneration` mới.
- Đo (bản dev, probe giả không tra từ điển, ngưỡng 5) trên Tác phẩm "Mỹ dự định…" (2 Chương, 4.974 và 3.858 ký tự, quét 137 và 86 ms): hợp 125 ứng viên, theo độ dài 2:89 · 3:15 · 4:12 · 5:9; còn `法輪功` 28, `大紀元` 11 (ẩn khi đọc nhờ `大纪元`), `和林峰` 7; không còn `輪功`, `大紀`, `在美國`, `法輪功的`, `an`. Chưa chạy thử trong app thật.
- Đối chứng (gỡ thật trong mã sản xuất, rồi khôi phục + `touch`): gỡ lọc hư từ/Latin ⇒ 4 ca `glossary_scan_contract` đỏ (gồm `在美國` và hư từ ở cuối); gỡ ngoại lệ họ ⇒ ca `和林峰` đỏ; gỡ `retain(!covers)` ⇒ ca mảnh trong `glossary_commands_contract` đỏ.
- Bản vá trước (`7be3f720`) để `。` trong fixture `commands/project/tests.rs`, làm đỏ `segment_boundary::only_core_segment_may_name_the_sentence_terminators`; bỏ dấu kết câu, fixture vẫn ra `萧炎`.
- Trọn bộ chạy một lần (`lib.rs` đổi): `cargo test` 120 mục tiêu xanh; vitest 291 tệp / 4.730 ca xanh ở lượt thứ ba. Hai lượt đầu (máy tải 109–128) có hook timeout ở tệp ngoài phạm vi và một Unhandled Rejection không lặp lại, chưa bắt được nội dung.

## Plan Change Log

## Review Triage Log

Lượt 1 (quick): medium 1 · low 9 · false 0 · bị loại vì chỉ nói về tệp plan 1. Ba bản vá, còn lại bác.
- `commands/glossary.rs` vỏ Quét lại `guarded_dict_layers(..).unwrap_or(&empty)`: `DictLayers` chưa quản lý thì mọi probe `Missing`, lượt quét báo `completed` và nhét từ điển vào bảng chờ. Medium, patch: trả `dictionary_inconclusive`, không ghi gì.
- `glossaryQueueState.ts` `rescanGlossaryQueue` không làm gì, không báo gì khi lớp phủ đóng, dù lệnh có `palette: true`. Low, patch: mở bảng chờ trước rồi quét.
- `config_invariants.rs`: thông báo assert vẫn ghi "Khac hai" và "cho goi thu ba" sau khi đổi thành ba. Low, patch (sửa chữ).
- `GlossaryCoverage::covers` có chi phí ứng viên × thuật ngữ Glossary. Low, reject: chuỗi ngắn, vài trăm hàng chờ × vài nghìn thuật ngữ chỉ cỡ mili giây; sửa phải dựng chỉ mục chuỗi con.
- `inserted` đếm cả hàng chèn rồi bị ẩn khi đọc vì là mảnh Glossary, và hàng ẩn đã lưu không tính vào `removed`. Low, reject: chỉ lệch con số trong dòng báo; ẩn ở lúc đọc, không xoá, là quyết định đã đóng băng; sửa phải thêm bộ lọc vào đường ghi.
- Hàng còn giữ sau Quét lại không cập nhật `occurrence_count`. Low, reject: `ON CONFLICT DO NOTHING` vốn đã giữ số của Chương đầu ngay ở lượt nhập (có từ trước); ý định chỉ yêu cầu xoá hàng không còn được sinh ra.
- Nhận/Bỏ không bị chặn khi đang quét lại. Low, reject: hàng đã quyết có `resolution` khác NULL nên lệnh xoá không chạm tới; danh sách tải lại sau đó.
- Kết quả "thêm/xoá" vẫn hiện khi tải lại danh sách lỗi. False: lỗi tải hiện riêng qua trạng thái tải, cả hai dòng đều đúng sự thật.
- `gram.is_ascii()` không bắt chữ Latin có dấu hoặc chữ Latin toàn khổ. Low, reject: hiếm trong văn bản Zh; Matrix chỉ nêu `an`.
- Hư từ `一` làm rơi `統一`, `唯一`, `第一`. Low, reject: danh sách hư từ là quyết định đã đóng băng của Ice.
- Thiếu test: lớp vỏ khi chưa mở Tác phẩm, nhiều Chương, `cancelled`, thế hệ thay thế, bộ lọc ở đường ước lượng. Low, reject: ước lượng dùng chung `count_zh_candidates`; đối chứng đỏ đã ghi ở Implementation Notes; các hàng Matrix đều có ca chạy xanh.
- Plan chưa tick task, `context: []`, log trống. Reject: chỉ nói về tệp plan.
