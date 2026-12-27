import { computed, readonly, ref } from 'vue'
import type { DeepReadonly, Ref } from 'vue'
import { createQuickLookup } from '../quickLookupState'
import { lookupTab, refuseLookupPin, toggleLookupPin } from './lookupHistoryState'
import { currentQuery, runLookup } from './lookupPanelState'

const query = ref('')
const listWanted = ref(false)

/** The box of the Dictionary tab; independent of the Mod+K one. */
export const lookupSearch = createQuickLookup()

export const lookupSearchQuery: DeepReadonly<Ref<string>> = readonly(query)

/** `true` while the result list stands in the place of the record, on the Dictionary tab. */
export const lookupSearchIsShowing = computed(
  () => lookupTab.value === 'record' && listWanted.value && lookupSearch.status.value !== 'idle',
)

/** `composing` stores the text but sends no query: an IME composition is not a finished word. */
export function setLookupSearchQuery(value: string, composing = false): void {
  query.value = value
  if (composing) return
  listWanted.value = true
  void lookupSearch.run(value)
}

export function showLookupSearchResults(): void {
  listWanted.value = true
}

/** Back to the record; the typed text and its results stay. */
export function hideLookupSearchResults(): void {
  listWanted.value = false
}

/** Re-asks the typed query after the enabled sources or their order changed. */
export function refreshLookupSearch(): void {
  if (lookupSearch.status.value !== 'idle') void lookupSearch.run(query.value)
}

/** Every lookup the user asks for elsewhere goes through here, so its record never lands behind the list. */
export async function runLookupInRecord(text: string): Promise<void> {
  hideLookupSearchResults()
  await runLookup(text)
}

/** Handler of `lookup.open_search_result`. With the list hidden it brings the list back unless its row is already on screen. */
export function openLookupSearchResult(): void {
  const headword = lookupSearch.selectedHeadword()
  if (!lookupSearchIsShowing.value) {
    if (headword === null || headword !== currentQuery.value) showLookupSearchResults()
    return
  }
  if (headword !== null) void runLookupInRecord(headword)
}

/** Handler of `lookup.toggle_pin`: the entry behind the list is out of sight, so it is never pinned from there. */
export function toggleVisibleLookupPin(): void {
  if (lookupSearchIsShowing.value) refuseLookupPin()
  else toggleLookupPin()
}

export function resetLookupSearch(): void {
  query.value = ''
  listWanted.value = false
  lookupSearch.clear()
}
