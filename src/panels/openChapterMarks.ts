/**
 * The open Chapter as the Glossary marks need it, and the one refresh every caller shares.
 * Separate from `glossaryMarksState.ts`, which `editorPanelState.ts` imports: reading the
 * editor from there would close an import cycle.
 */
import { watch } from 'vue'
import type { ChapterSegment } from '../config/segment'
import { dictSourcesRevision } from './dictSourcesState'
import { editorChapterId, editorSegments } from './editorPanelState'
import { refreshGlossaryMarks } from './glossaryMarksState'
import { sourceChapter } from './sourcePanelState'

export type SettledChapter = {
  chapterId: number
  segments: readonly ChapterSegment[]
  sourceLang: string
}

/** `null` while no Chapter is open, or while the grid and the source panel still hold different ones. */
export function settledOpenChapter(): SettledChapter | null {
  const chapterId = editorChapterId.value
  const chapter = sourceChapter.value
  if (chapterId === null || chapter === null || chapterId !== chapter.chapter_id) return null
  return { chapterId, segments: editorSegments.value, sourceLang: chapter.source_lang }
}

export function refreshOpenChapterMarks(): void {
  const open = settledOpenChapter()
  if (open === null) return
  void refreshGlossaryMarks(open.chapterId, open.segments, open.sourceLang)
}

watch(dictSourcesRevision, refreshOpenChapterMarks)
