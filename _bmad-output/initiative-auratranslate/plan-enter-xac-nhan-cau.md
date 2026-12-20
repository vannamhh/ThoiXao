---
title: 'Đổi phím xác nhận câu sang Enter, xuống dòng trong câu bằng Shift+Enter'
type: feature
ticket: ''
created: '2026-12-20'
status: built
baseline_revision: 'fc19939955bdd1c457ead08f5164c486a7303bad'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: ['quick']
review_loop_iteration: 0
context: ['src/AGENTS.md', '_bmad-output/initiative-auratranslate/ux-auratranslate/EXPERIENCE.md']
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Xác nhận câu diễn ra rất thường xuyên; bấm `Shift+Enter` hoặc `Mod+Enter` mỗi câu không thuận tiện.

**Approach:** Đổi mặc định *Xác nhận câu đang sửa* (`editor.confirm_segment`) sang `Enter` trong ô bản dịch, còn `Shift+Enter` xuống dòng trong câu. Cập nhật `EXPERIENCE.md §Phím` (đảo lệnh cấm `Enter` trần cũ), giữ nguyên chốt IME và ràng buộc để `Enter` trần không cướp nút bấm hay danh sách ngoài lưới.

**Thành công khi:** Ở mặc định, trong ô bản dịch bấm `Enter` xác nhận và sang câu chưa xác nhận kế tiếp, bấm `Shift+Enter` chèn `\n` không tách câu, còn `Enter` ngoài ô bản dịch (nút, Thư viện, Chế độ đọc, `<input>`/`<textarea>`) chạy hành vi gốc.

## Boundaries & Constraints

**Quyết định của Ice (2026-12-20):**
1. Mặc định `editor.confirm_segment` chỉ là `['Enter']` (bỏ `Mod+Enter`).
2. Không tự sửa/xoá cấu hình trong `global.db` — máy từng gán `Shift+Enter` bấm "Về mặc định" ở màn Phím tắt.
3. Mở rộng `chordFiresInEditingHost` chung cho cả 8 lệnh `editor.*` có cờ `firesInEditingHost`, giữ `Shift+Enter`, và ràng buộc `Enter` trần chỉ bắn trong ô bản dịch.

**Always:**
- `Enter` trần của lệnh `firesInEditingHost` **chỉ bắn khi đích là editing host (`isContentEditable === true`, tức `.cell-tgt`)**; mọi đích khác (`<button>`, `<a>`, thẻ Thư viện, hàng Chương, câu Chế độ đọc, thanh TM/Glossary, `<input>`, `<textarea>`, `<body>`) trả `false`, không `preventDefault`.
- Thứ tự chốt trong `keys.ts::handle` giữ nguyên: IME (`isComposing === true || keyCode === 229`) trước, AD-49 Rule ① (`Mod+Z`) tiếp theo.
- `Shift+Enter` mặc định trong ô nhường trình duyệt (`library.continue_translation` không bật `firesInEditingHost`), đi qua `GridPanel.vue::onBeforeInput` (`insertLineBreak`) chèn `\n` phẳng (AD-46), không tách câu (AD-37).
- `src/commands/{index,registry,keys}.ts` giữ chuẩn erasable-only TS (Node thuần cho `check:commands`).
- Cập nhật `EXPERIENCE.md §Phím` tại chỗ bằng `🔵 2026-12-20`.

**Never:**
- Không đổi `library.continue_translation` (`Shift+Enter`) ngoài ô; không di trú `global.db`; không đụng SQLite/Rust; không chặn người dùng gán lại phím xác nhận (khi đổi phím khác, `Enter` trần tự về xuống dòng).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| R1 | Xác nhận `Enter` trong ô | Mặc định, đích `.cell-tgt`, bấm `Enter` | `preventDefault()`, chạy `editor.confirm_segment`, không chèn `\n` | Ô rỗng / flush trượt theo đường lỗi cũ |
| R2 | Xuống dòng `Shift+Enter` | Mặc định, đích `.cell-tgt`, bấm `Shift+Enter` | `keys.ts` trả `false`, `insertLineBreak` đi qua chèn `\n` | Không gọi `library.continue_translation` |
| R3 | `Enter` ngoài ô (nút/thẻ/dòng) | Mặc định, đích `<button>`, `<a>`, thẻ Thư viện, Chế độ đọc, strip, `<body>` | `keys.ts` trả `false`, không `preventDefault`, không xác nhận | — |
| R4 | `Enter` trong `<input>`/`<textarea>` | Mặc định, đích ô nhập thường (`GlossaryQuickAdd`, tìm kiếm…) | `keys.ts` trả `false`, ô xử lý `Enter` bình thường | — |
| R5 | IME dựng / chốt chữ | Đích `.cell-tgt`, `Enter` với `isComposing: true` hoặc `keyCode: 229` | `keys.ts` trả `false`, không xác nhận | — |
| R6 | Giữ phím `Enter` | Đích `.cell-tgt`, `Enter` với `repeat: true` | `preventDefault()`, không dispatch lặp | — |
| R7 | Gán lại sang phím khác | Override `editor.confirm_segment` = `Mod+Enter` hoặc `Shift+Enter`, trong ô | `Enter` trả `false` (xuống dòng); `Shift+Enter` vẫn xác nhận trong ô | — |
| R8 | Màn Phím tắt | Gán `Enter` hoặc `Alt+N` cho lệnh có cờ | `Enter`: không báo `not_in_cell`; `Alt+N`: báo `not_in_cell` có nêu `Enter` | Trùng phím ⇒ báo xung đột như cũ |

</frozen-after-approval>

## Code Map

- `src/commands/keys.ts` -- `ChordEvent` (:38–57, thêm `keyCode?: number`); `chordFiresInEditingHost` (:465–469); `createKeymap`/`handle` (:499–586, chốt IME :540, thêm `editingHostOnly`).
- `src/commands/index.ts` -- `editor.confirm_segment` (:3688, đổi `keys: ['Enter']`); `library.continue_translation` (:2414, giữ nguyên).
- `src/panels/GridPanel.vue` -- `onBeforeInput` (:1694–1737, `insertLineBreak` đi qua sẵn; giữ `insertParagraph` cho fallback khi đổi phím); không sửa.
- `src/config/shortcutsState.ts` -- `handleCaptureKey` (:395–398, dùng `chordRunsWhileTyping`).
- `src/i18n/vi.json` -- :1889 `shortcuts.not_in_cell`.
- `tests/frontend/keysFireInTranslationCell.test.ts` & `shortcutsCaptureNotInCell.test.ts` -- R1–R8.
- `e2e/specs/editor-confirm-segment.e2e.mjs` (:75–78), `e2e/measure/confirm-trace.e2e.mjs`, `e2e/measure/confirm-typing-parallel.e2e.mjs` -- đổi phím tổng hợp sang `Enter` trần.
- `_bmad-output/initiative-auratranslate/ux-auratranslate/EXPERIENCE.md` (:331–348) & `deferred-work.md` (mục thử tay IME, nâng `ITEM_FLOOR` nếu `check:debt-owner` yêu cầu).

## Tasks & Acceptance

**Execution:**
- [x] `src/commands/keys.ts` -- thêm `keyCode?: number` vào `ChordEvent`; chốt IME `isComposing === true || keyCode === 229`; mở rộng `chordFiresInEditingHost` cho `code === 'Enter' && !mods.alt`; thêm `editingHostOnly` khi `firesInEditingHost` + `Enter` trần và trả `false` khi `!isEditingHost(event.target)` -- xác nhận trong ô, không cướp `Enter` ngoài ô.
- [x] `src/commands/index.ts` -- đổi `editor.confirm_segment` sang `keys: ['Enter']` -- áp phím mặc định mới.
- [x] `src/i18n/vi.json` -- cập nhật `shortcuts.not_in_cell` bổ sung `Enter` / `⇧Enter` -- khớp tập phím chạy trong ô.
- [x] `tests/frontend/keysFireInTranslationCell.test.ts` & `tests/frontend/shortcutsCaptureNotInCell.test.ts` -- phủ R1–R8 qua `installCommands` thật và `handleCaptureKey`, có đối chứng đỏ cho `editingHostOnly` và `keyCode === 229` -- bảo vệ không thoái lui.
- [x] `e2e/specs/editor-confirm-segment.e2e.mjs`, `e2e/measure/confirm-trace.e2e.mjs`, `e2e/measure/confirm-typing-parallel.e2e.mjs` -- chuyển phím tổng hợp từ `Mod+Enter` sang `Enter` trần -- khớp mặc định mới.
- [x] `_bmad-output/initiative-auratranslate/ux-auratranslate/EXPERIENCE.md` & `deferred-work.md` -- thêm ghi chú `🔵 2026-12-20` và mục nợ thử tay IME thật (macOS Ice, Windows `B7`) -- đồng bộ tài liệu.

**Acceptance Criteria:**
- WHEN con trỏ trong ô bản dịch (mặc định, không đang dựng IME) và bấm `Enter`, the system shall xác nhận câu, không chèn dòng mới, và nhảy tới câu chưa xác nhận kế tiếp.
- WHEN con trỏ trong ô bản dịch (mặc định) và bấm `Shift+Enter`, the system shall chèn `\n` trong ô mà không xác nhận, không tách câu, không chạy `library.continue_translation`.
- WHEN tiêu điểm ở ngoài ô bản dịch (nút, thẻ Thư viện, hàng Chương, Chế độ đọc, strip, `<input>`/`<textarea>`) và bấm `Enter`, the system shall nhường phần tử có tiêu điểm và không gọi `editor.confirm_segment`.

## Implementation Notes

- Hai mục nợ thử tay IME thật (macOS Ice, Windows `B7`) đẩy tổng sổ nợ lên 34 mục; nâng `ITEM_FLOOR` trong `scripts/check-debt-owner.mjs` từ `27` lên `29` (`ceil(0.85 × 34)`) theo yêu cầu của `check:debt-owner`.
- Đối chứng đỏ đã chạy và khôi phục: gỡ nhánh `editingHostOnly` ⇒ 8/30 ca R3 ngoài ô đỏ; gỡ `|| event.keyCode === 229` ⇒ ca R5 `keyCode: 229` đỏ.
- Đã kiểm tra đủ R1–R8 trên diff thật (`/tmp/bmad-diff-enter-xac-nhan-cau.patch`).

## Plan Change Log

## Review Triage Log

Lượt quick, 2 phát hiện: 0 high, 0 medium, 2 low, 0 false, 0 maybe-false; 2 patch.
- low · patch · `src/commands/keys.ts:270` (`chordFromEvent`) & `src/config/shortcutsState.ts:415` (`isStillTyping`): thiếu chốt `event.keyCode === 229` vừa thêm vào `ChordEvent` và `handle()`, khiến phím commit IME (`isComposing: false, keyCode: 229`) lọt qua màn bắt phím tắt thay vì tiếp tục chờ.
- low · patch · `src/commands/index.ts:3650-3684` & `src/commands/registry.ts:95`: khối chú thích gắn ngay trên `editor.confirm_segment` vừa sửa vẫn khẳng định phím là `Mod+Enter` và mang mã story/ngày/banner (trái `AGENTS.md §Code comments`); doc-comment công khai của `CommandSpec.firesInEditingHost` chưa nêu `Enter` trần và ràng buộc chỉ bắn trong ô bản dịch.

## Design Notes

- `keys.ts::handle` chỉ vào nhánh nhường vùng gõ khi `isTypingZone` là `true`, trong khi `<button>`, `<a>`, thẻ Thư viện, dòng Chế độ đọc và strip có `isTypingZone === false`. Vì vậy biên dịch thêm `editingHostOnly = spec.firesInEditingHost === true && code === 'Enter' && lacksPrimaryMod(mods) && !mods.shift && !mods.alt` và kiểm `if (entry.editingHostOnly && !isEditingHost(event.target)) return false` trước `preventDefault`.
- `Shift+Enter` trong ô bản dịch không cần sửa `GridPanel.vue`: `library.continue_translation` không có `firesInEditingHost` nên `keys.ts` nhường sẵn, và `GridPanel.vue:1736` cho `insertLineBreak` đi qua.

## Verification

**Commands:**
- `npx vitest run tests/frontend/keysFireInTranslationCell.test.ts tests/frontend/shortcutsCaptureNotInCell.test.ts tests/frontend/editorTypingZone.test.ts tests/frontend/gridSentenceMenu.test.ts tests/frontend/libraryContinueTranslation.test.ts` -- expected: xanh, mã thoát 0.
- `npm run check:commands && npm run check:i18n && npm run check:lint && npm run check:debt-owner && npx vue-tsc --noEmit -p tsconfig.json` -- expected: mã thoát 0.

**Đối chứng đỏ:** gỡ `editingHostOnly` ⇒ R3 đỏ; gỡ `keyCode === 229` ⇒ R5 đỏ.

**Manual checks (if no CLI):**
- Ice (macOS WKWebView): bấm "Về mặc định" ở Cài đặt → Phím tắt nếu từng gán `Shift+Enter`; thử gõ Telex/VNI/EVKey (`Enter` lúc dựng/chốt dấu không xác nhận nhầm; `Enter` lúc đã chốt chữ thì xác nhận; `Shift+Enter` xuống dòng phẳng; `Enter` trên nút/Thư viện/Chế độ đọc/tìm kiếm bình thường).
- Windows (WebView2, `B7`): lặp cùng phép thử bộ gõ tiếng Việt và `Shift+Enter`.
