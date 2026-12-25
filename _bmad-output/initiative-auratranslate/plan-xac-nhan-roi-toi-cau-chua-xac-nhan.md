---
title: 'Xác nhận xong thì con trỏ tới câu chưa xác nhận kế tiếp'
type: feature
ticket: ''
created: '2026-12-11'
status: done
baseline_revision: '50cd460cff3129a2e19e83b105ce26d6ffc22bc2'
route: oneshot
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: ['quick']
review_loop_iteration: 0
context: ['src/AGENTS.md']
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Mỗi lần xác nhận (`editor.confirm_segment`), con trỏ sang câu liền sau dù câu đó đã ký (`src/panels/editorPanelState.ts::confirmCurrentSegmentUnguarded`). Vì vậy, khi Ice xác nhận liên tục nhiều câu, phải dừng ở cả những câu không còn việc gì.

**Approach (Ice quyết 2026-12-11):** Xác nhận xong, con trỏ tới câu chưa xác nhận gần nhất phía dưới. Câu đó chọn theo đúng vị từ của lệnh "Câu chưa xác nhận kế" (`segmentNavigation.ts::nextUnconfirmedId`): bỏ qua câu đã cắt bỏ, tính cả câu rỗng và câu đang gõ dở chưa lưu, không quay vòng. Danh sách xét là danh sách sau khi đã áp bước điền TM tự động sau xác nhận. Phía dưới không còn câu nào như vậy thì con trỏ ở nguyên câu vừa ký, và thanh trạng thái báo đã xác nhận và không còn câu chưa xác nhận ở phía dưới. Câu cuối Chương vẫn giữ câu báo `confirmed-last` sẵn có. Câu báo điền TM trượt vẫn được ưu tiên như cũ. Lệnh không đổi tên, không đổi phím.

**Thành công khi:** trong một Chương có câu 1–2 chưa ký, câu 3–4 đã ký và câu 5 chưa ký, Ice đứng ở câu 2 và bấm xác nhận thì con trỏ tới câu 5.

</frozen-after-approval>

## Implementation Notes

- Oneshot: thay một nhánh chọn đích trong `confirmCurrentSegmentUnguarded`, thêm một `NavNotice` kèm câu báo; dưới 100 dòng kể cả test.
- Đích chọn qua `danhSachDieuHuong()` sau khi ảnh chụp đã đổi câu vừa ký sang `confirmed` và sau `applyTmFilledAfterConfirm`. Câu TM điền vốn chưa ký và `replaceEditorSegment` chỉ đổi chữ, không đổi `status`, nên thứ tự hai bước không đổi đích.
- Cờ mới `kyHetChuaKyPhiaDuoi` đặt lại ở cùng hai chỗ với `kyTrungCauCuoi` (đầu lượt xác nhận và lúc đổi Chương); thứ tự ưu tiên câu báo: TM trượt > câu cuối Chương > hết câu chưa xác nhận phía dưới.
- Đối chứng đỏ: thay đích bằng câu liền sau ⇒ 3 ca mới đỏ; gỡ dòng đặt cờ ⇒ ca "con trỏ ở nguyên và báo" đỏ; gỡ dòng đặt lại cờ ở đầu lượt xác nhận, hoặc trỏ khoá `StatusBar` sang câu khác ⇒ ca render trong `editorNavNotice.test.ts` đỏ.
- `e2e/specs/editor-confirm-segment.e2e.mjs` dựng mọi câu `draft` nên câu liền sau cũng là câu chưa xác nhận kế; các spec e2e khác chưa rà và chưa chạy.

## Review Triage Log

Lượt quick, 7 phát hiện: 2 low sửa, 5 bác.
- low · patch · Không ca nào canh lượt đặt lại `kyHetChuaKyPhiaDuoi` ở đầu lượt xác nhận: thêm ca "báo rồi lượt ký sau dời được thì dọn" trong `editorNavNotice.test.ts`; gỡ dòng đặt lại thì đỏ.
- low · patch · Câu báo mới không có ca render qua `StatusBar`: cùng ca trên kiểm chữ trên thanh; trỏ khoá sang câu khác thì đỏ.
- false · reject · Thứ tự "chọn đích sau khi áp điền TM" không ca nào canh: `replaceEditorSegment` chỉ đổi chữ và xuất xứ, câu TM điền vốn chưa ký, nên đổi thứ tự không đổi đích; đã sửa câu ghi chú nói quá.
- low · reject · Không ca nào cho TM trượt cùng lúc hết câu phía dưới: biểu thức ưu tiên là một chuỗi ba điều kiện đọc thẳng; hiếm gặp và ca mới chỉ canh lại thứ tự viết sẵn.
- low · reject · Tiêu chí thành công (hai câu đã ký liên tiếp ở giữa) không dựng đúng chữ: ca "bỏ qua câu đã ký" đi qua cùng vòng lặp `buocTu` của vị từ đã có test riêng.
- false · reject · Câu về hưu phía dưới làm nhãn câu cuối sai: câu về hưu không vào `segments.value`; phía dưới chỉ còn câu cắt bỏ thì báo "không còn câu chưa xác nhận", đúng chữ plan.
- false · reject · Bốn spec e2e có thể dựa vào "sang câu liền sau": ba spec gọi thẳng `confirm_segment` của Rust không qua đường dời con trỏ; `story-12-7` ký câu đầu trong bốn câu `draft` rồi tự đặt lại con trỏ.

## Verification

**Commands:**
- `npx vitest run tests/frontend/editorConfirmSegment.test.ts tests/frontend/editorNavNotice.test.ts tests/frontend/editorTmFilled.test.ts tests/frontend/editorConfirmInFlightBlocksNav.test.ts tests/frontend/statusBar.test.ts tests/frontend/statusBarWorkspace.test.ts tests/frontend/gridConfirmWorkCost.test.ts` -- expected: xanh, mã thoát 0, không dòng Errors.
- `npm run check:i18n && npm run check:lint && npx vue-tsc --noEmit -p tsconfig.json` -- expected: mã thoát 0.

**Manual checks:**
- Ice, app thật: xác nhận liên tục bằng `⇧Enter` trong một Chương có câu đã ký xen giữa ⇒ con trỏ chỉ dừng ở câu chưa xác nhận.
