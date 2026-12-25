/** The real flush path and the real `proofreadState`; mocks sit at the IPC edge only. */
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { readFixture } from './support/segmentFixture'
import type { ProofreadEventWire } from '../../src/config/proofread'

const TYPED = 'Hắn dẩy cửa bước ra.'

vi.mock('../../src/config/segment', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/segment')>()),
  readOpenChapterSegments: readFixture,
  saveSegmentTargets: (chapterId: number, edits: readonly unknown[]) =>
    Promise.resolve({ outcome: { chapter_id: chapterId, saved: edits.length, draft_ids: [] }, error: null }),
}))

vi.mock('../../src/config/proofread', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/proofread')>()),
  runProofreadSegments: (_ids: readonly number[], onEvent: (event: ProofreadEventWire) => void) => {
    const findings = [{ kind: 'spelling' as const, start: 4, end: 7, explanation: '', suggestion: 'đẩy' }]
    onEvent({ kind: 'batch', usage: null, segments: [{ segment_id: 11, scanned_text: TYPED, findings, unlocated: 0, ambiguous: 0 }] })
    return Promise.resolve({ value: { state: 'done', not_scanned: 0, filtered: 0, blocked: [], scan_id: 1 }, error: null })
  },
}))

beforeEach(() => {
  vi.resetModules()
})

describe('a finding in a sentence typed and saved in this session', () => {
  it('shows in the strip and is reached from another sentence', async () => {
    const editor = await import('../../src/panels/editorPanelState')
    const proofread = await import('../../src/proofreadState')
    await editor.ensureSegmentsLoaded()
    editor.moveEditorCaretTo(11)
    editor.noteEditorEdit(11, TYPED)
    await proofread.runProofread([11, 12])

    expect(proofread.proofreadCurrent.value).toMatchObject({ segmentId: 11, scannedText: TYPED })
    expect(proofread.proofreadMarkPositions()).toEqual([{ segmentId: 11, index: 0, start: 4, end: 7 }])

    editor.moveEditorCaretTo(12)
    proofread.prevProofreadFinding()
    expect(editor.editorCaretSegmentId.value).toBe(11)

    editor.noteEditorEdit(11, `${TYPED} Rồi thôi.`)
    expect(proofread.proofreadMarkPositions()).toEqual([])
  })

  it('leaves the strip when a write that is not typing replaces the text', async () => {
    const editor = await import('../../src/panels/editorPanelState')
    const proofread = await import('../../src/proofreadState')
    await editor.ensureSegmentsLoaded()
    editor.moveEditorCaretTo(11)
    editor.noteEditorEdit(11, TYPED)
    await proofread.runProofread([11, 12])
    await editor.flushEditorNow()
    expect(proofread.proofreadCurrent.value).not.toBeNull()

    editor.replaceEditorSegment(11, { target_text: 'Bản khôi phục.' })
    expect(proofread.proofreadCurrent.value).toBeNull()
  })
})
