import { readonly, ref } from 'vue'
import type { DeepReadonly, Ref } from 'vue'
import type { IpcError } from './i18n'
import { aiConfigListModels, aiConfigListModelsCancel } from './config/aiconfig'
import type { AiModelListOutcome } from './config/aiconfig'
import { quickAiConfigListModels, quickAiConfigListModelsCancel } from './config/quickAiConfig'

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

/** Only a user action may call this: saving the key, picking a provider while a key exists, or the reload button. */
export async function loadAiModelList(scope: AiModelListScope): Promise<void> {
  const mine = ++sequences[scope]
  put(scope, { status: 'loading', listed: null, error: null })
  const result = scope === 'quick' ? await quickAiConfigListModels() : await aiConfigListModels(scope)
  if (mine !== sequences[scope]) return
  if (result.error !== null) {
    put(scope, { status: 'error', listed: null, error: result.error })
    return
  }
  const outcome = result.outcome
  if (outcome === null || outcome.kind === 'cancelled') {
    put(scope, idle())
    return
  }
  if (outcome.kind === 'not_configured') {
    put(scope, { status: 'not_configured', listed: null, error: null })
    return
  }
  put(scope, { status: 'listed', listed: outcome, error: null })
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
