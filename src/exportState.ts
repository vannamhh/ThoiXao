/**
 * State of the export screen (FR89): which Chapters go out, the counts Rust computed for that
 * scope, and the export run. Counting is Rust's; this file only holds UI state. Do NOT
 * import this file from `src/commands/index.ts`; handlers are injected through `CommandDeps`
 * (`exportCommandDeps.ts`).
 */
import { readonly, ref } from 'vue'
import type { DeepReadonly, Ref } from 'vue'
import { listChapters } from './config/chapter'
import type { ChapterRow } from './config/chapter'
import {
  exportChooseFile,
  exportDocxOneBlock,
  exportDocxTwoColumn,
  exportPreview,
  exportScopeSummary,
  exportText,
} from './config/export'
import { translatorNameGet } from './config/attribution'
import type {
  ExportImageMode,
  ExportOptions,
  ExportPreview,
  ExportPreviewFormat,
  ExportRunResult,
  ExportScope,
  ExportScopeCounts,
  ExportedFile,
} from './config/export'
import type { IpcError } from './i18n'

export type ExportFormat = 'docx_two_column' | 'docx_one_block' | 'markdown' | 'plain_text'

export function exportFormatIsForPublishing(value: ExportFormat): boolean {
  return value === 'docx_one_block' || value === 'markdown' || value === 'plain_text'
}
export type ExportRunStatus = 'idle' | 'running' | 'done' | 'error' | 'ipc_unavailable'
export type ExportScopeKind = 'chapter' | 'chapters' | 'work'
export type ExportLoadStatus = 'unknown' | 'ipc_unavailable' | 'error' | 'loaded'
export type ExportCountsStatus = 'unknown' | 'none_selected' | 'ipc_unavailable' | 'error' | 'loaded'

const overlayOpen = ref(false)
const loadStatus = ref<ExportLoadStatus>('unknown')
const loadError = ref<IpcError | null>(null)
const chapters = ref<ChapterRow[]>([])
const scopeKind = ref<ExportScopeKind>('work')
const singleChapterId = ref<number | null>(null)
const selectedChapterIds = ref<number[]>([])
const counts = ref<ExportScopeCounts | null>(null)
const countsStatus = ref<ExportCountsStatus>('unknown')
const countsError = ref<IpcError | null>(null)
const destinationError = ref<IpcError | null>(null)
const destinationUnavailable = ref(false)
const choosingDestination = ref(false)
const format = ref<ExportFormat>('docx_two_column')
const imageMode = ref<ExportImageMode>('file')
const attribution = ref(false)
const numberSegments = ref(false)
const glossaryAppendix = ref(false)
const markUnconfirmed = ref(false)
const curlyQuotes = ref(true)
const preview = ref<ExportPreview | null>(null)
const previewError = ref<IpcError | null>(null)
const previewLoading = ref(false)
let previewSequence = 0
const translatorName = ref<string | null>(null)
const translatorNameError = ref<IpcError | null>(null)
const runStatus = ref<ExportRunStatus>('idle')
const runResult = ref<ExportedFile | null>(null)
const runError = ref<IpcError | null>(null)
let sequence = 0
let runSequence = 0
let pickerSequence = 0
let scopeToRestoreOnClose: { kind: ExportScopeKind; chapterId: number | null } | null = null

export const exportOverlayIsOpen: DeepReadonly<Ref<boolean>> = readonly(overlayOpen)
export const exportLoadStatus: DeepReadonly<Ref<ExportLoadStatus>> = readonly(loadStatus)
export const exportLoadError: DeepReadonly<Ref<IpcError | null>> = readonly(loadError)
export const exportChapters: DeepReadonly<Ref<ChapterRow[]>> = readonly(chapters)
export const exportScopeKind: DeepReadonly<Ref<ExportScopeKind>> = readonly(scopeKind)
export const exportSingleChapterId: DeepReadonly<Ref<number | null>> = readonly(singleChapterId)
export const exportSelectedChapterIds: DeepReadonly<Ref<number[]>> = readonly(selectedChapterIds)
export const exportCounts: DeepReadonly<Ref<ExportScopeCounts | null>> = readonly(counts)
export const exportCountsStatus: DeepReadonly<Ref<ExportCountsStatus>> = readonly(countsStatus)
export const exportCountsError: DeepReadonly<Ref<IpcError | null>> = readonly(countsError)
export const exportDestinationError: DeepReadonly<Ref<IpcError | null>> = readonly(destinationError)
export const exportDestinationUnavailable: DeepReadonly<Ref<boolean>> = readonly(destinationUnavailable)
export const exportChoosingDestination: DeepReadonly<Ref<boolean>> = readonly(choosingDestination)
export const exportFormat: DeepReadonly<Ref<ExportFormat>> = readonly(format)
export const exportImageMode: DeepReadonly<Ref<ExportImageMode>> = readonly(imageMode)
export const exportAttribution: DeepReadonly<Ref<boolean>> = readonly(attribution)
export const exportNumberSegments: DeepReadonly<Ref<boolean>> = readonly(numberSegments)
export const exportGlossaryAppendix: DeepReadonly<Ref<boolean>> = readonly(glossaryAppendix)
export const exportMarkUnconfirmed: DeepReadonly<Ref<boolean>> = readonly(markUnconfirmed)
export const exportCurlyQuotes: DeepReadonly<Ref<boolean>> = readonly(curlyQuotes)
export const exportPreviewData: DeepReadonly<Ref<ExportPreview | null>> = readonly(preview)
export const exportPreviewError: DeepReadonly<Ref<IpcError | null>> = readonly(previewError)
export const exportPreviewLoading: DeepReadonly<Ref<boolean>> = readonly(previewLoading)
export const exportTranslatorName: DeepReadonly<Ref<string | null>> = readonly(translatorName)
export const exportTranslatorNameError: DeepReadonly<Ref<IpcError | null>> = readonly(translatorNameError)
export const exportRunStatus: DeepReadonly<Ref<ExportRunStatus>> = readonly(runStatus)
export const exportRunResult: DeepReadonly<Ref<ExportedFile | null>> = readonly(runResult)
export const exportRunError: DeepReadonly<Ref<IpcError | null>> = readonly(runError)

function clearRun(): void {
  runSequence += 1
  runStatus.value = 'idle'
  runResult.value = null
  runError.value = null
}

/** The mark is a two-column-only option (FR121); other formats never send it. */
export function exportMarkAvailable(): boolean {
  return format.value === 'docx_two_column'
}

/** Curling is for the two publishing copies; the review copies are re-imported and compared with the stored text. */
export function exportCurlyQuotesAvailable(): boolean {
  return format.value === 'docx_one_block' || format.value === 'plain_text'
}

/** Numbering and mark make the file un-reimportable; the appendix does not. */
export function exportNotReimportable(): boolean {
  return numberSegments.value || (exportMarkAvailable() && markUnconfirmed.value)
}

/** `false` only once a preview says the Glossary has no confirmed term; unknown keeps the switch usable. */
export function exportAppendixAvailable(): boolean {
  return preview.value === null || preview.value.appendix_term_count > 0
}

export function currentExportOptions(): ExportOptions {
  return {
    number_segments: numberSegments.value,
    glossary_appendix: exportAppendixAvailable() && glossaryAppendix.value,
    mark_unconfirmed: exportMarkAvailable() && markUnconfirmed.value,
    curly_quotes: exportCurlyQuotesAvailable() && curlyQuotes.value,
  }
}

function previewFormatOf(chosen: ExportFormat): ExportPreviewFormat {
  return chosen === 'plain_text' ? 'plain' : chosen
}

/** Rebuilds the preview from Rust; a reply that arrives after a newer request is dropped. */
export async function refreshExportPreview(): Promise<void> {
  previewSequence += 1
  const mine = previewSequence
  const scope = currentExportScope()
  if (scope === null) {
    preview.value = null
    previewError.value = null
    previewLoading.value = false
    return
  }
  previewLoading.value = true
  const result = await exportPreview(scope, previewFormatOf(format.value), currentExportOptions(), attribution.value)
  if (mine !== previewSequence) return
  previewLoading.value = false
  preview.value = result.preview
  previewError.value = result.error
}

/** Link mode needs at least one image in scope that carries a source URL. */
export function exportLinkUsable(): boolean {
  const c = counts.value
  return c !== null && c.image_count - c.missing_link_images.length > 0
}

/** First Chapter of the scope (list order); source of the attribution fields shown on the screen. */
export function exportFirstScopeChapter(): ChapterRow | null {
  const all = chapters.value
  if (scopeKind.value === 'work') return all[0] ?? null
  if (scopeKind.value === 'chapter') return all.find((c) => c.chapter_id === singleChapterId.value) ?? null
  return all.find((c) => selectedChapterIds.value.includes(c.chapter_id)) ?? null
}

/** The scope a later export command sends to Rust; `null` while nothing is selected. */
export function currentExportScope(): ExportScope | null {
  if (scopeKind.value === 'work') return { kind: 'work' }
  if (scopeKind.value === 'chapter') {
    return singleChapterId.value === null ? null : { kind: 'chapters', chapter_ids: [singleChapterId.value] }
  }
  return selectedChapterIds.value.length === 0 ? null : { kind: 'chapters', chapter_ids: [...selectedChapterIds.value] }
}

async function refreshCounts(): Promise<void> {
  sequence += 1
  const mySequence = sequence
  clearRun()
  const scope = currentExportScope()
  if (scope === null) {
    counts.value = null
    countsError.value = null
    countsStatus.value = 'none_selected'
    void refreshExportPreview()
    return
  }
  void refreshExportPreview()

  const result = await exportScopeSummary(scope)
  if (mySequence !== sequence) return
  if (result.counts !== null) {
    counts.value = result.counts
    countsError.value = null
    countsStatus.value = 'loaded'
    if (!exportLinkUsable()) imageMode.value = 'file'
    return
  }
  counts.value = null
  countsError.value = result.error
  countsStatus.value = result.error === null ? 'ipc_unavailable' : 'error'
}

export async function openExport(): Promise<void> {
  if (overlayOpen.value) return

  sequence += 1
  const mySequence = sequence
  overlayOpen.value = true
  loadStatus.value = 'unknown'
  loadError.value = null
  counts.value = null
  countsStatus.value = 'unknown'
  countsError.value = null
  destinationError.value = null
  destinationUnavailable.value = false

  const nameResult = await translatorNameGet()
  if (mySequence !== sequence) return
  translatorName.value = nameResult.name
  translatorNameError.value = nameResult.error

  const result = await listChapters()
  if (mySequence !== sequence) return
  if (result.chapters === null) {
    chapters.value = []
    loadError.value = result.error
    loadStatus.value = result.error === null ? 'ipc_unavailable' : 'error'
    return
  }

  chapters.value = result.chapters
  loadStatus.value = 'loaded'
  const known = new Set(result.chapters.map((c) => c.chapter_id))
  if (singleChapterId.value === null || !known.has(singleChapterId.value)) {
    singleChapterId.value = result.chapters[0]?.chapter_id ?? null
  }
  selectedChapterIds.value = selectedChapterIds.value.filter((id) => known.has(id))
  await refreshCounts()
}

export async function openExportForChapter(chapterId: number): Promise<void> {
  if (overlayOpen.value) return
  scopeToRestoreOnClose = { kind: scopeKind.value, chapterId: singleChapterId.value }
  scopeKind.value = 'chapter'
  singleChapterId.value = chapterId
  await openExport()
}

export function setExportFormat(next: ExportFormat): void {
  format.value = next
  clearRun()
  preview.value = null
  void refreshExportPreview()
}

export function setExportNumberSegments(next: boolean): void {
  numberSegments.value = next
  clearRun()
  void refreshExportPreview()
}

export function setExportGlossaryAppendix(next: boolean): void {
  glossaryAppendix.value = next
  clearRun()
  void refreshExportPreview()
}

export function setExportCurlyQuotes(next: boolean): void {
  curlyQuotes.value = next
  clearRun()
  void refreshExportPreview()
}

export function setExportMarkUnconfirmed(next: boolean): void {
  markUnconfirmed.value = next
  clearRun()
  void refreshExportPreview()
}

export function setExportImageMode(next: ExportImageMode): void {
  if (next === 'link' && !exportLinkUsable()) return
  imageMode.value = next
  clearRun()
}

export function setExportAttribution(next: boolean): void {
  attribution.value = next
  clearRun()
  void refreshExportPreview()
}

export function closeExport(): void {
  if (!overlayOpen.value) return
  sequence += 1
  previewSequence += 1
  overlayOpen.value = false
  runSequence += 1
  choosingDestination.value = false
  if (scopeToRestoreOnClose !== null) {
    scopeKind.value = scopeToRestoreOnClose.kind
    singleChapterId.value = scopeToRestoreOnClose.chapterId
    scopeToRestoreOnClose = null
  }
}

export async function setExportScopeKind(kind: ExportScopeKind): Promise<void> {
  scopeKind.value = kind
  await refreshCounts()
}

export async function selectExportSingleChapter(chapterId: number): Promise<void> {
  singleChapterId.value = chapterId
  await refreshCounts()
}

export async function toggleExportChapter(chapterId: number): Promise<void> {
  const current = selectedChapterIds.value
  selectedChapterIds.value = current.includes(chapterId)
    ? current.filter((id) => id !== chapterId)
    : [...current, chapterId]
  await refreshCounts()
}

function exportRunIsCurrent(mine: number): boolean {
  return overlayOpen.value && mine === runSequence
}

async function pickDestination(scope: ExportScope, chosen: ExportFormat, mine: number): Promise<string | null> {
  pickerSequence += 1
  const picker = pickerSequence
  choosingDestination.value = true
  destinationError.value = null
  destinationUnavailable.value = false
  const result = await exportChooseFile(scope, previewFormatOf(chosen))
  if (picker !== pickerSequence) return null
  choosingDestination.value = false
  if (!exportRunIsCurrent(mine)) return null

  if (result.outcome === 'picked') return result.path
  if (result.outcome === 'error') destinationError.value = result.error
  else if (result.outcome === 'ipc_unavailable') destinationUnavailable.value = true
  return null
}

function writeFormat(
  chosen: ExportFormat,
  scope: ExportScope,
  mode: ExportImageMode,
  target: string,
  withAttribution: boolean,
  options: ExportOptions,
): Promise<ExportRunResult> {
  if (chosen === 'markdown') return exportText(scope, mode, 'markdown', target, withAttribution, options)
  if (chosen === 'plain_text') return exportText(scope, mode, 'plain', target, withAttribution, options)
  return chosen === 'docx_one_block'
    ? exportDocxOneBlock(scope, mode, target, withAttribution, options)
    : exportDocxTwoColumn(scope, mode, target, withAttribution, options)
}

export async function runExport(): Promise<void> {
  if (runStatus.value === 'running' || choosingDestination.value || !overlayOpen.value) return
  const scope = currentExportScope()
  if (scope === null) return

  clearRun()
  const mine = runSequence
  const chosen = format.value
  const mode = imageMode.value
  const withAttribution = attribution.value
  const options = currentExportOptions()
  const target = await pickDestination(scope, chosen, mine)
  if (target === null || !exportRunIsCurrent(mine)) return

  runStatus.value = 'running'
  const result = await writeFormat(chosen, scope, mode, target, withAttribution, options)
  if (!exportRunIsCurrent(mine)) return
  if (result.file !== null) {
    runResult.value = result.file
    runStatus.value = 'done'
    return
  }
  runError.value = result.error
  runStatus.value = result.error === null ? 'ipc_unavailable' : 'error'
}

/** Drops what names Chapters of the open Work; the format and content options stay as chosen. */
export function resetExportWorkScope(): void {
  sequence += 1
  pickerSequence += 1
  previewSequence += 1
  overlayOpen.value = false
  loadStatus.value = 'unknown'
  loadError.value = null
  chapters.value = []
  scopeKind.value = 'work'
  singleChapterId.value = null
  selectedChapterIds.value = []
  scopeToRestoreOnClose = null
  counts.value = null
  countsStatus.value = 'unknown'
  countsError.value = null
  destinationError.value = null
  destinationUnavailable.value = false
  choosingDestination.value = false
  preview.value = null
  previewError.value = null
  previewLoading.value = false
  clearRun()
}

export function resetExport(): void {
  resetExportWorkScope()
  format.value = 'docx_two_column'
  imageMode.value = 'file'
  attribution.value = false
  numberSegments.value = false
  glossaryAppendix.value = false
  markUnconfirmed.value = false
  curlyQuotes.value = true
  translatorName.value = null
  translatorNameError.value = null
}
