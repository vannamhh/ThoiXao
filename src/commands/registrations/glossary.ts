import { portMissing } from '../deps.ts'
import type { CommandDeps } from '../deps.ts'
import type { Registry } from '../registry.ts'

export function registerGlossaryTerms(target: Registry, deps: CommandDeps): void {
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
}

export function registerGlossaryReview(target: Registry, deps: CommandDeps): void {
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
}
