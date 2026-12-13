/**
 * `config/project.ts::{isBilingualImportEncodingPreview, previewBilingualImportFromFile}` — bộ
 * phân giải hình dạng dây THẬT của lượt xem trước song ngữ (Story 6.16, FR115; trường
 * `chapters` mới của Story 6.16b).
 *
 * ─────────────────────────────────────────────────────────────────────────────
 * 🔴 VÌ SAO TỆP NÀY TỒN TẠI — spec 6.16b §Code Map "Tests that move"
 * ─────────────────────────────────────────────────────────────────────────────
 * `tests/frontend/importPreviewBilingual.test.ts` `vi.mock('../../src/config/project', …)`
 * TRỌN ba hàm gọi Rust (`previewBilingualImportFromFile`/`rebuildBilingualImportPreview`/
 * `confirmBilingualImport`) — `isBilingualImportEncodingPreview` (sống BÊN TRONG
 * `previewBilingualImportFromFile`) vì thế CHƯA TỪNG chạy thật trong bộ test, khác hẳn song
 * sinh đơn ngữ của nó (`importPreviewEncodingWireShape.test.ts`, 24 ca không mock adapter). Một
 * payload sai hình dạng (Rust đổi `rename_all`, hoặc một trường `Option` mới thiếu vế `null`
 * trong guard) đi lọt HOÀN TOÀN mà không cổng nào thấy.
 *
 * Mock `@tauri-apps/api/core` trực tiếp — KHÔNG mock `src/config/project` — để
 * `isBilingualImportEncodingPreview`/`previewBilingualImportFromFile` chạy THẬT.
 */
import { beforeEach, describe, expect, it, vi } from 'vitest'

const mockInvoke = vi.fn()
vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => mockInvoke(...args) }))

/** Bốn trường xuất xứ RỖNG — hình dạng THẬT của `commands::project::ChapterOriginWire`
 * (Story 6.15), cùng stub `importPreviewEncodingWireShape.test.ts::originStub` dùng cho đường
 * đơn ngữ. */
function originStub(): Record<string, unknown> {
  return {
    author: null,
    site_name: null,
    url: null,
    published_at: null,
    author_confirmed: false,
    site_name_confirmed: false,
    url_confirmed: false,
    published_at_confirmed: false,
  }
}

/** Khối tách Chương tối giản, một Chương duy nhất — hình dạng THẬT của
 * `commands::project::ChapterSplitPreviewWire` (Story 6.6/6.10), TÁI DÙNG nguyên trên đường
 * song ngữ (Story 6.16b) qua `BilingualEncodingCandidateWire.chapters`. */
function chaptersFor(title: string): Record<string, unknown> {
  return {
    chapter_count: 1,
    chapters: [
      {
        ord: 1,
        title,
        length: title.length,
        cleanup_match_count: 0,
        joined_line_count_in_chapter: null,
        needs_review: false,
        review_causes: [],
        chapter_origin: originStub(),
        source_file: null,
      },
    ],
    broken_item_count: 0,
    needs_review_count: 0,
    clean_count: 1,
    any_signal_participated: false,
    already_chaptered: false,
  }
}

/** Một ứng viên hợp lệ — hình dạng THẬT của `commands::project::BilingualEncodingCandidateWire`. */
function candidateFor(label: string, preview: string | null): Record<string, unknown> {
  return {
    label,
    encoding: label,
    preview,
    row_count: preview === null ? 0 : 1,
    chapter_count: preview === null ? 0 : 1,
    pair_count: 0,
    skipped_target_sentence_count: 0,
    mismatches: [],
    rows: [],
    chapters: preview === null ? null : chaptersFor(preview),
  }
}

/** Payload dây HỢP LỆ — hình dạng THẬT mà `commands::project::BilingualImportEncodingPreview`
 * trả về (`serde::Serialize` KHÔNG `rename_all`). */
function validWirePreview(): Record<string, unknown> {
  return {
    confidence: 'high',
    selected_encoding: 'UTF-8',
    candidates: [candidateFor('UTF-16', null), candidateFor('UTF-8', 'a,b')],
    sample_rows: [['a', 'b']],
    row_count: 1,
    column_count: 2,
    source_tables: [],
    table_index: null,
    table_choice_required: false,
  }
}

beforeEach(() => {
  vi.resetModules()
  mockInvoke.mockReset()
})

describe('previewBilingualImportFromFile — hình dạng dây THẬT (không mock adapter)', () => {
  it('gửi `destination` đúng khóa: id Tác phẩm hoặc null', async () => {
    mockInvoke.mockResolvedValue(validWirePreview())
    const { previewBilingualImportFromFile } = await import('../../src/config/project')
    await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null, 'w-9')
    expect(mockInvoke.mock.calls[0][1]).toMatchObject({ destination: 'w-9' })
    mockInvoke.mockClear()
    await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)
    expect(mockInvoke.mock.calls[0][1]).toMatchObject({ destination: null })
  })

  it('payload snake_case hợp lệ đi qua isBilingualImportEncodingPreview thật, không bị bác', async () => {
    mockInvoke.mockResolvedValue(validWirePreview())
    const { previewBilingualImportFromFile } = await import('../../src/config/project')

    const result = await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)

    expect(result.error).toBeNull()
    expect(result.preview).not.toBeNull()
    expect(result.preview?.selected_encoding).toBe('UTF-8')
    expect(result.preview?.candidates).toHaveLength(2)
    expect(result.preview?.candidates[0]?.chapters).toBeNull()
    expect(result.preview?.candidates[1]?.chapters?.chapter_count).toBe(1)
  })

  // Đối chứng: nếu Rust đổi sang camelCase (`#[serde(rename_all = "camelCase")]`), payload
  // thật sẽ có hình dạng NÀY — ca này chứng minh guard THẬT SỰ bác nó, không lặng lẽ chấp nhận.
  it('payload camelCase (mô phỏng một lượt Rust đổi rename_all) BỊ BÁC, không đi lọt', async () => {
    mockInvoke.mockResolvedValue({ confidence: 'high', selectedEncoding: 'UTF-8', candidates: [] })
    const { previewBilingualImportFromFile } = await import('../../src/config/project')

    const result = await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)

    expect(result.preview).toBeNull()
    expect(result.error).not.toBeNull()
    expect(result.error?.message_key).toBe('err.unknown')
  })

  // Payload thiếu hẳn `row_count` (trường bắt buộc cấp cao nhất) làm CẢ payload bị bác.
  it('payload thiếu trường cấp cao nhất (`row_count` vắng mặt) làm CẢ payload bị bác', async () => {
    const payload = validWirePreview()
    delete payload.row_count
    mockInvoke.mockResolvedValue(payload)
    const { previewBilingualImportFromFile } = await import('../../src/config/project')

    const result = await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)

    expect(result.preview).toBeNull()
    expect(result.error).not.toBeNull()
  })

  // Một phần tử `candidates` thiếu trường (`encoding` vắng mặt) phải bác CẢ payload, không lọt
  // qua thành `undefined` hiện lên dải — cùng khuôn `importPreviewEncodingWireShape.test.ts`.
  it('một phần tử `candidates` thiếu trường (`encoding` vắng mặt) làm CẢ payload bị bác', async () => {
    mockInvoke.mockResolvedValue({
      confidence: 'high',
      selected_encoding: 'UTF-8',
      candidates: [{ label: 'UTF-8', preview: null }],
      sample_rows: [],
      row_count: 0,
      column_count: 0,
    })
    const { previewBilingualImportFromFile } = await import('../../src/config/project')

    const result = await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)

    expect(result.preview).toBeNull()
    expect(result.error).not.toBeNull()
  })

  // **THÊM (Story 6.16b)** — `candidates[].chapters` VẮNG MẶT (thiếu trường hẳn, không phải
  // `null`) phải bác CẢ payload — đúng lý lẽ ghi ở `isBilingualEncodingCandidateWire`: một
  // backend cũ chưa nâng cấp trả object thiếu trường này lọt qua sẽ làm `.vue` đọc
  // `candidate.chapters.chapter_count` trên `undefined` rồi vỡ trắng màn hình.
  it('candidates[].chapters VẮNG MẶT (thiếu trường, không phải null) làm CẢ payload bị bác', async () => {
    mockInvoke.mockResolvedValue({
      confidence: 'high',
      selected_encoding: 'UTF-8',
      candidates: [
        {
          label: 'UTF-8',
          encoding: 'UTF-8',
          preview: 'a,b',
          row_count: 1,
          chapter_count: 1,
          pair_count: 0,
          skipped_target_sentence_count: 0,
          mismatches: [],
          rows: [],
          // thieu `chapters` han
        },
      ],
      sample_rows: [['a', 'b']],
      row_count: 1,
      column_count: 2,
    })
    const { previewBilingualImportFromFile } = await import('../../src/config/project')

    const result = await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)

    expect(result.preview).toBeNull()
    expect(result.error).not.toBeNull()
  })

  // **THÊM (Story 6.16b)** — `candidates[].chapters` mang một object THIẾU trường con
  // (`any_signal_participated` vắng mặt) cũng phải bác CẢ payload — cùng lý lẽ, một tầng sâu
  // hơn, tái dùng ĐÚNG `isChapterSplitPreviewWire` mà đường đơn ngữ đã canh.
  it('candidates[].chapters THIẾU trường con (`any_signal_participated` vắng mặt) làm CẢ payload bị bác', async () => {
    const badChapters = chaptersFor('a,b')
    delete badChapters.any_signal_participated
    mockInvoke.mockResolvedValue({
      confidence: 'high',
      selected_encoding: 'UTF-8',
      candidates: [
        {
          label: 'UTF-8',
          encoding: 'UTF-8',
          preview: 'a,b',
          row_count: 1,
          chapter_count: 1,
          pair_count: 0,
          skipped_target_sentence_count: 0,
          mismatches: [],
          rows: [],
          chapters: badChapters,
        },
      ],
      sample_rows: [['a', 'b']],
      row_count: 1,
      column_count: 2,
    })
    const { previewBilingualImportFromFile } = await import('../../src/config/project')

    const result = await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)

    expect(result.preview).toBeNull()
    expect(result.error).not.toBeNull()
  })

  it('candidates[].chapters THIẾU trường con (`already_chaptered` vắng mặt) làm CẢ payload bị bác', async () => {
    const badChapters = chaptersFor('a,b')
    delete badChapters.already_chaptered
    mockInvoke.mockResolvedValue({
      confidence: 'high',
      selected_encoding: 'UTF-8',
      candidates: [
        {
          label: 'UTF-8',
          encoding: 'UTF-8',
          preview: 'a,b',
          row_count: 1,
          chapter_count: 1,
          pair_count: 0,
          skipped_target_sentence_count: 0,
          mismatches: [],
          rows: [],
          chapters: badChapters,
        },
      ],
      sample_rows: [['a', 'b']],
      row_count: 1,
      column_count: 2,
    })
    const { previewBilingualImportFromFile } = await import('../../src/config/project')

    const result = await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)

    expect(result.preview).toBeNull()
    expect(result.error).not.toBeNull()
  })

  it('candidates[].rows VẮNG MẶT hoặc có trạng thái lạ làm CẢ payload bị bác', async () => {
    const { previewBilingualImportFromFile } = await import('../../src/config/project')
    const missing = validWirePreview()
    delete (missing.candidates as Record<string, unknown>[])[1].rows
    mockInvoke.mockResolvedValue(missing)
    expect((await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)).preview).toBeNull()

    const odd = validWirePreview()
    ;(odd.candidates as Record<string, unknown>[])[1].rows = [
      { chapter_index: 0, row_number: 1, status: 'weird', pairs: [] },
    ]
    mockInvoke.mockResolvedValue(odd)
    expect((await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)).preview).toBeNull()
  })

  it('candidates[].rows hợp lệ đi qua guard thật', async () => {
    const payload = validWirePreview()
    ;(payload.candidates as Record<string, unknown>[])[1].rows = [
      { chapter_index: 0, row_number: 1, status: 'paired', pairs: [{ source: 'a', target: 'b' }] },
      { chapter_index: 0, row_number: 2, status: 'mismatch', pairs: [] },
    ]
    mockInvoke.mockResolvedValue(payload)
    const { previewBilingualImportFromFile } = await import('../../src/config/project')
    const result = await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)
    expect(result.preview?.candidates[1]?.rows).toHaveLength(2)
  })

  it('gửi đúng camelCase args cho invoke, `chapterPattern: null` không bị đúc thành object rỗng', async () => {
    mockInvoke.mockResolvedValue(validWirePreview())
    const { previewBilingualImportFromFile } = await import('../../src/config/project')

    await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, true, 1)

    expect(mockInvoke).toHaveBeenCalledWith('preview_bilingual_import_from_file', {
      path: '/tmp/a.csv',
      sourceLang: 'en',
      chapterPattern: null,
      sourceColumn: 0,
      targetColumn: 1,
      hasHeader: true,
      destination: null,
      tableIndex: 1,
      paragraphBlocks: true,
    })
  })

  it('bảng .docx: source_tables, table_index và table_choice_required đi qua guard thật', async () => {
    mockInvoke.mockResolvedValue({
      ...validWirePreview(),
      source_tables: [
        { index: 0, row_count: 3, column_count: 2, first_row: ['a', 'b'] },
        { index: 1, row_count: 5, column_count: 3, first_row: ['x', 'y', 'z'] },
      ],
      table_index: null,
      table_choice_required: true,
    })
    const { previewBilingualImportFromFile } = await import('../../src/config/project')

    const result = await previewBilingualImportFromFile('/tmp/a.docx', 'en', null, 0, 1, false, null)

    expect(result.error).toBeNull()
    expect(result.preview?.source_tables).toHaveLength(2)
    expect(result.preview?.table_choice_required).toBe(true)
    expect(mockInvoke.mock.calls[0][1]).toMatchObject({ tableIndex: null })
  })

  it.each(['source_tables', 'table_index', 'table_choice_required'])(
    'payload thiếu `%s` (backend cũ) bị bác',
    async (field) => {
      const payload = validWirePreview()
      delete payload[field]
      mockInvoke.mockResolvedValue(payload)
      const { previewBilingualImportFromFile } = await import('../../src/config/project')

      const result = await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)

      expect(result.preview).toBeNull()
      expect(result.error?.message_key).toBe('err.unknown')
    },
  )

  it('một bảng trong source_tables thiếu `first_row` làm cả payload bị bác', async () => {
    mockInvoke.mockResolvedValue({
      ...validWirePreview(),
      source_tables: [{ index: 0, row_count: 3, column_count: 2 }],
    })
    const { previewBilingualImportFromFile } = await import('../../src/config/project')

    const result = await previewBilingualImportFromFile('/tmp/a.docx', 'en', null, 0, 1, false, null)

    expect(result.preview).toBeNull()
  })

  it('rebuild và confirm không gửi `destination` (Rust đọc đích đã cất lúc mở)', async () => {
    mockInvoke.mockResolvedValue(validWirePreview())
    const { rebuildBilingualImportPreview, confirmBilingualImport } = await import('../../src/config/project')

    await rebuildBilingualImportPreview('en', null, 0, 1, false, [], null, true)
    await confirmBilingualImport('Ten', 'en', '', 'UTF-8', null, 0, 1, false, [], null)

    expect(mockInvoke.mock.calls[0][1]).not.toHaveProperty('destination')
    expect(mockInvoke.mock.calls[1][1]).not.toHaveProperty('destination')
  })

  it('rebuild và confirm gửi tableIndex', async () => {
    mockInvoke.mockResolvedValue(validWirePreview())
    const { rebuildBilingualImportPreview, confirmBilingualImport } = await import('../../src/config/project')

    await rebuildBilingualImportPreview('en', null, 0, 1, false, [], 2, true)
    await confirmBilingualImport('Ten', 'en', '', 'UTF-8', null, 0, 1, false, [], 2)

    expect(mockInvoke.mock.calls[0][1]).toMatchObject({ tableIndex: 2 })
    expect(mockInvoke.mock.calls[1][1]).toMatchObject({ tableIndex: 2 })
  })

  it('mở, dựng lại và xác nhận đều gửi paragraphBlocks, mặc định là khối đoạn', async () => {
    mockInvoke.mockResolvedValue(validWirePreview())
    const { previewBilingualImportFromFile, rebuildBilingualImportPreview, confirmBilingualImport } = await import(
      '../../src/config/project'
    )

    await previewBilingualImportFromFile('/tmp/a.csv', 'en', null, 0, 1, false, null)
    await rebuildBilingualImportPreview('en', null, 0, 1, false, [], null, false)
    await confirmBilingualImport('Ten', 'en', '', 'UTF-8', null, 0, 1, false, [], null)
    await confirmBilingualImport('Ten', 'en', '', 'UTF-8', null, 0, 1, false, [], null, false, false)

    expect(mockInvoke.mock.calls[0][1]).toMatchObject({ paragraphBlocks: true })
    expect(mockInvoke.mock.calls[1][1]).toMatchObject({ paragraphBlocks: false })
    expect(mockInvoke.mock.calls[2][1]).toMatchObject({ paragraphBlocks: true })
    expect(mockInvoke.mock.calls[3][1]).toMatchObject({ paragraphBlocks: false })
  })

  it('hai lệnh docx gửi paragraphBlocks', async () => {
    mockInvoke.mockResolvedValue(null)
    const { previewDocxImport, switchDocxImportShape } = await import('../../src/config/project')

    await previewDocxImport('/tmp/a.docx', 'en', null, null)
    await switchDocxImportShape('bilingual', 'en', null)

    expect(mockInvoke.mock.calls[0][1]).toMatchObject({ paragraphBlocks: true })
    expect(mockInvoke.mock.calls[1][1]).toMatchObject({ paragraphBlocks: true })
  })
})

describe('bilingualImportPreviewState — đơn vị khối đoạn đi suốt mở, dựng lại, xác nhận', () => {
  it('mặc định là khối đoạn, chuyển sang Tách câu dựng lại với false rồi xác nhận với false', async () => {
    mockInvoke.mockResolvedValue(validWirePreview())
    const state = await import('../../src/bilingualImportPreviewState')

    await state.openBilingualImportPreview('Ten', 'en', '', '/tmp/a.csv')
    expect(state.bilingualImportPreviewParagraphBlocks.value).toBe(true)
    expect(mockInvoke.mock.calls[0][1]).toMatchObject({ paragraphBlocks: true })

    await state.setBilingualParagraphBlocks(false)
    expect(state.bilingualImportPreviewParagraphBlocks.value).toBe(false)
    expect(mockInvoke.mock.calls[1][1]).toMatchObject({ paragraphBlocks: false })

    mockInvoke.mockResolvedValueOnce(null)
    await state.confirmBilingualImportPreview()
    const confirmCall = mockInvoke.mock.calls[2]
    expect(confirmCall[0]).toBe('confirm_bilingual_import')
    expect(confirmCall[1]).toMatchObject({ paragraphBlocks: false })
  })

  it('mỗi lần mở mới đặt lại về khối đoạn', async () => {
    mockInvoke.mockResolvedValue(validWirePreview())
    const state = await import('../../src/bilingualImportPreviewState')

    await state.openBilingualImportPreview('Ten', 'en', '', '/tmp/a.csv')
    await state.setBilingualParagraphBlocks(false)
    state.resetBilingualImportPreview()
    await state.openBilingualImportPreview('Ten', 'en', '', '/tmp/a.csv')

    expect(state.bilingualImportPreviewParagraphBlocks.value).toBe(true)
  })
})

