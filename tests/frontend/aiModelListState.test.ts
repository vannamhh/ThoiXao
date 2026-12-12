/**
 * Model list state (AD-15): a list is read only after a user action, belongs to one scope and
 * provider, and never survives either. The Rust side has its own fake servers (`model_list_contract`).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises } from '@vue/test-utils'

const invokeMock = vi.fn()

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
  Channel: class {},
}))
vi.mock('../../src/config/project', () => ({
  listDomainLog: async () => ({ entries: [], error: null }),
}))

type Fields = Record<string, string>

function mainGet(provider: string, keyConfigured: boolean, model = 'm') {
  const values: Fields = {
    provider,
    endpoint: provider === 'ollama' ? 'http://localhost:11434/v1' : 'https://e.example.com/v1',
    model,
    temperature: '',
    max_tokens: '',
  }
  return {
    fields: Object.entries(values).map(([field, value]) => ({ field, value, tier: 'global', shadowed: null })),
    work_tier_available: true,
    key_configured: keyConfigured,
    ready: true,
  }
}

function quickGet(provider: string, keyConfigured: boolean | null, model = 'small') {
  return {
    auto_enabled: false,
    auto_eligible: true,
    fields: [
      { field: 'quick_provider', value: provider },
      { field: 'quick_endpoint', value: 'https://q.example.com/v1' },
      { field: 'quick_model', value: model },
    ],
    source: 'dedicated',
    key_configured: keyConfigured,
    ready: true,
    not_ready: [],
  }
}

function listed(ids: string[], extra: Record<string, unknown> = {}) {
  return {
    kind: 'listed',
    models: ids.map((id, index) => ({
      id,
      input_usd_per_million: 1,
      output_usd_per_million: 2,
      price_source: 'page',
      price_as_of: null,
      recommended: index === 0,
    })),
    saved_model_listed: null,
    price_status: 'read',
    price_host: 'platform.claude.com',
    price_read_at: 1_700_000_000_000,
    ...extra,
  }
}

const ipcError = { code: 'ai_config.test_key_rejected', message_key: 'err.k', params: {}, retryable: false }

type Replies = {
  main?: ReturnType<typeof mainGet>
  quick?: ReturnType<typeof quickGet>
  list?: (command: string, args: unknown) => unknown
}

function route(replies: Replies) {
  invokeMock.mockImplementation(async (command: string, args: unknown) => {
    if (command === 'ai_config_get') return replies.main ?? mainGet('openai', true)
    if (command === 'quick_ai_config_get') return replies.quick ?? quickGet('openai', true)
    if (command === 'ai_config_list_models' || command === 'quick_ai_config_list_models') {
      return replies.list === undefined ? listed(['a', 'b']) : replies.list(command, args)
    }
    return null
  })
}

const calls = (command: string) => invokeMock.mock.calls.filter(([name]) => name === command)
const listCalls = () => invokeMock.mock.calls.filter(([name]) => String(name).includes('list_models') && !String(name).endsWith('_cancel'))

async function fresh() {
  vi.resetModules()
  const main = await import('../../src/aiConfigState')
  const quick = await import('../../src/quickAiConfigState')
  const lists = await import('../../src/aiModelListState')
  await main.loadAiConfigSection()
  main.selectAiConfigViewTier('global')
  return { main, quick, lists }
}

beforeEach(() => {
  invokeMock.mockReset()
  vi.spyOn(console, 'error').mockImplementation(() => undefined)
  vi.spyOn(console, 'info').mockImplementation(() => undefined)
})

afterEach(() => {
  vi.restoreAllMocks()
})

describe('what starts a model list', () => {
  it('loading both Settings sections reads the saved configuration and lists nothing', async () => {
    route({})
    const { main, quick, lists } = await fresh()
    await main.loadAiConfigSection()
    await quick.loadQuickAiConfigSection()
    await flushPromises()
    expect(listCalls()).toHaveLength(0)
    expect(lists.aiModelLists.value.global.status).toBe('idle')
    expect(lists.aiModelLists.value.quick.status).toBe('idle')
  })

  it('a saved key lists once at the viewed scope; a refused key lists nothing', async () => {
    route({})
    const { main, lists } = await fresh()
    await main.loadAiConfigSection()
    main.setAiConfigKeyDraft('sk-abc')
    await main.saveAiConfigKey()
    await flushPromises()
    expect(calls('ai_config_list_models')).toEqual([['ai_config_list_models', { tier: 'global' }]])
    expect(lists.aiModelLists.value.global.status).toBe('listed')

    invokeMock.mockClear()
    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'ai_config_save_key') throw ipcError
      return command === 'ai_config_get' ? mainGet('openai', true) : null
    })
    main.setAiConfigKeyDraft('sk-bad')
    await main.saveAiConfigKey()
    await flushPromises()
    expect(listCalls()).toHaveLength(0)
  })

  it('choosing a provider lists only for a local runtime; a cloud provider never reuses the stored key', async () => {
    const run = async (provider: 'gemini' | 'openai' | 'ollama', keyConfigured: boolean) => {
      invokeMock.mockReset()
      route({ main: mainGet('custom', keyConfigured, '') })
      const { main } = await fresh()
      await main.loadAiConfigSection()
      await main.selectAiConfigProvider(provider)
      if (main.aiConfigPresetConfirm.value !== null) await main.confirmAiConfigPreset()
      await flushPromises()
      return listCalls().length
    }
    expect(await run('gemini', true)).toBe(0)
    expect(await run('openai', true)).toBe(0)
    expect(await run('openai', false)).toBe(0)
    expect(await run('ollama', false)).toBe(1)
  })

  it('the reload button lists the saved configuration again', async () => {
    route({})
    const { main, lists } = await fresh()
    await main.loadAiConfigSection()
    await main.reloadAiConfigModelList()
    await main.reloadAiConfigModelList()
    expect(calls('ai_config_list_models')).toHaveLength(2)
    expect(lists.aiModelLists.value.global.status).toBe('listed')
  })

  it('the quick key lists through the quick command only; a quick cloud preset lists nothing, a local one lists', async () => {
    route({ quick: quickGet('custom', true, '') })
    const { quick, lists } = await fresh()
    await quick.loadQuickAiConfigSection()
    quick.setQuickAiConfigKeyDraft('sk-q')
    await quick.saveQuickAiConfigKey()
    await flushPromises()
    expect(calls('quick_ai_config_list_models')).toHaveLength(1)
    expect(calls('ai_config_list_models')).toHaveLength(0)
    expect(lists.aiModelLists.value.quick.status).toBe('listed')

    invokeMock.mockClear()
    await quick.selectQuickAiProvider('gemini')
    expect(quick.quickAiPresetConfirm.value?.provider).toBe('gemini')
    await quick.confirmQuickAiPreset()
    await flushPromises()
    expect(calls('quick_ai_config_save_fields')).toHaveLength(1)
    expect(listCalls()).toHaveLength(0)

    await quick.selectQuickAiProvider('ollama')
    await quick.confirmQuickAiPreset()
    await flushPromises()
    expect(calls('quick_ai_config_list_models')).toHaveLength(1)
  })

  it('a quick cloud preset with a stored key lists nothing', async () => {
    route({ quick: quickGet('custom', true, '') })
    const { quick } = await fresh()
    await quick.loadQuickAiConfigSection()
    await quick.selectQuickAiProvider('anthropic')
    await quick.confirmQuickAiPreset()
    await flushPromises()
    expect(listCalls()).toHaveLength(0)
  })

  it('the quick scope is locked at Work scope: reload, key and pick start nothing', async () => {
    route({ quick: quickGet('openai', true) })
    const { main, quick } = await fresh()
    await main.loadAiConfigSection()
    await quick.loadQuickAiConfigSection()
    main.selectAiConfigViewTier('work')
    invokeMock.mockClear()
    await quick.reloadQuickAiModelList()
    quick.setQuickAiConfigKeyDraft('sk')
    await quick.saveQuickAiConfigKey()
    await quick.pickQuickAiModel('x')
    await quick.selectQuickAiProvider('gemini')
    expect(invokeMock).not.toHaveBeenCalled()
  })
})

describe('what a list keeps', () => {
  it('M5: a failed reload removes the list of the previous key', async () => {
    let fail = false
    route({
      list: () => {
        if (fail) throw ipcError
        return listed(['a'])
      },
    })
    const { main, lists } = await fresh()
    await main.loadAiConfigSection()
    await main.reloadAiConfigModelList()
    expect(lists.aiModelLists.value.global.listed?.models).toHaveLength(1)
    fail = true
    await main.reloadAiConfigModelList()
    const entry = lists.aiModelLists.value.global
    expect(entry.status).toBe('error')
    expect(entry.listed).toBeNull()
    expect(entry.error?.code).toBe('ai_config.test_key_rejected')
    expect(calls('ai_config_save_field')).toHaveLength(0)
    expect(calls('ai_config_save_fields')).toHaveLength(0)
  })

  it('a not_configured answer and a cancelled answer leave no list', async () => {
    let answer: unknown = { kind: 'not_configured' }
    route({ list: () => answer })
    const { main, lists } = await fresh()
    await main.loadAiConfigSection()
    await main.reloadAiConfigModelList()
    expect(lists.aiModelLists.value.global).toEqual({ status: 'not_configured', listed: null, error: null })
    answer = { kind: 'cancelled' }
    await main.reloadAiConfigModelList()
    expect(lists.aiModelLists.value.global.status).toBe('idle')
  })

  it('a strange answer is an error, never a list', async () => {
    route({ list: () => ({ kind: 'listed', models: 'nope' }) })
    const { main, lists } = await fresh()
    await main.loadAiConfigSection()
    await main.reloadAiConfigModelList()
    expect(lists.aiModelLists.value.global.status).toBe('error')
    expect(lists.aiModelLists.value.global.listed).toBeNull()
  })

  it('switching tier or saving provider or endpoint drops the list', async () => {
    route({})
    const { main, lists } = await fresh()
    await main.loadAiConfigSection()
    await main.reloadAiConfigModelList()
    expect(lists.aiModelLists.value.global.status).toBe('listed')
    main.selectAiConfigViewTier('work')
    expect(lists.aiModelLists.value.global.status).toBe('idle')

    main.selectAiConfigViewTier('global')
    await main.reloadAiConfigModelList()
    main.setAiConfigDraft('endpoint', 'https://other.example.com/v1')
    await main.saveAiConfigField('endpoint')
    expect(lists.aiModelLists.value.global.status).toBe('idle')

    await main.reloadAiConfigModelList()
    main.setAiConfigDraft('model', 'other-model')
    await main.saveAiConfigField('model')
    expect(lists.aiModelLists.value.global.status).toBe('listed')
  })

  it('clearing a Work override of provider or endpoint drops the list read for the old endpoint', async () => {
    const reply = mainGet('openai', true)
    reply.fields = reply.fields.map((f) => (f.field === 'endpoint' ? { ...f, tier: 'work' } : f))
    route({ main: reply })
    const { main, lists } = await fresh()
    main.selectAiConfigViewTier('work')
    await main.reloadAiConfigModelList()
    expect(lists.aiModelLists.value.work.status).toBe('listed')
    await main.clearAiConfigOverride('endpoint')
    expect(lists.aiModelLists.value.work.status).toBe('idle')
    await main.reloadAiConfigModelList()
    await main.clearAiConfigOverride('temperature')
    expect(lists.aiModelLists.value.work.status).toBe('listed')
    await main.clearAllAiConfigOverrides()
    expect(lists.aiModelLists.value.work.status).toBe('idle')
  })

  it('deleting the key drops every main list and the quick key drops the quick list', async () => {
    route({})
    const { main, quick, lists } = await fresh()
    await main.loadAiConfigSection()
    await quick.loadQuickAiConfigSection()
    await main.reloadAiConfigModelList()
    await quick.reloadQuickAiModelList()
    await main.deleteAiConfigKey()
    expect(lists.aiModelLists.value.global.status).toBe('idle')
    await quick.deleteQuickAiConfigKey()
    expect(lists.aiModelLists.value.quick.status).toBe('idle')
  })

  it('clearing a list in flight cancels that scope and ignores the late answer', async () => {
    let release: (value: unknown) => void = () => undefined
    route({ list: () => new Promise((resolve) => { release = resolve }) })
    const { main, lists } = await fresh()
    await main.loadAiConfigSection()
    const loading = main.reloadAiConfigModelList()
    await flushPromises()
    expect(lists.aiModelLists.value.global.status).toBe('loading')
    main.selectAiConfigViewTier('work')
    expect(calls('ai_config_list_models_cancel')).toHaveLength(1)
    release(listed(['late']))
    await loading
    expect(lists.aiModelLists.value.global.status).toBe('idle')
    expect(lists.aiModelLists.value.global.listed).toBeNull()
  })

  it('clearing an idle list sends no cancel', async () => {
    route({})
    const { main } = await fresh()
    await main.loadAiConfigSection()
    main.selectAiConfigViewTier('work')
    main.selectAiConfigViewTier('global')
    expect(calls('ai_config_list_models_cancel')).toHaveLength(0)
    expect(calls('quick_ai_config_list_models_cancel')).toHaveLength(0)
  })

  it('the quick scope cancels through its own command', async () => {
    route({ list: () => new Promise(() => undefined) })
    const { quick, lists } = await fresh()
    await quick.loadQuickAiConfigSection()
    void quick.reloadQuickAiModelList()
    await flushPromises()
    lists.clearAiModelList('quick')
    expect(calls('quick_ai_config_list_models_cancel')).toHaveLength(1)
    expect(calls('ai_config_list_models_cancel')).toHaveLength(0)
  })

  it('of two overlapping loads only the later one is shown', async () => {
    const resolvers: ((value: unknown) => void)[] = []
    route({ list: () => new Promise((resolve) => { resolvers.push(resolve) }) })
    const { main, lists } = await fresh()
    await main.loadAiConfigSection()
    const first = main.reloadAiConfigModelList()
    const second = main.reloadAiConfigModelList()
    await flushPromises()
    resolvers[1]?.(listed(['new']))
    resolvers[0]?.(listed(['old']))
    await Promise.all([first, second])
    expect(lists.aiModelLists.value.global.listed?.models.map((m) => m.id)).toEqual(['new'])
  })

  it('resetAiModelLists empties every scope', async () => {
    route({})
    const { main, quick, lists } = await fresh()
    await main.loadAiConfigSection()
    await quick.loadQuickAiConfigSection()
    await main.reloadAiConfigModelList()
    await quick.reloadQuickAiModelList()
    lists.resetAiModelLists()
    for (const scope of ['global', 'work', 'quick'] as const) expect(lists.aiModelLists.value[scope].status).toBe('idle')
  })
})

describe('what picking a model writes', () => {
  it('main: exactly one `model` field at the viewed tier', async () => {
    route({})
    const { main } = await fresh()
    await main.loadAiConfigSection()
    invokeMock.mockClear()
    await main.pickAiConfigModel('claude-sonnet-5-5')
    expect(calls('ai_config_save_field')).toEqual([
      ['ai_config_save_field', { tier: 'global', field: 'model', value: 'claude-sonnet-5-5' }],
    ])
    expect(calls('ai_config_save_fields')).toHaveLength(0)
    expect(calls('ai_config_clear_override')).toHaveLength(0)
    expect(calls('ai_config_save_key')).toHaveLength(0)
  })

  it('main at Work scope writes the work tier only', async () => {
    route({})
    const { main } = await fresh()
    await main.loadAiConfigSection()
    main.selectAiConfigViewTier('work')
    invokeMock.mockClear()
    await main.pickAiConfigModel('m2')
    expect(calls('ai_config_save_field')).toEqual([
      ['ai_config_save_field', { tier: 'work', field: 'model', value: 'm2' }],
    ])
  })

  it('quick: exactly `quick_model` and nothing else', async () => {
    route({})
    const { quick } = await fresh()
    await quick.loadQuickAiConfigSection()
    invokeMock.mockClear()
    await quick.pickQuickAiModel('gemini-3.8-flash')
    expect(calls('quick_ai_config_save_fields')).toEqual([
      ['quick_ai_config_save_fields', { tier: 'global', fields: [{ field: 'quick_model', value: 'gemini-3.8-flash' }] }],
    ])
    expect(calls('quick_ai_config_save_key')).toHaveLength(0)
  })

  it('a rejected write keeps the stored model and shows the error', async () => {
    route({})
    const { quick } = await fresh()
    await quick.loadQuickAiConfigSection()
    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'quick_ai_config_save_fields') throw ipcError
      return null
    })
    await quick.pickQuickAiModel('x')
    expect(quick.quickAiConfigSaveError.value?.code).toBe('ai_config.test_key_rejected')
    expect(quick.quickAiConfigDrafts.value.quick_model).toBe('small')
  })
})
