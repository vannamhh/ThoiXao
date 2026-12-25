---
title: 'Thư viện prompt: đưa thao tác lên đầu cột, gọn khối xuất nhiều bộ'
type: feature
ticket: ''
created: '2026-12-10'
status: done
baseline_revision: '7f0c633fa8892c82c5c303d2f8a6cd33b42c3588'
route: full
route_source: auto
risk: low
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context:
  - '{project-root}/src/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Cột trái của Thư viện prompt liệt kê mọi bộ hai lần: một lần làm danh sách, một lần làm checklist "Xuất nhiều bộ vào một thư mục". Các nút Bộ mới / Thêm từ mẫu / Nhập từ file nằm dưới cùng. Với 29 bộ Toàn cục, Ice phải cuộn qua khoảng 58 hàng mới tới "Nhập từ file" (ảnh chụp của Ice, 2026-12-10).

**Approach:** Đưa các thao tác thành một thanh cố định ở đầu cột trái, không cuộn theo danh sách, theo thứ tự Nhập từ file · Thêm từ mẫu · Bộ mới · Xuất nhiều bộ. Checklist xuất chỉ hiện khi Ice bấm "Xuất nhiều bộ". Ở màn xem trước lượt nhập, chỗ trùng tên mặc định chọn "Lấy của file".

**Đã chốt (Ice, 2026-12-10):**
- Xuất nhiều bộ là chế độ chọn ngay trên danh sách (phương án a): bật lên thì mỗi hàng của danh sách có checkbox, chân cột có "Xuất N bộ đã chọn" và nút đóng. Trong chế độ này, bấm vào hàng thì tick/bỏ tick chứ không mở bộ. Không còn checklist riêng lặp lại danh sách.
- Khi đã quyết nhập, ý mặc định là lấy nội dung của tệp: radio trùng tên ở màn "Xem trước lượt nhập bộ prompt" mặc định là "Lấy của file". Mặc định "Giữ của tôi" như hiện nay thì nhập vào cũng như không.

**Success signal:** mở Thư viện với 29 bộ, nút "Nhập từ file" thấy ngay mà không cuộn, và mặc định cột trái không còn hàng checkbox nào.

## Boundaries & Constraints

**Always:** Giữ mọi hành vi hiện có, chỉ đổi chỗ đặt và cách hiện. Còn nguyên: một lượt `exportPromptSets` cho cả nhóm đã chọn, mỗi tệp một dòng kết quả, nút xuất bị khoá khi chưa chọn bộ nào hoặc bộ đã chọn biến mất, lỗi của cả lượt hiện đúng một lần, `fieldset` có `legend`, "Thêm từ mẫu" ẩn ở tab Chỉ dẫn Proofreader. Các dòng `data-prompt-import-open` và `data-prompt-template-open` giữ nguyên. Thông báo kết quả nhập (`importOutcomeKey`) đứng ngay dưới thanh thao tác. Chỗ trùng tên vẫn hiện ra cho Ice quyết, không tự giải quyết ngầm: hai radio và nút "Xác nhận nhập" giữ nguyên.

**Never:** Không thêm lệnh Rust hay IPC. Không đổi "Xuất ra file" của từng bộ trong khung soạn bên phải. Không thêm command id mới; nút "Xuất nhiều bộ" chỉ là trạng thái UI cục bộ, dùng `<form @submit>` gọi hàm cục bộ như khuôn Rename/Export đang có. Không sửa thanh phạm vi Toàn cục/Tác phẩm. Không đổi mặc định ở lượt nhập Glossary hay Quy ước. Không đổi `ConflictDecision` phía Rust, vì webview luôn gửi quyết định tường minh.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| R1 | Mở thư viện | 29 bộ, chưa bấm xuất | Thanh thao tác ở đầu cột, không có checkbox nào | — |
| R2 | Bật xuất nhiều bộ | bấm "Xuất nhiều bộ" | hiện checklist cùng nút "Xuất N bộ đã chọn" và nút đóng | — |
| R3 | Xuất xong | chọn 3 bộ, xuất | một lượt IPC, ba dòng kết quả vẫn thấy được | tệp lỗi ghi lý do ngay trên dòng của nó |
| R4 | Đóng chế độ xuất | bấm nút đóng | checklist ẩn, các bộ đã tick được bỏ chọn | — |
| R5 | Danh sách rỗng | 0 bộ | không có nút "Xuất nhiều bộ"; Nhập/Mẫu/Bộ mới vẫn ở đầu cột | — |
| R6 | Proofread | tab Chỉ dẫn Proofreader | thanh không có "Thêm từ mẫu" | — |
| R7 | Nhập trùng tên | mở xem trước, bộ trùng tên khác thân | radio "Lấy của file" đã được chọn sẵn; xác nhận ngay thì gửi `take_theirs` | Ice vẫn đổi sang "Giữ của tôi" được |
| R8 | Chế độ chọn | đang bật xuất nhiều bộ, bấm vào một hàng | hàng đó đổi trạng thái tick, khung soạn bên phải không đổi bộ | — |

</frozen-after-approval>

## Code Map

- `src/PromptLibraryOverlay.vue:866-948` -- `nav.pl-list`: nhóm Work/Global (`workRows`, `globalRows`), `form.pl-export-many` (checklist, `onExportPicked`, `promptSetExportFiles`), ba nút cuối và `importOutcomeKey`. Đây là phần sắp xếp lại.
- `src/PromptLibraryOverlay.vue:664-693` -- `exportPicked`, `onTogglePickedForExport`, `pickedRows`, `onExportPicked`: dùng lại nguyên, chỉ thêm cờ `exportManyOpen` (ref cục bộ) và hàm bật/tắt.
- `src/PromptLibraryOverlay.vue:1183-1190` -- `.pl-list` hiện tự cuộn (`aura-allow-scroll`). Tách thành phần đầu cố định và phần thân tự cuộn; chú thích miễn trừ chuyển sang phần tử thực sự cuộn.
- `src/PromptLibraryOverlay.vue:1508-1527` -- CSS `.pl-export-*`; `.pl-row-new`/`.pl-row-import` là nút `ui-btn--quiet`.
- `src/promptSetImportState.ts:47,106,194` -- ba chỗ gán `decision = 'keep_mine'` (khai báo, lúc mở lại, `resetPromptImport`) đổi sang `'take_theirs'`. `src/PromptImportOverlay.vue:214-232`: đảo thứ tự hai radio cho "Lấy của file" đứng trước.
- `src-tauri/src/core/promptset/exchange.rs:280-284` -- doc comment của `ConflictDecision` đang ghi "mặc định KeepMine", sai sau thay đổi này; chỉ sửa lời, không sửa kiểu.
- `tests/frontend/promptImportOverlayRender.test.ts:158,311` -- đang khẳng định mặc định `keep_mine`, cần đổi.
- `src/i18n/vi.json:357-361` -- `export_many_title`, `export_many_button`, `import_button`. Thêm khoá cho nút mở/đóng chế độ xuất.
- `tests/frontend/promptSetExportMany.test.ts:115-185` -- tìm `.pl-export-many` ngay khi mount. Cần bấm mở chế độ xuất trước.
- `tests/frontend/promptLibraryOverlayRender.test.ts:157,763`, `tests/frontend/promptTemplatePicker.test.ts:122,143`, `e2e/specs/story-17-1-khung-lop-phu.e2e.mjs:19-25` -- tìm theo `data-*`, không phải sửa.

## Tasks & Acceptance

**Execution:**
- [x] `src/PromptLibraryOverlay.vue` -- dựng thanh `.pl-tools` ở đầu `nav.pl-list` (Nhập từ file, Thêm từ mẫu, Bộ mới, Xuất nhiều bộ), cố định khi danh sách cuộn; dời `importOutcomeKey` xuống dưới thanh; dựng khối xuất theo phương án đã chọn kèm `exportManyOpen`; đóng chế độ xuất thì xoá `exportPicked` -- bỏ danh sách lặp và đỡ phải cuộn.
- [x] `src/i18n/vi.json` -- thêm khoá nhãn cho nút mở và đóng chế độ xuất -- `check:i18n`.
- [x] `tests/frontend/promptSetExportMany.test.ts` -- bấm mở chế độ xuất trước khi tìm checkbox; thêm ca R1 (mặc định 0 checkbox), R4 (đóng thì bỏ chọn), R5 (0 bộ thì không có nút xuất) -- giữ các ca R3 hiện có.
- [x] `tests/frontend/promptLibraryOverlayRender.test.ts` -- thêm ca kiểm thứ tự thanh thao tác (Nhập đứng trước Mẫu, Mẫu trước Bộ mới), R6 và R8.
- [x] `src/promptSetImportState.ts`, `src/PromptImportOverlay.vue`, `src-tauri/src/core/promptset/exchange.rs` (chỉ doc comment) -- mặc định `take_theirs`, đặt radio "Lấy của file" trước -- R7.
- [x] `tests/frontend/promptImportOverlayRender.test.ts` -- sửa hai khẳng định mặc định; thêm ca xác nhận ngay không đổi gì thì gửi `take_theirs`.

**Acceptance Criteria:**
- R1: WHEN Thư viện prompt mở, the system shall hiện nút "Nhập từ file" là thao tác đầu tiên của cột trái, trước mọi hàng bộ prompt.
- R1: WHILE chưa bật chế độ xuất nhiều bộ, the system shall không hiện checkbox nào trong cột trái.
- R4: WHEN Ice đóng chế độ xuất, the system shall bỏ chọn mọi bộ đã tick.
- R7: WHEN màn xem trước lượt nhập mở ra với một bộ trùng tên, the system shall chọn sẵn "Lấy của file".

## Design Notes

Thanh thao tác: lưới hai cột trong cột rộng 259px, nút `ui-btn--quiet`. Hàng 1 là Nhập từ file · Thêm từ mẫu, hàng 2 là Bộ mới · Xuất nhiều bộ. Ở tab Proofread không có "Thêm từ mẫu" nên thanh còn ba nút và tự dồn. Thanh nằm ngoài vùng cuộn: `nav` là flex column, chỉ phần danh sách cuộn.

Chế độ chọn: khi `exportManyOpen` bật, vùng cuộn thay danh sách nút hàng bằng `form.pl-export-many` > `fieldset.pl-export-set` (có `legend`). Mỗi hàng là `label.ui-check` gồm checkbox thật, tên và huy hiệu tầng, giữ nhóm Tác phẩm/Toàn cục và thứ tự như danh sách thường. Chân cột "Xuất N bộ đã chọn" · "Xong" dính đáy vùng cuộn, kết quả từng tệp hiện ngay trên chân. Mỗi nút chỉ có một nghĩa, không dùng một nút hàng hai nghĩa. Trong lúc chọn, thanh thao tác ẩn nút "Xuất nhiều bộ" đi.

## Verification

**Commands:**
- `npx vitest run tests/frontend/promptSetExportMany.test.ts tests/frontend/promptLibraryOverlayRender.test.ts tests/frontend/promptTemplatePicker.test.ts tests/frontend/promptImportOverlayRender.test.ts` -- expected: xanh, mã thoát 0, không dòng Errors.
- `npm run check:i18n && npm run check:tokens && npm run check:commands` -- expected: xanh.

**Manual checks (if no CLI):**
- `npm run tauri dev`, mở Thư viện prompt có 29 bộ: "Nhập từ file" thấy ngay, không có hàng checkbox; bật xuất, tick 2 bộ, xuất ra thư mục và thấy 2 dòng kết quả. Nhập một tệp trùng tên thì "Lấy của file" đã được chọn sẵn. Chủ: Ice.

## Implementation Notes

- Nút trên thanh thao tác dùng lớp `.pl-tool-form`, không dùng `.pl-row-form`, để test và e2e đang đếm `.pl-row-form` vẫn chỉ thấy hàng bộ.
- `check:commands` chặn `@click` cục bộ, nên `onOpenExportMany`/`onCloseExportMany` vào `HANDLER_TABLE` dưới dạng `R_SUBMIT_DIRECT`, cùng khuôn `onOpenCreate`. Nút "Xong" là submit gắn vào một form rỗng riêng qua thuộc tính `form=`.
- Plan sai một chỗ: doc comment của `ConflictDecision` không trở thành sai, vì `store.rs` vẫn `unwrap_or(KeepMine)` khi webview không gửi quyết định. Bản sửa comment đã được trả về nguyên trạng, Rust không đổi.
- R6 nằm trong `promptLibraryProofreadCard.test.ts` vì tab Proofread cần mock mà tệp render test không có.

## Plan Change Log

## Review Triage Log

Lượt 1 (quick): 0 high · 0 medium · 5 low · 3 false · 0 maybe-false.
- low/patch — R8 không có ca nào bấm thật vào hàng; thêm ca tick một ô rồi khẳng định số đếm và khung soạn.
- false — `src/config/promptset.ts` ghi `null ⇒ keep_mine`: vẫn đúng ở tầng wire (`store.rs:784` `unwrap_or(KeepMine)`).
- low/patch — "Xong" không xoá kết quả xuất cũ, mở lại vẫn thấy dòng kết quả cũ; gọi `clearPromptSetActionFeedback()` khi đóng.
- low/reject — `exportManyOpen` còn bật khi danh sách về 0 bộ: hiếm gặp, và sửa phải thêm một lớp canh.
- low/reject — tiêu điểm rơi về `body` khi bật/tắt chế độ chọn: Ice dùng chuột, và sửa phải thêm phần quản lý tiêu điểm.
- low/patch — `v-else` bám vào form đóng rỗng có `v-if` trùng điều kiện; gộp hai form vào một `<template v-if>`.
- low/patch — comment trong test thuật lại assert; xoá đi.
- false — sổ sách plan (task chưa tick, `HANDLER_TABLE` vắng trong plan): không phải lỗi mã, đã ghi ở Implementation Notes.
- low/patch (tự thấy khi xét) — doc comment Rust bỏ chữ "mặc định" dù KeepMine vẫn là mặc định ở tầng wire; trả tệp về nguyên trạng.
- low/patch (tự thấy khi đối chứng) — tên ca test conflict vẫn ghi "mặc định giữ của tôi"; đổi thành "lấy của file". Đối chứng: gỡ `clearPromptSetActionFeedback()` thì R4 đỏ, trả mặc định `keep_mine` thì hai ca R7 đỏ.
