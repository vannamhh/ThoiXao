---
title: 'Bỏ đường kẻ ngăn giữa các hàng Thể loại trong Cài đặt'
type: chore
ticket: ''
created: '2026-12-10'
status: done
baseline_revision: '7f788a6425a1700887a8eb0d5042dc41b28519dc'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: ['quick']
review_loop_iteration: 0
context:
  - '{project-root}/src/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Mục Cài đặt › Thể loại vẽ một đường kẻ 1px (`--color-outline`) dưới mỗi hàng; Ice muốn bỏ đường này (ảnh chụp đánh dấu khoảng giữa hàng "Thời sự" và "Bình luận – Chính luận").

**Approach:** Bỏ `border-bottom` của `.sg-row` trong `src/SettingsGenreSection.vue`; giữ nguyên padding nên khoảng cách giữa các hàng vẫn đến từ `--space-unit`. Chỉ mục Thể loại; đường kẻ ở các mục Cài đặt khác không đổi.

**Success signal:** Mở Cài đặt › Thể loại, không còn đường kẻ ngang nào giữa các hàng thể loại.

</frozen-after-approval>

## Implementation Notes

- Oneshot: thay đổi một dòng CSS trong một tệp, không có test nào đọc viền của `.sg-row`.

## Verification

**Commands:**
- `npx vitest run tests/frontend/settingsGenreSection.test.ts` -- expected: mọi ca qua, mã thoát 0.

**Manual checks (if no CLI):**
- Cài đặt › Thể loại trong app thật: hàng không còn đường kẻ, khoảng cách giữa các ô xám vẫn đều.

## Review Triage Log

- quick: 0 phát hiện; reviewer xác nhận `.sg-row` chỉ dùng trong tệp này nên mục Cài đặt khác giữ đường kẻ.
