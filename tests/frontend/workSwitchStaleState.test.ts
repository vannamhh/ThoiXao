/**
 * Row ids restart at 1 in every `project.db`, so state kept across a Work switch does not fail:
 * it silently names a row of the new Work. Each case dirties state in Work A, switches to Work B
 * through every product path, then checks what the user would act on.
 */
import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { ChapterRow } from '../../src/config/chapter'

const ipc = vi.hoisted(() => ({
  openWork: 'A' as 'A' | 'B' | null,
  updateTerm: vi.fn(),
  lifecycleFails: false,
}))

const ERROR = { code: 'x', message_key: 'err.x', params: {}, retryable: false }
const NEW_WORK = { meta: { work_id: 'w-b', genre: '', name: 'B', chapter_count: 1 } }

vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => {} }))

vi.mock('../../src/config/project', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/project')>()),
  previewImportEncodingFromText: async () => ({
    preview: { confidence: 'self_declared', selected_encoding: 'UTF-8', candidates: [] },
    error: null,
  }),
  confirmImportWithEncoding: async () => {
    ipc.openWork = 'B'
    return { created: NEW_WORK, error: null }
  },
}))

vi.mock('../../src/config/library', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/library')>()),
  openWork: async () => {
    ipc.openWork = 'B'
    return { opened: { ...NEW_WORK, folder: '/tmp/b.atproj', chapter_id: 1 }, error: null }
  },
}))

function chapter(id: number): ChapterRow {
  return {
    chapter_id: id,
    ord: id,
    title: null,
    status: 'not_started',
    segment_count: 1,
    translated_count: 0,
    unconfirmed_count: 0,
    unlinked_count: 0,
    in_translation_count: 1,
    updated_at: '2026-10-01T00:00:00Z',
    origin_author: null,
    origin_site_name: null,
    origin_url: null,
    origin_published_at: null,
  }
}

vi.mock('../../src/config/chapter', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/chapter')>()),
  listChapters: async () => ({ chapters: [chapter(1), chapter(2), chapter(3)], error: null }),
}))

vi.mock('../../src/config/glossary', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/glossary')>()),
  lookupGlossaryTerm: async () => ({
    found: 'entry',
    workTierAvailable: true,
    entry: {
      tier: 'work',
      id: 5,
      source_term: '灵气',
      translation: 'linh khí',
      note: '',
      category: 'other',
      term_origin: 'user',
      created_at: '',
    },
  }),
  updateGlossaryTerm: ipc.updateTerm,
  openGlossaryImportPreview: async () => ({ outcome: 'error', error: ERROR }),
}))

vi.mock('../../src/config/aiconfig', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/aiconfig')>()),
  aiConfigGet: async () => ({
    fields: [
      { field: 'provider', value: ipc.openWork === 'A' ? 'openai' : 'gemini', tier: ipc.openWork === 'A' ? 'work' : 'global' },
    ],
    workTierAvailable: ipc.openWork !== null,
    keyConfigured: true,
    notReady: [],
    ready: true,
    error: null,
  }),
}))

vi.mock('../../src/config/lifecycle', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/lifecycle')>()),
  readWorkLifecycle: async () =>
    ipc.lifecycleFails
      ? { lifecycle: null, error: ERROR }
      : { lifecycle: { status: 'done', status_is_override: true, derived_status: 'translating' }, error: null },
}))

vi.mock('../../src/panels/editorPanelState', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/panels/editorPanelState')>()),
  flushEditorBeforeDiscreteWrite: async () => 'clean' as const,
  flushChapterPositionNow: async () => {},
}))

const SWITCHES = {
  'opening another Work': async () => {
    const chapters = await import('../../src/modes/libraryChapters')
    expect(await chapters.openWorkById('w-b')).toBe(true)
  },
  'importing a new Work': async () => {
    const imp = await import('../../src/modes/libraryImport')
    const preview = await import('../../src/importPreviewState')
    imp.name.value = 'B'
    imp.pastedText.value = 'Cau nguyen van.'
    await imp.submitPastedText()
    const result = await preview.confirmImportPreview()
    imp.finishImportSubmission(result.created, result.error)
    expect(imp.createdWork.value).not.toBeNull()
  },
  'the open Work vanishing': async () => {
    const chapters = await import('../../src/modes/libraryChapters')
    ipc.openWork = null
    await chapters.leaveVanishedWork()
  },
}

const settle = () => new Promise((done) => setTimeout(done, 0))

beforeEach(() => {
  vi.resetModules()
  ipc.openWork = 'A'
  ipc.lifecycleFails = false
  ipc.updateTerm.mockReset()
  ipc.updateTerm.mockResolvedValue({ value: true, error: null })
})

describe.each(Object.entries(SWITCHES))('after %s', (_name, switchWork) => {
  it('a quick-add strip left open cannot overwrite the term with the same id', async () => {
    const strip = await import('../../src/glossaryQuickAddState')
    strip.openGlossaryQuickAdd('灵气')
    await settle()
    expect(strip.quickAddMode.value).toBe('edit')

    await switchWork()

    expect(strip.quickAddIsOpen.value).toBe(false)
    await strip.saveGlossaryQuickAdd()
    expect(ipc.updateTerm).not.toHaveBeenCalled()
  })

  it('the export screen opens on the whole Work and keeps the chosen format', async () => {
    const exp = await import('../../src/exportState')
    await exp.openExport()
    await exp.toggleExportChapter(3)
    await exp.selectExportSingleChapter(2)
    await exp.setExportScopeKind('chapters')
    exp.setExportFormat('plain_text')
    exp.closeExport()
    expect(exp.exportSelectedChapterIds.value).toEqual([3])

    await switchWork()
    await exp.openExport()

    expect(exp.exportScopeKind.value).toBe('work')
    expect(exp.exportSelectedChapterIds.value).toEqual([])
    expect(exp.exportSingleChapterId.value).toBe(1)
    expect(exp.exportFormat.value).toBe('plain_text')
  })

  it('the AI panel stops showing the overrides of the previous Work', async () => {
    const ai = await import('../../src/aiConfigState')
    await ai.refreshAiConfigReadiness()
    expect(ai.aiConfigWorkOverrides.value).toEqual(['provider'])

    await switchWork()
    await settle()

    expect(ai.aiConfigWorkOverrides.value).toEqual([])
    expect(ai.aiConfigReadinessWorkIsOpen.value).toBe(ipc.openWork !== null)
  })

  it('a failed status read does not leave the status of the previous Work', async () => {
    const works = await import('../../src/modes/libraryWorks')
    await works.loadOpenWorkLifecycle()
    expect(works.openWorkLifecycleLoaded.value).toBe(true)

    await switchWork()
    ipc.lifecycleFails = true
    await works.loadOpenWorkLifecycle()

    expect(works.openWorkLifecycleLoaded.value).toBe(false)
    expect(works.openWorkLifecycleStatus.value).toBeNull()
  })

  it('no Glossary, TM or prompt screen opened for the previous Work stays open', async () => {
    const harvest = await import('../../src/glossaryHarvestState')
    const manage = await import('../../src/glossaryManageState')
    const glossaryImport = await import('../../src/glossaryImportState')
    const tmImport = await import('../../src/tmImportState')
    const promptImport = await import('../../src/promptSetImportState')
    await Promise.all([harvest.openGlossaryHarvest(), manage.openGlossaryManage()])
    await glossaryImport.openGlossaryImportPreviewOverlay('work')
    await tmImport.openTmImportPreviewOverlay('global')
    await promptImport.openPromptImportPreviewOverlay()
    const open = () => ({
      harvest: harvest.harvestOverlayIsOpen.value,
      manage: manage.manageOverlayIsOpen.value,
      glossaryImport: glossaryImport.importOverlayIsOpen.value,
      tmImport: tmImport.tmImportOverlayIsOpen.value,
      promptImport: promptImport.promptImportOverlayIsOpen.value,
    })
    expect(Object.values(open())).toEqual([true, true, true, true, true])

    await switchWork()

    expect(Object.values(open())).toEqual([false, false, false, false, false])
  })
})
