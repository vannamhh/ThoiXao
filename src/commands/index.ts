/**
 * Chỗ **DUY NHẤT** đăng ký thao tác — đúng khuôn "một chỗ chạm" của `src/i18n/index.ts`.
 * Story 1.6 · AC1 · AC2 · AC3 · AC6 · AD-34 · FR22.
 *
 * ─────────────────────────────────────────────────────────────────────────────
 * ⚠️ TỆP NÀY VẪN NẠP ĐƯỢC BẰNG NODE THUẦN — và đó là một ràng buộc, không phải may mắn
 * ─────────────────────────────────────────────────────────────────────────────
 * Nó chỉ `import` ba module thuần cùng thư mục. Không `vue`, không `../modes/**`,
 * không `@tauri-apps/api`. Nhờ vậy Kiểm E của `scripts/check-commands.mjs` nạp được
 * **chính bộ command của sản phẩm** rồi đối chiếu `labelKey` với `vi.json` thật — thay
 * vì đối chiếu với một bản chép trong script, thứ sẽ trôi khỏi sự thật trong hai story.
 *
 * Cách giữ ràng buộc đó mà vẫn có thao tác thật: **handler phụ thuộc trạng thái được
 * TIÊM VÀO** qua `installCommands({ setMode })`. `App.vue` là chỗ nối hai đầu.
 *
 * Đừng thêm command nghiệp vụ (tra cứu, xác nhận, dịch…) vào đây — mỗi story tự thêm
 * command của mình, và mỗi lần thêm là một lần đi qua `register()` với ba phép cưỡng chế.
 */
import { createRegistry } from './registry.ts'
import { createFocusRegistry } from './focus.ts'
import { attachKeymap, createKeymap, resolveChord } from './keys.ts'
import { PERSISTED_PANEL_IDS } from '../layout/workspaceLayout.ts'
import type { CommandId, CommandSpec, Registry } from './registry.ts'
import type { FocusEntry, FocusOwner, FocusRegistry } from './focus.ts'
import type { Binding, ChordOverrides, Keymap, KeymapGate } from './keys.ts'

export type { CommandId, CommandSpec, Registry } from './registry.ts'
export type { FocusEntry, FocusOwner, FocusRegistry } from './focus.ts'
export type { Binding, ChordEvent, ChordOverrides, Keymap } from './keys.ts'
export { chordFromEvent, chordRunsWhileTyping, formatChord, isPrintableCode } from './keys.ts'

/** Ba chế độ NGANG HÀNG trong MỘT cửa sổ hệ điều hành (AD-24, AC3). */
export type ModeId = 'library' | 'workspace' | 'reading'

/**
 * Thứ tự này là thứ tự `⌘1` `⌘2` `⌘3` và thứ tự tab ở thanh tiêu đề.
 * `library` đứng đầu vì PRD §5.2 gọi nó là **điểm vào ứng dụng**.
 */
export const MODE_IDS: readonly ModeId[] = ['library', 'workspace', 'reading']

/**
 * Tiền tố của vòng xoay panel.
 *
 * ⚠️ Story 1.14 KHÔNG còn dùng nó cho `focus.next_panel`: vòng xoay nay đi theo **thứ tự
 * bố cục** do `deps.panelRing()` cấp, không theo thứ tự `declare()` (AC9). Hằng số ở
 * lại vì `focusRegistry.next(prefix)` vẫn là đường lui khai được và Story 1.21 sẽ đọc nó.
 */
const PANEL_PREFIX = 'panel.'

/**
 * 🔴 SỔ ĐIỂM VÀO FOCUS — danh sách này là HỢP ĐỒNG, không phải một chú thích.
 *
 * Kiểm E của cổng đọc chính danh sách này rồi đối chiếu HAI CHIỀU với mã nguồn: mọi
 * owner xuất hiện trong `.vue` phải có ở đây, và mọi mục ở đây phải xuất hiện trong
 * `.vue`. Chiều thứ hai là thứ bắt được một chế độ quên khai điểm vào — đúng ca mà AC4
 * nói *"focus không bao giờ rơi về `body`"* và cũng đúng ca mà không con mắt nào bắt
 * được sau khi có mười panel.
 *
 * 🔵 **SÁU** mục kể từ Story 2.5b (2026-08-14): ba chế độ + **ba** panel.
 * ⚠️ Mệnh đề cũ — *"BẢY mục kể từ Story 1.14: ba chế độ + bốn panel"* — đã hết đúng:
 * `panel.source` + `panel.editor` gộp thành `panel.grid` *(lưới hai cột đối chiếu)*. Trước
 * Story 1.14 là năm — hai panel của `WorkspaceMode` được dựng thẳng bằng `PanelFrame`.
 *
 * 🔴 Thứ tự ở đây là thứ tự KHAI BÁO, **không** phải thứ tự vòng xoay focus. Vòng xoay
 * đi theo lưới đang hiện (AC9) — xem `deps.panelRing`.
 */
export const FOCUS_OWNERS: readonly FocusOwner[] = [
  'mode.library',
  'mode.workspace',
  'mode.reading',
  'panel.grid',
  'panel.lookup',
  'panel.ai_translation',
  'panel.reading_marks',
  'panel.review_mine',
  'panel.review_copy',
]

const registry: Registry = createRegistry()
const focus: FocusRegistry = createFocusRegistry()

/** Kho đọc được cho Story 1.21 (màn hình gán phím) và cho Kiểm C/E của cổng. */
export const commandRegistry: Registry = registry
export const focusRegistry: FocusRegistry = focus

/**
 * ĐÂY LÀ CỬA DUY NHẤT MÀ MỘT HANDLER CHUỘT ĐƯỢC ĐI QUA (AC1).
 *
 * `@click` trong `.vue` phải là **đúng một** lời gọi `dispatch('<id>')` — Kiểm A của
 * `scripts/check-commands.mjs` cưỡng chế bằng cú pháp, và `registry.dispatch` ném với
 * một id lạ nên mọi đường còn lại (`.ts`, handler bàn phím, Story 1.21) cũng bị canh.
 */
export function dispatch(id: CommandId): void {
  registry.dispatch(id)
}

/** Mỗi chế độ và mỗi panel gọi hàm này lúc mount (AD-34 §2). */
export function declareFocus(owner: FocusOwner, resolve: FocusEntry): void {
  focus.declare(owner, resolve)
}

/**
 * Gỡ khai báo lúc tháo — không có nó thì một lượt mount lại là một lần ném.
 *
 * `expected` (tuỳ chọn) — chuyển thẳng xuống `FocusRegistry.release`; xem doc-comment ở đó
 * (Story 4.12 Phase 3a). `PanelFrame.vue` luôn truyền, để một lượt gỡ ĐẾN MUỘN không xoá
 * nhầm một đăng ký MỚI đã chiếm lại cùng owner.
 */
export function releaseFocus(owner: FocusOwner, expected?: FocusEntry): void {
  focus.release(owner, expected)
}

/** Dời focus DOM tường minh tới điểm vào đã khai. `false` khi trượt, kèm `console.error`. */
export function enterFocus(owner: FocusOwner): boolean {
  return focus.enter(owner)
}

/**
 * Nhận biết nền tảng — **chỗ DUY NHẤT** trong dự án đọc tới nó.
 *
 * ⚠️ Cả hai API đều đang trôi: `navigator.userAgentData` là Chromium-only và chưa vào
 * chuẩn; `navigator.platform` bị đánh dấu deprecated trong HTML spec nhưng vẫn là thứ
 * WKWebView trả lời đúng. Đọc cái mới trước, rơi về cái cũ, và giữ cả hai ở đúng một
 * dòng để ngày một trong hai chết thì chỉ có một chỗ phải sửa.
 *
 * Đừng gọi hàm này từ `./keys.ts` — §Trap 1: nhận biết nền tảng phải TIÊM ĐƯỢC, nếu
 * không Kiểm D không lái được hai ca và NFR14 mất lưới duy nhất của nó.
 */
export function detectIsMac(): boolean {
  if (typeof navigator === 'undefined') return false
  const nav = navigator as Navigator & { userAgentData?: { platform?: string } }
  // ⚠️ Đây là DÒ NĂNG LỰC. `navigator.platform` khai `string` trong lib DOM nhưng nó đã bị khai tử, và
  //    một WebView không có nó là ca mà cả hàm này tồn tại để chịu.
  // eslint-disable-next-line @typescript-eslint/no-unnecessary-condition -- xem chú thích ngay trên
  const platform = nav.userAgentData?.platform ?? nav.platform ?? ''
  return /mac/i.test(platform)
}

/**
 * Keymap ĐANG SỐNG. Story 1.21 thay biến này ở mỗi lượt gán phím thành công.
 *
 * ⚠️ Listener trên `window` **không** đọc biến này trực tiếp — nó đọc một proxy ổn định
 * dựng trong [`attachKeyboard`]. Xem lý do ở đó; nó là một cái bẫy đã đo được.
 */
let keymap: Keymap | null = null

/**
 * Nền tảng đã dùng lúc cài đặt, giữ lại cho mọi lượt dựng lại. Story 1.21.
 *
 * ⚠️ Không gọi lại `detectIsMac()` ở lượt dựng lại: Kiểm D tiêm `isMac` để lái hai ca, và
 * một lượt đọc `navigator` giữa chừng làm keymap sau lượt gán phím khác keymap lúc khởi
 * động trên chính máy đó.
 */
let installedIsMac = false

/**
 * Lớp hợp âm của NGƯỜI DÙNG đang có hiệu lực — đĩa, cộng mọi lượt gán trong phiên này.
 *
 * `{}` nghĩa là *"không ai đè lên gì"*, tức đang chạy nguyên bộ mặc định của sản phẩm.
 */
let liveOverrides: ChordOverrides = {}

/**
 * Vì sao hợp âm đọc từ đĩa **không được áp**, hoặc `null` nếu chúng đã được áp.
 *
 * 🔴 Story 1.21 · AC13 · đóng `deferred-work.md §*Deferred from: 1-7-tang-ghi-du-lieu-mot-writer-noi-tiep-va-luoc-do-co-phien-ban (2026-08-04)*`. Cho tới story này chẩn đoán đó chỉ đi
 * ra `console.error` — im lặng theo nghĩa thực dụng, vì người dùng chỉ biết nếu họ mở
 * console. Nay màn hình phím tắt đọc được nó và nói ra một câu.
 */
let diskRejection: string | null = null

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
 * Panel bền của Workspace (không tính panel tạm `panel.reading_marks`), theo thứ tự khai báo.
 * Suy ra từ `PERSISTED_PANEL_IDS` của `src/layout/workspaceLayout.ts` — không còn một mảng chép tay để trôi khỏi nó.
 *
 * 🔵 2026-08-14 (Story 2.5b): bốn → **ba** ⇒ **ba** command `layout.toggle_*`, không bốn.
 * Đây là chỗ duy nhất con số đó sống trong `src/commands/`; sàn `COMMAND_FLOOR` của
 * `check-commands.mjs` phải được đếm lại cùng lượt.
 */
const PANEL_SUFFIXES: readonly string[] = PERSISTED_PANEL_IDS.map((id) => id.slice('panel.'.length))

/**
 * Cổng vắng mặt ⇒ **kêu**, không ném và không im.
 *
 * ⚠️ Ném ở đây là một hợp âm bấm nhầm lúc đang ở Library giết luôn handler bàn phím
 * (`keys.ts::handle` gọi `registry.dispatch` không bọc `try`). Im lặng thì tệ hơn: một
 * phím tắt không làm gì và không ai lần được về dòng nào.
 */
function portMissing(commandId: string, port: string): void {
  console.error(
    `[commands] \`${commandId}\` chạy nhưng cổng \`${port}\` chưa được tiêm — thao tác ` +
      'KHÔNG có hiệu lực. `src/main.ts` là chỗ nối `installCommands()` với ' +
      '`src/layout/dockController.ts`.',
  )
}

/**
 * Đăng ký **BỘ MẶC ĐỊNH CỦA SẢN PHẨM** vào một registry.
 *
 * ─────────────────────────────────────────────────────────────────────────────
 * 🔴 STORY 1.21 ĐỔI Ý NGHĨA CỦA HÀM NÀY, VÀ ĐÓ LÀ THAY ĐỔI KIẾN TRÚC LỚN NHẤT CỦA NÓ
 * ─────────────────────────────────────────────────────────────────────────────
 * Cho tới Story 1.20, hàm này nhận một tham số `bindings` *(hợp âm đọc từ `global.db`)* và
 * **nướng** nó vào `spec.keys` ngay lúc đăng ký. Nay nó không nhận nữa: hợp âm ở đây là
 * mặc định của sản phẩm, **luôn luôn**, và lớp của người dùng sống ở một tầng riêng
 * (`ChordOverrides` của `./keys.ts`).
 *
 * Vì sao phải đổi — một phép đo, không một sở thích: AC8 đòi *"trả về mặc định"* phân biệt
 * được với *"bỏ gán"*. Với mô hình cũ, `spec.keys` là *"đĩa-hoặc-mặc-định lúc khởi động"*,
 * nên **không có chỗ nào trong tiến trình còn giữ mặc định thật** để mà trả về. Một người
 * dùng đã gán `Mod+9` cho `mode.library` từ phiên trước sẽ bấm "trả về mặc định" và nhận
 * lại `Mod+9`. Sai, và sai mà 0 cổng đỏ.
 *
 * ⇒ Sau story này `spec.keys` có đúng **một** nghĩa ở mọi chỗ đọc nó — kể cả trong
 * `check-commands.mjs`, nơi nó vốn đã chỉ có nghĩa đó vì Node thuần không có đĩa.
 */
function registerAll(target: Registry, deps: CommandDeps): void {
  const setMode = deps.setMode
  for (const mode of MODE_IDS) {
    target.register({
      id: `mode.${mode}`,
      palette: true,
      // §Quyết định thiết kế #4 — tiền tố `command.` là bắt buộc, không dùng thẳng id
      // làm khoá: `command.mode.library` cho nhãn hôm nay, `command.mode.library.hint`
      // cho mô tả ở màn hình gán phím của Story 1.21, và một lượt grep `"command."`
      // trong `vi.json` liệt kê đúng bộ nhãn thao tác.
      labelKey: `command.mode.${mode}`,
      // `Mod` — KHÔNG phải `Meta`. Xem §Trap 1 ở đầu `./keys.ts`.
      keys: [`Mod+${MODE_IDS.indexOf(mode) + 1}`],
      run: () => {
        if (deps.dismissOverlaysForModeSwitch !== undefined) deps.dismissOverlaysForModeSwitch(mode)
        else deps.closeAttribution?.()
        setMode(mode)
        // KHÔNG gọi `enterFocus` ở đây. Phần tử của chế độ vừa chọn chưa có trong
        // DOM tại thời điểm này — Vue mới chỉ nhận được thay đổi state. Mỗi chế độ tự
        // gọi `enterFocus` trong `onActivated`, tức đúng lúc nó đã dựng xong.
      },
    })
  }

  target.register({
    id: 'layout.toggle_panel_headers',
    labelKey: 'command.layout.toggle_panel_headers',
    keys: undefined,
    run: () => {
      if (deps.togglePanelHeaders === undefined) return portMissing('layout.toggle_panel_headers', 'togglePanelHeaders')
      deps.togglePanelHeaders()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 1.14 · §QUYẾT ĐỊNH #1 và #2 — HỌ PHÍM `Mod+Alt+…`
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `mockups/key-screen-workspace.html:89` vẽ `⌘1` `⌘2` cho **preset bố cục**. Xung đột
   * đó **đã bị phân xử ở Story 1.6: chế độ thắng** (UX-DR34 · `EXPERIENCE.md:49` · AC3
   * Story 1.6). Mockup chưa sửa và dev không sửa nó — sửa tài liệu quy hoạch là một
   * lượt riêng của Ice. Việc còn lại là chọn phím KHÁC, và đây là chỗ chọn.
   *
   * Chốt: **`Mod+Alt+<số>` cho preset · `Mod+Alt+<mũi tên>` cho đi lại giữa panel.**
   *   - giữ nguyên "số thứ tự preset" mà mockup dạy, chỉ thêm một phím bổ trợ;
   *   - `Mod+Alt+3` là **Review Mode** (`review.open`) — đúng thứ tự mockup;
   *   - một họ phím cho cả hai nhóm, nên người dùng học một lần;
   *   - không đụng `Tab` (thứ tự tiêu điểm của trình duyệt), không đụng `⌥←` `⌥→`
   *     trần (*Chương trước/sau*, `EXPERIENCE.md:148`, Story 2.11), không đụng `⌘⇧…`
   *     (không gian của UX-DR35).
   *
   * ⚠️ Khớp bằng `event.code` (`Digit1`, `ArrowRight`) nên việc `⌥1` sinh ký tự `¡` trên
   * macOS không thành vấn đề — xem `keys.ts` §"KHỚP BẰNG `event.code`".
   * ⚠️ `Alt` đã có trong `parseChord`; `Digit1`/`Digit2`/`ArrowLeft`/`ArrowRight` đều phân
   * giải được. Không thêm tên phím mới vào `NAMED_CODES`.
   */
  for (const preset of ['grid', 'columns']) {
    const id = `layout.preset_${preset}`
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: [`Mod+Alt+${preset === 'grid' ? 1 : 2}`],
      run: () => {
        if (deps.applyPreset === undefined) return portMissing(id, 'applyPreset')
        deps.applyPreset(id)
      },
    })
  }

  // `keys: undefined` is the product default: a chord in `global.db` still binds through `overrides`.
  for (const suffix of PANEL_SUFFIXES) {
    const id = `layout.toggle_${suffix}`
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: undefined,
      run: () => {
        if (deps.togglePanel === undefined) return portMissing(id, 'togglePanel')
        deps.togglePanel(`panel.${suffix}`)
      },
    })
  }

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.12, PHASE 3a — ĐIỂM VÀO NGĂN KÉO TRA CỨU (Decision 2, Ice ký 2026-09-22)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * Tầng `narrow`/`unsupported` rút `panel.lookup` khỏi lưới (Phase 2); hai command này là
   * đường DUY NHẤT còn lại vào nó ngoài `layout.toggle_lookup` (vẫn tồn tại, vẫn không gán
   * phím mặc định — §QĐ #3 của Story 1.6, không đổi). `keys: undefined` cho cả hai, cùng lý
   * lẽ với `layout.toggle_*` ngay trên: nút ở `<StatusBar />` tới được bằng Tab + Enter/Space,
   * và màn hình phím tắt (Story 1.21) gán được cho ai cần một hợp âm.
   */
  for (const [id, port] of [
    ['layout.lookup_drawer_open', 'openLookupDrawer'],
    ['layout.lookup_drawer_close', 'closeLookupDrawer'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: undefined,
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }

  /**
   * `focus.next_panel` / `focus.prev_panel` — AC9, đóng `deferred-work.md §*Deferred from: 1-4-bo-token-mau-va-chu-hai-theme-co-kiem-tuong-phan-tu-dong (2026-08-03)*` và `:161`.
   *
   * 🔴 Trước story này **không có đường bàn phím nào vào panel**: §Quyết định #5 của
   * Story 1.6 cố ý để trống vì *"bốn panel chưa tồn tại, nên vòng xoay chưa biết gồm những
   * gì"*. Nay chúng tồn tại, nên `deferred-work.md §*Deferred from: 1-6-commandregistry-ba-che-do-va-tieu-diem-ban-phim (2026-08-04)*` — *"Không đánh dấu AC4 đạt trọn
   * cho tới lúc đó"* — đóng ở đây.
   *
   * 🔴 Vòng xoay đi theo **thứ tự bố cục hiện tại**, không theo thứ tự `declare()`.
   * `deps.panelRing()` là chỗ biết lưới; `focus.cycle` chỉ biết đi trên một vòng đã cho.
   * Panel đã ẩn (AC3) không có trong vòng — vì `visiblePanelsInLayoutOrder()` chỉ đọc
   * những panel THẬT SỰ đang trong dockview.
   *
   * ⚠️ Có `prev` chứ không chỉ `next`: một vòng ba panel đi được một chiều thì lùi một
   * bước tốn ba lần bấm.
   */
  for (const [id, step] of [
    ['focus.next_panel', 1],
    ['focus.prev_panel', -1],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      pointer: { kind: 'focus', reason: 'Chỉ dời tiêu điểm sang panel kế, panel tự bấm được.' },
      keys: [`Mod+Alt+Arrow${step > 0 ? 'Right' : 'Left'}`],
      run: () => {
        if (deps.panelRing === undefined) {
          // ⚠️ Đường lui là thứ tự KHAI BÁO — đúng hành vi của Story 1.6, và đúng thứ
          // Kiểm C/E của cổng chạy trên. Không im lặng: nó không phải hành vi sản phẩm.
          portMissing(id, 'panelRing')
          focus.next(PANEL_PREFIX)
          return
        }
        focus.cycle(deps.panelRing(), step)
      },
    })
  }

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
  target.register({
    id: 'titlebar.tools.toggle',
    labelKey: 'command.titlebar.tools.toggle',
    keys: undefined,
    run: () => {
      if (deps.toggleToolsMenu === undefined) return portMissing('titlebar.tools.toggle', 'toggleToolsMenu')
      deps.toggleToolsMenu()
    },
  })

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

  /**
   * `source.select_tab_original` / `source.select_tab_han_viet` / `source.toggle_han_viet_view`
   * — Story 1.16, AC6. **CÓ phím** (không thao tác nào chỉ tới được bằng chuột — khác hẳn
   * §Quyết định #3 của `layout.toggle_*` ở trên, cố ý KHÔNG có phím vì lý do khác).
   *
   * ⚠️ HAI command CHỌN tab (không MỘT command đổi/toggle) — cùng khuôn
   * `layout.preset_grid`/`layout.preset_columns`: bấm đúng tab đang chọn là một thao tác
   * VÔ HẠI (idempotent), không lật sang tab kia. Một toggle duy nhất cho hai nút bấm sẽ
   * lật nhầm khi người dùng bấm đúng tab đang mở.
   */
  target.register({
    id: 'source.select_tab_original',
    labelKey: 'command.source.select_tab_original',
    keys: ['Mod+Alt+O'],
    run: () => {
      if (deps.selectSourceTab === undefined) {
        return portMissing('source.select_tab_original', 'selectSourceTab')
      }
      deps.selectSourceTab('original')
    },
  })
  target.register({
    id: 'source.select_tab_han_viet',
    labelKey: 'command.source.select_tab_han_viet',
    // 🔴 `Mod+Alt+J`, KHÔNG `Mod+Alt+H`: `⌘⌥H` là "Hide Others" của macOS và hệ điều
    // hành nuốt nó trước khi webview thấy. `check:commands` chỉ kiểm trùng **nội bộ** bộ
    // command — nó không biết gì về phím của OS, nên lưới ở đây là con người. Ice chốt ở
    // lượt code review 2026-08-06. (`Mod+Alt+O`/`Mod+Alt+V` không mang nghĩa hệ thống.)
    keys: ['Mod+Alt+J'],
    run: () => {
      if (deps.selectSourceTab === undefined) {
        return portMissing('source.select_tab_han_viet', 'selectSourceTab')
      }
      deps.selectSourceTab('han_viet')
    },
  })
  target.register({
    id: 'source.toggle_han_viet_view',
    labelKey: 'command.source.toggle_han_viet_view',
    keys: ['Mod+Alt+V'],
    run: () => {
      if (deps.toggleHanVietView === undefined) {
        return portMissing('source.toggle_han_viet_view', 'toggleHanVietView')
      }
      deps.toggleHanVietView()
    },
  })

  /**
   * `lookup.lookup_selection` — Story 1.17, Quyết định #1a.
   *
   * 🔴 **CÓ phím** (không thao tác chỉ tới được bằng chuột — cùng lý lẽ với
   * `source.select_tab_*`, khác `layout.toggle_*` cố ý không gán phím). ⚠️ Vùng chọn RỖNG
   * là thao tác VÔ HẠI (không lỗi) — cùng luật `selectSourceTab`/`toggleHanVietView` khi
   * thao tác không áp dụng.
   */
  target.register({
    id: 'lookup.lookup_selection',
    labelKey: 'command.lookup.lookup_selection',
    pointer: { kind: 'auto', reason: 'App tự tra khi thả chuột (mouseup) kết thúc vùng chọn.', at: 'src/main.ts' },
    keys: ['Mod+Alt+L'],
    run: () => {
      if (deps.runLookup === undefined) return portMissing('lookup.lookup_selection', 'runLookup')
      if (deps.currentSelection === undefined) {
        return portMissing('lookup.lookup_selection', 'currentSelection')
      }
      const text = deps.currentSelection()
      if (text.trim() === '') return
      deps.revealPanelTab?.('panel.lookup')
      deps.runLookup(text)
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 1.18 — NĂM COMMAND BÔI ĐEN BẰNG BÀN PHÍM (AC11, `deferred-work.md §*Deferred from: 1-13-duong-tra-cuu-giu-nguyen-bat-dong-giua-cac-nguon (2026-08-05)*`)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `deferred-work.md §*Deferred from: 1-13-duong-tra-cuu-giu-nguyen-bat-dong-giua-cac-nguon (2026-08-05)*` — *"Ice chốt 2026-08-06 ở lượt code review: **ghi nợ cho
   * 1.18**"*. AC1 của epic nói *"thả chuột **hoặc kết thúc vùng chọn bằng bàn phím**"*, và
   * vế thứ hai trước story này không **thực hiện được**.
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * 🔴 CHỌN HỢP ÂM — HAI RÀNG BUỘC LOẠI HẾT CÁC ĐƯỜNG HIỂN NHIÊN
   * ─────────────────────────────────────────────────────────────────────────────
   * ① **không `Mod+Shift+Mũi tên`**, dù story đề xuất nó: `⌘⇧…` là không gian mà **UX-DR35**
   *    giữ, và chính §Task 4 của story liệt kê nó trong danh sách *"không đụng"*. Hai mệnh đề
   *    của story mâu thuẫn nhau; ràng buộc UX-DR35 thắng vì nó là tài liệu quy hoạch.
   * ② **không `Mod+Alt+Mũi tên`** — đã thuộc `focus.next_panel`/`focus.prev_panel` (1.14).
   * ③ **không `⌥←`/`⌥→` TRẦN** — *Chương trước/sau*, `EXPERIENCE.md:148`, Story 2.11.
   *
   * ⇒ `Shift+Mũi tên` (ký tự) và `Alt+Shift+Mũi tên` (từ) — **đúng hợp âm bản địa** mà cả
   * macOS lẫn Windows đã dạy người dùng cho thao tác này, nên không phải học gì mới.
   *
   * 🔴 **VÌ SAO CHÚNG KHÔNG GIẾT BÔI ĐEN TRONG Ô NHẬP CỦA LIBRARY:** cả hai hợp âm **KHÔNG mang
   * `Meta`/`Ctrl`**, nên luật vùng gõ của `keys.ts:287` (`lacksPrimaryMod && isTypingZone`)
   * bỏ qua chúng khi tiêu điểm ở `<input>`/`<textarea>`/`contenteditable` — hành vi bôi đen
   * gốc của trình duyệt đi tiếp nguyên vẹn. Luật đó có từ Story 1.6 và story này là
   * **người tiêu thụ đầu tiên** của nó với một hợp âm thật.
   *
   * ⚠️ **GIỚI HẠN ĐÃ BIẾT, không giấu:** `keys.ts:295` trả sớm khi `event.repeat === true`, nên
   * **giữ** `Shift+→` không mở rộng liên tục — phải bấm lặp. Luật đó đúng cho 17 command hiện
   * có (*lặp lại "đổi chế độ" là vô nghĩa*) và sai cho đúng bốn command này. Nới nó cần một
   * cờ `repeatable` trên `CommandSpec` — một thay đổi chạm `registry.ts` + `keys.ts` và
   * **mọi** command đang có, tức không thuộc story này. Hai command **theo TỪ** bù phần lớn
   * chi phí. Ghi vào `deferred-work.md`, chủ: Story 1.21.
   */
  target.register({
    id: 'selection.focus_source',
    labelKey: 'command.selection.focus_source',
    pointer: { kind: 'focus', reason: 'Chỉ dời caret tới bề mặt chữ nguồn, bề mặt này tự bấm được.' },
    // `Mod+Alt+S` — họ phím `Mod+Alt+…` của Story 1.14. `S` còn trống (`O`/`J`/`V`/`L`
    // đã dùng), và `⌘⌥S` không mang nghĩa hệ điều hành trên cả hai nền tảng.
    keys: ['Mod+Alt+S'],
    run: () => {
      if (deps.focusSelectionSource === undefined) {
        return portMissing('selection.focus_source', 'focusSelectionSource')
      }
      deps.focusSelectionSource()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 1.19 — BA COMMAND TĨNH CHO BẬT/TẮT NGUỒN VÀ GHI CÔNG (AC11)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * 🔴 VÌ SAO **KHÔNG** MỘT COMMAND CHO MỖI NGUỒN (§KHÔNG-LÀM ⑤)
   * ─────────────────────────────────────────────────────────────────────────────
   * `mockups/sources-attribution.html:140` vẽ `⌥1…6` cạnh dải chip. **Bác**, ba lý do đo
   * được:
   * ① danh sách nguồn **dẫn xuất lúc chạy** — 0 tới 10 nguồn tuỳ tệp `.db` có mặt — còn
   *    registry này là một danh sách **TĨNH** mà `check-commands.mjs` đếm bằng máy
   *    (`COMMAND_FLOOR`). Một command sinh động phá chính cơ chế cưỡng chế của AD-34;
   * ② `Mod+Alt+1`/`Mod+Alt+2` **đã thuộc** preset bố cục (Story 1.14, §QĐ #1);
   * ③ FR22/Story 1.21 đòi **mọi** command gán lại được, mà một id không tồn tại lúc dựng
   *    màn hình phím thì không gán được.
   * Ghi lệch so với mockup vào §Change Log của story, kèm ba lý do trên.
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * ⚠️ **BA, KHÔNG PHẢI HAI** — và lệch với §KHÔNG-LÀM ⑤ đúng một command
   * ─────────────────────────────────────────────────────────────────────────────
   * Story kê *"đúng hai command tĩnh"*. `attribution.close` là command thứ ba, và lý do là
   * một **ràng buộc của cổng**, không một tính năng thêm: Kiểm A của `check:commands` đòi
   * **mọi** `@click` là đúng một `dispatch('<id>')`, nên một nút đóng — thứ AC11 cần cho
   * người dùng chuột — **không tồn tại được** nếu không có command của nó. Ba lý do mà
   * §KHÔNG-LÀM ⑤ đưa ra vẫn đứng nguyên: id **tĩnh**, đếm được, gán lại được ở 1.21.
   * (`Escape` thì KHÔNG đi qua registry — nó là một lượt huỷ **trong ngữ cảnh**, và chiếm
   * `Escape` cho cả ứng dụng là một quyết định khác hẳn.)
   *
   * 🔴 **Cố ý KHÔNG gán phím mặc định cho cả ba**, cùng lý lẽ `layout.toggle_*` (§QĐ #3 của
   * Story 1.6): họ `Mod+Alt+…` đã kín chỗ có nghĩa (`1` `2` `O` `J` `V` `L` `S` `←` `→`), và
   * ba thao tác này đều tới được bằng bàn phím qua Tab + Enter/Space — chuẩn HTML gốc. Đây
   * là một **lỗ NFR17 có tên và có chủ**: màn hình gán phím là Story 1.21, và kể từ story
   * đó một hợp âm người dùng tự đặt trong `global.db` **ĐƯỢC** dùng — qua lớp `overrides`,
   * không qua `spec.keys`.
   */
  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 2.6 — HAI COMMAND CHO LỊCH SỬ PHIÊN BẢN (FR101, AC1)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * 🔴 **HAI lệnh, KHÔNG một lệnh bập bênh** — Quyết định #3 của Story 2.5c đã bác hình dạng
   * bập bênh bằng chữ: *"nhãn của một phím bập bênh không nói được nó sắp làm gì"*. Bảng phím
   * tắt của Story 1.21 hiện **đúng một nhãn cho mỗi hàng**, nên một lệnh `history.toggle` sẽ
   * hiện một nhãn nói dối ở một nửa số lần người dùng nhìn nó. Khuôn đã chạy hai lượt:
   * `attribution.open`/`close` và `shortcuts.open`/`close`.
   *
   * 🔴 **Hợp âm PHẢI mang `Mod`.** `keys.ts` nuốt một hợp âm thiếu phím bổ trợ chính khi tiêu
   * điểm đang ở trong vùng gõ (`lacksPrimaryMod && isTypingZone`), và con trỏ người dùng
   * **đang nằm trong ô bản dịch** đúng lúc họ muốn mở lịch sử. `editor.next_untranslated` và
   * bốn lệnh của 2.5c/2.5d đều đã phải ghi ra giới hạn này.
   *
   * **`Mod+H`, đo lại 2026-08-16 chứ không chép:** `grep KeyH src/commands/index.ts` cho **0**
   * kết quả ⇒ trống. Mockup vẽ `⌘H`, và `conflictFor` chạy trên **toàn registry** *(không
   * theo chế độ)* nên một lượt trùng sẽ lộ ra ngay ở `register()` chứ không âm thầm.
   *
   * ⚠️ `history.close` has no default chord, like `settings.close` and `attribution.close`:
   * `Esc` closes each overlay through a local `@keydown.esc` handler, deliberately not
   * registered. A global `Escape` chord would be rebindable app-wide, and rebinding it would
   * leave no overlay closable by `Esc`.
   */
  for (const [id, port, chord] of [
    ['history.open', 'openSegmentHistory', 'Mod+H'],
    ['history.close', 'closeSegmentHistory', undefined],
    // ⚠️ Ba command dưới giữ **0 hợp âm mặc định**, cùng chủ ý với bốn command dưới
    // `shortcuts.open`: họ `Mod+Alt+…` đã kín chỗ có nghĩa, cả ba tới được bằng Tab +
    // Enter/Space bên trong lớp phủ, VÀ chúng là nhiên liệu cho `unbound()`.
    ['history.restore', 'restoreAimedVersion', undefined],
    ['history.confirm_restore', 'confirmPendingRestore', undefined],
    ['history.cancel_restore', 'cancelPendingRestore', undefined],
    ['history.toggle_compare', 'toggleHistoryCompare', undefined],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: chord === undefined ? undefined : [chord],
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }

  for (const [id, port] of [
    ['lookup.toggle_source', 'toggleDictSource'],
    ['attribution.open', 'openAttribution'],
    ['attribution.close', 'closeAttribution'],
    ['attribution.open_license', 'openLicenseText'],
    ['attribution.copy_credit', 'copyCredit'],
    ['attribution.close_license', 'closeLicenseText'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: undefined,
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }

  for (const [id, port, chord] of [
    ['lookup.move_source_up', 'moveDictSourceUp', 'Alt+Shift+ArrowUp'],
    ['lookup.move_source_down', 'moveDictSourceDown', 'Alt+Shift+ArrowDown'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      pointer: { kind: 'gesture', reason: 'Thay cho kéo thả hàng nguồn bằng tay kéo.' },
      keys: [chord],
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 1.20 — BỐN COMMAND CHO LỊCH SỬ TRA CỨU VÀ MỤC ĐÃ GHIM (AC6)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * 🔴 ID ĐẶT THEO MÃ THẬT, KHÔNG THEO `settings.html` — Quyết định #7
   * ─────────────────────────────────────────────────────────────────────────────
   * `mockups/settings.html:282` ghi mã lệnh `lookup.entry.pin`. Cùng bảng đó ghi
   * `lookup.query.selection` cho Auto-Lookup — mã thật là **`lookup.lookup_selection`** —
   * và ghi `editor.segment.nextUntranslated`, thứ **vi phạm văn phạm id** của chính
   * registry: `COMMAND_ID_RE` (`./registry.ts`) không cho chữ hoa, nên `register()` sẽ
   * **ném**. ⇒ cả bảng đó là phác thảo trước khi văn phạm được chốt ở Story 1.6. Id ở đây
   * theo khuôn hai đoạn của `source.select_tab_original`/`lookup.toggle_source`.
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * 🔴 `Mod+D` — ĐÚNG MỘT NGOẠI LỆ SO VỚI TIỀN LỆ "0 PHÍM MẶC ĐỊNH" CỦA STORY 1.19
   * ─────────────────────────────────────────────────────────────────────────────
   * Ice ký 2026-08-10, và ba phép đo đứng sau nó:
   * ① **trống hoàn toàn** — `grep -rn "Mod+D\|KeyD" src/ scripts/` trả **0** lần (đo lại
   *    2026-08-10 trước khi gõ dòng này); hợp âm đang chiếm là `Mod+1/2/3` · `Mod+Alt+1/2`
   *    · `Mod+Alt+O/J/V/L/S` · `Mod+Alt+←/→` · `Shift+Arrow…` · `Alt+Shift+Arrow…`. Không
   *    menu Tauri nào tranh (`tauri.conf.json` không khai menu);
   * ② **luật vùng gõ không chặn nó** — `./keys.ts` áp luật vùng gõ **chỉ khi**
   *    `lacksPrimaryMod`, và `Mod+D` mang phím bổ trợ chính ⇒ ghim được kể cả khi caret
   *    đang trong một ô nhập, đúng lời hứa NFR17;
   * ③ `createKeymap` không ném — không command nào đang giành hợp âm này.
   *
   * 🔴 **`⌘⌫` của mockup bị BÁC** cho `lookup.clear_history`, và bằng chính phép đo ②:
   * một hợp âm mang `Mod` **không** bị luật vùng gõ chặn, nên `Mod+Backspace` sẽ cướp
   * *"xoá tới đầu dòng"* của macOS ngay giữa lúc người dùng đang gõ — để chạy một thao tác
   * **phá hoại**. Xoá lịch sử tới được bằng Tab + Enter, và gán lại được ở Story 1.21.
   *
   * ⚠️ **Rủi ro đã biết, hôm nay bằng 0:** một `global.db` đã gán `Mod+D` cho command khác
   * làm `createKeymap` ném, và `installCommands()` chạy trước `mount()` (§Bẫy 5). Hôm nay
   * chưa có đường nào để người dùng gán phím — màn hình gán phím là Story 1.21, và chính
   * nó phải xử xung đột chứ không im lặng ghi đè.
   *
   * ⚠️ Viết **`Mod`**, không `Cmd`/`Ctrl`: `./keys.ts` là tầng trung lập nền tảng, và một
   * hợp âm viết cứng theo một hệ điều hành là đúng thứ Kiểm D (NFR14) tồn tại để chặn.
   *
   * ⚠️ HAI command CHỌN tab (không MỘT command toggle) — cùng khuôn `source.select_tab_*`:
   * bấm đúng tab đang chọn là một thao tác VÔ HẠI, không lật sang tab kia.
   */
  for (const [id, tab] of [
    ['lookup.select_tab_record', 'record'],
    ['lookup.select_tab_concordance', 'concordance'],
    ['lookup.select_tab_history', 'history'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: undefined,
      run: () => {
        if (deps.selectLookupTab === undefined) return portMissing(id, 'selectLookupTab')
        deps.selectLookupTab(tab)
      },
    })
  }

  target.register({
    id: 'lookup.toggle_pin',
    labelKey: 'command.lookup.toggle_pin',
    keys: ['Mod+D'],
    run: () => {
      if (deps.toggleLookupPin === undefined) return portMissing('lookup.toggle_pin', 'toggleLookupPin')
      deps.toggleLookupPin()
    },
  })

  target.register({
    id: 'lookup.clear_history',
    labelKey: 'command.lookup.clear_history',
    keys: undefined,
    run: () => {
      if (deps.clearLookupHistory === undefined) {
        return portMissing('lookup.clear_history', 'clearLookupHistory')
      }
      deps.clearLookupHistory()
    },
  })

  for (const [id, port] of [
    ['lookup.toggle_sources_menu', 'toggleLookupSourcesMenu'],
    ['lookup.toggle_source_collapse', 'toggleLookupSourceCollapse'],
    ['lookup.lookup_char', 'lookupAimedChar'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: undefined,
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }

  for (const [id, scope] of [
    ['lookup.history_scope_session', 'session'],
    ['lookup.history_scope_chapter', 'chapter'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: undefined,
      run: () => {
        if (deps.selectLookupHistoryScope === undefined) return portMissing(id, 'selectLookupHistoryScope')
        deps.selectLookupHistoryScope(scope)
      },
    })
  }

  for (const [id, port, chord] of [
    ['selection.extend_left', 'extendSelectionLeft', 'Shift+ArrowLeft'],
    ['selection.extend_right', 'extendSelectionRight', 'Shift+ArrowRight'],
    ['selection.extend_word_left', 'extendSelectionWordLeft', 'Alt+Shift+ArrowLeft'],
    ['selection.extend_word_right', 'extendSelectionWordRight', 'Alt+Shift+ArrowRight'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      pointer: { kind: 'gesture', reason: 'Thay cho kéo chuột bôi đen vùng chọn.' },
      keys: [chord],
      // 🔴 BỐN CHỖ DUY NHẤT khai `repeatable` — Story 1.21, đóng `deferred-work.md §*Deferred from: 1-14-khung-bon-panel (2026-08-06)*`.
      //
      // Giữ `Shift+→` là cách người ta bôi đen một cụm từ; mở rộng đúng một ký tự rồi
      // đứng im là *"bấm mà không có gì xảy ra"* (AD-44 ④). Bốn thao tác này luỹ tiến và
      // rẻ — chúng chạm `Selection` của DOM và không ghi đĩa, không dựng lại bố cục,
      // không một vòng IPC. Xem doc-comment của `CommandSpec.repeatable` về vì sao mọi
      // command khác giữ mặc định KHÔNG.
      repeatable: true,
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.9 — `segment.selection.*` (FR73, Decision 1: batch input là RANGE SELECTION)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * Tiền tố `segment.selection.` cố ý KHÁC `selection.*` ngay trên (chọn CHỮ trong một ô,
   * Story 1.18) — hai trục không chồng nhau: cái này chọn HÀNG trong lưới.
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * 🔴 HỢP ÂM `Mod+Shift+Arrow…`, KHÔNG `Shift+Arrow…` TRẦN NHƯ MOCKUP — đo, không gu
   * ─────────────────────────────────────────────────────────────────────────────
   * `keys.ts:510` nuốt mọi hợp âm KHÔNG mang `Mod`/`Ctrl` khi tiêu điểm nằm trong một vùng gõ
   * (`isTypingZone`), và ô bản dịch của lưới LUÔN `contenteditable`
   * (`GridPanel.vue`, Quyết định #3(b)). Một `Shift+↓` trần sẽ CHẾT đúng chỗ người dùng cần
   * nó nhất — đúng cái bẫy mockup `key-screen-workspace.html` viết `⇧↓` mà spec 4.9 đo ra là
   * SAI cho kho này. Mang `Mod` đưa nó qua được luật vùng gõ, cùng khuôn `Mod+Enter`/
   * `Mod+Alt+ArrowDown` đã có.
   *
   * ⚠️ Đo RẢNH trước khi đăng ký (spec 4.9, §Code Map "Chord"): `grep 'ArrowDown\|ArrowUp'`
   * trên tệp NÀY trước lượt sửa chỉ khớp `Mod+Alt+ArrowDown` (`editor.next_untranslated`,
   * dòng ~2542 TRƯỚC lượt sửa) — không hợp âm `Mod+Shift+Arrow…` nào tồn tại.
   * `createKeymap` NÉM khi hai command trùng hợp âm (xem doc-comment `ai.translate.*` dưới),
   * nên một lượt trùng ở đây sẽ sập `installCommands()` ngay lúc khởi động — Kiểm D của
   * `check:commands` dựng CHÍNH bộ command thật trên cả hai nền tảng và sẽ bắt được nó.
   *
   * `segment.selection.clear` giữ `keys: undefined` — spec không đặt tên một hợp âm cho nó
   * (§Tasks & Acceptance Phase 1), và bàn phím vẫn tới được nó qua màn hình gán phím
   * (Story 1.21, FR22).
   */
  for (const [id, port, chord] of [
    ['segment.selection.extend_down', 'extendSegmentSelectionDown', 'Mod+Shift+ArrowDown'],
    ['segment.selection.extend_up', 'extendSegmentSelectionUp', 'Mod+Shift+ArrowUp'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: [chord],
      pointer: { kind: 'aim', reason: 'Mở rộng vùng chọn câu mà chuột kéo hoặc Shift+bấm thẳng trên số câu.', at: 'src/panels/GridPanel.vue' },
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }
  target.register({
    id: 'segment.selection.clear',
    labelKey: 'command.segment.selection.clear',
    keys: undefined,
    run: () => {
      if (deps.clearSegmentSelection === undefined) {
        return portMissing('segment.selection.clear', 'clearSegmentSelection')
      }
      deps.clearSegmentSelection()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 2.5 — `editor.confirm_segment` (FR24 · AD-31 · AC5)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * **Command ĐẦU TIÊN mang tiền tố miền `editor.`**, và việc chốt tiền tố đó là một quyết
   * định có tuổi thọ dài hơn story này: Story 2.8/2.9/2.10 sẽ dùng tiếp
   * (`editor.merge_segments`, `editor.split_segment`, `editor.next_segment`…). Ice ký
   * 2026-08-14, Quyết định #4.
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * 🔴 CHỌN HỢP ÂM `Mod+Enter` — và một xung đột ĐÃ BIẾT, ghi ra thay vì để người sau gặp
   * ─────────────────────────────────────────────────────────────────────────────
   * `EXPERIENCE.md:169` đã dùng `⌘↵` cho *"xác nhận nhập"* ở màn xem trước — **cùng ngữ
   * nghĩa "ký duyệt"**, khác bề mặt. Hôm nay `⌘↵` chưa ai đăng ký, nên nó rảnh.
   *
   * ⚠️ **GIỚI HẠN THẬT:** `check:commands` kiểm trùng hợp âm **trên toàn bộ registry**,
   * không theo chế độ. Ngày Epic 6 đăng ký lệnh *"xác nhận nhập"* cũng bằng `⌘↵`, cổng sẽ
   * **đỏ** và một trong hai phải nhường. Món này ghi trong `deferred-work.md` với chủ là
   * **Story 6.2** — nó không được lộ ra dưới dạng một cổng đỏ không ai hiểu.
   *
   * ⚠️ Cổng chỉ kiểm trùng **nội bộ** bộ command; nó **không biết gì** về phím của hệ điều
   * hành. Lưới ở đây là con người — tiền lệ `⌘⌥H` bị macOS nuốt (Ice chốt đổi 2026-08-06).
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * 🔴 VÌ SAO MỘT COMMAND, KHÔNG MỘT `@keydown` TRÊN BỀ MẶT GÕ
   * ─────────────────────────────────────────────────────────────────────────────
   * AD-34 §1 — sàn khả năng tiếp cận là **cấu trúc**, không kỷ luật. Và có một cái bẫy cụ
   * thể ở đây: **Kiểm A của `check:commands` chỉ canh `@click`** (`deferred-work.md §*Deferred from: 1-6-commandregistry-ba-che-do-va-tieu-diem-ban-phim (2026-08-04)*`).
   * Một `@keydown` gọi thẳng hàm dựng một đường thứ hai mà **không cổng nào nhìn thấy** —
   * nên mọi bề mặt phải phát **cùng một** `dispatch('editor.confirm_segment')`.
   *
   * ⚠️ `Mod+Enter` **mang `Meta`/`Ctrl`**, nên nó đi qua được luật vùng gõ của `keys.ts:287`
   * (`lacksPrimaryMod && isTypingZone`) — tức nó vẫn bắn khi con trỏ đang ở trong câu đang
   * gõ, đúng chỗ duy nhất mà thao tác này có nghĩa.
   */
  target.register({
    id: 'editor.confirm_segment',
    labelKey: 'command.editor.confirm_segment',
    keys: ['Mod+Enter'],
    firesInEditingHost: true,
    run: () => {
      if (deps.confirmSegment === undefined) {
        return portMissing('editor.confirm_segment', 'confirmSegment')
      }
      deps.confirmSegment()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 2.5b — `editor.next_untranslated` (AC12 · AC13)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * **Command thứ hai mang tiền tố miền `editor.`** — cùng văn phạm khoá chấm với khoá i18n,
   * đúng thứ Quyết định #4 của Story 2.5 đã chốt cho cả 2.8/2.9/2.10.
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * 🔵 HỢP ÂM ĐÃ ĐỔI 2026-08-18 — `⌥↓` ⇒ `⌘⌥↓`. Story 2.10, Quyết định #1 đường (c), Ice ký
   * ─────────────────────────────────────────────────────────────────────────────
   * **Mệnh đề cũ ở đây đã hết đúng, và nó hết đúng vì một phép đo, không vì một lượt đổi gu.**
   *
   * Bản 2.5b viết rằng việc `Alt` không phải phím bổ trợ chính — nên hợp âm **bị nuốt trong
   * vùng gõ** (`keys.ts:415` + `:510`) — là *"đúng thứ ta cần"*, vì `⌥↓` trong một ô văn bản
   * trên macOS là *"xuống cuối đoạn"* của hệ điều hành. Khối đó cũng **giao món nợ đích danh
   * cho Story 2.10**. Đây là lượt trả.
   *
   * 🔴 **Vế "đúng thứ ta cần" là vế hết đúng, và bàn đo cho nó một con số** *(2026-08-18,
   * WKWebView 605.1.15 — `2-10-ban-do/README.md` §Task 1.3 vòng 2)*. Biến duy nhất khác nhau
   * giữa hai ca là `event.target`:
   *
   * | ca | target | `defaultPrevented` | vạch lề |
   * |---|---|---|---|
   * | `⌥↓` | ô đang gõ | **`false`** | 0 → 0, **không dời** |
   * | `⌥↓` *(đối chứng dương)* | `body` | **`true`** | **0 → 1** |
   *
   * ⇒ Ca **thường nhất** của FR25 — *vừa gõ xong một câu, muốn nhảy tới câu chưa dịch kế tiếp*
   * — là ca caret **đang ở trong vùng gõ**, và ở đó phím **không bắn**. AC12 vẫn "đạt" theo
   * chữ, nhưng tính năng **chết trong tay người dùng**. Một giới hạn có chủ khác một tính năng
   * không dùng được, và 2.5b không có cách nào biết vế nào là vế thật cho tới khi đo.
   *
   * 🔴 **`Mod+Alt+ArrowDown` đi qua `keys.ts:510` sạch, và điều đó cũng ĐO ĐƯỢC** — cùng bàn đo,
   * trong **cùng một ô đang gõ**: `Mod+Enter` cho `defaultPrevented: true` *(đi qua)*,
   * `Alt+ArrowDown` cho `false` *(bị nuốt)*, và `F9` chưa đăng ký cho `false` *(đối chứng ÂM —
   * nó chứng minh `true` ở hàng đầu là tín hiệu thật, không phải giá trị mặc định)*.
   *
   * ⚠️ **Vì sao KHÔNG đi đường "cửa thứ hai ở `onEditKeydown`"** *(khuôn `Escape`,
   * và nó rẻ hơn)*: đường ấy **giữ** `⌥↓` nên nó **cướp** *"xuống cuối đoạn"* của
   * macOS, và vế *"`preventDefault()` có chặn nổi một phím THẬT không"* là mệnh đề **không
   * đường nghiệm thu nào của dự án đóng được** — mọi sự kiện driver mang `isTrusted: false`, và
   * một sự kiện không tin cậy **không có default action**, nên phép kiểm sẽ trả *"chặn được"*
   * trên mọi engine kể cả engine không cho chặn. Ký đường đó là ký một mệnh đề chưa ai kiểm.
   *
   * 🔵 **Rủi ro *"mồ côi phím người dùng đã gán"* KHÔNG xảy ra, và đó là một mệnh đề về KIỂU:**
   * `ChordOverrides` là `Record<CommandId, readonly string[]>` (`keys.ts:457`) — khoá theo
   * **id**. Lượt này giữ **nguyên id** `editor.next_untranslated`, chỉ đổi `keys`, và
   * `createKeymap` ưu tiên `overrides` qua `hasOwnProperty` (`:474-477`). ⇒ Ai đã tự gán phím
   * thì **giữ nguyên phím của họ**; chỉ **mặc định** đổi.
   *
   * ⚠️ Khớp bằng `event.code` (`ArrowDown`) nên việc `⌥↓` sinh một ký tự lạ trên macOS không
   * thành vấn đề — xem `keys.ts` §"KHỚP BẰNG `event.code`". Bàn đo xác nhận driver giao đúng
   * `code: "ArrowDown"`, khác ca `⌘/` của 2.8 nơi nó giao `code: "/"` thay vì `"Slash"`.
   */
  target.register({
    id: 'editor.next_untranslated',
    firesInEditingHost: true,
    labelKey: 'command.editor.next_untranslated',
    keys: ['Mod+Alt+ArrowDown'],
    run: () => {
      if (deps.goToNextUntranslated === undefined) {
        return portMissing('editor.next_untranslated', 'goToNextUntranslated')
      }
      // 🔵 STORY 2.10 · AC6 — `console.info` ĐÃ GỠ, và đó là chỗ AC6 đang hỏng trước lượt này.
      //
      // Bản cũ ghi `console.info('[grid] khong con cau chua dich nao…')` khi không dời được.
      // Theo định nghĩa của dự án, `console` **là** im lặng: người dùng bấm phím và **không một
      // pixel nào đổi**. AC6 đòi *"báo rõ điều đó thay vì im lặng không làm gì"* ⇒ mệnh đề ấy
      // **không đạt** cho tới hôm nay.
      //
      // 🔴 Câu báo nay đi vào `editorNavNotice` và ra `StatusBar.vue` — cùng hạ tầng, cùng bất
      // biến *"thao tác vừa xảy ra sở hữu thanh trạng thái"* với hai ô nhớ đã có. Vế đó nằm
      // trọn trong `editorPanelState.ts`, nên chỗ này chỉ gọi **một** hàm và không kiểm gì.
      deps.goToNextUntranslated()
    },
  })

  target.register({
    id: 'editor.next_unconfirmed',
    firesInEditingHost: true,
    labelKey: 'command.editor.next_unconfirmed',
    run: () => {
      if (deps.goToNextUnconfirmed === undefined) {
        return portMissing('editor.next_unconfirmed', 'goToNextUnconfirmed')
      }
      deps.goToNextUnconfirmed()
    },
  })

  target.register({
    id: 'editor.prev_unconfirmed',
    firesInEditingHost: true,
    labelKey: 'command.editor.prev_unconfirmed',
    run: () => {
      if (deps.goToPrevUnconfirmed === undefined) {
        return portMissing('editor.prev_unconfirmed', 'goToPrevUnconfirmed')
      }
      deps.goToPrevUnconfirmed()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 2.10 — `editor.next_segment` · `editor.prev_segment` (FR25 · AC1 · AC2 · AC9)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * 🔴 KHÔNG PHÍM MẶC ĐỊNH — Quyết định #2 đường (c), Ice ký 2026-08-18
   * ─────────────────────────────────────────────────────────────────────────────
   * `keys` **vắng mặt**, có chủ ý. AC9 đòi *"đều là command đăng ký, gán phím được"* — nó
   * **không** đòi một phím mặc định cụ thể, và đăng ký ở đây là đủ cả hai vế: lệnh chạy được
   * qua `dispatch`, và nó hiện trong bảng phím của Story 1.21 để người dùng tự gán.
   *
   * ⚠️ **Phân biệt ba trạng thái của `keys`, và nó có nghĩa** (`keys.ts:444-455`): `keys`
   * **vắng mặt** ở đây nghĩa *"spec không đề xuất phím nào"*, khác hẳn một `overrides[id] = []`
   * của người dùng — cái sau nghĩa *"thao tác này CỐ Ý không có phím"*. Hai câu khác nhau, và
   * `hasOwnProperty` là chỗ chúng được phân biệt.
   *
   * ⚠️ Đường bị loại và lý do: **(a)** `⌥↑`/`⌥↓`-đối xứng thừa hưởng nguyên vấn đề của Quyết
   * định #1 *(và `⌥↓` đã bị chiếm — `createKeymap` **ném** khi hai command giành một hợp âm)*;
   * **(b)** một hợp âm mang `Mod` thì chạy được ở mọi chỗ, nhưng nó buộc một **hàng mới** vào
   * bảng Phím của `EXPERIENCE.md` — tài liệu thuộc quyền Ice — cho một hợp âm bốn ngón chưa ai
   * xin.
   *
   * 🔴 **Hai lệnh riêng, không một lệnh nhận tham số hướng.** Cùng lý lẽ mà Quyết định #3 của
   * Story 2.5c đã chốt cho `omit`/`restore`: một id **là** thứ người dùng gán phím vào và thấy
   * trong bảng phím tắt, nên *"segment kế tiếp"* và *"segment trước đó"* phải là hai dòng đọc
   * được ở đó. Hai `run` này khác nhau đúng một lời gọi — nhưng chúng khác nhau **ở tầng người
   * dùng**, và đó là tầng quyết định hình dạng registry.
   */
  target.register({
    id: 'editor.next_segment',
    firesInEditingHost: true,
    labelKey: 'command.editor.next_segment',
    pointer: { kind: 'focus', reason: 'Chỉ dời caret sang segment kế, segment tự bấm được.' },
    run: () => {
      if (deps.goToNextSegment === undefined) {
        return portMissing('editor.next_segment', 'goToNextSegment')
      }
      // AC7 — biên Chương báo bằng `editorNavNotice`, xem nhánh `editor.next_untranslated`.
      deps.goToNextSegment()
    },
  })

  target.register({
    id: 'editor.prev_segment',
    firesInEditingHost: true,
    labelKey: 'command.editor.prev_segment',
    pointer: { kind: 'focus', reason: 'Chỉ dời caret sang segment trước, segment tự bấm được.' },
    run: () => {
      if (deps.goToPrevSegment === undefined) {
        return portMissing('editor.prev_segment', 'goToPrevSegment')
      }
      deps.goToPrevSegment()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 2.11 — `editor.next_chapter` · `editor.prev_chapter` (FR26, AC1 · AC2 · AC6)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * **HAI id**, cùng khuôn `editor.next_segment`/`prev_segment` ngay trên: *"một id **là** thứ
   * người dùng gán phím vào và thấy trong bảng phím tắt"* (Quyết định #3 của Story 2.5c).
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * 🔴 VÌ SAO `Mod+Alt+]` / `Mod+Alt+[` — và vì sao KHÔNG `⌥←`/`⌥→` trần
   * ─────────────────────────────────────────────────────────────────────────────
   * Ice ký Quyết định #6, hai nửa, ngày 2026-08-18. Ba đường bị loại, mỗi đường một lý do
   * **đo được**:
   *
   * ① **`⌥←`/`⌥→` trần — CHẾT ở đúng ca thường nhất của FR26.** `keys.ts:510` bỏ mọi hợp âm
   *    `lacksPrimaryMod` khi `isTypingZone(event.target)`, và ca thường nhất của *"sang Chương
   *    sau"* là **người dùng vừa gõ xong câu cuối** ⇒ caret **đang** trong một ô bản dịch
   *    (`isContentEditable`) ⇒ phím không bắn. Đây **không** một suy luận: Story 2.10 đã đo
   *    thật trên WKWebView 605.1.15 và **lật một chữ ký** vì đúng chuyện này (`⌥↓` → `⌘⌥↓`,
   *    số đo ở `:1092-1112`).
   *
   * ② 🔴 **Và "chỗ đã đặt trước" cho `⌥←`/`⌥→` DỰA TRÊN MỘT LƯỢT ĐỌC NHẦM — đo lại 2026-08-18.**
   *    `deferred-work.md §*Deferred from: 1-6-commandregistry-ba-che-do-va-tieu-diem-ban-phim (2026-08-04)*` (Story 1.14) viết *"không đụng `⌥←` `⌥→` trần (Chương trước/sau
   *    — `EXPERIENCE.md:148`, Story 2.11)"*. Dòng 148 của tệp đó **nay là đoạn Auto-Lookup**;
   *    hàng thật `| ⌥← ⌥→ | Chương trước / sau trong cùng lần nhập |` nằm ở **`:184`**, và nó
   *    thuộc bảng *"Sửa ranh giới bóc"* (`:174-186`) — tức **màn xem trước NHẬP**, UX-DR33,
   *    không phải Workspace. Bảng Phím của **Workspace** (`:261-269`) không
   *    một hàng nào cho chuyển Chương. ⇒ `⌥←`/`⌥→` **chưa bao giờ** được đặt chỗ ở đây.
   *
   * ③ **Không phím mặc định** (khuôn `editor.next_segment`, chữ ký #2(c) của 2.10) — loại, vì
   *    story này **không** có bề mặt bấm được nào, nên FR26 *("mạch làm việc không bị cắt")*
   *    sẽ chỉ với tới được **sau khi** người dùng tự gán phím ở màn hình phím tắt.
   *
   * ⇒ Cặp ngoặc mang `Mod`, nên chúng đi qua `keys.ts:510` **sạch** — cùng lý lẽ đã ghi cho
   * `editor.omit_segment`/`restore_segment` ở `:1208-1214`. Đo trên bộ 49 command trước lượt
   * này: `Mod+Alt` đang dùng `1` `2` `←` `→` `↓` `O` `J` `V` `L` `S` `X` `R` `P` `U` —
   * `BracketLeft`/`BracketRight` **chưa ai chiếm**, và cả hai đã có sẵn hàng trong
   * `NAMED_CODES` (`keys.ts:121-122`) lẫn bảng ký hiệu hiển thị (`:299-300`).
   *
   * ⚠️ **Họ `editor.*`, không một họ `chapter.*` mới** (nửa sau của chữ ký #6): mọi lệnh của
   * lưới sống ở đây, và người dùng tìm chúng cạnh `editor.next_segment` trong bảng phím tắt.
   * 🔴 Đổi id về sau là **mồ côi phím người dùng đã gán, im lặng** — `ScopeKind::Shortcut` lưu
   * **theo id** (`kinds.rs:200-204`). Chốt một lần, và đây là lần đó.
   */
  target.register({
    id: 'editor.next_chapter',
    firesInEditingHost: true,
    labelKey: 'command.editor.next_chapter',
    keys: ['Mod+Alt+BracketRight'],
    run: () => {
      if (deps.goToNextChapter === undefined) {
        return portMissing('editor.next_chapter', 'goToNextChapter')
      }
      // AC4 — biên Chương báo bằng `editorNavNotice`; xem hợp đồng `void` ở [`CommandDeps`].
      deps.goToNextChapter()
    },
  })

  target.register({
    id: 'editor.prev_chapter',
    firesInEditingHost: true,
    labelKey: 'command.editor.prev_chapter',
    keys: ['Mod+Alt+BracketLeft'],
    run: () => {
      if (deps.goToPrevChapter === undefined) {
        return portMissing('editor.prev_chapter', 'goToPrevChapter')
      }
      deps.goToPrevChapter()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 2.5c — `editor.omit_segment` · `editor.restore_segment` (FR133, AC1 · AC4)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * **HAI** command, không một command bập bênh — Quyết định #3 đường (b), Ice ký 2026-08-15.
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * 🔴 VÌ SAO HAI CHỨ KHÔNG MỘT, và vì sao tiền lệ trong kho KHÔNG quyết hộ
   * ─────────────────────────────────────────────────────────────────────────────
   * `editor.confirm_segment` là một chiều — bỏ xác nhận xảy ra **ngầm** khi người dùng sửa
   * văn bản (`unconfirm_edited_segments`), nên nó không cần một lệnh nghịch và không phải
   * khuôn cho một cờ **đảo ngược tường minh** như AC4 đòi.
   *
   * Cái giá của một lệnh bập bênh nằm ở **bảng phím tắt** (Story 1.21): mỗi hàng hiện một
   * nhãn, và một nhãn *"Cắt bỏ / bỏ cắt bỏ"* không nói được phím sắp làm gì — nó phụ thuộc
   * một trạng thái mà bảng phím tắt không nhìn thấy. Hai lệnh cho hai nhãn đọc thẳng ra
   * hành động, và người dùng gán lại được **riêng từng cái**.
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * ⚠️ VÌ SAO `Mod+Alt+…` CHỨ KHÔNG MỘT HỢP ÂM KHÔNG CÓ `Mod`
   * ─────────────────────────────────────────────────────────────────────────────
   * Thao tác này có nghĩa **ở đúng chỗ người dùng đang gõ** — con trỏ nằm trong ô bản dịch.
   * Một hợp âm thiếu phím bổ trợ chính bị nuốt trong vùng gõ (`keys.ts:287`
   * `lacksPrimaryMod && isTypingZone`), tức phím sẽ **không bao giờ bắn** ở đúng chỗ nó cần
   * bắn — cùng giới hạn mà `editor.next_untranslated` đã phải ghi ra ở trên. `Mod+Alt+X` và
   * `Mod+Alt+R` mang `Mod`, nên chúng đi qua.
   *
   * ⚠️ Hai hợp âm này **chưa ai chiếm**: `Mod+Alt` hôm nay dùng `1` `2` `←` `→` `O` `J` `V`
   * `L` `S`. Phép kiểm trùng hợp âm (`conflictFor`) chạy trên **toàn registry**, không theo
   * chế độ, nên một lượt trùng sẽ lộ ra ngay ở `register()`.
   */
  for (const [id, omitted, chord] of [
    ['editor.omit_segment', true, 'Mod+Alt+X'],
    ['editor.restore_segment', false, 'Mod+Alt+R'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: [chord],
      run: () => {
        if (deps.setSegmentOmitted === undefined) {
          return portMissing(id, 'setSegmentOmitted')
        }
        deps.setSegmentOmitted(omitted)
      },
    })
  }

  // ── Story 2.5d — CỜ KẾT ĐOẠN CỦA BẢN DỊCH (FR134 · AD-46) ────────────────────
  //
  // **HAI** command, không một command bập bênh — Quyết định #3 đường (c), Ice ký 2026-08-15.
  //
  // 🔴 Cùng lý do nguyên văn với `editor.omit_segment`/`editor.restore_segment` ngay trên, và
  // lần này nó là một tiền lệ **đã được kiểm**: Quyết định #3 của Story 2.5c bác hình dạng
  // bập bênh vì *"nhãn của một phím bập bênh không nói được nó sắp làm gì"*, và bảng phím tắt
  // của Story 1.21 hiện đúng một nhãn cho mỗi hàng.
  //
  // ⚠️ Hợp âm mang `Mod`, cùng lý do đã ghi ở trên: một hợp âm thiếu phím bổ trợ chính bị nuốt
  // trong vùng gõ (`keys.ts` — `lacksPrimaryMod && isTypingZone`), tức nó sẽ **không bao giờ
  // bắn** ở đúng chỗ nó cần bắn — con trỏ đang nằm trong ô bản dịch.
  //
  // ⚠️ `Mod+Alt+P` và `Mod+Alt+U` **chưa ai chiếm**: `Mod+Alt` hôm nay dùng `1` `2` `←` `→`
  // `O` `J` `V` `L` `S` `X` `R`. `conflictFor` chạy trên **toàn registry** (không theo chế
  // độ), nên một lượt trùng lộ ra ngay ở `register()`.
  for (const [id, endsParagraph, chord] of [
    ['editor.end_target_paragraph', true, 'Mod+Alt+P'],
    ['editor.join_target_paragraph', false, 'Mod+Alt+U'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: [chord],
      run: () => {
        if (deps.setSegmentParagraphEnd === undefined) {
          return portMissing(id, 'setSegmentParagraphEnd')
        }
        deps.setSegmentParagraphEnd(endsParagraph)
      },
    })
  }
  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 2.8 — GỘP và TÁCH segment tường minh (FR78 · AD-5 · AC8)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * **AC8 nguyên văn:** *"`⌘M` và `⌘/` là command đã đăng ký, **không phải hệ quả phụ của
   * việc gõ**"*. Hai lời gọi `register()` dưới đây **là** vế nghiệm thu của AC đó —
   * `check:commands` Kiểm A canh mệnh đề ấy trên toàn cây.
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * 🔴 HAI CÁI TÊN, VÀ MỘT TRONG HAI ĐÃ CÓ CHỮ KÝ TỪ 2026-08-14
   * ─────────────────────────────────────────────────────────────────────────────
   * `mockups/settings.html:276-277` viết `editor.segment.merge` / `editor.segment.split`;
   * doc-comment ở đầu khối `editor.confirm_segment` — **Ice ký 2026-08-14, Quyết định #4 của
   * Story 2.5** — khai đích danh `editor.merge_segments` / `editor.split_segment`.
   *
   * **Ice chốt 2026-08-17: theo chữ ký cũ.** Lý do không phải thâm niên: command id nằm
   * trong **bảng keybinding của người dùng** (Story 1.21, `global.db` loại `shortcut`), nên
   * một lượt đổi tên về sau **mồ côi phím tắt người dùng đã gán, IM LẶNG** — đúng bài học
   * Quyết định #5 của Story 2.5b. ⇒ `mockups/settings.html` là tài liệu phải sửa, và nó đã
   * được sửa cùng lượt này.
   *
   * ─────────────────────────────────────────────────────────────────────────────
   * ⚠️ HỢP ÂM: BA TÀI LIỆU NÓI BA ĐIỀU, và bảng Phím là bản CŨ
   * ─────────────────────────────────────────────────────────────────────────────
   * FR78 *(AC — nguồn chính thức)* và `EXPERIENCE.md:169` đều `⌘M`/`⌘/`;
   * chỉ bảng Phím `EXPERIENCE.md:267` viết `⌘T` cho tách. Ice chốt theo **AC**, và
   * `EXPERIENCE.md:267` đã sửa tại chỗ kèm 🔵 + ngày.
   *
   * ⚠️ **Cả hai hợp âm rảnh hôm nay** — đo 2026-08-17: `grep KeyM` trên `src/commands/**` cho
   * **0**; `Slash` chỉ có trong bảng tra `NAMED_CODES`/`KEY_GLYPHS` (`keys.ts:114, 292`),
   * chưa command nào dùng. `conflictFor` chạy trên **toàn registry**, không theo chế độ, nên
   * một lượt trùng lộ ra ngay ở `register()`.
   *
   * 🔴 **MỘT XUNG ĐỘT TƯƠNG LAI, ghi ra hôm nay thay vì để nó nổ im lặng ở Epic 7:**
   * `mockups/tm-manage.html:128` dùng `⌘M` mở màn hình **Quản lý TM**. Va chạm đó chưa xảy
   * ra *(Quản lý TM là Epic 7)*, và tài liệu **chưa từng gọi tên nó** — trong khi xung đột
   * `⌘⇧T` thì `settings.html:274-275` đã đánh dấu bằng `class="conflict"`. Món nợ có chủ
   * **Epic 7** đã vào `deferred-work.md`.
   *
   * ⚠️ Hai hợp âm mang `Mod`, nên chúng đi qua được luật vùng gõ (`keys.ts:415` —
   * `lacksPrimaryMod = !meta && !ctrl`): chúng vẫn bắn khi caret đang nằm trong ô bản dịch,
   * đúng chỗ duy nhất hai thao tác này có nghĩa.
   */
  //
  // 🔵 **STORY 2.9, AC8 — `editor.clear_source_cuts` KHÔNG mang `Mod`, và đó là một ngoại lệ
  // CÓ ĐO, không một lượt quên.** `Escape` là phím lui theo quy ước của mọi trình soạn thảo;
  // gắn nó sau một phím bổ trợ là đặt một quy ước riêng cho một thao tác quen thuộc.
  // 🔴 **Hệ quả phải ghi ra:** vì thiếu `Mod`, `keys.ts:510` **chặn** hợp âm này khi tiêu điểm
  // nằm trong vùng gõ — tức ở đúng chỗ người dùng đang đứng sau khi vừa gõ. Command này vì thế
  // **một mình không đủ**, và `GridPanel.vue::onEditKeydown` bắt `Escape` trực tiếp rồi
  // `dispatch` **chính id này**. Hai cửa, MỘT command.
  // ⇒ Đăng ký ở đây **không thừa**: nó là thứ làm phím gán lại được (FR22) và hiện trong bảng
  //   phím của Story 1.21. Gỡ nó đi là rút một tính năng, không dọn một dòng.
  //
  // 🔵 **THÊM Story 5.8 — `editor.split_chapter`, `Mod+Shift+Slash`.** Đọc ra thành *"cùng
  // thao tác [tách], một tầng lớn hơn [Chương thay vì câu]"* — tiền lệ đầy đủ là chính
  // `editor.split_segment` ngay trên (`Mod+Slash`), và nó mang `Mod` nên đi qua được luật
  // vùng gõ (`keys.ts:415`) đúng như hai hợp âm kia. Đo 2026-08-29: `grep 'Mod+Shift+'` trên
  // `src/commands/index.ts` (bản TRƯỚC lượt sửa này) cho **0** — hợp âm còn hoàn toàn trống,
  // không xung đột nào cần ghi.
  for (const [id, port, chord] of [
    ['editor.merge_segments', 'mergeSegments', 'Mod+M'],
    ['editor.split_segment', 'splitSegment', 'Mod+Slash'],
    ['editor.clear_source_cuts', 'clearSourceCuts', 'Escape'],
    ['editor.split_chapter', 'splitChapter', 'Mod+Shift+Slash'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: [chord],
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }

  target.register({
    id: 'editor.sentence_menu.open',
    labelKey: 'command.editor.sentence_menu.open',
    keys: [],
    run: () => {
      if (deps.openSentenceMenu === undefined) return portMissing('editor.sentence_menu.open', 'openSentenceMenu')
      deps.openSentenceMenu()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 3.3 — "THÊM NHANH THUẬT NGỮ" (FR48)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `glossary.add_term` là điểm vào DUY NHẤT có phím mặc định — `Mod+Alt+G`, họ phím
   * `Mod+Alt+…` đã dùng cho preset bố cục/đi lại panel (Story 1.14) và tab Nguyên văn
   * (Story 1.16). Đo 2026-08-20: `grep` trên hằng số hợp âm của tệp này = 0, hợp âm còn
   * trống.
   *
   * `glossary.save_term`/`glossary.close_quick_add` giữ **0 hợp âm mặc định** — cùng chủ ý
   * với `attribution.close`/`settings.close`/`history.close`: `↵`/`Esc` xử lý bằng một
   * handler CỤC BỘ trong `GlossaryQuickAdd.vue` (Kiểm A của `check:commands` nói nguyên văn
   * "chỉ `@click`" — `@keydown`/`@submit` không thuộc luật đó, nên chúng được xử lý tự do).
   * Hai command này tồn tại để nút Lưu/Huỷ có một `dispatch('<id>')` hợp lệ (AC1) VÀ để
   * màn hình phím tắt (Story 1.21) liệt kê được cả hai thao tác.
   */
  target.register({
    id: 'glossary.add_term',
    labelKey: 'command.glossary.add_term',
    keys: ['Mod+Alt+G'],
    run: () => {
      if (deps.openGlossaryQuickAdd === undefined) {
        return portMissing('glossary.add_term', 'openGlossaryQuickAdd')
      }
      if (deps.currentSelectionForGlossary === undefined) {
        return portMissing('glossary.add_term', 'currentSelectionForGlossary')
      }
      deps.openGlossaryQuickAdd(deps.currentSelectionForGlossary())
    },
  })
  target.register({
    id: 'glossary.save_term',
    labelKey: 'command.glossary.save_term',
    keys: undefined,
    run: () => {
      if (deps.saveGlossaryQuickAdd === undefined) return portMissing('glossary.save_term', 'saveGlossaryQuickAdd')
      deps.saveGlossaryQuickAdd()
    },
  })
  target.register({
    id: 'glossary.close_quick_add',
    labelKey: 'command.glossary.close_quick_add',
    keys: undefined,
    run: () => {
      if (deps.closeGlossaryQuickAdd === undefined) {
        return portMissing('glossary.close_quick_add', 'closeGlossaryQuickAdd')
      }
      deps.closeGlossaryQuickAdd()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 3.5 — "CÀI ĐẶT NGƯỠNG QUÉT GLOSSARY" (FR47), lớp phủ thứ tư
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `glossary.settings.open` là điểm vào có phím mặc định — `Mod+Alt+T` (họ `Mod+Alt+…`
   * đã dùng cho `glossary.add_term`/preset bố cục/đi lại panel/tab Nguyên văn). Đo
   * 2026-08-22: `grep` trên hằng số hợp âm của tệp này cho `Mod+Alt+T` = 0, còn trống.
   * Nó mở Cài đặt ở mục Glossary — không còn lớp phủ riêng.
   *
   * `glossary.settings.save` giữ **0 hợp âm mặc định** — cùng chủ ý với
   * `glossary.save_term`: `↵` xử lý bằng `@submit` của form trong mục Glossary. Command này
   * tồn tại để nút Lưu có một `dispatch('<id>')` hợp lệ (Kiểm A) VÀ để màn hình phím tắt
   * liệt kê được thao tác.
   */
  target.register({
    id: 'glossary.settings.open',
    palette: true,
    labelKey: 'command.glossary.settings.open',
    pointer: { kind: 'via', reason: 'Cài đặt mở ra có mục Glossary.', via: 'settings.open' },
    keys: ['Mod+Alt+T'],
    run: () => {
      if (deps.openGlossarySettings === undefined) {
        return portMissing('glossary.settings.open', 'openGlossarySettings')
      }
      deps.openGlossarySettings()
    },
  })
  target.register({
    id: 'glossary.settings.save',
    labelKey: 'command.glossary.settings.save',
    keys: undefined,
    run: () => {
      if (deps.saveGlossarySettings === undefined) {
        return portMissing('glossary.settings.save', 'saveGlossarySettings')
      }
      deps.saveGlossarySettings()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 3.6 — "TRẠNG THÁI CHỜ CHỐT VÀ DẢI MỌC CHỐT LẦN ĐẦU GẶP" (FR114)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `glossary.confirm.focus` là đường DUY NHẤT dải nhận tiêu điểm — nó cố ý KHÔNG cướp tiêu
   * điểm lúc mọc (§Boundaries của spec), nên toàn bộ thao tác "vào dải bằng bàn phím" đi qua
   * ĐÚNG một hợp âm mặc định — `Mod+Alt+C` (đo 2026-08-22: `grep` trên hằng số hợp âm của tệp
   * này = 0, còn trống).
   *
   * `glossary.confirm.save`/`glossary.confirm.defer` giữ **0 hợp âm mặc định** — cùng chủ ý
   * với `glossary.save_term`/`glossary.close_quick_add`: `↵`/`Esc` xử lý bằng một handler CỤC
   * BỘ trong `GlossaryConfirmStrip.vue` (Kiểm A của `check:commands` chỉ canh `@click`). Hai
   * command này tồn tại để nút Lưu/Để sau có một `dispatch('<id>')` hợp lệ VÀ để màn hình
   * phím tắt liệt kê được cả ba thao tác.
   */
  target.register({
    id: 'glossary.confirm.focus',
    labelKey: 'command.glossary.confirm.focus',
    pointer: { kind: 'focus', reason: 'Chỉ dời tiêu điểm vào dải xác nhận Glossary, dải này tự bấm được.' },
    keys: ['Mod+Alt+C'],
    run: () => {
      if (deps.focusGlossaryConfirmStrip === undefined) {
        return portMissing('glossary.confirm.focus', 'focusGlossaryConfirmStrip')
      }
      // `currentSelectionForGlossary` là ĐỌC, không bắt buộc — thiếu nó chỉ mất phần điền
      // sẵn (dải vẫn vào được, ô nhập rỗng), nên đây KHÔNG phải một `portMissing`.
      deps.focusGlossaryConfirmStrip(deps.currentSelectionForGlossary?.() ?? '')
    },
  })
  target.register({
    id: 'glossary.confirm.save',
    labelKey: 'command.glossary.confirm.save',
    keys: undefined,
    run: () => {
      if (deps.saveGlossaryConfirmStrip === undefined) {
        return portMissing('glossary.confirm.save', 'saveGlossaryConfirmStrip')
      }
      deps.saveGlossaryConfirmStrip()
    },
  })
  target.register({
    id: 'glossary.confirm.defer',
    labelKey: 'command.glossary.confirm.defer',
    keys: undefined,
    run: () => {
      if (deps.deferGlossaryConfirmStrip === undefined) {
        return portMissing('glossary.confirm.defer', 'deferGlossaryConfirmStrip')
      }
      deps.deferGlossaryConfirmStrip()
    },
  })
  target.register({
    id: 'glossary.confirm.undo',
    labelKey: 'command.glossary.confirm.undo',
    keys: undefined,
    run: () => {
      if (deps.undoGlossaryConfirmStrip === undefined) {
        return portMissing('glossary.confirm.undo', 'undoGlossaryConfirmStrip')
      }
      deps.undoGlossaryConfirmStrip()
    },
  })

  target.register({
    id: 'tm.concordance',
    labelKey: 'command.tm.concordance',
    keys: ['F3', 'Mod+Alt+N'],
    run: () => {
      if (deps.openTmConcordance === undefined) return portMissing('tm.concordance', 'openTmConcordance')
      deps.openTmConcordance()
    },
  })

  // Fuzzy TM strip: Esc and the arrows are local to the strip, so only the entry chord is bound.
  target.register({
    id: 'tm.fuzzy.focus',
    labelKey: 'command.tm.fuzzy.focus',
    pointer: { kind: 'focus', reason: 'Chỉ dời tiêu điểm vào dải TM gần đúng, dải này tự bấm được.' },
    keys: ['Mod+Alt+E'],
    run: () => {
      if (deps.focusTmFuzzyStrip === undefined) {
        return portMissing('tm.fuzzy.focus', 'focusTmFuzzyStrip')
      }
      deps.focusTmFuzzyStrip()
    },
  })
  target.register({
    id: 'tm.fuzzy.next',
    labelKey: 'command.tm.fuzzy.next',
    pointer: { kind: 'aim', reason: 'Bước con trỏ trên danh sách mà chuột nhắm thẳng được từng mục.', at: 'src/TmFuzzyStrip.vue' },
    keys: undefined,
    run: () => {
      if (deps.nextTmFuzzyRow === undefined) {
        return portMissing('tm.fuzzy.next', 'nextTmFuzzyRow')
      }
      deps.nextTmFuzzyRow()
    },
  })
  target.register({
    id: 'tm.fuzzy.prev',
    labelKey: 'command.tm.fuzzy.prev',
    pointer: { kind: 'aim', reason: 'Bước con trỏ trên danh sách mà chuột nhắm thẳng được từng mục.', at: 'src/TmFuzzyStrip.vue' },
    keys: undefined,
    run: () => {
      if (deps.prevTmFuzzyRow === undefined) {
        return portMissing('tm.fuzzy.prev', 'prevTmFuzzyRow')
      }
      deps.prevTmFuzzyRow()
    },
  })
  target.register({
    id: 'tm.fuzzy.accept',
    labelKey: 'command.tm.fuzzy.accept',
    keys: undefined,
    run: () => {
      if (deps.acceptTmFuzzyRow === undefined) {
        return portMissing('tm.fuzzy.accept', 'acceptTmFuzzyRow')
      }
      deps.acceptTmFuzzyRow()
    },
  })
  target.register({
    id: 'tm.fuzzy.confirm_overwrite',
    labelKey: 'command.tm.fuzzy.confirm_overwrite',
    keys: undefined,
    run: () => {
      if (deps.confirmTmFuzzyOverwrite === undefined) {
        return portMissing('tm.fuzzy.confirm_overwrite', 'confirmTmFuzzyOverwrite')
      }
      deps.confirmTmFuzzyOverwrite()
    },
  })
  target.register({
    id: 'tm.fuzzy.hide',
    labelKey: 'command.tm.fuzzy.hide',
    keys: undefined,
    run: () => {
      if (deps.hideTmFuzzyStrip === undefined) {
        return portMissing('tm.fuzzy.hide', 'hideTmFuzzyStrip')
      }
      deps.hideTmFuzzyStrip()
    },
  })
  target.register({
    id: 'tm.fuzzy.toggle_full',
    labelKey: 'command.tm.fuzzy.toggle_full',
    keys: undefined,
    run: () => {
      if (deps.toggleTmFuzzyFull === undefined) {
        return portMissing('tm.fuzzy.toggle_full', 'toggleTmFuzzyFull')
      }
      deps.toggleTmFuzzyFull()
    },
  })
  target.register({
    id: 'tm.settings.save',
    labelKey: 'command.tm.settings.save',
    keys: undefined,
    run: () => {
      if (deps.saveTmSettings === undefined) {
        return portMissing('tm.settings.save', 'saveTmSettings')
      }
      deps.saveTmSettings()
    },
  })

  // Dispatched by the Work page action bar `Xuất…` button; no default chord.
  target.register({
    id: 'export.open',
    labelKey: 'command.export.open',
    keys: undefined,
    run: () => {
      if (deps.openExport === undefined) return portMissing('export.open', 'openExport')
      deps.openExport()
    },
  })
  target.register({
    id: 'export.close',
    labelKey: 'command.export.close',
    keys: undefined,
    run: () => {
      if (deps.closeExport === undefined) return portMissing('export.close', 'closeExport')
      deps.closeExport()
    },
  })
  target.register({
    id: 'export.copy_chapter',
    palette: true,
    labelKey: 'command.export.copy_chapter',
    keys: undefined,
    run: () => {
      if (deps.copyOpenChapter === undefined) return portMissing('export.copy_chapter', 'copyOpenChapter')
      deps.copyOpenChapter()
    },
  })
  target.register({
    id: 'export.copy_scope',
    labelKey: 'command.export.copy_scope',
    keys: undefined,
    run: () => {
      if (deps.copyExportScope === undefined) return portMissing('export.copy_scope', 'copyExportScope')
      deps.copyExportScope()
    },
  })
  target.register({
    id: 'export.run',
    labelKey: 'command.export.run',
    keys: undefined,
    run: () => {
      if (deps.runExport === undefined) return portMissing('export.run', 'runExport')
      deps.runExport()
    },
  })
  target.register({
    id: 'export.reviewer_import.open',
    labelKey: 'command.export.reviewer_import.open',
    keys: undefined,
    run: () => {
      if (deps.openReviewerImportPreview === undefined) return portMissing('export.reviewer_import.open', 'openReviewerImportPreview')
      deps.openReviewerImportPreview()
    },
  })
  target.register({
    id: 'export.reviewer_import.confirm',
    labelKey: 'command.export.reviewer_import.confirm',
    keys: undefined,
    run: () => {
      if (deps.confirmReviewerImportPreview === undefined) return portMissing('export.reviewer_import.confirm', 'confirmReviewerImportPreview')
      deps.confirmReviewerImportPreview()
    },
  })
  target.register({
    id: 'export.reviewer_import.cancel',
    labelKey: 'command.export.reviewer_import.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelReviewerImportPreview === undefined) return portMissing('export.reviewer_import.cancel', 'cancelReviewerImportPreview')
      deps.cancelReviewerImportPreview()
    },
  })
  target.register({
    id: 'review.open',
    labelKey: 'command.review.open',
    keys: ['Mod+Alt+3'],
    run: () => {
      if (deps.openReviewMode === undefined) return portMissing('review.open', 'openReviewMode')
      deps.openReviewMode()
    },
  })
  target.register({
    id: 'review.close',
    labelKey: 'command.review.close',
    keys: undefined,
    run: () => {
      if (deps.closeReviewMode === undefined) return portMissing('review.close', 'closeReviewMode')
      deps.closeReviewMode()
    },
  })
  target.register({
    id: 'review.diff_next',
    labelKey: 'command.review.diff_next',
    keys: ['Alt+ArrowDown'],
    run: () => {
      if (deps.reviewDiffNext === undefined) return portMissing('review.diff_next', 'reviewDiffNext')
      deps.reviewDiffNext()
    },
  })
  target.register({
    id: 'review.diff_prev',
    labelKey: 'command.review.diff_prev',
    keys: ['Alt+ArrowUp'],
    run: () => {
      if (deps.reviewDiffPrev === undefined) return portMissing('review.diff_prev', 'reviewDiffPrev')
      deps.reviewDiffPrev()
    },
  })
  target.register({
    id: 'review.accept_change',
    labelKey: 'command.review.accept_change',
    keys: ['Alt+Enter'],
    run: () => {
      if (deps.reviewAcceptChange === undefined) return portMissing('review.accept_change', 'reviewAcceptChange')
      deps.reviewAcceptChange()
    },
  })
  target.register({
    id: 'review.skip_change',
    labelKey: 'command.review.skip_change',
    keys: ['Alt+Backspace'],
    run: () => {
      if (deps.reviewSkipChange === undefined) return portMissing('review.skip_change', 'reviewSkipChange')
      deps.reviewSkipChange()
    },
  })
  target.register({
    id: 'review.accept_overwrite',
    labelKey: 'command.review.accept_overwrite',
    keys: undefined,
    run: () => {
      if (deps.reviewConfirmAccept === undefined) return portMissing('review.accept_overwrite', 'reviewConfirmAccept')
      deps.reviewConfirmAccept()
    },
  })
  target.register({
    id: 'review.accept_keep',
    labelKey: 'command.review.accept_keep',
    keys: undefined,
    run: () => {
      if (deps.reviewCancelAccept === undefined) return portMissing('review.accept_keep', 'reviewCancelAccept')
      deps.reviewCancelAccept()
    },
  })
  target.register({
    id: 'export.alignment.open',
    labelKey: 'command.export.alignment.open',
    keys: undefined,
    run: () => {
      if (deps.openAlignment === undefined) return portMissing('export.alignment.open', 'openAlignment')
      deps.openAlignment()
    },
  })
  target.register({
    id: 'export.alignment.close',
    labelKey: 'command.export.alignment.close',
    keys: undefined,
    run: () => {
      if (deps.closeAlignment === undefined) return portMissing('export.alignment.close', 'closeAlignment')
      deps.closeAlignment()
    },
  })
  target.register({
    id: 'export.alignment.next',
    labelKey: 'command.export.alignment.next',
    keys: undefined,
    run: () => {
      if (deps.nextAlignmentEntry === undefined) return portMissing('export.alignment.next', 'nextAlignmentEntry')
      deps.nextAlignmentEntry()
    },
  })
  target.register({
    id: 'export.alignment.prev',
    labelKey: 'command.export.alignment.prev',
    keys: undefined,
    run: () => {
      if (deps.prevAlignmentEntry === undefined) return portMissing('export.alignment.prev', 'prevAlignmentEntry')
      deps.prevAlignmentEntry()
    },
  })
  target.register({
    id: 'export.alignment.toggle',
    labelKey: 'command.export.alignment.toggle',
    keys: undefined,
    run: () => {
      if (deps.toggleAlignmentMark === undefined) return portMissing('export.alignment.toggle', 'toggleAlignmentMark')
      deps.toggleAlignmentMark()
    },
  })
  target.register({
    id: 'export.alignment.join',
    labelKey: 'command.export.alignment.join',
    keys: undefined,
    run: () => {
      if (deps.joinAlignmentMarks === undefined) return portMissing('export.alignment.join', 'joinAlignmentMarks')
      deps.joinAlignmentMarks()
    },
  })
  target.register({
    id: 'export.alignment.skip',
    labelKey: 'command.export.alignment.skip',
    keys: undefined,
    run: () => {
      if (deps.skipAlignmentEntry === undefined) return portMissing('export.alignment.skip', 'skipAlignmentEntry')
      deps.skipAlignmentEntry()
    },
  })
  target.register({
    id: 'export.alignment.unjoin',
    labelKey: 'command.export.alignment.unjoin',
    keys: undefined,
    run: () => {
      if (deps.unjoinAlignmentEntry === undefined) return portMissing('export.alignment.unjoin', 'unjoinAlignmentEntry')
      deps.unjoinAlignmentEntry()
    },
  })

  target.register({
    id: 'palette.open',
    labelKey: 'command.palette.open',
    keys: ['Mod+K'],
    run: () => {
      if (deps.openPalette === undefined) return portMissing('palette.open', 'openPalette')
      deps.openPalette()
    },
  })
  target.register({
    id: 'palette.close',
    labelKey: 'command.palette.close',
    keys: undefined,
    run: () => {
      if (deps.closePalette === undefined) return portMissing('palette.close', 'closePalette')
      deps.closePalette()
    },
  })
  target.register({
    id: 'palette.select_next',
    labelKey: 'command.palette.select_next',
    pointer: { kind: 'aim', reason: 'The mouse aims at each row directly.', at: 'src/PaletteOverlay.vue' },
    keys: undefined,
    run: () => {
      if (deps.selectNextPaletteItem === undefined) return portMissing('palette.select_next', 'selectNextPaletteItem')
      deps.selectNextPaletteItem()
    },
  })
  target.register({
    id: 'palette.select_prev',
    labelKey: 'command.palette.select_prev',
    pointer: { kind: 'aim', reason: 'The mouse aims at each row directly.', at: 'src/PaletteOverlay.vue' },
    keys: undefined,
    run: () => {
      if (deps.selectPrevPaletteItem === undefined) return portMissing('palette.select_prev', 'selectPrevPaletteItem')
      deps.selectPrevPaletteItem()
    },
  })
  target.register({
    id: 'palette.run_selected',
    labelKey: 'command.palette.run_selected',
    keys: undefined,
    run: () => {
      if (deps.runSelectedPaletteItem === undefined) return portMissing('palette.run_selected', 'runSelectedPaletteItem')
      deps.runSelectedPaletteItem()
    },
  })
  target.register({
    id: 'palette.lookup_mode',
    palette: true,
    labelKey: 'command.palette.lookup_mode',
    keys: undefined,
    run: () => {
      if (deps.enterPaletteLookupMode === undefined) return portMissing('palette.lookup_mode', 'enterPaletteLookupMode')
      deps.enterPaletteLookupMode()
    },
  })

  // TM management: `tm.manage.open` is reached from the title-bar `Công cụ ▾` list and by chord. The rest back the overlay's buttons.
  target.register({
    id: 'tm.manage.open',
    palette: true,
    labelKey: 'command.tm.manage.open',
    keys: ['Mod+Alt+B'],
    run: () => {
      if (deps.openTmManage === undefined) return portMissing('tm.manage.open', 'openTmManage')
      deps.openTmManage()
    },
  })
  target.register({
    id: 'tm.manage.close',
    labelKey: 'command.tm.manage.close',
    keys: undefined,
    run: () => {
      if (deps.closeTmManage === undefined) return portMissing('tm.manage.close', 'closeTmManage')
      deps.closeTmManage()
    },
  })
  target.register({
    id: 'tm.manage.edit',
    labelKey: 'command.tm.manage.edit',
    keys: undefined,
    run: () => {
      if (deps.beginTmManageEdit === undefined) return portMissing('tm.manage.edit', 'beginTmManageEdit')
      deps.beginTmManageEdit()
    },
  })
  target.register({
    id: 'tm.manage.save',
    labelKey: 'command.tm.manage.save',
    keys: undefined,
    run: () => {
      if (deps.saveTmManageEdit === undefined) return portMissing('tm.manage.save', 'saveTmManageEdit')
      deps.saveTmManageEdit()
    },
  })
  target.register({
    id: 'tm.manage.cancel',
    labelKey: 'command.tm.manage.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelTmManageEdit === undefined) return portMissing('tm.manage.cancel', 'cancelTmManageEdit')
      deps.cancelTmManageEdit()
    },
  })
  target.register({
    id: 'tm.manage.delete',
    labelKey: 'command.tm.manage.delete',
    keys: undefined,
    run: () => {
      if (deps.deleteTmManagePair === undefined) return portMissing('tm.manage.delete', 'deleteTmManagePair')
      deps.deleteTmManagePair()
    },
  })
  target.register({
    id: 'tm.manage.delete_others',
    labelKey: 'command.tm.manage.delete_others',
    keys: undefined,
    run: () => {
      if (deps.deleteTmManageOthers === undefined) return portMissing('tm.manage.delete_others', 'deleteTmManageOthers')
      deps.deleteTmManageOthers()
    },
  })
  target.register({
    id: 'tm.manage.push',
    labelKey: 'command.tm.manage.push',
    keys: undefined,
    run: () => {
      if (deps.pushTmManagePair === undefined) return portMissing('tm.manage.push', 'pushTmManagePair')
      deps.pushTmManagePair()
    },
  })
  target.register({
    id: 'tm.manage.next',
    labelKey: 'command.tm.manage.next',
    keys: undefined,
    run: () => {
      if (deps.nextTmManageRow === undefined) return portMissing('tm.manage.next', 'nextTmManageRow')
      deps.nextTmManageRow()
    },
  })
  target.register({
    id: 'tm.manage.prev',
    labelKey: 'command.tm.manage.prev',
    keys: undefined,
    run: () => {
      if (deps.prevTmManageRow === undefined) return portMissing('tm.manage.prev', 'prevTmManageRow')
      deps.prevTmManageRow()
    },
  })
  target.register({
    id: 'tm.manage.export_tmx',
    labelKey: 'command.tm.manage.export_tmx',
    keys: undefined,
    run: () => {
      if (deps.exportTmManageTier === undefined) return portMissing('tm.manage.export_tmx', 'exportTmManageTier')
      deps.exportTmManageTier()
    },
  })
  target.register({
    id: 'tm.manage.export_mine',
    labelKey: 'command.tm.manage.export_mine',
    keys: undefined,
    run: () => {
      if (deps.exportTmManageMine === undefined) return portMissing('tm.manage.export_mine', 'exportTmManageMine')
      deps.exportTmManageMine()
    },
  })
  target.register({
    id: 'tm.manage.only_mine_toggle',
    labelKey: 'command.tm.manage.only_mine_toggle',
    keys: undefined,
    run: () => {
      if (deps.toggleTmOnlyMine === undefined) return portMissing('tm.manage.only_mine_toggle', 'toggleTmOnlyMine')
      deps.toggleTmOnlyMine()
    },
  })
  target.register({
    id: 'tm.manage.import_tmx',
    labelKey: 'command.tm.manage.import_tmx',
    keys: undefined,
    run: () => {
      if (deps.openTmImportPreview === undefined) return portMissing('tm.manage.import_tmx', 'openTmImportPreview')
      deps.openTmImportPreview()
    },
  })
  target.register({
    id: 'tm.import.confirm',
    labelKey: 'command.tm.import.confirm',
    keys: undefined,
    run: () => {
      if (deps.confirmTmImportPreview === undefined) return portMissing('tm.import.confirm', 'confirmTmImportPreview')
      deps.confirmTmImportPreview()
    },
  })
  target.register({
    id: 'tm.import.cancel',
    labelKey: 'command.tm.import.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelTmImportPreview === undefined) return portMissing('tm.import.cancel', 'cancelTmImportPreview')
      deps.cancelTmImportPreview()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 3.8 — "DUYỆT HÀNG LOẠT MỘT PHÍM" (FR53/FR55)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `glossary.queue.open` là điểm vào có phím mặc định — `Mod+Alt+Q` (họ `Mod+Alt+…` đã
   * dùng cho `glossary.add_term`/`glossary.settings.open`/`glossary.confirm.focus`/preset bố
   * cục/đi lại panel/tab Nguyên văn. Đo 2026-08-24: `grep` trên hằng số hợp âm của tệp này
   * cho `Mod+Alt+Q` = 0, còn trống.
   *
   * `glossary.queue.accept`/`glossary.queue.reject`/`glossary.queue.next`/
   * `glossary.queue.prev`/`glossary.queue.close` giữ **0 hợp âm mặc định** — đúng chủ ý
   * `glossary.save_term`/`glossary.close_quick_add`: `N`/`B`/mũi tên/`Esc` xử lý bằng một
   * handler CỤC BỘ trong `GlossaryQueueOverlay.vue`, `dispatch('<id>')` chứ không gọi thẳng
   * (§Always của spec: "một lời gọi thẳng dựng đường thứ hai mà `check:commands` Kiểm A
   * không nhìn thấy"). Năm command này tồn tại để nút bấm có một `dispatch('<id>')` hợp lệ
   * (Kiểm A) VÀ để màn hình phím tắt liệt kê được cả sáu thao tác.
   */
  target.register({
    id: 'glossary.queue.open',
    labelKey: 'command.glossary.queue.open',
    keys: ['Mod+Alt+Q'],
    run: () => {
      if (deps.openGlossaryQueue === undefined) {
        return portMissing('glossary.queue.open', 'openGlossaryQueue')
      }
      deps.openGlossaryQueue()
    },
  })
  target.register({
    id: 'glossary.queue.close',
    labelKey: 'command.glossary.queue.close',
    keys: undefined,
    run: () => {
      if (deps.closeGlossaryQueue === undefined) {
        return portMissing('glossary.queue.close', 'closeGlossaryQueue')
      }
      deps.closeGlossaryQueue()
    },
  })
  target.register({
    id: 'glossary.queue.rescan',
    labelKey: 'command.glossary.queue.rescan',
    keys: undefined,
    palette: true,
    run: () => {
      if (deps.rescanGlossaryQueue === undefined) {
        return portMissing('glossary.queue.rescan', 'rescanGlossaryQueue')
      }
      deps.rescanGlossaryQueue()
    },
  })
  target.register({
    id: 'glossary.queue.accept',
    labelKey: 'command.glossary.queue.accept',
    keys: undefined,
    run: () => {
      if (deps.acceptGlossaryQueueCandidate === undefined) {
        return portMissing('glossary.queue.accept', 'acceptGlossaryQueueCandidate')
      }
      deps.acceptGlossaryQueueCandidate()
    },
  })
  target.register({
    id: 'glossary.queue.reject',
    labelKey: 'command.glossary.queue.reject',
    keys: undefined,
    run: () => {
      if (deps.rejectGlossaryQueueCandidate === undefined) {
        return portMissing('glossary.queue.reject', 'rejectGlossaryQueueCandidate')
      }
      deps.rejectGlossaryQueueCandidate()
    },
  })
  target.register({
    id: 'glossary.queue.next',
    labelKey: 'command.glossary.queue.next',
    keys: undefined,
    run: () => {
      if (deps.nextGlossaryQueueCandidate === undefined) {
        return portMissing('glossary.queue.next', 'nextGlossaryQueueCandidate')
      }
      deps.nextGlossaryQueueCandidate()
    },
  })
  target.register({
    id: 'glossary.queue.prev',
    labelKey: 'command.glossary.queue.prev',
    keys: undefined,
    run: () => {
      if (deps.prevGlossaryQueueCandidate === undefined) {
        return portMissing('glossary.queue.prev', 'prevGlossaryQueueCandidate')
      }
      deps.prevGlossaryQueueCandidate()
    },
  })
  target.register({
    id: 'glossary.queue.leave',
    labelKey: 'command.glossary.queue.leave',
    keys: undefined,
    run: () => {
      if (deps.leaveGlossaryQueueCandidate === undefined) return portMissing('glossary.queue.leave', 'leaveGlossaryQueueCandidate')
      deps.leaveGlossaryQueueCandidate()
    },
  })

  target.register({
    id: 'glossary.context.translate',
    labelKey: 'command.glossary.context.translate',
    keys: undefined,
    run: () => {
      if (deps.translateGlossaryContextReference === undefined) {
        return portMissing('glossary.context.translate', 'translateGlossaryContextReference')
      }
      deps.translateGlossaryContextReference()
    },
  })
  target.register({
    id: 'glossary.context.cancel',
    labelKey: 'command.glossary.context.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelGlossaryContextReference === undefined) {
        return portMissing('glossary.context.cancel', 'cancelGlossaryContextReference')
      }
      deps.cancelGlossaryContextReference()
    },
  })
  target.register({
    id: 'glossary.context.retranslate',
    labelKey: 'command.glossary.context.retranslate',
    keys: undefined,
    run: () => {
      if (deps.retranslateGlossaryContextReference === undefined) {
        return portMissing('glossary.context.retranslate', 'retranslateGlossaryContextReference')
      }
      deps.retranslateGlossaryContextReference()
    },
  })

  // Harvest review: opened only from the title-bar `Công cụ ▾` list, no chord.
  target.register({
    id: 'glossary.harvest.open',
    labelKey: 'command.glossary.harvest.open',
    keys: undefined,
    run: () => {
      if (deps.openGlossaryHarvest === undefined) return portMissing('glossary.harvest.open', 'openGlossaryHarvest')
      deps.openGlossaryHarvest()
    },
  })
  target.register({
    id: 'glossary.harvest.close',
    labelKey: 'command.glossary.harvest.close',
    keys: undefined,
    run: () => {
      if (deps.closeGlossaryHarvest === undefined) return portMissing('glossary.harvest.close', 'closeGlossaryHarvest')
      deps.closeGlossaryHarvest()
    },
  })
  target.register({
    id: 'glossary.harvest.accept',
    labelKey: 'command.glossary.harvest.accept',
    keys: undefined,
    run: () => {
      if (deps.acceptGlossaryHarvestRow === undefined) return portMissing('glossary.harvest.accept', 'acceptGlossaryHarvestRow')
      deps.acceptGlossaryHarvestRow()
    },
  })
  target.register({
    id: 'glossary.harvest.reject',
    labelKey: 'command.glossary.harvest.reject',
    keys: undefined,
    run: () => {
      if (deps.rejectGlossaryHarvestRow === undefined) return portMissing('glossary.harvest.reject', 'rejectGlossaryHarvestRow')
      deps.rejectGlossaryHarvestRow()
    },
  })
  target.register({
    id: 'glossary.harvest.next',
    labelKey: 'command.glossary.harvest.next',
    pointer: { kind: 'aim', reason: 'Bước con trỏ trên danh sách mà chuột nhắm thẳng được từng mục.', at: 'src/GlossaryHarvestOverlay.vue' },
    keys: undefined,
    run: () => {
      if (deps.nextGlossaryHarvestRow === undefined) return portMissing('glossary.harvest.next', 'nextGlossaryHarvestRow')
      deps.nextGlossaryHarvestRow()
    },
  })
  target.register({
    id: 'glossary.harvest.prev',
    labelKey: 'command.glossary.harvest.prev',
    pointer: { kind: 'aim', reason: 'Bước con trỏ trên danh sách mà chuột nhắm thẳng được từng mục.', at: 'src/GlossaryHarvestOverlay.vue' },
    keys: undefined,
    run: () => {
      if (deps.prevGlossaryHarvestRow === undefined) return portMissing('glossary.harvest.prev', 'prevGlossaryHarvestRow')
      deps.prevGlossaryHarvestRow()
    },
  })
  target.register({
    id: 'glossary.harvest.accept_selected',
    labelKey: 'command.glossary.harvest.accept_selected',
    keys: undefined,
    run: () => {
      if (deps.acceptGlossaryHarvestSelected === undefined) return portMissing('glossary.harvest.accept_selected', 'acceptGlossaryHarvestSelected')
      deps.acceptGlossaryHarvestSelected()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 3.9 — "QUẢN LÝ GLOSSARY" (FR49)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `glossary.manage.open` là điểm vào có phím mặc định — `Mod+Alt+M` (họ `Mod+Alt+…` đã
   * dùng cho `glossary.add_term`/`glossary.settings.open`/`glossary.confirm.focus`/
   * `glossary.queue.open`/preset bố cục/đi lại panel/tab Nguyên văn. Đo 2026-08-24: `grep`
   * trên hằng số hợp âm của tệp này cho `Mod+Alt+M` = 0, còn trống.
   *
   * Tám lệnh còn lại giữ **0 hợp âm mặc định**, đúng chủ ý `glossary.queue.accept`/`…reject`/
   * `…next`/`…prev`: `Sửa`/`Lưu`/`Huỷ`/`Xoá`/`Đẩy`/mũi tên xử lý bằng một handler CỤC BỘ
   * trong `GlossaryManageOverlay.vue`, `dispatch('<id>')` chứ không gọi thẳng (§Always của
   * spec: "một lời gọi thẳng dựng đường thứ hai mà `check:commands` Kiểm A không nhìn
   * thấy"). Chín command này tồn tại để nút bấm có một `dispatch('<id>')` hợp lệ (Kiểm A) VÀ
   * để màn hình phím tắt liệt kê được cả chín thao tác.
   */
  target.register({
    id: 'glossary.manage.open',
    palette: true,
    labelKey: 'command.glossary.manage.open',
    keys: ['Mod+Alt+M'],
    run: () => {
      if (deps.openGlossaryManage === undefined) {
        return portMissing('glossary.manage.open', 'openGlossaryManage')
      }
      deps.openGlossaryManage()
    },
  })
  target.register({
    id: 'glossary.manage.close',
    labelKey: 'command.glossary.manage.close',
    keys: undefined,
    run: () => {
      if (deps.closeGlossaryManage === undefined) {
        return portMissing('glossary.manage.close', 'closeGlossaryManage')
      }
      deps.closeGlossaryManage()
    },
  })
  target.register({
    id: 'glossary.manage.edit',
    labelKey: 'command.glossary.manage.edit',
    keys: undefined,
    run: () => {
      if (deps.beginGlossaryManageEdit === undefined) {
        return portMissing('glossary.manage.edit', 'beginGlossaryManageEdit')
      }
      deps.beginGlossaryManageEdit()
    },
  })
  target.register({
    id: 'glossary.manage.save',
    labelKey: 'command.glossary.manage.save',
    keys: undefined,
    run: () => {
      if (deps.saveGlossaryManageEdit === undefined) {
        return portMissing('glossary.manage.save', 'saveGlossaryManageEdit')
      }
      deps.saveGlossaryManageEdit()
    },
  })
  target.register({
    id: 'glossary.manage.cancel',
    labelKey: 'command.glossary.manage.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelGlossaryManageEdit === undefined) {
        return portMissing('glossary.manage.cancel', 'cancelGlossaryManageEdit')
      }
      deps.cancelGlossaryManageEdit()
    },
  })
  target.register({
    id: 'glossary.manage.delete',
    labelKey: 'command.glossary.manage.delete',
    keys: undefined,
    run: () => {
      if (deps.deleteGlossaryManageEntry === undefined) {
        return portMissing('glossary.manage.delete', 'deleteGlossaryManageEntry')
      }
      deps.deleteGlossaryManageEntry()
    },
  })
  target.register({
    id: 'glossary.manage.promote',
    labelKey: 'command.glossary.manage.promote',
    keys: undefined,
    run: () => {
      if (deps.promoteGlossaryManageEntry === undefined) {
        return portMissing('glossary.manage.promote', 'promoteGlossaryManageEntry')
      }
      deps.promoteGlossaryManageEntry()
    },
  })
  target.register({
    id: 'glossary.manage.next',
    labelKey: 'command.glossary.manage.next',
    keys: undefined,
    run: () => {
      if (deps.nextGlossaryManageRow === undefined) {
        return portMissing('glossary.manage.next', 'nextGlossaryManageRow')
      }
      deps.nextGlossaryManageRow()
    },
  })
  target.register({
    id: 'glossary.manage.prev',
    labelKey: 'command.glossary.manage.prev',
    keys: undefined,
    run: () => {
      if (deps.prevGlossaryManageRow === undefined) {
        return portMissing('glossary.manage.prev', 'prevGlossaryManageRow')
      }
      deps.prevGlossaryManageRow()
    },
  })
  target.register({
    id: 'glossary.manage.add_term',
    labelKey: 'command.glossary.manage.add_term',
    keys: undefined,
    run: () => {
      if (deps.addGlossaryTermFromManage === undefined) {
        return portMissing('glossary.manage.add_term', 'addGlossaryTermFromManage')
      }
      deps.addGlossaryTermFromManage()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 3.10b — HỘP THOẠI CHỌN TỆP NỐI VÀO XUẤT/NHẬP GLOSSARY (AD-48)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * Bốn lệnh, KHÔNG hợp âm mặc định (cùng chủ ý phần lớn lệnh của `GlossaryManageOverlay.vue`
   * — mở hộp thoại là một thao tác bấm nút, không phải một thao tác gõ phím). Cả bốn mở
   * hộp thoại/ghi TRONG RUST — `dispatch()` là chỗ DUY NHẤT frontend chạm tới chúng.
   */
  target.register({
    id: 'glossary.manage.export_csv',
    labelKey: 'command.glossary.manage.export_csv',
    keys: undefined,
    run: () => {
      if (deps.exportGlossaryManageTier === undefined) {
        return portMissing('glossary.manage.export_csv', 'exportGlossaryManageTier')
      }
      deps.exportGlossaryManageTier()
    },
  })
  target.register({
    id: 'glossary.manage.import_csv',
    labelKey: 'command.glossary.manage.import_csv',
    keys: undefined,
    run: () => {
      if (deps.openGlossaryImportPreview === undefined) {
        return portMissing('glossary.manage.import_csv', 'openGlossaryImportPreview')
      }
      deps.openGlossaryImportPreview()
    },
  })
  target.register({
    id: 'glossary.import.confirm',
    labelKey: 'command.glossary.import.confirm',
    keys: undefined,
    run: () => {
      if (deps.confirmGlossaryImportPreview === undefined) {
        return portMissing('glossary.import.confirm', 'confirmGlossaryImportPreview')
      }
      deps.confirmGlossaryImportPreview()
    },
  })
  target.register({
    id: 'glossary.import.cancel',
    labelKey: 'command.glossary.import.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelGlossaryImportPreview === undefined) {
        return portMissing('glossary.import.cancel', 'cancelGlossaryImportPreview')
      }
      deps.cancelGlossaryImportPreview()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 6.8 — "CÀI ĐẶT" (NFR19, AD-41)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `settings.open` mở lớp phủ vào mục ĐANG CHỌN gần nhất; `settings.privacy.open` mở
   * THẲNG vào Quyền riêng tư — chỗ gọi DUY NHẤT là dòng tóm tắt nhật ký domain ở chân
   * `ImportPreviewOverlay.vue` (§Always spec 6.8: dòng đó phải đi qua `dispatch`, cùng luật
   * Kiểm A của `check:commands`). `Mod+Comma` (quy ước Preferences macOS) thuộc
   * `settings.open`; `shortcuts.open` và `glossary.settings.open` mở Cài đặt ở mục của chúng.
   * Hai command còn lại giữ 0 hợp âm mặc định — tới được bằng nút titlebar/Tab bên trong
   * lớp phủ.
   */
  target.register({
    id: 'settings.open',
    palette: true,
    labelKey: 'command.settings.open',
    keys: ['Mod+Comma'],
    run: () => {
      if (deps.openSettings === undefined) {
        return portMissing('settings.open', 'openSettings')
      }
      deps.openSettings()
    },
  })
  target.register({
    id: 'settings.privacy.open',
    palette: true,
    labelKey: 'command.settings.privacy.open',
    keys: undefined,
    run: () => {
      if (deps.openSettingsToPrivacy === undefined) {
        return portMissing('settings.privacy.open', 'openSettingsToPrivacy')
      }
      deps.openSettingsToPrivacy()
    },
  })
  target.register({
    id: 'settings.ai_config.open',
    palette: true,
    labelKey: 'command.settings.ai_config.open',
    keys: ['Mod+T'],
    run: () => {
      if (deps.openSettingsToAiConfig === undefined) {
        return portMissing('settings.ai_config.open', 'openSettingsToAiConfig')
      }
      deps.openSettingsToAiConfig()
    },
  })
  target.register({
    id: 'settings.ai_config.clear_all_overrides',
    labelKey: 'command.settings.ai_config.clear_all_overrides',
    keys: ['Mod+Shift+R'],
    run: () => {
      if (deps.clearAllAiConfigOverrides === undefined) {
        return portMissing('settings.ai_config.clear_all_overrides', 'clearAllAiConfigOverrides')
      }
      deps.clearAllAiConfigOverrides()
    },
  })
  for (const [id, port] of [
    ['settings.genre.add', 'addGenre'],
    ['settings.genre.rename', 'renameGenre'],
    ['settings.genre.delete', 'deleteGenre'],
    ['settings.ai_config.preset_apply', 'confirmAiConfigPreset'],
    ['settings.ai_config.preset_cancel', 'cancelAiConfigPreset'],
    ['settings.quick_ai.auto_toggle', 'toggleQuickAiAuto'],
    ['settings.quick_ai.key_save', 'saveQuickAiConfigKey'],
    ['settings.quick_ai.key_delete', 'deleteQuickAiConfigKey'],
    ['settings.quick_ai.test', 'runQuickAiConfigTest'],
    ['settings.quick_ai.test_cancel', 'cancelQuickAiConfigTest'],
    ['settings.quick_data.purge_older', 'purgeQuickDataOlder'],
    ['settings.quick_data.purge_all', 'askPurgeQuickDataAll'],
    ['settings.quick_data.purge_all_confirm', 'confirmPurgeQuickDataAll'],
    ['settings.quick_data.purge_all_cancel', 'cancelPurgeQuickDataAll'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: undefined,
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }
  target.register({
    id: 'settings.data.open_report',
    labelKey: 'command.settings.data.open_report',
    keys: undefined,
    run: () => {
      if (deps.openLibraryRescanReport === undefined) {
        return portMissing('settings.data.open_report', 'openLibraryRescanReport')
      }
      deps.openLibraryRescanReport()
    },
  })
  target.register({
    id: 'settings.close',
    labelKey: 'command.settings.close',
    keys: undefined,
    run: () => {
      if (deps.closeSettings === undefined) {
        return portMissing('settings.close', 'closeSettings')
      }
      deps.closeSettings()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.4 — "THƯ VIỆN PROMPT" (FR69)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * Hai chỗ gọi `prompt.library.open`: mục `prompt` của `SettingsOverlay.vue` VÀ Panel AI
   * Translation (`AiTranslationPanel.vue`) — cùng hình dạng "hai cửa, một lớp phủ" của
   * `settings.privacy.open`. Cả hai command giữ 0 hợp âm mặc định: `Mod+Alt+…` đã kín chỗ
   * có nghĩa cho các lớp phủ khác, và cả hai tới được bằng nút + Tab/Enter bên trong.
   */
  target.register({
    id: 'prompt.library.open',
    palette: true,
    labelKey: 'command.prompt.library.open',
    keys: undefined,
    run: () => {
      if (deps.openPromptLibrary === undefined) {
        return portMissing('prompt.library.open', 'openPromptLibrary')
      }
      deps.openPromptLibrary()
    },
  })
  target.register({
    id: 'prompt.library.close',
    labelKey: 'command.prompt.library.close',
    keys: undefined,
    run: () => {
      if (deps.closePromptLibrary === undefined) {
        return portMissing('prompt.library.close', 'closePromptLibrary')
      }
      deps.closePromptLibrary()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.5 — HỘP THOẠI CHỌN TỆP NỐI VÀO NHẬP MỘT BỘ PROMPT (AD-48)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * Ba lệnh, KHÔNG hợp âm mặc định — cùng khuôn bốn lệnh xuất/nhập Glossary (Story 3.10b):
   * mở hộp thoại là một thao tác bấm nút, không phải một thao tác gõ phím. `dispatch()` là
   * chỗ DUY NHẤT frontend chạm tới chúng. `prompt.library.export_selected` KHÔNG có mặt ở
   * đây — Xuất mang tham số (`tier`, `id` của hàng đang chọn) nên nó là một `<form>+submit`
   * gọi hàm cục bộ trong `PromptLibraryOverlay.vue`, cùng khuôn Đổi tên/Sửa thân/Xoá của
   * chính màn đó, không một command id.
   */
  target.register({
    id: 'prompt.import.open',
    labelKey: 'command.prompt.import.open',
    keys: undefined,
    run: () => {
      if (deps.openPromptImportPreview === undefined) {
        return portMissing('prompt.import.open', 'openPromptImportPreview')
      }
      deps.openPromptImportPreview()
    },
  })
  target.register({
    id: 'prompt.import.confirm',
    labelKey: 'command.prompt.import.confirm',
    keys: undefined,
    run: () => {
      if (deps.confirmPromptImportPreview === undefined) {
        return portMissing('prompt.import.confirm', 'confirmPromptImportPreview')
      }
      deps.confirmPromptImportPreview()
    },
  })
  target.register({
    id: 'prompt.import.cancel',
    labelKey: 'command.prompt.import.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelPromptImportPreview === undefined) {
        return portMissing('prompt.import.cancel', 'cancelPromptImportPreview')
      }
      deps.cancelPromptImportPreview()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.7 — "XEM PROMPT CUỐI CÙNG ĐÃ GỬI" (FR71, AD-14)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * BA command, cùng hình dạng `prompt.library.open`/`close` (`keys: undefined`, guarded qua
   * `deps.…` bằng `portMissing`). Decision 2 spec 4.7 là lý do có BA, không HAI: mở lớp phủ
   * (`ai.prompt_inspector.open`, chỉ ĐỌC) và lắp+ghi (`ai.prompt.assemble`, KHÔNG mở lớp phủ)
   * là hai command riêng — một command đăng ký phải hành xử GIỐNG NHAU bất kể nguồn kích hoạt
   * (bấm nút, hay một hợp âm rebind sau này), nên nếu mở-và-lắp gộp vào MỘT command thì một
   * hợp âm rebind vào `ai.prompt_inspector.open` cũng sẽ lắp ráp — đúng thứ AC4 cấm ("đúng
   * chuỗi đã gửi, không phải bản dựng lại"). `ai.prompt.assemble` không có hợp âm mặc định:
   * đây là "một nút bấm người dùng thấy được mà Story 4.8 sẽ thay thế" (§Consequences
   * accepted, Decision 2) — không đáng một ô nhớ phím tắt cho một nút sẽ biến mất.
   */
  target.register({
    id: 'ai.prompt_inspector.open',
    labelKey: 'command.ai.prompt_inspector.open',
    keys: undefined,
    run: () => {
      if (deps.openAiPromptInspector === undefined) {
        return portMissing('ai.prompt_inspector.open', 'openAiPromptInspector')
      }
      deps.openAiPromptInspector()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.close',
    labelKey: 'command.ai.prompt_inspector.close',
    keys: undefined,
    run: () => {
      if (deps.closeAiPromptInspector === undefined) {
        return portMissing('ai.prompt_inspector.close', 'closeAiPromptInspector')
      }
      deps.closeAiPromptInspector()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.resend',
    labelKey: 'command.ai.prompt_inspector.resend',
    keys: undefined,
    run: () => {
      if (deps.resendAiPrompt === undefined) {
        return portMissing('ai.prompt_inspector.resend', 'resendAiPrompt')
      }
      deps.resendAiPrompt()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.copy',
    labelKey: 'command.ai.prompt_inspector.copy',
    keys: undefined,
    run: () => {
      if (deps.copyAiPrompt === undefined) {
        return portMissing('ai.prompt_inspector.copy', 'copyAiPrompt')
      }
      deps.copyAiPrompt()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.tab_result',
    labelKey: 'command.ai.prompt_inspector.tab_result',
    keys: undefined,
    run: () => {
      if (deps.selectAiPromptResultTab === undefined) {
        return portMissing('ai.prompt_inspector.tab_result', 'selectAiPromptResultTab')
      }
      deps.selectAiPromptResultTab()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.tab_prompt',
    labelKey: 'command.ai.prompt_inspector.tab_prompt',
    keys: undefined,
    run: () => {
      if (deps.selectAiPromptPromptTab === undefined) {
        return portMissing('ai.prompt_inspector.tab_prompt', 'selectAiPromptPromptTab')
      }
      deps.selectAiPromptPromptTab()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.tm_concordance',
    labelKey: 'command.ai.prompt_inspector.tm_concordance',
    keys: undefined,
    run: () => {
      if (deps.openAiPromptTmConcordance === undefined) {
        return portMissing('ai.prompt_inspector.tm_concordance', 'openAiPromptTmConcordance')
      }
      deps.openAiPromptTmConcordance()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.confirm_now',
    labelKey: 'command.ai.prompt_inspector.confirm_now',
    keys: undefined,
    run: () => {
      if (deps.confirmAiPromptTermNow === undefined) {
        return portMissing('ai.prompt_inspector.confirm_now', 'confirmAiPromptTermNow')
      }
      deps.confirmAiPromptTermNow()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.open_glossary_entry',
    labelKey: 'command.ai.prompt_inspector.open_glossary_entry',
    keys: undefined,
    run: () => {
      if (deps.openAiPromptGlossaryEntry === undefined) {
        return portMissing('ai.prompt_inspector.open_glossary_entry', 'openAiPromptGlossaryEntry')
      }
      deps.openAiPromptGlossaryEntry()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.open_work_prompts',
    labelKey: 'command.ai.prompt_inspector.open_work_prompts',
    keys: undefined,
    run: () => {
      if (deps.openAiPromptWorkPrompts === undefined) {
        return portMissing('ai.prompt_inspector.open_work_prompts', 'openAiPromptWorkPrompts')
      }
      deps.openAiPromptWorkPrompts()
    },
  })
  target.register({
    id: 'ai.prompt.assemble',
    labelKey: 'command.ai.prompt.assemble',
    keys: undefined,
    run: () => {
      if (deps.assembleAiPrompt === undefined) {
        return portMissing('ai.prompt.assemble', 'assembleAiPrompt')
      }
      deps.assembleAiPrompt()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.8 — "DỊCH MỘT SEGMENT VỚI KẾT QUẢ CHẢY DẦN" (FR72/FR74, AD-22, AD-47①/③)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * BA command, cùng hình dạng ba command của Story 4.7 ngay trên (`keys` guarded qua
   * `deps.…` bằng `portMissing`).
   *
   * 🔴 **`ai.translate.promote` mang `keys: ['Mod+Shift+Enter']`** — `⌘⇧↵` là hợp âm mà
   * `keys.ts:92-95` đã RESERVED BY NAME cho đúng thao tác này từ trước khi story này tồn tại
   * (UX-DR35, *"⌘⇧↵ đưa bản dịch AI sang"*) — đo 2026-09-21: `grep 'Mod+Shift+Enter'` trên bản
   * TRƯỚC lượt sửa này của tệp này cho **0**, hợp âm còn trống, đúng như tài liệu đã hứa.
   *
   * ⚠️ **`ai.translate.run` và `ai.translate.cancel` giữ `keys: undefined`, LỆCH với mockup —
   * đo được, không bỏ sót.** `key-screen-workspace.html:162` vẽ `⌘↵` cho dịch và `Esc` cho
   * huỷ, và §Code Map spec 4.8 đọc `⌘↵` thành `'Mod+Enter'`. Nhưng đo trên CHÍNH tệp này
   * TRƯỚC lượt sửa: `'Mod+Enter'` đã bị `editor.confirm_segment` chiếm (dòng ~2464, Story 2.5)
   * và `'Escape'` đã bị `editor.clear_source_cuts` chiếm (Story 2.9, không mang `Mod`) —
   * `createKeymap` **NÉM** khi hai command trùng hợp âm (`index.ts:3459`'s doc-comment), nên
   * gán một trong hai hợp âm đó ở đây sẽ làm toàn bộ `installCommands()` sập ngay lúc khởi
   * động, không phải một cổng đỏ đọc được — một mức giá cao hơn hẳn việc thiếu phím tắt mặc
   * định. Đây là ĐÚNG lớp xung đột mà `deferred-work.md`/Story 6.2 đã ghi cho một cặp `⌘↵`
   * khác (`index.ts:2441-2444`); nó không tự giải quyết chỉ vì people đọc đúng mockup. Cả hai
   * lệnh vẫn tới được bằng nút bấm trên panel VÀ bằng màn hình gán phím (Story 1.21, FR22) —
   * người dùng tự chọn một hợp âm rảnh nếu muốn. Việc chọn đâu là chủ nhân của `'Mod+Enter'`/
   * `'Escape'` giữa ba command đang tranh nhau nó là một quyết định của Ice, không phải một
   * lượt "ai viết trước thắng" — ghi nợ, không đoán.
   */
  target.register({
    id: 'ai.translate.run',
    labelKey: 'command.ai.translate.run',
    keys: undefined,
    run: () => {
      if (deps.runAiTranslate === undefined) {
        return portMissing('ai.translate.run', 'runAiTranslate')
      }
      deps.runAiTranslate()
    },
  })
  target.register({
    id: 'ai.translate.cancel',
    labelKey: 'command.ai.translate.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelAiTranslate === undefined) {
        return portMissing('ai.translate.cancel', 'cancelAiTranslate')
      }
      deps.cancelAiTranslate()
    },
  })
  target.register({
    id: 'ai.proofread.run',
    labelKey: 'command.ai.proofread.run',
    keys: ['Mod+P'],
    run: () => {
      if (deps.runAiProofread === undefined) {
        return portMissing('ai.proofread.run', 'runAiProofread')
      }
      deps.runAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.run_selection',
    labelKey: 'command.ai.proofread.run_selection',
    keys: undefined,
    run: () => {
      if (deps.runAiProofreadSelection === undefined) {
        return portMissing('ai.proofread.run_selection', 'runAiProofreadSelection')
      }
      deps.runAiProofreadSelection()
    },
  })
  target.register({
    id: 'ai.proofread.run_chapter',
    labelKey: 'command.ai.proofread.run_chapter',
    keys: ['Mod+Shift+P'],
    run: () => {
      if (deps.runAiProofreadChapter === undefined) {
        return portMissing('ai.proofread.run_chapter', 'runAiProofreadChapter')
      }
      deps.runAiProofreadChapter()
    },
  })
  target.register({
    id: 'ai.proofread.scope.open',
    labelKey: 'command.ai.proofread.scope.open',
    keys: undefined,
    run: () => {
      if (deps.openAiProofreadScope === undefined) {
        return portMissing('ai.proofread.scope.open', 'openAiProofreadScope')
      }
      deps.openAiProofreadScope()
    },
  })
  target.register({
    id: 'ai.proofread.scope.close',
    labelKey: 'command.ai.proofread.scope.close',
    keys: undefined,
    run: () => {
      if (deps.closeAiProofreadScope === undefined) {
        return portMissing('ai.proofread.scope.close', 'closeAiProofreadScope')
      }
      deps.closeAiProofreadScope()
    },
  })
  target.register({
    id: 'ai.proofread.cancel',
    labelKey: 'command.ai.proofread.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelAiProofread === undefined) {
        return portMissing('ai.proofread.cancel', 'cancelAiProofread')
      }
      deps.cancelAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.accept',
    labelKey: 'command.ai.proofread.accept',
    keys: undefined,
    run: () => {
      if (deps.acceptAiProofread === undefined) {
        return portMissing('ai.proofread.accept', 'acceptAiProofread')
      }
      deps.acceptAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.dismiss',
    labelKey: 'command.ai.proofread.dismiss',
    keys: undefined,
    run: () => {
      if (deps.dismissAiProofread === undefined) {
        return portMissing('ai.proofread.dismiss', 'dismissAiProofread')
      }
      deps.dismissAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.ignore',
    labelKey: 'command.ai.proofread.ignore',
    keys: undefined,
    run: () => {
      if (deps.ignoreAiProofread === undefined) {
        return portMissing('ai.proofread.ignore', 'ignoreAiProofread')
      }
      deps.ignoreAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.memory.open',
    palette: true,
    labelKey: 'command.ai.proofread.memory.open',
    keys: undefined,
    run: () => {
      if (deps.openAiProofreadMemory === undefined) {
        return portMissing('ai.proofread.memory.open', 'openAiProofreadMemory')
      }
      deps.openAiProofreadMemory()
    },
  })
  target.register({
    id: 'ai.proofread.memory.close',
    labelKey: 'command.ai.proofread.memory.close',
    keys: undefined,
    run: () => {
      if (deps.closeAiProofreadMemory === undefined) {
        return portMissing('ai.proofread.memory.close', 'closeAiProofreadMemory')
      }
      deps.closeAiProofreadMemory()
    },
  })
  target.register({
    id: 'ai.proofread.memory.forget',
    labelKey: 'command.ai.proofread.memory.forget',
    keys: undefined,
    run: () => {
      if (deps.forgetAiProofreadMemory === undefined) {
        return portMissing('ai.proofread.memory.forget', 'forgetAiProofreadMemory')
      }
      deps.forgetAiProofreadMemory()
    },
  })
  target.register({
    id: 'ai.proofread.memory.clear',
    labelKey: 'command.ai.proofread.memory.clear',
    keys: undefined,
    run: () => {
      if (deps.clearAiProofreadMemory === undefined) {
        return portMissing('ai.proofread.memory.clear', 'clearAiProofreadMemory')
      }
      deps.clearAiProofreadMemory()
    },
  })
  target.register({
    id: 'ai.proofread.hide',
    labelKey: 'command.ai.proofread.hide',
    keys: undefined,
    run: () => {
      if (deps.hideAiProofread === undefined) {
        return portMissing('ai.proofread.hide', 'hideAiProofread')
      }
      deps.hideAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.next',
    labelKey: 'command.ai.proofread.next',
    keys: undefined,
    run: () => {
      if (deps.nextAiProofread === undefined) {
        return portMissing('ai.proofread.next', 'nextAiProofread')
      }
      deps.nextAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.prev',
    labelKey: 'command.ai.proofread.prev',
    keys: undefined,
    run: () => {
      if (deps.prevAiProofread === undefined) {
        return portMissing('ai.proofread.prev', 'prevAiProofread')
      }
      deps.prevAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.revert',
    labelKey: 'command.ai.proofread.revert',
    keys: undefined,
    run: () => {
      if (deps.revertAiProofread === undefined) {
        return portMissing('ai.proofread.revert', 'revertAiProofread')
      }
      deps.revertAiProofread()
    },
  })
  target.register({
    id: 'marks.next',
    labelKey: 'command.marks.next',
    keys: ['F8'],
    run: () => {
      if (deps.nextMark === undefined) {
        return portMissing('marks.next', 'nextMark')
      }
      deps.nextMark()
    },
  })
  target.register({
    id: 'marks.prev',
    labelKey: 'command.marks.prev',
    keys: ['Shift+F8'],
    run: () => {
      if (deps.prevMark === undefined) {
        return portMissing('marks.prev', 'prevMark')
      }
      deps.prevMark()
    },
  })
  target.register({
    id: 'convention.accept',
    labelKey: 'command.convention.accept',
    keys: undefined,
    run: () => {
      if (deps.acceptConvention === undefined) {
        return portMissing('convention.accept', 'acceptConvention')
      }
      deps.acceptConvention()
    },
  })
  target.register({
    id: 'convention.skip',
    labelKey: 'command.convention.skip',
    keys: undefined,
    run: () => {
      if (deps.skipConvention === undefined) {
        return portMissing('convention.skip', 'skipConvention')
      }
      deps.skipConvention()
    },
  })
  target.register({
    id: 'convention.ignore',
    labelKey: 'command.convention.ignore',
    keys: undefined,
    run: () => {
      if (deps.ignoreConvention === undefined) {
        return portMissing('convention.ignore', 'ignoreConvention')
      }
      deps.ignoreConvention()
    },
  })
  target.register({
    id: 'convention.revert',
    labelKey: 'command.convention.revert',
    keys: undefined,
    run: () => {
      if (deps.revertConvention === undefined) {
        return portMissing('convention.revert', 'revertConvention')
      }
      deps.revertConvention()
    },
  })
  target.register({
    id: 'convention.hide',
    labelKey: 'command.convention.hide',
    keys: undefined,
    run: () => {
      if (deps.hideConvention === undefined) {
        return portMissing('convention.hide', 'hideConvention')
      }
      deps.hideConvention()
    },
  })
  target.register({
    id: 'convention.manage.open',
    palette: true,
    labelKey: 'command.convention.manage.open',
    keys: ['Mod+Alt+A'],
    run: () => {
      if (deps.openConventionManage === undefined) {
        return portMissing('convention.manage.open', 'openConventionManage')
      }
      deps.openConventionManage()
    },
  })
  target.register({
    id: 'convention.manage.close',
    labelKey: 'command.convention.manage.close',
    keys: undefined,
    run: () => {
      if (deps.closeConventionManage === undefined) {
        return portMissing('convention.manage.close', 'closeConventionManage')
      }
      deps.closeConventionManage()
    },
  })
  target.register({
    id: 'convention.manage.add',
    labelKey: 'command.convention.manage.add',
    keys: undefined,
    run: () => {
      if (deps.addConventionRule === undefined) {
        return portMissing('convention.manage.add', 'addConventionRule')
      }
      deps.addConventionRule()
    },
  })
  target.register({
    id: 'convention.manage.edit',
    labelKey: 'command.convention.manage.edit',
    keys: undefined,
    run: () => {
      if (deps.beginConventionManageEdit === undefined) {
        return portMissing('convention.manage.edit', 'beginConventionManageEdit')
      }
      deps.beginConventionManageEdit()
    },
  })
  target.register({
    id: 'convention.manage.save',
    labelKey: 'command.convention.manage.save',
    keys: undefined,
    run: () => {
      if (deps.saveConventionManageEdit === undefined) {
        return portMissing('convention.manage.save', 'saveConventionManageEdit')
      }
      deps.saveConventionManageEdit()
    },
  })
  target.register({
    id: 'convention.manage.cancel',
    labelKey: 'command.convention.manage.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelConventionManageEdit === undefined) {
        return portMissing('convention.manage.cancel', 'cancelConventionManageEdit')
      }
      deps.cancelConventionManageEdit()
    },
  })
  target.register({
    id: 'convention.manage.delete',
    labelKey: 'command.convention.manage.delete',
    keys: undefined,
    run: () => {
      if (deps.deleteConventionManageRule === undefined) {
        return portMissing('convention.manage.delete', 'deleteConventionManageRule')
      }
      deps.deleteConventionManageRule()
    },
  })
  target.register({
    id: 'convention.manage.disable',
    labelKey: 'command.convention.manage.disable',
    keys: undefined,
    run: () => {
      if (deps.disableConventionManageRule === undefined) {
        return portMissing('convention.manage.disable', 'disableConventionManageRule')
      }
      deps.disableConventionManageRule()
    },
  })
  target.register({
    id: 'convention.manage.enable',
    labelKey: 'command.convention.manage.enable',
    keys: undefined,
    run: () => {
      if (deps.enableConventionManageRule === undefined) {
        return portMissing('convention.manage.enable', 'enableConventionManageRule')
      }
      deps.enableConventionManageRule()
    },
  })
  target.register({
    id: 'convention.manage.next',
    labelKey: 'command.convention.manage.next',
    keys: undefined,
    pointer: { kind: 'aim', reason: 'Bước con trỏ trên danh sách luật mà chuột nhắm thẳng được từng hàng.', at: 'src/ConventionManageOverlay.vue' },
    run: () => {
      if (deps.nextConventionManageRow === undefined) {
        return portMissing('convention.manage.next', 'nextConventionManageRow')
      }
      deps.nextConventionManageRow()
    },
  })
  target.register({
    id: 'convention.manage.prev',
    labelKey: 'command.convention.manage.prev',
    keys: undefined,
    pointer: { kind: 'aim', reason: 'Bước con trỏ trên danh sách luật mà chuột nhắm thẳng được từng hàng.', at: 'src/ConventionManageOverlay.vue' },
    run: () => {
      if (deps.prevConventionManageRow === undefined) {
        return portMissing('convention.manage.prev', 'prevConventionManageRow')
      }
      deps.prevConventionManageRow()
    },
  })
  target.register({
    id: 'convention.manage.tier_next',
    labelKey: 'command.convention.manage.tier_next',
    keys: undefined,
    pointer: { kind: 'aim', reason: 'Thanh tầng là ba nút radio bấm thẳng được từng nấc.', at: 'src/ConventionManageOverlay.vue' },
    run: () => {
      if (deps.nextConventionManageTier === undefined) {
        return portMissing('convention.manage.tier_next', 'nextConventionManageTier')
      }
      deps.nextConventionManageTier()
    },
  })
  target.register({
    id: 'convention.manage.tab_rules',
    labelKey: 'command.convention.manage.tab_rules',
    keys: undefined,
    run: () => {
      if (deps.showConventionManageRulesTab === undefined) {
        return portMissing('convention.manage.tab_rules', 'showConventionManageRulesTab')
      }
      deps.showConventionManageRulesTab()
    },
  })
  target.register({
    id: 'convention.manage.tab_ignored',
    labelKey: 'command.convention.manage.tab_ignored',
    keys: undefined,
    run: () => {
      if (deps.showConventionManageIgnoredTab === undefined) {
        return portMissing('convention.manage.tab_ignored', 'showConventionManageIgnoredTab')
      }
      deps.showConventionManageIgnoredTab()
    },
  })
  target.register({
    id: 'convention.manage.ignored_forget',
    labelKey: 'command.convention.manage.ignored_forget',
    keys: undefined,
    run: () => {
      if (deps.forgetConventionManageIgnore === undefined) {
        return portMissing('convention.manage.ignored_forget', 'forgetConventionManageIgnore')
      }
      deps.forgetConventionManageIgnore()
    },
  })
  target.register({
    id: 'convention.manage.ignored_clear',
    labelKey: 'command.convention.manage.ignored_clear',
    keys: undefined,
    run: () => {
      if (deps.clearConventionManageIgnores === undefined) {
        return portMissing('convention.manage.ignored_clear', 'clearConventionManageIgnores')
      }
      deps.clearConventionManageIgnores()
    },
  })
  target.register({
    id: 'convention.manage.export',
    labelKey: 'command.convention.manage.export',
    keys: undefined,
    run: () => {
      if (deps.exportConventionManageTier === undefined) {
        return portMissing('convention.manage.export', 'exportConventionManageTier')
      }
      deps.exportConventionManageTier()
    },
  })
  target.register({
    id: 'convention.manage.import',
    labelKey: 'command.convention.manage.import',
    keys: undefined,
    run: () => {
      if (deps.openConventionImportPreview === undefined) {
        return portMissing('convention.manage.import', 'openConventionImportPreview')
      }
      deps.openConventionImportPreview()
    },
  })
  target.register({
    id: 'convention.import.confirm',
    labelKey: 'command.convention.import.confirm',
    keys: undefined,
    run: () => {
      if (deps.confirmConventionImportPreview === undefined) {
        return portMissing('convention.import.confirm', 'confirmConventionImportPreview')
      }
      deps.confirmConventionImportPreview()
    },
  })
  target.register({
    id: 'convention.import.cancel',
    labelKey: 'command.convention.import.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelConventionImportPreview === undefined) {
        return portMissing('convention.import.cancel', 'cancelConventionImportPreview')
      }
      deps.cancelConventionImportPreview()
    },
  })
  target.register({
    id: 'convention.import.keep_mine',
    labelKey: 'command.convention.import.keep_mine',
    keys: undefined,
    run: () => {
      if (deps.keepMineConventionImport === undefined) {
        return portMissing('convention.import.keep_mine', 'keepMineConventionImport')
      }
      deps.keepMineConventionImport()
    },
  })
  target.register({
    id: 'convention.import.take_file',
    labelKey: 'command.convention.import.take_file',
    keys: undefined,
    run: () => {
      if (deps.takeFileConventionImport === undefined) {
        return portMissing('convention.import.take_file', 'takeFileConventionImport')
      }
      deps.takeFileConventionImport()
    },
  })
  target.register({
    id: 'convention.replace_chapter_open',
    labelKey: 'command.convention.replace_chapter_open',
    keys: undefined,
    run: () => {
      if (deps.openConventionReplace === undefined) {
        return portMissing('convention.replace_chapter_open', 'openConventionReplace')
      }
      deps.openConventionReplace()
    },
  })
  target.register({
    id: 'convention.replace_chapter_open_rule',
    labelKey: 'command.convention.replace_chapter_open_rule',
    keys: undefined,
    run: () => {
      if (deps.openConventionReplaceForRule === undefined) {
        return portMissing('convention.replace_chapter_open_rule', 'openConventionReplaceForRule')
      }
      deps.openConventionReplaceForRule()
    },
  })
  target.register({
    id: 'convention.replace_chapter_select_all',
    labelKey: 'command.convention.replace_chapter_select_all',
    keys: undefined,
    run: () => {
      if (deps.selectAllConventionReplace === undefined) {
        return portMissing('convention.replace_chapter_select_all', 'selectAllConventionReplace')
      }
      deps.selectAllConventionReplace()
    },
  })
  target.register({
    id: 'convention.replace_chapter_select_none',
    labelKey: 'command.convention.replace_chapter_select_none',
    keys: undefined,
    run: () => {
      if (deps.selectNoneConventionReplace === undefined) {
        return portMissing('convention.replace_chapter_select_none', 'selectNoneConventionReplace')
      }
      deps.selectNoneConventionReplace()
    },
  })
  target.register({
    id: 'convention.replace_chapter_confirm',
    labelKey: 'command.convention.replace_chapter_confirm',
    keys: undefined,
    run: () => {
      if (deps.confirmConventionReplace === undefined) {
        return portMissing('convention.replace_chapter_confirm', 'confirmConventionReplace')
      }
      deps.confirmConventionReplace()
    },
  })
  target.register({
    id: 'convention.replace_chapter_rescan',
    labelKey: 'command.convention.replace_chapter_rescan',
    keys: undefined,
    run: () => {
      if (deps.rescanConventionReplace === undefined) {
        return portMissing('convention.replace_chapter_rescan', 'rescanConventionReplace')
      }
      deps.rescanConventionReplace()
    },
  })
  target.register({
    id: 'convention.replace_chapter_close',
    labelKey: 'command.convention.replace_chapter_close',
    keys: undefined,
    run: () => {
      if (deps.closeConventionReplace === undefined) {
        return portMissing('convention.replace_chapter_close', 'closeConventionReplace')
      }
      deps.closeConventionReplace()
    },
  })
  target.register({
    id: 'ai.translate.promote',
    labelKey: 'command.ai.translate.promote',
    keys: ['Mod+Shift+Enter'],
    run: () => {
      if (deps.promoteAiTranslate === undefined) {
        return portMissing('ai.translate.promote', 'promoteAiTranslate')
      }
      deps.promoteAiTranslate()
    },
  })
  for (const [id, number] of [
    ['ai.translate.promote_variant_1', 1],
    ['ai.translate.promote_variant_2', 2],
    ['ai.translate.promote_variant_3', 3],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: undefined,
      run: () => {
        if (deps.promoteAiTranslateVariant === undefined) {
          return portMissing(id, 'promoteAiTranslateVariant')
        }
        deps.promoteAiTranslateVariant(number)
      },
    })
  }

  /**
   * Same shape as `history.confirm_restore`/`history.cancel_restore`: two commands, no default
   * keys — the dialog only appears after a held `⌘⇧↵`, reachable by Tab on its own buttons.
   */
  for (const [id, port] of [
    ['ai.translate.confirm_promote', 'confirmPendingPromote'],
    ['ai.translate.cancel_promote', 'cancelPendingPromote'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: undefined,
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.9, PHASE 3 — `ai.translate.batch_run` (FR73, AD-22, Decision 1/2)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `keys: undefined` — cùng lý lẽ đã ghi cho `ai.translate.run`/`ai.translate.cancel` ngay
   * trên: `Mod+Enter`/`Escape` đã bị hai command khác chiếm, và một chuỗi hợp âm còn rảnh cho
   * riêng lệnh này là quyết định của Ice, không phải một lượt đoán. Tới được bằng nút bấm
   * trên panel VÀ bằng màn hình gán phím (Story 1.21, FR22).
   *
   * `ai.translate.cancel` KHÔNG có một command riêng cho lô — §Tasks spec 4.9 Phase 3: "reuse
   * the existing `ai.translate.cancel` for both call shapes". Cổng LOẠI TRỪ LẪN NHAU ("a batch
   * refuses while a single run streams, and the reverse") sống trong THÂN handler thật ở
   * `main.ts`, không ở đây — dep này chỉ là một cổng tiêm `() => void`, không biết gì về
   * `aiTranslateState.ts`.
   */
  target.register({
    id: 'ai.translate.batch_run',
    labelKey: 'command.ai.translate.batch_run',
    keys: undefined,
    run: () => {
      if (deps.runAiTranslateBatch === undefined) {
        return portMissing('ai.translate.batch_run', 'runAiTranslateBatch')
      }
      deps.runAiTranslateBatch()
    },
  })

  target.register({
    id: 'ai.translate.chapter_run',
    labelKey: 'command.ai.translate.chapter_run',
    keys: undefined,
    run: () => {
      if (deps.runAiTranslateChapter === undefined) {
        return portMissing('ai.translate.chapter_run', 'runAiTranslateChapter')
      }
      deps.runAiTranslateChapter()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.10, PHASE 2 — NÚT "THỬ LẠI" (FR75, AD-22, Decision 2)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `keys: undefined` cho cả hai — cùng lý lẽ đã ghi cho `ai.translate.run`/`.cancel` ở trên:
   * không hợp âm mặc định rảnh chỗ có nghĩa, tới được bằng nút bấm trên panel VÀ bằng màn hình
   * gán phím (Story 1.21, FR22). `retryable` chỉ cấp quyền HIỆN nút (Panel ẩn nó khi
   * `retryable !== true`, §Always spec 4.10) — bản thân handler thật ở `main.ts` gác lại LẦN
   * NỮA bằng chính cờ đó, cùng khuôn hai lớp phòng thủ mọi command AI khác trong tệp này dùng.
   */
  target.register({
    id: 'ai.translate.retry',
    labelKey: 'command.ai.translate.retry',
    keys: undefined,
    run: () => {
      if (deps.retryAiTranslate === undefined) {
        return portMissing('ai.translate.retry', 'retryAiTranslate')
      }
      deps.retryAiTranslate()
    },
  })
  target.register({
    id: 'ai.translate.batch_retry',
    labelKey: 'command.ai.translate.batch_retry',
    keys: undefined,
    run: () => {
      if (deps.retryAiTranslateBatch === undefined) {
        return portMissing('ai.translate.batch_retry', 'retryAiTranslateBatch')
      }
      deps.retryAiTranslateBatch()
    },
  })

  target.register({
    id: 'ai.translate.batch_discard',
    labelKey: 'command.ai.translate.batch_discard',
    keys: undefined,
    run: () => {
      if (deps.discardAiTranslateBatch === undefined) {
        return portMissing('ai.translate.batch_discard', 'discardAiTranslateBatch')
      }
      deps.discardAiTranslateBatch()
    },
  })
  target.register({
    id: 'ai.translate.promote_batch',
    labelKey: 'command.ai.translate.promote_batch',
    keys: ['Mod+Alt+Shift+Enter'],
    run: () => {
      if (deps.promoteAiTranslateBatch === undefined) {
        return portMissing('ai.translate.promote_batch', 'promoteAiTranslateBatch')
      }
      deps.promoteAiTranslateBatch()
    },
  })

  // ── Story 1.21 — màn hình phím tắt ────────────────────────────────────────────
  //
  // 🔴 NĂM ID TĨNH, và đó là §KHÔNG-LÀM ⑤ viết thành chữ ký — cùng khuôn `toggleDictSource`
  // và `toggleLookupPin`. Bảng phím tắt có một hàng cho MỖI command đang đăng ký (29+ hàng,
  // và con số đó lớn lên mỗi story), nên "một command cho mỗi hàng" phá chính cơ chế đếm
  // tĩnh mà `check-commands.mjs` dùng (`COMMAND_FLOOR`) — và một id không tồn tại lúc dựng
  // màn hình thì chính màn hình này không gán lại được cho nó.
  // ⇒ handler đọc **hàng đang nhắm** từ trạng thái quanh nó, tại thời điểm chạy.
  //
  // ⚠️ Cả bốn command giữ **0 hợp âm mặc định**, và đó là chủ ý kép: họ `Mod+Alt+…` đã kín
  // chỗ có nghĩa, `shortcuts.open` tới được qua Cài đặt (`Mod+Comma`), ba còn lại bằng Tab +
  // Enter/Space trong mục Phím tắt, VÀ chúng là nhiên liệu cho `unbound()` — xem đoạn
  // `check-commands.mjs` bắt đầu "AC6 — `unbound()` phải có phần tử THẬT".
  target.register({
    id: 'shortcuts.open',
    palette: true,
    labelKey: 'command.shortcuts.open',
    pointer: { kind: 'via', reason: 'Cài đặt mở ra có mục Phím tắt.', via: 'settings.open' },
    keys: undefined,
    run: () => {
      if (deps.openShortcuts === undefined) return portMissing('shortcuts.open', 'openShortcuts')
      deps.openShortcuts()
    },
  })
  for (const [id, port] of [
    ['shortcuts.capture', 'captureShortcut'],
    ['shortcuts.unassign', 'unassignShortcut'],
    ['shortcuts.reset', 'resetShortcut'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: undefined,
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }
}

/**
 * Đăng ký bộ command khởi động và dựng keymap. Gọi **một lần**, từ `src/main.ts`.
 *
 * ⚠️ Gọi lần thứ hai ⇒ `register()` ném vì id trùng. Đó là hành vi ĐÚNG (AC2) chứ không
 * phải một chỗ cần nới: hai lượt cài đặt trong một tiến trình nghĩa là hai keymap cùng
 * nghe một cửa sổ, và cái sau sẽ dispatch mọi hợp âm hai lần.
 *
 * ─────────────────────────────────────────────────────────────────────────────
 * 🔴 §Bẫy 5 — **hợp âm đọc từ đĩa gây xung đột ⇒ ứng dụng không mở được**
 * ─────────────────────────────────────────────────────────────────────────────
 * `createKeymap` **ném** khi hai command trùng hợp âm, và hàm này chạy **trước `mount()`**.
 * Một `global.db` sửa tay *(hoặc một lượt nhập cấu hình từ máy khác)* là đủ để một cú ném ở
 * đó cho ra **cửa sổ trắng** — và người dùng mất luôn đường vào để sửa chính cái làm hỏng.
 *
 * Chốt: dựng thử **trước**, rơi về bộ mặc định nếu trượt, và ứng dụng lên bình thường.
 *
 * ⚠️ Story 1.20 làm việc đó bằng một registry **nháp**, vì lớp hợp âm của đĩa khi ấy nằm
 * trong chính `spec.keys` nên thử nó đòi một lượt `register()` thứ hai. Story 1.21 gỡ nhu
 * cầu đó: lớp của đĩa nay là tham số `overrides` của `createKeymap`, và `createKeymap`
 * **chỉ đọc** registry. ⇒ thử ngay trên registry thật, 0 registry nháp, và một biến thể
 * ít hơn để hai đường trôi khỏi nhau.
 *
 * 🔴 Và chẩn đoán không dừng ở `console.error` nữa — nó vào [`shortcutsDiskRejection`] để
 * màn hình phím tắt nói ra một câu (AC13, đóng `deferred-work.md §*Deferred from: 1-7-tang-ghi-du-lieu-mot-writer-noi-tiep-va-luoc-do-co-phien-ban (2026-08-04)*`).
 */
export function installCommands(deps: CommandDeps): Keymap {
  const isMac = deps.isMac ?? detectIsMac()
  installedIsMac = isMac

  // Bộ MẶC ĐỊNH của sản phẩm, luôn luôn — xem doc-comment của `registerAll`. Sau dòng này
  // `spec.keys` là câu trả lời cho *"mặc định của thao tác này là gì"*, và AC8 đứng lên nó.
  registerAll(registry, deps)

  const fromDisk = deps.bindings
  if (fromDisk !== undefined) {
    try {
      keymap = createKeymap(registry, { isMac }, fromDisk)
      liveOverrides = fromDisk
      diskRejection = null
      return keymap
    } catch (err) {
      diskRejection = String(err)
      console.error(
        '[commands] hợp âm đọc từ `global.db` không dựng được keymap — rơi về hợp âm mặc ' +
          'định. Lựa chọn phím tắt KHÔNG bị xoá, chỉ tạm không áp; màn hình phím tắt là ' +
          `chỗ sửa. Nguyên nhân: ${diskRejection}`,
      )
    }
  }

  // Đường mặc định. ⚠️ Một lần ném Ở ĐÂY là lỗi lập trình *(hai hằng số hợp âm trong chính
  // tệp này giành nhau)*, không phải lỗi dữ liệu của người dùng — nên nó ĐƯỢC ném lên, và
  // `src/main.ts` vẽ nó ra thay vì để lại một cửa sổ trắng.
  keymap = createKeymap(registry, { isMac })
  liveOverrides = {}
  return keymap
}

/**
 * ═══════════════════════════════════════════════════════════════════════════════
 * 🔴 STORY 1.21 — BỀ MẶT LÚC CHẠY CỦA MÀN HÌNH PHÍM TẮT
 * ═══════════════════════════════════════════════════════════════════════════════
 *
 * Sáu hàm dưới đây là **cửa duy nhất** mà `src/config/shortcutsState.ts` được
 * đi qua. Vì sao chúng ở đây chứ không ở lớp giao diện:
 * `registry` và `keymap` là biến module của tệp này, và một bản sao của chúng ở tầng trên
 * là đúng thứ §Dev Notes ⑤ cảnh báo — hai nguồn cho một sự thật.
 *
 * ⚠️ **KHÔNG** đọc `commandRegistry.unbound()` hay `spec.keys` từ màn hình. Cả hai trả lời
 * *thời điểm cài đặt* kể từ story này; doc-comment ở `./registry.ts` ghi mệnh đề đầy đủ.
 */

/** Mọi hợp âm ĐANG CÓ HIỆU LỰC, kèm chuỗi đã phân giải. Nguồn lúc chạy của AC12. */
export function effectiveBindings(): readonly Binding[] {
  return keymap === null ? [] : keymap.bindings()
}

/**
 * Các thao tác **chưa gán phím nào** lúc chạy — `list()` trừ đi các id có trong
 * [`effectiveBindings`]. AC5 · AC12.
 *
 * ⚠️ Khác `commandRegistry.unbound()`, và khác biệt đó là cả nội dung của AC12: một lượt
 * gán phím **không** đi qua `register()`, nên `unbound()` không bao giờ biết nó đã xảy ra.
 */
export function effectiveUnbound(): readonly CommandSpec[] {
  const bound = new Set(effectiveBindings().map((b) => b.id))
  return registry.list().filter((spec) => !bound.has(spec.id))
}

/**
 * Hợp âm **mặc định của sản phẩm** cho một thao tác — thứ mà nút *"trả về mặc định"* khôi
 * phục. AC8.
 *
 * Đọc thẳng `spec.keys`, và điều đó chỉ đúng vì `registerAll` không còn nướng đĩa vào đó
 * (xem doc-comment của nó). Mảng rỗng ⇒ sản phẩm cố ý không gán phím cho thao tác này.
 */
export function defaultChordsFor(id: CommandId): readonly string[] {
  return registry.list().find((spec) => spec.id === id)?.keys ?? []
}

/**
 * Lớp của NGƯỜI DÙNG cho một thao tác, hoặc `null` nếu họ chưa đè lên gì.
 *
 * ⚠️ `null` *(chưa ai đè)* và `[]` *(cố ý không có phím)* là **hai** câu trả lời khác nhau
 * — đó là cả AC8. Xem `ChordOverrides` ở `./keys.ts` về ba trạng thái.
 */
export function overrideFor(id: CommandId): readonly string[] | null {
  return Object.prototype.hasOwnProperty.call(liveOverrides, id) ? liveOverrides[id] : null
}

/** Toàn bộ lớp người dùng đang có hiệu lực. Màn hình dựng lượt gán tiếp theo từ đây. */
export function currentOverrides(): ChordOverrides {
  return liveOverrides
}

/** Xem [`diskRejection`]. `null` ⇒ hợp âm trên đĩa đã được áp bình thường. AC13. */
export function shortcutsDiskRejection(): string | null {
  return diskRejection
}

/** Một thao tác khác đang giữ đúng phím này. Xem [`conflictFor`]. */
export type ChordConflict = {
  /** Hợp âm nguyên văn của **đối thủ**, để hiện lên màn hình. */
  chord: string
  /** Khoá phân giải chung của cả hai. */
  resolved: string
  heldBy: CommandId
}

/**
 * Hợp âm này có đụng một thao tác KHÁC không? AC3 · AC9.
 *
 * 🔴 So trên **`resolved`**, không trên chuỗi hợp âm. Trên macOS `Mod+D` và `Meta+D` là hai
 * chuỗi khác nhau nhưng cùng phân giải thành `Meta+KeyD` — một phép so chuỗi để lọt đúng ca
 * đó và cho ra hai command giành một phím mà màn hình nói *"không xung đột"*.
 *
 * `null` cũng là câu trả lời cho một hợp âm **không phân giải được**: chỗ gọi đã tự bắt ca
 * đó bằng `chordFromEvent` trả `null` (AC11), và dựng một xung đột-ma ở đây thì tệ hơn.
 */
export function conflictFor(chord: string, id: CommandId): ChordConflict | null {
  let resolved: string
  try {
    resolved = resolveChord(chord, { isMac: installedIsMac })
  } catch {
    return null
  }
  for (const binding of effectiveBindings()) {
    if (binding.resolved === resolved && binding.id !== id) {
      return { chord: binding.chord, resolved, heldBy: binding.id }
    }
  }
  return null
}

/** Kết quả một lượt dựng lại keymap. `detail` chỉ để chẩn đoán — nó không đi lên giao diện. */
export type ApplyOutcome = { ok: true } | { ok: false; detail: string }

/**
 * Áp một lớp hợp âm mới **NGAY**, không khởi động lại. AC2 · AC12.
 *
 * ─────────────────────────────────────────────────────────────────────────────
 * 🔴 §Bẫy 9 — DỰNG XONG MỚI THAY, và thứ tự đó là cả tính an toàn của hàm
 * ─────────────────────────────────────────────────────────────────────────────
 * `createKeymap` ném khi lớp mới gây xung đột. Thay biến `keymap` **trước** khi biết lượt
 * dựng có thành công không — hoặc bắt lỗi rồi để `keymap` thành `null` — là **toàn bộ bàn
 * phím ứng dụng chết** sau một lượt gán sai, và người dùng mất luôn đường bàn phím để sửa
 * nó. Dựng vào một biến tạm, gán khi và chỉ khi thành công.
 *
 * Không ném: một lượt gán trượt là một câu trả lời cho màn hình, không một sự cố.
 *
 * ⚠️ Hàm này **không** ghi đĩa. Ghi là việc của `src/config/shortcutsState.ts`, và tách
 * đôi có chủ: một lượt áp trong phiên phải chạy được kể cả khi lượt ghi trượt (AD-21).
 */
export function applyBindings(next: ChordOverrides): ApplyOutcome {
  if (keymap === null) {
    return { ok: false, detail: 'applyBindings() gọi trước installCommands()' }
  }
  let rebuilt: Keymap
  try {
    rebuilt = createKeymap(registry, { isMac: installedIsMac }, next)
  } catch (err) {
    return { ok: false, detail: String(err) }
  }
  keymap = rebuilt
  liveOverrides = next
  // Lượt gán vừa rồi ĐÃ áp được, nên câu *"bộ phím trên đĩa chưa được áp"* hết đúng — để
  // nó ở lại là một câu báo lỗi sống lâu hơn cái lỗi nó mô tả.
  diskRejection = null
  return { ok: true }
}

/**
 * Gắn keymap vào cửa sổ. Trả về hàm gỡ.
 *
 * `gate` là cửa **nuốt hợp âm** — xem [`KeymapGate`]. Story 1.19 dùng nó để một lớp phủ khai
 * `aria-modal` hành xử **đúng như** nó khai: không một command toàn cục nào chạy phía sau nó.
 *
 * ⚠️ `noUnusedLocals` đang bật — dùng hàm gỡ hoặc `void` nó tường minh ở chỗ gọi.
 */
export function attachKeyboard(target: EventTarget, gate?: KeymapGate): () => void {
  if (keymap === null) {
    throw new Error('[commands] attachKeyboard() gọi trước installCommands() — không có keymap nào để gắn.')
  }
  /**
   * 🔴 STORY 1.21 — PROXY ỔN ĐỊNH, và nó vá một cái bẫy đo được.
   *
   * `attachKeymap(keymap, …)` đóng gói **đối tượng** được truyền vào: listener ở
   * `keys.ts` gọi `keymap.handle(event)` trên đúng tham số đó, không trên biến module của
   * tệp này. ⇒ [`applyBindings`] gán một keymap mới vào biến module và listener **không
   * bao giờ nhìn thấy nó** — triệu chứng là *"gán phím xong, phím mới không chạy, phím cũ
   * vẫn chạy"*, và không lỗi nào ném.
   *
   * ⚠️ Không gỡ-rồi-gắn-lại thay cho proxy: `attachKeymap` ném ở lần gắn thứ hai vào cùng
   * target (`keys.ts`), nên đường đó đòi giữ đúng thứ tự `dispose()` → `attach()` ở mỗi
   * lượt gán, và một lượt ném giữa chừng để cửa sổ **không còn listener nào**. Một lớp uỷ
   * quyền hai dòng thì không có trạng thái nào để làm hỏng.
   */
  const proxy: Keymap = {
    handle: (event) => (keymap === null ? false : keymap.handle(event)),
    bindings: () => (keymap === null ? [] : keymap.bindings()),
  }
  return attachKeymap(proxy, target, gate)
}
