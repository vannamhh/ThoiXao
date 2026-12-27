/** Ba chế độ NGANG HÀNG trong MỘT cửa sổ hệ điều hành (AD-24, AC3). */
export type ModeId = 'library' | 'workspace' | 'reading'

export type CommandDeps = {
  /** Đổi chế độ đang hiện. `App.vue` nối vào `src/modes/modeState.ts`. */
  setMode: (mode: ModeId) => void
  /** Tiêm được để Kiểm D lái hai nền tảng. Mặc định đọc từ `detectIsMac()`. */
  isMac?: boolean
  /**
   * Hợp âm đọc **từ đĩa** (`global.db`, loại `shortcut`) — Story 1.8, AC5.
   *
   * ⚠️ **TIÊM VÀO, không `invoke` ở tệp này.** `scripts/check-commands.mjs` (Kiểm
   * C/D/E) và `scripts/check-i18n.mjs` (Kiểm E) nạp thẳng tệp này bằng **Node thuần**,
   * nên một `import` giá trị của `@tauri-apps/api` giết ba phép kiểm hành vi cùng lúc.
   * Đường nạp sống ở `src/config/bootstrap.ts`; `src/main.ts` nối hai đầu — đúng cùng
   * cửa mà `setMode` đã đi qua từ Story 1.6.
   *
   * Khoá là id thao tác, giá trị là danh sách hợp âm. Thiếu một id ⇒ dùng mặc định của
   * chính hàm này; không `undefined` (chưa nạp gì) khác hẳn `{}` (đã nạp, chưa ai đặt gì)
   * chỉ ở chỗ đọc, không ở kết quả.
   */
  bindings?: Readonly<Record<string, readonly string[]>>

  // ── Story 1.14 — ba cổng của tầng bố cục ────────────────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `setMode`: `DockviewApi` chỉ tồn tại sau
  // `@ready`, tức SAU `mount()`, trong khi `installCommands()` chạy TRƯỚC. Ba hàm này
  // hỏi *"cái dock đang sống là cái nào"* tại thời điểm CHẠY — cài đặt ở
  // `src/layout/dockController.ts`, nối ở `src/main.ts`.
  //
  // 🔴 **Tuỳ chọn, và đó là chủ ý.** Kiểm C/D/E của cổng gọi `installCommands()` trong
  // Node thuần, nơi không có dockview và cũng không cần có: chúng kiểm văn phạm id,
  // nhãn, hợp âm và sổ focus. Handler vắng cổng thì **KÊU** (`console.error` nêu đích
  // danh) chứ không ném và không im — cùng kỷ luật với `focus.ts`.

  /** Áp một preset bố cục đã khai. Handler của `layout.preset_*` (AC5). */
  applyPreset?: (presetId: string) => boolean
  /** Ẩn/hiện một panel. Handler của bốn `layout.toggle_*` (AC3). */
  togglePanel?: (panelId: string) => boolean
  /** Bật/tắt chế độ Sắp xếp panel. Handler của `layout.toggle_panel_headers`. */
  togglePanelHeaders?: () => void

  // ── Story 1.15 — nộp form nhập Tác phẩm ở Library ───────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `applyPreset`/`togglePanel`: state của form
  // (`name`, `pastedText`, the file list, …) sống trong `src/modes/libraryImport.ts`, một
  // module Vue thật — import thẳng nó ở đây giết Kiểm C/D/E cùng lý do `@tauri-apps/api`
  // bị cấm. `src/main.ts` nối `submitActiveImportTab` vào `installCommands`.

  /** Submits the selected tab of the import overlay. Handler of `library.import.submit`. */
  submitActiveImportTab?: () => void
  /** Moves to Library and opens the import overlay. Handler of `library.import.open`. */
  openLibraryImportForm?: () => void
  /** Opens the import overlay with *Đưa vào* set to the Work in view. Handler of `library.add_chapters`. */
  openLibraryImportToAddChapters?: () => void
  /** Moves to Library and opens the import overlay on one tab. Handler of `library.import.open_paste` / `open_files`. */
  openLibraryImportOnTab?: (tab: 'paste' | 'files') => void
  /** Closes the import overlay. Handler of `library.import.close`. */
  closeLibraryImportForm?: () => void
  /** Selects a source tab of the import overlay. Handler of `library.import.tab_*`. */
  selectImportTab?: (tab: 'paste' | 'files' | 'urls') => void
  /** Opens the OS file dialog of the Tệp tab. Handler of `library.import.pick_files`. */
  pickImportFiles?: () => void
  /** Drops the file row the pointer or focus is on. Handler of `library.import.file_remove`. */
  removeAimedImportFile?: () => void
  /** Opens or closes the title-bar `Công cụ ▾` list. Handler of `titlebar.tools.toggle`. */
  toggleToolsMenu?: () => void

  // ── Story 6.3 — màn xem trước bảng mã (FR126) ───────────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `submitActiveImportTab`: state sống ở
  // `src/importPreviewState.ts`, một module Vue thật (`ref`) — import thẳng nó ở đây giết
  // Kiểm C/D/E.

  /** Buộc mở dải năm ứng viên dù tin cậy cao/tự khai (`EXPERIENCE.md:182`). Handler của
   * `import.preview.open_picker` (`E`) — KHÔNG gọi Rust, chỉ đổi cờ hiển thị (Rust luôn cấp
   * đủ dữ liệu, xem `commands::project::ImportEncodingPreview::candidates`). */
  openImportPreviewCandidatePicker?: () => void
  /** Xác nhận lượt nhập với ứng viên đang chọn. Handler của `import.preview.confirm`
   * (`Mod+Alt+Enter`) — `async`, kết quả TIÊU THỤ ở `main.ts` (đóng vòng nộp form qua
   * `finishImportSubmission`), không bỏ qua như `submitActiveImportTab`. */
  confirmImportPreview?: () => void
  /** Huỷ lượt xem trước — 0 lượt ghi. Handler của `import.preview.cancel`. */
  cancelImportPreview?: () => void
  /** Huỷ pha tải ẢNH của lượt xác nhận đang bay — Chương và ảnh đã tải giữ nguyên. Handler
   * của `import.preview.cancel_image_download`. */
  cancelImportPreviewImageDownload?: () => void

  // ── Story 6.16 — nhập tài liệu song ngữ hai cột (FR115) ─────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `confirmImportPreview`/`cancelImportPreview`:
  // state sống ở `src/bilingualImportPreviewState.ts`, module RIÊNG với `importPreviewState.ts`
  // (xem doc-comment đầu tệp đó cho lý do).

  /** Xác nhận lượt nhập song ngữ. Handler của `import.preview.bilingual_confirm` — `async`,
   * kết quả TIÊU THỤ ở `main.ts` (đóng vòng nộp form qua `finishImportSubmission`, cùng khuôn
   * `confirmImportPreview`). */
  confirmBilingualImportPreview?: () => void
  /** "Nhập luôn, nối sau". Handler của `import.preview.bilingual_confirm_unlinked` — `async`,
   * cùng khuôn `confirmBilingualImportPreview` nhưng gửi cờ nhập hàng lệch. */
  confirmBilingualImportUnlinked?: () => void
  /** "Xem N chỗ lệch rồi nhập". Handler của `import.preview.bilingual_focus_mismatch`. */
  focusFirstBilingualMismatch?: () => void
  /** Huỷ lượt xem trước song ngữ — 0 lượt ghi. Handler của `import.preview.bilingual_cancel`. */
  cancelBilingualImportPreview?: () => void
  /** **THÊM Story 6.16b (FR132)** — bật/tắt bộ lọc "cần xem" của tầng tách Chương song ngữ.
   * Handler của `import.preview.bilingual_chapter_filter_toggle` (`⌥W`) — 0 lượt IPC, state
   * hiển thị thuần, cùng khuôn `toggleImportPreviewChapterFilter`. */
  toggleBilingualImportPreviewChapterFilter?: () => void

  // ── Story 6.17 — khớp câu trong từng cặp hàng lệch, trước khi ghi (FR116) ───────
  //
  // ⚠️ TIÊM VÀO, cùng cửa/cùng lý do sáu dep của Story 6.9 ngay dưới: `keys: undefined`, chỉ
  // gọi được từ handler DOM cục bộ của `BilingualImportPreviewOverlay.vue`.

  /** Chuyển tiêu điểm sang hàng lệch cặp kế tiếp (`↓`). Handler của
   * `import.preview.bilingual_next_mismatch`. */
  moveToNextBilingualMismatch?: () => void
  /** Chuyển tiêu điểm sang hàng lệch cặp trước (`↑`). Handler của
   * `import.preview.bilingual_previous_mismatch`. */
  moveToPreviousBilingualMismatch?: () => void
  /** Di caret sang điểm ứng viên TRƯỚC (`←`). Handler của `import.preview.bilingual_caret_left`. */
  moveBilingualCaretLeft?: () => void
  /** Di caret sang điểm ứng viên SAU (`→`). Handler của `import.preview.bilingual_caret_right`. */
  moveBilingualCaretRight?: () => void
  /** Bật/tắt chỗ cắt tại caret. Handler của `import.preview.bilingual_toggle_cut` — `async`,
   * chạy lại preview (Rust re-validate). */
  toggleBilingualCutAtCaret?: () => void
  /** Áp đề xuất máy cho MỌI hàng lệch cặp đang liệt kê, một lượt. Handler của
   * `import.preview.bilingual_accept_all_proposals` — `async`. */
  acceptAllBilingualProposals?: () => void
  /** "Bỏ qua hàng này" cho hàng đang lấy tiêu điểm. Handler của
   * `import.preview.bilingual_skip_row` — `async`. */
  skipActiveBilingualRow?: () => void
  /** Chưa dịch on the aimed source paragraph. Handler of `import.preview.bilingual_toggle_untranslated` — `async`. */
  toggleAimedBilingualUntranslated?: () => void
  /** Bỏ on the aimed target piece. Handler of `import.preview.bilingual_toggle_dropped` — `async`. */
  toggleAimedBilingualDropped?: () => void

  // ── Story 6.9 — sửa ranh giới bóc bằng bàn phím (FR123) ─────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `cancelImportPreview`: state sống ở
  // `src/importPreviewState.ts`. Sáu dep này KHÔNG được gọi bởi `attachKeymap` (không
  // `keys[]`) — chỉ bởi handler DOM cục bộ của `ImportPreviewOverlay.vue`, xem doc-comment
  // tại chỗ đăng ký sáu command tương ứng.

  /** Chuyển tiêu điểm khối xuống khối kế tiếp (`J`). Handler của `import.preview.block_next`. */
  nextImportPreviewBlock?: () => void
  /** Chuyển tiêu điểm khối lên khối trước (`K`). Handler của `import.preview.block_prev`. */
  prevImportPreviewBlock?: () => void
  /** Đảo trạng thái giữ/loại của khối đang chọn (`Space`) — MỘT lượt ghi thật xuống
   * `Tier2BlockOverridesState`. Handler của `import.preview.block_toggle_kept`. ⚠️ `async`;
   * kết quả đi ra qua các `ref` ở tầng module, cùng khuôn `rescanLibraryFolder`. */
  toggleImportPreviewBlockKept?: () => void
  /** Đặt mốc ĐẦU vùng giữ tại khối đang chọn (`[`) — 0 lời gọi IPC. Handler của
   * `import.preview.block_mark_range_start`. */
  markImportPreviewBlockRangeStart?: () => void
  /** Đặt dải `[mốc, khối đang chọn]` thành giữ, mọi khối ngoài dải thành loại, một lượt
   * (`]`). Handler của `import.preview.block_confirm_range`. ⚠️ `async`, cùng khuôn
   * `toggleImportPreviewBlockKept`. */
  confirmImportPreviewBlockRange?: () => void
  /** Nhảy sang tầng 3 — luật làm sạch (`R`, §Spec Change Log spec 6.9). Handler của
   * `import.preview.jump_to_cleanup_rules`. */
  jumpImportPreviewToCleanupRules?: () => void
  /** Translates the blocks on screen for reference. Handler of `import.preview.quick_translate_visible`. */
  translateImportPreviewVisibleBlocks?: () => void
  /** Translates the focused block alone. Handler of `import.preview.quick_translate_block`. */
  translateImportPreviewFocusedBlock?: () => void
  /** Replaces the focused block's stored translation. Handler of `import.preview.quick_retranslate_block`. */
  retranslateImportPreviewFocusedBlock?: () => void
  /** Stops the running block translation. Handler of `import.preview.quick_translate_cancel`. */
  cancelImportPreviewQuickBatch?: () => void

  // ── Story 6.10a — con trỏ *Chương đang chọn* (`⌥←`/`⌥→`) ────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với sáu dep Story 6.9 ngay trên: state sống ở
  // `src/importPreviewState.ts`. Hai dep này KHÔNG được gọi bởi `attachKeymap` (không
  // `keys[]`) — `⌥` không phải phím bổ trợ CHÍNH (`keys.ts`), nên hợp âm toàn cục vẫn nuốt
  // `⌥←`/`⌥→` khi lớp phủ đã đóng; `ImportPreviewOverlay.vue` gắn một handler DOM CỤC BỘ THỨ
  // HAI trên scrim (KHÔNG nới `onTier2Keydown` — xem doc-comment tại đó) rồi `dispatch('<id>')`.

  /** Dời con trỏ Chương SANG PHẢI (`⌥→`) — dừng ở Chương cuối, không kêu. Handler của
   * `import.preview.chapter_next`. ⚠️ `async`; kết quả (chi tiết tầng 2/3 của Chương mới) đi
   * ra qua các `ref` ở tầng module, cùng khuôn `toggleImportPreviewBlockKept`. */
  nextImportPreviewChapter?: () => void
  /** Dời con trỏ Chương SANG TRÁI (`⌥←`) — dừng ở Chương đầu, không kêu. Handler của
   * `import.preview.chapter_prev`. */
  prevImportPreviewChapter?: () => void

  // ── Story 6.10 — bộ lọc "cần xem" (`⌥W`) ─────────────────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `nextImportPreviewChapter`/`prevImportPreviewChapter`
  // ngay trên: `⌥` không phải phím bổ trợ CHÍNH, nên hợp âm toàn cục vẫn nuốt `⌥W` khi lớp
  // phủ đã đóng — `ImportPreviewOverlay.vue` gắn một handler DOM CỤC BỘ THỨ BA trên scrim, so
  // `event.code === 'KeyW'` (KHÔNG `event.key` — trên macOS `⌥W` gõ ra `∑`), rồi `dispatch(...)`.

  /** Bật/tắt bộ lọc "cần xem" (`⌥W`) — Story 6.10. Handler của
   * `import.preview.chapter_filter_toggle`. */
  toggleImportPreviewChapterFilter?: () => void

  // ── Story 5.3 — "Quét lại thư mục" (FR99) ───────────────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `submitActiveImportTab`: state sống ở
  // `src/modes/libraryRescan.ts`, một module Vue thật (`ref`) — import thẳng nó ở đây giết
  // Kiểm C/D/E cùng lý do `@tauri-apps/api` bị cấm.

  /** Quét lại thư mục gốc đang cấu hình. Handler của `library.rescan` (AC1, AC2 — có phím
   * mặc định). ⚠️ Cài đặt thật là `async`; `() => void` khớp cùng khuôn `openGlossaryManage`
   * — promise trả về bị bỏ qua có chủ ý, kết quả đi ra qua các `ref` ở tầng module. */
  rescanLibraryFolder?: () => void
  /** Mở hộp thoại chọn thư mục, đổi thư mục gốc rồi quét lại. Handler của
   * `library.choose_root` (AD-48). */
  chooseLibraryRootFolder?: () => void
  /** Gỡ mục mồ côi đang chọn khỏi chỉ mục. Handler của `library.forget_orphan`. */
  forgetCurrentLibraryOrphan?: () => void
  /** Tìm lại mục mồ côi đang chọn. Handler của `library.relocate_orphan`. */
  relocateCurrentLibraryOrphan?: () => void
  /** Dựng lại toàn bộ chỉ mục. Handler của `library.rebuild_index`. */
  rebuildLibraryIndexFolder?: () => void
  /** Mở thư mục của Tác phẩm đang chọn. Handler của `library.open_work_folder`. */
  openCurrentLibraryWorkFolder?: () => void
  /** Hỏi trước khi xoá Tác phẩm đang chọn. Handler của `library.work_delete.begin`. */
  beginLibraryWorkDelete?: () => void
  confirmLibraryWorkDelete?: () => void
  cancelLibraryWorkDelete?: () => void
  /** Chuyển con trỏ xuống mục mồ côi kế tiếp. Handler của `library.orphan_next`. */
  nextLibraryOrphan?: () => void
  /** Chuyển con trỏ lên mục mồ côi trước. Handler của `library.orphan_prev`. */
  prevLibraryOrphan?: () => void

  // ── Story 5.4 — "Bốn trạng thái vòng đời" (FR5/FR6) ─────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `rescanLibraryFolder`: state sống ở
  // `src/modes/libraryWorks.ts`, một module Vue thật (`ref`) — import thẳng nó ở đây giết
  // Kiểm C/D/E cùng lý do `@tauri-apps/api` bị cấm.

  /** Tải (hoặc tải lại) danh sách Tác phẩm theo bộ lọc hiện thời. Handler của
   * `library.list_works` (có phím mặc định). */
  loadLibraryWorks?: () => void
  /** Bật/tắt lọc theo *Chưa bắt đầu*. Handler của `library.filter_not_started`. */
  toggleLibraryFilterNotStarted?: () => void
  /** Bật/tắt lọc theo *Đang dịch*. Handler của `library.filter_in_progress`. */
  toggleLibraryFilterInProgress?: () => void
  /** Bật/tắt lọc theo *Tạm ngưng*. Handler của `library.filter_paused`. */
  toggleLibraryFilterPaused?: () => void
  /** Bật/tắt lọc theo *Đã xong*. Handler của `library.filter_done`. */
  toggleLibraryFilterDone?: () => void
  /**
   * Bỏ mọi bộ lọc đang bật — trạng thái, lĩnh vực, ngôn ngữ nguồn. Handler của
   * `library.filter_clear`.
   *
   * 🔵 **MỞ RỘNG (2026-08-28, Story 5.6)** — trước đó chỉ bỏ lọc trạng thái; hành vi mở rộng
   * sống Ở PHÍA CUNG CẤP (`libraryWorks.ts::clearStatusFilter`), không phải ở đây — chữ ký
   * của dep này KHÔNG đổi.
   */
  clearLibraryFilter?: () => void
  /** Ghi đè trạng thái Tác phẩm đang mở thành *Tạm ngưng*. Handler của
   * `lifecycle.set_work_override_paused`. */
  setOpenWorkOverridePaused?: () => void
  /** Bỏ ghi đè trạng thái Tác phẩm đang mở. Handler của `lifecycle.clear_work_override`. */
  clearOpenWorkOverride?: () => void
  /** Đặt Chương đang mở thành *Đã xong*. Handler của `lifecycle.set_chapter_done`. */
  setOpenChapterDone?: () => void
  /** Đóng gợi ý "Đánh dấu Chương Đã xong?". Handler của `lifecycle.dismiss_chapter_done_suggestion`. */
  dismissChapterDoneSuggestion?: () => void

  // ── Story 5.6 — "Lưới Tác phẩm, lọc và sắp xếp" ─────────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `loadLibraryWorks`: state sống ở
  // `src/modes/libraryWorks.ts`. Ba `<select>` (lĩnh vực · ngôn ngữ · sắp xếp) KHÔNG đi qua
  // `dispatch()` — chúng dùng `@change` (outside both Kiểm A and Kiểm K) và gọi thẳng các hàm
  // mở tường của `libraryWorks.ts` từ `LibraryMode.vue`, đúng tiền lệ `<select
  // v-model="sourceLang">` đã có trong chính tệp đó.
  // Chỉ con trỏ ô lưới cần một CẶP LỆNH thật: không có tương đương HTML gốc cho "ô kế
  // tiếp"/"ô trước" trên một lưới hiển thị-thuần, và AD-34 §1 đòi mỗi `@click` là một
  // `dispatch('<id>')` — chép ĐÚNG khuôn `library.orphan_next`/`orphan_prev` ở trên.

  /** Chuyển con trỏ lưới Tác phẩm xuống ô kế tiếp. Handler của `library.work_next` (AC7). */
  nextLibraryWork?: () => void
  /** Chuyển con trỏ lưới Tác phẩm lên ô trước. Handler của `library.work_prev` (AC7). */
  prevLibraryWork?: () => void

  // ── Story 5.7 — "Danh sách Chương và mở Chương vào Workspace" (FR12) ────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `nextLibraryWork`: state sống ở
  // `src/modes/libraryChapters.ts`, một module Vue thật (`ref`) — import thẳng nó ở đây giết
  // Kiểm C/D/E cùng lý do `@tauri-apps/api` bị cấm.

  /** Mở lại Tác phẩm ĐANG CHỌN trong lưới (`.atproj` đã có trên đĩa). Handler của
   * `library.open_work` — cùng khuôn `forgetCurrentLibraryOrphan` (đọc con trỏ hiện thời,
   * không nhận tham số). ⚠️ Cài đặt thật là `async`; `() => void` khớp cùng khuôn
   * `rescanLibraryFolder` — promise trả về bị bỏ qua có chủ ý, kết quả đi ra qua các `ref`
   * ở tầng module. */
  openCurrentLibraryWork?: () => void
  /** Handler of `library.open_work_reviewer_import`: opens the selected Work, then the reviewer-import picker. */
  openCurrentLibraryWorkThenReviewerImport?: () => void
  /** Handler of `library.continue_translation`: opens the selected Work and moves to Workspace. */
  continueCurrentLibraryTranslation?: () => void
  /** Liệt kê (hoặc tải lại) Chương của Tác phẩm ĐANG MỞ. Handler của
   * `library.list_chapters`. */
  loadLibraryChapters?: () => void
  /** Chuyển con trỏ danh sách Chương xuống ô kế tiếp. Handler của `library.chapter_next` —
   * chép ĐÚNG khuôn `library.work_next`. */
  nextLibraryChapter?: () => void
  /** Chuyển con trỏ danh sách Chương lên ô trước. Handler của `library.chapter_prev`. */
  prevLibraryChapter?: () => void
  /** Mở Chương ĐANG CHỌN vào Workspace. Handler của `library.open_chapter` — cùng khuôn
   * `openCurrentLibraryWork` (đọc con trỏ hiện thời). */
  openCurrentLibraryChapter?: () => void

  // ── Story 5.8 — "Tổ chức lại Chương sau khi nhập" (FR15, AD-32) ─────────────────
  //
  // Ba dep dưới đây TIÊM VÀO cùng cửa và cùng lý do với `openCurrentLibraryChapter` ngay
  // trên: state sống ở `src/modes/libraryChapters.ts`. Cả ba đọc con trỏ danh sách hiện thời,
  // không nhận tham số qua `dispatch()` (`keys: undefined`, không hợp âm mặc định).

  /** Đổi tên Chương ĐANG CHỌN (từ `chapterRenameDraft`). Handler của
   * `library.chapter_rename`. */
  renameCurrentLibraryChapter?: () => void
  /** Dời Chương ĐANG CHỌN lên. Handler của `library.chapter_move_up`. */
  moveCurrentLibraryChapterUp?: () => void
  /** Dời Chương ĐANG CHỌN xuống. Handler của `library.chapter_move_down`. */
  moveCurrentLibraryChapterDown?: () => void

  // ── Story 5.9 — "Tìm kiếm full-text xuyên Library" (FR8) ────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `openCurrentLibraryWork`: state sống ở
  // `src/modes/librarySearch.ts`, một module Vue thật (`ref`) — import thẳng nó ở đây giết
  // Kiểm C/D/E cùng lý do `@tauri-apps/api` bị cấm.

  /** Switches to Library and puts the caret in its search field. Handler of `library.focus_search`. */
  focusLibrarySearch?: () => void
  /** Chạy một lượt tìm kiếm theo ô nhập hiện thời. Handler của `library.search`.
   * ⚠️ Cài đặt thật là `async`; `() => void` khớp cùng khuôn `rescanLibraryFolder` —
   * promise trả về bị bỏ qua có chủ ý, kết quả đi ra qua các `ref` ở tầng module. */
  runLibrarySearch?: () => void
  /** Chuyển con trỏ danh sách kết quả xuống ô kế tiếp. Handler của `library.search_next` —
   * chép ĐÚNG khuôn `library.work_next`. */
  nextLibrarySearchHit?: () => void
  /** Chuyển con trỏ danh sách kết quả lên ô trước. Handler của `library.search_prev`. */
  prevLibrarySearchHit?: () => void
  /** Mở kết quả ĐANG CHỌN vào Workspace. Handler của `library.open_search_hit` — cùng khuôn
   * `openCurrentLibraryWork` (đọc con trỏ hiện thời, không tham số). */
  openCurrentLibrarySearchHit?: () => void
  openCurrentLibrarySearchHitInReading?: () => void
  openCurrentLibraryChapterInReading?: () => void
  openLibraryChapterPanel?: () => void
  closeLibraryChapterPanel?: () => void
  seeAllLibrarySearchGroup?: () => void
  toggleCurrentLibrarySearchGroup?: () => void
  // ── Story 1.16 — dải tab và kiểu xem của Panel Source ───────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `applyPreset`/`submitActiveImportTab`: state sống ở
  // `src/panels/sourcePanelState.ts`, một module Vue thật (`ref`) — import thẳng nó ở đây
  // giết Kiểm C/D/E cùng lý do `@tauri-apps/api` bị cấm.

  /** Chọn tab của Panel Source. Handler của `source.select_tab_*` (AC6). */
  selectSourceTab?: (tab: 'original' | 'han_viet') => void
  /** Đổi kiểu xem (chuyển đổi ↔ song song) của tab Hán Việt. Handler của
   * `source.toggle_han_viet_view` (AC6). */
  toggleHanVietView?: () => void

  // ── Story 1.17 — một lượt tra Panel Lookup ──────────────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `selectSourceTab`: `lookupPanelState.ts` dùng
  // `ref`/`computed` của Vue — import thẳng nó ở đây giết Kiểm C/D/E cùng lý do
  // `@tauri-apps/api` bị cấm.

  /**
   * Chạy một lượt tra Panel Lookup. Handler của `lookup.lookup_selection` (Quyết định #1a).
   *
   * ⚠️ `runLookup` thật là `async`; kiểu `() => void` ở đây khớp cùng khuôn
   * `submitActiveImportTab` — promise trả về bị bỏ qua có chủ ý (fire-and-forget,
   * state cập nhật qua `ref` module-level).
   */
  runLookup?: (query: string) => void
  /** Brings the Lookup tab to the front of its group; the lookup still runs when this port is absent. */
  revealPanelTab?: (panelId: string) => boolean
  /**
   * 🔴 Chỗ lấy vùng chọn — **Quyết định #1a, ranh giới với Story 1.18**. Đây **không**
   * phải hợp đồng vùng chọn dùng chung cho ba panel (đó là Story 1.18); nó là một dep
   * TỐI THIỂU chỉ để story này nghiệm thu được mà không lấn phạm vi. Story 1.18 thay ĐÚNG dep
   * này bằng hợp đồng thật, không phải chạm `runLookup`/component nào khác.
   */
  currentSelection?: () => string

  // ── Story 1.18 — bôi đen bằng BÀN PHÍM (`deferred-work.md §*Deferred from: 1-13-duong-tra-cuu-giu-nguyen-bat-dong-giua-cac-nguon (2026-08-05)*`) ─────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `currentSelection`: cài đặt sống ở
  // `src/panels/selectionContract.ts` và chạm DOM (`window.getSelection`,
  // `document.createRange`) — import thẳng nó ở đây giết Kiểm C/D/E.
  //
  // 🔴 **VÌ SAO CHÚNG LÀ COMMAND, KHÔNG MỘT `@keydown` TRÊN BỀ MẶT CHỮ:** AD-34 §1 nói sàn
  // khả năng tiếp cận là **CẤU TRÚC**, không kỷ luật. Một handler gắn thẳng vào phần tử không
  // gán lại phím được, không liệt kê được ở màn hình gán phím của **Story 1.21**, và không đi qua
  // ba phép cưỡng chế của `register()`.

  // ── Story 2.5 — xác nhận segment (FR24 · AD-31) ─────────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `runLookup`: cài đặt sống ở
  // `src/panels/editorPanelState.ts`, dùng `ref`/`shallowRef` của Vue **và** `invoke` của
  // `@tauri-apps/api` — import thẳng nó ở đây giết Kiểm C/D/E cùng một lượt.

  /**
   * Xác nhận câu đang có con trỏ trong Panel Editor. Handler của `editor.confirm_segment`.
   *
   * ⚠️ Cài đặt thật là `async`; kiểu `() => void` ở đây khớp cùng khuôn `runLookup` —
   * promise trả về bị bỏ qua có chủ ý, trạng thái đi ra qua `ref` ở tầng module.
   *
   * 🔴 Cổng này **phải** là đường đã flush xong rồi mới `invoke` (AD-35 vế (c)). Một chỗ nối
   * tương lai cắm thẳng `confirmSegment` của `config/segment.ts` vào đây sẽ ký một văn bản
   * cũ hơn thứ người dùng đang nhìn, và **không cổng nào bắt được** — xem doc-comment của
   * `editorPanelState.ts::confirmCurrentSegment`.
   */
  confirmSegment?: () => void

  /**
   * Nhảy tới **câu chưa dịch kế tiếp**. Handler của `editor.next_untranslated` (Story 2.5b,
   * AC12).
   *
   * ⚠️ Trả `boolean`, **không** `void`, và đó là một mệnh đề: `false` nghĩa *"không còn câu
   * nào chưa dịch ở phía dưới"* — một câu trả lời **hợp lệ**, không một lỗi. Chỗ gọi **kêu**
   * bằng một dòng chẩn đoán và để con trỏ ở nguyên; nó KHÔNG ném và KHÔNG tự quay vòng về
   * đầu Chương *(một lượt quay vòng im lặng đọc ra thành "phím này nhảy lung tung")*.
   */
  goToNextUntranslated?: () => boolean

  goToNextUnconfirmed?: () => boolean
  goToPrevUnconfirmed?: () => boolean

  /**
   * Dời con trỏ sang segment **ngay sau** / **ngay trước**. Handler của `editor.next_segment`
   * và `editor.prev_segment` (Story 2.10, AC1 · AC2).
   *
   * ⚠️ Cùng hợp đồng `boolean` với [`goToNextUntranslated`], và cùng lý do — nhưng `false` ở
   * đây nghĩa **khác**: *"đã ở biên Chương"*, không *"đã dịch hết"*. Hai câu khác nhau nên
   * chúng là **hai** ô nhớ khác nhau ở thanh trạng thái.
   *
   * 🔴 Ba lệnh này **không** cùng luật lọc: next/prev là điều hướng **vị trí** nên chúng
   * **dừng** ở câu đã cắt bỏ *(Quyết định #3, Ice ký 2026-08-18)*, còn `next_untranslated` là
   * điều hướng **theo việc** nên nó bỏ qua. Lý do ở `segmentNavigation.ts::nextSegmentId`.
   */
  goToNextSegment?: () => boolean
  /** Xem [`goToNextSegment`]. */
  goToPrevSegment?: () => boolean

  /**
   * **Chuyển sang Chương kề** trong cùng Tác phẩm. Handler của `editor.next_chapter` và
   * `editor.prev_chapter` (Story 2.11, FR26 · AC1 · AC2 · AC3 · AC4).
   *
   * 🔴 **`void`, KHÔNG `boolean`** — và đây là chỗ hợp đồng của hai lệnh này khác ba lệnh
   * điều hướng ở trên, không một lượt viết cẩu thả. Một lượt chuyển Chương đi qua **hai**
   * lượt IPC nối tiếp *(flush theo AD-35, rồi `open_adjacent_chapter`)*, nên kết quả của nó
   * **chưa tồn tại** tại thời điểm `run()` phải trả về. Một `boolean` ở đây chỉ có thể là một
   * lời khai **đoán trước**, và nó sẽ nói *"đã đổi"* cho một lượt bị chặn.
   *
   * ⇒ Mọi kết cục — chặn vì flush trượt, biên Chương, lỗi IPC — đi ra bằng **thanh trạng
   * thái** bên trong `editorPanelState.ts::switchChapter`, không bằng giá trị trả về. Khuôn
   * fire-and-forget này đã có tiền lệ ở [`submitActiveImportTab`].
   */
  goToNextChapter?: () => void
  /** Xem [`goToNextChapter`]. */
  goToPrevChapter?: () => void

  /**
   * **Cắt bỏ / bỏ cờ** câu đang có con trỏ. Handler chung của `editor.omit_segment` và
   * `editor.restore_segment` (Story 2.5c, FR133 · AC1 · AC4).
   *
   * ⚠️ **MỘT** cổng cho **HAI** command, và đó không mâu thuẫn Quyết định #3 (Ice ký đường
   * (b) ngày 2026-08-15). Quyết định đó đòi *"hai lệnh, hai nhãn, trạng thái đọc được từ tên
   * lệnh"* — tức hai **id đăng ký**, và chúng có thật ngay dưới. Hai id ấy khác nhau ở đúng
   * một boolean; một cổng thứ hai ở đây chỉ nhân đôi một đường dây để nói cùng một điều.
   *
   * 🔴 Cắm `setSegmentOmitted` của `config/segment.ts` thẳng vào đây là **sai đường**: ảnh
   * chụp hiển thị của `editorSegments` sống ở `editorPanelState.ts::setCurrentSegmentOmitted`,
   * và một lượt nối tắt sẽ đổi đĩa mà **không** đổi lưới. Cùng cái bẫy `confirmSegment` ghi
   * ở trên.
   */
  setSegmentOmitted?: (omitted: boolean) => void

  /**
   * **Đặt / bỏ cờ kết đoạn của BẢN DỊCH** cho câu đang có con trỏ. Handler chung của
   * `editor.end_target_paragraph` và `editor.join_target_paragraph` (Story 2.5d, FR134 ·
   * AD-46 · AC2).
   *
   * ⚠️ **MỘT** cổng cho **HAI** command, cùng khuôn và cùng lý do với `setSegmentOmitted`
   * ngay trên: hai **id đăng ký** khác nhau ở đúng một boolean.
   *
   * 🔴 Cắm `setSegmentParagraphEnd` của `config/segment.ts` thẳng vào đây là **sai đường** —
   * ảnh chụp hiển thị sống ở `editorPanelState.ts::setCurrentSegmentParagraphEnd`.
   */
  setSegmentParagraphEnd?: (endsParagraph: boolean) => void
  /**
   * **Gộp câu đang có caret với câu liền trên nó** — Story 2.8, AC1 · AC8.
   *
   * ⚠️ Cùng cái bẫy mà `confirmSegment` đã ghi: đừng cắm thẳng `mergeSegments` của
   * `config/segment.ts` vào đây. Adapter đó chỉ ghi **đĩa**; lượt gộp còn phải **flush bộ
   * đệm gõ trước** *(bản dịch đi vào hàng mới đọc từ đĩa)* và **cập nhật mảng `segments`**
   * sau *(mốc so sánh của AD-47 ① sống ở webview)*. Cổng nối thật là
   * `editorPanelState.ts`, và `main.ts` nối hai đầu.
   */
  mergeSegments?: () => void
  /**
   * **Tách câu đang có caret tại chỗ cắt trong cột nguyên văn** — Story 2.8, AC2 · AC8.
   *
   * ⚠️ Cùng nghĩa vụ và cùng cái bẫy với `mergeSegments` ngay trên.
   */
  splitSegment?: () => void
  /**
   * **Xoá trọn tập điểm cắt đang chờ ở cột nguyên văn** — Story 2.9, AC8.
   *
   * ⚠️ Đây là một lượt xoá **state của webview**, không một lượt ghi đĩa — nên nó KHÔNG mang
   * nghĩa vụ flush của hai dep ngay trên. Nó vẫn đi qua `editorPanelState.ts` vì ô nhớ sống ở
   * đó, không vì một hợp đồng nào.
   */
  clearSourceCuts?: () => void
  /**
   * **Tách Chương đang mở tại câu đang có tiêu điểm** — Story 5.8, FR15 · AD-32.
   *
   * ⚠️ Cùng cái bẫy mà `mergeSegments`/`splitSegment` đã ghi: cổng nối thật là
   * `editorPanelState.ts::splitChapterHere` (flush trước, vá ảnh chụp sau) — đừng cắm thẳng
   * `splitChapterAtSegment` của `config/chapter.ts` vào đây.
   */
  splitChapter?: () => void
  /** Opens the sentence menu on the Grid sentence under the pointer, or at the caret sentence when there was no press. */
  openSentenceMenu?: () => void

  /**
   * **Vùng chọn NHIỀU segment trong lưới** — Story 4.9, Decision 1 (Ice ký 2026-09-21): batch
   * input là một range selection THẬT, không một "N câu kế tiếp" suy từ caret. Ba dep dưới
   * đây tiêm handler của `segment.selection.extend_down`/`extend_up`/`clear`; cài đặt thật
   * sống ở `src/panels/segmentSelectionState.ts` — module ĐỘC LẬP với ba dep `selection.*`
   * ngay dưới (chọn CHỮ trong một ô, `selectionContract.ts`, Story 1.18), không cùng trục.
   *
   * ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `mergeSegments`: `segmentSelectionState.ts` dùng
   * `ref`/`computed` của Vue — import thẳng nó ở đây giết Kiểm C/D/E.
   */
  extendSegmentSelectionDown?: () => void
  /** Xem [`extendSegmentSelectionDown`]. Handler của `segment.selection.extend_up`. */
  extendSegmentSelectionUp?: () => void
  /** Xoá vùng chọn nhiều-segment. Handler của `segment.selection.clear`. */
  clearSegmentSelection?: () => void

  /** Đặt caret vào bề mặt chữ đầu tiên đã đăng ký. Handler của `selection.focus_source`. */
  focusSelectionSource?: () => boolean
  /** Mở rộng vùng chọn một KÝ TỰ sang trái. Handler của `selection.extend_left`. */
  extendSelectionLeft?: () => void
  /** Mở rộng vùng chọn một KÝ TỰ sang phải. Handler của `selection.extend_right`. */
  extendSelectionRight?: () => void
  /** Mở rộng vùng chọn một TỪ sang trái. Handler của `selection.extend_word_left`. */
  extendSelectionWordLeft?: () => void
  /** Mở rộng vùng chọn một TỪ sang phải. Handler của `selection.extend_word_right`. */
  extendSelectionWordRight?: () => void

  // ── Story 1.19 — bật/tắt nguồn từ điển và bề mặt ghi công ──────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `runLookup`: `panels/dictSourcesState.ts` dùng
  // `ref`/`computed` của Vue **và** gọi `@tauri-apps/api` xuyên qua `config/dict.ts` —
  // import thẳng nó ở đây giết Kiểm C/D/E cùng lúc.

  /**
   * Bật/tắt nguồn từ điển **đang được nhắm**. Handler của `lookup.toggle_source` (AC2).
   *
   * 🔴 **Không** một tham số `code`, và đó là §KHÔNG-LÀM ⑤ viết thành chữ ký: danh sách
   * nguồn **dẫn xuất lúc chạy** (0 tới 10 nguồn tuỳ tệp `.db` có mặt), còn `CommandRegistry`
   * là một danh sách TĨNH mà `check-commands.mjs` đếm bằng máy (`COMMAND_FLOOR`). Một
   * command cho mỗi nguồn phá chính cơ chế cưỡng chế của AD-34, và một id không tồn tại lúc
   * dựng màn hình phím thì Story 1.21 không gán lại được. ⇒ handler đọc mục tiêu từ trạng
   * thái quanh nó, đúng khuôn `deps.currentSelection` của `lookup.lookup_selection`.
   */
  toggleDictSource?: () => void
  /** Moves the aimed source up one row in the Nguồn menu. Handler of `lookup.move_source_up`. */
  moveDictSourceUp?: () => void
  /** Moves the aimed source down one row. Handler of `lookup.move_source_down`. */
  moveDictSourceDown?: () => void
  /** Mở bề mặt ghi công. Handler của `attribution.open` (AC7, AC11). */
  openAttribution?: () => void
  /** Đóng bề mặt ghi công. Handler của `attribution.close` (AC11). */
  closeAttribution?: () => void
  /** A mode switch to a different mode: closes Attribution and the Lookup drawer without returning focus. */
  dismissOverlaysForModeSwitch?: (next: ModeId) => void
  openLicenseText?: () => void
  copyCredit?: () => void
  closeLicenseText?: () => void

  // ── Story 1.20 — lịch sử tra cứu và mục đã ghim ────────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `toggleDictSource`: `panels/lookupHistoryState.ts`
  // dùng `ref`/`computed` của Vue **và** gọi `@tauri-apps/api` xuyên qua `config/pinned.ts`
  // — import thẳng nó ở đây giết Kiểm C/D/E cùng lúc.

  /** Chọn tab của Panel Lookup. Handler của `lookup.select_tab_*` (AC5, AC6). */
  selectLookupTab?: (tab: 'record' | 'concordance' | 'history') => void
  /** Opens the row under the cursor of the Dictionary tab's search box. Handler of `lookup.open_search_result`. */
  openLookupSearchResult?: () => void
  /**
   * Ghim hoặc bỏ ghim mục từ **đang xem**. Handler của `lookup.toggle_pin` (AC2).
   *
   * 🔴 **Không** một tham số `entry_id`, và đó là §KHÔNG-LÀM ⑤ viết thành chữ ký — cùng
   * lý lẽ đã ghi cho `toggleDictSource` ngay trên: một command cho mỗi mục ghim phá chính
   * cơ chế đếm tĩnh mà `check-commands.mjs` dùng (`COMMAND_FLOOR`), và một id không tồn
   * tại lúc dựng màn hình phím thì Story 1.21 không gán lại được. ⇒ handler đọc mục tiêu
   * từ trạng thái quanh nó.
   */
  toggleLookupPin?: () => void
  /** Xoá lịch sử tra cứu của phiên. Handler của `lookup.clear_history` (AC6). */
  clearLookupHistory?: () => void
  /** Opens or closes the `Nguồn N/M` list. Handler of `lookup.toggle_sources_menu`. */
  toggleLookupSourcesMenu?: () => void
  /** Collapses or expands the aimed source block. Handler of `lookup.toggle_source_collapse`. */
  toggleLookupSourceCollapse?: () => void
  /** Handler of `lookup.lookup_char`: looks the aimed character up in place inside the reading popup, else opens the Lookup panel's character popup. */
  lookupAimedChar?: () => void
  /** Handler of `lookup.history_scope_session` / `lookup.history_scope_chapter`. */
  selectLookupHistoryScope?: (scope: 'session' | 'chapter') => void

  // ── Story 1.21 — màn hình phím tắt ─────────────────────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `toggleLookupPin`: `config/shortcutsState.ts`
  // dùng `ref`/`computed` của Vue **và** gọi `@tauri-apps/api` xuyên qua `config/bootstrap.ts`
  // — import thẳng nó ở đây giết Kiểm C/D/E cùng lúc.

  // ── Story 2.6 — lịch sử phiên bản segment ──────────────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `openShortcuts`: bề mặt lịch sử dùng `ref` của Vue
  // **và** gọi `@tauri-apps/api` xuyên qua `config/segment.ts` — import thẳng nó ở đây giết
  // Kiểm C/D/E cùng lúc, và Kiểm I thì `abort()` chứ không FAIL, tức nó **dừng hẳn** CI.

  /**
   * Mở lịch sử phiên bản của **câu đang nhắm**. Handler của `history.open` (AC1).
   *
   * 🔴 **Không** một tham số `segment_id`, và đó là cùng lý lẽ đã ghi cho `toggleDictSource`,
   * `toggleLookupPin` và `shortcuts.capture` ngay trên: một command cho mỗi segment phá chính
   * cơ chế đếm tĩnh mà `check-commands.mjs` dùng (`COMMAND_FLOOR`), và một id không tồn tại
   * lúc dựng màn hình phím thì Story 1.21 không gán lại được. ⇒ handler đọc **câu đang nhắm**
   * từ trạng thái quanh nó, tại thời điểm chạy.
   */
  openSegmentHistory?: () => void
  /** Đóng lịch sử phiên bản. Handler của `history.close` (AC1). */
  closeSegmentHistory?: () => void
  /**
   * Khôi phục **phiên bản đang nhắm**. Handler của `history.restore` (AC2).
   *
   * 🔴 **Không** một tham số `version_id` — cùng lý lẽ đã ghi cho `toggleDictSource`,
   * `toggleLookupPin` và `shortcuts.capture`. Hàng đang nhắm đọc từ trạng thái quanh nó, và
   * nó được nhắm bằng `@mousedown`/`@focusin` chứ không bằng `@click` *(Kiểm A của
   * `check:commands` nói nguyên văn "chỉ `@click`")* — đúng khuôn bảng phím của Story 1.21.
   */
  restoreAimedVersion?: () => void
  /** Đồng ý ghi đè một bản nháp chưa ký. Handler của `history.confirm_restore` (AC2). */
  confirmPendingRestore?: () => void
  /** Giữ bản đang soạn, bỏ câu hỏi. Handler của `history.cancel_restore` (AC2). */
  cancelPendingRestore?: () => void
  /** Bật/tắt diff của phiên bản đang nhắm với bản đang dùng. Handler của `history.toggle_compare`. */
  toggleHistoryCompare?: () => void

  /** Mở Cài đặt ở mục Phím tắt. Handler của `shortcuts.open` (AC1). */
  openShortcuts?: () => void

  // ── Story 4.12, Phase 3a — ngăn kéo Tra cứu (Decision 2) ─────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `openShortcuts`: `layout/lookupDrawerState.ts`
  // dùng `ref` của Vue — import thẳng nó ở đây giết Kiểm C/D/E cùng lúc.

  /** Mở ngăn kéo Tra cứu. Handler của `layout.lookup_drawer_open`. */
  openLookupDrawer?: () => void
  /** Đóng ngăn kéo Tra cứu. Handler của `layout.lookup_drawer_close`. */
  closeLookupDrawer?: () => void
  /**
   * Vào trạng thái **chờ một hợp âm** cho thao tác đang nhắm. Handler của
   * `shortcuts.capture` (AC2, AC10).
   *
   * 🔴 **Không** một tham số `command_id` — cùng lý lẽ đã ghi cho `toggleDictSource` và
   * `toggleLookupPin` ngay trên. Bảng có một hàng cho mỗi command đang đăng ký, và Kiểm A
   * đòi mỗi `@click` là **đúng một** `dispatch('<id>')` với id **literal** ⇒ hàng đang
   * nhắm đi bằng `@mousedown`, không bằng tham số.
   */
  captureShortcut?: () => void
  /**
   * Bỏ gán phím của thao tác đang nhắm — ghi một chuỗi **rỗng** xuống đĩa (AC8).
   *
   * ⚠️ **Khác** `resetShortcut`: rỗng nghĩa là *"thao tác này cố ý không có phím"*, một
   * phát biểu lưu được. Xem `ChordOverrides` ở `./keys.ts` về ba trạng thái.
   */
  unassignShortcut?: () => void
  /**
   * Trả phím của thao tác đang nhắm về mặc định của sản phẩm — **xoá khoá** khỏi đĩa (AC8).
   *
   * ⚠️ Xoá chứ không ghi đè bằng chính hợp âm mặc định: ghi đè biến hàng đó thành một giá
   * trị ĐÓNG BĂNG, nên một story sau đổi hợp âm mặc định thì người đã bấm nút này một lần
   * mắc kẹt ở giá trị cũ mãi mãi, không dấu hiệu nào. Ice chốt 2026-08-11.
   */
  resetShortcut?: () => void

  /**
   * Các panel đang HIỆN, theo **thứ tự bố cục** (AC9).
   *
   * 🔴 Không phải thứ tự `declare()`, và khác biệt đó là cả nội dung của AC9: hai thứ
   * tự tách nhau ngay lần đầu người dùng kéo một panel sang chỗ khác, và một vòng xoay
   * đi theo thứ tự khai báo sẽ nhảy lung tung trên màn hình mà không cổng nào đỏ.
   */
  panelRing?: () => readonly string[]

  // ── Story 3.3 — "Thêm nhanh thuật ngữ" (FR48) ───────────────────────────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với `currentSelection`/`runLookup`:
  // `glossaryQuickAddState.ts` dùng `ref`/`computed` của Vue **và** gọi `@tauri-apps/api`
  // xuyên qua `config/glossary.ts` — import thẳng nó ở đây giết Kiểm C/D/E cùng lúc.

  /**
   * 🔴 Chỗ lấy vùng chọn — **đường RIÊNG của lệnh này**, KHÔNG tái dùng `currentSelection`
   * (đó là `currentSelectionText()`, lọc vai `source` — trả rỗng ở ba trong bốn bề mặt
   * FR48). Cài đặt thật: `selectionContract.ts::currentSelectionTextForGlossaryQuickAdd`.
   */
  currentSelectionForGlossary?: () => string
  /** Mở dải "Thêm thuật ngữ" với văn bản vùng chọn thô (rỗng nếu không có gì được bôi đen).
   * Handler của `glossary.add_term`. */
  openGlossaryQuickAdd?: (sourceText: string) => void
  /**
   * Lưu (Thêm hoặc Sửa tuỳ chế độ hiện tại của dải). Handler của `glossary.save_term`.
   *
   * ⚠️ Cài đặt thật là `async`; kiểu `() => void` ở đây khớp cùng khuôn `confirmSegment` —
   * promise trả về bị bỏ qua có chủ ý, kết quả đi ra qua `ref` ở tầng module
   * (`glossaryQuickAddState.ts::quickAddSaveError`).
   */
  saveGlossaryQuickAdd?: () => void
  /** Đóng dải mà không lưu gì — trả lại focus và vùng chọn cũ. Handler của
   * `glossary.close_quick_add`. */
  closeGlossaryQuickAdd?: () => void

  // ── Story 3.5 — lớp phủ "Cài đặt ngưỡng quét Glossary" (FR47) ──────────────────
  /** Mở Cài đặt ở mục Glossary. Handler của `glossary.settings.open`. */
  openGlossarySettings?: () => void
  /**
   * Lưu ngưỡng đang gõ trong ô nhập. Handler của `glossary.settings.save`.
   *
   * ⚠️ Cài đặt thật là `async`; kiểu `() => void` ở đây khớp cùng khuôn
   * `saveGlossaryQuickAdd` — promise trả về bị bỏ qua có chủ ý, kết quả đi ra qua `ref` ở
   * tầng module (`glossarySettingsState.ts::glossarySettingsSaveError`).
   */
  saveGlossarySettings?: () => void

  // ── Story 3.6 — dải "Chờ chốt lần đầu gặp" (FR114) ──────────────────────────────
  /**
   * Vào dải bằng hợp âm — lưu tiêu điểm/vùng chọn cũ rồi focus ô nhập. Không làm gì nếu 0
   * mục đang chờ hỏi. Handler của `glossary.confirm.focus`.
   *
   * Tham số là vùng chọn hiện có (cột bản dịch, hoặc bất kỳ bề mặt đã đăng ký nào) — đọc
   * qua `currentSelectionForGlossary` NGAY TRONG handler này, cùng khuôn `openGlossaryQuickAdd`.
   */
  focusGlossaryConfirmStrip?: (initialTranslation: string) => void
  /**
   * Chốt bản dịch cho mục đang hỏi. Handler của `glossary.confirm.save`.
   *
   * ⚠️ Cài đặt thật là `async` và nhận `chapterId`/`segments`/`sourceLang` — kiểu `() => void`
   * ở đây khớp cùng khuôn `saveGlossaryQuickAdd`: promise trả về bị bỏ qua có chủ ý, tham số
   * ngữ cảnh (Chương đang mở) do CÀI ĐẶT tự đọc từ `editorPanelState.ts`/`sourcePanelState.ts`
   * tại thời điểm chạy — dải không tự biết Chương nào đang mở.
   */
  saveGlossaryConfirmStrip?: () => void
  /** Để sau — `source_term` hiện tại không hỏi lại trong Chương đang mở, trả lại tiêu điểm.
   * Handler của `glossary.confirm.defer`. */
  deferGlossaryConfirmStrip?: () => void
  undoGlossaryConfirmStrip?: () => void

  // ── Fuzzy TM strip (FR59) ──
  /** Searches the TM for the selection and opens the Concordance tab. Handler of `tm.concordance`. */
  openTmConcordance?: () => void
  /** Moves focus from the cell into the strip. Handler of `tm.fuzzy.focus`. */
  focusTmFuzzyStrip?: () => void
  /** Aims the next row. Handler of `tm.fuzzy.next`. */
  nextTmFuzzyRow?: () => void
  /** Aims the previous row. Handler of `tm.fuzzy.prev`. */
  prevTmFuzzyRow?: () => void
  /** Accepts the aimed row into the segment. Handler of `tm.fuzzy.accept`. */
  acceptTmFuzzyRow?: () => void
  /** Overwrites the draft the pending accept would replace. Handler of `tm.fuzzy.confirm_overwrite`. */
  confirmTmFuzzyOverwrite?: () => void
  /** Esc: answers an overwrite question with no, else hides the strip for the segment. Handler of `tm.fuzzy.hide`. */
  hideTmFuzzyStrip?: () => void
  /** Unfolds or folds the aimed row's full sentences. Handler of `tm.fuzzy.toggle_full`. */
  toggleTmFuzzyFull?: () => void
  /** Saves the threshold typed in Settings. Handler of `tm.settings.save`. */
  saveTmSettings?: () => void

  // ── Work page (Chapter list: filter, selection, bulk actions, merge and split screens) ──
  /** Back to the Works grid. Handler of `library.work_page.close`. */
  closeLibraryWorkPage?: () => void
  /** Status filter pills. Handler of `library.chapter_filter.*`. */
  setLibraryChapterFilter?: (filter: 'all' | 'in_progress' | 'paused' | 'done' | 'not_started') => void
  /** Folds or unfolds the Not started group. Handler of `library.chapter_group.toggle_not_started`. */
  toggleLibraryNotStartedGroup?: () => void
  /** Esc / the clear button. Handler of `library.chapters.clear_selection`. */
  clearLibraryChapterSelection?: () => void
  /** Handlers of `library.chapter_rename.begin` and `library.chapter_rename.cancel`. */
  beginLibraryChapterRename?: () => void
  cancelLibraryChapterRename?: () => void
  /** Handler of `library.chapters.status_menu`. */
  toggleLibraryChapterStatusMenu?: () => void
  /** Handler of `library.chapters.status_set.*`. */
  setLibrarySelectedChaptersStatus?: (status: string) => void
  /** Handlers of `library.chapter_merge.open|close|confirm`. */
  openLibraryChapterMerge?: () => void
  closeLibraryChapterMerge?: () => void
  confirmLibraryChapterMerge?: () => void
  /** Handlers of `library.chapter_split.open|close|confirm`. */
  openLibraryChapterSplit?: () => void
  closeLibraryChapterSplit?: () => void
  confirmLibraryChapterSplit?: () => void
  /** Handlers of `library.chapter_delete.begin|confirm|cancel`. */
  beginLibraryChapterDelete?: () => void
  confirmLibraryChapterDelete?: () => void
  cancelLibraryChapterDelete?: () => void

  // ── Export screen (FR89) ──
  /** Opens the export screen. Handler of `export.open`. */
  openExport?: () => void
  /** Opens the export screen scoped to the Chapter being read. Handler of `reading.export_chapter`. */
  openExportForReadingChapter?: () => void
  /** Copies the open Chapter's translation as plain text. Handler of `export.copy_chapter`. */
  copyOpenChapter?: () => void
  /** Copies the export screen's scope as plain text. Handler of `export.copy_scope`. */
  copyExportScope?: () => void
  /** Closes the export screen. Handler of `export.close`. */
  closeExport?: () => void
  /** Asks Rust for a destination folder, then writes the selected export format into it. Handler of `export.run`. */
  runExport?: () => void
  /** Opens the reviewer-copy file dialog and previews the import. Handler of `export.reviewer_import.open`. */
  openReviewerImportPreview?: () => void
  /** Writes the previewed reviewer copy. Handler of `export.reviewer_import.confirm`. */
  confirmReviewerImportPreview?: () => void
  /** Drops the previewed reviewer copy or closes the result. Handler of `export.reviewer_import.cancel`. */
  cancelReviewerImportPreview?: () => void
  /** Opens the alignment overlay for the open Chapter. Handler of `export.alignment.open`. */
  openAlignment?: () => void
  /** Closes the alignment overlay. Handler of `export.alignment.close`. */
  closeAlignment?: () => void
  /** Moves the alignment cursor down. Handler of `export.alignment.next`. */
  nextAlignmentEntry?: () => void
  /** Moves the alignment cursor up. Handler of `export.alignment.prev`. */
  prevAlignmentEntry?: () => void
  /** Marks or unmarks the entry under the cursor for joining. Handler of `export.alignment.toggle`. */
  toggleAlignmentMark?: () => void
  /** Joins the marked segments and reviewer rows into one group. Handler of `export.alignment.join`. */
  joinAlignmentMarks?: () => void
  /** Sets the entry under the cursor aside. Handler of `export.alignment.skip`. */
  skipAlignmentEntry?: () => void
  /** Dissolves the group under the cursor. Handler of `export.alignment.unjoin`. */
  unjoinAlignmentEntry?: () => void
  /** Shows the read-only two-panel Review Mode for the open Chapter. Handler of `review.open`. */
  openReviewMode?: () => void
  /** Leaves Review Mode (or dismisses its notice). Handler of `review.close`. */
  closeReviewMode?: () => void
  /** Jumps to the next differing pair in Review Mode. Handler of `review.diff_next`. */
  reviewDiffNext?: () => void
  /** Jumps to the previous differing pair in Review Mode. Handler of `review.diff_prev`. */
  reviewDiffPrev?: () => void
  /** Takes over the reviewer's text of the pair under the cursor in Review Mode. Handler of `review.accept_change`. */
  reviewAcceptChange?: () => void
  /** Skips the pair under the cursor in Review Mode. Handler of `review.skip_change`. */
  reviewSkipChange?: () => void
  /** Writes the held-back accept over the unsigned draft. Handler of `review.accept_overwrite`. */
  reviewConfirmAccept?: () => void
  /** Drops the held-back accept and keeps my text. Handler of `review.accept_keep`. */
  reviewCancelAccept?: () => void

  // ── Mod+K palette ──
  /** Opens the palette. Handler of `palette.open`. */
  openPalette?: () => void
  /** Closes the palette. Handler of `palette.close`. */
  closePalette?: () => void
  /** Moves the palette cursor down. Handler of `palette.select_next`. */
  selectNextPaletteItem?: () => void
  /** Moves the palette cursor up. Handler of `palette.select_prev`. */
  selectPrevPaletteItem?: () => void
  /** Opens the Work or runs the command under the palette cursor. Handler of `palette.run_selected`. */
  runSelectedPaletteItem?: () => void
  /** Switches the palette to the quick-lookup mode, opening it when closed. Handler of `palette.lookup_mode`. */
  enterPaletteLookupMode?: () => void

  // ── TM management overlay (FR62, FR63) ──
  /** Opens the TM management overlay. Handler of `tm.manage.open`. */
  openTmManage?: () => void
  /** Closes the overlay. Handler of `tm.manage.close`. */
  closeTmManage?: () => void
  /** Opens the edit form for the selected pair. Handler of `tm.manage.edit`. */
  beginTmManageEdit?: () => void
  /** Saves the open edit form. Handler of `tm.manage.save`. */
  saveTmManageEdit?: () => void
  /** Closes the edit form without saving. Handler of `tm.manage.cancel`. */
  cancelTmManageEdit?: () => void
  /** Deletes the selected pair (two presses). Handler of `tm.manage.delete`. */
  deleteTmManagePair?: () => void
  /** Deletes every pair on the others side in the filtered tiers (two presses). Handler of `tm.manage.delete_others`. */
  deleteTmManageOthers?: () => void
  /** Moves the selected Work pair to Global. Handler of `tm.manage.push`. */
  pushTmManagePair?: () => void
  /** Moves the cursor down. Handler of `tm.manage.next`. */
  nextTmManageRow?: () => void
  /** Moves the cursor up. Handler of `tm.manage.prev`. */
  prevTmManageRow?: () => void
  /** Opens the save dialog in Rust and writes the chosen tier as TMX. Handler of `tm.manage.export_tmx`. */
  exportTmManageTier?: () => void
  /** Exports only the pairs I translated from the chosen tier. Handler of `tm.manage.export_mine`. */
  exportTmManageMine?: () => void
  /** Flips "only my pairs" for the open Work. Handler of `tm.manage.only_mine_toggle`. */
  toggleTmOnlyMine?: () => void
  /** Opens the pick dialog in Rust and shows the import preview. Handler of `tm.manage.import_tmx`. */
  openTmImportPreview?: () => void
  /** Writes the previewed TMX import. Handler of `tm.import.confirm`. */
  confirmTmImportPreview?: () => void
  /** Drops the previewed TMX import. Handler of `tm.import.cancel`. */
  cancelTmImportPreview?: () => void

  // ── Story 3.8 — lớp phủ "Duyệt hàng loạt một phím" (FR53/FR55) ─────────────────
  /**
   * Mở lớp phủ, tải bảng chờ của Tác phẩm đang mở. Handler của `glossary.queue.open`.
   *
   * ⚠️ Cài đặt thật là `async`; kiểu `() => void` ở đây khớp cùng khuôn
   * `saveGlossaryQuickAdd` — promise trả về bị bỏ qua có chủ ý, kết quả đi ra qua các `ref`
   * ở tầng module (`glossaryQueueState.ts`).
   */
  openGlossaryQueue?: () => void
  /** Đóng lớp phủ — KHÔNG dọn state (mở lại luôn tải lại từ đầu). Handler của
   * `glossary.queue.close`. */
  closeGlossaryQueue?: () => void
  /** Rescans the open Work and reloads the queue. Handler of `glossary.queue.rescan`. */
  rescanGlossaryQueue?: () => void
  /** Nhận ứng viên đang chọn. Handler của `glossary.queue.accept` — cùng khuôn `async`
   * bị bỏ qua kết quả như `openGlossaryQueue`. */
  acceptGlossaryQueueCandidate?: () => void
  /** Bỏ ứng viên đang chọn. Handler của `glossary.queue.reject`. */
  rejectGlossaryQueueCandidate?: () => void
  /** Chuyển con trỏ xuống hàng kế tiếp. Handler của `glossary.queue.next`. */
  nextGlossaryQueueCandidate?: () => void
  /** Chuyển con trỏ lên hàng trước. Handler của `glossary.queue.prev`. */
  prevGlossaryQueueCandidate?: () => void
  /** Đánh dấu hàng đang chọn "để lại" trong phiên, không ghi gì. Handler của `glossary.queue.leave`. */
  leaveGlossaryQueueCandidate?: () => void
  /** Translates the current row's Context sentence once, on a click. Handler of `glossary.context.translate`. */
  translateGlossaryContextReference?: () => void
  /** Cancels that translation only. Handler of `glossary.context.cancel`. */
  cancelGlossaryContextReference?: () => void
  /** Replaces the stored translation of the current row's Context sentence. Handler of `glossary.context.retranslate`. */
  retranslateGlossaryContextReference?: () => void

  /** Opens the harvest review overlay. Handler of `glossary.harvest.open`. */
  openGlossaryHarvest?: () => void
  /** Closes it without writing ("leave in the queue"). Handler of `glossary.harvest.close`. */
  closeGlossaryHarvest?: () => void
  /** Accepts the row under the cursor. Handler of `glossary.harvest.accept`. */
  acceptGlossaryHarvestRow?: () => void
  /** Rejects the row under the cursor. Handler of `glossary.harvest.reject`. */
  rejectGlossaryHarvestRow?: () => void
  /** Moves the cursor down. Handler of `glossary.harvest.next`. */
  nextGlossaryHarvestRow?: () => void
  /** Moves the cursor up. Handler of `glossary.harvest.prev`. */
  prevGlossaryHarvestRow?: () => void
  /** Accepts every ticked row, one write per id. Handler of `glossary.harvest.accept_selected`. */
  acceptGlossaryHarvestSelected?: () => void

  // ── Story 3.9 — lớp phủ "Quản lý Glossary" (FR49) ───────────────────────────────
  /**
   * Mở lớp phủ, tải cả hai tầng của Glossary. Handler của `glossary.manage.open`.
   *
   * ⚠️ Cài đặt thật là `async`; kiểu `() => void` ở đây khớp cùng khuôn `openGlossaryQueue`
   * — promise trả về bị bỏ qua có chủ ý, kết quả đi ra qua các `ref` ở tầng module
   * (`glossaryManageState.ts`).
   */
  openGlossaryManage?: () => void
  /** Đóng lớp phủ — KHÔNG dọn state (mở lại luôn tải lại từ đầu). Handler của
   * `glossary.manage.close`. */
  closeGlossaryManage?: () => void
  /** Mở form Sửa cho hàng đang chọn. Handler của `glossary.manage.edit`. */
  beginGlossaryManageEdit?: () => void
  /** Lưu form Sửa đang mở. Handler của `glossary.manage.save` — cùng khuôn `async` bị bỏ
   * qua kết quả như `openGlossaryManage`. */
  saveGlossaryManageEdit?: () => void
  /** Đóng form Sửa mà KHÔNG lưu. Handler của `glossary.manage.cancel`. */
  cancelGlossaryManageEdit?: () => void
  /** Xoá hàng đang chọn — kể cả một mục ĐÃ CHỐT. Handler của `glossary.manage.delete`. */
  deleteGlossaryManageEntry?: () => void
  /** Đẩy hàng đang chọn (tầng Tác phẩm) lên tầng Toàn cục. Handler của
   * `glossary.manage.promote`. */
  promoteGlossaryManageEntry?: () => void
  /** Chuyển con trỏ xuống hàng kế tiếp (danh sách đã lọc). Handler của
   * `glossary.manage.next`. */
  nextGlossaryManageRow?: () => void
  /** Chuyển con trỏ lên hàng trước (danh sách đã lọc). Handler của `glossary.manage.prev`. */
  prevGlossaryManageRow?: () => void
  /** Closes Quản lý Glossary and opens the quick-add strip. Handler of `glossary.manage.add_term`. */
  addGlossaryTermFromManage?: () => void

  // ── Story 3.10b — hộp thoại chọn tệp nối vào xuất/nhập Glossary (AD-48) ─────────
  /** Mở hộp thoại LƯU rồi xuất tầng đang chọn. Handler của `glossary.manage.export_csv` —
   * cùng khuôn `async` bị bỏ qua kết quả như `openGlossaryManage`. */
  exportGlossaryManageTier?: () => void
  /** Mở hộp thoại CHỌN rồi đọc/xem-trước một lượt nhập ở tầng đang chọn. Handler của
   * `glossary.manage.import_csv`. */
  openGlossaryImportPreview?: () => void
  /** Xác nhận lượt nhập đang xem trước. Handler của `glossary.import.confirm`. */
  confirmGlossaryImportPreview?: () => void
  /** Huỷ lượt nhập đang xem trước. Handler của `glossary.import.cancel`. */
  cancelGlossaryImportPreview?: () => void

  // ── Story 6.8 — lớp phủ "Cài đặt" (NFR19, AD-41) ────────────────────────────────
  /** Mở lớp phủ vào mục ĐANG CHỌN gần nhất. Handler của `settings.open`. */
  openSettings?: () => void
  /** Mở lớp phủ THẲNG vào mục Quyền riêng tư. Handler của `settings.privacy.open` — dòng
   * tóm tắt nhật ký domain ở chân `ImportPreviewOverlay.vue` dispatch command này. */
  openSettingsToPrivacy?: () => void
  /** Mở lớp phủ THẲNG vào mục AI và mô hình. Handler của `settings.ai_config.open`. */
  openSettingsToAiConfig?: () => void
  /** Handler of `settings.genre.add`. */
  addGenre?: () => void
  /** Handler of `settings.genre.rename`. */
  renameGenre?: () => void
  /** Handler of `settings.genre.delete`. */
  deleteGenre?: () => void
  /** Trả mọi trường AI đang ghi đè ở tầng Tác phẩm về kế thừa. Handler của `settings.ai_config.clear_all_overrides`. */
  clearAllAiConfigOverrides?: () => void
  /** Handler of `settings.ai_config.preset_apply`. */
  confirmAiConfigPreset?: () => void
  /** Handler of `settings.ai_config.preset_cancel`. */
  cancelAiConfigPreset?: () => void
  toggleQuickAiAuto?: () => void
  saveQuickAiConfigKey?: () => void
  deleteQuickAiConfigKey?: () => void
  runQuickAiConfigTest?: () => void
  cancelQuickAiConfigTest?: () => void
  /** Handler of `settings.quick_data.purge_older`. */
  purgeQuickDataOlder?: () => void
  /** Handler of `settings.quick_data.purge_all`: first click, asks for confirmation in place. */
  askPurgeQuickDataAll?: () => void
  /** Handler of `settings.quick_data.purge_all_confirm`. */
  confirmPurgeQuickDataAll?: () => void
  /** Handler of `settings.quick_data.purge_all_cancel`. */
  cancelPurgeQuickDataAll?: () => void
  /** Closes Settings and switches to Library mode, where the rescan report is drawn. Handler of `settings.data.open_report`. */
  openLibraryRescanReport?: () => void
  /** Đóng lớp phủ — KHÔNG dọn nhật ký đã tải. Handler của `settings.close`. */
  closeSettings?: () => void

  // ── Story 4.4 — lớp phủ "Thư viện prompt" (FR69) ────────────────────────────────
  /** Mở lớp phủ Thư viện prompt và nạp lại danh sách hai tầng. Handler của
   * `prompt.library.open` — hai chỗ gọi: mục `prompt` của `SettingsOverlay` và Panel AI
   * Translation. */
  openPromptLibrary?: () => void
  /** Đóng lớp phủ Thư viện prompt — KHÔNG dọn danh sách đã nạp. Handler của
   * `prompt.library.close`. */
  closePromptLibrary?: () => void

  // ── Story 4.5 — hộp thoại chọn tệp nối vào nhập một bộ prompt (AD-48) ───────────
  /** Mở hộp thoại CHỌN rồi đọc/xem-trước một lượt nhập — KHÔNG nhận tầng (tầng chọn Ở MÀN
   * XEM TRƯỚC, khác Glossary). Handler của `prompt.import.open`. */
  openPromptImportPreview?: () => void
  /** Xác nhận lượt nhập đang xem trước. Handler của `prompt.import.confirm`. */
  confirmPromptImportPreview?: () => void
  /** Huỷ lượt nhập đang xem trước. Handler của `prompt.import.cancel`. */
  cancelPromptImportPreview?: () => void

  // ── Story 4.7 — "Xem prompt cuối cùng đã gửi" (FR71, AD-14, Decision 2) ─────────
  /** ĐỌC bản ghi hiện tại và mở lớp phủ soi prompt — KHÔNG BAO GIỜ lắp ráp (Decision 2:
   * hai nhịp, hai command). Handler của `ai.prompt_inspector.open`. */
  openAiPromptInspector?: () => void
  /** Đóng lớp phủ soi prompt. Handler của `ai.prompt_inspector.close`. */
  closeAiPromptInspector?: () => void
  resendAiPrompt?: () => void
  copyAiPrompt?: () => void
  selectAiPromptResultTab?: () => void
  selectAiPromptPromptTab?: () => void
  openAiPromptTmConcordance?: () => void
  confirmAiPromptTermNow?: () => void
  openAiPromptGlossaryEntry?: () => void
  openAiPromptWorkPrompts?: () => void
  /** LẮP RÁP một prompt cho câu đang có tiêu điểm bằng bộ prompt hiệu lực đang chọn, rồi
   * GHI kết quả — nút "Lắp prompt cho câu này" ở Panel AI Translation, thứ Story 4.8 sẽ thay
   * bằng nút Dịch thật (§Consequences accepted, Decision 2). Handler của `ai.prompt.assemble`. */
  assembleAiPrompt?: () => void

  // ── Story 4.8 — "Dịch một segment với kết quả chảy dần" (FR72/FR74, AD-22, AD-47①/③) ────
  /** Dịch câu đang có tiêu điểm bằng bộ prompt hiệu lực đang chọn, kết quả chảy dần qua một
   * `Channel`. Handler của `ai.translate.run`. */
  runAiTranslate?: () => void
  /** Huỷ lượt dịch đang chạy — không tác dụng khi không có lượt nào. Handler của
   * `ai.translate.cancel`. */
  cancelAiTranslate?: () => void
  /** Quét chính tả và ngữ pháp câu đang có con trỏ. Handler của `ai.proofread.run`. */
  runAiProofread?: () => void
  /** Quét các câu đang chọn. Handler của `ai.proofread.run_selection`. */
  runAiProofreadSelection?: () => void
  /** Quét cả Chương đang mở. Handler của `ai.proofread.run_chapter`. */
  runAiProofreadChapter?: () => void
  /** Mở bộ chọn phạm vi quét. Handler của `ai.proofread.scope.open`. */
  openAiProofreadScope?: () => void
  /** Đóng bộ chọn phạm vi quét. Handler của `ai.proofread.scope.close`. */
  closeAiProofreadScope?: () => void
  /** Huỷ lượt quét đang chạy. Handler của `ai.proofread.cancel`. */
  cancelAiProofread?: () => void
  acceptAiProofread?: () => void
  dismissAiProofread?: () => void
  /** Ghi nhớ "không phải lỗi" cho phát hiện đang xem. Handler của `ai.proofread.ignore`. */
  ignoreAiProofread?: () => void
  /** Mở danh sách ghi nhớ của Tác phẩm. Handler của `ai.proofread.memory.open`. */
  openAiProofreadMemory?: () => void
  closeAiProofreadMemory?: () => void
  /** Bỏ ghi nhớ dòng đang chọn. Handler của `ai.proofread.memory.forget`. */
  forgetAiProofreadMemory?: () => void
  /** Xoá toàn bộ ghi nhớ, hai lần bấm. Handler của `ai.proofread.memory.clear`. */
  clearAiProofreadMemory?: () => void
  /** Esc on the strip: hides it for the caret sentence until the caret moves to another. Handler of `ai.proofread.hide`. */
  hideAiProofread?: () => void
  nextAiProofread?: () => void
  prevAiProofread?: () => void
  revertAiProofread?: () => void
  /** F8: next Proofreader or convention mark in text order. Handler of `marks.next`. */
  nextMark?: () => void
  /** Shift+F8: previous mark. Handler of `marks.prev`. */
  prevMark?: () => void
  acceptConvention?: () => void
  skipConvention?: () => void
  ignoreConvention?: () => void
  revertConvention?: () => void
  hideConvention?: () => void
  openConventionManage?: () => void
  closeConventionManage?: () => void
  addConventionRule?: () => void
  beginConventionManageEdit?: () => void
  saveConventionManageEdit?: () => void
  cancelConventionManageEdit?: () => void
  deleteConventionManageRule?: () => void
  disableConventionManageRule?: () => void
  enableConventionManageRule?: () => void
  nextConventionManageRow?: () => void
  prevConventionManageRow?: () => void
  nextConventionManageTier?: () => void
  showConventionManageRulesTab?: () => void
  showConventionManageIgnoredTab?: () => void
  forgetConventionManageIgnore?: () => void
  clearConventionManageIgnores?: () => void
  exportConventionManageTier?: () => void
  openConventionImportPreview?: () => void
  confirmConventionImportPreview?: () => void
  cancelConventionImportPreview?: () => void
  keepMineConventionImport?: () => void
  takeFileConventionImport?: () => void
  openConventionReplace?: () => void
  openConventionReplaceForRule?: () => void
  selectAllConventionReplace?: () => void
  selectNoneConventionReplace?: () => void
  confirmConventionReplace?: () => void
  rescanConventionReplace?: () => void
  closeConventionReplace?: () => void
  /** Đưa kết quả AI đang hiện vào Editor tại đúng câu nó thuộc về, đặt
   * `translation_origin = 'other'` (AD-47③) — từ chối (kêu, không ném) khi chưa có kết quả hợp
   * lệ hoặc lượt dịch đang chạy. Handler của `ai.translate.promote`. Story 4.9, Phase 3 mở
   * rộng handler THẬT ở `main.ts` để đọc thêm kết quả của một LÔ (`aiTranslateBatchState.ts`)
   * cho câu đang có tiêu điểm — chữ ký dep ở đây không đổi (vẫn `() => void`). */
  promoteAiTranslate?: () => void
  /** Đưa bản số `number` của lượt dịch một câu sang Editor; không làm gì khi thẻ đó không có. */
  promoteAiTranslateVariant?: (number: 1 | 2 | 3) => void
  /**
   * 🔴 Đồng ý ghi đè bản nháp chưa ký của lượt PROMOTE đang chờ (`editorPendingPromote`).
   * Handler của `ai.translate.confirm_promote`, cùng khuôn `confirmPendingRestore` (AD-49
   * iii).
   */
  confirmPendingPromote?: () => void
  /** Giữ bản đang soạn, bỏ câu hỏi. Handler của `ai.translate.cancel_promote`, cùng khuôn
   * `cancelPendingRestore`. */
  cancelPendingPromote?: () => void

  // ── Story 4.9, Phase 3 — "Dịch theo LÔ với tiến độ và huỷ giữa chừng" (FR73, AD-22) ────
  /** Dịch vùng chọn NHIỀU segment hiện tại (`segmentSelectionState.ts`) bằng bộ prompt hiệu
   * lực đang chọn, theo THỨ TỰ TÀI LIỆU. Handler của `ai.translate.batch_run`. Cùng cổng
   * loại-trừ-lẫn-nhau với `runAiTranslate` — xem doc-comment tại chỗ đăng ký lệnh. */
  runAiTranslateBatch?: () => void
  /** Sends every untranslated, non-omitted segment of the open Chapter through the batch path. */
  runAiTranslateChapter?: () => void

  // ── Story 4.10, Phase 2 — "Lỗi mạng và lỗi API": nút Thử lại (FR75, AD-22) ─────────
  /** Gọi lại lượt dịch MỘT segment cho ĐÚNG câu vừa lỗi (`aiTranslateRunSegmentId`, không phải
   * câu đang có tiêu điểm — caret có thể đã dời) — từ chối (kêu, không ném) khi không có lỗi
   * `retryable` đang chờ, hoặc một lượt khác (đơn/lô) đang chạy. Handler của
   * `ai.translate.retry`. */
  retryAiTranslate?: () => void
  /** Gọi lại lượt dịch LÔ cho đúng những câu CHƯA CHỐT của lô vừa lỗi — hàng `error` cộng mọi
   * hàng `pending` (`aiTranslateBatchRetryIds`), không câu nào đã `done`/`skipped`. Từ chối khi
   * không có lỗi `retryable` đang chờ, hoặc một lượt khác đang chạy. Handler của
   * `ai.translate.batch_retry`. */
  retryAiTranslateBatch?: () => void
  /** Bỏ lô: huỷ lượt đang bay và xoá mọi hàng, tiến độ, token, lỗi lô. Handler của
   * `ai.translate.batch_discard`. */
  discardAiTranslateBatch?: () => void
  /** Đưa mọi hàng lô đã xong sang Bản dịch, một câu hỏi chung cho các bản nháp chưa ký. Handler
   * của `ai.translate.promote_batch`. */
  promoteAiTranslateBatch?: () => void

  // ── Story 5.11 — "Chế độ đọc: typography và bố cục đọc dài" (FR11) ─────────────
  //
  // ⚠️ TIÊM VÀO, cùng cửa và cùng lý do với mọi state module Vue thật khác ở trên: state
  // sống ở `src/modes/readingState.ts` (song ngữ, ba mức chữ, mục lục) và
  // `src/tokens/themeState.ts` (theme) — import thẳng chúng ở đây giết Kiểm C/D/E.

  /** Bật/tắt cột song ngữ. Handler của `reading.toggle_bilingual` (`B`). */
  toggleReadingBilingual?: () => void
  /** Mức Thoáng (62ch/19px/1.95). Handler của `reading.level_airy` (`1`). */
  setReadingLevelAiry?: () => void
  /** Mức Cân — mặc định (68ch/17,5px/1.8). Handler của `reading.level_balanced` (`2`). */
  setReadingLevelBalanced?: () => void
  /** Mức Đặc (76ch/16px/1.66). Handler của `reading.level_dense` (`3`). */
  setReadingLevelDense?: () => void
  readingFontSmaller?: () => void
  readingFontDefault?: () => void
  readingFontLarger?: () => void
  readingLineTighter?: () => void
  readingLineDefault?: () => void
  readingLineLooser?: () => void
  /** Đảo sáng ↔ tối. Handler của `reading.toggle_theme` (`D`) — TOÀN ứng dụng, không chỉ
   * Chế độ đọc (`src/tokens/themeState.ts::toggleTheme`). */
  toggleReadingTheme?: () => void
  /** Mở lớp phủ mục lục. Handler của `reading.toc` (`Mod+L`). */
  openReadingToc?: () => void
  /** Đóng lớp phủ mục lục. Handler của `reading.toc_close` (không hợp âm mặc định). */
  closeReadingToc?: () => void
  /** Chuyển con trỏ mục lục xuống Chương kế tiếp. Handler của `reading.toc_next`. */
  nextReadingTocChapter?: () => void
  /** Chuyển con trỏ mục lục lên Chương trước. Handler của `reading.toc_prev`. */
  prevReadingTocChapter?: () => void
  /** Mở Chương ĐANG CHỌN trong mục lục vào Chế độ đọc. Handler của `reading.toc_open`.
   * ⚠️ Cài đặt thật là `async`; `() => void` khớp cùng khuôn `rescanLibraryFolder` — promise
   * trả về bị bỏ qua có chủ ý. */
  openCurrentReadingTocChapter?: () => void

  // ── Story 5.12 — "Chế độ đọc chỉ đọc phần đã xong" (FR120) ─────────────────────
  /** Đi tiếp từ mốc biên sang Workspace với Chương chặn đã mở. Handler của
   * `reading.continue_in_workspace` — **0 hợp âm mặc định** (§Design Notes: một `Enter`
   * TRẦN bắn cả trong Library, `registry` không có phạm vi theo chế độ). ⚠️ Cài đặt thật
   * là `async`; `() => void` khớp cùng khuôn `openCurrentReadingTocChapter`. */
  continueFromReadingFrontier?: () => void
  /** Đánh dấu câu đang aim; không aim là no-op. Handler `reading.mark_aimed` (`M`). */
  markAimedReadingSegment?: () => void
  /** Mở câu đang aim vào Workspace. Chỉ được dispatch từ Enter cục bộ trên wrapper. */
  openAimedReadingSegment?: () => void
  openUntranslatedReadingBlock?: () => void
  /** Mở/đóng/điều hướng danh sách marker của Tác phẩm. */
  openReadingMarks?: () => void
  closeReadingMarks?: () => void
  closeReadingMarksPanel?: () => void
  nextReadingMark?: () => void
  prevReadingMark?: () => void
  openCurrentReadingMark?: () => void
  unmarkCurrentReadingMark?: () => void
  clearAllReadingMarks?: () => void
  cancelReadingMarksClear?: () => void
  walkReadingMarks?: () => void
  walkNextReadingMark?: () => void
  /** Anchors the reading lookup popup at the selection; `false` when it is not in a bilingual source note. */
  openReadingLookup?: () => boolean
  closeReadingLookup?: () => void
  /** Closes the popup, switches to Workspace and opens the Concordance tab for the looked-up word. */
  openReadingLookupConcordance?: () => void
  openReadingWorkStart?: () => void
}

/**
 * Cổng vắng mặt ⇒ **kêu**, không ném và không im.
 *
 * ⚠️ Ném ở đây là một hợp âm bấm nhầm lúc đang ở Library giết luôn handler bàn phím
 * (`keys.ts::handle` gọi `registry.dispatch` không bọc `try`). Im lặng thì tệ hơn: một
 * phím tắt không làm gì và không ai lần được về dòng nào.
 */
export function portMissing(commandId: string, port: string): void {
  console.error(
    `[commands] \`${commandId}\` chạy nhưng cổng \`${port}\` chưa được tiêm — thao tác ` +
      'KHÔNG có hiệu lực. `src/main.ts` là chỗ nối `installCommands()` với ' +
      '`src/layout/dockController.ts`.',
  )
}
