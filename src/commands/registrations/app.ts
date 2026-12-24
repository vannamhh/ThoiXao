import { portMissing } from '../deps.ts'
import type { CommandDeps } from '../deps.ts'
import type { Registry } from '../registry.ts'

export function registerToolsMenu(target: Registry, deps: CommandDeps): void {
  target.register({
    id: 'titlebar.tools.toggle',
    labelKey: 'command.titlebar.tools.toggle',
    keys: undefined,
    run: () => {
      if (deps.toggleToolsMenu === undefined) return portMissing('titlebar.tools.toggle', 'toggleToolsMenu')
      deps.toggleToolsMenu()
    },
  })
}

export function registerPalette(target: Registry, deps: CommandDeps): void {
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
}

export function registerSettings(target: Registry, deps: CommandDeps): void {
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
}

export function registerShortcuts(target: Registry, deps: CommandDeps): void {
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
