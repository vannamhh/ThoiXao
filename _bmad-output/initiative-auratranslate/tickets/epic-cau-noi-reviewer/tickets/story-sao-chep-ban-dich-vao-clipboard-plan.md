---
title: 'Sao chép bản dịch vào clipboard'
type: 'feature'
ticket: '19'
created: '2026-12-08'
status: done
baseline_revision: 'afe8f7edb656f1dfcfd30e535c3a2d07ff95c477'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/initiative-auratranslate/tickets/epic-cau-noi-reviewer/tickets/story-sao-chep-ban-dich-vao-clipboard.md'
  - '{project-root}/_bmad-output/initiative-auratranslate/ux-auratranslate/EXPERIENCE.md'
  - '{project-root}/_bmad-output/initiative-auratranslate/prd-auratranslate/prd-auratranslate.md'
  - '{project-root}/_bmad-output/initiative-auratranslate/architecture-auratranslate/architecture-auratranslate.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** FR163

**Problem:** Muốn đăng bản dịch lên Google Docs hay website, người dịch phải xuất `.docx`, mở tệp rồi bôi đen.

**Approach:** Một lệnh Rust dựng chữ thuần từ đường xuất `.txt` có sẵn (`load_chapter_text`) và trả chữ cùng số đếm; webview ghi clipboard bằng `ClipboardItem` nhận Promise, tạo ngay trong cú bấm. Ba lối vào: Chế độ đọc, thanh trạng thái Workspace (cùng một lệnh cho Chương đang mở) và chân dính màn Xuất.

## Boundaries & Constraints

**Always:**
- Mọi điều khoản EARS của story (§Requirements, 33 mục FR163) là tiêu chí nghiệm thu; plan không chép lại.
- AD-35: lối Workspace flush Editor trước khi Rust đọc. AD-46: đoạn theo bản dịch. AD-21: Rust trả số và chữ của bản dịch, mọi chữ thông báo là khoá `vi.json`.
- Thông báo lỗi *clipboard từ chối* dùng màu `error`, cả ở thanh trạng thái, theo EXPERIENCE.md §Sao chép bản dịch (Ice ký 2026-12-08), dù các thông báo khác của thanh không tô màu lỗi.
- Ca *không có gì để chép* dựa vào cờ webview đặt từ câu trả lời của Rust, không suy từ lỗi của `clipboard.write`.
- Decision (Ice 2026-12-08): ở Workspace, `flushEditorBeforeDiscreteWrite` không trả `clean` thì không chép: clipboard giữ nguyên, không gọi Rust, thanh trạng thái báo *Không chép được — câu đang gõ chưa lưu được.* (màu `error`), không có *Đã chép*.

**Never:**
- Không đổi byte của bản xuất `.txt`/`.md`/`.docx`, chữ ký và khoá tham số của `export_text`/`export_preview`, bản xem trước, công tắc ghi nguồn, nút *Xuất Chương…*.
- Không thêm dependency, không plugin clipboard, không thêm permission vào `capabilities/main.json`.
- Không làm mờ tuỳ chọn Nội dung của màn Xuất vì nút Sao chép.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| FR163 | Đoạn | 3 đoạn dịch, 1 câu bị cắt, 1 câu chưa dịch | 3 dòng, giống thân bài `.txt` | — |
| FR163 | Ảnh | 1 ảnh có URL, 1 không | `[Ảnh: alt] URL` + chú thích; ảnh kia chỉ chú thích; đuôi *1 ảnh không có link* | — |
| FR163 | Một bấm | màn Xuất từng bật ghi nguồn, đánh số, phụ lục | không tiêu đề, ghi nguồn, số câu, phụ lục; ngoặc cong | — |
| FR163 | Màn Xuất nhiều Chương | 3 Chương, ghi nguồn bật, `.docx` | 3 dòng tiêu đề, ghi nguồn từng Chương, chữ thuần; màn vẫn mở | — |
| FR163 | Màn Xuất một Chương | 1 Chương, ghi nguồn bật, ô ngoặc cong tắt | như một bấm + khối ghi nguồn, giữ `"` | — |
| FR163 | Chữ đang gõ | gõ trong Workspace, bấm Sao chép trước 2 s | câu vừa gõ có trong bản chép | — |
| FR163 | Flush trượt | `flushEditorBeforeDiscreteWrite` ≠ `clean` | clipboard giữ nguyên; *Không chép được — câu đang gõ chưa lưu được.*; không gọi Rust | không *Đã chép* |
| FR163 | Rỗng | không câu nào đã dịch | clipboard giữ nguyên; câu lý do; không *Đã chép* | Promise bị từ chối |
| FR163 | Từ chối | `clipboard.write` reject | *Không chép được — clipboard từ chối.* màu `error` | không *Đã chép* |
| FR163 | Lỗi IPC | lệnh Rust lỗi | `tError()` ở chỗ thông báo; clipboard giữ nguyên | không *Đã chép* |

</frozen-after-approval>

## Code Map

Rust (`src-tauri/`):
- `src/core/export/text_export.rs` -- `load_chapter_text` (:122) nạp một lần cho mọi Chương; `emit_items` (:66) ghép đoạn; `plain_block` (:305), `destination_of` (:282, ảnh không URL rơi về `file_name` — bản chép không được thế); `heading_text` (:321); `render_text` (:344, ghi nguồn trước tiêu đề :366, Chương rỗng bị bỏ :360). Không đổi hành vi; mở `pub(super)` cho helper cần dùng.
- `src/core/export/options.rs` -- `ExportOptions` (:15); bản chép chỉ dùng `curly_quotes`. `quotes.rs:7` `curl_double_quotes` chỉ áp cho đoạn, như bản xuất.
- `src/core/export/attribution.rs:39,53` -- `lines_for`/`attribution_lines`; `commands/export.rs:78` `attribution_of`.
- `src/core/export/scope.rs` -- `ExportScope` (:11), `resolve_chapter_ids` (:46), `count_scope` (:75, `UNTRANSLATED_SQL` ở `block_paragraphs.rs:17`, `IN_TRANSLATION_SQL` ở `core/segment/omit.rs`).
- `src/commands/export.rs` -- khuôn hàm thuần + vỏ `mod wire` (:1017); `export_text` (:343, wire :1156, async) là mẫu cho lệnh mới.
- `src/lib.rs:1268-1283` -- đăng ký trong `generate_handler!`.
- `tests/config_invariants.rs` -- hàng census `src/commands/export.rs` (:2546) và `blocking_wire_cases()` (hàng export :1803-1838) phải tăng theo lệnh mới. `tests/ipc_argument_contract.rs` đòi `invoke` TS cùng lượt.
- `tests/export_text_contract.rs` -- fixture `fixture`/`seg`/`flagged`/`role`/`asset` (:64…) dùng lại cho test mới.

Webview (`src/`):
- `config/export.ts` -- hằng lệnh (:72-77), `failureOf` (:103), khuôn `invoke` + type guard (:228).
- `exportState.ts` -- `currentExportScope()` (:179), `attribution`, `curlyQuotes` (:42-71). `ExportOverlay.vue` chân dính `.ex-footer` (:526-615): Huỷ :607, Xuất :610, ô trạng thái chạy :562-605.
- `modes/ReadingMode.vue:734-747` -- nút *Xuất Chương…*, `focusOnPointerDown` (:274); `readingCurrentChapter` (`modes/readingState.ts:78`, có `chapter_ord`).
- `StatusBar.vue` -- ‹ › (:546-568, `holdFocus` :209, `chapterNavVisible` :213); chuỗi `status-live` (:577-619); khuôn thông báo tự tắt `conventionState.ts:53,84-95`; nhãn Chương (:144-148).
- `panels/editorPanelState.ts` -- `editorChapterId` (:203), `flushEditorBeforeDiscreteWrite` (:1038).
- `commands/index.ts` -- `installCommands`, mẫu `reading.export_chapter` (:3050), cổng `CommandDeps` (:981-1010); `readingExportCommandDeps.ts` + `main.ts:1039` là mẫu tệp deps. `palette: true` để vào `Mod+K`; `keys: undefined`.
- `scripts/check-commands.mjs` -- bảng Kiểm K cho `@mousedown` (Reading :2648, StatusBar :2519/:2666).
- Test mẫu: `tests/frontend/aiPromptInspectorScreen.test.ts:834` (giả clipboard), `readingExportChapter.test.ts`, `statusBarWorkspace.test.ts`, `exportScope.test.ts`, `palette.test.ts`; e2e gần nhất `e2e/specs/story-5-11-reading-mode.e2e.mjs`.

## Tasks & Acceptance

**Execution:**
- [x] `src-tauri/src/core/export/copy_text.rs` (mới) -- `render_copy(loaded, curl, headings) -> String` dùng lại `emit_items`; ảnh có URL như `.txt` theo link, ảnh không URL chỉ chú thích; ghi nguồn đứng như `render_text`; kèm số đếm -- bộ dựng thuần, tách khỏi `render_text` để byte `.txt` không đổi.
- [x] `src-tauri/src/commands/export.rs`, `lib.rs`, `tests/config_invariants.rs` -- lệnh `export_copy_text(scope, curly_quotes, attribution)` async theo khuôn `export_text`; trả `{ text, chapters, translated, unconfirmed, untranslated, images_without_link }`; `headings` = phạm vi có ≥ 2 Chương; chỉ đọc kho.
- [x] `src-tauri/tests/export_copy_text_contract.rs` (mới) -- các hàng Rust của I/O Matrix, thân bài khớp `render_text` Plain/Link cùng Chương, `target_text` không đổi sau lệnh.
- [x] `src/config/export.ts`, `src/copyTranslationState.ts` (mới) -- wrapper `invoke`; hàm chép gọi `navigator.clipboard.write` đồng bộ trong lượt dispatch với Promise chờ Rust; phân loại kết quả; dựng chữ thông báo từ khoá `vi.json`.
- [x] `src/copyChapterCommandDeps.ts` (mới), `commands/index.ts`, `main.ts`, `vi.json` -- một lệnh cho Chương đang mở (Chế độ đọc: `readingCurrentChapter`; Workspace: flush rồi `editorChapterId`), `palette: true`, không phím; lệnh riêng cho nút màn Xuất.
- [x] `src/modes/ReadingMode.vue`, `src/StatusBar.vue`, `src/ExportOverlay.vue`, `scripts/check-commands.mjs` -- ba nút theo §Sao chép bản dịch; thông báo tự tắt ở thanh trạng thái, ở ô trạng thái của chân dính; hàng Kiểm K cho `@mousedown` mới.
- [x] `tests/frontend/copyTranslation.test.ts` (mới) + ca trong test màn Xuất -- các hàng webview của I/O Matrix (một bấm, chưa xác nhận, chữ đang gõ, rỗng, từ chối, lỗi IPC, màn ở lại, `title` của nút).
- [x] `e2e/specs/story-8-19-copy-translation.e2e.mjs` (mới) -- đường chuột: bấm nút ở Chế độ đọc và thanh trạng thái Workspace, lệnh chạy, tiêu điểm không mất.

**Acceptance Criteria:**
- FR163: WHEN bất kỳ ca nào trừ *Đã chép*, the system shall để clipboard nguyên nội dung trước lượt bấm.
- FR163: WHEN lệnh chạy từ phím gán hoặc `Mod+K`, the system shall chép như khi bấm nút.

## Implementation Notes

- `translated` = `segment_count − untranslated_count` của `count_scope`, gồm cả câu vai alt/caption; `unconfirmed` chỉ đếm trong câu đã dịch; `chapters` đếm cả Chương rỗng. Bản chép không có `\n` cuối, khác `.txt`.
- `text` có thể khác rỗng khi `translated = 0` (dòng ảnh có link), nên webview quyết ca rỗng theo `translated`, không theo `text`.
- Hai lệnh webview: `export.copy_chapter` (`palette: true`, không phím) cho Chế độ đọc và Workspace, `export.copy_scope` cho nút màn Xuất (Kiểm A bắt `@click` chỉ là `dispatch`).
- Không thêm hàng Kiểm K: hai nút dùng lại `ReadingMode.vue::focusOnPointerDown` và `StatusBar.vue::holdFocus` đã có trong bảng.
- Lỗi IPC cũng tô màu `error` như *clipboard từ chối*; thêm khoá `copy.outside_app` cho lượt chạy ngoài Tauri (`failureOf` trả `null`).
- Thêm tệp `src/` làm `FRONTEND_FLOOR` (`naming_boundary.rs`) trôi dưới 80% số thật; nâng 207 → 221 theo Decision 2026-10-07 của Epic 8. `exportDocx.test.ts` đổi số nút chân dính 2 → 3.
- Đối chứng đỏ (gỡ seam thật, chạy lại target): flush đưa ra trước `write` ⇒ ca Workspace đỏ; bỏ cờ rỗng ⇒ 3 ca vitest đỏ; bỏ đổi ngoặc cong ⇒ ca curly Rust đỏ; ảnh không link ghi lại tên tệp ⇒ ca ảnh Rust đỏ.
- e2e nhận cả *Đã chép* lẫn *Không chép được* vì cú bấm WebDriver có thể bị WebKit từ chối clipboard; nội dung dán thật vẫn là nợ `Chủ: Epic 8`, WebView2 là nợ `Chủ: B7`.

## Plan Change Log

## Review Triage Log

Lượt 1 (quick + soát của người điều phối): high 0 · medium 2 · low 4 · false 5 · maybe-false 2.
- false — nhánh `outside_app` không tới được: `failureOf` (`config/export.ts:104`) trả `null` khi `invoke` ném ngoài Tauri, nên nhánh catch cho `{copy: null, error: null}`.
- maybe-false · reject — `translated > 0` mà chữ rỗng (chỉ có câu alt/caption mồ côi): chưa thấy đường tạo câu vai ảnh không có hàng asset; nếu có thì chỉ `low`. Cần: một fixture có segment `role` không asset.
- medium · patch — `ExportOverlay.vue`: thông báo chép đứng đầu chuỗi trạng thái 5 s nên bấm Xuất ngay sau khi chép thì *Đang xuất*, *Đã lưu* và lỗi thư mục bị che; xoá thông báo chép khi lượt xuất bắt đầu.
- maybe-false · reject — Workspace `ord` rỗng khi `libraryChapters` thiếu hàng: Editor mở Chương từ chính danh sách đó; nếu xảy ra chỉ đổi câu sang dạng phạm vi (`low`).
- low · reject — lệnh `export.copy_chapter` từ `Mod+K` ở Library hay khi chưa có Chương thì không làm gì, không báo: không có Chương đang mở để chép, sửa cần nhánh và khoá i18n mới.
- false — e2e nhận cả *Đã chép* lẫn *Không chép được*: hàng *Đường chuột* đòi lệnh chạy và giữ tiêu điểm; thông báo chỉ hiện sau khi lệnh chạy, nên dispatch gãy thì spec đỏ. Nội dung clipboard do vitest và nợ dán thật canh.
- medium · patch — chưa có đối chứng đỏ (AGENTS.md) cho ca "ghi clipboard trước khi flush xong" và cho test Rust mới; người điều phối làm sau bản vá.
- low · patch — `export_copy_text_contract.rs`: hàng *Màn Xuất một Chương* (một Chương + ghi nguồn) chưa có ca; thêm khẳng định.
- false — hàng *Một bấm* thiếu khẳng định không số câu/phụ lục: lệnh không nhận tuỳ chọn FR152 (`ExportOptions::default()`), vitest khẳng định tham số `invoke` chỉ có `curlyQuotes`/`attribution`.
- false — thiếu hàng Kiểm K: hai nút dùng lại `ReadingMode.vue::focusOnPointerDown` và `StatusBar.vue::holdFocus` đã có trong bảng (`check-commands.mjs:2648`, :2666); `check:commands` xanh.
- false — nâng `FRONTEND_FLOOR`: Epic 8 Decision 2026-10-07 bắt story thêm tệp nâng sàn 80% cùng lượt.
- low · patch — đầu `copyTranslation.test.ts` và spec e2e có khối chú thích mục đích/ID FR (AGENTS.md §Code comments); bỏ, giữ tối đa hai dòng về giới hạn clipboard của WebDriver.
- low · patch (người điều phối) — màn Xuất, phạm vi một Chương: thông báo ra *Đã chép 1 Chương* thay vì *Đã chép Chương {n}* (EXPERIENCE.md §Sao chép bản dịch); câu rỗng của màn Xuất phải luôn là câu *Phạm vi…* bất kể số Chương.

## Design Notes

- Đo 2026-12-08, Playwright WebKit (không phải WKWebView): Promise của `ClipboardItem` bị từ chối thì clipboard giữ nội dung cũ, nhưng lỗi là `NotAllowedError` giống hệt clipboard từ chối thật; Promise trả chuỗi thì ghi được. Nên webview đặt cờ `empty` trước khi từ chối Promise:

```ts
let reply: CopyReply | null = null
const text = request().then(r => { reply = r; if (r.translated === 0) throw EMPTY; return r.text })
await navigator.clipboard.write([new ClipboardItem({ 'text/plain': text })])
// catch: reply?.translated === 0 ⇒ 'empty'; IPC lỗi ⇒ 'failed'; còn lại ⇒ 'refused'
```

- Một lệnh Rust cho cả ba lối vào: lệnh một bấm gửi `scope = chapters [id]`, `curly_quotes = true`, `attribution = false`; màn Xuất gửi phạm vi, ô ngoặc cong và công tắc ghi nguồn đang chọn. Tiêu đề do Rust quyết theo số Chương của phạm vi, nên ca *một Chương ở màn Xuất* tự trùng ca một bấm.
- `ClipboardItem` phải tạo trong cùng lượt đồng bộ với cú bấm; flush của Workspace nằm TRONG Promise, không `await` trước `write`.

## Verification

**Commands:**
- `npm run build && cd src-tauri && cargo test --test export_copy_text_contract --test export_text_contract --test config_invariants --test ipc_argument_contract` -- xanh.
- `npx vitest run tests/frontend/copyTranslation.test.ts tests/frontend/readingExportChapter.test.ts tests/frontend/statusBarWorkspace.test.ts tests/frontend/exportScope.test.ts tests/frontend/palette.test.ts` -- exit 0, không dòng Errors.
- `npm run check:commands && npm run check:i18n && npm run check:tokens && npm run check:lint` -- xanh.
- `npm run test:e2e -- --spec e2e/specs/story-8-19-copy-translation.e2e.mjs` (ngoài sandbox) -- xanh.
- Vì đụng `lib.rs` (đăng ký lệnh): chạy bộ đầy đủ một lần trước khi `built`.

**Manual checks:**
- Dán thật vào Google Docs và WordPress: nợ `Chủ: Epic 8` đã có; WebView2: nợ `Chủ: B7` đã có.
