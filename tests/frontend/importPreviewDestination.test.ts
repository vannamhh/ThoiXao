/**
 * `modes/libraryImport.ts` + `modes/LibraryMode.vue` — đích của một lượt nhập đơn ngữ
 * (Story 6.7b, FR122 nửa hai, Phase 4).
 *
 * ─────────────────────────────────────────────────────────────────────────────
 * 🔴 PHẠM VI — theo ĐÚNG nơi Phase 3 đã dựng, không theo vị trí spec ban đầu đoán
 * ─────────────────────────────────────────────────────────────────────────────
 * Radio + picker sống ở `LibraryMode.vue`'s `import-form` (PRE-SUBMIT), không bên trong
 * `ImportPreviewOverlay.vue` — xem Implementation Notes Phase 3, mục "Placement decision".
 * Đích KHÔNG đổi được sau khi màn xem trước đã mở (không màn hình nào cho re-pick giữa
 * phiên) — nên "changing the destination triggers exactly one preview rebuild" ở đây đo
 * đúng cái CÓ THẬT: chọn đích rồi nộp form gọi ĐÚNG MỘT vòng IPC xem trước, mang đích đã
 * chọn — không phải một điều khiển sống lại giữa lúc màn xem trước đang mở.
 *
 * ⚠️ Đo IPC bằng HIỆU SỐ lần gọi trước/sau (không phải `not.toHaveBeenCalled()`), theo đúng
 * yêu cầu của Task list — một hiệu số phân biệt được "0 lần gọi thừa" với "chưa từng gọi gì
 * cả", điều `not.toHaveBeenCalled()` không phân biệt được khi test khác đã gọi trước đó.
 */
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { seedGenres } from './support/genreSeed'
import { mount } from '@vue/test-utils'
import { flushPromises } from './support/flushMicrotasks'
import type { WorkRow } from '../../src/config/library'
import type { CommandDeps } from '../../src/commands'
import type { CreatedWork } from '../../src/config/project'
import { pickSelectOption } from './support/selectMenu'
import { seedImportFiles } from './support/importClassify'

const previewTextMock = vi.fn()
// 🔵 THÊM (vòng rà, mục B10/B11) — trước bản sửa này chỉ `previewImportEncodingFromText` có
// mock riêng; `submitFilePath`/`submitPastedUrls` gọi thẳng hàm THẬT (`previewImportEncodingFromFile`/
// `startUrlImport`), vốn không phát nổi trong môi trường test (không cầu IPC) và rơi về
// `{ batch: null, error: null }` best-effort — im lặng, không nói CÁI GÌ đã được gửi. Một hồi
// quy đổi `effectiveSourceLang` (đích) về `sourceLang` (ô gõ tay) trong hai nhánh này ship
// XANH vì không có gì đọc lại tham số đã gửi.
const previewFileMock = vi.fn()
const startUrlMock = vi.fn()
const mockInvoke = vi.fn()

vi.mock('../../src/config/project', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../src/config/project')>()
  return {
    ...actual,
    previewImportEncodingFromText: (...args: unknown[]) => previewTextMock(...args),
    previewImportEncodingFromFile: (...args: unknown[]) => previewFileMock(...args),
    startUrlImport: (...args: unknown[]) => startUrlMock(...args),
  }
})

const pickFilesMock = vi.fn()

vi.mock('../../src/config/library', async (importOriginal) => {
  const { mockImportLibrary } = await import('./support/importClassify')
  return mockImportLibrary(
    importOriginal as () => Promise<typeof import('../../src/config/library')>,
    (...args) => pickFilesMock(...args),
  )
})

vi.mock('../../src/config/segment', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../src/config/segment')>()
  return { ...actual, readOpenChapterSegments: async (): ReturnType<typeof actual.readOpenChapterSegments> => ({
      loaded: { chapter_id: 1, segments: [], caret_segment_id: null, assets: [], assets_dir: '', tm_filled_segment_ids: [], tm_prefill: { kind: 'ran', hidden_count: 0 } },
      error: null,
    }),
  }
})

vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => {} }))
vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => mockInvoke(...args) }))

function workRow(overrides: Partial<WorkRow> = {}): WorkRow {
  return {
    work_id: 'w-1',
    atproj_path: '/tmp/Truyen Da Co.atproj',
    name: 'Truyen Da Co',
    source_lang: 'zh',
    genre: 'action',
    created_at: '2026-09-01T00:00:00.000Z',
    updated_at: '2026-09-01T00:00:00.000Z',
    chapter_count: 3,
    status: 'in_progress',
    status_is_override: false,
    chapter_done_count: 1,
    ...overrides,
  }
}

/** Cùng khuôn `libraryWorks.test.ts::mockInvokeForMount` — `library_list_works` phục vụ CẢ
 * lưới Tác phẩm LẪN picker đích (cùng một `listLibraryWorks()`, hai chỗ gọi độc lập). */
function mockInvokeWithWorks(works: WorkRow[]): void {
  mockInvoke.mockImplementation((cmd: string) => {
    if (cmd === 'library_list_works') {
      return Promise.resolve({ total: works.length, matched: works.length, works, genres: [], source_langs: [] })
    }
    if (cmd === 'read_work_lifecycle' || cmd === 'list_chapters') {
      return Promise.reject({
        code: 'work.none_open',
        message_key: 'err.work.none_open',
        params: {},
        retryable: false,
      })
    }
    return Promise.reject(new Error(`invoke gia khong biet lenh: ${cmd}`))
  })
}

let pageWrapper: ReturnType<typeof mount> | null = null

async function mountUrlScreen(): Promise<ReturnType<typeof mount>> {
  const { default: LibraryMode } = await import('../../src/modes/LibraryMode.vue')
  const { default: LibraryImportOverlay } = await import('../../src/LibraryImportOverlay.vue')
  const overlayState = await import('../../src/modes/libraryImportOverlayState')
  const nhap = await import('../../src/modes/libraryImport')
  pageWrapper = mount(LibraryMode)
  overlayState.openLibraryImportOverlay()
  nhap.selectImportTab('urls')
  return mount(LibraryImportOverlay)
}

function minimalPreview() {
  return {
    selected_encoding: 'UTF-8',
    confidence: 'high',
    candidates: [],
    self_declared_normalized: null,
    self_declared_cleanup: null,
    self_declared_chapters: null,
  }
}

/** Mounts the Library page (its `onMounted` loads the destination picker) and the open import overlay. */
async function mountImportOverlay(): Promise<ReturnType<typeof mount>> {
  const { default: LibraryMode } = await import('../../src/modes/LibraryMode.vue')
  const { default: LibraryImportOverlay } = await import('../../src/LibraryImportOverlay.vue')
  const overlayState = await import('../../src/modes/libraryImportOverlayState')
  pageWrapper = mount(LibraryMode)
  overlayState.openLibraryImportOverlay()
  return mount(LibraryImportOverlay)
}

afterEach(async () => {
  pageWrapper?.unmount()
  pageWrapper = null
  const overlayState = await import('../../src/modes/libraryImportOverlayState')
  overlayState.resetLibraryImportOverlay()
})

// Tệp này không có một khuôn `freshState()`/`freshOverlay()` chung — mỗi ca tự `import()` một
// trong hai NHÁNH độc lập (`modes/LibraryMode.vue`, kéo theo `modes/libraryImport` ở tầng
// module, và `ImportPreviewOverlay.vue`, kéo theo `importPreviewState`). Nạp CẢ HAI cùng lúc
// (`Promise.all`, không nối tiếp — hai nhánh không chia sẻ trạng thái) ở `beforeAll`.
beforeAll(async () => {
  await Promise.all([import('../../src/modes/LibraryMode.vue'), import('../../src/ImportPreviewOverlay.vue')])
})

beforeEach(async () => {
  vi.resetModules()
  await seedGenres()
  mockInvoke.mockReset()
  previewTextMock.mockReset()
  previewFileMock.mockReset()
  startUrlMock.mockReset()
  pickFilesMock.mockReset()
})

// ═════════════════════════════════════════════════════════════════════════════════
// Mặc định là Tác phẩm mới
// ═════════════════════════════════════════════════════════════════════════════════

describe('libraryImport.ts — đích mặc định là Tác phẩm mới', () => {
  it('destinationMode mặc định "new", destinationWorkId là null, effectiveName/effectiveSourceLang/effectiveGenre đọc ba ô gõ tay', async () => {
    const nhap = await import('../../src/modes/libraryImport')

    expect(nhap.destinationMode.value).toBe('new')
    expect(nhap.destinationWorkId.value).toBeNull()
    expect(nhap.pickedDestinationWork.value).toBeNull()

    nhap.name.value = 'Ten Go Tay'
    nhap.sourceLang.value = 'en'
    nhap.genre.value = 'romance'
    expect(nhap.effectiveName.value).toBe('Ten Go Tay')
    expect(nhap.effectiveSourceLang.value).toBe('en')
    expect(nhap.effectiveGenre.value).toBe('romance')
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// Chọn một Tác phẩm đã có ⇒ tên/nguồn/thể loại READ-ONLY, hiện giá trị của ĐÍCH
// ═════════════════════════════════════════════════════════════════════════════════

describe('LibraryMode.vue — chọn Tác phẩm đã có khoá ba ô tên/nguồn/thể loại (mount thật)', () => {
  let wrapper: ReturnType<typeof mount> | null = null

  afterEach(() => {
    wrapper?.unmount()
    wrapper = null
  })

  it('chọn "Tác phẩm đã có" rồi chọn một Tác phẩm trong picker: ba ô đổi sang disabled, hiện đúng giá trị của đích', async () => {
    mockInvokeWithWorks([workRow()])

    wrapper = await mountImportOverlay()
    await flushPromises() // onMounted -> loadDestinationWorks() (best-effort, không đồng bộ)
    await wrapper.vm.$nextTick()

    // Trước khi chọn — ba ô còn là ô gõ tay, KHÔNG disabled.
    const before = wrapper.findAll('.import-form .field input[disabled], .import-form .field [data-dropdown-menu][aria-disabled]')
    expect(before).toHaveLength(0)

    const existingRadio = wrapper.get('[data-import-destination] input[value="existing"]')
    expect((existingRadio.element as HTMLInputElement).disabled).toBe(false)
    await existingRadio.setValue(true)
    await wrapper.vm.$nextTick()

    const picker = wrapper.get('[data-import-destination-picker] [data-dropdown-menu]')
    await pickSelectOption(picker, 'w-1')
    await wrapper.vm.$nextTick()

    // Sau khi chọn — tên, nguồn, thể loại đều là input disabled mang ĐÚNG giá trị của đích.
    const disabledFields = wrapper.findAll('.import-form .field input[disabled]')
    const values = disabledFields.map((f) => (f.element as HTMLInputElement).value)
    expect(values).toContain('Truyen Da Co')
    expect(values).toContain('Tiếng Trung')
    expect(values).toContain('action')
  })

  it('Library RỖNG: radio "Tác phẩm đã có" bị khoá và một dòng nói vì sao, không chỉ khoá im lặng', async () => {
    mockInvokeWithWorks([])

    wrapper = await mountImportOverlay()
    await flushPromises()
    await wrapper.vm.$nextTick()

    const existingRadio = wrapper.get('[data-import-destination] input[value="existing"]')
    expect((existingRadio.element as HTMLInputElement).disabled).toBe(true)
    // Picker của Tác phẩm đã có không hiện — radio đó không chọn được để mà mở nó ra.
    expect(wrapper.find('[data-import-destination-picker]').exists()).toBe(false)
    expect(wrapper.find('[data-import-destination] .hint').exists()).toBe(true)
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// Chọn đích rồi nộp ⇒ ĐÚNG MỘT vòng IPC xem trước, mang đích đã chọn
// ═════════════════════════════════════════════════════════════════════════════════

describe('libraryImport.ts::submitPastedText — đích đã chọn đi trọn tới lệnh xem trước, đúng MỘT lần', () => {
  it('đích là một Tác phẩm đã có: previewImportEncodingFromText nhận đúng nguồn ngữ + work_id của đích, hiệu số lần gọi là 1', async () => {
    const nhap = await import('../../src/modes/libraryImport')
    previewTextMock.mockResolvedValue({ preview: null, error: null })

    const before = previewTextMock.mock.calls.length

    // Mô phỏng "đã chọn đích" -- cùng những gì `setDestinationMode('existing')` +
    // `setDestinationWorkId('w-1')` làm, không qua DOM (đúng khuôn `libraryImportBlocksResubmitWhilePreviewOpen.test.ts`).
    nhap.destinationWorksHaveLoaded.value = true
    nhap.destinationWorks.value = [workRow({ source_lang: 'en', name: 'Dich Truoc' })]
    nhap.destinationMode.value = 'existing'
    nhap.destinationWorkId.value = 'w-1'
    nhap.pastedText.value = 'mot doan van ban moi'

    await nhap.submitPastedText()

    const after = previewTextMock.mock.calls.length
    expect(after - before).toBe(1) // ĐÚNG một vòng IPC mới -- đo bằng HIỆU SỐ, không phải not.toHaveBeenCalled()

    const [text, sourceLangArg, chapterPatternArg, destinationArg] = previewTextMock.mock.calls.at(-1) ?? []
    expect(text).toBe('mot doan van ban moi')
    expect(sourceLangArg).toBe('en') // effectiveSourceLang KẾ THỪA từ đích, không phải ô gõ tay
    expect(chapterPatternArg).toBeNull()
    expect(destinationArg).toBe('w-1') // đích đi tới ĐÚNG tham số cuối của previewImportEncodingFromText
  })

  it('radio "Tác phẩm đã có" đã chọn nhưng CHƯA chọn Tác phẩm nào trong picker: nộp form là no-op, 0 vòng IPC mới', async () => {
    const nhap = await import('../../src/modes/libraryImport')
    previewTextMock.mockResolvedValue({ preview: null, error: null })

    const before = previewTextMock.mock.calls.length

    nhap.destinationWorksHaveLoaded.value = true
    nhap.destinationWorks.value = [workRow()]
    nhap.destinationMode.value = 'existing'
    nhap.destinationWorkId.value = null // radio đã chọn "đã có", picker CHƯA chọn Tác phẩm nào
    nhap.pastedText.value = 'mot doan van ban khac'

    expect(nhap.destinationPending.value).toBe(true)
    await nhap.submitPastedText()

    const after = previewTextMock.mock.calls.length
    expect(after - before).toBe(0) // KHÔNG được âm thầm đọc destinationWorkId: null thành "Tác phẩm mới"
  })

  it('đích là Tác phẩm mới (mặc định): previewImportEncodingFromText nhận destination = null, đúng MỘT lần', async () => {
    const nhap = await import('../../src/modes/libraryImport')
    previewTextMock.mockResolvedValue({ preview: null, error: null })

    const before = previewTextMock.mock.calls.length
    nhap.pastedText.value = 'van ban cho tac pham moi'
    nhap.name.value = 'Ten Moi'
    nhap.sourceLang.value = 'zh'

    await nhap.submitPastedText()

    const after = previewTextMock.mock.calls.length
    expect(after - before).toBe(1)
    const [, sourceLangArg, , destinationArg] = previewTextMock.mock.calls.at(-1) ?? []
    expect(sourceLangArg).toBe('zh')
    expect(destinationArg).toBeNull()
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// destinationPending — một id LẠ hoặc chuỗi RỖNG cũng phải chặn (vòng rà, mục E4/E5)
// ═════════════════════════════════════════════════════════════════════════════════

describe('libraryImport.ts::destinationPending — id lạ hoặc chuỗi rỗng cũng chặn nộp form (mục E4/E5)', () => {
  it('destinationWorkId là một id KHÔNG CÒN trong destinationWorks (Tác phẩm vừa bị xoá/đổi tên khỏi Library): pending = true, nộp là no-op', async () => {
    const nhap = await import('../../src/modes/libraryImport')
    previewTextMock.mockResolvedValue({ preview: null, error: null })

    nhap.destinationWorksHaveLoaded.value = true
    nhap.destinationWorks.value = [workRow({ work_id: 'w-1' })]
    nhap.destinationMode.value = 'existing'
    nhap.destinationWorkId.value = 'w-99-khong-con-trong-danh-sach'
    nhap.pastedText.value = 'mot doan van ban'

    expect(nhap.pickedDestinationWork.value).toBeNull()
    expect(nhap.destinationPending.value).toBe(true) // TRƯỚC bản sửa: false — id khác null nên guard cũ bỏ qua

    const before = previewTextMock.mock.calls.length
    await nhap.submitPastedText()
    expect(previewTextMock.mock.calls.length - before).toBe(0)
  })

  it('destinationWorkId là chuỗi RỖNG (mục giữ chỗ bị vô hiệu hoá của picker, LibraryMode.vue): pending = true, nộp là no-op', async () => {
    const nhap = await import('../../src/modes/libraryImport')
    previewTextMock.mockResolvedValue({ preview: null, error: null })

    nhap.destinationWorksHaveLoaded.value = true
    nhap.destinationWorks.value = [workRow({ work_id: 'w-1' })]
    nhap.destinationMode.value = 'existing'
    nhap.destinationWorkId.value = ''
    nhap.pastedText.value = 'mot doan van ban'

    expect(nhap.destinationPending.value).toBe(true) // TRƯỚC bản sửa: false — '' !== null

    const before = previewTextMock.mock.calls.length
    await nhap.submitPastedText()
    expect(previewTextMock.mock.calls.length - before).toBe(0)
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// Hint "Library trống" và dải lỗi tải KHÔNG được hiện cùng lúc (mục E6); thử lại sau một
// lượt tải LỖI (mục E7)
// ═════════════════════════════════════════════════════════════════════════════════

describe('libraryImport.ts — hint rỗng và dải lỗi nói HAI câu khác nhau (mục E6), thử lại sau lượt lỗi (mục E7)', () => {
  it('lượt tải picker LỖI: destinationLibraryGenuinelyEmpty = false, destinationWorksError khác null — hai dòng KHÔNG cùng hiện', async () => {
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === 'library_list_works') {
        return Promise.reject({
          code: 'library.root_invalid',
          message_key: 'err.library.root_invalid',
          params: {},
          retryable: true,
        })
      }
      return Promise.reject(new Error(`invoke gia khong biet lenh: ${cmd}`))
    })

    const nhap = await import('../../src/modes/libraryImport')
    await nhap.loadDestinationWorks()

    expect(nhap.destinationWorksError.value).not.toBeNull()
    // TRƯỚC bản sửa: `destinationLibraryGenuinelyEmpty` không tồn tại và hint "Library trống"
    // canh thẳng `!destinationExistingWorkAvailable` — ĐÚNG cả khi lỗi lẫn khi rỗng thật, nên
    // cả hai câu cùng hiện. Sau bản sửa, hai mệnh đề loại trừ nhau.
    expect(nhap.destinationLibraryGenuinelyEmpty.value).toBe(false)
  })

  it('Library rỗng THẬT (0 Tác phẩm, KHÔNG lỗi): destinationLibraryGenuinelyEmpty = true, destinationWorksError là null', async () => {
    mockInvokeWithWorks([])
    const nhap = await import('../../src/modes/libraryImport')
    await nhap.loadDestinationWorks()

    expect(nhap.destinationWorksError.value).toBeNull()
    expect(nhap.destinationLibraryGenuinelyEmpty.value).toBe(true)
  })

  it('LibraryMode.vue mount thật: lượt tải LỖI ngay từ onMounted chỉ hiện dải lỗi, KHÔNG kèm câu "Library trống"', async () => {
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === 'library_list_works') {
        return Promise.reject({
          code: 'library.root_invalid',
          message_key: 'err.library.root_invalid',
          params: {},
          retryable: true,
        })
      }
      if (cmd === 'read_work_lifecycle' || cmd === 'list_chapters') {
        return Promise.reject({ code: 'work.none_open', message_key: 'err.work.none_open', params: {}, retryable: false })
      }
      return Promise.reject(new Error(`invoke gia khong biet lenh: ${cmd}`))
    })

    const wrapper = await mountImportOverlay()
    await flushPromises()
    await wrapper.vm.$nextTick()

    expect(wrapper.find('[data-import-destination] .hint-error').exists()).toBe(true)
    // TRƯỚC bản sửa, cùng lượt trượt này cũng bật hint "Library trống" bên cạnh — cả hai
    // `<p class="hint">` cùng hiện, nói dối về lý do thật.
    expect(wrapper.find('[data-import-destination] .hint:not(.hint-error)').exists()).toBe(false)

    wrapper.unmount()
  })

  it('setDestinationMode("existing") sau một lượt tải LỖI gọi lại listLibraryWorks() — không còn khoá im lặng cho hết phiên', async () => {
    let calls = 0
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === 'library_list_works') {
        calls += 1
        if (calls === 1) {
          return Promise.reject({
            code: 'library.root_invalid',
            message_key: 'err.library.root_invalid',
            params: {},
            retryable: true,
          })
        }
        return Promise.resolve({ total: 1, matched: 1, works: [workRow()], genres: [], source_langs: [] })
      }
      return Promise.reject(new Error(`invoke gia khong biet lenh: ${cmd}`))
    })

    const nhap = await import('../../src/modes/libraryImport')

    await nhap.loadDestinationWorks() // lượt ĐẦU, trượt — mô phỏng `onMounted`
    expect(calls).toBe(1)
    expect(nhap.destinationWorksError.value).not.toBeNull()
    expect(nhap.destinationWorksHaveLoaded.value).toBe(true)

    nhap.setDestinationMode('existing') // `void loadDestinationWorks()` bên trong — không await được trực tiếp
    await flushPromises()

    // TRƯỚC bản sửa: guard là `!destinationWorksHaveLoaded.value`, đã là `false` từ lượt lỗi
    // trên ⇒ `calls` sẽ dừng ở 1 mãi mãi. Sau bản sửa, một `destinationWorksError !== null`
    // cũng kích một lượt tải lại.
    expect(calls).toBe(2)
    expect(nhap.destinationWorksError.value).toBeNull()
    expect(nhap.destinationWorks.value).toHaveLength(1)
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// Quay radio về "Tác phẩm mới" xoá đích đã chọn — đường phòng thủ đã có (§reset), chưa ai
// canh trực tiếp (vòng rà, mục VG2 "radio-reset path")
// ═════════════════════════════════════════════════════════════════════════════════

describe('libraryImport.ts::setDestinationMode — quay về "new" xoá Tác phẩm đã chọn (mục VG2)', () => {
  it('đã chọn một Tác phẩm rồi quay radio về "new": destinationWorkId về null, không sống sót dưới một radio đã đổi ý', async () => {
    const nhap = await import('../../src/modes/libraryImport')

    nhap.destinationWorksHaveLoaded.value = true
    nhap.destinationWorks.value = [workRow()]
    nhap.setDestinationMode('existing')
    nhap.setDestinationWorkId('w-1')
    expect(nhap.destinationWorkId.value).toBe('w-1')

    nhap.setDestinationMode('new')

    expect(nhap.destinationMode.value).toBe('new')
    expect(nhap.destinationWorkId.value).toBeNull()
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// destinationWorks tải lại sau một lượt nhập THÀNH CÔNG (vòng rà, mục B5)
// ═════════════════════════════════════════════════════════════════════════════════

describe('libraryImport.ts::finishImportSubmission — tải lại destinationWorks sau một lượt nhập thành công (mục B5)', () => {
  it('một Tác phẩm vừa tạo TRONG PHIÊN NÀY xuất hiện làm đích chọn được ngay sau đó, không cần remount', async () => {
    let calls = 0
    mockInvoke.mockImplementation((cmd: string) => {
      if (cmd === 'library_list_works') {
        calls += 1
        const works = calls === 1 ? [] : [workRow()]
        return Promise.resolve({ total: works.length, matched: works.length, works, genres: [], source_langs: [] })
      }
      if (cmd === 'read_work_lifecycle' || cmd === 'list_chapters') {
        return Promise.reject({ code: 'work.none_open', message_key: 'err.work.none_open', params: {}, retryable: false })
      }
      return Promise.reject(new Error(`invoke gia khong biet lenh: ${cmd}`))
    })

    const nhap = await import('../../src/modes/libraryImport')

    await nhap.loadDestinationWorks() // mô phỏng lượt tải BAN ĐẦU -- Library còn rỗng
    expect(calls).toBe(1)
    expect(nhap.destinationWorks.value).toHaveLength(0)

    nhap.finishImportSubmission(
      {
        meta: {
          meta_schema_version: 2,
          work_id: 'w-1',
          name: 'Truyen Vua Tao',
          source_lang: 'zh',
          genre: '',
          created_at: '2026-09-16T00:00:00.000Z',
          updated_at: '2026-09-16T00:00:00.000Z',
          chapter_count: 1,
        },
        folder: '/tmp/Truyen Vua Tao.atproj',
        images_saved: 0,
        images_failed: 0,
        source_lang_mismatch: false,
      },
      null,
    )
    await flushPromises()

    // TRƯỚC bản sửa: `destinationWorks` chỉ tải MỘT LẦN ở `onMounted` -- không lượt gọi thứ
    // hai nào ở đây, `calls` dừng ở 1 mãi mãi.
    expect(calls).toBe(2)
    expect(nhap.destinationWorks.value).toHaveLength(1)
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// Chữ trên ba nút nộp phản ánh ĐÍCH đã chọn (vòng rà, mục B4)
// ═════════════════════════════════════════════════════════════════════════════════

describe('LibraryMode.vue — chữ trên nút nộp đổi theo đích (mục B4)', () => {
  let wrapper: ReturnType<typeof mount> | null = null

  afterEach(() => {
    wrapper?.unmount()
    wrapper = null
  })

  it('đích Tác phẩm mới (mặc định): MỘT nút chính "Xem trước", chân form nói "Tạo Tác phẩm mới", không còn nút mở màn website', async () => {
    mockInvokeWithWorks([workRow()])
    wrapper = await mountImportOverlay()
    await flushPromises()
    await wrapper.vm.$nextTick()

    const buttons = wrapper.findAll('[data-import-preview-open]')
    expect(buttons).toHaveLength(1)
    expect(buttons[0].text()).toContain('Xem trước')
    expect(wrapper.get('.li-dest').text()).toBe('Tạo Tác phẩm mới')
    expect(wrapper.find('[data-library-url-screen-open]').exists()).toBe(false)
  })

  it('màn Nhập từ website: nút nộp đọc "Tải N link" với đích mới, "Thêm Chương từ N link" với đích đã có', async () => {
    mockInvokeWithWorks([workRow()])
    const nhap = await import('../../src/modes/libraryImport')
    const screen = await mountUrlScreen()
    await flushPromises()
    nhap.pastedUrls.value = 'https://a.example/1\nhttps://b.example/2\nhttps://a.example/3'
    nhap.name.value = 'Ten'
    await screen.vm.$nextTick()

    expect(screen.get('[data-import-preview-open]').text()).toContain('Tải 3 link')
    expect(screen.get('[data-import-url-count]').text()).toBe('3 link · sẽ tạo 3 Chương · 2 domain')

    await screen.get('[data-import-destination] input[type="radio"]:not(:checked)').setValue(true)
    await screen.vm.$nextTick()
    expect(screen.get('[data-import-preview-open]').text()).toContain('Thêm Chương từ 3 link')

    screen.unmount()
  })

  it('màn Nhập từ website: ngôn ngữ là chip, Thể loại là menu ba cột, và cả hai đi tới lượt tải link', async () => {
    mockInvokeWithWorks([workRow()])
    const nhap = await import('../../src/modes/libraryImport')
    startUrlMock.mockResolvedValue({ batch: null, error: null })
    const screen = await mountUrlScreen()
    await flushPromises()
    nhap.destinationMode.value = 'new'
    nhap.sourceLang.value = 'zh'
    nhap.genre.value = ''
    await screen.vm.$nextTick()

    const chips = screen.get('[data-import-source-lang]')
    expect(chips.attributes('role')).toBe('radiogroup')
    expect(chips.findAll('.lang-chip').map((c) => c.text())).toEqual(['Tự phát hiện', 'Tiếng Trung', 'Tiếng Anh'])
    await chips.get('input[value="en"]').setValue(true)

    const genreMenu = screen.get('[data-import-genre]')
    expect(genreMenu.get('.select-options').classes()).toContain('select-options--cols-3')
    await genreMenu.get('input[value="tcm"]').setValue(true)
    expect(nhap.genre.value).toBe('tcm')

    nhap.name.value = 'Ten'
    nhap.pastedUrls.value = 'https://example.com/1'
    await nhap.submitPastedUrls()
    const [, sourceLangArg] = startUrlMock.mock.calls.at(-1) ?? []
    expect(sourceLangArg).toBe('en')
    expect(nhap.effectiveGenre.value).toBe('tcm')

    screen.unmount()
  })

  it('đích là một Tác phẩm đã có: chân form nói "Thêm Chương vào cuối «tên»", nút chính vẫn là "Xem trước"', async () => {
    mockInvokeWithWorks([workRow()])
    wrapper = await mountImportOverlay()
    await flushPromises()
    await wrapper.vm.$nextTick()

    const existingRadio = wrapper.get('[data-import-destination] input[value="existing"]')
    await existingRadio.setValue(true)
    await wrapper.vm.$nextTick()
    const picker = wrapper.get('[data-import-destination-picker] [data-dropdown-menu]')
    await pickSelectOption(picker, 'w-1')
    await wrapper.vm.$nextTick()

    expect(wrapper.get('.li-dest').text()).toMatch(/^Thêm Chương vào cuối «.+»$/)
    expect(wrapper.get('[data-import-preview-open]').text()).toContain('Xem trước')
  })

  it('mở bằng chuột (pointerdown, nút không nhận tiêu điểm): Huỷ trả tiêu điểm về chính nút đã bấm, không về ô đang gõ', async () => {
    mockInvokeWithWorks([workRow()])
    const { default: LibraryMode } = await import('../../src/modes/LibraryMode.vue')
    const { default: LibraryImportOverlay } = await import('../../src/LibraryImportOverlay.vue')
    const overlayState = await import('../../src/modes/libraryImportOverlayState')
    pageWrapper = mount(LibraryMode)
    overlayState.openLibraryImportOverlay()
    wrapper = mount(LibraryImportOverlay, { attachTo: document.body })
    await flushPromises()
    await wrapper.vm.$nextTick()
    const state = await import('../../src/importPreviewState')
    previewTextMock.mockResolvedValue({ preview: minimalPreview(), error: null })

    await wrapper.get('.import-form .field input[type="text"]').setValue('Ten')
    await wrapper.get('.import-form textarea').setValue('noi dung')
    const textarea = wrapper.get('.import-form textarea').element as HTMLTextAreaElement
    textarea.focus()
    const openerBtn = wrapper.findAll('[data-import-preview-open]')[0]
    await openerBtn.trigger('pointerdown')
    expect(document.activeElement).toBe(textarea)

    await state.openImportPreviewFromText('Ten', 'zh', '', 'noi dung', null)
    await flushPromises()
    state.cancelImportPreview()
    await flushPromises()
    await wrapper.vm.$nextTick()

    expect(document.activeElement).toBe(openerBtn.element)

    state.resetImportPreview()
  })

  it('nhóm hai radio đích nằm trong một `<fieldset>`/`<legend>` (mục B7)', async () => {
    mockInvokeWithWorks([workRow()])
    wrapper = await mountImportOverlay()
    await flushPromises()
    await wrapper.vm.$nextTick()

    const group = wrapper.get('[data-import-destination]')
    expect(group.element.tagName).toBe('FIELDSET')
    expect(group.find('legend').exists()).toBe(true)
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// submitFilePath/submitPastedUrls — cùng đích, cùng effectiveSourceLang, đúng MỘT lần
// (vòng rà, mục B10/B11 — trước bản sửa chỉ `submitPastedText` có ca)
// ═════════════════════════════════════════════════════════════════════════════════

describe('libraryImport.ts::submitFilePath — đích đã chọn đi trọn tới previewImportEncodingFromFile (mục B10)', () => {
  it('đích là một Tác phẩm đã có: nhận effectiveSourceLang CỦA ĐÍCH (không phải ô gõ tay), work_id đúng, đúng MỘT lần', async () => {
    const nhap = await import('../../src/modes/libraryImport')
    previewFileMock.mockResolvedValue({ batch: null, error: null })

    const before = previewFileMock.mock.calls.length
    nhap.destinationWorksHaveLoaded.value = true
    nhap.destinationWorks.value = [workRow({ source_lang: 'en', name: 'Dich Truoc' })]
    nhap.destinationMode.value = 'existing'
    nhap.destinationWorkId.value = 'w-1'
    nhap.sourceLang.value = 'zh' // ô gõ tay khác hẳn đích -- một hồi quy đọc nhầm ô này sẽ lộ ở đây
    await seedImportFiles(nhap, pickFilesMock, ['/tmp/mot-tep.txt'])

    await nhap.submitFilePath()

    const after = previewFileMock.mock.calls.length
    expect(after - before).toBe(1)
    const [paths, sourceLangArg, , destinationArg] = previewFileMock.mock.calls.at(-1) ?? []
    expect(paths).toEqual(['/tmp/mot-tep.txt'])
    expect(sourceLangArg).toBe('en')
    expect(destinationArg).toBe('w-1')
  })
})

describe('libraryImport.ts::submitPastedUrls — đích đã chọn đi trọn tới startUrlImport (mục B11)', () => {
  it('đích là một Tác phẩm đã có: nhận effectiveSourceLang CỦA ĐÍCH (không phải ô gõ tay), work_id đúng, đúng MỘT lần', async () => {
    const nhap = await import('../../src/modes/libraryImport')
    startUrlMock.mockResolvedValue({ batch: null, error: null })

    const before = startUrlMock.mock.calls.length
    nhap.destinationWorksHaveLoaded.value = true
    nhap.destinationWorks.value = [workRow({ source_lang: 'en', name: 'Dich Truoc' })]
    nhap.destinationMode.value = 'existing'
    nhap.destinationWorkId.value = 'w-1'
    nhap.sourceLang.value = 'zh' // ô gõ tay khác hẳn đích -- một hồi quy đọc nhầm ô này sẽ lộ ở đây
    nhap.pastedUrls.value = 'https://example.com/1'

    await nhap.submitPastedUrls()

    const after = startUrlMock.mock.calls.length
    expect(after - before).toBe(1)
    const [urls, sourceLangArg, destinationArg] = startUrlMock.mock.calls.at(-1) ?? []
    expect(urls).toEqual(['https://example.com/1'])
    expect(sourceLangArg).toBe('en')
    expect(destinationArg).toBe('w-1')
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// ImportPreviewOverlay.vue — nhóm Tác phẩm nói rõ tạo mới hay thêm vào Tác phẩm đã có
// ═════════════════════════════════════════════════════════════════════════════════

describe('ImportPreviewOverlay.vue — nhóm Tác phẩm đọc đúng đích', () => {
  it('đích Tác phẩm mới: nhãn "Tạo mới" và tên sửa được', async () => {
    const state = await import('../../src/importPreviewState')
    const { default: ImportPreviewOverlay } = await import('../../src/ImportPreviewOverlay.vue')
    previewTextMock.mockResolvedValue({ preview: minimalPreview(), error: null })

    await state.openImportPreviewFromText('Ten Moi', 'zh', '', 'noi dung', null)
    const wrapper = mount(ImportPreviewOverlay)

    expect(wrapper.get('.ip-group-tag').text()).toBe('Tạo mới')
    expect(wrapper.find('[data-ip-work-name]').exists()).toBe(true)

    wrapper.unmount()
    state.resetImportPreview()
  })

  it('đích là một Tác phẩm đã có: nhãn "Đã có", tên là chữ, không có ô nhập nào', async () => {
    const state = await import('../../src/importPreviewState')
    const { default: ImportPreviewOverlay } = await import('../../src/ImportPreviewOverlay.vue')
    previewTextMock.mockResolvedValue({ preview: minimalPreview(), error: null })

    await state.openImportPreviewFromText('Truyen Da Co', 'zh', '', 'noi dung', 'w-1')
    const wrapper = mount(ImportPreviewOverlay)

    const group = wrapper.get('[data-ip-destination]')
    expect(group.get('.ip-group-tag').text()).toBe('Đã có')
    expect(group.get('.ip-name-value').text()).toBe('Truyen Da Co')
    expect(group.findAll('input, textarea, button, summary')).toHaveLength(0)

    wrapper.unmount()
    state.resetImportPreview()
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// Bốn nút nộp giữ nguyên `disabled` khi tên (đã cắt khoảng trắng) rỗng
// ═════════════════════════════════════════════════════════════════════════════════

describe('LibraryMode.vue — ô Tên rỗng không khoá nút chính, tên tự điền', () => {
  let wrapper: ReturnType<typeof mount> | null = null

  afterEach(() => {
    wrapper?.unmount()
    wrapper = null
  })

  it('đích Tác phẩm mới, ô Tên rỗng/toàn khoảng trắng: nút chính KHÔNG khoá, ô Tên hiện tên tự điền theo tab đang chọn', async () => {
    mockInvokeWithWorks([])
    wrapper = await mountImportOverlay()
    await flushPromises()
    await wrapper.vm.$nextTick()
    const nhap = await import('../../src/modes/libraryImport')
    const primary = (): HTMLButtonElement => wrapper!.get('[data-import-preview-open]').element as HTMLButtonElement
    const nameValue = (): string => (wrapper!.get('[data-import-name]').element as HTMLInputElement).value

    await wrapper.get('.import-form textarea').setValue('\n\n  Đệ nhất chương\nnội dung')
    const nameInput = wrapper.get('[data-import-name]')
    await nameInput.setValue('   ')
    expect(primary().disabled).toBe(false)
    expect(nameValue()).toBe('Đệ nhất chương')
    expect(wrapper.find('[data-import-name-hint]').exists()).toBe(true)

    nhap.selectImportTab('files')
    await seedImportFiles(nhap, pickFilesMock, ['/tmp/tuyet-trung.txt', '/tmp/khac.txt'])
    await wrapper.vm.$nextTick()
    expect(primary().disabled).toBe(false)
    expect(nameValue()).toBe('tuyet-trung')

    nhap.aimImportFile('/tmp/tuyet-trung.txt')
    await nhap.removeAimedImportFile()
    await flushPromises()
    await wrapper.vm.$nextTick()
    expect(nameValue()).toBe('khac')

    nhap.selectImportTab('urls')
    nhap.pastedUrls.value = 'https://example.com/1'
    await wrapper.vm.$nextTick()
    expect(primary().disabled).toBe(false)
    expect(nameValue()).toBe('')
    expect(wrapper.get('[data-import-name]').attributes('placeholder')).toBe(
      'Để trống: lấy tiêu đề bài đầu tiên sau khi tải',
    )

    await nameInput.setValue('Tuyết Trung')
    nhap.selectImportTab('files')
    await wrapper.vm.$nextTick()
    expect(nameValue()).toBe('Tuyết Trung')
    expect(nhap.effectiveName.value).toBe('Tuyết Trung')
    expect(wrapper.find('[data-import-name-hint]').exists()).toBe(false)

    await nameInput.setValue('')
    expect(nameValue()).toBe('khac')
    expect(nhap.effectiveName.value).toBe('khac')
  })

  it('Tệp tab, ô Tên không đụng tới: Mod+Enter trên lớp phủ mở màn xem trước với tên là stem của tệp đầu', async () => {
    mockInvokeWithWorks([])
    previewFileMock.mockResolvedValue({ batch: null, error: null })
    wrapper = await mountImportOverlay()
    await flushPromises()
    const commands = await import('../../src/commands')
    const nhap = await import('../../src/modes/libraryImport')
    const state = await import('../../src/importPreviewState')
    commands.installCommands({ submitActiveImportTab: () => void nhap.submitActiveImportTab() } as unknown as CommandDeps)
    nhap.selectImportTab('files')
    await seedImportFiles(nhap, pickFilesMock, ['/tmp/tuyet-trung.txt'])
    await wrapper.vm.$nextTick()

    await wrapper.get('.li-scrim').trigger('keydown', { key: 'Enter', metaKey: true })
    await flushPromises()

    expect(state.importPreviewPendingName.value).toBe('tuyet-trung')
    state.resetImportPreview()
  })

  it('đích là một Tác phẩm đã có: effectiveName kế thừa từ đích (không rỗng) nên nút chính không bị khoá vì lý do Tên', async () => {
    mockInvokeWithWorks([workRow()])
    wrapper = await mountImportOverlay()
    await flushPromises()
    await wrapper.vm.$nextTick()

    const existingRadio = wrapper.get('[data-import-destination] input[value="existing"]')
    await existingRadio.setValue(true)
    await wrapper.vm.$nextTick()
    const picker = wrapper.get('[data-import-destination-picker] [data-dropdown-menu]')
    await pickSelectOption(picker, 'w-1')
    await wrapper.vm.$nextTick()

    await wrapper.get('.import-form textarea').setValue('mot doan van ban')
    await wrapper.vm.$nextTick()

    const textBtn = wrapper.findAll('[data-import-preview-open]')[0]
    expect((textBtn.element as HTMLButtonElement).disabled).toBe(false)
  })
})

// ═════════════════════════════════════════════════════════════════════════════════
// AC — "Given Vietnamese text imported as zh, when the Work is created or appended to, then
// the warning is shown and the write still happens."
// ═════════════════════════════════════════════════════════════════════════════════

describe('StatusBar.vue — cảnh báo sau khi tạo Tác phẩm (`source_lang_mismatch`, ảnh hỏng)', () => {
  let wrapper: ReturnType<typeof mount> | null = null

  afterEach(async () => {
    wrapper?.unmount()
    wrapper = null
    const nhap = await import('../../src/modes/libraryImport')
    nhap.createdWork.value = null
  })

  function created(over: Partial<CreatedWork> = {}): CreatedWork {
    return {
      meta: {
        meta_schema_version: 2,
        work_id: 'w-1',
        name: 'Truyen Tieng Viet',
        source_lang: 'zh',
        genre: '',
        created_at: '2026-09-28T00:00:00.000Z',
        updated_at: '2026-09-28T00:00:00.000Z',
        chapter_count: 1,
      },
      folder: '/tmp/Truyen Tieng Viet.atproj',
      images_saved: 0,
      images_failed: 0,
      source_lang_mismatch: false,
      ...over,
    }
  }

  async function mountStatusBar(): Promise<typeof import('../../src/modes/libraryImport')> {
    mockInvokeWithWorks([])
    const modes = await import('../../src/modes/modeState')
    modes.setMode('library')
    const nhap = await import('../../src/modes/libraryImport')
    const { default: StatusBar } = await import('../../src/StatusBar.vue')
    wrapper = mount(StatusBar)
    await flushPromises()
    return nhap
  }

  it('mismatch === true ⇒ cảnh báo hiện, VÀ câu "đã tạo" vẫn hiện cùng lúc (ghi vẫn xảy ra)', async () => {
    const nhap = await mountStatusBar()
    nhap.createdWork.value = created({ source_lang_mismatch: true })
    await wrapper!.vm.$nextTick()
    expect(wrapper!.get('[data-status-library-mismatch]').text()).not.toBe('')
    expect(wrapper!.get('[data-status-library-created]').text()).toContain('Truyen Tieng Viet')
  })

  it('mismatch === false ⇒ không cảnh báo dù đã tạo', async () => {
    const nhap = await mountStatusBar()
    nhap.createdWork.value = created()
    await wrapper!.vm.$nextTick()
    expect(wrapper!.get('[data-status-library-created]').text()).toContain('Truyen Tieng Viet')
    expect(wrapper!.find('[data-status-library-mismatch]').exists()).toBe(false)
  })

  it('chưa tạo gì (`createdWork === null`) ⇒ không câu nào', async () => {
    await mountStatusBar()
    expect(wrapper!.find('[data-status-library-mismatch]').exists()).toBe(false)
    expect(wrapper!.find('[data-status-library-images-failed]').exists()).toBe(false)
    expect(wrapper!.find('[data-status-library-created]').exists()).toBe(false)
  })

  it('images_failed > 0 ⇒ câu hiện số ảnh, kèm nút mở nhật ký domain', async () => {
    const nhap = await mountStatusBar()
    nhap.createdWork.value = created({ images_saved: 3, images_failed: 2 })
    await wrapper!.vm.$nextTick()
    expect(wrapper!.get('[data-status-library-images-failed]').text()).toContain('2')
    expect(wrapper!.find('[data-status-library-domain-log]').exists()).toBe(true)
  })

  it('images_failed === 0 ⇒ không câu ảnh, không nút', async () => {
    const nhap = await mountStatusBar()
    nhap.createdWork.value = created({ images_saved: 3 })
    await wrapper!.vm.$nextTick()
    expect(wrapper!.find('[data-status-library-images-failed]').exists()).toBe(false)
    expect(wrapper!.find('[data-status-library-domain-log]').exists()).toBe(false)
  })

  it('nhập xong ⇒ sang màn Dịch, hai cảnh báo hiện lần lượt mỗi câu 5 giây rồi tắt', async () => {
    vi.useFakeTimers()
    try {
      const nhap = await mountStatusBar()
      const modes = await import('../../src/modes/modeState')
      nhap.finishImportSubmission(created({ source_lang_mismatch: true, images_failed: 2 }), null)
      await wrapper!.vm.$nextTick()
      expect(modes.currentMode.value).toBe('workspace')
      expect(wrapper!.find('[data-status-import-mismatch]').exists()).toBe(true)
      expect(wrapper!.find('[data-status-import-images-failed]').exists()).toBe(false)

      await vi.advanceTimersByTimeAsync(4999)
      expect(wrapper!.find('[data-status-import-mismatch]').exists()).toBe(true)
      await vi.advanceTimersByTimeAsync(1)
      expect(wrapper!.find('[data-status-import-mismatch]').exists()).toBe(false)
      expect(wrapper!.get('[data-status-import-images-failed]').text()).toContain('2')
      expect(wrapper!.find('[data-status-import-domain-log]').exists()).toBe(true)

      await vi.advanceTimersByTimeAsync(5000)
      expect(wrapper!.find('[data-status-import-mismatch]').exists()).toBe(false)
      expect(wrapper!.find('[data-status-import-images-failed]').exists()).toBe(false)
    } finally {
      const nhap = await import('../../src/modes/libraryImport')
      nhap.resetImportWarnings()
      vi.useRealTimers()
    }
  })

  it('nhập xong không cảnh báo ⇒ sang màn Dịch, thanh trạng thái không có câu cảnh báo nhập', async () => {
    const nhap = await mountStatusBar()
    const modes = await import('../../src/modes/modeState')
    nhap.finishImportSubmission(created(), null)
    await wrapper!.vm.$nextTick()
    expect(modes.currentMode.value).toBe('workspace')
    expect(wrapper!.find('[data-status-import-mismatch]').exists()).toBe(false)
    expect(wrapper!.find('[data-status-import-images-failed]').exists()).toBe(false)
  })

  it('nhập hỏng ⇒ ở lại Thư viện', async () => {
    const nhap = await mountStatusBar()
    const modes = await import('../../src/modes/modeState')
    nhap.finishImportSubmission(null, { code: 'x', message_key: 'error.unknown', params: {} } as never)
    await wrapper!.vm.$nextTick()
    expect(modes.currentMode.value).toBe('library')
  })
})
