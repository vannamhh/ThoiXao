import { portMissing } from '../deps.ts'
import type { CommandDeps } from '../deps.ts'
import type { Registry } from '../registry.ts'

export function registerReading(target: Registry, deps: CommandDeps): void {
  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 5.11 — "CHẾ ĐỘ ĐỌC: TYPOGRAPHY VÀ BỐ CỤC ĐỌC DÀI" (FR11)
   * ═══════════════════════════════════════════════════════════════════════════════
   * Sáu phím TRẦN (`B` · `1` · `2` · `3` · `D` cộng hợp âm `Mod+L`) — UX-DR46. `keys.ts`
   * đã có luật vùng gõ (`isTypingZone`) chặn chúng trong mọi `INPUT`/`TEXTAREA`/`SELECT`/
   * `contenteditable`, và phím TRẦN là TOÀN ỨNG DỤNG (không phạm vi theo chế độ — xem
   * §Design Notes "Phím trần là TOÀN ỨNG DỤNG" của story).
   */
  target.register({
    id: 'reading.toggle_bilingual',
    labelKey: 'command.reading.toggle_bilingual',
    keys: ['B'],
    run: () => {
      if (deps.toggleReadingBilingual === undefined) return portMissing('reading.toggle_bilingual', 'toggleReadingBilingual')
      deps.toggleReadingBilingual()
    },
  })
  target.register({
    id: 'reading.level_airy',
    labelKey: 'command.reading.level_airy',
    keys: ['1'],
    run: () => {
      if (deps.setReadingLevelAiry === undefined) return portMissing('reading.level_airy', 'setReadingLevelAiry')
      deps.setReadingLevelAiry()
    },
  })
  target.register({
    id: 'reading.level_balanced',
    labelKey: 'command.reading.level_balanced',
    keys: ['2'],
    run: () => {
      if (deps.setReadingLevelBalanced === undefined) {
        return portMissing('reading.level_balanced', 'setReadingLevelBalanced')
      }
      deps.setReadingLevelBalanced()
    },
  })
  target.register({
    id: 'reading.level_dense',
    labelKey: 'command.reading.level_dense',
    keys: ['3'],
    run: () => {
      if (deps.setReadingLevelDense === undefined) return portMissing('reading.level_dense', 'setReadingLevelDense')
      deps.setReadingLevelDense()
    },
  })
  target.register({
    id: 'reading.font_smaller',
    labelKey: 'command.reading.font_smaller',
    keys: undefined,
    run: () => {
      if (deps.readingFontSmaller === undefined) return portMissing('reading.font_smaller', 'readingFontSmaller')
      deps.readingFontSmaller()
    },
  })
  target.register({
    id: 'reading.font_default',
    labelKey: 'command.reading.font_default',
    keys: undefined,
    run: () => {
      if (deps.readingFontDefault === undefined) return portMissing('reading.font_default', 'readingFontDefault')
      deps.readingFontDefault()
    },
  })
  target.register({
    id: 'reading.font_larger',
    labelKey: 'command.reading.font_larger',
    keys: undefined,
    run: () => {
      if (deps.readingFontLarger === undefined) return portMissing('reading.font_larger', 'readingFontLarger')
      deps.readingFontLarger()
    },
  })
  target.register({
    id: 'reading.line_tighter',
    labelKey: 'command.reading.line_tighter',
    keys: undefined,
    run: () => {
      if (deps.readingLineTighter === undefined) return portMissing('reading.line_tighter', 'readingLineTighter')
      deps.readingLineTighter()
    },
  })
  target.register({
    id: 'reading.line_default',
    labelKey: 'command.reading.line_default',
    keys: undefined,
    run: () => {
      if (deps.readingLineDefault === undefined) return portMissing('reading.line_default', 'readingLineDefault')
      deps.readingLineDefault()
    },
  })
  target.register({
    id: 'reading.line_looser',
    labelKey: 'command.reading.line_looser',
    keys: undefined,
    run: () => {
      if (deps.readingLineLooser === undefined) return portMissing('reading.line_looser', 'readingLineLooser')
      deps.readingLineLooser()
    },
  })
  target.register({
    id: 'reading.toggle_theme',
    labelKey: 'command.reading.toggle_theme',
    keys: ['D'],
    run: () => {
      if (deps.toggleReadingTheme === undefined) return portMissing('reading.toggle_theme', 'toggleReadingTheme')
      deps.toggleReadingTheme()
    },
  })
  target.register({
    id: 'reading.toc',
    labelKey: 'command.reading.toc',
    keys: ['Mod+L'],
    run: () => {
      if (deps.openReadingToc === undefined) return portMissing('reading.toc', 'openReadingToc')
      deps.openReadingToc()
    },
  })
  target.register({
    id: 'reading.toc_next',
    labelKey: 'command.reading.toc_next',
    keys: undefined,
    run: () => {
      if (deps.nextReadingTocChapter === undefined) return portMissing('reading.toc_next', 'nextReadingTocChapter')
      deps.nextReadingTocChapter()
    },
  })
  target.register({
    id: 'reading.toc_prev',
    labelKey: 'command.reading.toc_prev',
    keys: undefined,
    run: () => {
      if (deps.prevReadingTocChapter === undefined) return portMissing('reading.toc_prev', 'prevReadingTocChapter')
      deps.prevReadingTocChapter()
    },
  })
  target.register({
    id: 'reading.toc_open',
    labelKey: 'command.reading.toc_open',
    keys: undefined,
    run: () => {
      if (deps.openCurrentReadingTocChapter === undefined) {
        return portMissing('reading.toc_open', 'openCurrentReadingTocChapter')
      }
      deps.openCurrentReadingTocChapter()
    },
  })
  target.register({
    id: 'reading.toc_close',
    labelKey: 'command.reading.toc_close',
    keys: undefined,
    run: () => {
      if (deps.closeReadingToc === undefined) return portMissing('reading.toc_close', 'closeReadingToc')
      deps.closeReadingToc()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 5.12 — "CHẾ ĐỘ ĐỌC CHỈ ĐỌC PHẦN ĐÃ XONG" (FR120)
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 **0 hợp âm mặc định.** Mockup vẽ `↵` trên nút *Dịch tiếp*, nhưng AC không đòi một
   * hợp âm nào — đòi *"một đường sang Workspace"*, và `<button>` + `Tab`/`Enter` đã đủ
   * theo NFR17. `registry.ts` không có khái niệm "hợp âm chỉ sống trong một chế độ" — một
   * `Enter` TRẦN đăng ký toàn ứng dụng sẽ bắn cả ở Library (nơi `Enter` là cử chỉ tự nhiên
   * để mở Tác phẩm đang chọn). Vế `↵` thành món nợ có chủ Ice, cùng hạng `⌘,` của Story
   * 5.11 (xem §Design Notes).
   */
  target.register({
    id: 'reading.continue_in_workspace',
    labelKey: 'command.reading.continue_in_workspace',
    keys: undefined,
    run: () => {
      if (deps.continueFromReadingFrontier === undefined) {
        return portMissing('reading.continue_in_workspace', 'continueFromReadingFrontier')
      }
      deps.continueFromReadingFrontier()
    },
  })

  /** Story 5.13 — `M` chỉ đánh dấu; Enter chỉ sống cục bộ trong `ReadingMode.vue`. */
  target.register({
    id: 'reading.mark_aimed',
    labelKey: 'command.reading.mark_aimed',
    keys: ['M'],
    run: () => {
      if (deps.markAimedReadingSegment === undefined) return portMissing('reading.mark_aimed', 'markAimedReadingSegment')
      deps.markAimedReadingSegment()
    },
  })
  target.register({
    id: 'reading.open_aimed',
    labelKey: 'command.reading.open_aimed',
    keys: undefined,
    run: () => {
      if (deps.openAimedReadingSegment === undefined) return portMissing('reading.open_aimed', 'openAimedReadingSegment')
      deps.openAimedReadingSegment()
    },
  })
  target.register({
    id: 'reading.open_untranslated',
    labelKey: 'command.reading.open_untranslated',
    keys: undefined,
    run: () => {
      if (deps.openUntranslatedReadingBlock === undefined) return portMissing('reading.open_untranslated', 'openUntranslatedReadingBlock')
      deps.openUntranslatedReadingBlock()
    },
  })
  target.register({
    id: 'reading.export_chapter',
    labelKey: 'command.reading.export_chapter',
    keys: undefined,
    run: () => {
      if (deps.openExportForReadingChapter === undefined) {
        return portMissing('reading.export_chapter', 'openExportForReadingChapter')
      }
      deps.openExportForReadingChapter()
    },
  })
  target.register({
    id: 'reading.marks',
    labelKey: 'command.reading.marks',
    keys: undefined,
    run: () => {
      if (deps.openReadingMarks === undefined) return portMissing('reading.marks', 'openReadingMarks')
      deps.openReadingMarks()
    },
  })
  target.register({
    id: 'reading.marks_close',
    labelKey: 'command.reading.marks_close',
    keys: undefined,
    run: () => {
      if (deps.closeReadingMarks === undefined) return portMissing('reading.marks_close', 'closeReadingMarks')
      deps.closeReadingMarks()
    },
  })
  target.register({
    id: 'reading.marks_panel_close',
    labelKey: 'command.reading.marks_panel_close',
    keys: undefined,
    run: () => {
      if (deps.closeReadingMarksPanel === undefined) return portMissing('reading.marks_panel_close', 'closeReadingMarksPanel')
      deps.closeReadingMarksPanel()
    },
  })
  for (const [id, labelKey, port] of [
    ['reading.marks_next', 'command.reading.marks_next', 'nextReadingMark'],
    ['reading.marks_prev', 'command.reading.marks_prev', 'prevReadingMark'],
  ] as const) {
    target.register({
      id,
      labelKey,
      pointer: {
        kind: 'aim',
        reason: 'Bước con trỏ trên danh sách mà chuột nhắm thẳng được từng mục.',
        at: 'src/modes/ReadingMarksList.vue',
      },
      keys: undefined,
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }
  for (const [id, labelKey, port] of [
    ['reading.marks_open', 'command.reading.marks_open', 'openCurrentReadingMark'],
    ['reading.marks_unmark', 'command.reading.marks_unmark', 'unmarkCurrentReadingMark'],
    ['reading.marks_clear', 'command.reading.marks_clear', 'clearAllReadingMarks'],
    ['reading.marks_clear_cancel', 'command.reading.marks_clear_cancel', 'cancelReadingMarksClear'],
    ['reading.marks_walk', 'command.reading.marks_walk', 'walkReadingMarks'],
    ['reading.marks_walk_next', 'command.reading.marks_walk_next', 'walkNextReadingMark'],
    ['reading.work_start', 'command.reading.work_start', 'openReadingWorkStart'],
  ] as const) {
    target.register({
      id,
      labelKey,
      keys: undefined,
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }

  // Double-click on a bilingual source note: the lookup itself still goes through
  // `lookup.lookup_selection`, so history, pins and enabled sources share the Workspace path.
  target.register({
    id: 'reading.lookup_open',
    labelKey: 'command.reading.lookup_open',
    keys: undefined,
    run: () => {
      if (deps.openReadingLookup === undefined) return portMissing('reading.lookup_open', 'openReadingLookup')
      if (!deps.openReadingLookup()) return
      target.dispatch('lookup.lookup_selection')
    },
  })
  target.register({
    id: 'reading.lookup_close',
    labelKey: 'command.reading.lookup_close',
    pointer: {
      kind: 'auto',
      reason: 'App tự đóng khi bấm chuột (mousedown) ra ngoài popup.',
      at: 'src/modes/ReadingLookupPopup.vue',
    },
    keys: undefined,
    run: () => {
      if (deps.closeReadingLookup === undefined) return portMissing('reading.lookup_close', 'closeReadingLookup')
      deps.closeReadingLookup()
    },
  })
  for (const [id, labelKey, port] of [
    ['reading.lookup_concordance', 'command.reading.lookup_concordance', 'openReadingLookupConcordance'],
  ] as const) {
    target.register({
      id,
      labelKey,
      keys: undefined,
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }
}
