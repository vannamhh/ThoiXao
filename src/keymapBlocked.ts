import { chordFromEvent, conflictFor, detectIsMac } from './commands'
import type { ChordEvent } from './commands/keys'
import { alignmentOverlayIsOpen } from './alignmentState'
import { bilingualImportPreviewIsOpen } from './bilingualImportPreviewState'
import { chapterMergeOverlayIsOpen } from './chapterMergeState'
import { chapterSplitOverlayIsOpen } from './chapterSplitState'
import { captureIsArmed } from './config/shortcutsState'
import { conventionManageIsOpen } from './conventionManageState'
import { conventionReplaceIsOpen } from './conventionReplaceState'
import { exportOverlayIsOpen } from './exportState'
import { aiPromptInspectorIsOpen } from './aiPromptInspectorState'
import { harvestOverlayIsOpen } from './glossaryHarvestState'
import { importOverlayIsOpen } from './glossaryImportState'
import { manageOverlayIsOpen } from './glossaryManageState'
import { queueOverlayIsOpen } from './glossaryQueueState'
import { importPreviewIsOpen } from './importPreviewState'
import { lookupDrawerIsOpen } from './layout/lookupDrawerState'
import { libraryImportOverlayIsOpen } from './modes/libraryImportOverlayState'
import { libraryWorkDeleteAsk } from './modes/libraryRescan'
import { currentMode } from './modes/modeState'
import { readingMarksOpen, readingTocOpen } from './modes/readingState'
import { paletteIsOpen } from './paletteState'
import { attributionIsOpen } from './panels/dictSourcesState'
import { sentenceMenuIsOpen } from './panels/sentenceMenuState'
import { promptImportOverlayIsOpen } from './promptSetImportState'
import { promptLibraryOverlayIsOpen } from './promptLibraryState'
import { proofreadMemoryIsOpen } from './proofreadMemoryState'
import { proofreadScopeIsOpen } from './proofreadState'
import { reviewerImportOverlayIsOpen } from './reviewerImportState'
import { settingsOverlayIsOpen, settingsOwnsChord } from './settingsState'
import { tmImportOverlayIsOpen } from './tmImportState'
import { tmManageOverlayIsOpen } from './tmManageState'

/** The drawer holds the live Lookup panel, so the chords that act on that panel keep running. */
function lookupDrawerOwnsChord(event: ChordEvent): boolean {
  const chord = chordFromEvent(event, { isMac: detectIsMac() })
  if (chord === null) return false
  const heldBy = conflictFor(chord, '')?.heldBy
  return heldBy !== undefined && (heldBy.startsWith('lookup.') || heldBy === 'tm.concordance')
}

/** True while an `aria-modal` layer is open: no chord may run behind it. */
export function keymapIsBlocked(event: ChordEvent): boolean {
  return (
    sentenceMenuIsOpen() ||
    attributionIsOpen.value ||
    captureIsArmed.value ||
    queueOverlayIsOpen.value ||
    harvestOverlayIsOpen.value ||
    manageOverlayIsOpen.value ||
    paletteIsOpen.value ||
    tmManageOverlayIsOpen.value ||
    tmImportOverlayIsOpen.value ||
    exportOverlayIsOpen.value ||
    chapterMergeOverlayIsOpen.value ||
    chapterSplitOverlayIsOpen.value ||
    libraryImportOverlayIsOpen.value ||
    libraryWorkDeleteAsk.value !== null ||
    (currentMode.value === 'library' &&
      (importPreviewIsOpen.value || bilingualImportPreviewIsOpen.value)) ||
    // The table of contents stays open across a mode switch; it is only on screen in reading mode.
    (currentMode.value === 'reading' && (readingMarksOpen.value || readingTocOpen.value)) ||
    (lookupDrawerIsOpen.value && !lookupDrawerOwnsChord(event)) ||
    reviewerImportOverlayIsOpen.value ||
    alignmentOverlayIsOpen.value ||
    importOverlayIsOpen.value ||
    (settingsOverlayIsOpen.value && !settingsOwnsChord(event)) ||
    promptLibraryOverlayIsOpen.value ||
    promptImportOverlayIsOpen.value ||
    aiPromptInspectorIsOpen.value ||
    proofreadScopeIsOpen.value ||
    proofreadMemoryIsOpen.value ||
    conventionManageIsOpen.value ||
    conventionReplaceIsOpen.value
  )
}
