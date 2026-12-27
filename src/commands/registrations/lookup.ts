import { portMissing } from '../deps.ts'
import type { CommandDeps } from '../deps.ts'
import type { Registry } from '../registry.ts'

export function registerLookup(target: Registry, deps: CommandDeps): void {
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
    ['lookup.open_search_result', 'openLookupSearchResult'],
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
}
