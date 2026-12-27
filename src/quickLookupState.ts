import { computed, readonly, ref, shallowReadonly, shallowRef } from 'vue'
import { lookupDictionary, quickLookup } from './config/dict'
import type { LookupResponse, QuickGroup, QuickGroupId, QuickLookupResponse, QuickRow } from './config/dict'
import type { IpcError } from './i18n'
import { everySourceOffForRoute } from './panels/dictSourcesState'
import { notFoundOf, queryTooShortOf } from './panels/lookupPanelState'
import { lookupBodyOf } from './panels/lookupView'
import type { LookupBody } from './panels/lookupView'

export type QuickLookupRow = { key: string; group: QuickGroupId; row: QuickRow }

/** `unavailable` is a reply that never came (no IPC bridge), never read as "no results". */
export type QuickLookupStatus = 'idle' | 'loading' | 'error' | 'unavailable' | 'no_layers' | 'no_results' | 'ready'

/** One independent quick-lookup box: its results, cursor and preview. */
export function createQuickLookup() {
  const response = shallowRef<QuickLookupResponse | null>(null)
  const error = shallowRef<IpcError | null>(null)
  const pending = ref(false)
  const asked = ref(false)
  const cursor = ref(0)

  const previewHeadword = ref<string | null>(null)
  const previewResponse = shallowRef<LookupResponse | null>(null)
  const previewError = shallowRef<IpcError | null>(null)
  const previewPending = ref(false)

  let sequence = 0
  let previewSequence = 0

  const queryTruncated = computed(() => response.value?.query_truncated ?? false)
  const skipped = computed<readonly string[]>(() => response.value?.skipped ?? [])

  /** Every group except a genuinely empty one; an outdated or failed group stays visible by name. */
  const groups = computed<readonly QuickGroup[]>(() =>
    (response.value?.groups ?? []).filter((group) => group.status !== 'empty'),
  )

  const rows = computed<readonly QuickLookupRow[]>(() =>
    groups.value.flatMap((group) =>
      group.rows.map((row, i) => ({ key: `${group.id}:${String(i)}`, group: group.id, row })),
    ),
  )

  const status = computed<QuickLookupStatus>(() => {
    if (pending.value) return 'loading'
    const res = response.value
    if (res === null) {
      if (error.value !== null) return 'error'
      return asked.value ? 'unavailable' : 'idle'
    }
    if (!res.layers_loaded) return 'no_layers'
    if (groups.value.length === 0) return 'no_results'
    return 'ready'
  })

  const previewBody = computed<LookupBody>(() => {
    const grouped = previewResponse.value?.grouped ?? null
    const resolved = !previewPending.value && previewError.value === null && previewResponse.value !== null
    const route = grouped?.route ?? null
    return lookupBodyOf({
      error: previewError.value !== null,
      never: previewHeadword.value === null,
      resolved,
      layersLoaded: grouped?.layers_loaded ?? true,
      tooShort: resolved && grouped !== null && queryTooShortOf(grouped),
      everySourceOff: route !== null && everySourceOffForRoute(route),
      notFound: resolved && grouped !== null && notFoundOf(grouped),
      displayable: previewError.value === null && previewResponse.value !== null,
    })
  })

  function clearPreview(): void {
    previewSequence += 1
    previewHeadword.value = null
    previewResponse.value = null
    previewError.value = null
    previewPending.value = false
  }

  function clear(): void {
    sequence += 1
    response.value = null
    error.value = null
    pending.value = false
    asked.value = false
    cursor.value = 0
    clearPreview()
  }

  /** Previews the row under the cursor with the Lookup panel's own command; never records history. */
  async function loadPreview(): Promise<void> {
    const mine = ++previewSequence
    const current = rows.value.at(cursor.value)
    previewResponse.value = null
    previewError.value = null
    if (current === undefined) {
      previewHeadword.value = null
      previewPending.value = false
      return
    }
    previewHeadword.value = current.row.headword
    previewPending.value = true
    const { response: result, error: err } = await lookupDictionary(current.row.headword)
    if (mine !== previewSequence) return
    previewPending.value = false
    previewResponse.value = result
    previewError.value = err
  }

  /** Runs `raw` (trimmed) as a quick lookup; only the newest reply is applied. An empty query clears. */
  async function run(raw: string): Promise<void> {
    const trimmed = raw.trim()
    if (trimmed === '') {
      clear()
      return
    }
    const mine = ++sequence
    pending.value = true
    asked.value = true
    const { response: result, error: err } = await quickLookup(trimmed)
    if (mine !== sequence) return
    pending.value = false
    response.value = result
    error.value = err
    cursor.value = 0
    await loadPreview()
  }

  function aim(index: number): void {
    if (index < 0 || index >= rows.value.length || index === cursor.value) return
    cursor.value = index
    void loadPreview()
  }

  function selectNext(): void {
    const count = rows.value.length
    if (count > 0) aim((cursor.value + 1) % count)
  }

  function selectPrev(): void {
    const count = rows.value.length
    if (count > 0) aim((cursor.value - 1 + count) % count)
  }

  /** The row Enter acts on; `null` while a newer query is in flight, so Enter never opens a stale row. */
  function selectedHeadword(): string | null {
    if (pending.value) return null
    return rows.value.at(cursor.value)?.row.headword ?? null
  }

  return {
    cursor: readonly(cursor),
    error: shallowReadonly(error),
    groups,
    previewBody,
    previewError: shallowReadonly(previewError),
    previewHeadword: readonly(previewHeadword),
    previewPending: readonly(previewPending),
    previewResponse: shallowReadonly(previewResponse),
    queryTruncated,
    rows,
    skipped,
    status,
    aim,
    clear,
    run,
    selectNext,
    selectPrev,
    selectedHeadword,
  }
}

export type QuickLookup = ReturnType<typeof createQuickLookup>
