/**
 * AiModelPicker: renders what Rust already filtered, priced and sorted (never re-sorts), shows
 * the sentence for each I/O matrix row, and emits one `pick` per click.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'

const invokeMock = vi.fn()
vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
  Channel: class {},
}))

type Model = {
  id: string
  input_usd_per_million: number | null
  output_usd_per_million: number | null
  price_source: 'page' | 'openrouter' | 'bundled' | null
  price_as_of: string | null
  recommended: boolean
}

const page = (id: string, input: number, output: number, recommended = false): Model => ({
  id, input_usd_per_million: input, output_usd_per_million: output, price_source: 'page', price_as_of: null, recommended,
})
const unpriced = (id: string): Model => ({
  id, input_usd_per_million: null, output_usd_per_million: null, price_source: null, price_as_of: null, recommended: false,
})

function outcome(models: Model[], extra: Record<string, unknown> = {}) {
  return {
    kind: 'listed',
    models,
    saved_model_listed: null,
    price_status: 'read',
    price_host: 'platform.claude.com',
    price_read_at: Date.UTC(2026, 11, 12, 9, 5),
    listed_at: Date.UTC(2026, 11, 12, 9, 6),
    ...extra,
  }
}

async function mounted(answer: unknown, props: { savedModel?: string; disabled?: boolean; scope?: 'global' | 'quick' } = {}) {
  vi.resetModules()
  invokeMock.mockReset()
  invokeMock.mockImplementation(async () => answer)
  const lists = await import('../../src/aiModelListState')
  const Picker = (await import('../../src/AiModelPicker.vue')).default
  const scope = props.scope ?? 'global'
  if (answer !== undefined) await lists.loadAiModelList(scope)
  const wrapper = mount(Picker, { attachTo: document.body, props: { scope, savedModel: props.savedModel ?? '', disabled: props.disabled ?? false } })
  await flushPromises()
  return { wrapper, lists }
}

beforeEach(() => {
  document.body.innerHTML = ''
  vi.spyOn(console, 'error').mockImplementation(() => undefined)
  vi.spyOn(console, 'info').mockImplementation(() => undefined)
})
afterEach(() => { vi.restoreAllMocks() })

const ids = (wrapper: Awaited<ReturnType<typeof mounted>>['wrapper']) => wrapper.findAll('[data-model-id]').map((b) => b.attributes('data-model-id'))

describe('rows', () => {
  it('M1: keeps the order Rust sent, marks only the recommended row and prices with comma decimals', async () => {
    const { wrapper } = await mounted(outcome([page('claude-sonnet-5-5', 2, 10, true), page('cheap', 0.1, 0.5), page('dear', 15, 75)]))
    expect(ids(wrapper)).toEqual(['claude-sonnet-5-5', 'cheap', 'dear'])
    expect(wrapper.findAll('[data-model-recommended]')).toHaveLength(1)
    expect(wrapper.get('[data-model-id="claude-sonnet-5-5"] [data-model-recommended]').text()).toBe('Đề xuất')
    const prices = wrapper.findAll('[data-model-price]').map((p) => p.text())
    expect(prices).toEqual(['vào $2 · ra $10 mỗi 1M token', 'vào $0,1 · ra $0,5 mỗi 1M token', 'vào $15 · ra $75 mỗi 1M token'])
  })

  it('M6: a model without a price says so and never shows $0', async () => {
    const zero: Model = { ...page('zero', 0, 0), price_source: 'page' }
    const half: Model = { ...page('half', 1, 0), price_source: 'page' }
    const { wrapper } = await mounted(outcome([unpriced('new-model'), zero, half, page('ok', 1, 2)]))
    const prices = wrapper.findAll('[data-model-price]').map((p) => p.text())
    expect(prices.slice(0, 3)).toEqual(['chưa có giá', 'chưa có giá', 'chưa có giá'])
    expect(wrapper.text()).not.toMatch(/\$0(?![,\d])/)
  })

  it('a price under one ten-thousandth shows a floor, not 0', async () => {
    const { wrapper } = await mounted(outcome([page('tiny', 0.00001, 0.00002)]))
    expect(wrapper.get('[data-model-price]').text()).toBe('vào $<0,0001 · ra $<0,0001 mỗi 1M token')
  })

  it('a bundled price carries its date, a page price does not', async () => {
    const bundled: Model = { ...page('mistral-large-latest', 0.5, 1.5), price_source: 'bundled', price_as_of: '2026-12-12' }
    const { wrapper } = await mounted(outcome([bundled, page('p', 1, 2)], { price_status: 'not_applicable', price_host: null, price_read_at: null }))
    const prices = wrapper.findAll('[data-model-price]').map((p) => p.text())
    expect(prices[0]).toBe('vào $0,5 · ra $1,5 mỗi 1M token (giá bảng đóng gói, ngày 2026-12-12)')
    expect(prices[1]).not.toContain('bảng đóng gói')
  })

  it('M4: shows the id as Rust sent it and marks the saved model', async () => {
    const { wrapper } = await mounted(outcome([page('gemini-3.8-flash', 1, 2, true), page('other', 1, 2)]), { savedModel: 'gemini-3.8-flash' })
    expect(wrapper.get('[data-model-id="gemini-3.8-flash"]').attributes('aria-pressed')).toBe('true')
    expect(wrapper.get('[data-model-id="other"]').attributes('aria-pressed')).toBe('false')
  })

  it('an empty list says so', async () => {
    const { wrapper } = await mounted(outcome([]))
    expect(wrapper.get('[data-model-list="empty"]').text()).toContain('không trả mô hình nào hợp để dịch')
    expect(wrapper.findAll('[data-model-id]')).toHaveLength(0)
  })
})

describe('a long list', () => {
  const many = (count: number) => Array.from({ length: count }, (_, i) => page(`vendor/claude-${String(i + 1)}`, 1, 2))
  const typed = async (wrapper: Awaited<ReturnType<typeof mounted>>['wrapper'], text: string) => {
    await wrapper.get('[data-model-filter]').setValue(text)
  }

  it('shows the first ten in the order Rust sent and says how many there are', async () => {
    const models = many(12)
    const { wrapper } = await mounted(outcome(models))
    expect(ids(wrapper)).toEqual(models.slice(0, 10).map((m) => m.id))
    expect(wrapper.get('[data-model-count]').text()).toBe('Hiện 10 trong 12 mô hình. Gõ để lọc.')
  })

  it('ten models or fewer need no filter', async () => {
    const { wrapper } = await mounted(outcome(many(10)))
    expect(ids(wrapper)).toHaveLength(10)
    expect(wrapper.find('[data-model-filter]').exists()).toBe(false)
    expect(wrapper.find('[data-model-count]').exists()).toBe(false)
  })

  it('the filter reaches past the first ten, matches every word in any order and ignores case', async () => {
    const { wrapper } = await mounted(outcome([...many(12), page('openai/GPT-6-mini', 1, 2), page('openai/gpt-6', 1, 2)]))
    await typed(wrapper, ' Mini  gpt ')
    expect(ids(wrapper)).toEqual(['openai/GPT-6-mini'])
    expect(wrapper.get('[data-model-count]').text()).toBe('Hiện 1 trong 1 mô hình khớp.')
    await typed(wrapper, 'claude')
    expect(ids(wrapper)).toHaveLength(10)
    expect(wrapper.get('[data-model-count]').text()).toBe('Hiện 10 trong 12 mô hình khớp.')
  })

  it('no match says so instead of leaving an empty list, and clearing the filter brings the rows back', async () => {
    const { wrapper } = await mounted(outcome(many(12)))
    await typed(wrapper, 'zzz')
    expect(ids(wrapper)).toHaveLength(0)
    expect(wrapper.get('[data-model-list="no_match"]').text()).toBe('Không có mô hình nào khớp “zzz”.')
    await typed(wrapper, '')
    expect(ids(wrapper)).toHaveLength(10)
  })

  it('a filter still in force stays visible when an update returns a short list', async () => {
    const { wrapper, lists } = await mounted(outcome(many(12)))
    await typed(wrapper, 'zzz')
    invokeMock.mockImplementation(async () => outcome(many(3)))
    await lists.loadAiModelList('global')
    await flushPromises()
    expect(wrapper.find('[data-model-filter]').exists()).toBe(true)
    expect(wrapper.find('[data-model-list="no_match"]').exists()).toBe(true)
  })

  it('the filter does not carry over to the list of another tier or provider', async () => {
    const { wrapper, lists } = await mounted(outcome(many(12)))
    const filter = () => (wrapper.get('[data-model-filter]').element as HTMLInputElement).value
    await lists.loadAiModelList('work')
    await typed(wrapper, 'zzz')
    await wrapper.setProps({ scope: 'work' })
    expect(filter()).toBe('')
    await typed(wrapper, 'zzz')
    lists.clearAiModelList('work')
    await flushPromises()
    await lists.loadAiModelList('work')
    await flushPromises()
    expect(filter()).toBe('')
  })
})

describe('sentences', () => {
  it('M3: a saved model missing from the list is reported only when it is false', async () => {
    const missing = (await mounted(outcome([page('a', 1, 2)], { saved_model_listed: false }), { savedModel: 'retired' })).wrapper
    expect(missing.get('[data-model-saved-missing]').text()).toBe('Mô hình đang lưu (retired) không còn trong danh sách của nhà cung cấp.')
    expect(ids(missing)).toEqual(['a'])
    for (const listedState of [true, null]) {
      const { wrapper } = await mounted(outcome([page('a', 1, 2)], { saved_model_listed: listedState }), { savedModel: 'a' })
      expect(wrapper.find('[data-model-saved-missing]').exists()).toBe(false)
    }
  })

  it('a page read names the host', async () => {
    const { wrapper } = await mounted(outcome([page('a', 1, 2)]))
    expect(wrapper.get('[data-model-source]').text()).toContain('Giá đọc từ platform.claude.com lúc')
  })

  it('M8 and M9: an unreadable or unreachable page is a warning, and the list stays', async () => {
    const unreadable = await mounted(outcome([unpriced('a')], { price_status: 'unreadable', price_read_at: null }))
    expect(unreadable.wrapper.get('[data-model-source]').text()).toContain('Không đọc được bảng giá của platform.claude.com')
    expect(unreadable.wrapper.get('[data-model-source]').classes()).toContain('model-picker-alert')
    expect(ids(unreadable.wrapper)).toEqual(['a'])
    const network = await mounted(outcome([unpriced('a')], { price_status: 'network_error', price_read_at: null }))
    expect(network.wrapper.get('[data-model-source]').text()).toContain('Không tải được bảng giá của platform.claude.com (lỗi mạng)')
    expect(ids(network.wrapper)).toEqual(['a'])
  })

  it('M10: OpenRouter prices say where they came from; no price page is named', async () => {
    const openrouter: Model = { ...page('x/y', 1, 2), price_source: 'openrouter' }
    const { wrapper } = await mounted(outcome([openrouter], { price_status: 'not_applicable', price_host: null, price_read_at: null }))
    expect(wrapper.get('[data-model-source]').text()).toBe('Giá lấy từ OpenRouter.')
  })

  it('a provider with no price page and no OpenRouter price shows no source line', async () => {
    const { wrapper } = await mounted(outcome([unpriced('llama3')], { price_status: 'not_applicable', price_host: null, price_read_at: null }))
    expect(wrapper.find('[data-model-source]').exists()).toBe(false)
  })

  it('M5: an error replaces the list with its translated sentence', async () => {
    vi.resetModules()
    invokeMock.mockReset()
    invokeMock.mockRejectedValue({ code: 'ai_config.test_key_rejected', message_key: 'ai_config.test_key_rejected', params: {}, retryable: false })
    const lists = await import('../../src/aiModelListState')
    const Picker = (await import('../../src/AiModelPicker.vue')).default
    await lists.loadAiModelList('global')
    const wrapper = mount(Picker, { props: { scope: 'global', savedModel: 'm', disabled: false } })
    expect(wrapper.get('[data-model-list="error"]').attributes('role')).toBe('alert')
    expect(wrapper.findAll('[data-model-id]')).toHaveLength(0)
  })

  it('not configured asks for the key; idle shows only the load button', async () => {
    const notConfigured = await mounted({ kind: 'not_configured' })
    expect(notConfigured.wrapper.get('[data-model-list="not_configured"]').text()).toContain('Cần lưu khoá API')
    const idle = await mounted(undefined)
    expect(idle.wrapper.find('[data-model-list]').exists()).toBe(false)
    expect(idle.wrapper.get('[data-model-reload]').text()).toBe('Tải danh sách mô hình')
  })

  it('a loaded list relabels the button as update and shows when it was saved', async () => {
    const { wrapper } = await mounted(outcome([page('a', 1, 2)]))
    expect(wrapper.get('[data-model-reload]').text()).toBe('Cập nhật')
    expect(wrapper.get('[data-model-listed-at]').text()).toMatch(/^Cập nhật lúc \d{2}\/\d{2}\/\d{4} \d{2}:\d{2}\.?$/)
  })

  it('a load in flight shows the busy line and blocks a second load', async () => {
    vi.resetModules()
    invokeMock.mockReset()
    invokeMock.mockImplementation(() => new Promise(() => undefined))
    const lists = await import('../../src/aiModelListState')
    const Picker = (await import('../../src/AiModelPicker.vue')).default
    void lists.loadAiModelList('global')
    const wrapper = mount(Picker, { props: { scope: 'global', savedModel: '', disabled: false } })
    expect(wrapper.get('[data-model-list="loading"]').text()).toContain('Đang tải')
    expect(wrapper.get('[data-model-reload]').attributes('disabled')).toBeDefined()
  })
})

describe('events', () => {
  it('a click emits one pick with the id; Enter on the focused button goes through the same form', async () => {
    const { wrapper } = await mounted(outcome([page('a', 1, 2), page('b', 1, 2)]))
    await wrapper.get('[data-model-id="b"]').trigger('click')
    await wrapper.get('[data-model-id="a"]').element.closest('form')?.dispatchEvent(new Event('submit', { cancelable: true }))
    expect(wrapper.emitted('pick')).toEqual([['b'], ['a']])
    expect(wrapper.emitted('reload')).toBeUndefined()
  })

  it('the reload button emits reload and never starts a load itself', async () => {
    const { wrapper } = await mounted(outcome([page('a', 1, 2)]))
    invokeMock.mockClear()
    await wrapper.get('[data-model-reload]').trigger('click')
    expect(wrapper.emitted('reload')).toHaveLength(1)
    expect(invokeMock).not.toHaveBeenCalled()
  })

  it('M7: disabled turns off every row and the reload button', async () => {
    const { wrapper } = await mounted(outcome([page('a', 1, 2), page('b', 1, 2)]), { disabled: true })
    for (const button of wrapper.findAll('button')) expect(button.attributes('disabled')).toBeDefined()
    await wrapper.get('[data-model-id="a"]').trigger('click')
    expect(wrapper.emitted('pick')).toBeUndefined()
  })

  it('mounting the picker starts no load', async () => {
    const { wrapper } = await mounted(undefined)
    expect(invokeMock).not.toHaveBeenCalled()
    wrapper.unmount()
  })
})
