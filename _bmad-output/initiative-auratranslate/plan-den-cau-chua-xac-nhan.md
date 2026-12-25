---
title: 'Di chuyển đến câu chưa xác nhận'
type: 'feature'
ticket: ''
created: '2026-11-29'
status: 'done'
baseline_revision: '5ecf0aed9950515fbf92d0141a1dbcb0b302036e'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context: ['{project-root}/src/AGENTS.md']
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Trong Lưới, `editor.next_untranslated` chỉ tới được câu **rỗng**. Câu đã có chữ mà chưa xác nhận không có lệnh nào đưa tới, nên người dịch phải rà bằng mắt trước khi đánh dấu Chương xong.

**Approach:** Thêm hai lệnh `editor.next_unconfirmed` và `editor.prev_unconfirmed`, đi qua đúng đường dời con trỏ và kênh báo sẵn có, gán phím được và bấm được bằng chuột. Kèm sửa gốc làm lệnh bỏ sót: webview không biết câu đã ký vừa bị Rust hạ về `draft`.

## Boundaries & Constraints

**Quyết định của Ice (2026-11-29):**
1. Đích là mọi câu `status ≠ confirmed` không bị cắt bỏ, **kể cả câu rỗng**.
2. Hai lệnh kế và trước, dừng ở biên Chương, không quay vòng.
3. Không phím mặc định; người dùng tự gán.
4. Sửa trạng thái cũ ở webview trong plan này: `SaveOutcome` trả id các câu trong lô đang `draft`.

**Always:**
- Chọn câu là vị từ thuần trong `segmentNavigation.ts` (nạp được bằng Node trần). Con trỏ chỉ dời qua `doiConTroToi`, mọi lệnh đi qua `dieuHuongVaBao` (AD-35, NFR18).
- Câu đã cắt bỏ và câu về hưu không là đích và không chặn đường.
- Không còn đích ⇒ con trỏ ở nguyên và thanh trạng thái nói rõ; dời được ⇒ không thêm câu báo nào.
- Hành vi `next_untranslated`, `next_segment`, `prev_segment` và ⌘Enter không đổi.

**Never:**
- Không quay vòng im lặng về đầu Chương, không nhảy sang Chương khác.
- Không sửa PRD hay EXPERIENCE.md: FR25 chưa nêu lệnh này, ghi một mục nợ có chủ.
- Không đổi lúc Rust hạ trạng thái (AD-31) và không chạm cột xuất xứ (AD-47).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Kế / trước | Con trỏ giữa Chương, có câu `draft` ở phía đó | Con trỏ tới câu `draft` gần nhất, có chữ hay rỗng | Không báo câu nào |
| Chưa có con trỏ, hoặc id không còn | `null` hoặc câu vừa gộp mất | Kế ⇒ đích đầu Chương; trước ⇒ đích cuối Chương | — |
| Hết đích | Phía đó mọi câu đã ký hoặc đã cắt bỏ | Con trỏ ở nguyên | "Không còn câu nào chưa xác nhận ở phía dưới/trên — con trỏ giữ nguyên." |
| Chưa nạp / đang xác nhận | `editorHasLoaded()` sai, hoặc có lượt xác nhận bay | Con trỏ ở nguyên | Câu `loading` / `confirm-in-flight` sẵn có |
| Câu đã ký đang gõ, chưa flush | có trong tập chờ | Là đích | — |
| Câu đã ký bị sửa, đã flush | `draft_ids` chứa id | `segments` thành `draft`; là đích, bộ đếm và vạch lề đổi ngay | — |
| Ký lại câu vừa sửa | xác nhận xong | Không còn là đích | — |
| Gõ rồi trả về nguyên bản đã ký | flush, đĩa vẫn `confirmed` | Vẫn `confirmed`, không là đích | — |
| Lượt ghi trượt rồi thử lại | hạ xong, ghi lỗi, lượt sau ghi được | Lượt sau vẫn báo id (đọc trạng thái, không đếm chuyển tiếp) | Tập chờ giữ nguyên |

</frozen-after-approval>

## Code Map

- `src/panels/segmentNavigation.ts` -- `NavigationSegment`, `nextUntranslatedId`, `navigationSegmentOf`; thêm vị từ và phép chọn ở đây.
- `src/panels/editorPanelState.ts` -- `goToNextUntranslated` (~1800), `danhSachDieuHuong`, `dieuHuongVaBao` (~1923), `NavNotice` (~2599), `flushEditorNow` (~910), `replaceEditorSegment` (~361).
- `src/StatusBar.vue` -- `NAV_NOTICE_KEYS` (~397), `Record` đóng nên thiếu khoá thì `vue-tsc` đỏ.
- `src/commands/index.ts` -- `CommandDeps` (~588), đăng ký `editor.next_untranslated` (~3692); `src/main.ts` ~860 nối dây.
- `src/panels/GridSentenceMenu.vue` -- mục `next_untranslated` (~157) là khuôn; `src/i18n/vi.json` ~554, ~1660, ~1671.
- `src-tauri/src/commands/segment/{targets,confirm}.rs` -- `SaveOutcome`, `save_segment_targets`, `flush_segment_targets` (hạ rồi ghi, hai giao dịch). Không đổi thứ tự.
- `src/config/segment.ts` -- `SaveOutcome`, `isSaveOutcome` (~308); mock `tests/frontend/support/segmentFixture.ts::recordSave`.
- Bẫy: `segments[].target_text` không cập nhật khi flush hay xác nhận, nên so `editedText` với nó KHÔNG cho biết câu đã ký còn nguyên hay không.

## Tasks & Acceptance

**Execution:**
- [x] `src-tauri/src/commands/segment/targets.rs` -- `SaveOutcome.draft_ids: Vec<i64>`: id trong lô có `status = 'draft'`, đọc trong chính giao dịch ghi; lô rỗng ⇒ rỗng -- nguồn sự thật ở Rust.
- [x] `src-tauri/tests/segment_contract.rs` -- các hàng ma trận "bị sửa", "trả về nguyên bản", "thử lại" qua `flush_segment_targets`.
- [x] `src/config/segment.ts`, `tests/frontend/support/segmentFixture.ts` và mock lưu khác -- thêm `draft_ids`, kiểm lúc chạy là mảng số.
- [x] `src/panels/editorPanelState.ts` -- sau flush, câu trong `draft_ids` đang `confirmed` ở ảnh chụp ⇒ `draft`, một lượt gán mảng mới, không gán khi không có câu nào. Thêm hai lệnh `…CoBao` và hai `NavNotice`.
- [x] `src/panels/segmentNavigation.ts` -- `NavigationSegment.hasPendingEdit`, `isUnconfirmed`, `nextUnconfirmedId`, `prevUnconfirmedId`, một thân vòng lặp chung.
- [x] `src/commands/index.ts`, `src/main.ts`, `src/StatusBar.vue`, `src/i18n/vi.json` -- hai lệnh, hai cổng `CommandDeps`, hai câu báo, nhãn.
- [x] `src/panels/GridSentenceMenu.vue` -- hai mục cạnh "Câu chưa dịch kế".
- [x] `tests/frontend/{segmentNavigation,editorNavNotice,gridSentenceMenu}.test.ts` -- ma trận ở tầng thuần, state và menu.
- [x] `_bmad-output/initiative-auratranslate/deferred-work.md` -- một mục: FR25 và bảng Phím chưa nêu hai lệnh. Chủ: John.

**Acceptance Criteria:**
- Given con trỏ trong Lưới, when chuột phải một câu và bấm "Câu chưa xác nhận kế" hoặc "trước", then con trỏ tới câu chưa xác nhận gần nhất tính từ câu đó và lưới cuộn tới nó.
- Given màn Phím tắt và bảng ⌘K, when tìm "chưa xác nhận", then cả hai lệnh hiện và gán phím được.
- Given câu đã ký vừa bị sửa và đã lưu, when không nạp lại Chương, then thanh trạng thái giảm một câu đã xác nhận.

## Implementation Notes

- Lỗi trạng thái cũ đã xác nhận trên WKWebView thật: gỡ lượt áp `draft_ids` thì ca e2e "Câu chưa xác nhận" đỏ ở "Caret không tới câu 1".
- `draft_ids` đọc trạng thái sau lượt ghi, không đếm chuyển tiếp: hạ và ghi là hai giao dịch, nên lượt thử lại thấy 0 chuyển tiếp trên một câu webview vẫn tưởng đã ký.
- Áp `draft_ids` đổi mảng `segments` nhưng không đổi `target_text`, nên watcher `restoreEditedText` của Lưới không viết lại ô nào và caret không nhảy.
- Nối dây trong `main.ts` không có vitest hay cổng nào canh; thêm ca vào `e2e/specs/grid-sentence-menu.e2e.mjs`, gỡ từng dòng nối thì ca đó đỏ.
- Cài trực tiếp trong phiên, không dùng subagent.

## Plan Change Log

## Review Triage Log

Lượt quick, 3 phát hiện: 1 low, 2 false.

- low · patch · `segmentNavigation.ts::isUnconfirmed` dẫn mã yêu cầu trong chú thích; bỏ phần đó.
- false · reject · Implementation Notes kể cách làm và hai log còn trống; cách sửa là sửa chính plan này, và log chỉ điền sau lượt review.
- false · reject · `applyDraftIds` đè lượt xác nhận về sau: `confirmCurrentSegmentUnguarded` chờ lô đang bay và tập chờ sạch rồi gọi `confirmSegment` ngay, không có `await` ở giữa; lô gửi sau đó được Rust xử lý sau lượt xác nhận (`confirm_segment` là lệnh đồng bộ trên luồng chính), nên `draft_ids` chứa câu đó đúng là trạng thái trên đĩa.

## Verification

**Commands:**
- `npx vitest run tests/frontend/segmentNavigation.test.ts tests/frontend/editorNavNotice.test.ts tests/frontend/gridSentenceMenu.test.ts tests/frontend/gridTypingCost.test.ts` và tệp test nào mock lưu -- expected: xanh, mã thoát 0.
- `npm run build`, rồi `cargo test --manifest-path src-tauri/Cargo.toml --locked --test segment_contract` -- expected: xanh.
- `npm run check:commands && npm run check:i18n && npm run check:lint && npm run check:debt-owner` -- expected: mã thoát 0.

**Đối chứng đỏ:** gỡ lượt áp `draft_ids` khỏi `flushEditorNow` ⇒ ca "đã flush" đỏ; gỡ vế `isOmitted` ⇒ ca cắt bỏ đỏ.

**Manual checks:**
- Ice, app thật: gán phím, ký một câu, sửa lại nó, rồi dùng cả hai lệnh.
