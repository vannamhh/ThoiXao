---
title: '"Nhập luôn, nối sau" ở Giữ khối đoạn giữ ranh giới đoạn nguồn thay vì gộp cả hàng lệch thành một segment'
type: bugfix
ticket: ''
created: '2026-12-02'
status: done
baseline_revision: 'd85703b9f6d13f9f76c22c3b04a1bf4543634a79'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: ['quick']
review_loop_iteration: 0
context:
  - '{project-root}/src-tauri/AGENTS.md'
  - '{project-root}/src/AGENTS.md'
  - '{project-root}/_bmad-output/initiative-auratranslate/plan-nhap-song-ngu-khoi-doan-thao-tac-tay.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Ở màn xem trước song ngữ, một hàng còn lệch (số đoạn nguồn khác số đoạn đích) mà bấm "Nhập luôn, nối sau" thì cả hàng thành MỘT segment, các đoạn nối liền nhau. Với `.docx` một hàng chứa cả Chương, Ice nhận một câu ~12 nghìn ký tự trong lưới Dịch (`0/1 đã xác nhận`) dù màn xem trước hiện đúng từng đoạn. Đây là mục nợ `deferred-work.md` (source_plan `plan-nhap-song-ngu-giu-khoi-doan.md`, Chủ: Ice).

**Approach:** Ở chế độ Giữ khối đoạn, nhánh "Nhập luôn" tách hàng lệch theo đoạn nguồn và ghép theo thứ tự: đoạn nguồn i ↔ mảnh đích i; mảnh đích dư nối (một dấu cách) vào bản dịch của segment cuối hàng; đoạn nguồn dư có bản dịch rỗng. Mọi segment của hàng đó mang dấu "chưa nối".

**Decisions (Ice, 2026-12-02):** Q1 = ghép theo thứ tự (không phải dồn cả bản dịch vào segment đầu). Q2 = chỉ chế độ Giữ khối đoạn; Tách câu giữ một segment cho mỗi hàng lệch như hôm nay.

**Success signal:** nhập tệp `.docx` thật trong `docs/` bằng "Nhập luôn, nối sau" ở Giữ khối đoạn khi chưa đánh dấu gì ⇒ Chương có 39 segment (bằng số đoạn nguồn màn xem trước hiện), 37 cặp đầu đúng, cả 39 mang dấu chưa nối.

## Boundaries & Constraints

**Always:** ranh giới nguồn lấy đúng `derived.source_sentences` (cùng thứ màn xem trước hiện); mảnh đích lấy đúng `derived.target_sentences`; mọi segment sinh ra từ hàng lệch đều ghi vào `segment_unlinked`; cờ `is_paragraph_end` theo luật khối (mọi segment bật, segment cuối Chương tắt); không mất ký tự nào của cột đích.

**Never:** đổi hành vi ở chế độ Tách câu; đổi đường hàng khớp, đường Chưa dịch/Bỏ (`resolve`), hay ô nguồn rỗng (vẫn bị từ chối); đem lại đề xuất ghép máy đã gỡ ở 7e900a0f; migration mới.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Đích nhiều hơn | khối, nguồn N, đích M > N | N segment; segment cuối mang đích N-1 … M-1 nối bằng một dấu cách; cả N chưa nối | — |
| Nguồn nhiều hơn | khối, nguồn N, đích M < N (M ≥ 1) | N segment; segment M … N-1 bản dịch rỗng; cả N chưa nối | — |
| Hàng khớp cạnh hàng lệch | khối, hàng 1 khớp, hàng 2 lệch | chỉ segment của hàng 2 chưa nối | — |
| Tách câu | câu, hàng lệch | một segment chưa nối như hôm nay | — |
| Ô nguồn rỗng | nguồn 0, đích > 0 | như hôm nay: nút bị khoá | — |

</frozen-after-approval>

## Code Map

- `src-tauri/src/core/segment/pipeline.rs:2337` -- nhánh `None if mismatched_rows == ImportUnlinked` trong `split_segments_step`. Thêm nhánh khối (`unit == BilingualUnit::Paragraph`) trước nhánh gộp hiện có; nhánh gộp giữ nguyên cho Tách câu. `push_pairs` (cùng hàm, phía trên) đặt `unlinked: false`; đừng dựng hàm thứ hai nếu chỉ cần tham số `unlinked`.
- `src-tauri/src/core/segment/bilingual.rs:150` -- doc-comment `BilingualSegment::unlinked` ("imported whole") sửa cho đúng cả hai chế độ.
- `src-tauri/src/commands/segment/import.rs:177` -- ghi `segment_unlinked` theo từng segment có `unlinked`; không đổi.
- `src-tauri/tests/bilingual_import_contract.rs:4162` -- `twin_docx_bytes()`: 10 đoạn nguồn, 11 mảnh đích, lệch thật ở `……` (nguồn 8) và hai dòng thừa (đích 9, 10). Dùng làm fixture. `confirm_block` (:3756) cứng `Refuse`; thêm tham số policy hoặc gọi thẳng `confirm_bilingual_import_with_policy`. Ca thật `real_docx_block_mode_…` (:4319) mẫu đọc `docs/` khi có.
- `src-tauri/tests/bilingual_import_contract.rs:527` -- ca Tách câu "one whole segment" giữ nguyên, nó là bằng chứng cho Never.
- `src/i18n/vi.json:1279` -- `bilingual_unlinked_hint` ("mỗi hàng lệch thành một câu") đúng cho Tách câu; thêm khoá cho Giữ khối đoạn.
- `src/BilingualImportPreviewOverlay.vue:1016` -- chọn khoá hint theo `bilingualImportPreviewParagraphBlocks`.
- `tests/frontend/importPreviewBilingual.test.ts` -- chỗ thêm ca hint theo chế độ.

## Tasks & Acceptance

**Execution:**
- [x] `src-tauri/src/core/segment/pipeline.rs` -- nhánh khối của ImportUnlinked: ghép theo thứ tự như Intent, `unlinked: true`, `is_paragraph_end: true` -- sửa lỗi gộp.
- [x] `src-tauri/src/core/segment/bilingual.rs` -- sửa doc-comment `unlinked`.
- [x] `src-tauri/tests/bilingual_import_contract.rs` -- ca mới trên `twin_docx_bytes()` ở khối + ImportUnlinked: 10 segment; segment 0–7 khớp cặp nguồn/đích tương ứng; segment 8 `……` ↔ `Mưa tuyết táp vào mắt.`; segment 9 `雨雪…` ↔ `(Còn tiếp) Dịch từ: https://example.org/chuoc-toi`; `segment_unlinked` có đủ 10 id; segment cuối `is_paragraph_end` tắt. Ca nguồn nhiều hơn (CSV nhỏ, khối, 3 đoạn nguồn vs 2 đoạn đích ⇒ 3 segment, cái cuối rỗng). Ca thật trên `docs/` (bỏ qua khi thiếu tệp): 39 segment, segment 3 nguồn bắt đầu `离开明媚如画的江南` và đích bắt đầu `Rời khỏi vùng Giang Nam`.
- [x] `src/i18n/vi.json` + `src/BilingualImportPreviewOverlay.vue` -- hint riêng cho khối: mỗi đoạn nguồn một câu ghép theo thứ tự, mang dấu chưa nối.
- [x] `tests/frontend/importPreviewBilingual.test.ts` -- hint đổi theo chế độ.

**Acceptance Criteria:**
- Given hàng lệch ở Giữ khối đoạn, when gỡ nhánh khối mới (giữ chữ ký), then ca twin đỏ vì ra 1 segment thay vì 10.
- Given Chương nhập bằng nhánh mới, when mở lưới Dịch, then mỗi đoạn một dòng và dòng nào cũng mang dấu chưa nối.

## Implementation Notes

- Nhánh khối dùng lại `push_pairs` với tham số `unlinked`; Tách câu giữ nhánh gộp cũ.
- Đối chứng đỏ: gỡ nhánh khối ⇒ ba ca mới đỏ (1 segment thay vì 10/39, CSV ra `P1 P2 P3`); gỡ điều kiện nguồn không rỗng ⇒ ca ô nguồn rỗng panic `attempt to subtract with overflow`.
- Ca tệp thật chạy trên máy Ice: 39 segment, segment 37 là `……` ↔ `Mưa tuyết…`, 39 dấu chưa nối.

## Plan Change Log

## Review Triage Log

Pass 1 (quick): high 0 · medium 3 · low 4 · false 0 · maybe-false 1.
- medium · patch · ca twin chỉ kiểm segment 3 và `starts_with` ⇒ nay so trọn vector 10 cặp.
- low · patch · ca tệp thật chỉ kiểm segment 3 ⇒ thêm segment 37 `……` ↔ `Mưa tuyết`.
- medium · patch · nhánh mới chép vòng `push_pairs` trái Code Map ⇒ `push_pairs` nhận `unlinked`.
- medium · patch · dòng ma trận "Ô nguồn rỗng" không có ca khối + ImportUnlinked, gỡ điều kiện không đỏ ⇒ thêm ca, đối chứng đỏ bằng overflow.
- low · patch · AC2 cần lượt dùng thật không có mục nợ ⇒ thêm mục `deferred-work.md` Chủ: Ice.
- low · patch · doc-comment `unlinked_count` ở `chapter.rs`, `config/chapter.ts` còn nói "imported whole" ⇒ sửa.
- low · patch · ca hint vitest không kiểm lời còn lại vắng mặt ⇒ thêm `not.toContain`, cố định chế độ đầu.
- maybe-false · defer · e2e `story-12-6-import-preview` dùng CSV chỉ lệch ở Tách câu trong khi mặc định là khối (có từ 37e3f5dd) ⇒ mục nợ Chủ: Amelia.

## Design Notes

Ghép theo thứ tự lặp lại phép ghép mà màn xem trước đang vẽ (đoạn i nguồn cạnh đoạn i đích), nên Chương nhập vào trông đúng như Ice đã thấy; dấu chưa nối trên MỌI segment của hàng là thứ ngăn đây thành "khớp giả" kiểu 7e900a0f, vì máy không biết chỗ lệch nằm đâu. Mục nợ ở `deferred-work.md` đóng bằng dòng `→ ✅ ĐÃ ĐÓNG 2026-12-02` cho chế độ khối và `→ 🟡` cho Tách câu (vẫn một segment/hàng, Chủ: Ice).

## Verification

**Commands:**
- `npm run build && cargo test --manifest-path src-tauri/Cargo.toml --test bilingual_import_contract` -- expected: xanh, ca mới có mặt.
- `npx vitest run tests/frontend/importPreviewBilingual.test.ts` -- expected: xanh.
- `npm run check:i18n` -- expected: xanh.

**Manual checks (if no CLI):**
- Ice nhập lại tệp `docs/` bằng "Nhập luôn, nối sau" ở Giữ khối đoạn trong app thật: lưới Dịch có 39 dòng, mỗi dòng có dấu chưa nối.
