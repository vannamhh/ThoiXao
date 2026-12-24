import { portMissing } from '../deps.ts'
import type { CommandDeps } from '../deps.ts'
import type { Registry } from '../registry.ts'

export function registerLibraryImport(target: Registry, deps: CommandDeps): void {
  /** The overlay's primary button, one id for every tab; no key here (`Mod+Enter` is handled
   * inside the overlay, which blocks the global chord with `aria-modal`). */
  target.register({
    id: 'library.import.submit',
    labelKey: 'command.library.import.submit',
    keys: undefined,
    run: () => {
      if (deps.submitActiveImportTab === undefined) {
        return portMissing('library.import.submit', 'submitActiveImportTab')
      }
      deps.submitActiveImportTab()
    },
  })
  target.register({
    id: 'library.import.tab_paste',
    labelKey: 'command.library.import.tab_paste',
    keys: undefined,
    run: () => {
      if (deps.selectImportTab === undefined) return portMissing('library.import.tab_paste', 'selectImportTab')
      deps.selectImportTab('paste')
    },
  })
  target.register({
    id: 'library.import.tab_files',
    labelKey: 'command.library.import.tab_files',
    keys: undefined,
    run: () => {
      if (deps.selectImportTab === undefined) return portMissing('library.import.tab_files', 'selectImportTab')
      deps.selectImportTab('files')
    },
  })
  target.register({
    id: 'library.import.tab_urls',
    labelKey: 'command.library.import.tab_urls',
    keys: undefined,
    run: () => {
      if (deps.selectImportTab === undefined) return portMissing('library.import.tab_urls', 'selectImportTab')
      deps.selectImportTab('urls')
    },
  })
  target.register({
    id: 'library.import.open_paste',
    labelKey: 'command.library.import.open_paste',
    keys: undefined,
    run: () => {
      if (deps.openLibraryImportOnTab === undefined) return portMissing('library.import.open_paste', 'openLibraryImportOnTab')
      deps.openLibraryImportOnTab('paste')
    },
  })
  target.register({
    id: 'library.import.open_files',
    labelKey: 'command.library.import.open_files',
    keys: undefined,
    run: () => {
      if (deps.openLibraryImportOnTab === undefined) return portMissing('library.import.open_files', 'openLibraryImportOnTab')
      deps.openLibraryImportOnTab('files')
    },
  })
  target.register({
    id: 'library.import.pick_files',
    labelKey: 'command.library.import.pick_files',
    keys: undefined,
    run: () => {
      if (deps.pickImportFiles === undefined) return portMissing('library.import.pick_files', 'pickImportFiles')
      deps.pickImportFiles()
    },
  })
  target.register({
    id: 'library.import.file_remove',
    labelKey: 'command.library.import.file_remove',
    keys: undefined,
    run: () => {
      if (deps.removeAimedImportFile === undefined) {
        return portMissing('library.import.file_remove', 'removeAimedImportFile')
      }
      deps.removeAimedImportFile()
    },
  })
  target.register({
    id: 'library.import.open',
    labelKey: 'command.library.import.open',
    keys: ['Mod+N'],
    run: () => {
      if (deps.openLibraryImportForm === undefined) return portMissing('library.import.open', 'openLibraryImportForm')
      deps.openLibraryImportForm()
    },
  })
  target.register({
    id: 'library.add_chapters',
    labelKey: 'command.library.add_chapters',
    keys: undefined,
    run: () => {
      if (deps.openLibraryImportToAddChapters === undefined) {
        return portMissing('library.add_chapters', 'openLibraryImportToAddChapters')
      }
      deps.openLibraryImportToAddChapters()
    },
  })
  target.register({
    id: 'library.import.close',
    labelKey: 'command.library.import.close',
    keys: undefined,
    run: () => {
      if (deps.closeLibraryImportForm === undefined) return portMissing('library.import.close', 'closeLibraryImportForm')
      deps.closeLibraryImportForm()
    },
  })
}

export function registerLibrary(target: Registry, deps: CommandDeps): void {
  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 5.3 — "QUÉT LẠI THƯ MỤC" (FR99)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `library.rescan` là điểm vào có phím mặc định — `Mod+Alt+K` (họ `Mod+Alt+…` đã dùng cho
   * `glossary.manage.open`/`…add_term`/`…settings.open`/`…confirm.focus`/`…queue.open`).
   * ⚠️ `Mod+Alt+R` đã thuộc `editor.restore_segment` (Story 2.5c) — đo 2026-08-27:
   * `grep -oE "Mod\+Alt\+[A-Za-z0-9]+"` trên tệp này cho `Mod+Alt+K` = 0, còn trống; `R` đã
   * chiếm (`installCommands()` ném khi đăng ký nếu dùng lại nó, thấy bằng chạy thật
   * `npm run check:commands`).
   *
   * Bốn lệnh còn lại giữ 0 hợp âm mặc định, cùng chủ ý `glossary.manage.next`/`…prev`/
   * `…edit`/…: nút bấm và mũi tên xử lý bằng `dispatch('<id>')` từ `.vue`, không gọi thẳng
   * (§Always của spec: "phím tắt và Auto-Lookup phát cùng một dispatch, không gọi thẳng
   * hàm" — cùng luật áp cho mọi lối vào của một thao tác).
   */
  target.register({
    id: 'library.rescan',
    labelKey: 'command.library.rescan',
    keys: ['Mod+Alt+K'],
    run: () => {
      if (deps.rescanLibraryFolder === undefined) return portMissing('library.rescan', 'rescanLibraryFolder')
      deps.rescanLibraryFolder()
    },
  })
  target.register({
    id: 'library.choose_root',
    labelKey: 'command.library.choose_root',
    keys: undefined,
    run: () => {
      if (deps.chooseLibraryRootFolder === undefined) {
        return portMissing('library.choose_root', 'chooseLibraryRootFolder')
      }
      deps.chooseLibraryRootFolder()
    },
  })
  target.register({
    id: 'library.forget_orphan',
    labelKey: 'command.library.forget_orphan',
    keys: undefined,
    run: () => {
      if (deps.forgetCurrentLibraryOrphan === undefined) {
        return portMissing('library.forget_orphan', 'forgetCurrentLibraryOrphan')
      }
      deps.forgetCurrentLibraryOrphan()
    },
  })
  target.register({
    id: 'library.relocate_orphan',
    labelKey: 'command.library.relocate_orphan',
    keys: undefined,
    run: () => {
      if (deps.relocateCurrentLibraryOrphan === undefined) {
        return portMissing('library.relocate_orphan', 'relocateCurrentLibraryOrphan')
      }
      deps.relocateCurrentLibraryOrphan()
    },
  })
  target.register({
    id: 'library.rebuild_index',
    labelKey: 'command.library.rebuild_index',
    keys: undefined,
    run: () => {
      if (deps.rebuildLibraryIndexFolder === undefined) {
        return portMissing('library.rebuild_index', 'rebuildLibraryIndexFolder')
      }
      deps.rebuildLibraryIndexFolder()
    },
  })
  target.register({
    id: 'library.open_work_folder',
    labelKey: 'command.library.open_work_folder',
    keys: undefined,
    run: () => {
      if (deps.openCurrentLibraryWorkFolder === undefined) {
        return portMissing('library.open_work_folder', 'openCurrentLibraryWorkFolder')
      }
      deps.openCurrentLibraryWorkFolder()
    },
  })
  target.register({
    id: 'library.work_delete.begin',
    labelKey: 'command.library.work_delete.begin',
    keys: undefined,
    run: () => {
      if (deps.beginLibraryWorkDelete === undefined) return portMissing('library.work_delete.begin', 'beginLibraryWorkDelete')
      deps.beginLibraryWorkDelete()
    },
  })
  target.register({
    id: 'library.work_delete.confirm',
    labelKey: 'command.library.work_delete.confirm',
    keys: undefined,
    run: () => {
      if (deps.confirmLibraryWorkDelete === undefined) return portMissing('library.work_delete.confirm', 'confirmLibraryWorkDelete')
      deps.confirmLibraryWorkDelete()
    },
  })
  target.register({
    id: 'library.work_delete.cancel',
    labelKey: 'command.library.work_delete.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelLibraryWorkDelete === undefined) return portMissing('library.work_delete.cancel', 'cancelLibraryWorkDelete')
      deps.cancelLibraryWorkDelete()
    },
  })
  target.register({
    id: 'library.orphan_next',
    labelKey: 'command.library.orphan_next',
    keys: undefined,
    run: () => {
      if (deps.nextLibraryOrphan === undefined) return portMissing('library.orphan_next', 'nextLibraryOrphan')
      deps.nextLibraryOrphan()
    },
  })
  target.register({
    id: 'library.orphan_prev',
    labelKey: 'command.library.orphan_prev',
    keys: undefined,
    run: () => {
      if (deps.prevLibraryOrphan === undefined) return portMissing('library.orphan_prev', 'prevLibraryOrphan')
      deps.prevLibraryOrphan()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 5.4 — "BỐN TRẠNG THÁI VÒNG ĐỜI" (FR5/FR6)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `library.list_works` là điểm vào có phím mặc định — `Mod+Alt+W` (mnemonic "Works").
   * ⚠️ Đo 2026-08-27: `grep -oE "Mod\+Alt\+[A-Za-z0-9]+"` trên tệp này cho `Mod+Alt+W` = 0,
   * còn trống.
   *
   * Tám lệnh còn lại giữ 0 hợp âm mặc định, cùng chủ ý các nút lọc/vòng đời khác của kho:
   * bấm/gõ qua `dispatch('<id>')` từ `.vue`, không gọi thẳng.
   */
  target.register({
    id: 'library.list_works',
    labelKey: 'command.library.list_works',
    pointer: { kind: 'via', reason: 'Tab Thư viện nạp lại danh sách Tác phẩm.', via: 'mode.library' },
    keys: ['Mod+Alt+W'],
    run: () => {
      if (deps.loadLibraryWorks === undefined) return portMissing('library.list_works', 'loadLibraryWorks')
      deps.loadLibraryWorks()
    },
  })
  target.register({
    id: 'library.filter_not_started',
    labelKey: 'command.library.filter_not_started',
    keys: undefined,
    run: () => {
      if (deps.toggleLibraryFilterNotStarted === undefined) {
        return portMissing('library.filter_not_started', 'toggleLibraryFilterNotStarted')
      }
      deps.toggleLibraryFilterNotStarted()
    },
  })
  target.register({
    id: 'library.filter_in_progress',
    labelKey: 'command.library.filter_in_progress',
    keys: undefined,
    run: () => {
      if (deps.toggleLibraryFilterInProgress === undefined) {
        return portMissing('library.filter_in_progress', 'toggleLibraryFilterInProgress')
      }
      deps.toggleLibraryFilterInProgress()
    },
  })
  target.register({
    id: 'library.filter_paused',
    labelKey: 'command.library.filter_paused',
    keys: undefined,
    run: () => {
      if (deps.toggleLibraryFilterPaused === undefined) {
        return portMissing('library.filter_paused', 'toggleLibraryFilterPaused')
      }
      deps.toggleLibraryFilterPaused()
    },
  })
  target.register({
    id: 'library.filter_done',
    labelKey: 'command.library.filter_done',
    keys: undefined,
    run: () => {
      if (deps.toggleLibraryFilterDone === undefined) {
        return portMissing('library.filter_done', 'toggleLibraryFilterDone')
      }
      deps.toggleLibraryFilterDone()
    },
  })
  target.register({
    id: 'library.filter_clear',
    labelKey: 'command.library.filter_clear',
    keys: undefined,
    run: () => {
      if (deps.clearLibraryFilter === undefined) return portMissing('library.filter_clear', 'clearLibraryFilter')
      deps.clearLibraryFilter()
    },
  })
  // Story 5.6 — con trỏ lưới Tác phẩm (AC7). Chép ĐÚNG khuôn `library.orphan_next`/
  // `orphan_prev` ở trên: 0 hợp âm mặc định, bấm/gõ qua `dispatch('<id>')` từ hai nút thật
  // (`‹`/`›`) trong `LibraryMode.vue`.
  target.register({
    id: 'library.work_next',
    labelKey: 'command.library.work_next',
    pointer: { kind: 'aim', reason: 'Bước con trỏ trên danh sách mà chuột nhắm thẳng được từng mục.', at: 'src/modes/LibraryMode.vue' },
    keys: undefined,
    run: () => {
      if (deps.nextLibraryWork === undefined) return portMissing('library.work_next', 'nextLibraryWork')
      deps.nextLibraryWork()
    },
  })
  target.register({
    id: 'library.work_prev',
    labelKey: 'command.library.work_prev',
    pointer: { kind: 'aim', reason: 'Bước con trỏ trên danh sách mà chuột nhắm thẳng được từng mục.', at: 'src/modes/LibraryMode.vue' },
    keys: undefined,
    run: () => {
      if (deps.prevLibraryWork === undefined) return portMissing('library.work_prev', 'prevLibraryWork')
      deps.prevLibraryWork()
    },
  })
  // Story 5.7 — mở lại một `.atproj` đã có trên đĩa (FR12). Nút "Mở Tác phẩm" của mỗi ô lưới,
  // cùng khuôn `library.forget_orphan`: thao tác trên Tác phẩm ĐANG CHỌN, không tham số.
  target.register({
    id: 'library.open_work',
    labelKey: 'command.library.open_work',
    keys: undefined,
    run: () => {
      if (deps.openCurrentLibraryWork === undefined) {
        return portMissing('library.open_work', 'openCurrentLibraryWork')
      }
      deps.openCurrentLibraryWork()
    },
  })
  target.register({
    id: 'library.open_work_reviewer_import',
    labelKey: 'command.library.open_work_reviewer_import',
    keys: undefined,
    run: () => {
      if (deps.openCurrentLibraryWorkThenReviewerImport === undefined) {
        return portMissing('library.open_work_reviewer_import', 'openCurrentLibraryWorkThenReviewerImport')
      }
      deps.openCurrentLibraryWorkThenReviewerImport()
    },
  })
  target.register({
    id: 'library.continue_translation',
    labelKey: 'command.library.continue_translation',
    keys: ['Shift+Enter'],
    run: () => {
      if (deps.continueCurrentLibraryTranslation === undefined) {
        return portMissing('library.continue_translation', 'continueCurrentLibraryTranslation')
      }
      deps.continueCurrentLibraryTranslation()
    },
  })
  target.register({
    id: 'library.list_chapters',
    labelKey: 'command.library.list_chapters',
    pointer: { kind: 'via', reason: 'Mở Tác phẩm nạp danh sách Chương.', via: 'library.open_work' },
    keys: undefined,
    run: () => {
      if (deps.loadLibraryChapters === undefined) return portMissing('library.list_chapters', 'loadLibraryChapters')
      deps.loadLibraryChapters()
    },
  })
  target.register({
    id: 'library.chapter_next',
    labelKey: 'command.library.chapter_next',
    pointer: { kind: 'aim', reason: 'Bước con trỏ trên danh sách mà chuột nhắm thẳng được từng mục.', at: 'src/modes/LibraryWorkPage.vue' },
    keys: undefined,
    run: () => {
      if (deps.nextLibraryChapter === undefined) return portMissing('library.chapter_next', 'nextLibraryChapter')
      deps.nextLibraryChapter()
    },
  })
  target.register({
    id: 'library.chapter_prev',
    labelKey: 'command.library.chapter_prev',
    pointer: { kind: 'aim', reason: 'Bước con trỏ trên danh sách mà chuột nhắm thẳng được từng mục.', at: 'src/modes/LibraryWorkPage.vue' },
    keys: undefined,
    run: () => {
      if (deps.prevLibraryChapter === undefined) return portMissing('library.chapter_prev', 'prevLibraryChapter')
      deps.prevLibraryChapter()
    },
  })
  target.register({
    id: 'library.open_chapter',
    labelKey: 'command.library.open_chapter',
    keys: undefined,
    run: () => {
      if (deps.openCurrentLibraryChapter === undefined) {
        return portMissing('library.open_chapter', 'openCurrentLibraryChapter')
      }
      deps.openCurrentLibraryChapter()
    },
  })
  target.register({
    id: 'library.open_chapter_reading',
    labelKey: 'command.library.open_chapter_reading',
    keys: undefined,
    run: () => {
      if (deps.openCurrentLibraryChapterInReading === undefined) {
        return portMissing('library.open_chapter_reading', 'openCurrentLibraryChapterInReading')
      }
      deps.openCurrentLibraryChapterInReading()
    },
  })
  target.register({
    id: 'library.chapter_panel.open',
    labelKey: 'command.library.chapter_panel.open',
    keys: undefined,
    run: () => {
      if (deps.openLibraryChapterPanel === undefined) {
        return portMissing('library.chapter_panel.open', 'openLibraryChapterPanel')
      }
      deps.openLibraryChapterPanel()
    },
  })
  target.register({
    id: 'library.chapter_panel.close',
    labelKey: 'command.library.chapter_panel.close',
    keys: undefined,
    run: () => {
      if (deps.closeLibraryChapterPanel === undefined) {
        return portMissing('library.chapter_panel.close', 'closeLibraryChapterPanel')
      }
      deps.closeLibraryChapterPanel()
    },
  })
  // Story 5.8 — bốn thao tác tổ chức lại Chương (FR15, AD-32). `keys: undefined` cho ba lệnh
  // Library, chép ĐÚNG khuôn `library.work_next` ở trên: bấm/gõ qua `dispatch('<id>')` từ nút
  // thật, không hợp âm mặc định.
  target.register({
    id: 'library.chapter_rename',
    labelKey: 'command.library.chapter_rename',
    keys: undefined,
    run: () => {
      if (deps.renameCurrentLibraryChapter === undefined) {
        return portMissing('library.chapter_rename', 'renameCurrentLibraryChapter')
      }
      deps.renameCurrentLibraryChapter()
    },
  })
  target.register({
    id: 'library.chapter_move_up',
    labelKey: 'command.library.chapter_move_up',
    keys: undefined,
    run: () => {
      if (deps.moveCurrentLibraryChapterUp === undefined) {
        return portMissing('library.chapter_move_up', 'moveCurrentLibraryChapterUp')
      }
      deps.moveCurrentLibraryChapterUp()
    },
  })
  target.register({
    id: 'library.chapter_move_down',
    labelKey: 'command.library.chapter_move_down',
    keys: undefined,
    run: () => {
      if (deps.moveCurrentLibraryChapterDown === undefined) {
        return portMissing('library.chapter_move_down', 'moveCurrentLibraryChapterDown')
      }
      deps.moveCurrentLibraryChapterDown()
    },
  })

  target.register({
    id: 'library.work_page.close',
    labelKey: 'command.library.work_page.close',
    keys: undefined,
    run: () => {
      if (deps.closeLibraryWorkPage === undefined) return portMissing('library.work_page.close', 'closeLibraryWorkPage')
      deps.closeLibraryWorkPage()
    },
  })
  target.register({
    id: 'library.chapter_filter.all',
    labelKey: 'command.library.chapter_filter.all',
    keys: undefined,
    run: () => {
      if (deps.setLibraryChapterFilter === undefined) return portMissing('library.chapter_filter.all', 'setLibraryChapterFilter')
      deps.setLibraryChapterFilter('all')
    },
  })
  target.register({
    id: 'library.chapter_filter.in_progress',
    labelKey: 'command.library.chapter_filter.in_progress',
    keys: undefined,
    run: () => {
      if (deps.setLibraryChapterFilter === undefined) return portMissing('library.chapter_filter.in_progress', 'setLibraryChapterFilter')
      deps.setLibraryChapterFilter('in_progress')
    },
  })
  target.register({
    id: 'library.chapter_filter.paused',
    labelKey: 'command.library.chapter_filter.paused',
    keys: undefined,
    run: () => {
      if (deps.setLibraryChapterFilter === undefined) return portMissing('library.chapter_filter.paused', 'setLibraryChapterFilter')
      deps.setLibraryChapterFilter('paused')
    },
  })
  target.register({
    id: 'library.chapter_filter.done',
    labelKey: 'command.library.chapter_filter.done',
    keys: undefined,
    run: () => {
      if (deps.setLibraryChapterFilter === undefined) return portMissing('library.chapter_filter.done', 'setLibraryChapterFilter')
      deps.setLibraryChapterFilter('done')
    },
  })
  target.register({
    id: 'library.chapter_filter.not_started',
    labelKey: 'command.library.chapter_filter.not_started',
    keys: undefined,
    run: () => {
      if (deps.setLibraryChapterFilter === undefined) return portMissing('library.chapter_filter.not_started', 'setLibraryChapterFilter')
      deps.setLibraryChapterFilter('not_started')
    },
  })
  target.register({
    id: 'library.chapter_group.toggle_not_started',
    labelKey: 'command.library.chapter_group.toggle_not_started',
    keys: undefined,
    run: () => {
      if (deps.toggleLibraryNotStartedGroup === undefined) return portMissing('library.chapter_group.toggle_not_started', 'toggleLibraryNotStartedGroup')
      deps.toggleLibraryNotStartedGroup()
    },
  })
  target.register({
    id: 'library.chapters.clear_selection',
    labelKey: 'command.library.chapters.clear_selection',
    keys: undefined,
    run: () => {
      if (deps.clearLibraryChapterSelection === undefined) return portMissing('library.chapters.clear_selection', 'clearLibraryChapterSelection')
      deps.clearLibraryChapterSelection()
    },
  })
  target.register({
    id: 'library.chapter_rename.begin',
    labelKey: 'command.library.chapter_rename.begin',
    keys: undefined,
    run: () => {
      if (deps.beginLibraryChapterRename === undefined) return portMissing('library.chapter_rename.begin', 'beginLibraryChapterRename')
      deps.beginLibraryChapterRename()
    },
  })
  target.register({
    id: 'library.chapter_rename.cancel',
    labelKey: 'command.library.chapter_rename.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelLibraryChapterRename === undefined) return portMissing('library.chapter_rename.cancel', 'cancelLibraryChapterRename')
      deps.cancelLibraryChapterRename()
    },
  })
  target.register({
    id: 'library.chapters.status_menu',
    labelKey: 'command.library.chapters.status_menu',
    keys: undefined,
    run: () => {
      if (deps.toggleLibraryChapterStatusMenu === undefined) return portMissing('library.chapters.status_menu', 'toggleLibraryChapterStatusMenu')
      deps.toggleLibraryChapterStatusMenu()
    },
  })
  target.register({
    id: 'library.chapters.status_set.in_progress',
    labelKey: 'command.library.chapters.status_set.in_progress',
    keys: undefined,
    run: () => {
      if (deps.setLibrarySelectedChaptersStatus === undefined) return portMissing('library.chapters.status_set.in_progress', 'setLibrarySelectedChaptersStatus')
      deps.setLibrarySelectedChaptersStatus('in_progress')
    },
  })
  target.register({
    id: 'library.chapters.status_set.paused',
    labelKey: 'command.library.chapters.status_set.paused',
    keys: undefined,
    run: () => {
      if (deps.setLibrarySelectedChaptersStatus === undefined) return portMissing('library.chapters.status_set.paused', 'setLibrarySelectedChaptersStatus')
      deps.setLibrarySelectedChaptersStatus('paused')
    },
  })
  target.register({
    id: 'library.chapters.status_set.done',
    labelKey: 'command.library.chapters.status_set.done',
    keys: undefined,
    run: () => {
      if (deps.setLibrarySelectedChaptersStatus === undefined) return portMissing('library.chapters.status_set.done', 'setLibrarySelectedChaptersStatus')
      deps.setLibrarySelectedChaptersStatus('done')
    },
  })
  target.register({
    id: 'library.chapters.status_set.not_started',
    labelKey: 'command.library.chapters.status_set.not_started',
    keys: undefined,
    run: () => {
      if (deps.setLibrarySelectedChaptersStatus === undefined) return portMissing('library.chapters.status_set.not_started', 'setLibrarySelectedChaptersStatus')
      deps.setLibrarySelectedChaptersStatus('not_started')
    },
  })
  target.register({
    id: 'library.chapter_merge.open',
    labelKey: 'command.library.chapter_merge.open',
    keys: undefined,
    run: () => {
      if (deps.openLibraryChapterMerge === undefined) return portMissing('library.chapter_merge.open', 'openLibraryChapterMerge')
      deps.openLibraryChapterMerge()
    },
  })
  target.register({
    id: 'library.chapter_merge.close',
    labelKey: 'command.library.chapter_merge.close',
    keys: undefined,
    run: () => {
      if (deps.closeLibraryChapterMerge === undefined) return portMissing('library.chapter_merge.close', 'closeLibraryChapterMerge')
      deps.closeLibraryChapterMerge()
    },
  })
  target.register({
    id: 'library.chapter_merge.confirm',
    labelKey: 'command.library.chapter_merge.confirm',
    keys: undefined,
    run: () => {
      if (deps.confirmLibraryChapterMerge === undefined) return portMissing('library.chapter_merge.confirm', 'confirmLibraryChapterMerge')
      deps.confirmLibraryChapterMerge()
    },
  })
  target.register({
    id: 'library.chapter_split.open',
    labelKey: 'command.library.chapter_split.open',
    keys: undefined,
    run: () => {
      if (deps.openLibraryChapterSplit === undefined) return portMissing('library.chapter_split.open', 'openLibraryChapterSplit')
      deps.openLibraryChapterSplit()
    },
  })
  target.register({
    id: 'library.chapter_split.close',
    labelKey: 'command.library.chapter_split.close',
    keys: undefined,
    run: () => {
      if (deps.closeLibraryChapterSplit === undefined) return portMissing('library.chapter_split.close', 'closeLibraryChapterSplit')
      deps.closeLibraryChapterSplit()
    },
  })
  target.register({
    id: 'library.chapter_split.confirm',
    labelKey: 'command.library.chapter_split.confirm',
    keys: undefined,
    run: () => {
      if (deps.confirmLibraryChapterSplit === undefined) return portMissing('library.chapter_split.confirm', 'confirmLibraryChapterSplit')
      deps.confirmLibraryChapterSplit()
    },
  })
  target.register({
    id: 'library.chapter_delete.begin',
    labelKey: 'command.library.chapter_delete.begin',
    keys: undefined,
    run: () => {
      if (deps.beginLibraryChapterDelete === undefined) return portMissing('library.chapter_delete.begin', 'beginLibraryChapterDelete')
      deps.beginLibraryChapterDelete()
    },
  })
  target.register({
    id: 'library.chapter_delete.confirm',
    labelKey: 'command.library.chapter_delete.confirm',
    keys: undefined,
    run: () => {
      if (deps.confirmLibraryChapterDelete === undefined) return portMissing('library.chapter_delete.confirm', 'confirmLibraryChapterDelete')
      deps.confirmLibraryChapterDelete()
    },
  })
  target.register({
    id: 'library.chapter_delete.cancel',
    labelKey: 'command.library.chapter_delete.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelLibraryChapterDelete === undefined) return portMissing('library.chapter_delete.cancel', 'cancelLibraryChapterDelete')
      deps.cancelLibraryChapterDelete()
    },
  })

  /**
   * `library.focus_search` holds `Mod+Alt+F`; `library.search` runs the query from Enter and
   * buttons only. `library.open_search_hit` has no default chord, like `library.open_work`.
   */
  target.register({
    id: 'library.focus_search',
    labelKey: 'command.library.focus_search',
    pointer: { kind: 'focus', reason: 'Chỉ dời caret tới ô tìm kiếm, ô này tự bấm được.' },
    keys: ['Mod+Alt+F'],
    run: () => {
      if (deps.focusLibrarySearch === undefined) return portMissing('library.focus_search', 'focusLibrarySearch')
      deps.focusLibrarySearch()
    },
  })
  target.register({
    id: 'library.search',
    labelKey: 'command.library.search',
    keys: undefined,
    run: () => {
      if (deps.runLibrarySearch === undefined) return portMissing('library.search', 'runLibrarySearch')
      deps.runLibrarySearch()
    },
  })
  target.register({
    id: 'library.search_next',
    labelKey: 'command.library.search_next',
    keys: undefined,
    run: () => {
      if (deps.nextLibrarySearchHit === undefined) return portMissing('library.search_next', 'nextLibrarySearchHit')
      deps.nextLibrarySearchHit()
    },
  })
  target.register({
    id: 'library.search_prev',
    labelKey: 'command.library.search_prev',
    keys: undefined,
    run: () => {
      if (deps.prevLibrarySearchHit === undefined) return portMissing('library.search_prev', 'prevLibrarySearchHit')
      deps.prevLibrarySearchHit()
    },
  })
  target.register({
    id: 'library.open_search_hit',
    labelKey: 'command.library.open_search_hit',
    keys: undefined,
    run: () => {
      if (deps.openCurrentLibrarySearchHit === undefined) {
        return portMissing('library.open_search_hit', 'openCurrentLibrarySearchHit')
      }
      deps.openCurrentLibrarySearchHit()
    },
  })
  target.register({
    id: 'library.open_search_hit_reading',
    labelKey: 'command.library.open_search_hit_reading',
    keys: undefined,
    run: () => {
      if (deps.openCurrentLibrarySearchHitInReading === undefined) {
        return portMissing('library.open_search_hit_reading', 'openCurrentLibrarySearchHitInReading')
      }
      deps.openCurrentLibrarySearchHitInReading()
    },
  })
  target.register({
    id: 'library.search_group_toggle',
    labelKey: 'command.library.search_group_toggle',
    keys: undefined,
    run: () => {
      if (deps.toggleCurrentLibrarySearchGroup === undefined) {
        return portMissing('library.search_group_toggle', 'toggleCurrentLibrarySearchGroup')
      }
      deps.toggleCurrentLibrarySearchGroup()
    },
  })
  target.register({
    id: 'library.search_group_see_all',
    labelKey: 'command.library.search_group_see_all',
    keys: undefined,
    run: () => {
      if (deps.seeAllLibrarySearchGroup === undefined) {
        return portMissing('library.search_group_see_all', 'seeAllLibrarySearchGroup')
      }
      deps.seeAllLibrarySearchGroup()
    },
  })
}

export function registerLifecycle(target: Registry, deps: CommandDeps): void {
  target.register({
    id: 'lifecycle.set_work_override_paused',
    labelKey: 'command.lifecycle.set_work_override_paused',
    keys: undefined,
    run: () => {
      if (deps.setOpenWorkOverridePaused === undefined) {
        return portMissing('lifecycle.set_work_override_paused', 'setOpenWorkOverridePaused')
      }
      deps.setOpenWorkOverridePaused()
    },
  })
  target.register({
    id: 'lifecycle.clear_work_override',
    labelKey: 'command.lifecycle.clear_work_override',
    keys: undefined,
    run: () => {
      if (deps.clearOpenWorkOverride === undefined) {
        return portMissing('lifecycle.clear_work_override', 'clearOpenWorkOverride')
      }
      deps.clearOpenWorkOverride()
    },
  })
  target.register({
    id: 'lifecycle.set_chapter_done',
    labelKey: 'command.lifecycle.set_chapter_done',
    keys: undefined,
    run: () => {
      if (deps.setOpenChapterDone === undefined) return portMissing('lifecycle.set_chapter_done', 'setOpenChapterDone')
      deps.setOpenChapterDone()
    },
  })
  target.register({
    id: 'lifecycle.dismiss_chapter_done_suggestion',
    labelKey: 'command.lifecycle.dismiss_chapter_done_suggestion',
    keys: undefined,
    run: () => {
      if (deps.dismissChapterDoneSuggestion === undefined) {
        return portMissing('lifecycle.dismiss_chapter_done_suggestion', 'dismissChapterDoneSuggestion')
      }
      deps.dismissChapterDoneSuggestion()
    },
  })
}
