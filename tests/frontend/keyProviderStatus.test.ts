import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'

const aiConfigGetMock = vi.fn()
const invokeMock = vi.fn()
vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invokeMock(...args), Channel: class {} }))
vi.mock('../../src/config/project', () => ({ listDomainLog: async () => ({ entries: [], error: null }) }))

const MISMATCH = 'Khoá đã lưu là của OpenAI — dán khoá xAI rồi bấm Lưu khoá.'
const UNKNOWN = 'Chưa biết khoá đã lưu là của hãng nào — dán lại khoá xAI rồi bấm Lưu khoá.'
const CONFIGURED = 'Đã cấu hình — khoá đang lưu trong keychain của hệ điều hành.'

beforeEach(() => {
  document.body.innerHTML = ''
  invokeMock.mockReset()
  aiConfigGetMock.mockReset()
})
afterEach(() => { vi.restoreAllMocks() })

describe('keyStatusLine', () => {
  it('maps the saved record against the selected provider', async () => {
    const { keyStatusLine, keyProviderRecord } = await import('../../src/config/keyProvider')
    const label = (key: string): string => key.replace('settings.ai_config.provider_', '')
    expect(keyProviderRecord(' XAI ', '')).toBe('xai')
    expect(keyProviderRecord('custom', 'http://A.example/v1')).toBe('custom|a.example')
    expect(keyStatusLine(true, 'xai', 'xai', '', label).key).toBe('settings.ai_config.key_status_configured')
    expect(keyStatusLine(true, 'openai', 'xai', '', label)).toEqual({
      key: 'settings.ai_config.key_status_mismatch',
      params: { key_provider: 'openai', provider: 'xai' },
    })
    expect(keyStatusLine(true, null, 'xai', '', label)).toEqual({
      key: 'settings.ai_config.key_status_provider_unknown',
      params: { provider: 'xai' },
    })
    expect(keyStatusLine(true, 'custom|a.example', 'custom', 'http://b.example/v1', label).params).toEqual({
      key_provider: 'custom (a.example)',
      provider: 'custom (b.example)',
    })
    expect(keyStatusLine(true, 'openai', 'ollama', '', label).key).toBe('settings.ai_config.key_status_configured')
    expect(keyStatusLine(false, 'openai', 'xai', '', label).key).toBe('settings.ai_config.key_status_not_configured')
    expect(keyStatusLine(null, null, 'xai', '', label).key).toBe('settings.ai_config.key_status_unknown')
  })
})

describe('tError labels the provider records', () => {
  it('turns raw records into the labels of the provider buttons', async () => {
    const { tError } = await import('../../src/i18n')
    const err = (key: string, params: Record<string, string>) => ({ code: 'x', message_key: key, params, retryable: false })
    expect(tError(err('err.ai_config.key_provider_mismatch', { key_provider: 'openai', provider: 'custom|b.example' })))
      .toBe('Khoá đã lưu là của OpenAI — dán khoá Endpoint khác (b.example) rồi bấm Lưu khoá.')
    expect(tError(err('err.ai_config.key_provider_unknown', { provider: 'ollama' })))
      .toBe('Chưa biết khoá đã lưu là của hãng nào — dán lại khoá Ollama · máy này rồi bấm Lưu khoá.')
  })
})

describe('K10 key status opens already mismatched, with no call to the provider', () => {
  it('shows the mismatch under the main key field, then the unknown line, then the plain line', async () => {
    vi.resetModules()
    vi.doMock('../../src/config/aiconfig', () => ({
      aiConfigGet: (...args: unknown[]) => aiConfigGetMock(...args),
      aiConfigSaveField: vi.fn(),
      aiConfigClearOverride: vi.fn(),
      aiConfigSaveKey: vi.fn(),
      aiConfigDeleteKey: vi.fn(),
      aiConfigListModels: vi.fn(async () => ({ outcome: null, error: null })),
      aiConfigListModelsCancel: vi.fn(),
      aiConfigStoredModels: vi.fn(async () => ({ outcome: { kind: 'none' }, error: null })),
    }))
    const rows = [
      { field: 'provider', value: 'xai', tier: 'global', shadowed: null },
      { field: 'endpoint', value: 'https://api.x.ai/v1', tier: 'global', shadowed: null },
      { field: 'model', value: '', tier: 'global', shadowed: null },
    ]
    const reply = (keyProvider: string | null) => ({ fields: rows, defaultSystemPrompt: '', workTierAvailable: false, keyConfigured: true, keyProvider, error: null })
    aiConfigGetMock.mockResolvedValue(reply('openai'))
    const settingsState = await import('../../src/settingsState')
    const aiConfigState = await import('../../src/aiConfigState')
    const SettingsOverlay = (await import('../../src/SettingsOverlay.vue')).default
    settingsState.openSettings()
    settingsState.selectSettingsSection('ai_and_model')
    await aiConfigState.loadAiConfigSection()
    const wrapper = mount(SettingsOverlay, { attachTo: document.body })
    await flushPromises()
    expect(wrapper.get('.ai-key-field').text()).toContain(MISMATCH)

    aiConfigGetMock.mockResolvedValue(reply(null))
    await aiConfigState.loadAiConfigSection()
    await flushPromises()
    expect(wrapper.get('.ai-key-field').text()).toContain(UNKNOWN)

    aiConfigGetMock.mockResolvedValue(reply('xai'))
    await aiConfigState.loadAiConfigSection()
    await flushPromises()
    expect(wrapper.get('.ai-key-field').text()).toContain(CONFIGURED)
    expect(invokeMock.mock.calls.every(([command]) => command === 'quick_ai_config_get' || command === 'quick_ai_config_stored_models')).toBe(true)
    wrapper.unmount()
    settingsState.resetSettings()
    aiConfigState.resetAiConfigSection()
  })

  it('shows the same lines under the quick key field', async () => {
    vi.resetModules()
    vi.doUnmock('../../src/config/aiconfig')
    const fields = [
      { field: 'quick_provider', value: 'xai' },
      { field: 'quick_endpoint', value: 'https://api.x.ai/v1' },
      { field: 'quick_model', value: '' },
    ]
    const quickWire = (keyProvider: string | null) => ({ auto_enabled: false, auto_eligible: false, fields, source: 'incomplete', key_configured: true, key_provider: keyProvider, ready: false, not_ready: [] })
    invokeMock.mockImplementation(async (command: string) => command === 'ai_config_get' ? { fields: [], work_tier_available: true, key_configured: false, ready: false, not_ready: [], default_system_prompt: '' } : command === 'quick_ai_config_get' ? quickWire('openai') : null)
    const state = await import('../../src/quickAiConfigState')
    const main = await import('../../src/aiConfigState')
    await main.loadAiConfigSection()
    main.selectAiConfigViewTier('global')
    await state.loadQuickAiConfigSection()
    const component = (await import('../../src/SettingsQuickAiSection.vue')).default
    const wrapper = mount(component)
    await flushPromises()
    const status = () => wrapper.get('[data-quick-ai-key-status]').text()
    expect(status()).toBe(MISMATCH)

    invokeMock.mockImplementation(async (command: string) => command === 'quick_ai_config_get' ? quickWire(null) : null)
    await state.loadQuickAiConfigSection()
    await flushPromises()
    expect(status()).toBe(UNKNOWN)

    invokeMock.mockImplementation(async (command: string) => command === 'quick_ai_config_get' ? quickWire('xai') : null)
    await state.loadQuickAiConfigSection()
    await flushPromises()
    expect(status()).toBe(CONFIGURED)
    expect(invokeMock.mock.calls.every(([command]) => command !== 'ai_config_list_models' && command !== 'quick_ai_config_list_models')).toBe(true)
    wrapper.unmount()
  })
})
