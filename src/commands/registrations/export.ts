import { portMissing } from '../deps.ts'
import type { CommandDeps } from '../deps.ts'
import type { Registry } from '../registry.ts'

export function registerExport(target: Registry, deps: CommandDeps): void {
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
}

export function registerAlignment(target: Registry, deps: CommandDeps): void {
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
}
