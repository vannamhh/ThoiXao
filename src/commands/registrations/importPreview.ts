import { portMissing } from '../deps.ts'
import type { CommandDeps } from '../deps.ts'
import type { Registry } from '../registry.ts'

export function registerImportPreview(target: Registry, deps: CommandDeps): void {
  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 6.3 — MÀN XEM TRƯỚC BẢNG MÃ (FR126)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * Ba lệnh — mở bộ chọn, xác nhận, huỷ. "Chọn một ứng viên" KHÔNG phải một lệnh: `dispatch`
   * không nhận tham số (§Design Notes spec 6.3), nên năm ô của dải đi qua `<input
   * type="radio">` + `@change` trong `ImportPreviewOverlay.vue` — đúng khuôn `@change` của
   * các radio quyết định bất đồng ở `GlossaryImportOverlay.vue` (Kiểm A của
   * `check:commands` chỉ canh `@click`, nên đây nằm NGOÀI phạm vi của nó một cách có tiền lệ).
   *
   * `EXPERIENCE.md:182` liệt `E` ("mở bộ chọn bảng mã") trong bảng phím của MÀN HÌNH ĐẦY ĐỦ
   * (khối J/K/Space/[]/R/⌥←/⌥→/⌥W còn lại là tầng 2/3 — Story 6.9/6.5/6.10a/6.10). `E`
   * riêng nó dựng được ở story này: Rust LUÔN tính đủ năm bản dựng khi có byte để dò
   * (`commands::project::ImportEncodingPreview::candidates`, không còn giấu theo
   * `confidence`), nên buộc mở chỉ đổi một cờ HIỂN THỊ, không cần gọi Rust lần hai.
   * 🔵 **SỬA 2026-09-07 (Story 6.9) — J/K/Space/[/]/R nay CÓ THÂN**, xem sáu command
   * `import.preview.block_*`/`…jump_to_cleanup_rules` ngay dưới.
   * 🔵 **SỬA 2026-09-08 (Story 6.10a) — "`⌥←`/`⌥→`/`⌥W` VẪN CHƯA dựng" hết đúng MỘT NỬA.**
   * `⌥←`/`⌥→` (điều hướng Chương) nay CÓ THÂN, xem hai command `import.preview.chapter_*`
   * ngay dưới sáu command Story 6.9. `⌥W` (bộ lọc "cần xem") VẪN CHƯA dựng — thuộc Story 6.10,
   * ngoài phạm vi story này (§Never: "không dựng bộ lọc 'cần xem'").
   */
  target.register({
    id: 'import.preview.open_picker',
    labelKey: 'command.import.preview.open_picker',
    keys: ['E'],
    pointer: { kind: 'gesture', reason: 'Thay cho bấm dòng Bảng mã để mở tại chỗ.' },
    run: () => {
      if (deps.openImportPreviewCandidatePicker === undefined) {
        return portMissing('import.preview.open_picker', 'openImportPreviewCandidatePicker')
      }
      deps.openImportPreviewCandidatePicker()
    },
  })
  target.register({
    id: 'import.preview.confirm',
    labelKey: 'command.import.preview.confirm',
    // ⚠️ KHÔNG `Mod+Enter` — đã thuộc `editor.confirm_segment` (kiểm tra thật của
    // `commandRegistry.register()` ném khi hai command giành một hợp âm). Lớp phủ này là
    // MODAL (Editor không thể có tiêu điểm đồng thời), nhưng `installCommands()` đăng ký
    // TOÀN BỘ command một lần, không theo ngữ cảnh — nên hợp âm vẫn phải DUY NHẤT toàn cục.
    keys: ['Mod+Alt+Enter'],
    run: () => {
      if (deps.confirmImportPreview === undefined) {
        return portMissing('import.preview.confirm', 'confirmImportPreview')
      }
      deps.confirmImportPreview()
    },
  })
  target.register({
    id: 'import.preview.cancel',
    labelKey: 'command.import.preview.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelImportPreview === undefined) {
        return portMissing('import.preview.cancel', 'cancelImportPreview')
      }
      deps.cancelImportPreview()
    },
  })
  target.register({
    id: 'import.preview.cancel_image_download',
    labelKey: 'command.import.preview.cancel_image_download',
    keys: undefined,
    run: () => {
      if (deps.cancelImportPreviewImageDownload === undefined) {
        return portMissing('import.preview.cancel_image_download', 'cancelImportPreviewImageDownload')
      }
      deps.cancelImportPreviewImageDownload()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 6.16 — NHẬP TÀI LIỆU SONG NGỮ HAI CỘT (FR115)
   * ═══════════════════════════════════════════════════════════════════════════════
   * Ba lệnh — xác nhận, huỷ, đảo cột. Đổi cột NGUỒN/ĐÍCH riêng lẻ và bật/tắt tiêu đề đi qua
   * `<select>`/`<input type="checkbox">` + `@change` trong `BilingualImportPreviewOverlay.vue`
   * (Kiểm A của `check:commands` chỉ canh `@click`) — cùng tiền lệ mẫu phân tách Chương của
   * `ImportPreviewOverlay.vue`. Chỉ nút ĐẢO VAI (một `@click`) cần một lệnh riêng.
   */
  target.register({
    id: 'import.preview.bilingual_confirm',
    labelKey: 'command.import.preview.bilingual_confirm',
    keys: undefined,
    run: () => {
      if (deps.confirmBilingualImportPreview === undefined) {
        return portMissing('import.preview.bilingual_confirm', 'confirmBilingualImportPreview')
      }
      deps.confirmBilingualImportPreview()
    },
  })
  target.register({
    id: 'import.preview.bilingual_confirm_unlinked',
    labelKey: 'command.import.preview.bilingual_confirm_unlinked',
    keys: undefined,
    run: () => {
      if (deps.confirmBilingualImportUnlinked === undefined) {
        return portMissing('import.preview.bilingual_confirm_unlinked', 'confirmBilingualImportUnlinked')
      }
      deps.confirmBilingualImportUnlinked()
    },
  })
  target.register({
    id: 'import.preview.bilingual_focus_mismatch',
    labelKey: 'command.import.preview.bilingual_focus_mismatch',
    keys: undefined,
    run: () => {
      if (deps.focusFirstBilingualMismatch === undefined) {
        return portMissing('import.preview.bilingual_focus_mismatch', 'focusFirstBilingualMismatch')
      }
      deps.focusFirstBilingualMismatch()
    },
  })
  target.register({
    id: 'import.preview.bilingual_cancel',
    labelKey: 'command.import.preview.bilingual_cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelBilingualImportPreview === undefined) {
        return portMissing('import.preview.bilingual_cancel', 'cancelBilingualImportPreview')
      }
      deps.cancelBilingualImportPreview()
    },
  })
  target.register({
    id: 'import.preview.bilingual_chapter_filter_toggle',
    labelKey: 'command.import.preview.bilingual_chapter_filter_toggle',
    keys: undefined,
    run: () => {
      if (deps.toggleBilingualImportPreviewChapterFilter === undefined) {
        return portMissing(
          'import.preview.bilingual_chapter_filter_toggle',
          'toggleBilingualImportPreviewChapterFilter',
        )
      }
      deps.toggleBilingualImportPreviewChapterFilter()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 6.17 — KHỚP CÂU TRONG TỪNG CẶP HÀNG LỆCH, TRƯỚC KHI GHI (FR116)
   * ═══════════════════════════════════════════════════════════════════════════════
   * Bảy lệnh, tất cả `keys: undefined` — cùng khuôn sáu lệnh Story 6.9 ngay dưới: một hợp âm
   * toàn cục là không an toàn (`isTypingZone` không phủ `<button>`), nên `BilingualImportPreviewOverlay.vue`
   * gắn một handler DOM cục bộ trên scrim và `dispatch()` từng id này.
   */
  target.register({
    id: 'import.preview.bilingual_next_mismatch',
    labelKey: 'command.import.preview.bilingual_next_mismatch',
    keys: undefined,
    run: () => {
      if (deps.moveToNextBilingualMismatch === undefined) {
        return portMissing('import.preview.bilingual_next_mismatch', 'moveToNextBilingualMismatch')
      }
      deps.moveToNextBilingualMismatch()
    },
  })
  target.register({
    id: 'import.preview.bilingual_previous_mismatch',
    labelKey: 'command.import.preview.bilingual_previous_mismatch',
    keys: undefined,
    run: () => {
      if (deps.moveToPreviousBilingualMismatch === undefined) {
        return portMissing('import.preview.bilingual_previous_mismatch', 'moveToPreviousBilingualMismatch')
      }
      deps.moveToPreviousBilingualMismatch()
    },
  })
  target.register({
    id: 'import.preview.bilingual_caret_left',
    labelKey: 'command.import.preview.bilingual_caret_left',
    pointer: { kind: 'aim', reason: 'Bước caret trên dòng đích mà chuột nhắm thẳng được từng điểm cắt.', at: 'src/BilingualImportPreviewOverlay.vue' },
    keys: undefined,
    run: () => {
      if (deps.moveBilingualCaretLeft === undefined) {
        return portMissing('import.preview.bilingual_caret_left', 'moveBilingualCaretLeft')
      }
      deps.moveBilingualCaretLeft()
    },
  })
  target.register({
    id: 'import.preview.bilingual_caret_right',
    labelKey: 'command.import.preview.bilingual_caret_right',
    pointer: { kind: 'aim', reason: 'Bước caret trên dòng đích mà chuột nhắm thẳng được từng điểm cắt.', at: 'src/BilingualImportPreviewOverlay.vue' },
    keys: undefined,
    run: () => {
      if (deps.moveBilingualCaretRight === undefined) {
        return portMissing('import.preview.bilingual_caret_right', 'moveBilingualCaretRight')
      }
      deps.moveBilingualCaretRight()
    },
  })
  target.register({
    id: 'import.preview.bilingual_toggle_cut',
    labelKey: 'command.import.preview.bilingual_toggle_cut',
    keys: undefined,
    run: () => {
      if (deps.toggleBilingualCutAtCaret === undefined) {
        return portMissing('import.preview.bilingual_toggle_cut', 'toggleBilingualCutAtCaret')
      }
      deps.toggleBilingualCutAtCaret()
    },
  })
  target.register({
    id: 'import.preview.bilingual_accept_all_proposals',
    labelKey: 'command.import.preview.bilingual_accept_all_proposals',
    keys: undefined,
    run: () => {
      if (deps.acceptAllBilingualProposals === undefined) {
        return portMissing('import.preview.bilingual_accept_all_proposals', 'acceptAllBilingualProposals')
      }
      deps.acceptAllBilingualProposals()
    },
  })
  target.register({
    id: 'import.preview.bilingual_toggle_untranslated',
    labelKey: 'command.import.preview.bilingual_toggle_untranslated',
    keys: undefined,
    run: () => {
      if (deps.toggleAimedBilingualUntranslated === undefined) {
        return portMissing('import.preview.bilingual_toggle_untranslated', 'toggleAimedBilingualUntranslated')
      }
      deps.toggleAimedBilingualUntranslated()
    },
  })
  target.register({
    id: 'import.preview.bilingual_toggle_dropped',
    labelKey: 'command.import.preview.bilingual_toggle_dropped',
    keys: undefined,
    run: () => {
      if (deps.toggleAimedBilingualDropped === undefined) {
        return portMissing('import.preview.bilingual_toggle_dropped', 'toggleAimedBilingualDropped')
      }
      deps.toggleAimedBilingualDropped()
    },
  })
  target.register({
    id: 'import.preview.bilingual_skip_row',
    labelKey: 'command.import.preview.bilingual_skip_row',
    keys: undefined,
    run: () => {
      if (deps.skipActiveBilingualRow === undefined) {
        return portMissing('import.preview.bilingual_skip_row', 'skipActiveBilingualRow')
      }
      deps.skipActiveBilingualRow()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 6.9 — SỬA RANH GIỚI BÓC BẰNG BÀN PHÍM (FR123)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * Cả sáu `keys: undefined` — KHÔNG một hợp âm trần toàn cục (đo 2026-09-07,
   * `keys.ts:510-513`: một hợp âm không mang `⌘`/`Ctrl` chỉ bị nuốt khi tiêu điểm ở vùng gõ,
   * và `isTypingZone` KHÔNG phủ `<button>` — một `Space` trần sẽ `preventDefault()` MỌI nút
   * của cả ứng dụng). `ImportPreviewOverlay.vue` gắn một handler DOM CỤC BỘ trên scrim (khuôn
   * `GlossaryQueueOverlay.vue::onKeydown`/`GlossaryManageOverlay.vue::onKeydown`) rồi gọi
   * `dispatch('<id>')` — command vẫn đăng ký ở đây (thoả AC "mọi phím là command", `check:commands`
   * liệt được nó trong màn phím tắt), chỉ KHÔNG có `keys[]` để `attachKeymap` bắt toàn cục.
   */
  target.register({
    id: 'import.preview.block_next',
    labelKey: 'command.import.preview.block_next',
    pointer: { kind: 'aim', reason: 'Bước con trỏ trên danh sách mà chuột nhắm thẳng được từng khối.', at: 'src/ImportPreviewOverlay.vue' },
    keys: undefined,
    run: () => {
      if (deps.nextImportPreviewBlock === undefined) {
        return portMissing('import.preview.block_next', 'nextImportPreviewBlock')
      }
      deps.nextImportPreviewBlock()
    },
  })
  target.register({
    id: 'import.preview.block_prev',
    labelKey: 'command.import.preview.block_prev',
    pointer: { kind: 'aim', reason: 'Bước con trỏ trên danh sách mà chuột nhắm thẳng được từng khối.', at: 'src/ImportPreviewOverlay.vue' },
    keys: undefined,
    run: () => {
      if (deps.prevImportPreviewBlock === undefined) {
        return portMissing('import.preview.block_prev', 'prevImportPreviewBlock')
      }
      deps.prevImportPreviewBlock()
    },
  })
  target.register({
    id: 'import.preview.block_toggle_kept',
    labelKey: 'command.import.preview.block_toggle_kept',
    keys: undefined,
    run: () => {
      if (deps.toggleImportPreviewBlockKept === undefined) {
        return portMissing('import.preview.block_toggle_kept', 'toggleImportPreviewBlockKept')
      }
      deps.toggleImportPreviewBlockKept()
    },
  })
  target.register({
    id: 'import.preview.block_mark_range_start',
    labelKey: 'command.import.preview.block_mark_range_start',
    keys: undefined,
    run: () => {
      if (deps.markImportPreviewBlockRangeStart === undefined) {
        return portMissing('import.preview.block_mark_range_start', 'markImportPreviewBlockRangeStart')
      }
      deps.markImportPreviewBlockRangeStart()
    },
  })
  target.register({
    id: 'import.preview.block_confirm_range',
    labelKey: 'command.import.preview.block_confirm_range',
    keys: undefined,
    run: () => {
      if (deps.confirmImportPreviewBlockRange === undefined) {
        return portMissing('import.preview.block_confirm_range', 'confirmImportPreviewBlockRange')
      }
      deps.confirmImportPreviewBlockRange()
    },
  })
  target.register({
    id: 'import.preview.jump_to_cleanup_rules',
    labelKey: 'command.import.preview.jump_to_cleanup_rules',
    keys: undefined,
    pointer: { kind: 'gesture', reason: 'Thay cho bấm dòng Luật làm sạch để mở tại chỗ.' },
    run: () => {
      if (deps.jumpImportPreviewToCleanupRules === undefined) {
        return portMissing('import.preview.jump_to_cleanup_rules', 'jumpImportPreviewToCleanupRules')
      }
      deps.jumpImportPreviewToCleanupRules()
    },
  })
  target.register({
    id: 'import.preview.quick_translate_visible',
    labelKey: 'command.import.preview.quick_translate_visible',
    keys: undefined,
    run: () => {
      if (deps.translateImportPreviewVisibleBlocks === undefined) {
        return portMissing('import.preview.quick_translate_visible', 'translateImportPreviewVisibleBlocks')
      }
      deps.translateImportPreviewVisibleBlocks()
    },
  })
  target.register({
    id: 'import.preview.quick_translate_block',
    labelKey: 'command.import.preview.quick_translate_block',
    keys: undefined,
    run: () => {
      if (deps.translateImportPreviewFocusedBlock === undefined) {
        return portMissing('import.preview.quick_translate_block', 'translateImportPreviewFocusedBlock')
      }
      deps.translateImportPreviewFocusedBlock()
    },
  })
  target.register({
    id: 'import.preview.quick_retranslate_block',
    labelKey: 'command.import.preview.quick_retranslate_block',
    keys: undefined,
    run: () => {
      if (deps.retranslateImportPreviewFocusedBlock === undefined) {
        return portMissing('import.preview.quick_retranslate_block', 'retranslateImportPreviewFocusedBlock')
      }
      deps.retranslateImportPreviewFocusedBlock()
    },
  })
  target.register({
    id: 'import.preview.quick_translate_cancel',
    labelKey: 'command.import.preview.quick_translate_cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelImportPreviewQuickBatch === undefined) {
        return portMissing('import.preview.quick_translate_cancel', 'cancelImportPreviewQuickBatch')
      }
      deps.cancelImportPreviewQuickBatch()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 6.10a — CON TRỎ *CHƯƠNG ĐANG CHỌN* (`⌥←`/`⌥→`)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * Cả hai `keys: undefined` — cùng lý do sáu command Story 6.9 ngay trên (`⌥` không phải
   * phím bổ trợ CHÍNH, `keys.ts` — hợp âm toàn cục vẫn nuốt phím khi lớp phủ đã đóng).
   * `ImportPreviewOverlay.vue` gắn handler DOM THỨ HAI trên scrim, KHÔNG nới `onTier2Keydown`
   * (nới vị từ chặn `altKey` ở đó sẽ làm `⌥`+`j` rơi vào nhánh `j` — xem doc-comment tại đó).
   */
  target.register({
    id: 'import.preview.chapter_next',
    labelKey: 'command.import.preview.chapter_next',
    keys: undefined,
    run: () => {
      if (deps.nextImportPreviewChapter === undefined) {
        return portMissing('import.preview.chapter_next', 'nextImportPreviewChapter')
      }
      deps.nextImportPreviewChapter()
    },
  })
  target.register({
    id: 'import.preview.chapter_prev',
    labelKey: 'command.import.preview.chapter_prev',
    keys: undefined,
    run: () => {
      if (deps.prevImportPreviewChapter === undefined) {
        return portMissing('import.preview.chapter_prev', 'prevImportPreviewChapter')
      }
      deps.prevImportPreviewChapter()
    },
  })
  target.register({
    id: 'import.preview.chapter_filter_toggle',
    labelKey: 'command.import.preview.chapter_filter_toggle',
    keys: undefined,
    run: () => {
      if (deps.toggleImportPreviewChapterFilter === undefined) {
        return portMissing('import.preview.chapter_filter_toggle', 'toggleImportPreviewChapterFilter')
      }
      deps.toggleImportPreviewChapterFilter()
    },
  })
}
