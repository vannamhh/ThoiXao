---
title: 'Nhập .docx giữ ký tự đặc biệt và năm lỗi im lặng khác được sửa'
type: bugfix
ticket: '6'
created: '2026-12-09'
status: done
baseline_revision: '67c282eb469f9bf5e49e5c3518381bc5ecfcd660'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/initiative-auratranslate/architecture-auratranslate/architecture-auratranslate.md
  - src/AGENTS.md
  - src-tauri/AGENTS.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-01 … REQ-14 (story 6, backlog)

**Problem:** Sáu đường cho người dùng thấy sai mà không báo lỗi: `.docx` mất `" & < >`, vị trí Chương nhận câu về hưu, "Chưa có bộ prompt nào" khi danh sách chưa nạp/nạp lỗi, câu bỏ qua đọc là "chưa dịch", ngăn kéo Tra cứu hiện lại và cướp tiêu điểm sau khi đổi chế độ, `settingsState.ts` bị git coi là nhị phân.

**Approach:** Sửa tại nguồn từng lỗi, mỗi lỗi có ca test đỏ trước khi sửa; không đổi hành vi ngoài sáu đường.

## Boundaries & Constraints

**Always:** AD-47 (REQ-02: nhập lại không ghi `target_text` khi chữ không đổi) · AD-34 (REQ-09/10/11: tên truy cập và tiêu điểm). Lỗi `.docx` không giải được (thực thể lạ) báo `MalformedXml`, không bỏ qua im lặng. REQ-07/08 dùng lại `prompt.library.loading` và `tError(...)` như `PromptLibraryOverlay.vue`; không chữ mới. REQ-09 thêm đúng một khoá `panel.grid.state_omitted` = "đã bỏ qua".

**Decision (Ice, 2026-12-09):** câu bỏ qua mang nhãn "đã bỏ qua" thay mọi trạng thái khác, kể cả "đang sửa" (có con trỏ) và "đã xác nhận"; `state_with_unlinked` vẫn bọc nhãn đó.

**Never:** đổi đường `.docx` cho chữ không có ký tự thoát, số Chương, ranh giới câu · đổi `PromptLibraryOverlay.vue` hay ngữ nghĩa `promptSetLoading`/`promptSetLoadError` dùng chung · thêm giá trị thứ sáu vào `SegmentRuleValue` (ảnh hưởng vạch trạng thái thị giác) · đổi Esc của ngăn kéo, hay việc `mode.*` đóng Attribution · `mode.*` tới chính chế độ đang hiện giữ hành vi hôm nay · hai lỗi ngoài story (thanh tiêu đề khi Attribution mở; `Enter` ở màn song ngữ) · ba ca e2e màn nhập (story 7 backlog).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-01 | Thực thể định nghĩa sẵn | `w:t` = `&quot;Á&amp;B&lt;C&gt;&quot;` | `"Á&B<C>"` | — |
| REQ-01 | Tham chiếu số, `&apos;` | `&#39;x&#x41;&apos;` | `'xA'` | — |
| REQ-01 | Thực thể lạ | `&foo;` | — | `DocxError::MalformedXml` |
| REQ-02 | Nhập lại bản rà soát chưa sửa | câu `"x" & y`, xuất `DocxTwoColumn` rồi nhập lại | 0 câu sửa; `target_text` không đổi | — |
| REQ-03 | Nhập Tác phẩm `.docx` | đoạn có `" & < >` | chữ Chương khớp từng byte | — |
| REQ-04, REQ-05 | Câu về hưu của đúng Chương | `save_chapter_position(ch, retired_id)` | lỗi trùng lỗi id ngoài Chương; `chapter_position` giữ giá trị cũ | trả lỗi |
| REQ-06 | Nạp xong 0 bộ | panel + màn Prompt | "Chưa có bộ prompt nào" | — |
| REQ-07 | Chưa nạp xong (kể cả chưa từng nạp) | panel + màn Prompt | "Đang tải…", không câu rỗng | — |
| REQ-08 | Nạp danh sách dịch lỗi | panel + màn Prompt | `tError(err)` `role="alert"`, không câu rỗng | — |
| REQ-09 | Câu bỏ qua rỗng / có chữ / đã xác nhận / có con trỏ | ô bản dịch | tên truy cập nói "đã bỏ qua" | — |
| REQ-10 | Chưa dịch, chưa xác nhận, đã xác nhận, TM | câu không bỏ qua | tên truy cập như hôm nay | — |
| REQ-11, REQ-12 | Ngăn kéo → Attribution → `mode.<khác>` | | ngăn kéo đóng, không hiện lại; tiêu điểm trong chế độ mới | — |
| REQ-13, REQ-14 | `settingsState.ts` | | 0 byte `\x00`; khoá nhóm vẫn ghép bằng U+0000 | — |

</frozen-after-approval>

## Code Map

- `src-tauri/src/core/docx/mod.rs:746` `read_element_text` -- chỉ xử lý `Text`/`CData`, `GeneralRef` rơi ở `_ => {}`. Khuôn đúng: `core/tm/tmx.rs:438-457` (`xml_content(XmlVersion::Implicit1_0)` + `resolve_char_ref` → `predefined_entity`). quick-xml `=0.41.0`. `custom_flag_is_set` (:328) chỉ so `"1"`, không đổi.
- Người gọi duy nhất `parse_paragraph:710` → thân, ô bảng, chú thích. Bản rà soát: `commands/export.rs:672` `reviewer_import_preview` → `core/export/reviewer_copy.rs:112` → `alignment.rs:760` `review_diff`. Nhập Tác phẩm: `core/segment/import.rs:1328` `docx_source_from_bytes`.
- `src-tauri/src/commands/segment/reading.rs:583` -- `SELECT COUNT(*) FROM segment WHERE id=?1 AND chapter_id=?2` thiếu `AND retired_at IS NULL` (khuôn `reading.rs:92`); từ chối đi `PositionReject::SegmentMismatch` → `segment.not_found`.
- Test Rust: `tests/docx_contract.rs` (+`fixtures_docx.rs` `pack_zip_entries` cho XML viết tay), `tests/reviewer_import_contract.rs` (xuất thật `export_docx_two_column` rồi `reviewer_import_preview`), `tests/docx_shape_contract.rs` hoặc `segment_contract.rs` cho nhập Tác phẩm, `tests/segment_contract.rs:7885-8009` cho vị trí.
- `src/promptSetState.ts:72-73,172,244` -- `loading` khởi `false` và dùng chung với danh sách proofread ⇒ "chưa nạp" trông như "nạp xong rỗng". `loadPromptSets` gọi ở `AiTranslationPanel.vue:114`; `AiPromptInspectorOverlay.vue` chỉ đọc state.
- `src/panels/AiTranslationPanel.vue:468` và `src/AiPromptInspectorOverlay.vue:291` -- điều kiện `promptSets.length === 0`. Mẫu hiển thị: `PromptLibraryOverlay.vue:806-810`. Mẫu vị từ: `quickAddLookupHasLoaded` (`glossaryQuickAddState.ts:73`).
- `src/panels/GridBlock.vue:61-101` `STATE_LABEL_KEYS`, `cellLabelOf` (aria-label :354); cờ `is_omitted` đã có ở GridBlock (lớp `omitted` :148/:180/:342). `resolveSegmentRule` (`editorSegments.ts:162`) không đổi.
- `src/commands/index.ts:1476-1495` `mode.*` -- `closeAttribution` rồi `setMode`. `src/layout/LookupDrawer.vue:58-80,120-121` (`v-if` + `v-show="!attributionIsOpen"`, focus-return về `[data-lookup-drawer-open]` ở `StatusBar.vue`); `src/AttributionOverlay.vue:56-97` focus-return về nút mở TRONG ngăn kéo. `closeLookupDrawer` ở `layout/lookupDrawerState.ts:120`; nối deps ở `src/main.ts:588,600,971`.
- `src/settingsState.ts:139` -- ba byte NUL thật trong template literal của `groupDomainLogEntries`.
- Spec vitest: `tests/frontend/aiTranslationPanel*.test.ts`, `aiPromptInspectorScreen.test.ts`, `promptSetState.test.ts`, `gridPanelCellLabel.test.ts`, `attributionOverlayActions.test.ts:660-701`, `settingsState.test.ts:53-59`.

## Tasks & Acceptance

**Execution:**
- [x] `src-tauri/tests/docx_contract.rs` -- ca REQ-01 (ba hàng ma trận) bằng XML viết tay; đỏ trước -- chứng cứ lỗi.
- [x] `src-tauri/src/core/docx/mod.rs` -- `read_element_text` xử lý `GeneralRef` theo khuôn `tmx.rs`; `Text` dùng `xml_content` -- REQ-01.
- [x] `src-tauri/tests/reviewer_import_contract.rs` (REQ-02), `src-tauri/tests/docx_shape_contract.rs` (REQ-03, qua đường nhập Tác phẩm `import_file`) -- hai ca đầu-cuối.
- [x] `src-tauri/src/commands/segment/reading.rs` + `tests/segment_contract.rs` -- lọc `retired_at IS NULL`; ca REQ-04/05 -- đỏ trước.
- [x] `src/promptSetState.ts` -- thêm `promptSetsHaveLoaded` và lỗi riêng của danh sách dịch (không đụng `loading`/`loadError` chung) -- REQ-06..08.
- [x] `src/panels/AiTranslationPanel.vue`, `src/AiPromptInspectorOverlay.vue` -- nhánh lỗi → đang nạp → rỗng → hiện có; `promptSetUnpicked` không đổi -- REQ-06..08.
- [x] `src/i18n/vi.json` (tệp ngôn ngữ duy nhất) `panel.grid.state_omitted`; `src/panels/GridBlock.vue` `cellLabelOf` -- REQ-09/10.
- [x] `src/commands/index.ts`, `src/layout/lookupDrawerState.ts`, `LookupDrawer.vue`, `AttributionOverlay.vue`, `src/main.ts` -- `mode.*` sang chế độ khác đóng cả ngăn kéo, bỏ focus-return của cả hai lớp phủ -- REQ-11/12.
- [x] `src/settingsState.ts` -- `\0` thật → `\u0000` -- REQ-13/14.
- [x] Vitest cho REQ-06..14 trong các spec ở Code Map; đối chứng đỏ bằng gỡ thật từng seam.
- [x] `deferred-work.md` -- đóng sáu mục bằng `→ ✅ ĐÃ ĐÓNG <ngày> (Story 6)`.

**Acceptance Criteria:**
- REQ-01: WHEN nhánh `GeneralRef` bị gỡ thật, ca REQ-01 shall đỏ vì thiếu ký tự.
- REQ-05: IF REQ-04 từ chối, THEN `chapter_position` shall giữ `segment_id` và `updated_at` trước lượt gọi.
- REQ-11: WHEN tiêu điểm đã ổn định sau `mode.*`, `document.activeElement` shall nằm trong gốc chế độ mới, không ở `StatusBar` hay `body`.
- REQ-13: `git diff --stat` shall hiện `settingsState.ts` dạng chữ, không `Bin`.

## Implementation Notes

- `read_element_text` copies the `tmx.rs` pattern (own `predefined_entity`, no shared helper); an unknown entity is `MalformedXml`.
- REQ-03 is tested in `docx_contract.rs` (it already has `create_work_from_file` and the segment readers), not `docx_shape_contract.rs`; `pack_zip_entries` became `pub` for hand-written XML.
- REQ-02 is asserted on the confirmed `review_row` text plus an unchanged segment dump, since the re-import writes no `target_text`.
- `promptSetsHaveLoaded` flips on the first successful translate-list reload and `resetPromptSets` clears it; the translate-list error is a separate ref so proofread loads cannot overwrite it.
- Panel head and inspector bar share the order error, loading, empty, present; `promptSetUnpicked` is untouched.
- REQ-09: `cellLabelOf` takes `is_omitted` and swaps the label before `state_with_unlinked` wraps it; rules and the visual strip are unchanged.
- REQ-11/12: `mode.*` calls the injected `dismissOverlaysForModeSwitch` (`src/modes/modeSwitchOverlays.ts`, wired in `main.ts`); a different mode closes Attribution and the drawer through one-shot "no focus return" flags, the same mode keeps `closeAttribution()`.
- The flags are set only when the layer is actually open, otherwise a stale flag would swallow a later Esc focus-return.
- Tests drive the real `mode.*` dispatch with real `setMode`; counter-checks removed the drawer-close call, the `omitted ?` branch and the NUL separator (replaced by a space) and each went red.
- Review: `Text` stays on `decode()` (quick-xml 0.41 delivers entities only as `GeneralRef`, and `xml_content` would normalise `\r\n` in escape-free text); `openAiPromptInspector` loads the list when it has never loaded, else the screen opened from the palette with no AI panel stayed on "Đang tải…".

## Plan Change Log

## Review Triage Log

Lượt 1 (lens quick, 15 phát hiện): high 0 · medium 2 · low 8 · false 3 · loại vì chỉ nói về plan 2.

| # | Phát hiện | Verdict | Route | Bằng chứng / hành động |
|---|---|---|---|---|
| 1 | AC REQ-13: `git diff --stat` vẫn `Bin` | false | reject | Blob gốc có NUL nên diff của chính commit này là `Bin`; tệp mới 0 NUL, diff từ commit sau là chữ. Lời AC, không lỗi mã. |
| 2 | REQ-11 không assert tiêu điểm vào chế độ mới | low | patch | Cả ba chế độ gọi `enterFocus` trong `onActivated` nên app đúng; ca chỉ có assert phủ định. Thêm gốc chế độ giả focus sau nextTick + assert dương; nợ dùng thật `Chủ: Ice`. |
| 3 | Cờ một lần chỉ bật khi lớp mở: không ca; ca "Escape" không gửi Esc | low | patch | Thêm ca đổi chế độ khi ngăn kéo đóng rồi mở/Esc vẫn trả tiêu điểm; ca Esc gửi `keydown.esc` thật. |
| 4 | REQ-02: assert dump không canh gì; "0 câu sửa" không qua `review_diff` | low | reject | Assert `review_row.target_text` đã đỏ khi gỡ seam; "câu sửa" là hiệu `review_row` vs `segment`, bằng nhau ⇒ 0. Dump canh AD-47. |
| 5 | REQ-01/03 so `trim()` | false | reject | Bốn ký tự thoát không phải khoảng trắng; mất ở đầu/cuối vẫn đỏ. |
| 6 | REQ-04/05 chỉ so mã lỗi | false | reject | Câu về hưu và id ngoài Chương đi cùng nhánh `PositionReject::SegmentMismatch`, cùng hàm dựng lỗi. |
| 7 | `xml_content` chuẩn hoá `\r\n` trong chữ không thoát | low | patch | Ở quick-xml 0.41 thực thể đến bằng `GeneralRef`, `Text` không còn `&`; quay về `decode()` giữ đường không thoát nguyên byte (Never). Dòng Task "Text dùng xml_content" là chỉ định thừa của plan. |
| 8 | Màn Prompt "Đang tải…" mãi khi panel AI chưa từng mount | medium | patch | `openAiPromptInspector` không nạp; `ai.prompt_inspector.open` gọi được từ bảng lệnh. Mở màn nạp khi `!promptSetsHaveLoaded`. |
| 9 | Ca con trỏ REQ-09 không có đối chứng dương | low | patch | Thêm assert câu không bỏ qua dưới con trỏ đọc `state_editing`. |
| 10 | REQ-10 thiếu TM | false | reject | `gridPanelTmFilled.test.ts:64` assert `state_tm` trên đường không đổi; chạy nó trong Verification. |
| 11 | Tên ca `commandsRegistry` nói nhánh lùi mà không thử | low | patch | Thêm lượt dispatch không có `dismissOverlaysForModeSwitch` ⇒ `closeAttribution`. |
| 12 | Ca REQ-14 đọc byte mã nguồn | low | patch | `tests/AGENTS.md`: bốn đường không chồng; bỏ phần đọc nguồn, REQ-13 đo bằng lệnh. |
| 13 | Verification bỏ sót hai spec | — | reject | Chỉ nói về plan; cả hai đã chạy xanh ở bước 3. |
| 14 | Kiểm tay `Chủ: Ice` chưa ghi nợ; mục `.docx` đóng sớm | medium | patch | Đổi đóng của mục `.docx` và mục ngăn kéo thành `→ 🟡` còn lượt dùng thật, `Chủ: Ice`. |
| 15 | REQ-08 không kiểm chữ lỗi | low | patch | Assert chữ = `tError(err)` ở cả hai nơi. |

## Design Notes

- `.docx`: chép khuôn `tmx.rs`, không gom thành helper chung — hai chỗ, khác kiểu lỗi (`DocxError` vs lỗi TMX); gom khi có chỗ thứ ba.
- Prompt sets: thứ tự `lỗi danh sách dịch → !promptSetsHaveLoaded → length === 0 → hiện có`. `promptSetsHaveLoaded` lật `true` ở lượt `reloadPromptSets` thành công đầu tiên và không lật lại; lượt nạp lại khi đổi Tác phẩm hiện danh sách cũ, không hiện "đang tải". Lỗi danh sách dịch tách khỏi `loadError` chung vì lượt nạp proofread cũng ghi vào đó.
- Câu bỏ qua: chỉ đổi nhãn trong `cellLabelOf`, không đổi rule (vạch thị giác). `state_with_unlinked` vẫn bọc nhãn mới.
- Ngăn kéo: `mode.*` khi `next !== currentMode` gọi một đường đóng "không trả tiêu điểm" cho Attribution và ngăn kéo (cờ dùng một lần trong state module, watcher của component đọc rồi xoá); `enterFocus` trong `onActivated` của chế độ mới giữ tiêu điểm. Đóng bằng Esc/nút giữ focus-return như cũ.
- `\u0000` trong template literal là đúng U+0000 theo đặc tả JS. REQ-14 khoá bằng ca nhóm hai mục chỉ trùng khi dấu ngăn là khoảng trắng (`'a',' b'` vs `'a ','b'`) cùng một ca so khoá ghép với `'\u0000'` nối tay.

## Verification

**Commands:**
- `cd src-tauri && cargo test --test docx_contract --test reviewer_import_contract --test docx_shape_contract --test segment_contract` -- xanh; ca mới đỏ ở baseline (`npm run build` trước nếu thiếu `dist/`).
- `npx vitest run tests/frontend/promptSetState.test.ts tests/frontend/aiPromptInspectorScreen.test.ts tests/frontend/gridPanelCellLabel.test.ts tests/frontend/attributionOverlayActions.test.ts tests/frontend/settingsState.test.ts tests/frontend/aiTranslationPanelConventionMarks.test.ts tests/frontend/aiPromptInspector.test.ts tests/frontend/commandsRegistry.test.ts tests/frontend/gridPanelTmFilled.test.ts` -- xanh, mã thoát 0.
- `python3 -c "print(open('src/settingsState.ts','rb').read().count(b'\x00'))"` -- `0`.
- `npm run check:i18n` -- xanh với khoá mới.

**Manual checks (if no CLI):**
- Debt `Chủ: Ice`: nhập lại bản rà soát `.docx` hai cột có `"Đi đi" & về` chưa sửa → 0 câu sửa, Chương giữ dấu (dòng Verify của story).
