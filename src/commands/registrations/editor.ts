import { portMissing } from '../deps.ts'
import type { CommandDeps } from '../deps.ts'
import type { Registry } from '../registry.ts'

export function registerEditor(target: Registry, deps: CommandDeps): void {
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

  target.register({
    id: 'editor.confirm_segment',
    labelKey: 'command.editor.confirm_segment',
    keys: ['Enter'],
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
}
