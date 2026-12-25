---
title: 'Tra từ ở nguồn tự đưa tab Tra cứu lên trước trong nhóm tab chung với Dịch AI'
type: feature
ticket: ''
created: '2026-12-10'
status: done
baseline_revision: '86872044d9a453928420d7eeb311eba43c85a219'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: []
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Trong Workspace, khi Tra cứu và Dịch AI nằm chung một nhóm tab (tầng `short` tự gộp, hoặc người dùng tự kéo) và tab Dịch AI đang hiện, tra một từ ở nguồn (thả chuột / `Mod+Alt+L`) chạy lượt tra nhưng tab không đổi, nên người dùng không thấy kết quả.

**Approach:** Handler `lookup.lookup_selection` gọi một cổng dock mới đưa `panel.lookup` thành tab đang hiện của nhóm nó trước khi tra, không kích hoạt nhóm, không dời tiêu điểm DOM, không đổi `activePanel` của dock. Không làm gì khi Tra cứu đã hiện, đang ẩn/rút vào ngăn kéo, khi nhóm đang hiện chính lưới (`panel.grid`), khi không ở Workspace hoặc Review Mode đang hiện.

**Success signal:** Với Tra cứu và Dịch AI chung nhóm, tab Dịch AI đang hiện, tra một từ ở nguồn ⇒ tab Tra cứu hiện ngay và tiêu điểm vẫn ở lưới.

</frozen-after-approval>

## Implementation Notes

- Oneshot: một cổng mới đi đúng khuôn `applyPreset`/`togglePanel` (cổng `dockController` → dep tiêm ở `main.ts` → handler command), khoảng 30 dòng mã và một tệp test.
- Bác `panel.api.setActive()`: nó kích hoạt cả nhóm nên `activePanel` của dock thành Tra cứu, và `reviewModeState` đọc `activeDockPanelId()` làm chủ tiêu điểm lúc rời Review Mode. Thay bằng `group.model.openPanel(panel, { index, skipSetGroupActive: true })`: khi nhóm không active, dockview không phát `onDidActivePanelChange` (nó lọc `event.panel !== activePanel`).
- ⚠️ Origin mặc định của dockview là `'user'`; gọi thẳng model khi nhóm của Tra cứu ĐANG active sẽ phát sự kiện với origin `'user'` và `enterFocus` cướp tiêu điểm. Nhánh đó dùng `panel.api.setActive()` (origin `'api'`).
- Đối chứng đỏ (gỡ thật, chạy lại tệp test): bỏ lời gọi trong handler đỏ 2 ca; bỏ nhánh `setActive` đỏ ca tiêu điểm (tiêu điểm sang `<section>` của Tra cứu); bỏ chặn lưới đỏ ca nhóm chung với lưới.
- Ca nhóm Tra cứu đang active phải kích hoạt bằng `pointerdown` thật lên tab Dịch AI: `restore()` không giữ `activeGroup` của JSON đã lưu.
- Lệch Intent có chủ ý: ở nhánh nhóm Tra cứu đang active, `activePanel` của dock đổi từ Dịch AI sang Tra cứu. Không tránh được, vì `activePanel` chính là tab đang hiện của nhóm active. Nhánh thường (lưới active) giữ nguyên `activePanel`.
- `revealPanelTab` gọi `restoreFocusIfLost` sau khi đổi tab: dockview gỡ nội dung panel bị che khỏi DOM, nên tiêu điểm đang ở Dịch AI rơi về `body` (đối chứng gỡ lời gọi: ca tiêu điểm đỏ, `activeElement` là `<body>`).
- Ngoài phạm vi: tra từ bảng `Mod+K` và lượt chạy lại khi bật/tắt nguồn từ điển không đổi tab; tầng `narrow` (Tra cứu rút vào ngăn kéo) không tự mở ngăn kéo.

## Review Triage Log

- medium · patch: tiêu điểm trong Dịch AI rơi về `body` khi nhánh `setActive` gỡ nội dung. Tái hiện được bằng ca mới, đã sửa bằng `restoreFocusIfLost`.
- medium · patch: ca tiêu điểm cũ focus một `<input>` ngoài dock nên né lỗi trên. Đã thêm ca giữ tiêu điểm trong panel Dịch AI sau cú bấm tab thật.
- low · patch: ca đầu không kiểm tiêu điểm ở lưới. Đã thêm assert `activeElement` giữ nguyên.
- low · ghi chú: nhánh nhóm active đổi `activePanel`. Không tránh được, đã ghi ở Implementation Notes.
- low · patch: thụt lề `revealPanelTab,` trong `onActivated`. Đã sửa.
- low · patch: thiếu ca Tra cứu đang ẩn. Đã thêm ca (`revealPanelTab` trả `false`, lượt tra vẫn chạy).

## Verification

**Commands:**
- `npx vitest run tests/frontend/lookupRevealTab.test.ts` -- expected: mọi ca xanh
- `npx vue-tsc --noEmit -p tsconfig.json` -- expected: không lỗi kiểu
- `npm run check:commands` -- expected: xanh
