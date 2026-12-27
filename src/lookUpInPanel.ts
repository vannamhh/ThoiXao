import { isDockSuspended, openPanel, whenDockLive } from './layout/dockController'
import { lookupHasRetreated, openLookupDrawer } from './layout/lookupDrawerState'
import { visibleDockPanels } from './layout/panelVisibilityState'
import { currentMode, setMode } from './modes/modeState'
import { selectLookupTab } from './panels/lookupHistoryState'
import { runLookupInRecord } from './panels/lookupSearchState'
import { closeReviewMode } from './reviewModeState'

/** Puts the Lookup panel on screen from any mode: in the dock, or in the drawer when the window is too small for it. */
async function showLookupPanel(): Promise<void> {
  selectLookupTab('record')
  if (isDockSuspended()) await closeReviewMode()
  if (currentMode.value !== 'workspace') setMode('workspace')
  if (!(await whenDockLive())) return
  if (lookupHasRetreated.value && !visibleDockPanels.value.has('panel.lookup')) {
    openLookupDrawer()
    return
  }
  openPanel('panel.lookup')
}

/** Looks a word up for a user who asked for the Lookup panel by name, so the answer never lands in a hidden panel. */
export async function lookUpInPanel(query: string): Promise<void> {
  await Promise.all([runLookupInRecord(query), showLookupPanel()])
}
