import { readonly, ref } from 'vue'
import type { DeepReadonly, Ref } from 'vue'
import type { IpcError } from './i18n'
import { aiConfigListModels, aiConfigListModelsCancel, aiConfigStoredModels } from './config/aiconfig'
import type { AiModelListOutcome } from './config/aiconfig'
import { quickAiConfigListModels, quickAiConfigListModelsCancel, quickAiConfigStoredModels } from './config/quickAiConfig'

export type AiModelListScope = 'global' | 'work' | 'quick'
export type AiModelListed = Extract<AiModelListOutcome, { kind: 'listed' }>
export type AiModelListStatus = 'idle' | 'loading' | 'listed' | 'not_configured' | 'error'

export type AiModelListEntry = {
  status: AiModelListStatus
  listed: AiModelListed | null
  error: IpcError | null
}

const SCOPES: readonly AiModelListScope[] = ['global', 'work', 'quick']

function idle(): AiModelListEntry {
  return { status: 'idle', listed: null, error: null }
}

const entries = ref<Record<AiModelListScope, AiModelListEntry>>({ global: idle(), work: idle(), quick: idle() })
const sequences: Record<AiModelListScope, number> = { global: 0, work: 0, quick: 0 }

export const aiModelLists: DeepReadonly<Ref<Record<AiModelListScope, AiModelListEntry>>> = readonly(entries)

function put(scope: AiModelListScope, entry: AiModelListEntry): void {
  entries.value = { ...entries.value, [scope]: entry }
}

function cancelRunning(scope: AiModelListScope): void {
  if (entries.value[scope].status !== 'loading') return
  if (scope === 'quick') void quickAiConfigListModelsCancel()
  else void aiConfigListModelsCancel()
}

export type StoredListRead = 'stored' | 'empty' | 'stale' | 'error'

/** Reads the stored list for the scope's effective provider and endpoint; never touches the network. `stale` means a newer action superseded this read. */
export async function showStoredAiModelList(scope: AiModelListScope): Promise<StoredListRead> {
  const mine = ++sequences[scope]
  cancelRunning(scope)
  put(scope, idle())
  const result = scope === 'quick' ? await quickAiConfigStoredModels() : await aiConfigStoredModels(scope)
  if (mine !== sequences[scope]) return 'stale'
  if (result.error !== null) {
    put(scope, { status: 'error', listed: null, error: result.error })
    return 'error'
  }
  if (result.outcome?.kind === 'listed') {
    put(scope, { status: 'listed', listed: result.outcome, error: null })
    return 'stored'
  }
  return 'empty'
}

/** Only a user action may call this: the update button, or saving a key when nothing is stored. A failed load keeps the list on screen. */
export async function loadAiModelList(scope: AiModelListScope): Promise<void> {
  const mine = ++sequences[scope]
  const previous = entries.value[scope].listed
  put(scope, { status: 'loading', listed: previous, error: null })
  const result = scope === 'quick' ? await quickAiConfigListModels() : await aiConfigListModels(scope)
  if (mine !== sequences[scope]) return
  if (result.error !== null) {
    put(scope, { status: 'error', listed: previous, error: result.error })
    return
  }
  const outcome = result.outcome
  if (outcome === null || outcome.kind === 'cancelled' || outcome.kind === 'none') {
    put(scope, { status: previous === null ? 'idle' : 'listed', listed: previous, error: null })
    return
  }
  if (outcome.kind === 'not_configured') {
    put(scope, { status: 'not_configured', listed: previous, error: null })
    return
  }
  put(scope, { status: 'listed', listed: outcome, error: null })
}

/** After a key is saved: a first load only when no list is stored for this provider and endpoint. */
export async function loadAiModelListIfUnsaved(scope: AiModelListScope): Promise<void> {
  if ((await showStoredAiModelList(scope)) !== 'empty') return
  await loadAiModelList(scope)
}

/** Drops the list and stops a load in flight; a list never outlives the scope or provider it was read for. */
export function clearAiModelList(scope: AiModelListScope): void {
  cancelRunning(scope)
  sequences[scope] += 1
  put(scope, idle())
}

export function resetAiModelLists(): void {
  for (const scope of SCOPES) {
    cancelRunning(scope)
    sequences[scope] += 1
  }
  entries.value = { global: idle(), work: idle(), quick: idle() }
}
