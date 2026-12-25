---
title: 'Phím không ⌘ của lệnh Lưới chạy được trong ô bản dịch'
type: feature
ticket: ''
created: '2026-12-11'
status: done
baseline_revision: 'd6b5c6e181b4d8300d9ef96c97cdeeabfc72118d'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: ['quick']
review_loop_iteration: 0
context: ['src/AGENTS.md', '_bmad-output/initiative-auratranslate/ux-auratranslate/EXPERIENCE.md']
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Khi con trỏ ở trong ô bản dịch, chỉ những hợp âm có `⌘`/`Ctrl` mới chạy (`src/commands/keys.ts::handle`, luật vùng gõ), ngoại lệ duy nhất là `Shift+Enter` của lệnh xác nhận. Ice phải đưa chuột ra ngoài ô mới dùng được phím đi tới câu chưa xác nhận. Ngoài ra, màn Phím tắt chỉ nhận được `F3` và `F8` trong cả dãy phím F.

**Approach:** Lệnh di chuyển và xác nhận của Lưới khai một cờ. Hợp âm không gõ ra chữ mà người dùng gán cho các lệnh này sẽ chạy trong ô bản dịch. Màn Phím tắt nhận đủ F1–F12, và nói rõ khi một hợp âm vừa gán cho các lệnh đó sẽ không chạy trong ô.

**Thành công khi:** Ice gán `F2` cho "Câu chưa xác nhận kế", gõ trong một ô bản dịch, bấm `F2` thì con trỏ tới câu chưa xác nhận kế tiếp mà không cần chạm chuột.

## Boundaries & Constraints

**Quyết định của Ice (2026-12-11):**
1. Cho phím không `⌘` chạy trong ô, thay vì gán sẵn phím mặc định có `⌘`. Ice tự gán, không thêm phím mặc định nào.
2. Tập hợp âm được chạy trong ô: `F1`–`F12` với mọi phím bổ trợ, `⌥`+mũi tên (không kèm `⇧`), và `⇧Enter` (giữ như cũ).
3. Gán một hợp âm sẽ không chạy trong ô cho một lệnh có cờ: vẫn cho gán, và màn Phím tắt báo một câu.

**Always:**
- Chỉ áp khi đích là editing host (`isContentEditable`). Ô input hay textarea ngoài Lưới vẫn để ô xử lý như cũ.
- Hai luật đứng trước luật vùng gõ vẫn giữ nguyên thứ tự: IME (`isComposing`) và `Mod+Z` (AD-49 Rule ①).
- Hợp âm gõ ra chữ (`⌥`+chữ, `⌥`+số, `⌥`+dấu), mũi tên trần hay kèm `⇧`, `Enter` trơn, `Tab`, `Esc`, `Backspace` vẫn để ô xử lý dù lệnh có cờ.
- Lệnh có cờ: `editor.confirm_segment`, `editor.next_untranslated`, `editor.next_unconfirmed`, `editor.prev_unconfirmed`, `editor.next_segment`, `editor.prev_segment`, `editor.next_chapter`, `editor.prev_chapter`.

**Never:**
- Không đổi phím mặc định của lệnh nào.
- Không làm "xác nhận nhanh nhiều câu" ở đây. Việc đó đã ghi trong `deferred-work.md` mục 2026-12-11, chủ là Ice.
- Không chặn lượt gán nào ở màn Phím tắt.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| R1 | Phím F trong ô | `F2` gán cho lệnh có cờ, đích là contenteditable | Lệnh chạy, có `preventDefault` | — |
| R2 | `⌥`+mũi tên trong ô | `Alt+ArrowRight` gán cho lệnh có cờ | Lệnh chạy | — |
| R3 | `⌥⇧`+mũi tên | `Alt+Shift+ArrowDown` gán cho lệnh có cờ | Ô xử lý (bôi đen), lệnh không chạy | — |
| R4 | Hợp âm gõ ra chữ | `Alt+N` gán cho lệnh có cờ | Ô xử lý, lệnh không chạy | — |
| R5 | Lệnh không cờ | `F2` gán cho `reading.*`/lệnh khác | Trong ô: ô xử lý; ngoài ô: lệnh chạy | — |
| R6 | Ô input ngoài Lưới | `F2` gán cho lệnh có cờ, đích INPUT | Ô xử lý | — |
| R7 | IME đang dựng chữ | `isComposing` | Không lệnh nào chạy | — |
| R8 | `⇧Enter` mặc định | Chưa gán lại | Ô xuống dòng như trước | — |
| R9 | Gán F khác F3/F8 | Bấm `F5` ở màn Phím tắt | Ghi `F5`, hiện `F5` trong bảng | — |
| R10 | Báo lúc gán | `Alt+N` cho lệnh có cờ | Gán xong, hiện câu báo "không chạy khi đang gõ trong ô bản dịch" | — |
| R11 | Không báo thừa | `F2` hoặc `⌘X` cho lệnh có cờ; `Alt+N` cho lệnh không cờ | Không câu báo | — |

</frozen-after-approval>

## Code Map

- `src/commands/keys.ts` -- `NAMED_CODES` (~97) chỉ có `F3`, `F8`; `codeToKey` tra ngược theo bảng này. `handle` (~520): vế `firesWhileTyping && isEditingHost` (~539) là chỗ mở rộng; `compiled[].firesWhileTyping` tính lúc biên dịch (~512). `lacksPrimaryMod`, `isEditingHost`, `parseChord` (~166, chưa export).
- `src/commands/registry.ts` -- `CommandSpec.shiftEnterWhileTyping` (~96), chuẩn hoá trong `frozen()` (~156).
- `src/commands/index.ts` -- tám lệnh `editor.*` (~3700–3930); `editor.confirm_segment` đang khai `shiftEnterWhileTyping: true`.
- `src/config/shortcutsState.ts::handleCaptureKey` (~366) -- sau `commitBindings`, `notice.value = null`; câu báo mới đặt ở đây. `labelOf` dùng `commandRegistry.list()`.
- `src/i18n/vi.json` ~1879 -- khoá `shortcuts.*`; `src/SettingsShortcutsSection.vue:141` đã hiện `shortcutNotice`, không cần sửa.
- `tests/frontend/keysShiftEnterConfirmInTypingZone.test.ts` -- khuôn `keymapWith(chord, flag)` và ca qua `installCommands` thật.
- `_bmad-output/initiative-auratranslate/ux-auratranslate/EXPERIENCE.md:336` -- hàng `Shift+Enter` ghi "ngoại lệ duy nhất", không còn đúng.
- Bẫy: kiểm `scripts/check-commands.mjs` có đọc `NAMED_CODES` hay số hàng của nó không trước khi thêm F1–F12.

## Tasks & Acceptance

**Execution:**
- [x] `src/commands/registry.ts` -- đổi tên `shiftEnterWhileTyping` thành `firesInEditingHost`, vẫn chuẩn hoá về `boolean`.
- [x] `src/commands/keys.ts` -- thêm F1–F12 vào `NAMED_CODES`; thêm vị từ thuần `chordFiresInEditingHost(mods, code)` cho tập ở Quyết định #2; export `chordRunsWhileTyping(chord, platform)` (có `⌘`/`Ctrl` hoặc thuộc tập đó) cho màn Phím tắt; `firesWhileTyping` của entry = cờ của lệnh và vị từ.
- [x] `src/commands/index.ts` -- tám lệnh khai `firesInEditingHost: true`.
- [x] `src/config/shortcutsState.ts`, `src/i18n/vi.json` -- sau khi gán thành công, lệnh có cờ mà `!chordRunsWhileTyping` thì đặt `shortcuts.not_in_cell`.
- [x] `tests/frontend/keysShiftEnterConfirmInTypingZone.test.ts` -- đổi tên cờ; đổi tên tệp thành `keysFireInTranslationCell.test.ts`; thêm R1–R7 ở tầng `createKeymap` và R1 qua `installCommands` thật với `editor.next_unconfirmed`.
- [x] `tests/frontend/shortcutsCaptureNotInCell.test.ts` -- R9–R11 qua `handleCaptureKey`.
- [x] `EXPERIENCE.md` hàng `Shift+Enter` -- thêm ghi chú 🔵 2026-12-11 về tập mới.

**Acceptance Criteria:**
- WHEN Ice gán `F2` cho "Câu chưa xác nhận kế" và bấm `F2` khi đang gõ trong ô bản dịch, the system shall dời con trỏ tới câu chưa xác nhận kế tiếp và không chèn gì vào ô.
- WHEN Ice gán `⇧Enter` cho "Xác nhận câu đang sửa", the system shall xác nhận như trước.

## Implementation Notes

- `NAMED_CODES` chỉ có `F3`, `F8` trước lượt này, nên màn Phím tắt báo "phím không dùng được" cho mọi phím F khác; nay đủ F1–F12. Ca "phím ngoài bảng ⇒ `null`" trong `scripts/check-commands.mjs` đổi từ `F1` sang `F13`.
- `chordFiresInEditingHost` là vị từ thuần dùng chung cho `keys.ts::handle` và câu báo ở màn Phím tắt, để hai chỗ không lệch nhau.
- Mục nợ "xác nhận nhanh nhiều câu" đẩy sổ nợ lên 27 mục; `ITEM_FLOOR` của `check:debt-owner` nâng 21 → 23 đúng theo lời cổng.
- Đối chứng đỏ đã chạy: gỡ `isEditingHost` (R6), vế `!mods.shift` (R3), `F5` khỏi `NAMED_CODES` (R9), dòng đặt câu báo (R10), vế cờ lệnh (R11), lượt xoá câu báo (R11); mỗi lần đỏ đúng ca rồi khôi phục.
- Nối dây thật trong WKWebView chưa ai bấm thử: phép thử tay của Ice ở mục Verification.

## Plan Change Log

## Review Triage Log

Lượt quick, 3 phát hiện: 2 low, 1 false; 2 sửa.
- false · reject · `ITEM_FLOOR` 21 → 23 không rõ căn cứ: cổng in số thật 27 mục và đòi ceil(0,85 × 27) = 23; `check:debt-owner` mã thoát 0 sau khi nâng.
- low · patch · `EXPERIENCE.md:336` còn nhắc `shiftEnterWhileTyping` đã đổi tên: ghi thêm "nay `firesInEditingHost`" tại chỗ.
- low · patch · R11 không bắt được câu báo cũ sót lại: ca nay gán hợp âm gây báo trước rồi mới gán F2/⌘X; gỡ lượt xoá câu báo thì R11 đỏ.

## Design Notes

Một cờ thay cho `shiftEnterWhileTyping` chứ không thêm cờ thứ hai: `⇧Enter` chỉ là một phần tử của tập. Hệ quả có chủ ý là bảy lệnh còn lại cũng nhận `⇧Enter` khi Ice gán. Vị từ tập hợp âm là hàm thuần dùng chung cho `handle` và màn Phím tắt, để hai chỗ không lệch nhau.

## Verification

**Commands:**
- `npx vitest run tests/frontend/keysFireInTranslationCell.test.ts tests/frontend/shortcutsCaptureNotInCell.test.ts tests/frontend/keysModZYieldsToNativeEditor.test.ts tests/frontend/editorTypingZone.test.ts tests/frontend/shortcutsSearchExchange.test.ts` -- expected: xanh, mã thoát 0, không dòng Errors.
- `npm run check:commands && npm run check:i18n && npm run check:lint && npx vue-tsc --noEmit -p tsconfig.json` -- expected: mã thoát 0.

**Đối chứng đỏ:** gỡ vế `isEditingHost` ⇒ R6 đỏ; gỡ F1–F12 khỏi `NAMED_CODES` ⇒ R9 đỏ; gỡ dòng đặt `shortcuts.not_in_cell` ⇒ R10 đỏ.

**Manual checks:**
- Ice, app thật (WKWebView): gán `F2` (giữ Fn nếu bàn phím cần) cho "Câu chưa xác nhận kế", gõ trong ô, bấm `F2`.
