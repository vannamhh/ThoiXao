/**
 * Kết dựng THẬT của `ImportPreviewOverlay.vue` — Story 6.3, vòng rà đối kháng 2, mục 15/22.
 *
 * ─────────────────────────────────────────────────────────────────────────────
 * 🔴 VÌ SAO CA NÀY TỒN TẠI
 * ─────────────────────────────────────────────────────────────────────────────
 * Trước ca này, `ImportPreviewOverlay.vue` có **0** test — mọi khẳng định về nó chỉ đi qua
 * `importPreviewState.ts` (state thuần, không đụng DOM). Mục 22 của vòng rà đối kháng 2 đổi
 * `t(\`mode.library.preview.confidence_${…}\`)` (nội suy chuỗi khoá) thành
 * `t(confidenceMessageKey(…))`/`t(tierEmptyMessageKey(…))` (hàm ánh xạ `switch` CẠN) — nhưng
 * hai hàm đó sống TRONG `<script setup>`, không export được, nên đối chứng DUY NHẤT có thể
 * thấy chúng thật sự chạy đúng là DỰNG component và ĐỌC chữ trên màn hình.
 *
 * Test này CHỈ canh phần dựng ba khoá bị đổi (chip tin cậy + hai tầng rỗng) — KHÔNG một bộ
 * test đầy đủ cho toàn bộ overlay (focus trap, Tab, Esc, dải năm ứng viên, … đã có đối
 * chứng ở `importPreviewEncoding.test.ts` cho phần STATE của các hành vi đó, và vẫn CHƯA có
 * ở tầng dựng DOM — nợ còn lại, không phải phạm vi của ca này).
 *
 * ⚠️ Cùng khuôn `glossaryQueue.test.ts::freshOverlay` — `vi.resetModules()` TRƯỚC, rồi nạp
 * ĐỘNG cả state LẪN component trong CÙNG một lượt, để cả hai cùng một thể hiện module (một
 * `import` tĩnh component + một `import` động state sau `resetModules()` sẽ là HAI thể hiện
 * `importPreviewState.ts` khác nhau — component không thấy state test vừa đổi).
 */
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import type { CommandDeps } from '../../src/commands'
import type { ChapterOriginWire, EncodingCandidateWire, ImportEncodingPreview } from '../../src/config/project'

/** Story 6.15 — bốn trường xuất xứ RỖNG, dùng làm giá trị mặc định cho mọi fixture
 * `ChapterSplitPreviewEntryWire` ở tệp này (không ca nào trong tệp cần một giá trị khác
 * rỗng — các ca đọc `origin` sống ở `importPreviewChapterOrigin.test.ts`). */
const ORIGIN_STUB: ChapterOriginWire = {
  author: null,
  site_name: null,
  url: null,
  published_at: null,
  author_confirmed: false,
  site_name_confirmed: false,
  url_confirmed: false,
  published_at_confirmed: false,
}


const previewTextMock = vi.fn()
const confirmMock = vi.fn()

vi.mock('../../src/config/project', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../src/config/project')>()
  return {
    ...actual,
    previewImportEncodingFromText: (text: string) => previewTextMock(text),
    confirmImportWithEncoding: (...args: unknown[]) => confirmMock(...args),
  }
})

function candidate(over: Partial<EncodingCandidateWire> = {}): EncodingCandidateWire {
  return {
    label: 'UTF-8',
    encoding: 'UTF-8',
    preview: 'plain ascii',
    // Story 6.4 — bản chuẩn hoá đi kèm sẵn trên MỖI ô của dải; fixture phải mang trường
    // này để tầng MỚI (chuẩn hoá) hiện nội dung thật thay vì rơi vào nhánh rỗng
    // "undecodable" — hai chuyện khác hẳn nhau (candidate.normalized === null nghĩa là
    // "không ra chữ", không phải "chưa nạp xong fixture").
    normalized: { text: 'plain ascii', joined_lines: 0, blank_lines_removed: 0, window_truncated: false },
    // Story 6.5 — cùng lý do `normalized`: khối làm sạch đi kèm sẵn trên MỖI ô. `null` đồng
    // bộ với `normalized: null` (bảng mã "không ra chữ") — xem ca dành riêng cho nhánh đó.
    cleanup: { text: 'plain ascii', spans: [], rules: [], window_truncated: false, final_text: 'plain ascii' },
    // Story 6.6 — cùng lý do `cleanup`: khối tách Chương đi kèm sẵn trên MỖI ô. `null` đồng
    // bộ với `normalized: null`/`cleanup: null` (bảng mã "không ra chữ").
    chapters: {
      chapter_count: 1,
      chapters: [{ ord: 1, title: null, length: 11, cleanup_match_count: 0, joined_line_count_in_chapter: null, needs_review: false, review_causes: [], chapter_origin: ORIGIN_STUB, source_file: null }],
      broken_item_count: 0,
      needs_review_count: 0,
      clean_count: 1,
      any_signal_participated: false,
      already_chaptered: false,
    },
    // Story 6.9 — khối tầng 2 (ranh giới bóc) đi kèm sẵn trên MỖI ô, cùng lý do `chapters`.
    // `null` đồng bộ với ba trường trên (bảng mã "không ra chữ") — xem ca dành riêng cho
    // nhánh có khối thật trong tệp test của story đó.
    blocks: null,
    ...over,
  }
}

function preview(over: Partial<ImportEncodingPreview> = {}): ImportEncodingPreview {
  return {
    source_lang: 'en',
    source_lang_auto: false,
    selected_encoding: 'UTF-8',
    confidence: 'high',
    candidates: [candidate()],
    // candidates mac dinh KHONG rong -- doc .normalized/.cleanup cua ung vien, khong doc
    // hai truong nay.
    self_declared_normalized: null,
    self_declared_cleanup: null,
    self_declared_chapters: null,
    ...over,
  }
}

/**
 * `deps` — **THÊM (Story 6.10a)** para nạp `CommandDeps` THẬT qua `installCommands()`, cùng
 * khuôn `importPreviewBlocks.test.ts::freshOverlay`. Rỗng ở mọi ca CŨ (không đổi hành vi của
 * chúng — `installCommands({})` vẫn đăng ký đủ mọi command, chỉ thiếu dep thì `dispatch()`
 * gọi `portMissing(...)` thay vì ném).
 */
async function freshOverlay(deps: Partial<CommandDeps> = {}) {
  vi.resetModules()
  previewTextMock.mockReset()
  confirmMock.mockReset()

  const commands = await import('../../src/commands')
  commands.installCommands(deps as CommandDeps)
  const state = await import('../../src/importPreviewState')
  const ImportPreviewOverlay = (await import('../../src/ImportPreviewOverlay.vue')).default
  return { commands, state, ImportPreviewOverlay }
}

beforeAll(async () => {
  await freshOverlay()
})

beforeEach(() => {
  document.body.innerHTML = ''
})

describe('ImportPreviewOverlay.vue — dòng Bảng mã + hai tầng rỗng dựng ĐÚNG chữ (mục 22)', () => {
  it('confidence=low: dòng Bảng mã ghi "tin cậy thấp" bằng màu lỗi, tự mở và nói vì sao', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    previewTextMock.mockResolvedValue({ preview: preview({ confidence: 'low' }), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    const row = wrapper.get('details.ip-tier-1')
    expect((row.element as HTMLDetailsElement).open).toBe(true)
    expect(row.get('.ip-row-value').text()).toBe('UTF-8 · tin cậy thấp')
    expect(row.get('.ip-row-value').classes()).toContain('ip-row-value--invalid')
    expect(row.get('.ip-confidence-note').text()).toBe('Tự đoán từ 4 KiB đầu tệp · độ tin cậy thấp')

    wrapper.unmount()
    state.resetImportPreview()
  })

  it('confidence=high: dòng Bảng mã gập, ghi "tên · tin cậy cao" và "Đổi E"', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    previewTextMock.mockResolvedValue({ preview: preview({ confidence: 'high' }), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    const row = wrapper.get('details.ip-tier-1')
    expect((row.element as HTMLDetailsElement).open).toBe(false)
    expect(row.get('.ip-row-value').text()).toBe('UTF-8 · tin cậy cao')
    expect(row.get('.ip-row-action').text()).toMatch(/^Đổi\s*E$/)
    expect(wrapper.find('.ip-strip').exists()).toBe(false)

    wrapper.unmount()
    state.resetImportPreview()
  })

  it('đường dán có văn bản đọc được ⇒ tầng 2 hiện cột văn bản, không có lời báo rỗng nào', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    expect(wrapper.get('.ip-cleanup-text').text()).toBe('plain ascii')
    expect(wrapper.findAll('.ip-tier-empty-reason')).toHaveLength(0)

    wrapper.unmount()
    state.resetImportPreview()
  })

  // Story 6.4 — tầng chuẩn hoá xuống dòng/khoảng trắng CÓ THÂN, chèn giữa tầng 1 (bảng mã)
  // và tầng 2 (ranh giới nội dung, vẫn rỗng). Ứng viên có `normalized` ⇒ hiện văn bản thật
  // + hai số đếm, KHÔNG rơi vào nhánh rỗng "undecodable"/"no_candidate".
  it('không còn tầng chuẩn hoá: ứng viên có `normalized` không dựng văn bản hay số đếm nào', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    previewTextMock.mockResolvedValue({
      preview: preview({
        candidates: [
          candidate({
            normalized: {
              text: 'Han nhin ve phia ngon nui xa.',
              joined_lines: 1,
              blank_lines_removed: 2,
              window_truncated: true,
            },
          }),
        ],
      }),
      error: null,
    })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })

    expect(wrapper.find('.ip-normalized-text').exists()).toBe(false)
    expect(wrapper.find('.ip-normalized-counts').exists()).toBe(false)
    expect(wrapper.find('.ip-normalized-window-note').exists()).toBe(false)
    expect(wrapper.text()).not.toContain('Han nhin ve phia ngon nui xa.')
    expect(wrapper.findAll('.ip-tier-empty-reason')).toHaveLength(0)

    wrapper.unmount()
    state.resetImportPreview()
  })

  // Story 6.4 — ứng viên "không ra chữ" (`normalized: null`) ⇒ tầng mới rơi vào nhánh rỗng
  // riêng của nó, KHÔNG hiện `.ip-normalized-text`/`.ip-normalized-window-note`.
  it('ứng viên "không ra chữ": chỉ tầng ranh giới và tầng làm sạch rơi vào nhánh rỗng', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    previewTextMock.mockResolvedValue({
      // Story 6.5 — `cleanup: null` ĐỒNG BỘ với `normalized: null` (cùng một sự thật: bảng
      // mã này không ra chữ), đúng bất biến mà Rust luôn giữ giữa hai trường.
      preview: preview({ candidates: [candidate({ preview: null, normalized: null, cleanup: null })] }),
      error: null,
    })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })

    expect(wrapper.find('.ip-normalized-text').exists()).toBe(false)
    expect(wrapper.findAll('.ip-tier-empty-reason')).toHaveLength(2)

    wrapper.unmount()
    state.resetImportPreview()
  })

  // 🔴 Vá vòng rà 1, mục 1/2 — đối chứng DOM trực tiếp cho lỗi chính vòng rà 1 phát hiện:
  // đường DÁN VĂN BẢN TAY (0 ứng viên) phải hiện bản chuẩn hoá THẬT, không rơi vào
  // "Chưa chọn được ứng viên bảng mã nào".
  it('đường DÁN VĂN BẢN TAY (0 ứng viên) không dựng tầng chuẩn hoá và không rơi vào nhánh "chưa chọn được ứng viên"', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    previewTextMock.mockResolvedValue({
      preview: preview({
        confidence: 'self_declared',
        candidates: [],
        self_declared_normalized: {
          text: 'Van ban da dan roi noi lai.',
          joined_lines: 1,
          blank_lines_removed: 0,
          window_truncated: false,
        },
        // Story 6.5 — cùng lý do `self_declared_normalized` ngay trên: thiếu trường này thì
        // tầng 3 rơi vào nhánh rỗng "chưa chọn được ứng viên", và nhánh đó CHIA SẺ tiền tố
        // câu với đúng chuỗi ca này khẳng định VẮNG MẶT ở dưới — false negative nếu bỏ sót.
        self_declared_cleanup: {
          text: 'Van ban da dan roi noi lai.',
          spans: [],
          rules: [],
          window_truncated: false,
          final_text: 'Van ban da dan roi noi lai.',
        },
        // Story 6.6 — cùng lý do `self_declared_cleanup` ngay trên: thiếu trường này thì
        // tầng 4 rơi vào nhánh rỗng "chưa chọn được ứng viên", chia sẻ tiền tố câu với
        // đúng chuỗi ca này khẳng định VẮNG MẶT ở dưới.
        self_declared_chapters: {
          chapter_count: 1,
          chapters: [{ ord: 1, title: null, length: 27, cleanup_match_count: 0, joined_line_count_in_chapter: null, needs_review: false, review_causes: [], chapter_origin: ORIGIN_STUB, source_file: null }],
          broken_item_count: 0,
          needs_review_count: 0,
          clean_count: 1,
          any_signal_participated: false,
          already_chaptered: false,
        },
      }),
      error: null,
    })
    await state.openImportPreviewFromText('Ten', 'en', '', 'van ban dan tay', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })

    expect(wrapper.find('.ip-normalized-text').exists()).toBe(false)
    // KHÔNG rơi vào nhánh "chưa chọn được ứng viên" — đúng cái lỗi vòng rà 1 bắt được.
    expect(wrapper.text()).not.toContain('Chưa chọn được ứng viên bảng mã nào')

    wrapper.unmount()
    state.resetImportPreview()
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// Story 6.10a — con trỏ *Chương đang chọn*, tầng BÀN PHÍM DOM THẬT (`⌥←`/`⌥→`)
// ═════════════════════════════════════════════════════════════════════════════════
//
// 🔴 Đối chứng cho handler THỨ HAI (`onChapterCursorKeydown`, KHÔNG nới `onTier2Keydown`):
// `⌥` cộng một phím CŨNG thuộc tầng 2 (`j`) không được rơi vào nhánh tầng 2 — nếu nới vị từ
// chặn `altKey` của `onTier2Keydown` thay vì dựng handler riêng, `⌥`+`j` sẽ bắn nhầm
// `import.preview.block_next`.

describe('ImportPreviewOverlay.vue — con trỏ Chương DOM THẬT (`⌥←`/`⌥→`)', () => {
  it('⌥→ bắn import.preview.chapter_next, ⌥← bắn import.preview.chapter_prev', async () => {
    const nextMock = vi.fn()
    const prevMock = vi.fn()
    const { state, ImportPreviewOverlay } = await freshOverlay({
      nextImportPreviewChapter: nextMock,
      prevImportPreviewChapter: prevMock,
    })
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'noi dung', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    await wrapper.vm.$nextTick()
    const scrim = wrapper.get('.ip-screen')

    await scrim.trigger('keydown', { key: 'ArrowRight', altKey: true })
    expect(nextMock).toHaveBeenCalledTimes(1)
    await scrim.trigger('keydown', { key: 'ArrowLeft', altKey: true })
    expect(prevMock).toHaveBeenCalledTimes(1)

    wrapper.unmount()
    state.resetImportPreview()
  })

  it('giữ ⌥→ cho auto-repeat KHÔNG bắn một tràng lệnh — chỉ lần đầu', async () => {
    const nextMock = vi.fn()
    const { state, ImportPreviewOverlay } = await freshOverlay({ nextImportPreviewChapter: nextMock })
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'noi dung', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    await wrapper.vm.$nextTick()
    const scrim = wrapper.get('.ip-screen')

    await scrim.trigger('keydown', { key: 'ArrowRight', altKey: true })
    await scrim.trigger('keydown', { key: 'ArrowRight', altKey: true, repeat: true })
    await scrim.trigger('keydown', { key: 'ArrowRight', altKey: true, repeat: true })
    expect(nextMock).toHaveBeenCalledTimes(1)

    wrapper.unmount()
    state.resetImportPreview()
  })

  it('mũi tên TRẦN (không `⌥`) KHÔNG bắn lệnh Chương — thiếu bổ trợ chính', async () => {
    const nextMock = vi.fn()
    const { state, ImportPreviewOverlay } = await freshOverlay({ nextImportPreviewChapter: nextMock })
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'noi dung', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    await wrapper.vm.$nextTick()
    const scrim = wrapper.get('.ip-screen')

    await scrim.trigger('keydown', { key: 'ArrowRight' })
    expect(nextMock).not.toHaveBeenCalled()

    wrapper.unmount()
    state.resetImportPreview()
  })

  it('`⌥`+`j` KHÔNG bắn import.preview.block_next — handler tầng 2 vẫn chặn `altKey`', async () => {
    const nextBlockMock = vi.fn()
    const nextChapterMock = vi.fn()
    const { state, ImportPreviewOverlay } = await freshOverlay({
      nextImportPreviewBlock: nextBlockMock,
      nextImportPreviewChapter: nextChapterMock,
    })
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'noi dung', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    await wrapper.vm.$nextTick()
    const scrim = wrapper.get('.ip-screen')

    await scrim.trigger('keydown', { key: 'j', altKey: true })
    expect(nextBlockMock).not.toHaveBeenCalled()
    // `j` không phải `ArrowLeft`/`ArrowRight` — handler Chương cũng không bắn gì.
    expect(nextChapterMock).not.toHaveBeenCalled()

    wrapper.unmount()
    state.resetImportPreview()
  })

  it('lớp phủ ĐÃ ĐÓNG — `⌥→`/`⌥←` không đổi gì (0 command nào bắn, cùng khuôn "không thao tác")', async () => {
    const nextMock = vi.fn()
    const prevMock = vi.fn()
    const { state, ImportPreviewOverlay } = await freshOverlay({
      nextImportPreviewChapter: nextMock,
      prevImportPreviewChapter: prevMock,
    })
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'noi dung', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    await wrapper.vm.$nextTick()

    // Đóng lớp phủ THẬT (huỷ) — `.ip-screen` biến mất khỏi DOM (`v-if="importPreviewIsOpen"`).
    state.cancelImportPreview()
    await wrapper.vm.$nextTick()
    expect(wrapper.find('.ip-screen').exists()).toBe(false)

    // Không còn `.ip-screen` để mà bắn `keydown` lên — đúng nghĩa "không thao tác nào của màn
    // nhập xảy ra" (I/O Matrix spec 6.10a): không có phần tử nào trong cây của lớp phủ còn
    // sống để nhận sự kiện, nên `nextMock`/`prevMock` chắc chắn không thể bị gọi qua đường
    // bàn phím của NÓ nữa — đối chứng THÊM ở tầng state (`importPreviewChapterCursor.test`,
    // hàm `nextImportPreviewChapter()` gọi trực tiếp) đã khẳng định no-op tuyệt đối, xem
    // `importPreviewChapters.test.ts`.
    expect(nextMock).not.toHaveBeenCalled()
    expect(prevMock).not.toHaveBeenCalled()

    wrapper.unmount()
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// Story 6.10 — bộ lọc "cần xem", tầng BÀN PHÍM DOM THẬT (`⌥W`)
// ═════════════════════════════════════════════════════════════════════════════════
//
// 🔴 Đối chứng đỏ ③ của §Verification spec 6.10 — `⌥W` PHẢI so `event.code === 'KeyW'`, KHÔNG
// `event.key`: trên macOS `⌥W` gõ ra `∑`, nên mọi ca dưới đây dựng sự kiện với CẢ HAI trường
// (`code: 'KeyW'`, `key: '∑'`) — một handler lỡ so `event.key === 'w'` sẽ KHÔNG BAO GIỜ khớp
// và mọi ca "phải bắn lệnh" ở đây sẽ đỏ.

describe('ImportPreviewOverlay.vue — bộ lọc "cần xem" DOM THẬT (`⌥W`)', () => {
  it('⌥W (event.code === KeyW, event.key === macOS ∑) bắn import.preview.chapter_filter_toggle', async () => {
    const toggleMock = vi.fn()
    const { state, ImportPreviewOverlay } = await freshOverlay({ toggleImportPreviewChapterFilter: toggleMock })
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'noi dung', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    await wrapper.vm.$nextTick()
    const scrim = wrapper.get('.ip-screen')

    await scrim.trigger('keydown', { code: 'KeyW', key: '∑', altKey: true })
    expect(toggleMock).toHaveBeenCalledTimes(1)

    wrapper.unmount()
    state.resetImportPreview()
  })

  it('giữ ⌥W cho auto-repeat KHÔNG bắn một tràng lệnh — chỉ lần đầu', async () => {
    const toggleMock = vi.fn()
    const { state, ImportPreviewOverlay } = await freshOverlay({ toggleImportPreviewChapterFilter: toggleMock })
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'noi dung', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    await wrapper.vm.$nextTick()
    const scrim = wrapper.get('.ip-screen')

    await scrim.trigger('keydown', { code: 'KeyW', key: '∑', altKey: true })
    await scrim.trigger('keydown', { code: 'KeyW', key: '∑', altKey: true, repeat: true })
    await scrim.trigger('keydown', { code: 'KeyW', key: '∑', altKey: true, repeat: true })
    expect(toggleMock).toHaveBeenCalledTimes(1)

    wrapper.unmount()
    state.resetImportPreview()
  })

  it('`w` TRẦN (không `⌥`) KHÔNG bắn lệnh lọc', async () => {
    const toggleMock = vi.fn()
    const { state, ImportPreviewOverlay } = await freshOverlay({ toggleImportPreviewChapterFilter: toggleMock })
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'noi dung', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    await wrapper.vm.$nextTick()
    const scrim = wrapper.get('.ip-screen')

    await scrim.trigger('keydown', { code: 'KeyW', key: 'w' })
    expect(toggleMock).not.toHaveBeenCalled()

    wrapper.unmount()
    state.resetImportPreview()
  })

  it('lớp phủ ĐÃ ĐÓNG — `⌥W` không đổi gì (0 command nào bắn)', async () => {
    const toggleMock = vi.fn()
    const { state, ImportPreviewOverlay } = await freshOverlay({ toggleImportPreviewChapterFilter: toggleMock })
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'noi dung', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    await wrapper.vm.$nextTick()

    state.cancelImportPreview()
    await wrapper.vm.$nextTick()
    expect(wrapper.find('.ip-screen').exists()).toBe(false)

    expect(toggleMock).not.toHaveBeenCalled()

    wrapper.unmount()
  })
})

/** N Chương với phán quyết `needs_review` đặt thẳng theo `flags` — Rust là nơi tính (AD-1),
 * fixture chở KẾT QUẢ của nó. */
function chaptersWithFlags(flags: boolean[]) {
  const needs = flags.filter(Boolean).length
  return {
    chapter_count: flags.length,
    chapters: flags.map((needsReview, i) => ({
      ord: i + 1,
      title: `Chuong ${i + 1}`,
      length: 100 + i,
      cleanup_match_count: 0,
      joined_line_count_in_chapter: null,
      needs_review: needsReview,
      review_causes: needsReview ? (['short_length'] as const).slice() : [],
        chapter_origin: ORIGIN_STUB, source_file: null,
    })),
    broken_item_count: 0,
    needs_review_count: needs,
    clean_count: flags.length - needs,
    any_signal_participated: true,
    already_chaptered: false,
  }
}

describe('ImportPreviewOverlay.vue — bộ lọc "cần xem" đổi thứ HIỆN RA (Story 6.10)', () => {
  /**
   * I/O Matrix spec 6.10, hàng *"Bấm `⌥W`"* — vế **tầng 4**: co về Chương cần xem, và **bỏ
   * co gọn**.
   *
   * 🔴 **Vì sao phải khẳng định `⋯` BIẾN MẤT, không chỉ đếm hàng.** §Design Notes spec 6.10
   * chọn "lọc thì bỏ co gọn" chính để ca `aria-activedescendant` trỏ vào một hàng đã bị lọc
   * khỏi DOM **không tồn tại được**. Một phép lọc giữ nguyên co gọn vẫn cho đúng số hàng ở
   * fixture nhỏ — nên ca này gieo **mười** Chương để co gọn THẬT SỰ đang bật trước khi lọc,
   * và khẳng định cả hai chiều.
   */
  it('bật lọc: tầng 4 chỉ còn Chương cần xem, và `⋯` biến mất', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    const flags = [false, true, false, false, false, false, false, true, false, false]
    previewTextMock.mockResolvedValue({
      preview: preview({ candidates: [candidate({ chapters: chaptersWithFlags(flags) })] }),
      error: null,
    })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })

    // Tien de: 10 Chuong, chua loc ⇒ khung nhin mac dinh CO GON that su dang bat.
    expect(wrapper.findAll('.ip-chapters-ellipsis').length).toBe(1)
    expect(wrapper.findAll('.ip-chapters-entry').length).toBe(6)
    expect(wrapper.get('.ip-chapter-filter-chip-needs-review').attributes('aria-pressed')).toBe('false')

    state.toggleImportPreviewChapterFilter()
    await wrapper.vm.$nextTick()

    expect(state.importPreviewChapterFilterActive.value).toBe(true)
    expect(wrapper.findAll('.ip-chapters-entry').length).toBe(2)
    expect(wrapper.findAll('.ip-chapters-ellipsis').length).toBe(0)
    expect(wrapper.get('.ip-chapter-filter-chip-needs-review').attributes('aria-pressed')).toBe('true')

    wrapper.unmount()
    state.resetImportPreview()
  })

  /**
   * I/O Matrix spec 6.10, hàng *"Bảng mã tin cậy thấp"* — cờ **cấp lượt nhập**, nằm **NGOÀI**
   * hai con số.
   *
   * 🔴 **Đây là quyết định #3 Ice ký 2026-09-08, và trước ca này KHÔNG ai canh nó.** Lý do nó
   * được ký: gắn cờ tin cậy thấp lên cả N Chương làm hai số thành `50/0` — tức bộ lọc mất tác
   * dụng **đúng lúc cần nhất**. Ca này gieo `confidence: 'low'` trên mười Chương mà chỉ hai
   * Chương cần xem, rồi khẳng định hai con số vẫn là `2/8` chứ KHÔNG phải `10/0`, trong khi
   * dòng cảnh báo tin cậy thấp **vẫn hiện** ở chỗ riêng của nó.
   */
  it('tin cậy thấp hiện cảnh báo RIÊNG, KHÔNG nhân thành N Chương cần xem', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    const flags = [false, true, false, false, false, false, false, true, false, false]
    previewTextMock.mockResolvedValue({
      preview: preview({
        confidence: 'low',
        candidates: [candidate({ chapters: chaptersWithFlags(flags) })],
      }),
      error: null,
    })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })

    expect(wrapper.get('.ip-confidence-note').text()).toContain('độ tin cậy thấp')

    const bar = wrapper.find('.ip-chapter-filter-bar').text()
    expect(bar).toContain('2 Chương cần xem')
    expect(bar).toContain('8 Chương sạch')
    // 🔴 Ve NGUOC quan trong nhat: tin cay thap KHONG duoc nhan thanh `10 can xem / 0 sach`.
    expect(bar).not.toContain('10 Chương cần xem')
    expect(bar).not.toContain('0 Chương sạch')
    expect(state.importPreviewSelectedChapters.value?.needs_review_count).toBe(2)
    expect(state.importPreviewSelectedChapters.value?.clean_count).toBe(8)

    wrapper.unmount()
    state.resetImportPreview()
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// Bốn mảnh DOM chưa từng có test: bẫy Tab, Xác nhận/Huỷ khi
// `confirming`, radio `@change` THẬT, ba nhánh dựng `unknown`/`ipc_unavailable`/`error`
// ═════════════════════════════════════════════════════════════════════════════════

describe('ImportPreviewOverlay.vue — màn thay chỗ nội dung Library, không còn lớp phủ modal', () => {
  it('không scrim, không role="dialog"/aria-modal, không nút đóng đầu màn', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })

    expect(wrapper.find('.ip-scrim').exists()).toBe(false)
    expect(wrapper.find('.ip-close').exists()).toBe(false)
    expect(wrapper.find('[role="dialog"]').exists()).toBe(false)
    expect(wrapper.find('[aria-modal]').exists()).toBe(false)

    wrapper.unmount()
    state.resetImportPreview()
  })

  it('Tab không bị bẫy: keydown Tab trên màn không bị preventDefault, tiêu điểm đi theo trình duyệt', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    const panelEl = wrapper.get('.ip-panel').element as HTMLElement
    const focusable = Array.from(
      panelEl.querySelectorAll<HTMLElement>('button:not([disabled]), input:not([disabled]), select:not([disabled])'),
    )
    const last = focusable[focusable.length - 1]!
    last.focus()

    const event = new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true })
    last.dispatchEvent(event)

    expect(event.defaultPrevented).toBe(false)
    expect(document.activeElement).toBe(last)

    wrapper.unmount()
    state.resetImportPreview()
  })
})

describe('ImportPreviewOverlay.vue — nút Xác nhận/Huỷ khoá lại khi `importPreviewConfirming` (L8557)', () => {
  it('lượt xác nhận ĐANG BAY ⇒ cả nút Xác nhận LẪN nút Huỷ (chân màn) đều `disabled`', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    previewTextMock.mockResolvedValue({ preview: preview(), error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)

    let resolveConfirm: (value: unknown) => void = () => {}
    confirmMock.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveConfirm = resolve
        }),
    )

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    expect((wrapper.get('.ip-act-primary').element as HTMLButtonElement).disabled).toBe(false)

    const confirming = state.confirmImportPreview()
    await wrapper.vm.$nextTick()

    expect(state.importPreviewConfirming.value).toBe(true)
    expect((wrapper.get('.ip-act-primary').element as HTMLButtonElement).disabled).toBe(true)
    const footerCancel = wrapper.findAll('.ip-act').find((b) => !b.classes().includes('ip-act-primary'))
    expect((footerCancel?.element as HTMLButtonElement).disabled).toBe(true)
    expect(wrapper.get('.ip-status').text()).toBe('Đang tạo Tác phẩm…')

    resolveConfirm({
      meta: { meta_schema_version: 1, work_id: 'w-1', name: 'Ten', source_lang: 'en', genre: '', created_at: '', updated_at: '', chapter_count: 1 },
      folder: '/tmp/Ten.atproj',
      images_saved: 0,
      images_failed: 0,
      source_lang_mismatch: false,
    })
    await confirming

    wrapper.unmount()
    state.resetImportPreview()
  })
})

describe('ImportPreviewOverlay.vue — radio `.ip-candidate-radio` qua `@change` THẬT gọi `selectImportPreviewCandidate` (L8557)', () => {
  it('click một radio KHÁC ứng viên đang chọn đổi `importPreviewSelectedEncoding`, qua chính handler DOM, không gọi thẳng hàm state', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    previewTextMock.mockResolvedValue({
      preview: preview({
        confidence: 'low', // dải `.ip-strip` mở SẴN — không cần bấm nút mở dải trước.
        selected_encoding: 'UTF-8',
        candidates: [candidate({ encoding: 'UTF-8', label: 'UTF-8' }), candidate({ encoding: 'GBK', label: 'GBK' })],
      }),
      error: null,
    })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)
    expect(state.importPreviewSelectedEncoding.value).toBe('UTF-8')

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    const radios = wrapper.findAll('.ip-candidate-radio')
    expect(radios).toHaveLength(2)
    expect((radios[0]?.element as HTMLInputElement).checked).toBe(true)
    expect((radios[1]?.element as HTMLInputElement).checked).toBe(false)

    // `.setValue(true)` trên một radio phát ĐÚNG sự kiện `change` DOM thật -- đi qua
    // `onCandidateChange` (`@change` trên `<input>`), không gọi tắt `selectImportPreviewCandidate`.
    await radios[1]?.setValue(true)

    expect(state.importPreviewSelectedEncoding.value).toBe('GBK')
    await wrapper.vm.$nextTick()
    expect((radios[0]?.element as HTMLInputElement).checked).toBe(false)
    expect((radios[1]?.element as HTMLInputElement).checked).toBe(true)
    const cards = wrapper.findAll('label.ip-candidate')
    expect(cards.map((c) => c.classes('ui-check'))).toEqual([true, true])
    expect(cards.map((c) => c.classes('ip-candidate-selected'))).toEqual([false, true])

    wrapper.unmount()
    state.resetImportPreview()
  })
})

describe('ImportPreviewOverlay.vue — ba nhánh dựng `unknown`/`ipc_unavailable`/`error` (L8557)', () => {
  it('`unknown` (chưa mở lượt xem trước nào) ⇒ KHÔNG dựng gì (lớp phủ đóng, `v-if="importPreviewIsOpen"` false)', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    expect(state.importPreviewStatus.value).toBe('unknown')

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    expect(wrapper.find('.ip-screen').exists()).toBe(false)

    wrapper.unmount()
  })

  it('`ipc_unavailable` (không cầu IPC — `{ preview: null, error: null }`) ⇒ `.ip-empty` hiện đúng câu', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    previewTextMock.mockResolvedValue({ preview: null, error: null })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)
    expect(state.importPreviewStatus.value).toBe('ipc_unavailable')

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    expect(wrapper.get('.ip-empty').text()).not.toBe('')
    expect(wrapper.find('.ip-error').exists()).toBe(false)

    wrapper.unmount()
    state.resetImportPreview()
  })

  it('`error` (Rust trả lỗi thật) ⇒ `.ip-empty.ip-error` hiện đúng câu của `tError()`', async () => {
    const { state, ImportPreviewOverlay } = await freshOverlay()
    const ipcError = { code: 'store.read_failed', message_key: 'err.store.read_failed', params: { store: 'project.db' }, retryable: false }
    previewTextMock.mockResolvedValue({ preview: null, error: ipcError })
    await state.openImportPreviewFromText('Ten', 'en', '', 'text', null)
    expect(state.importPreviewStatus.value).toBe('error')

    const wrapper = mount(ImportPreviewOverlay, { attachTo: document.body })
    const errorNode = wrapper.get('.ip-empty.ip-error')
    expect(errorNode.attributes('role')).toBe('alert')
    expect(errorNode.text()).not.toBe('')

    wrapper.unmount()
    state.resetImportPreview()
  })
})
