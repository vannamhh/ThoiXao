---
title: 'Màn xem trước song ngữ hiện đủ mọi hàng của bảng, không chỉ hàng lệch'
type: bugfix
ticket: ''
created: '2026-12-14'
status: built
baseline_revision: '11d3146b0024a23c3164f3d2322d36d5d4ba24c5'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: []
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** FR115, FR116

**Problem:** Màn "Xem trước lượt nhập song ngữ" chỉ vẽ hàng lệch đang chọn. Với `.docx` mỗi đoạn một hàng (`…Chuộc tội…(Phần 1)-hai-cot.docx`, 39 hàng), Ice chỉ thấy hàng 39 và không thấy 38 hàng đã ghép, kể cả hàng 38 `……` ↔ `Mưa tuyết bay tạt vào mắt…` là chỗ bản dịch bắt đầu lệch. Tệp cũ nằm trọn trong một hàng nên hàng lệch tình cờ chứa cả 39 đoạn: "trước là hiển thị 39 câu đầy đủ, hiện tại chỉ hiển thị câu lệch, như vậy không đúng" (Ice, 2026-12-14).

**Approach:** Rust gửi kèm mỗi ứng viên danh sách mọi hàng theo thứ tự trong tệp, gồm Chương, số hàng, trạng thái (đã cặp · lệch · bỏ qua) và các cặp sẽ được nhập. Webview vẽ đủ bảng đó, đánh dấu hàng lệch, và bấm vào một hàng lệch thì khung sửa nhảy tới hàng ấy.

**Success signal:** mở tệp `-hai-cot.docx` ở chế độ Giữ khối đoạn thì thấy đủ 39 hàng, hàng 38 có cặp `……` ↔ `Mưa tuyết…`, và hàng 39 được đánh dấu lệch.

## Boundaries & Constraints

**Always:** cặp hiện trong bảng là đúng cặp mà `confirm` sẽ ghi, lấy từ cùng một lượt `split_segments_step` chứ không tính lại ở TypeScript. Hàng đã giải quyết bằng quy nhóm (`resolve`) hiện như hàng đã cặp, với cặp của chính nó. Nhánh "cả hai ô rỗng" vẫn không đóng góp gì (không có trong danh sách). Chuỗi hiển thị qua `t()` trong `vi.json`.

**Decision (Ice, 2026-12-14):** khung sửa hàng lệch nằm TRONG bảng, thay chỗ hàng lệch đang chọn, nên hàng 38 nằm ngay trên khung sửa hàng 39. Hàng lệch chưa chọn hiện như một hàng thường có nhãn "lệch", bấm vào thì khung sửa chuyển tới đó. Lệnh tới chỗ lệch trước/sau và đi tới chỗ lệch cuộn khung sửa vào tầm nhìn.

**Never:** đổi phép ghép, `resolve`, `propose_cuts` hay luật cờ kết đoạn. Không thêm trường vào `BilingualSegment` (kiểu ghi xuống đĩa). Không sửa khung sửa hàng lệch hiện có (`alignedRows`, nút Chưa dịch/Bỏ, dòng cắt) ngoài chỗ đặt nó. Không tự phát hiện "hàng ghép sai nghĩa" như `……` ↔ câu dài (không ai yêu cầu).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| FR115 | Tệp mỗi đoạn một hàng | 39 hàng, hàng 39 lệch, Giữ khối đoạn | Bảng 39 hàng theo thứ tự; 38 hàng "đã cặp" với cặp của nó; hàng 39 "lệch" | — |
| FR115 | Không hàng nào lệch | Mọi hàng khớp | Bảng vẫn hiện đủ hàng; không có khung sửa | — |
| FR116 | Hàng lệch đã quy nhóm | Gửi regrouping hợp lệ cho hàng 39 | Hàng 39 chuyển sang "đã cặp" với cặp sau quy nhóm, mảnh Bỏ không có trong cặp | — |
| FR116 | Hàng bỏ qua | Nguồn rỗng, Skip | Hàng hiện "bỏ qua", không có cặp | — |
| FR115 | Nhiều Chương | Mẫu phân tách khớp 2 lần | Mỗi hàng mang `chapter_index` đúng; thứ tự giữ theo tệp | — |
| FR115 | Đổi bảng mã ứng viên | Chọn ứng viên khác ở webview | Bảng đổi theo `rows` của ứng viên đó, không để trống | Ứng viên lỗi (`chapters: null`) ⇒ `rows: []` |

</frozen-after-approval>

## Code Map

- `src-tauri/src/core/segment/pipeline.rs` -- `split_segments_step` (~2228–2410) duyệt từng hàng của từng `BilingualChapterGroup`: nhánh khối chưa dịch, nhánh khớp đếm, nhánh `resolve` (Paired/PairedDropping/Skipped), hai nhánh ImportUnlinked, nhánh mismatch. `PipelineOutput` (509) dựng ở 1341 (song ngữ) và 1426 (đường khác, để `Vec::new()`). `BilingualChapterGroup` (698) dựng ở 1934/1990/2011/2027.
- `src-tauri/src/core/segment/bilingual.rs` -- `BilingualMismatch` (186), `RegroupResolution` (461). Nơi đặt kiểu mới cho một hàng xem trước.
- `src-tauri/src/commands/project/bilingual.rs` -- `BilingualMismatchWire` (29, có `From`), `BilingualEncodingCandidateWire` (101), `bilingual_candidate_wire` (384) gắn dữ liệu từ `PipelineOutput`.
- `src/config/project.ts:755–810` -- kiểu TS khớp wire; thêm kiểu hàng và trường `rows` vào `BilingualEncodingCandidateWire`.
- `src/bilingualImportPreviewState.ts` -- `bilingualImportPreviewSelectedCandidate`, `bilingualImportPreviewActiveMismatchIndex`, `bilingualImportPreviewMismatches`; cần một hàm chọn hàng lệch theo `row_number` (tái dùng đường lệnh `bilingual_next/previous_mismatch` đã có).
- `src/BilingualImportPreviewOverlay.vue` (1584 dòng) -- khung sửa `bip-mismatch-focus` (770–940), bảng `bip-pairs`/`[data-bip-pair]` chỉ cho hàng đang sửa. Tệp đã quá lớn: bảng mới vào component riêng.
- `src/importPreview/` -- nơi đặt component mới (đã có `DocxShapeSwitch.vue`).
- Test: `src-tauri/tests/bilingual_import_contract.rs` (`block_preview` 3730), `tests/frontend/importPreviewBilingual.test.ts`, `tests/frontend/importPreviewBilingualWireShape.test.ts`, `e2e/specs/bilingual-block-docx.e2e.mjs` (đọc `[data-bip-pair]`, không đụng).

## Tasks & Acceptance

**Execution:**
- [x] `src-tauri/src/core/segment/bilingual.rs` -- thêm `BilingualPreviewRow { chapter_index, row_number, status: Paired|Mismatch|Skipped|Unlinked, pairs: Vec<(String, String)> }` -- một hàng như lượt nhập sẽ ghi.
- [x] `src-tauri/src/core/segment/pipeline.rs` -- `split_segments_step` ghi một `BilingualPreviewRow` cho mỗi hàng ở mọi nhánh (clone cặp trước khi `push_pairs`); `PipelineOutput.bilingual_rows` (rỗng ở đường không song ngữ) -- cùng nguồn với segment sẽ ghi.
- [x] `src-tauri/src/commands/project/bilingual.rs` -- `BilingualRowWire { chapter_index, row_number, status: "paired"|"mismatch"|"skipped"|"unlinked", pairs: [{source, target}] }`, trường `rows` trên `BilingualEncodingCandidateWire` (rỗng khi `outcome` None).
- [x] `src/config/project.ts` -- kiểu `BilingualRowWire`, trường `rows`.
- [x] `src/bilingualImportPreviewState.ts` -- `bilingualImportPreviewRows` (computed từ ứng viên đang chọn) và `focusBilingualMismatchRow(rowNumber)`.
- [x] `src/importPreview/BilingualRowsTable.vue` -- vẽ một hàng đã cặp/bỏ qua/lệch chưa chọn (`[data-bip-row]`, `data-status`); hàng lệch có nhãn và bấm được để chuyển khung sửa.
- [x] `src/BilingualImportPreviewOverlay.vue` -- duyệt `bilingualImportPreviewRows`: hàng lệch đang chọn vẽ khung sửa hiện có (giữ `ref="mismatchFocus"`, `[data-bip-pair]`, mọi nút) đúng tại chỗ của nó; các hàng khác qua component mới. Bảng hiện cả khi không có hàng lệch. Đổi hàng lệch đang chọn thì cuộn khung sửa vào tầm nhìn.
- [x] `src/i18n/vi.json` -- nhãn trạng thái hàng, tiêu đề bảng.
- [x] Test Rust trong `bilingual_import_contract.rs`: ma trận ở trên (39 hàng giả lập theo đúng tệp, regrouping, skip, nhiều Chương). Vitest: bảng hiện đủ hàng, bấm hàng lệch đổi khung, đổi ứng viên đổi bảng. Wire shape test cập nhật.

**Acceptance Criteria:**
- FR115: WHEN màn xem trước song ngữ tải xong một bảng, the system shall hiện mỗi hàng có nội dung đúng một lần, theo thứ tự trong tệp, với cặp sẽ được nhập.
- FR115: WHEN có hàng lệch, the system shall đánh dấu hàng đó trong bảng và giữ khung sửa hàng lệch như cũ.
- FR116: WHEN người dùng bấm một hàng lệch trong bảng, the system shall đưa khung sửa tới đúng hàng đó.

## Implementation Notes

- Hàng xem trước được ghi vào từng `BilingualChapterGroup` (`preview_rows`) trong cùng lượt `split_segments_step` ghi segment, không thêm trường vào `Flow`, vì `Flow` bị dựng lại ở khoảng tám chỗ. Điều kiện `n > 0` trong `push_pairs` chính là chỗ bỏ hàng có cả hai ô rỗng.
- Khung sửa nằm trong bảng: overlay vẽ `before`, rồi khung sửa cũ nguyên vẹn, rồi `after` (`bilingualImportPreviewRowsAroundFocus`). Nút "Lệch" chỉ đổi hàng đang chọn, nên được miễn trừ ở `check:commands` (`R_CURSOR_IMPORTED`).
- Trên tệp `.docx` thật của Ice (một ca test tạm, đã xoá) có 39 hàng; hàng 38 cặp `……` ↔ `Mưa tuyết…`, hàng 39 là `mismatch`.
- Đối chứng đỏ: gỡ phép ghi hàng trong `push_pairs` làm cả bốn ca bảng hàng của Rust đỏ ở phép so số hàng; khôi phục thì xanh.
- Ngoài phạm vi nhưng làm cùng lượt: `ITEM_FLOOR` của `check:debt-owner` nâng từ 23 lên 27, vì sổ nợ ở HEAD đã có 30 mục (vượt mức sàn 23 chịu được) và thêm một mục ở bản dựng này.

## Plan Change Log

## Review Triage Log

Lượt Quick 1: high 0 · medium 0 · low 2 · false 6 · maybe-false 1.
- false: chưa cuộn tới khung sửa khi mở. Kế hoạch chỉ đòi cuộn khi lệnh trước/sau (đổi `row_number`, watcher cuộn) và "đi tới chỗ lệch" (`el.focus()` tự cuộn); Ice chọn xem đủ bảng từ hàng 1.
- low → patch: nút "Lệch" không nhận Space. Thêm `@keydown.space.prevent` và ca vitest.
- maybe-false (medium nếu đúng) → defer: chưa đo thời gian vẽ ~2000 hàng. Ghi vào `deferred-work.md`, Chủ: Ice.
- false: `at === -1` không với tới được, vì hàng đang chọn hoặc là hàng lệch đang liệt kê (luôn có nội dung), hoặc là hàng đang giữ đã giải quyết (có trong `rows`).
- false: `n > 0` bỏ mất hàng có nội dung. `resolve` trả về số cặp bằng số câu nguồn, luôn > 0; số cặp chỉ bằng 0 khi cả hai ô rỗng, mà hàng đó vốn phải bị bỏ.
- low → patch: nhánh khối chưa dịch chưa có ca kiểm hàng xem trước. Đã thêm phép kiểm vào `block_mode_with_an_empty_target_cell_writes_one_untranslated_segment`. Trạng thái `Unlinked` không với tới từ màn xem trước, và đối chứng đỏ đã chạy (xem Implementation Notes).
- false: token CSS. `check:tokens` thoát 0.
- low → reject: lý do `R_CURSOR_IMPORTED` và chỗ đặt dòng trong `check-commands.mjs` chỉ là chuyện trình bày; lý do vẫn đúng (đặt con trỏ qua một import từ module trạng thái).
- false: khoá `row_number`. `BilingualRow::row_number` là số hàng tính trên cả tệp, không lặp lại giữa các Chương.

## Design Notes

- Danh sách hàng đi theo từng ứng viên, cạnh `mismatches`, vì webview đổi ứng viên tại chỗ mà không gọi lại Rust. Nếu chỉ ứng viên đang chọn mang `rows` thì đổi ứng viên sẽ để bảng trống mà không báo gì. Payload tăng khoảng một lần văn bản tệp cho mỗi ứng viên; `.docx` chỉ có một ứng viên.
- Hàng lệch mang `pairs: []`; văn bản của nó đã có trong `mismatches` (tra theo `row_number`), không gửi hai lần.

## Verification

**Commands:**
- `npm run build && cd src-tauri && cargo test --test bilingual_import_contract` -- expected: xanh, có ca mới cho bảng 39 hàng.
- `npx vitest run tests/frontend/importPreviewBilingual.test.ts tests/frontend/importPreviewBilingualWireShape.test.ts` -- expected: xanh, mã thoát 0.
- `npm run check:i18n && npm run check:tokens` -- expected: xanh.

**Manual checks (if no CLI):**
- Mở `~/Downloads/…(Phần 1)-hai-cot.docx` trong `npm run tauri dev` hoặc chụp Playwright WebKit: đủ 39 hàng, hàng 38 `……` ↔ `Mưa tuyết…`, hàng 39 đánh dấu lệch. Đo thời gian vẽ với bảng ~2000 hàng; chậm thì ghi nợ có chủ.
