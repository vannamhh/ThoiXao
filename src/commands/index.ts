/**
 * Cửa **DUY NHẤT** đăng ký thao tác: lệnh khung ở đây, lệnh từng miền ở `registrations/`.
 * Story 1.6 · AC1 · AC2 · AC3 · AC6 · AD-34 · FR22.
 *
 * ─────────────────────────────────────────────────────────────────────────────
 * ⚠️ TỆP NÀY VẪN NẠP ĐƯỢC BẰNG NODE THUẦN — và đó là một ràng buộc, không phải may mắn
 * ─────────────────────────────────────────────────────────────────────────────
 * Nó và mọi tệp nó `import` (`deps.ts`, `registrations/*.ts`) đều thuần. Không `vue`, không
 * `../modes/**`, không `@tauri-apps/api`. Nhờ vậy Kiểm E của `scripts/check-commands.mjs` nạp được
 * **chính bộ command của sản phẩm** rồi đối chiếu `labelKey` với `vi.json` thật — thay
 * vì đối chiếu với một bản chép trong script, thứ sẽ trôi khỏi sự thật trong hai story.
 *
 * Cách giữ ràng buộc đó mà vẫn có thao tác thật: **handler phụ thuộc trạng thái được
 * TIÊM VÀO** qua `installCommands({ setMode })`. `App.vue` là chỗ nối hai đầu.
 *
 * Command nghiệp vụ nằm ở `registrations/<miền>.ts`; `registerAll` gọi chúng theo đúng thứ tự
 * hiện ở bảng lệnh và màn phím tắt.
 */
import { createRegistry } from './registry.ts'
import { createFocusRegistry } from './focus.ts'
import { attachKeymap, createKeymap, resolveChord } from './keys.ts'
import { PERSISTED_PANEL_IDS } from '../layout/workspaceLayout.ts'
import { portMissing } from './deps.ts'
import type { CommandDeps, ModeId } from './deps.ts'
import { registerLibrary, registerLibraryImport, registerLifecycle } from './registrations/library.ts'
import { registerPalette, registerSettings, registerShortcuts, registerToolsMenu } from './registrations/app.ts'
import { registerImportPreview } from './registrations/importPreview.ts'
import { registerReading } from './registrations/reading.ts'
import { registerLookup } from './registrations/lookup.ts'
import { registerEditor } from './registrations/editor.ts'
import { registerGlossaryReview, registerGlossaryTerms } from './registrations/glossary.ts'
import { registerTmLookup, registerTmManage } from './registrations/tm.ts'
import { registerAlignment, registerExport } from './registrations/export.ts'
import { registerReview } from './registrations/review.ts'
import { registerAiPromotion, registerAiRuns, registerPromptLibrary } from './registrations/ai.ts'
import { registerMarksAndConvention } from './registrations/convention.ts'
import type { CommandId, CommandSpec, Registry } from './registry.ts'
import type { FocusEntry, FocusOwner, FocusRegistry } from './focus.ts'
import type { Binding, ChordOverrides, Keymap, KeymapGate } from './keys.ts'

export type { CommandId, CommandSpec, Registry } from './registry.ts'
export type { FocusEntry, FocusOwner, FocusRegistry } from './focus.ts'
export type { Binding, ChordEvent, ChordOverrides, Keymap } from './keys.ts'
export { chordFromEvent, chordRunsWhileTyping, formatChord, isPrintableCode } from './keys.ts'

export type { CommandDeps, ModeId } from './deps.ts'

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

  // Registration order is the display order of the palette and the shortcuts screen.
  registerLibraryImport(target, deps)
  registerToolsMenu(target, deps)
  registerImportPreview(target, deps)
  registerLibrary(target, deps)
  registerReading(target, deps)
  registerLifecycle(target, deps)
  registerLookup(target, deps)
  registerEditor(target, deps)
  registerGlossaryTerms(target, deps)
  registerTmLookup(target, deps)
  registerExport(target, deps)
  registerReview(target, deps)
  registerAlignment(target, deps)
  registerPalette(target, deps)
  registerTmManage(target, deps)
  registerGlossaryReview(target, deps)
  registerSettings(target, deps)
  registerPromptLibrary(target, deps)
  registerAiRuns(target, deps)
  registerMarksAndConvention(target, deps)
  registerAiPromotion(target, deps)
  registerShortcuts(target, deps)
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
