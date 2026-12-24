import { portMissing } from '../deps.ts'
import type { CommandDeps } from '../deps.ts'
import type { Registry } from '../registry.ts'

export function registerTmLookup(target: Registry, deps: CommandDeps): void {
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
}

export function registerTmManage(target: Registry, deps: CommandDeps): void {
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
}
