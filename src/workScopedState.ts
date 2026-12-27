import { refreshAiConfigReadiness } from './aiConfigState'
import { resetAiPromptInspector } from './aiPromptInspectorState'
import { resetAiTranslateBatch } from './aiTranslateBatchState'
import { resetAiTranslate } from './aiTranslateState'
import { resetAlignment } from './alignmentState'
import { resetConventionImport } from './conventionImportState'
import { resetConventionManage } from './conventionManageState'
import { resetCopyTranslation } from './copyTranslationState'
import { resetExportWorkScope } from './exportState'
import { resetGlossaryHarvest } from './glossaryHarvestState'
import { resetGlossaryImport } from './glossaryImportState'
import { resetGlossaryManage } from './glossaryManageState'
import { resetGlossaryQueue } from './glossaryQueueState'
import { resetGlossaryQuickAdd } from './glossaryQuickAddState'
import { resetOpenWorkLifecycle } from './modes/libraryWorks'
import { resetReading, resetReadingToc } from './modes/readingState'
import { resetEditorPanel } from './panels/editorPanelState'
import { resetLookupPanel } from './panels/lookupPanelState'
import { resetLookupSearch } from './panels/lookupSearchState'
import { resetSegmentHistory } from './panels/segmentHistoryState'
import { resetSegmentSelection } from './panels/segmentSelectionState'
import { resetSourcePanel } from './panels/sourcePanelState'
import { resetPromptImport } from './promptSetImportState'
import { resetProofread } from './proofreadState'
import { resetReviewerImport } from './reviewerImportState'
import { resetReviewMode } from './reviewModeState'
import { resetTmImport } from './tmImportState'

/**
 * Drops everything that carries the identity of the Work that was open. Call it once Rust holds the
 * new Work. Row ids restart at 1 in every `project.db`: an id kept across the switch does not fail,
 * it reads or overwrites another row of the new Work.
 */
export function resetWorkScopedState(): void {
  resetSourcePanel()
  resetLookupPanel()
  resetLookupSearch()
  resetEditorPanel()
  resetSegmentHistory()
  resetConventionManage()
  resetConventionImport()
  resetReading()
  resetReadingToc()
  resetAiPromptInspector()
  resetAiTranslate()
  resetAiTranslateBatch()
  resetProofread()
  resetSegmentSelection()
  resetReviewMode()
  resetGlossaryQueue()
  resetGlossaryQuickAdd()
  resetGlossaryHarvest()
  resetGlossaryManage()
  resetGlossaryImport()
  resetTmImport()
  resetPromptImport()
  resetAlignment()
  resetReviewerImport()
  resetCopyTranslation()
  resetExportWorkScope()
  resetOpenWorkLifecycle()
  void refreshAiConfigReadiness()
}
