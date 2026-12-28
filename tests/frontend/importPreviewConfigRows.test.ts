import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import { nextTick } from 'vue'
import type { CommandDeps } from '../../src/commands'
import type {
  BlockWire,
  ChapterOriginWire,
  CleanupRuleReportWire,
  ImportEncodingPreview,
  UrlImportBatchWire,
} from '../../src/config/project'

const previewTextMock = vi.fn()
const previewFileMock = vi.fn()
const startUrlImportMock = vi.fn()

vi.mock('../../src/config/project', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../src/config/project')>()
  return {
    ...actual,
    previewImportEncodingFromText: (...a: unknown[]) => previewTextMock(...a),
    previewImportEncodingFromFile: (...a: unknown[]) => previewFileMock(...a),
    startUrlImport: (...a: unknown[]) => startUrlImportMock(...a),
  }
})


const IPC_ERROR = { code: 'err.cleanup.invalid_pattern', params: {} }

function origin(over: Partial<ChapterOriginWire> = {}): ChapterOriginWire {
  return {
    author: null,
    site_name: null,
    url: null,
    published_at: null,
    author_confirmed: false,
    site_name_confirmed: false,
    url_confirmed: false,
    published_at_confirmed: false,
    ...over,
  }
}

function rule(over: Partial<CleanupRuleReportWire> = {}): CleanupRuleReportWire {
  return { tier: 'global', id: 1, pattern: 'ads', kind: 'literal', enabled: true, count_in_chapter: 0, count_in_import: 0, ...over }
}

interface Shape {
  chapters?: number
  alreadyChaptered?: boolean
  confidence?: ImportEncodingPreview['confidence']
  rules?: CleanupRuleReportWire[]
  origin?: ChapterOriginWire
  blocks?: BlockWire[]
  pasted?: boolean
}

function previewOf(shape: Shape = {}): ImportEncodingPreview {
  const count = shape.chapters ?? 1
  const cleanup = { text: 'noi dung', spans: [], rules: shape.rules ?? [], window_truncated: false, final_text: 'noi dung' }
  const normalized = { text: 'noi dung', joined_lines: 0, blank_lines_removed: 0, window_truncated: false }
  const chapters = {
    chapter_count: count,
    chapters: Array.from({ length: count }, (_, i) => ({
      ord: i + 1,
      title: `Chuong ${i + 1}`,
      length: 100,
      cleanup_match_count: 0,
      joined_line_count_in_chapter: null,
      needs_review: false,
      review_causes: [],
      chapter_origin: shape.origin ?? origin(),
      source_file: null,
    })),
    broken_item_count: 0,
    needs_review_count: 0,
    clean_count: count,
    any_signal_participated: true,
    already_chaptered: shape.alreadyChaptered ?? false,
  }
  const pasted = shape.pasted === true
  return {
    source_lang: 'en',
    source_lang_auto: false,
    confidence: pasted ? 'self_declared' : (shape.confidence ?? 'high'),
    selected_encoding: 'UTF-8',
    candidates: pasted
      ? []
      : [
          {
            label: 'UTF-8',
            encoding: 'UTF-8',
            preview: 'noi',
            normalized,
            cleanup,
            chapters,
            blocks: shape.blocks === undefined ? null : { blocks: shape.blocks },
          },
        ],
    self_declared_normalized: pasted ? normalized : null,
    self_declared_cleanup: pasted ? cleanup : null,
    self_declared_chapters: pasted ? chapters : null,
  }
}

const BLOCKS: BlockWire[] = [{ body: { kind: 'paragraph', text: 'khoi' }, kept: true, confirmed: false, cleanup_spans: [] }]

function urlBatch(shape: Shape = {}): UrlImportBatchWire {
  return {
    items: [{ url: 'https://a.example/1', ok: true, error: null }],
    encoding_preview: previewOf({ alreadyChaptered: true, blocks: BLOCKS, ...shape }),
    domain_log_domain_count: 1,
    duplicate_urls_dropped: 0,
  }
}

async function fresh() {
  vi.resetModules()
  for (const m of [previewTextMock, previewFileMock, startUrlImportMock]) m.mockReset()
  const commands = await import('../../src/commands')
  const state = await import('../../src/importPreviewState')
  commands.installCommands({
    openImportPreviewCandidatePicker: state.openImportPreviewCandidatePicker,
    jumpImportPreviewToCleanupRules: state.jumpImportPreviewToCleanupRules,
  } as unknown as CommandDeps)
  const Overlay = (await import('../../src/ImportPreviewOverlay.vue')).default
  return { state, Overlay, commands }
}

type Wrapper = ReturnType<typeof mount>

const row = (wrapper: Wrapper, titleId: string) => wrapper.get(`details[aria-labelledby="${titleId}"]`)
const isOpen = (wrapper: Wrapper, titleId: string): boolean => (row(wrapper, titleId).element as HTMLDetailsElement).open
const value = (wrapper: Wrapper, titleId: string): string => row(wrapper, titleId).get('.ip-row-value').text()

// jsdom does not toggle on a summary click, so the case drives what the browser fires after it.
async function toggle(wrapper: Wrapper, titleId: string, open: boolean): Promise<void> {
  const el = row(wrapper, titleId)
  ;(el.element as HTMLDetailsElement).open = open
  await el.trigger('toggle')
  await nextTick()
}

async function openPasted(shape: Shape = {}) {
  const ctx = await fresh()
  previewTextMock.mockResolvedValue({ preview: previewOf({ pasted: true, ...shape }), error: null })
  await ctx.state.openImportPreviewFromText('Ten', 'en', '', 'x', null)
  const wrapper = mount(ctx.Overlay, { attachTo: document.body })
  await nextTick()
  return { ...ctx, wrapper }
}

async function openUrls(shape: Shape = {}) {
  const ctx = await fresh()
  startUrlImportMock.mockResolvedValue({ batch: urlBatch(shape), error: null })
  await ctx.state.openImportPreviewFromUrls('Ten', 'en', '', ['https://a.example/1'], null)
  const wrapper = mount(ctx.Overlay, { attachTo: document.body })
  await nextTick()
  return { ...ctx, wrapper }
}

beforeEach(() => {
  document.body.innerHTML = ''
  Element.prototype.scrollIntoView = () => {}
})
afterEach(() => {
  document.body.innerHTML = ''
})

describe('dòng cấu hình theo nguồn', () => {
  it('văn bản dán: nhóm "Xử lý văn bản", không có dòng nguồn, không có dòng Bảng mã', async () => {
    const { wrapper } = await openPasted()
    expect(wrapper.findAll('.ip-group-title').map((h) => h.text())).toEqual(['Tác phẩm', 'Xử lý văn bản'])
    expect(wrapper.findAll('.ip-row-label').map((h) => h.text())).toEqual(['Luật làm sạch', 'Tách Chương'])
    expect(isOpen(wrapper, 'ip-tier-3-title')).toBe(false)
    expect(isOpen(wrapper, 'ip-split-title')).toBe(false)
    wrapper.unmount()
  })

  it('một tệp: dòng Tệp ghi tên tệp, bảng mã đứng trước luật làm sạch', async () => {
    const { state, Overlay } = await fresh()
    previewFileMock.mockResolvedValue({
      batch: { items: [{ path: '/tmp/a/truyen.txt', byte_len: 10, ok: true, error: null }], encoding_preview: previewOf() },
      error: null,
    })
    await state.openImportPreviewFromFile('Ten', 'en', '', ['/tmp/a/truyen.txt'], null)
    const wrapper = mount(Overlay, { attachTo: document.body })
    await nextTick()
    expect(wrapper.findAll('.ip-group-title').map((h) => h.text())).toEqual(['Tác phẩm', 'Nguồn và xử lý'])
    expect(wrapper.findAll('.ip-row-label').map((h) => h.text())).toEqual(['Tệp', 'Bảng mã', 'Luật làm sạch', 'Tách Chương'])
    expect(value(wrapper, 'ip-file-list-title')).toBe('truyen.txt')
    wrapper.unmount()
  })

  it('dòng luật ghi số luật đang bật, không ghi tổng số luật', async () => {
    const { wrapper } = await openPasted({ rules: [rule(), rule({ id: 2, enabled: false }), rule({ id: 3 })] })
    expect(value(wrapper, 'ip-tier-3-title')).toBe('2 luật đang bật')
    wrapper.unmount()

    const off = await openPasted({ rules: [rule({ enabled: false })] })
    expect(value(off.wrapper, 'ip-tier-3-title')).toBe('1 luật, đều tắt')
    off.wrapper.unmount()
  })

  it('dòng Xuất xứ ghi trường còn thiếu; đủ bốn trường thì ghi tên báo', async () => {
    const some = await openUrls({ origin: origin({ site_name: 'Bao A', url: 'https://a', published_at: '2026-01-01' }) })
    expect(value(some.wrapper, 'ip-origin-title')).toBe('Thiếu tác giả')
    some.wrapper.unmount()

    const full = await openUrls({ origin: origin({ author: 'An', site_name: 'Bao A', url: 'https://a', published_at: '2026-01-01' }) })
    expect(value(full.wrapper, 'ip-origin-title')).toBe('Bao A')
    full.wrapper.unmount()
  })
})

describe('gập và mở', () => {
  it('gập dòng Tách Chương không làm mất mẫu đang gõ dở', async () => {
    const { wrapper } = await openPasted()
    await toggle(wrapper, 'ip-split-title', true)
    await wrapper.get('.ip-chapters-pattern-input').setValue('Chuong do dang')
    await toggle(wrapper, 'ip-split-title', false)
    expect(isOpen(wrapper, 'ip-split-title')).toBe(false)
    await toggle(wrapper, 'ip-split-title', true)
    expect((wrapper.get('.ip-chapters-pattern-input').element as HTMLInputElement).value).toBe('Chuong do dang')
    wrapper.unmount()
  })

  it('các dòng mở độc lập, và mở lượt nhập mới thì mọi dòng gập lại', async () => {
    const { wrapper, state } = await openPasted()
    await toggle(wrapper, 'ip-tier-3-title', true)
    await toggle(wrapper, 'ip-split-title', true)
    expect(isOpen(wrapper, 'ip-tier-3-title')).toBe(true)
    state.resetImportPreview()
    await nextTick()
    await state.openImportPreviewFromText('Ten', 'en', '', 'y', null)
    await nextTick()
    expect(isOpen(wrapper, 'ip-tier-3-title')).toBe(false)
    expect(isOpen(wrapper, 'ip-split-title')).toBe(false)
    wrapper.unmount()
  })

  it('bảng mã tin cậy thấp: dòng mở sẵn, không gập được, không cướp tiêu điểm lúc mở màn', async () => {
    const { state, Overlay } = await fresh()
    previewTextMock.mockResolvedValue({ preview: previewOf({ confidence: 'low' }), error: null })
    const wrapper = mount(Overlay, { attachTo: document.body })
    await state.openImportPreviewFromText('Ten', 'en', '', 'x', null)
    await nextTick()
    await nextTick()
    expect(isOpen(wrapper, 'ip-tier-1-title')).toBe(true)
    expect(row(wrapper, 'ip-tier-1-title').element.contains(document.activeElement)).toBe(false)
    await toggle(wrapper, 'ip-tier-1-title', false)
    expect(isOpen(wrapper, 'ip-tier-1-title')).toBe(true)
    expect(wrapper.find('.ip-strip').exists()).toBe(true)
    wrapper.unmount()
  })

  it('mẫu tách hỏng: dòng tự mở, giá trị mang màu lỗi, không gập được', async () => {
    const { wrapper, state } = await openPasted()
    expect(isOpen(wrapper, 'ip-split-title')).toBe(false)
    previewTextMock.mockResolvedValue({ preview: null, error: IPC_ERROR })
    await state.setImportPreviewChapterPattern('[', 'regex')
    await nextTick()
    expect(isOpen(wrapper, 'ip-split-title')).toBe(true)
    expect(value(wrapper, 'ip-split-title')).toBe('[')
    expect(row(wrapper, 'ip-split-title').get('.ip-row-value').classes()).toContain('ip-row-value--invalid')
    await toggle(wrapper, 'ip-split-title', false)
    expect(isOpen(wrapper, 'ip-split-title')).toBe(true)
    wrapper.unmount()
  })
})

describe('phím E và R', () => {
  it('R mở dòng Luật làm sạch rồi đặt tiêu điểm vào dòng đó', async () => {
    const { wrapper } = await openUrls()
    expect(isOpen(wrapper, 'ip-tier-3-title')).toBe(false)
    await wrapper.get('.ip-screen').trigger('keydown', { key: 'r' })
    await nextTick()
    await nextTick()
    expect(isOpen(wrapper, 'ip-tier-3-title')).toBe(true)
    expect(document.activeElement).toBe(row(wrapper, 'ip-tier-3-title').get('summary').element)
    wrapper.unmount()
  })

  it('E mở dòng Bảng mã rồi đặt tiêu điểm; bấm E lần nữa vẫn đưa tiêu điểm về', async () => {
    const { wrapper, commands } = await openUrls()
    for (let i = 0; i < 2; i += 1) {
      wrapper.get('.ip-panel').element.dispatchEvent(new Event('focus'))
      ;(wrapper.get('.ip-panel').element as HTMLElement).focus()
      commands.dispatch('import.preview.open_picker')
      await nextTick()
      await nextTick()
      expect(isOpen(wrapper, 'ip-tier-1-title')).toBe(true)
      expect(document.activeElement).toBe(row(wrapper, 'ip-tier-1-title').get('summary').element)
    }
    wrapper.unmount()
  })
})

describe('phím và tiêu điểm quanh các dòng', () => {
  it('đang đứng ở đầu dòng: Space không loại khối, J vẫn dời khối', async () => {
    const { wrapper, commands } = await openUrls()
    const seen = vi.spyOn(commands.commandRegistry, 'dispatch')
    const head = row(wrapper, 'ip-tier-3-title').get('summary')
    await head.trigger('keydown', { key: ' ' })
    expect(seen).not.toHaveBeenCalled()
    await head.trigger('keydown', { key: 'j' })
    expect(seen.mock.calls.map((c) => c[0])).toEqual(['import.preview.block_next'])
    wrapper.unmount()
  })

  it.each(['dán', 'link'])('đường %s: mở màn thì tiêu điểm vào cột văn bản để phím cuộn chạy được', async (from) => {
    const ctx = await fresh()
    const wrapper = mount(ctx.Overlay, { attachTo: document.body })
    if (from === 'dán') {
      previewTextMock.mockResolvedValue({ preview: previewOf({ pasted: true }), error: null })
      await ctx.state.openImportPreviewFromText('Ten', 'en', '', 'x', null)
    } else {
      startUrlImportMock.mockResolvedValue({ batch: urlBatch(), error: null })
      await ctx.state.openImportPreviewFromUrls('Ten', 'en', '', ['https://a.example/1'], null)
    }
    await nextTick()
    await nextTick()
    expect(document.activeElement).toBe(wrapper.get('.ip-main-scroll').element)
    wrapper.unmount()
  })
})

describe('luật chưa đọc được', () => {
  it('bảng mã không ra chữ: dòng luật không nói "Chưa có luật" và không mời thêm', async () => {
    const ctx = await fresh()
    const undecodable = previewOf()
    Object.assign(undecodable.candidates[0]!, { preview: null, normalized: null, cleanup: null, chapters: null })
    previewTextMock.mockResolvedValue({ preview: undecodable, error: null })
    await ctx.state.openImportPreviewFromText('Ten', 'en', '', 'x', null)
    const wrapper = mount(ctx.Overlay, { attachTo: document.body })
    await nextTick()
    expect(value(wrapper, 'ip-tier-3-title')).toBe('Chưa đọc được')
    expect(row(wrapper, 'ip-tier-3-title').get('.ip-row-action').text()).toBe('Xem')
    wrapper.unmount()
  })
})

describe('nạp lại nguồn sau khi đã bấm R', () => {
  it('tín hiệu về 0 không mở lại dòng và không kéo tiêu điểm đi', async () => {
    const { wrapper, state } = await openUrls()
    state.jumpImportPreviewToCleanupRules()
    await nextTick()
    await nextTick()
    await toggle(wrapper, 'ip-tier-3-title', false)
    const panel = wrapper.get('.ip-panel').element as HTMLElement
    panel.focus()
    startUrlImportMock.mockResolvedValue({ batch: urlBatch(), error: null })
    await state.openImportPreviewFromUrls('Ten', 'en', '', ['https://a.example/1'], null)
    await nextTick()
    await nextTick()
    expect(isOpen(wrapper, 'ip-tier-3-title')).toBe(false)
    expect(document.activeElement?.closest('details') ?? null).toBeNull()
    wrapper.unmount()
  })
})

describe('thứ tự ở cột văn bản', () => {
  it('văn bản dán nhiều Chương: danh sách Chương đứng trên văn bản', async () => {
    const { wrapper } = await openPasted({ chapters: 3 })
    const list = wrapper.get('.ip-chapters-list').element
    const text = wrapper.get('.ip-cleanup-text').element
    expect(list.compareDocumentPosition(text) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    wrapper.unmount()
  })

  it('đường link nhiều Chương: danh sách Chương đứng dưới các khối', async () => {
    const { wrapper } = await openUrls({ chapters: 3 })
    const list = wrapper.get('.ip-chapters-list').element
    const blocks = wrapper.get('.ip-blocks').element
    expect(blocks.compareDocumentPosition(list) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    wrapper.unmount()
  })
})

describe('chưa có gì để xem trước', () => {
  it('tệp hỏng: danh sách mở sẵn và chiếm cả bề ngang, chân màn ghi số tệp hỏng', async () => {
    const { state, Overlay } = await fresh()
    previewFileMock.mockResolvedValue({
      batch: {
        items: [
          { path: '/tmp/a.txt', byte_len: 10, ok: true, error: null },
          { path: '/tmp/b.txt', byte_len: null, ok: false, error: IPC_ERROR },
        ],
        encoding_preview: null,
      },
      error: null,
    })
    await state.openImportPreviewFromFile('Ten', 'en', '', ['/tmp/a.txt', '/tmp/b.txt'], null)
    const wrapper = mount(Overlay, { attachTo: document.body })
    await nextTick()
    expect(isOpen(wrapper, 'ip-file-list-title')).toBe(true)
    expect(value(wrapper, 'ip-file-list-title')).toBe('1 trong 2 tệp hỏng')
    expect(wrapper.get('.ip-two').classes()).toContain('ip-two--sources')
    expect(wrapper.find('.ip-main').exists()).toBe(false)
    expect(wrapper.get('.ip-url-locked-reason').text()).toBe('1 tệp hỏng. Bỏ ra khỏi danh sách thì mới nhập được.')
    wrapper.unmount()
  })
})
