---
title: 'Xoá Tác phẩm từ Library'
type: feature
ticket: ''
created: '2026-12-03'
status: done
baseline_revision: 'd68f246758f5f0ae13004a8f151534a4e3c7de66'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: []
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Chưa có cách nào xoá thẳng một Tác phẩm. Tác phẩm chỉ biến mất như hệ quả phụ khi xoá Chương cuối không còn gì để giữ. Tác phẩm còn 0 Chương hiện ra (chỉ còn hàng `chapter_deleted`) thì nằm mãi trong Library với thẻ 0/0 mà không có đường xoá nào.

**Approach:** Thêm lệnh Rust `delete_work(work_id)`, dùng lại chuỗi xoá thư mục của `complete_chapter_delete`. Lệnh chạy được cả khi Tác phẩm đang đóng lẫn đang mở. Webview mở lệnh này bằng một mục trong menu "⋯" trên bìa thẻ Library, hỏi hai bước theo AD-49 (iii), rồi dọn trạng thái như đường `work_removed` hiện có.

**Success signal:** Từ menu "⋯" của một thẻ, xác nhận xoá xong thì thư mục `.atproj` không còn trên đĩa, thẻ rời Library và Library hiện 0 mục mồ côi cho Tác phẩm đó.

**Decisions (Ice, 2026-12-03):**
- **D1 — Chỗ đặt và kiểu xác nhận:** chỉ một mục "Xoá Tác phẩm…" trong menu "⋯" trên bìa thẻ (`LibraryMode.vue`). Mục này mở một khung xác nhận nhỏ gồm tên Tác phẩm, số Chương, chữ "không hoàn tác được", nút đỏ "Xoá Tác phẩm" và nút Huỷ. Không đặt nút trong trang Tác phẩm.
- **D2 — Xoá hẳn** thư mục `.atproj` (AD-49 iii). Không dùng Thùng rác hệ điều hành, không thêm phụ thuộc mới.
- **D3 — FR vẫn là nợ.** Story này đóng mục nợ "Tác phẩm 0 Chương không còn đường xoá" và nối vào mục "PRD chưa có FR" một dòng nói rằng `delete_work` nay đã có. Chủ vẫn là Sofia.

## Boundaries & Constraints

**Always:** Rust tự tra thư mục bằng `indexer.find_work(work_id)`, không bao giờ nhận đường dẫn từ webview. Tác phẩm đang mở thì phải lấy `OpenWork` ra trong khoá, rồi chạy `clear_closed_work_state` và `forbid_directory(assets)`, sau đó mới đóng `Store` ngoài khoá (🔴 AC10), xoá thư mục, dựng lại chỉ mục và `orphan_store::forget`. Từ chối xoá khi `AppendInProgressState` đang giữ `work_id` đó. Câu xác nhận nêu tên Tác phẩm và có chữ "không hoàn tác được".

**Never:** Không ngăn xếp hoàn tác, không `Mod+Z`, không `window.confirm`. Không xoá nhiều Tác phẩm một lượt. Không đổi đường xoá Chương cuối trong `delete_chapter`. Không thêm `palette: true`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Tác phẩm đang đóng | `work_id` có trong chỉ mục | Thư mục `.atproj` bị xoá, thẻ rời Library, 0 mục mồ côi | No error expected |
| Tác phẩm đang mở | `OpenWorkState` giữ đúng `work_id` | Đóng Tác phẩm, dọn trạng thái theo Tác phẩm (Rust và webview), xoá thư mục, app đứng ở Library | No error expected |
| Tác phẩm 0 Chương hiện ra | `chapter` rỗng, `chapter_deleted` không rỗng | Xoá như hàng đầu | No error expected |
| Đang nối Chương | `AppendInProgressState` chứa `work_id` | Không xoá gì | khoá lỗi mới "đang thêm Chương" |
| Không xoá được thư mục | `remove_dir_all` hỏng | Tác phẩm vẫn còn trên đĩa; nếu đang mở thì đã đóng; Library nạp lại và hiện lỗi | `work.delete_failed`, câu viết lại cho hợp cả hai đường xoá |
| Không có trong chỉ mục | `find_work` ra `None` | Không xoá gì, Library nạp lại | `library.work_not_found` có sẵn |
| Thư mục đã mất trước | chỉ mục có, đĩa không | Coi như đã xoá (`delete_work_folder` nhận NotFound là thành công) | No error expected |
| Huỷ ở bước hai | bấm Huỷ hoặc Esc | Không gọi lệnh nào | No error expected |

</frozen-after-approval>

## Code Map

- `src-tauri/src/commands/chapter.rs:1367-1470` -- `delete_chapter`, `complete_chapter_delete`, `delete_chapter_in_app`: khuôn lấy `OpenWork` ra trong khoá, dọn, đóng ngoài khoá, xoá, reindex, forget. Chỉ được gom phần thân dùng chung theo Design Notes; hành vi của `delete_chapter` không đổi.
- `src-tauri/src/commands/library.rs:482` `open_work_folder` -- khuôn tra Tác phẩm đang đóng bằng `find_work` và lỗi `library.work_not_found`. Lệnh mới và vỏ `wire` đặt trong tệp này (khoảng `mod wire` ở dòng 920 trở đi).
- `src-tauri/src/commands/project/mod.rs:3724,3755` `clear_per_work_state`/`clear_closed_work_state`; `:3627` `AppendInProgressState`; `:204` `resolve_library_root`.
- `src-tauri/src/lib.rs:1931` `close_open_work` -- có `forbid_directory(assets)`, cần làm theo. `:1136` `generate_handler!` -- đăng ký lệnh (đây là wiring dùng chung nên phải chạy trọn bộ test).
- `src-tauri/src/core/library/atproj.rs:225` `delete_work_folder` -- dùng lại. KHÔNG gọi `remove_folder`.
- `src-tauri/src/core/library/orphan_store.rs:124` `forget`; `commands/lifecycle.rs:381` `reindex_after_lifecycle_write`.
- `src/config/library.ts:349+` -- adapter theo khuôn `openWorkFolder`/`forgetLibraryOrphan`.
- `src/modes/libraryChapters.ts:329,350` `resetWorkScopedState`/`leaveVanishedWork` -- dùng lại khi Tác phẩm bị xoá là Tác phẩm đang mở.
- `src/modes/LibraryMode.vue:623-660` -- menu "⋯" (`DropdownMenu`, `data-menu-close`).
- `src/modes/libraryRescan.ts:270` `openCurrentLibraryWorkFolder` -- khuôn handler theo con trỏ `currentLibraryWork`; nối dây ở `src/main.ts:149,727`.
- `src/commands/index.ts:2696-2722` -- khuôn đăng ký lệnh `library.chapter_delete.*` (`keys: undefined`).
- `src/i18n/vi.json:53` `err.work.delete_failed` (câu này đang chỉ nói về đường xoá Chương) và `:1462-1464` (khuôn câu hỏi).
- `src/modes/librarySearch.ts:176,506` -- kết quả tìm kiếm nhóm theo Tác phẩm sẽ cũ sau khi xoá, cần nạp lại.

## Tasks & Acceptance

**Execution:**
- [x] `src-tauri/src/commands/library.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/core/i18n/mod.rs` -- `delete_work` thuần (nhận `Option<OpenWork>` đã lấy ra, indexer, global, root) cùng vỏ `wire` async. Thêm khoá lỗi "đang thêm Chương" và đăng ký lệnh.
- [x] `src/config/library.ts`, `src/modes/libraryRescan.ts` (hoặc tệp library tương ứng), `src/commands/index.ts`, `src/main.ts` -- adapter, handler theo con trỏ, các lệnh `library.work_delete.*`. Xoá xong thì gọi `leaveVanishedWork` nếu Tác phẩm đang mở, `loadWorks()`, và nạp lại kết quả tìm kiếm.
- [x] `src/modes/LibraryMode.vue`, `src/i18n/vi.json` -- mục menu và khung xác nhận theo D1 (dùng lớp `ui-*` có sẵn, `ui-btn--danger`, Esc là Huỷ); viết lại `err.work.delete_failed` cho hợp cả hai đường xoá.
- [x] `_bmad-output/initiative-auratranslate/deferred-work.md` -- theo D3: đóng mục "Tác phẩm 0 Chương không còn đường xoá" và nối một dòng vào mục FR.
- [x] `src-tauri/tests/work_delete_contract.rs` (tệp mới, dùng lại helper của `chapter_delete_contract.rs`), các gate `ipc_argument_contract.rs` và `config_invariants.rs` (`blocking_wire_cases`, `COMMAND_FILE_CENSUS`) -- phủ mọi hàng của Matrix.
- [x] `tests/frontend/libraryWorks.test.ts` -- ca bấm thật: mở menu, chọn xoá, xác nhận, thẻ biến mất; Huỷ thì không gọi `invoke`.

**Acceptance Criteria:**
- Given Tác phẩm đang mở bị xoá, when lượt xoá xong, then không panel nào còn hiện dữ liệu của nó và mở một Tác phẩm khác chạy bình thường.
- Given đã xoá một Tác phẩm, when chạy "Quét lại thư mục" (FR99), then không có mục mồ côi nào cho `work_id` đó.

## Design Notes

Phần thân dùng chung với `complete_chapter_delete` (đóng, xoá, reindex, forget) đang lặp ở hai chỗ. Gom lại thành một hàm trong `chapter.rs`, rồi cho cả hai lệnh cùng gọi. Lý do: các bước đó phải chạy đúng thứ tự, và một bản sao lệch thứ tự vẫn biên dịch được.

## Verification

**Commands:**
- `npm run build && cargo test --test work_delete_contract --test chapter_delete_contract --test ipc_argument_contract --test config_invariants` (trong `src-tauri/`) -- xanh.
- `npx vitest run tests/frontend/libraryWorks.test.ts` -- xanh, mã thoát 0.
- Trọn bộ `cargo test` và vitest chạy một lần, vì lần này đổi `lib.rs` (wiring dùng chung).

**Manual checks:**
- Ice xoá một Tác phẩm thật (cả lúc đang đóng lẫn lúc đang mở) trên `npm run tauri dev`.

## Implementation Notes

- Phần thân chung (đóng `Store`, xoá thư mục, dựng lại chỉ mục, `orphan_store::forget`) gom thành `remove_closed_work`/`remove_work_folder_and_index` trong `chapter.rs`; `delete_chapter` không đổi hành vi (25 ca `chapter_delete_contract` xanh).
- `delete_work_in_app` phân giải gốc Library trước tiên (lỗi thì trả `?`, chưa đóng gì — F1), rồi giữ khoá `AppendInProgressState` suốt lượt xoá; thứ tự khoá append → `OpenWorkState` cùng chiều với đường nối Chương.
- Webview đoán "đang mở" bằng `openWorkId`; đủ vì mọi `replace_open_work` đều có `setOpenWork` đi kèm (F2).
- `CLICK_FLOOR` 335→357 và `FILE_FLOOR` 801→852: `check:commands`/`check:doc-refs` đòi nâng khi quần thể lớn lên.
- Chưa chạy e2e và chưa ai xoá Tác phẩm thật trên `tauri dev`: nợ Chủ: Ice trong `deferred-work.md`.

## Plan Change Log

## Review Triage Log

- Lượt 1 (2026-12-03, quick): 0 high · 0 medium · 1 low · 3 false.
- F1 low · patch -- `delete_work_in_app` biến lỗi `resolve_library_root` thành `root = None`, nên thư mục bị xoá mà chỉ mục không dựng lại; thẻ còn trong Library. Hiếm (chỉ khi không có override, không có cấu hình, `document_dir()` hỏng), sửa thẳng: phân giải gốc ở đầu lệnh, lỗi thì trả `?`.
- F2 false -- webview và Rust lệch Tác phẩm đang mở: mọi `replace_open_work` đều có `setOpenWork` đi kèm (`open_work` ở `libraryChapters.ts:423`, ba đường nhập qua `finishImportSubmission`); ca thiếu "xoá thành công khi mở Tác phẩm khác" là low, cần thêm test ⇒ bác.
- F3 false -- vòng import TDZ: `madge --circular` từ `src/main.ts` chỉ ra vòng có sẵn `editorPanelState` ↔ `proofreadState`, không vòng nào qua `libraryRescan`.
- F4 false -- sàn `CLICK_FLOOR`/`FILE_FLOOR` nâng lên là siết cổng theo `judgeFloor`, không nới để che đỏ.
