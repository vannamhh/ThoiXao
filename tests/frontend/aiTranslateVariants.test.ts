/**
 * AD-70 phía webview: ba thẻ của một lượt "Dịch" một câu. Mount panel thật, dispatch qua registry
 * thật, giả duy nhất ở biên IPC (`config/aitranslate`) và ở hàm ghi sang Editor.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import { flushPromises } from './support/flushMicrotasks'
import { readFixture } from './support/segmentFixture'
import type { Component } from 'vue'
import type { AiTranslateOutcomeWire, AiTranslatePieceWire, AiTranslateVariantWire } from '../../src/config/aitranslate'
import type { AiTranslateBatchEventWire } from '../../src/config/aitranslate'
import type { CommandDeps } from '../../src/commands'
import type { IpcError } from '../../src/i18n'

const runSegmentMock = vi.fn()
const runBatchMock = vi.fn()
const cancelMock = vi.fn()
const promoteMock = vi.fn()

vi.mock('../../src/config/aitranslate', () => ({
  runAiTranslateSegment: (...args: unknown[]) => runSegmentMock(...args),
  runAiTranslateBatchCall: (...args: unknown[]) => runBatchMock(...args),
  cancelAiTranslateCall: (...args: unknown[]) => cancelMock(...args),
  resendAiCall: vi.fn(),
}))

vi.mock('../../src/config/convention', () => ({
  scanConventionSegments: () => Promise.resolve({ scan: null, error: null }),
  scanConventionSuggestions: () => Promise.resolve({ scan: null, error: null }),
}))

vi.mock('../../src/config/segment', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../src/config/segment')>()
  return { ...actual, readOpenChapterSegments: readFixture }
})

vi.mock('../../src/panels/editorPanelState', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../src/panels/editorPanelState')>()
  return { ...actual, promoteAiTranslationToEditor: (...args: unknown[]) => promoteMock(...args) }
})

type RunResult = { value: AiTranslateOutcomeWire | null; error: IpcError | null }
type OnPiece = (piece: AiTranslatePieceWire) => void

const T1 = 'Con rồng bay lên.'
const T2 = 'Rồng vút lên cao.'
const T3 = 'Một con rồng cất cánh.'

const STREAM_ENDED_ERROR: IpcError = {
  code: 'ai_translate.stream_ended_without_done',
  message_key: 'err.ai_translate.stream_ended_without_done',
  params: {},
  retryable: true,
}

const RESULT_MISSING_ERROR: IpcError = {
  code: 'ai_translate.result_missing',
  message_key: 'err.ai_translate.result_missing',
  params: {},
  retryable: false,
}

function variant(index: number, text: string, flags: Partial<AiTranslateVariantWire> = {}): AiTranslateVariantWire {
  return { index, text, maybe_truncated: false, has_han: false, ...flags }
}

function pendingSingle(): { piece: (variantIndex: number, text: string) => void; settle: (result: RunResult) => void } {
  let onPiece: OnPiece = () => {
    throw new Error('runSegmentMock chưa được gọi')
  }
  let resolve: (result: RunResult) => void = () => {
    throw new Error('runSegmentMock chưa được gọi')
  }
  runSegmentMock.mockImplementation((_id: number, _set: string | null, cb: OnPiece) => {
    onPiece = cb
    return new Promise<RunResult>((res) => {
      resolve = res
    })
  })
  return { piece: (variantIndex, text) => onPiece({ variant: variantIndex, text }), settle: (r) => resolve(r) }
}

function pendingBatch(): { emit: (event: AiTranslateBatchEventWire) => void; settle: (result: RunResult) => void } {
  let onEvent: (event: AiTranslateBatchEventWire) => void = () => {
    throw new Error('runBatchMock chưa được gọi')
  }
  let resolve: (result: RunResult) => void = () => {
    throw new Error('runBatchMock chưa được gọi')
  }
  runBatchMock.mockImplementation((_a: unknown, _b: unknown, cb: (event: AiTranslateBatchEventWire) => void) => {
    onEvent = cb
    return new Promise<RunResult>((res) => {
      resolve = res
    })
  })
  return { emit: (e) => onEvent(e), settle: (r) => resolve(r) }
}

function done(variants: AiTranslateVariantWire[], usage: unknown = null): RunResult {
  return { value: { state: 'done', usage, variants } as AiTranslateOutcomeWire, error: null }
}

async function freshPanel() {
  vi.resetModules()
  runSegmentMock.mockReset()
  runBatchMock.mockReset()
  cancelMock.mockReset()
  promoteMock.mockReset()

  const commands = await import('../../src/commands')
  const editorState = await import('../../src/panels/editorPanelState')
  const state = await import('../../src/aiTranslateState')
  const batchState = await import('../../src/aiTranslateBatchState')
  const AiTranslationPanel = (await import('../../src/panels/AiTranslationPanel.vue')).default

  editorState.resetEditorPanel()
  await editorState.ensureSegmentsLoaded()

  const { aiTranslateHandlers } = await import('../../src/aiTranslateHandlers')
  commands.installCommands({ ...aiTranslateHandlers } as CommandDeps)
  return { commands, editorState, state, batchState, AiTranslationPanel }
}

type Fresh = Awaited<ReturnType<typeof freshPanel>>

function mountPanel(AiTranslationPanel: Component) {
  return mount(AiTranslationPanel, { props: { params: { params: {} } }, attachTo: document.body })
}

async function runSingle(fresh: Fresh, caret: number) {
  fresh.editorState.setEditorCaret(caret)
  const fake = pendingSingle()
  const wrapper = mountPanel(fresh.AiTranslationPanel)
  await wrapper.vm.$nextTick()
  await wrapper.get('[data-ai-translate-run]').trigger('click')
  await flushPromises()
  return { fake, wrapper }
}

async function finish(wrapper: ReturnType<typeof mountPanel>, fake: ReturnType<typeof pendingSingle>, result: RunResult) {
  fake.settle(result)
  await flushPromises()
  await wrapper.vm.$nextTick()
}

function cardTexts(wrapper: ReturnType<typeof mountPanel>): string[] {
  return wrapper.findAll('[data-ai-variant] [data-ai-translate-text]').map((p) => p.text())
}

function cardNumbers(wrapper: ReturnType<typeof mountPanel>): string[] {
  return wrapper.findAll('[data-ai-variant]').map((card) => card.attributes('data-ai-variant') ?? '')
}

beforeEach(() => {
  document.body.innerHTML = ''
})

afterEach(() => {
  vi.restoreAllMocks()
})

describe('Đủ ba', () => {
  it('ba mảnh chảy riêng theo chỉ số; Done cho ba thẻ theo thứ tự và đúng một dòng usage', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)

    fake.piece(1, 'Con rồng ')
    fake.piece(1, 'bay lên.')
    fake.piece(2, T2)
    await wrapper.vm.$nextTick()
    expect(cardNumbers(wrapper)).toEqual(['1', '2'])
    expect(cardTexts(wrapper)).toEqual([T1, T2])
    expect(wrapper.get('[data-ai-translate-promote-variant="1"]').attributes('disabled')).toBeDefined()

    fake.piece(3, T3)
    await finish(
      wrapper,
      fake,
      done([variant(1, T1), variant(2, T2), variant(3, T3)], { prompt_tokens: 100, completion_tokens: 50, total_tokens: 150, cost_usd: null }),
    )

    expect(cardNumbers(wrapper)).toEqual(['1', '2', '3'])
    expect(cardTexts(wrapper)).toEqual([T1, T2, T3])
    expect(wrapper.findAll('[data-ai-translate-usage]')).toHaveLength(1)
    expect(wrapper.find('[data-ai-variants-received]').exists()).toBe(false)
    for (const n of ['1', '2', '3']) {
      expect(wrapper.get(`[data-ai-translate-promote-variant="${n}"]`).attributes('disabled')).toBeUndefined()
    }
    wrapper.unmount()
  })

  it('Done thay chữ đã chảy: bản đã chảy mà vắng trong danh sách bị xoá, chữ cuối là chữ của Rust', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)

    fake.piece(1, 'nháp 1')
    fake.piece(2, 'nháp 2')
    fake.piece(3, 'nháp 3')
    await finish(wrapper, fake, done([variant(1, T1), variant(3, T3)]))

    expect(cardNumbers(wrapper)).toEqual(['1', '3'])
    expect(cardTexts(wrapper)).toEqual([T1, T3])
    expect(fresh.state.aiTranslateVariants.value.map((v) => v.index)).toEqual([1, 3])
    wrapper.unmount()
  })
})

describe('Thiếu bản (thiếu, lặp chỉ số, chỉ số lạ, hai bản trùng đều tới webview như danh sách ngắn)', () => {
  it('hai bản: hiện hai thẻ và dòng "Nhận được 2 trên 3 bản", không phải lỗi', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    await finish(wrapper, fake, done([variant(1, T1), variant(2, T2)]))

    expect(cardNumbers(wrapper)).toEqual(['1', '2'])
    expect(wrapper.get('[data-ai-variants-received]').text()).toBe('Nhận được 2 trên 3 bản')
    expect(wrapper.find('.ai-translate-alert').exists()).toBe(false)
    expect(fresh.state.aiTranslateStateValue.value).toBe('done')
    wrapper.unmount()
  })

  it('một bản: "Nhận được 1 trên 3 bản"; bản còn lại cách quãng giữ số của mô hình', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    await finish(wrapper, fake, done([variant(3, T3)]))

    expect(cardNumbers(wrapper)).toEqual(['3'])
    expect(wrapper.get('[data-ai-variant="3"] .ai-variant-title').text()).toBe('Bản 3')
    expect(wrapper.get('[data-ai-variants-received]').text()).toBe('Nhận được 1 trên 3 bản')
    wrapper.unmount()
  })

  it('đủ ba bản thì không có dòng "Nhận được"; đang chảy thì cũng không có', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    fake.piece(1, T1)
    await wrapper.vm.$nextTick()
    expect(wrapper.find('[data-ai-variants-received]').exists()).toBe(false)
    await finish(wrapper, fake, done([variant(1, T1), variant(2, T2), variant(3, T3)]))
    expect(wrapper.find('[data-ai-variants-received]').exists()).toBe(false)
    wrapper.unmount()
  })
})

describe('Không có khối nào', () => {
  it('result_missing ⇒ không thẻ nào, không chữ nào dù đã có mảnh chảy, có `role="alert"`', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    fake.piece(1, 'chữ trơn')
    await wrapper.vm.$nextTick()
    await finish(wrapper, fake, { value: null, error: RESULT_MISSING_ERROR })

    expect(wrapper.findAll('[data-ai-variant]')).toHaveLength(0)
    expect(wrapper.find('[data-ai-translate-text]').exists()).toBe(false)
    expect(wrapper.get('.ai-translate-alert').attributes('role')).toBe('alert')
    expect(fresh.state.aiTranslateVariants.value).toEqual([])
    wrapper.unmount()
  })
})

describe('Cờ theo từng bản', () => {
  it('chỉ bản 2 còn chữ Hán: thẻ 2 mang cờ, thẻ 1 và 3 không, thẻ 2 vẫn đưa sang được', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    await finish(wrapper, fake, done([variant(1, T1), variant(2, '龙 bay', { has_han: true }), variant(3, T3)]))

    expect(wrapper.findAll('[data-ai-variant-han]')).toHaveLength(1)
    expect(wrapper.get('[data-ai-variant="2"] [data-ai-variant-han]').text()).toBe('Còn chữ Hán')
    expect(wrapper.get('[data-ai-translate-promote-variant="2"]').attributes('disabled')).toBeUndefined()
    wrapper.unmount()
  })

  it('luồng dừng giữa khối 3: chỉ thẻ 3 mang cờ cắt ngang, cả ba đưa sang được', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    await finish(wrapper, fake, done([variant(1, T1), variant(2, T2), variant(3, T3, { maybe_truncated: true })]))

    expect(wrapper.findAll('[data-ai-translate-maybe-truncated]')).toHaveLength(1)
    expect(wrapper.find('[data-ai-variant="3"] [data-ai-translate-maybe-truncated]').exists()).toBe(true)
    for (const n of ['1', '2', '3']) {
      expect(wrapper.get(`[data-ai-translate-promote-variant="${n}"]`).attributes('disabled')).toBeUndefined()
    }
    wrapper.unmount()
  })
})

describe('Huỷ và lỗi giữa chừng', () => {
  it('huỷ khi đã có bản 1 và đang chảy bản 2: giữ cả hai, không đổ cho nhà cung cấp, và đưa sang được', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    fake.piece(1, T1)
    fake.piece(2, 'Rồng vút ')
    await finish(wrapper, fake, {
      value: { state: 'cancelled', variants: [variant(1, T1), variant(2, 'Rồng vút ', { maybe_truncated: true })] },
      error: null,
    })

    expect(fresh.state.aiTranslateStateValue.value).toBe('cancelled')
    expect(cardTexts(wrapper)).toEqual([T1, 'Rồng vút'])
    expect(wrapper.find('[data-ai-translate-maybe-truncated]').exists()).toBe(false)
    await wrapper.get('[data-ai-translate-promote-variant="2"]').trigger('click')
    expect(promoteMock).toHaveBeenCalledWith(11, 'Rồng vút ', false, undefined, [T1, 'Rồng vút '])
    wrapper.unmount()
  })

  it('huỷ trước khi có khối nào: không thẻ nào', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    await finish(wrapper, fake, { value: { state: 'cancelled', variants: [] }, error: null })
    expect(wrapper.findAll('[data-ai-variant]')).toHaveLength(0)
    wrapper.unmount()
  })

  it('lỗi mạng sau bản 1: chữ ở lại trên màn, không đưa sang được dù bằng nút hay bằng lệnh, có `role="alert"`', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    fake.piece(1, 'Con rồng ')
    await finish(wrapper, fake, { value: null, error: STREAM_ENDED_ERROR })

    expect(cardTexts(wrapper)).toEqual(['Con rồng'])
    expect(wrapper.get('.ai-translate-alert').attributes('role')).toBe('alert')
    expect(wrapper.get('[data-ai-translate-promote-variant="1"]').attributes('disabled')).toBeDefined()

    vi.spyOn(console, 'warn').mockImplementation(() => undefined)
    fresh.commands.dispatch('ai.translate.promote_variant_1')
    fresh.commands.dispatch('ai.translate.promote')
    await flushPromises()
    expect(promoteMock).not.toHaveBeenCalled()
    wrapper.unmount()
  })
})

describe('Đổi câu', () => {
  it('con trỏ sang câu khác ⇒ thẻ ẩn và lệnh của thẻ không đưa sang nhầm câu; quay lại ⇒ hiện lại', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    await finish(wrapper, fake, done([variant(1, T1), variant(2, T2), variant(3, T3)]))

    fresh.editorState.setEditorCaret(12)
    await wrapper.vm.$nextTick()
    expect(wrapper.findAll('[data-ai-variant]')).toHaveLength(0)

    vi.spyOn(console, 'warn').mockImplementation(() => undefined)
    for (const id of ['ai.translate.promote_variant_1', 'ai.translate.promote_variant_2', 'ai.translate.promote']) {
      fresh.commands.dispatch(id)
    }
    await flushPromises()
    expect(promoteMock).not.toHaveBeenCalled()

    fresh.editorState.setEditorCaret(11)
    await wrapper.vm.$nextTick()
    expect(cardNumbers(wrapper)).toEqual(['1', '2', '3'])
    wrapper.unmount()
  })
})

describe('Đổi bản', () => {
  it('mỗi nút thẻ đưa đúng bản của nó, kèm chữ MỌI thẻ theo thứ tự thẻ; ba thẻ còn nguyên trên màn', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    await finish(wrapper, fake, done([variant(1, T1), variant(2, T2), variant(3, T3)]))

    await wrapper.get('[data-ai-translate-promote-variant="2"]').trigger('click')
    expect(promoteMock).toHaveBeenCalledTimes(1)
    expect(promoteMock).toHaveBeenLastCalledWith(11, T2, false, undefined, [T1, T2, T3])
    await flushPromises()
    expect(cardNumbers(wrapper)).toEqual(['1', '2', '3'])

    await wrapper.get('[data-ai-translate-promote-variant="1"]').trigger('click')
    expect(promoteMock).toHaveBeenLastCalledWith(11, T1, false, undefined, [T1, T2, T3])
    await wrapper.get('[data-ai-translate-promote-variant="3"]').trigger('click')
    expect(promoteMock).toHaveBeenLastCalledWith(11, T3, false, undefined, [T1, T2, T3])
    expect(promoteMock).toHaveBeenCalledTimes(3)
    wrapper.unmount()
  })

  it('danh sách bản gửi đi chỉ gồm các thẻ đang hiện (bản 2 đã bị bỏ thì vắng)', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    await finish(wrapper, fake, done([variant(1, T1), variant(3, T3)]))

    await wrapper.get('[data-ai-translate-promote-variant="3"]').trigger('click')
    expect(promoteMock).toHaveBeenLastCalledWith(11, T3, false, undefined, [T1, T3])
    wrapper.unmount()
  })

  it('lệnh của một bản không có trong danh sách thì không làm gì', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    await finish(wrapper, fake, done([variant(1, T1), variant(3, T3)]))

    const warn = vi.spyOn(console, 'warn').mockImplementation(() => undefined)
    fresh.commands.dispatch('ai.translate.promote_variant_2')
    await flushPromises()
    expect(promoteMock).not.toHaveBeenCalled()
    expect(warn).toHaveBeenCalled()
    wrapper.unmount()
  })

  it('đang chảy: không đưa sang được dù bỏ qua nút', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    fake.piece(1, T1)
    await wrapper.vm.$nextTick()

    vi.spyOn(console, 'warn').mockImplementation(() => undefined)
    fresh.commands.dispatch('ai.translate.promote_variant_1')
    await flushPromises()
    expect(promoteMock).not.toHaveBeenCalled()
    wrapper.unmount()
  })
})

describe('Phím cũ Mod+Shift+Enter và nút data-ai-translate-promote', () => {
  it('đưa bản đầu tiên còn lại (bản 1 bị bỏ thì là bản 2), kèm danh sách thẻ', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    await finish(wrapper, fake, done([variant(2, T2), variant(3, T3)]))

    fresh.commands.dispatch('ai.translate.promote')
    await flushPromises()
    expect(promoteMock).toHaveBeenCalledTimes(1)
    expect(promoteMock).toHaveBeenLastCalledWith(11, T2, false, undefined, [T2, T3])

    await wrapper.get('[data-ai-translate-promote]').trigger('click')
    expect(promoteMock).toHaveBeenLastCalledWith(11, T2, false, undefined, [T2, T3])
    wrapper.unmount()
  })

  it('kết quả lô mới hơn vẫn thắng: đưa chữ của lô, không gửi danh sách bản', async () => {
    const fresh = await freshPanel()
    const { fake, wrapper } = await runSingle(fresh, 11)
    await finish(wrapper, fake, done([variant(1, T1), variant(2, T2), variant(3, T3)]))

    const batch = pendingBatch()
    void fresh.batchState.runAiTranslateBatch(null, [11])
    await flushPromises()
    batch.emit({ kind: 'planned', calls: [{ call_index: 1, segment_ids: [11] }] })
    batch.emit({ kind: 'received', call_index: 1, segment_id: 11, text: 'Chữ của lô', has_han: false, source_hash: 'h11' })
    batch.settle({ value: { state: 'done', usage: null, variants: [] }, error: null })
    await flushPromises()

    fresh.commands.dispatch('ai.translate.promote')
    await flushPromises()
    expect(promoteMock).toHaveBeenCalledTimes(1)
    expect(promoteMock).toHaveBeenLastCalledWith(11, 'Chữ của lô', false, 'h11')
    wrapper.unmount()
  })

  it('lượt một câu mới hơn kết quả lô thì thắng và mang danh sách bản', async () => {
    const fresh = await freshPanel()
    const batch = pendingBatch()
    void fresh.batchState.runAiTranslateBatch(null, [11])
    await flushPromises()
    batch.emit({ kind: 'planned', calls: [{ call_index: 1, segment_ids: [11] }] })
    batch.emit({ kind: 'received', call_index: 1, segment_id: 11, text: 'Chữ của lô', has_han: false, source_hash: 'h11' })
    batch.settle({ value: { state: 'done', usage: null, variants: [] }, error: null })
    await flushPromises()

    const { fake, wrapper } = await runSingle(fresh, 11)
    await finish(wrapper, fake, done([variant(1, T1), variant(2, T2)]))

    fresh.commands.dispatch('ai.translate.promote')
    await flushPromises()
    expect(promoteMock).toHaveBeenLastCalledWith(11, T1, false, undefined, [T1, T2])
    wrapper.unmount()
  })
})

describe('Panel dùng literal và `ai.translate.promote` không khai điểm chuột riêng', () => {
  it('ba literal dispatch của ba thẻ có mặt, nút thanh tác vụ vẫn dispatch ai.translate.promote', async () => {
    const { readFileSync } = await import('node:fs')
    const { resolve } = await import('node:path')
    const source = readFileSync(resolve(__dirname, '../../src/panels/AiTranslationPanel.vue'), 'utf8')
    for (const n of [1, 2, 3]) {
      const literal = `@click="dispatch('ai.translate.promote_variant_${n}')"`
      expect(source.split(literal)).toHaveLength(2)
    }
    expect(source).toContain(`@click="dispatch('ai.translate.promote')"`)

    const index = readFileSync(resolve(__dirname, '../../src/commands/registrations/ai.ts'), 'utf8')
    const start = index.indexOf(`id: 'ai.translate.promote',`)
    expect(start).toBeGreaterThan(-1)
    const registration = index.slice(start, index.indexOf('  })', start))
    expect(registration).not.toContain('pointer')
  })
})
