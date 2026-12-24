import { portMissing } from '../deps.ts'
import type { CommandDeps } from '../deps.ts'
import type { Registry } from '../registry.ts'

export function registerMarksAndConvention(target: Registry, deps: CommandDeps): void {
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
}
