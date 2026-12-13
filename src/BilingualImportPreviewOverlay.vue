<script setup lang="ts">
import { computed, nextTick, useTemplateRef, watch } from 'vue'
import { t, tError } from './i18n'
import { dispatch } from './commands'
import { commandTitle } from './config/shortcutsState'
import { focusReturnTargetOnOpen } from './commands/focus'
import { takeRecordedImportOpener } from './importOpener'
import SelectMenu from './SelectMenu.vue'
import DocxShapeSwitch from './importPreview/DocxShapeSwitch.vue'
import BilingualRowsTable from './importPreview/BilingualRowsTable.vue'
import { switchDocxPreviewShape } from './modes/libraryImport'
import {
  bilingualImportPreviewDocxSwitchBusy,
  bilingualImportPreviewDocxSwitchError,
  bilingualImportPreviewIsDocx,
} from './bilingualImportPreviewState'
import SourceLangChips from './modes/SourceLangChips.vue'
import { genreChoices, genreLabel } from './modes/libraryWorkCard'
import {
  bilingualImportPreview,
  bilingualImportPreviewActiveCuts,
  bilingualImportPreviewActiveMismatch,
  bilingualImportPreviewActiveMismatchHeld,
  bilingualImportPreviewActiveMismatchIndex,
  bilingualImportPreviewCanMoveBetweenMismatches,
  bilingualImportPreviewCanConfirm,
  bilingualImportPreviewCanImportUnlinked,
  bilingualImportPreviewEmptySourceMismatchCount,
  bilingualImportPreviewMismatchFocusSignal,
  bilingualImportPreviewRows,
  bilingualImportPreviewRowsAroundFocus,
  bilingualImportPreviewPendingGenre,
  bilingualImportPreviewPendingName,
  bilingualImportPreviewPendingSourceLang,
  bilingualImportPreviewCanSkipActiveRow,
  bilingualImportPreviewCaretPosition,
  bilingualImportPreviewChapterFilterActive,
  bilingualImportPreviewConfirmError,
  bilingualImportPreviewConfirming,
  bilingualImportPreviewDestinationMode,
  bilingualImportPreviewHasHeader,
  bilingualImportPreviewParagraphBlocks,
  bilingualImportPreviewActiveUntranslated,
  bilingualImportPreviewActiveDropped,
  aimBilingualMark,
  bilingualImportPreviewIsOpen,
  bilingualImportPreviewLoadError,
  bilingualImportPreviewMismatches,
  bilingualImportPreviewSelectedCandidate,
  bilingualImportPreviewSelectedEncoding,
  bilingualImportPreviewSkippedTargetSentenceCount,
  bilingualImportPreviewSourceColumn,
  bilingualImportPreviewStatus,
  bilingualImportPreviewTableIndex,
  bilingualImportPreviewTargetColumn,
  aimBilingualCaret,
  disarmBilingualCutHold,
  selectBilingualEncoding,
  setBilingualTableIndex,
  setBilingualHasHeader,
  setBilingualParagraphBlocks,
  setBilingualImportPreviewPendingGenre,
  setBilingualImportPreviewPendingName,
  setBilingualImportPreviewSourceLang,
  setBilingualSourceColumn,
  setBilingualTargetColumn,
} from './bilingualImportPreviewState'
import type {
  BilingualMismatchWire,
  ChapterSplitPreviewEntryWire,
  ReviewCauseWire,
} from './config/project'

/** Cắt `line` tại `cuts` (chỉ số KÝ TỰ UNICODE, KHÔNG byte — `Array.from` để tách theo CODE
 * POINT, cùng đơn vị Rust dùng qua `chars()`) — DỰNG HIỂN THỊ thuần, không quyết định gì:
 * Rust là nơi DUY NHẤT phán quyết một tập cắt có cặp được hay không (AD-1). MỖI mảnh được
 * `.trim()` trước khi hiện — cùng phép `apply_cuts` phía Rust làm trước khi từ chối một mảnh
 * rỗng, nên hiển thị KHỚP ĐÚNG cái Rust sẽ thấy. Một mảnh trống hiện ra khi hai chỗ cắt (hay
 * một chỗ cắt và một đầu dòng) chỉ bọc quanh khoảng trắng — trim xong không còn gì. */
function piecesFor(line: string, cuts: number[]): string[] {
  const chars = Array.from(line)
  const sorted = [...cuts].sort((a, b) => a - b)
  const bounds = [0, ...sorted, chars.length]
  const pieces: string[] = []
  for (let i = 0; i + 1 < bounds.length; i += 1) {
    pieces.push(chars.slice(bounds[i], bounds[i + 1]).join('').trim())
  }
  return pieces
}

/** Mảnh đích HIỆN HÀNH của hàng đang lấy tiêu điểm — trống khi chưa có hàng nào. */
function activeTargetPieces(): string[] {
  const active = bilingualImportPreviewActiveMismatch.value
  if (active === null) return []
  return piecesFor(active.target_line, bilingualImportPreviewActiveCuts.value)
}

interface AlignedRow {
  key: string
  source: { index: number; text: string } | null
  target: { index: number; text: string } | null
  untranslated: boolean
  dropped: boolean
}

/** Mirrors the pairing `resolve` applies in Rust so each pair sits on one row; display only. */
function alignedRows(): AlignedRow[] {
  const active = bilingualImportPreviewActiveMismatch.value
  if (active === null) return []
  const pieces = activeTargetPieces()
  const untranslated = new Set(bilingualImportPreviewActiveUntranslated.value)
  const dropped = new Set(bilingualImportPreviewActiveDropped.value)
  const rows: AlignedRow[] = []
  let next = 0
  const targetRow = (index: number): AlignedRow => ({
    key: `t${index}`,
    source: null,
    target: { index, text: pieces[index] },
    untranslated: false,
    dropped: dropped.has(index),
  })
  const flushDropped = () => {
    while (next < pieces.length && dropped.has(next)) rows.push(targetRow(next++))
  }
  active.source_sentences.forEach((text, index) => {
    if (untranslated.has(index)) {
      rows.push({ key: `s${index}`, source: { index, text }, target: null, untranslated: true, dropped: false })
      return
    }
    flushDropped()
    const target = next < pieces.length ? { index: next, text: pieces[next++] } : null
    rows.push({ key: `s${index}`, source: { index, text }, target, untranslated: false, dropped: false })
  })
  while (next < pieces.length) rows.push(targetRow(next++))
  return rows
}

/** Mảnh đích ĐỀ XUẤT của hàng đang lấy tiêu điểm — dùng cho dòng xem trước đề xuất, KHÔNG
 * đổi tập cắt hiện hành (§Always: "applied only by an explicit act"). */
function proposedTargetPieces(mismatch: BilingualMismatchWire): string[] {
  return piecesFor(mismatch.target_line, mismatch.proposed_cuts)
}

type TargetLinePart =
  | { kind: 'text'; key: string; text: string }
  | { kind: 'stop'; key: string; position: number; cut: boolean; aimed: boolean; clickable: boolean; glyph: string }

/** Positions are Unicode scalar indices, the unit Rust uses. Every stop keeps its slot wherever the
 * caret is, so a press never shifts the target under the pointer. */
function targetLineParts(): TargetLinePart[] {
  const active = bilingualImportPreviewActiveMismatch.value
  if (active === null) return []
  const chars = Array.from(active.target_line)
  const cuts = new Set(bilingualImportPreviewActiveCuts.value)
  const candidates = new Set(active.candidate_positions)
  const caret = bilingualImportPreviewCaretPosition.value
  const parts: TargetLinePart[] = []
  let text = ''
  let textFrom = 0
  for (let i = 0; i <= chars.length; i += 1) {
    const isEnd = i === 0 || i === chars.length
    const cut = cuts.has(i)
    const clickable = !isEnd && candidates.has(i)
    if (isEnd || cut || clickable) {
      if (text !== '') parts.push({ kind: 'text', key: `text-${textFrom}`, text })
      text = ''
      const aimed = i === caret
      const glyph = cut ? '‖' : clickable ? '¦' : aimed ? '▏' : ''
      parts.push({ kind: 'stop', key: `stop-${i}`, position: i, cut, aimed, clickable, glyph })
      textFrom = i
    }
    if (i < chars.length) text += chars[i]
  }
  if (text !== '') parts.push({ kind: 'text', key: `text-${textFrom}`, text })
  return parts
}

/** Cột nào của hàng mẫu đầu tiên đứng làm nhãn cho ô `<select>` thứ `index` — chuỗi rỗng khi
 * không có hàng mẫu nào (tệp rỗng) hoặc chỉ số vượt quá số cột thật của hàng đó. */
function sampleCellFor(index: number): string {
  const rows = bilingualImportPreview.value?.sample_rows ?? []
  if (rows.length === 0) return ''
  return rows[0][index] ?? ''
}

/**
 * **THÊM Story 6.16b (FR132)** — khối tách Chương (tầng 4, Story 6.6/6.10) của ứng viên ĐANG
 * CHỌN, TÁI DÙNG nguyên `ChapterSplitPreviewWire` mà đường tệp/dán tay/URL đã dùng qua
 * `BilingualEncodingCandidateWire.chapters` (§Approach spec 6.16b: "reuse, do not rebuild").
 */
const bilingualChaptersWire = computed(() => bilingualImportPreviewSelectedCandidate.value?.chapters ?? null)

/** Danh sách Chương RENDER được — lọc theo bộ lọc "cần xem" khi đang bật, KHÔNG sắp xếp lại/co
 * gọn (khác `ImportPreviewOverlay.vue::chapterEntriesRendered` — đường song ngữ chưa có
 * "sắp theo độ dài", ngoài phạm vi story này). */
const bilingualChapterEntriesRendered = computed<ChapterSplitPreviewEntryWire[]>(() => {
  const wire = bilingualChaptersWire.value
  if (wire === null) return []
  return bilingualImportPreviewChapterFilterActive.value ? wire.chapters.filter((c) => c.needs_review) : wire.chapters
})

/** Bốn nhãn nguyên nhân *cần xem*, `switch` cạn — bản sao NGUYÊN VĂN của
 * `ImportPreviewOverlay.vue::reviewCauseMessageKey` (§Design Notes spec 6.16b: mirror, không
 * chia sẻ một hàm giữa hai module đã cố ý tách rời — Story 6.16). */
function reviewCauseMessageKey(cause: ReviewCauseWire): string {
  switch (cause) {
    case 'short_length':
      return 'mode.library.preview.review_cause_short_length'
    case 'high_cleanup_matches':
      return 'mode.library.preview.review_cause_high_cleanup_matches'
    case 'high_joined_lines':
      return 'mode.library.preview.review_cause_high_joined_lines'
    case 'not_measured':
      return 'mode.library.preview.review_cause_not_measured'
  }
}

const tableOptions = computed(() =>
  (bilingualImportPreview.value?.source_tables ?? []).map((table) => ({
    value: String(table.index),
    label: t('mode.library.preview.bilingual_table_option', {
      index: String(table.index + 1),
      rows: String(table.row_count),
      columns: String(table.column_count),
      first: table.first_row.join(' | '),
    }),
  })),
)

const columnOptions = computed(() =>
  Array.from({ length: bilingualImportPreview.value?.column_count ?? 0 }, (_, i) => ({
    value: String(i),
    label: t('mode.library.preview.bilingual_column_option', { index: String(i + 1), sample: sampleCellFor(i) }),
  })),
)

function onSourceColumnChange(value: string): void {
  void setBilingualSourceColumn(Number(value))
}

function onTargetColumnChange(value: string): void {
  void setBilingualTargetColumn(Number(value))
}

function onHasHeaderChange(event: Event): void {
  void setBilingualHasHeader((event.target as HTMLInputElement).checked)
}

function onParagraphBlocksChange(value: boolean, event: Event): void {
  if (!(event.target as HTMLInputElement).checked) return
  void setBilingualParagraphBlocks(value)
}

function onTableChange(raw: string): void {
  if (raw === '') return
  void setBilingualTableIndex(Number(raw))
}

function onCandidateChange(encoding: string, event: Event): void {
  if (!(event.target as HTMLInputElement).checked) return
  selectBilingualEncoding(encoding)
}

function onEscapeCancel(): void {
  if (bilingualImportPreviewConfirming.value) return
  dispatch('import.preview.bilingual_cancel')
}

/**
 * Handler DOM CỤC BỘ trên `.bip-scrim` cho bảy lệnh quy nhóm (Story 6.17, FR116) — cùng khuôn
 * `ImportPreviewOverlay.vue::onTier2Keydown`: lọc vùng gõ TRƯỚC, gác `event.repeat` (một lượt
 * giữ phím không được bắn một tràng IPC — cùng lý lẽ `onChapterCursorKeydown`), mọi phím
 * `dispatch()` một lệnh ĐÃ ĐĂNG KÝ thay vì gọi thẳng state.
 *
 * Bảy phím: `↑ ↓` chuyển hàng lệch cặp, `← →` di caret giữa các điểm ứng viên, `Enter` bật/tắt
 * chỗ cắt tại caret, `A` áp mọi đề xuất, `S` bỏ qua hàng đang lấy tiêu điểm. KHÔNG `Space` trần
 * (Design Notes spec 6.17), KHÔNG rebind `Esc` (đã cancel lớp phủ, `onEscapeCancel` ở trên).
 */
function onMismatchKeydown(event: KeyboardEvent): void {
  if (event.ctrlKey || event.metaKey || event.altKey) return

  const target = event.target
  const isFormField =
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    (target instanceof HTMLElement && target.tagName === 'SUMMARY') ||
    target instanceof HTMLButtonElement ||
    (target instanceof HTMLElement && target.isContentEditable)
  if (isFormField) return

  if (event.repeat) return

  switch (event.key) {
    case 'ArrowDown':
      event.preventDefault()
      dispatch('import.preview.bilingual_next_mismatch')
      return
    case 'ArrowUp':
      event.preventDefault()
      dispatch('import.preview.bilingual_previous_mismatch')
      return
    case 'ArrowLeft':
      if (bilingualImportPreviewParagraphBlocks.value) return
      event.preventDefault()
      dispatch('import.preview.bilingual_caret_left')
      return
    case 'ArrowRight':
      if (bilingualImportPreviewParagraphBlocks.value) return
      event.preventDefault()
      dispatch('import.preview.bilingual_caret_right')
      return
    case 'Enter':
      if (bilingualImportPreviewParagraphBlocks.value) return
      event.preventDefault()
      dispatch('import.preview.bilingual_toggle_cut')
      return
    case 'a':
    case 'A':
      if (bilingualImportPreviewParagraphBlocks.value) return
      event.preventDefault()
      dispatch('import.preview.bilingual_accept_all_proposals')
      return
    case 's':
    case 'S':
      event.preventDefault()
      dispatch('import.preview.bilingual_skip_row')
      return
    default:
      return
  }
}

/**
 * **THÊM Story 6.16b (FR132)** — Handler DOM CỤC BỘ THỨ HAI trên `.bip-scrim`, cho `⌥W` (bộ
 * lọc "cần xem"). Bản sao NGUYÊN VĂN của `ImportPreviewOverlay.vue::onChapterFilterKeydown`.
 *
 * 🔴 **`event.code === 'KeyW'`, KHÔNG `event.key`.** Trên macOS `⌥W` gõ ra `∑` — `event.key`
 * sẽ KHÔNG BAO GIỜ là `'w'` (§Always spec 6.16b, cùng lý lẽ đã ghi ở song sinh đơn ngữ).
 *
 * 🔴 **KHÔNG nới [`onMismatchKeydown`]** (nó đã từ chối MỌI hợp âm `Alt` ở dòng đầu, §Never
 * spec 6.16b) — mỗi handler tự gác vị từ của chính mình, gọi cả hai qua [`onScrimKeydown`]
 * ngay dưới.
 */
function onBilingualChapterFilterKeydown(event: KeyboardEvent): void {
  if (!event.altKey || event.ctrlKey || event.metaKey) return
  if (event.code !== 'KeyW') return

  const target = event.target
  const isFormField =
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    (target instanceof HTMLElement && target.tagName === 'SUMMARY') ||
    target instanceof HTMLButtonElement ||
    (target instanceof HTMLElement && target.isContentEditable)
  if (isFormField) return

  if (event.repeat) return

  event.preventDefault()
  dispatch('import.preview.bilingual_chapter_filter_toggle')
}

/**
 * Điểm nối DUY NHẤT của scrim tới hai handler độc lập ngay trên — Vue chỉ cho MỘT `@keydown`
 * trần trên một phần tử, nên đây là một hàm TỔNG HỢP thuần tuý gọi cả hai theo thứ tự, KHÔNG
 * đọc/ghi gì của riêng nó (khuôn `ImportPreviewOverlay.vue::onScrimKeydown`). `onMismatchKeydown`
 * KHÔNG bị nới — nó vẫn từ chối mọi hợp âm `Alt` ở chính nó, đúng như trước bản vá này.
 */
function onScrimKeydown(event: KeyboardEvent): void {
  onMismatchKeydown(event)
  onBilingualChapterFilterKeydown(event)
}

/** 🔴 Trả tiêu điểm về chỗ cũ — khuôn và lý lẽ chép từ `ImportPreviewOverlay.vue`. */
let returnFocusTo: HTMLElement | null = null

const panel = useTemplateRef<HTMLElement>('panel')

function keepPanelFocus(): void {
  panel.value?.focus({ preventScroll: true })
}

function onAimMark(kind: 'untranslated' | 'dropped', index: number): void {
  aimBilingualMark(kind, index)
}

function onAimCutTarget(position: number): void {
  aimBilingualCaret(position)
  keepPanelFocus()
}

watch(bilingualImportPreviewIsOpen, (open) => {
  if (open) {
    returnFocusTo = takeRecordedImportOpener() ?? focusReturnTargetOnOpen('[data-import-preview-open]')
    void nextTick(() => panel.value?.focus())
    return
  }

  const back = returnFocusTo
  returnFocusTo = null

  // The opener sits in a form hidden while this screen is open; wait for it to be shown again.
  void nextTick(() => {
    if (back !== null && back.isConnected) {
      back.focus()
      return
    }

    const opener = document.querySelector<HTMLElement>('[data-import-preview-open]')
    if (opener !== null) {
      opener.focus()
      return
    }
    console.warn('[bilingual-import-preview] focus-return target is gone; focus falls back to body.')
  })
})

const sourceLangLabel = computed<string>(() => {
  if (bilingualImportPreviewPendingSourceLang.value === 'zh') return t('mode.library.lang_zh')
  if (bilingualImportPreviewPendingSourceLang.value === 'en') return t('mode.library.lang_en')
  return bilingualImportPreviewPendingSourceLang.value
})

const genreOptions = computed(() => genreChoices())
const isNewWork = computed(() => bilingualImportPreviewDestinationMode.value === 'new')

function onNameInput(event: Event): void {
  setBilingualImportPreviewPendingName((event.target as HTMLInputElement).value)
}

function onSourceLangChange(lang: string): void {
  if (lang === 'zh' || lang === 'en') void setBilingualImportPreviewSourceLang(lang)
}

const mismatchFocus = useTemplateRef<HTMLElement>('mismatchFocus')
watch(bilingualImportPreviewMismatchFocusSignal, () => {
  void nextTick(() => {
    const el = mismatchFocus.value
    if (el === null) return
    el.scrollIntoView({ block: 'nearest' })
    el.focus()
  })
})
watch(
  () => bilingualImportPreviewActiveMismatch.value?.row_number ?? null,
  () => {
    void nextTick(() => mismatchFocus.value?.scrollIntoView({ block: 'nearest' }))
  },
)
</script>

<template>
  <div v-if="bilingualImportPreviewIsOpen" class="bip-screen"
    @mousedown.self.prevent
    @keydown.capture="disarmBilingualCutHold"
    @keydown.esc="onEscapeCancel"
    @keydown="onScrimKeydown">
    <section ref="panel" class="bip-panel" tabindex="-1" aria-labelledby="bip-title">
      <header class="bip-head">
        <h2 id="bip-title" class="bip-title">{{ t('mode.library.preview.bilingual_title') }}</h2>
        <DocxShapeSwitch
          v-if="bilingualImportPreviewIsDocx"
          current="bilingual"
          prefix="bip"
          :disabled="bilingualImportPreviewConfirming || bilingualImportPreviewDocxSwitchBusy"
          :error="bilingualImportPreviewDocxSwitchError"
          @change="(target) => void switchDocxPreviewShape(target)"
        />
      </header>

      <p v-if="bilingualImportPreviewStatus === 'unknown'" class="bip-status" role="status">
        {{ t('mode.library.preview.loading') }}
      </p>
      <p v-else-if="bilingualImportPreviewStatus === 'ipc_unavailable'" class="bip-empty">
        {{ t('mode.library.preview.empty_ipc_unavailable') }}
      </p>
      <p
        v-else-if="bilingualImportPreviewStatus === 'error' && bilingualImportPreviewLoadError !== null"
        class="bip-empty bip-error"
        role="alert"
      >
        <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
        {{ tError(bilingualImportPreviewLoadError) }}
      </p>

      <template v-else-if="bilingualImportPreviewStatus === 'loaded' && bilingualImportPreview !== null">
        <div class="bip-two">
        <aside class="bip-config" :aria-label="t('mode.library.preview.config_label')">
          <section class="bip-tier" aria-labelledby="bip-tier-work-title" data-bip-destination>
            <div class="bip-tier-head">
              <h3 id="bip-tier-work-title" class="bip-tier-title">{{ t('mode.library.preview.work_section_title') }}</h3>
              <span class="bip-tier-tag" role="status">
                {{ t(isNewWork ? 'mode.library.preview.destination_tag_new' : 'mode.library.preview.destination_tag_existing') }}
              </span>
            </div>
            <div class="bip-field">
              <label v-if="isNewWork" for="bip-work-name">{{ t('mode.library.preview.summary_work_name') }}</label>
              <span v-else>{{ t('mode.library.preview.summary_work_name') }}</span>
              <input
                v-if="isNewWork"
                id="bip-work-name"
                class="ui-field ui-field--full"
                type="text"
                autocomplete="off"
                :value="bilingualImportPreviewPendingName"
                :disabled="bilingualImportPreviewConfirming"
                data-bip-work-name
                @input="onNameInput"
                @keydown.enter.prevent
              />
              <!-- aura-allow-text: DỮ LIỆU (tên Tác phẩm người dùng tự đặt). -->
              <span v-else class="bip-field-value">{{ bilingualImportPreviewPendingName }}</span>
            </div>
            <div class="bip-field">
              <span>{{ t('mode.library.preview.summary_source_lang') }}</span>
              <SourceLangChips
                v-if="isNewWork"
                :model-value="bilingualImportPreviewPendingSourceLang"
                name="bilingual-import-preview-source-lang"
                :include-auto="false"
                data-bip-source-lang
                @update:model-value="onSourceLangChange"
              />
              <!-- aura-allow-text: KẾT QUẢ của `t()`, nhãn ngôn ngữ nguồn. -->
              <span v-else class="bip-field-value">{{ sourceLangLabel }}</span>
            </div>
            <div class="bip-field">
              <span>{{ t('mode.library.preview.summary_genre') }}</span>
              <SelectMenu
                v-if="isNewWork"
                :model-value="bilingualImportPreviewPendingGenre"
                variant="field"
                :columns="3"
                :options="genreOptions"
                :label="t('mode.library.preview.summary_genre')"
                :disabled="bilingualImportPreviewConfirming"
                data-bip-genre
                @update:model-value="setBilingualImportPreviewPendingGenre"
              />
              <!-- aura-allow-text: KẾT QUẢ của `genreLabel()`. -->
              <span v-else class="bip-field-value">{{ genreLabel(bilingualImportPreviewPendingGenre) ?? t('mode.library.genre_unset') }}</span>
            </div>
          </section>
        <section v-if="bilingualImportPreview.source_tables.length > 0" class="bip-tier" aria-labelledby="bip-tier-table-title">
          <h3 id="bip-tier-table-title" class="bip-tier-title">
            {{ t('mode.library.preview.bilingual_table_title') }}
          </h3>
          <div class="bip-field">
            <span>{{ t('mode.library.preview.bilingual_table_label') }}</span>
            <SelectMenu
              id="bip-table-select"
              variant="field"
              :model-value="bilingualImportPreviewTableIndex === null ? '' : String(bilingualImportPreviewTableIndex)"
              :options="tableOptions"
              :label="t('mode.library.preview.bilingual_table_label')"
              :placeholder="t('mode.library.preview.bilingual_table_unchosen')"
              :disabled="bilingualImportPreviewConfirming"
              @change="onTableChange"
            />
          </div>
          <p v-if="bilingualImportPreview.table_choice_required" class="bip-status" role="status">
            {{ t('mode.library.preview.bilingual_table_choice_required') }}
          </p>
        </section>

        <!-- ═══════════════════ Vai cột + tiêu đề + mẫu phân tách ═══════════════════ -->
        <section v-if="!bilingualImportPreview.table_choice_required" class="bip-tier" aria-labelledby="bip-tier-columns-title">
          <h3 id="bip-tier-columns-title" class="bip-tier-title">
            {{ t('mode.library.preview.bilingual_columns_title') }}
          </h3>

          <div class="bip-columns">
            <div class="bip-field">
              <span>{{ t('mode.library.preview.bilingual_source_column') }}</span>
              <SelectMenu
                variant="field"
                :model-value="String(bilingualImportPreviewSourceColumn)"
                :options="columnOptions"
                :label="t('mode.library.preview.bilingual_source_column')"
                @change="onSourceColumnChange"
              />
            </div>

            <button
              type="button"
              class="bip-swap ui-btn"
              :disabled="bilingualImportPreviewConfirming"
              @click="dispatch('import.preview.bilingual_swap_columns')"
            >
              {{ t('command.import.preview.bilingual_swap_columns') }}
            </button>

            <div class="bip-field">
              <span>{{ t('mode.library.preview.bilingual_target_column') }}</span>
              <SelectMenu
                variant="field"
                :model-value="String(bilingualImportPreviewTargetColumn)"
                :options="columnOptions"
                :label="t('mode.library.preview.bilingual_target_column')"
                @change="onTargetColumnChange"
              />
            </div>
          </div>

          <label class="bip-checkbox-field ui-check">
            <input
              type="checkbox"
              :checked="bilingualImportPreviewHasHeader"
              @change="onHasHeaderChange"
            />
            <span>{{ t('mode.library.preview.bilingual_has_header') }}</span>
          </label>

          <div class="bip-field">
          <span id="bip-unit-label">{{ t('mode.library.preview.bilingual_unit_label') }}</span>
          <div class="bip-unit-field" role="radiogroup" aria-labelledby="bip-unit-label">
            <label class="bip-checkbox-field ui-check">
              <input
                id="bip-unit-sentence"
                type="radio"
                name="bip-unit"
                :checked="!bilingualImportPreviewParagraphBlocks"
                @change="onParagraphBlocksChange(false, $event)"
              />
              <span>{{ t('mode.library.preview.bilingual_unit_sentence') }}</span>
            </label>
            <label class="bip-checkbox-field ui-check">
              <input
                id="bip-unit-paragraph"
                type="radio"
                name="bip-unit"
                :checked="bilingualImportPreviewParagraphBlocks"
                @change="onParagraphBlocksChange(true, $event)"
              />
              <span>{{ t('mode.library.preview.bilingual_unit_paragraph') }}</span>
            </label>
          </div>
          </div>

        </section>

        </aside>
        <div class="bip-main">
        <!-- ═══════════════════ Dải năm ứng viên bảng mã ═══════════════════ -->
        <section
          v-if="bilingualImportPreview.source_tables.length === 0"
          class="bip-tier"
          aria-labelledby="bip-tier-encoding-title"
        >
          <h3 id="bip-tier-encoding-title" class="bip-tier-title">
            {{ t('mode.library.preview.tier1_title') }}
          </h3>
          <div class="bip-strip" role="radiogroup" :aria-label="t('mode.library.preview.strip_hint')">
            <label
              v-for="candidate in bilingualImportPreview.candidates"
              :key="candidate.encoding"
              class="bip-candidate ui-check"
              :class="{ 'bip-candidate-selected': bilingualImportPreviewSelectedEncoding === candidate.encoding }"
            >
              <input
                type="radio"
                name="bip-candidate"
                class="bip-candidate-radio"
                :checked="bilingualImportPreviewSelectedEncoding === candidate.encoding"
                :disabled="bilingualImportPreviewConfirming"
                @change="onCandidateChange(candidate.encoding, $event)"
              />
              <!-- aura-allow-text: DỮ LIỆU (nhãn FR126, một trong năm chuỗi cố định). -->
              <span class="bip-candidate-label">{{ candidate.label }}</span>
              <span v-if="candidate.preview !== null" class="bip-candidate-preview">
                <!-- aura-allow-text: DỮ LIỆU (bản dựng thật từ Rust, KHÔNG markup — AD-16). -->
                {{ candidate.preview }}
              </span>
              <span v-else class="bip-candidate-preview bip-candidate-undecodable">
                {{ t('mode.library.preview.candidate_undecodable') }}
              </span>
            </label>
          </div>
        </section>

        <!-- ═══════════════════ Số đếm + hàng lệch cặp ═══════════════════ -->
        <section
          v-if="!bilingualImportPreview.table_choice_required"
          class="bip-review"
          :aria-label="t('mode.library.preview.bilingual_counts_title')"
        >
          <template v-if="bilingualImportPreviewSelectedCandidate !== null">
            <ul class="bip-stats">
              <!-- aura-allow-text: KẾT QUẢ của `t()`, tham số là DỮ LIỆU (số đếm từ Rust). -->
              <li>{{ t('mode.library.preview.bilingual_row_count', { count: String(bilingualImportPreviewSelectedCandidate.row_count) }) }}</li>
              <!-- aura-allow-text: KẾT QUẢ của `t()`, tham số là DỮ LIỆU (số đếm từ Rust). -->
              <li>{{ t('mode.library.preview.bilingual_chapter_count', { count: String(bilingualImportPreviewSelectedCandidate.chapter_count) }) }}</li>
              <!-- aura-allow-text: KẾT QUẢ của `t()`, tham số là DỮ LIỆU (số đếm từ Rust). -->
              <li>{{ t(bilingualImportPreviewParagraphBlocks ? 'mode.library.preview.bilingual_block_count' : 'mode.library.preview.bilingual_pair_count', { count: String(bilingualImportPreviewSelectedCandidate.pair_count) }) }}</li>
            </ul>

            <!--
              ═══════ Bộ lọc "cần xem" của tầng tách Chương (Story 6.16b, FR132) ═══════
              🔴 TÁI DÙNG nguyên khối `ChapterSplitPreviewWire` — hai con số
              `needs_review_count`/`clean_count` đọc THẲNG từ dây, không tính lại ở đây (AD-1).
              Cùng khuôn `ImportPreviewOverlay.vue` §chip "cần xem"/"sạch".
            -->
            <div v-if="bilingualChaptersWire !== null && bilingualChaptersWire.any_signal_participated" class="bip-chapter-filter-bar">
              <template v-if="bilingualChaptersWire.any_signal_participated">
                <button
                  type="button"
                  class="bip-chapter-filter-chip bip-chapter-filter-chip-needs-review ui-chip"
                  :aria-pressed="bilingualImportPreviewChapterFilterActive"
                  :disabled="bilingualChaptersWire.needs_review_count === 0 && !bilingualImportPreviewChapterFilterActive"
                  @click="dispatch('import.preview.bilingual_chapter_filter_toggle')"
                >
                  <!-- aura-allow-text: KẾT QUẢ của `t()`, tham số là DỮ LIỆU (số đếm từ Rust). -->
                  {{
                    t('mode.library.preview.chapter_filter_chip_needs_review', {
                      count: String(bilingualChaptersWire.needs_review_count),
                    })
                  }}
                </button>
                <span class="bip-chapter-filter-chip-clean">
                  {{
                    t('mode.library.preview.chapter_filter_chip_clean', {
                      count: String(bilingualChaptersWire.clean_count),
                    })
                  }}
                </span>
                <!-- aura-allow-text: hợp âm bàn phím CỐ ĐỊNH (⌥W) — DỮ LIỆU ký hiệu phím, không
                     phải câu văn cần dịch, cùng khuôn `ImportPreviewOverlay.vue`. -->
                <kbd class="bip-chapter-filter-key ui-kbd" aria-hidden="true">⌥W</kbd>
                <p v-if="bilingualChaptersWire.needs_review_count === 0" class="bip-chapter-filter-note">
                  {{ t('mode.library.preview.chapter_filter_none_needs_review') }}
                </p>
              </template>
            </div>

            <!-- Cờ bảng mã tin cậy thấp — NGOÀI hai con số cần xem/sạch, đọc độ tin cậy CỦA CẢ
                 LƯỢT NHẬP (không phải của riêng ứng viên đang chọn), cùng khuôn monolingual. -->
            <p v-if="bilingualImportPreview?.confidence === 'low'" class="bip-chapter-filter-low-confidence" role="status">
              {{ t('mode.library.preview.chapter_filter_low_confidence_warning') }}
            </p>

            <ul v-if="bilingualChaptersWire !== null && bilingualChaptersWire.chapters.length > 1" class="bip-chapters-list" :aria-label="t('mode.library.preview.tier4_title')">
              <li
                v-for="entry in bilingualChapterEntriesRendered"
                :key="entry.ord"
                class="bip-chapters-entry"
                :class="{ 'bip-chapters-entry-needs-review': entry.needs_review }"
              >
                <!-- aura-allow-text: DỮ LIỆU (số thứ tự Chương từ Rust, KHÔNG markup — AD-16). -->
                <span class="bip-chapters-ord">{{ entry.ord }}</span>
                <span v-if="entry.title !== null" class="bip-chapters-title">
                  <!-- aura-allow-text: DỮ LIỆU (dòng khớp mẫu, KHÔNG markup — AD-16). -->
                  {{ entry.title }}
                </span>
                <span v-else class="bip-chapters-title bip-chapters-title-none">
                  {{ t('mode.library.preview.chapters_no_title') }}
                </span>
                <span class="bip-chapters-length">
                  {{ t('mode.library.preview.chapters_length', { count: String(entry.length) }) }}
                </span>
                <span v-if="entry.needs_review" class="bip-chapters-needs-review-badge">
                  {{ t('mode.library.preview.chapters_needs_review_badge') }}
                  <span v-for="cause in entry.review_causes" :key="cause" class="bip-chapters-review-cause">
                    {{ t(reviewCauseMessageKey(cause)) }}
                  </span>
                </span>
              </li>
            </ul>

            <p v-if="bilingualImportPreviewSkippedTargetSentenceCount > 0" class="bip-counts" role="status">
              <!-- aura-allow-text: KẾT QUẢ của `t()`, tham số là DỮ LIỆU (tổng câu đích của các
                   hàng đang đánh dấu Skip, Rust tính qua `target_sentence_count`). -->
              {{
                t(bilingualImportPreviewParagraphBlocks ? 'mode.library.preview.bilingual_block_dropped_target_count' : 'mode.library.preview.bilingual_skip_dropped_target_count', {
                  count: String(bilingualImportPreviewSkippedTargetSentenceCount),
                })
              }}
            </p>

            <h3 v-if="bilingualImportPreviewRows.length > 0" class="bip-rows-heading">
              {{ t('mode.library.preview.bilingual_rows_heading') }}
            </h3>
            <BilingualRowsTable
              :rows="bilingualImportPreviewRowsAroundFocus.before"
              :disabled="bilingualImportPreviewConfirming"
            />

            <div
              v-if="bilingualImportPreviewActiveMismatch !== null"
              ref="mismatchFocus"
              class="bip-mismatch-focus"
              tabindex="-1"
            >
              <div class="bip-mismatch-heading-row">
                <p class="bip-mismatch-heading" :class="{ 'bip-mismatch-heading--held': bilingualImportPreviewActiveMismatchHeld }" role="status">
                  <!-- aura-allow-text: KẾT QUẢ của `t()`, mọi tham số là DỮ LIỆU (chỉ số/số đếm). -->
                  {{
                    bilingualImportPreviewActiveMismatchHeld
                      ? t('mode.library.preview.bilingual_matched_heading')
                      : t('mode.library.preview.bilingual_mismatch_heading', {
                          index: String(bilingualImportPreviewActiveMismatchIndex + 1),
                          total: String(bilingualImportPreviewMismatches.length),
                        })
                  }}
                  <span class="bip-mismatch-location">
                    {{
                      t('mode.library.preview.bilingual_mismatch_location', {
                        row: String(bilingualImportPreviewActiveMismatch.row_number),
                        chapter: String(bilingualImportPreviewActiveMismatch.chapter_index + 1),
                      })
                    }}
                  </span>
                </p>
                <template v-if="bilingualImportPreviewCanMoveBetweenMismatches">
                  <button
                    type="button"
                    class="ui-btn"
                    :title="commandTitle('import.preview.bilingual_previous_mismatch')"
                    :disabled="bilingualImportPreviewConfirming"
                    @mousedown.left.prevent="keepPanelFocus"
                    @click="dispatch('import.preview.bilingual_previous_mismatch')"
                  >
                    {{ t('command.import.preview.bilingual_previous_mismatch') }}
                  </button>
                  <button
                    type="button"
                    class="ui-btn"
                    :title="commandTitle('import.preview.bilingual_next_mismatch')"
                    :disabled="bilingualImportPreviewConfirming"
                    @mousedown.left.prevent="keepPanelFocus"
                    @click="dispatch('import.preview.bilingual_next_mismatch')"
                  >
                    {{ t('command.import.preview.bilingual_next_mismatch') }}
                  </button>
                </template>
              </div>

              <div class="bip-pairs" role="table">
                <div class="bip-pair bip-pair--head" role="row">
                  <span class="bip-cell" role="columnheader">{{ t('mode.library.preview.bilingual_source_column') }}</span>
                  <span class="bip-cell" role="columnheader">{{ t('mode.library.preview.bilingual_target_column') }}</span>
                </div>
                <div
                  v-for="row in alignedRows()"
                  :key="row.key"
                  class="bip-pair"
                  :class="{ 'bip-pair--dropped': row.dropped }"
                  role="row"
                  data-bip-pair
                >
                  <div class="bip-cell bip-cell--source" role="cell">
                    <template v-if="row.source !== null">
                      <!-- aura-allow-text: DỮ LIỆU (số thứ tự đoạn). -->
                      <span class="bip-cell-num">{{ row.source.index + 1 }}</span>
                      <!-- aura-allow-text: DỮ LIỆU (câu nguồn thật từ Rust). -->
                      <span class="bip-cell-text" v-text="row.source.text" />
                      <button
                        v-if="bilingualImportPreviewParagraphBlocks && bilingualImportPreviewActiveMismatch.target_line !== ''"
                        type="button"
                        class="bip-mark"
                        data-bip-mark="untranslated"
                        :disabled="bilingualImportPreviewConfirming"
                        @mousedown.left.prevent="onAimMark('untranslated', row.source.index)"
                        @focus="onAimMark('untranslated', row.source.index)"
                        @click="dispatch('import.preview.bilingual_toggle_untranslated')"
                      >
                        {{ t(row.untranslated ? 'mode.library.preview.bilingual_mark_untranslated_off' : 'mode.library.preview.bilingual_mark_untranslated') }}
                      </button>
                    </template>
                  </div>
                  <div class="bip-cell bip-cell--target" role="cell">
                    <template v-if="row.target !== null">
                      <!-- aura-allow-text: DỮ LIỆU (số thứ tự đoạn). -->
                      <span class="bip-cell-num">{{ row.target.index + 1 }}</span>
                      <!-- aura-allow-text: DỮ LIỆU (mảnh đích, hiện tính từ tập cắt hiện hành). -->
                      <span class="bip-cell-text" v-text="row.target.text === '' ? t('mode.library.preview.bilingual_empty_piece') : row.target.text" />
                      <button
                        v-if="bilingualImportPreviewParagraphBlocks"
                        type="button"
                        class="bip-mark"
                        data-bip-mark="dropped"
                        :disabled="bilingualImportPreviewConfirming"
                        @mousedown.left.prevent="onAimMark('dropped', row.target.index)"
                        @focus="onAimMark('dropped', row.target.index)"
                        @click="dispatch('import.preview.bilingual_toggle_dropped')"
                      >
                        {{ t(row.dropped ? 'mode.library.preview.bilingual_mark_dropped_off' : 'mode.library.preview.bilingual_mark_dropped') }}
                      </button>
                    </template>
                    <span v-else-if="row.untranslated" class="bip-cell-text bip-cell-empty">
                      {{ t('mode.library.preview.bilingual_empty_piece') }}
                    </span>
                  </div>
                </div>
              </div>

              <p
                v-if="!bilingualImportPreviewParagraphBlocks && bilingualImportPreviewActiveMismatch.source_sentences.length > 0 && bilingualImportPreviewActiveMismatch.target_line !== ''"
                class="bip-mismatch-caret-line"
              >
                {{ t('mode.library.preview.bilingual_caret_line_label') }}
                <span class="bip-caret-line">
                  <template v-for="part in targetLineParts()" :key="part.key">
                    <span v-if="part.kind === 'text'" v-text="part.text" />
                    <button
                      v-else-if="part.clickable"
                      type="button"
                      tabindex="-1"
                      class="bip-cut-stop bip-cut-target"
                      :class="{ 'bip-cut-aimed': part.aimed }"
                      :aria-label="t(part.cut ? 'mode.library.preview.bilingual_cut_target_remove' : 'mode.library.preview.bilingual_cut_target_add', { position: String(part.position) })"
                      :title="t(part.cut ? 'mode.library.preview.bilingual_cut_target_remove' : 'mode.library.preview.bilingual_cut_target_add', { position: String(part.position) })"
                      :aria-pressed="part.cut"
                      :disabled="bilingualImportPreviewConfirming"
                      @mousedown.left.prevent="onAimCutTarget(part.position)"
                      @click="dispatch('import.preview.bilingual_toggle_cut')"
                      v-text="part.glyph"
                    />
                    <span v-else class="bip-cut-stop bip-cut-end" :class="{ 'bip-cut-aimed': part.aimed }" v-text="part.glyph" />
                  </template>
                </span>
              </p>

              <p
                v-if="!bilingualImportPreviewParagraphBlocks && bilingualImportPreviewActiveMismatch.source_sentences.length > 0 && bilingualImportPreviewActiveMismatch.target_line !== ''"
                class="bip-mismatch-proposal"
              >
                {{ t('mode.library.preview.bilingual_proposal_label') }}
                <!-- aura-allow-text: DỮ LIỆU (mảnh đề xuất, KHÔNG áp cho tới khi bấm "Áp mọi đề xuất"). -->
                {{ proposedTargetPieces(bilingualImportPreviewActiveMismatch).join(' / ') }}
              </p>

              <div class="bip-mismatch-row-actions">
                <button
                  v-if="!bilingualImportPreviewParagraphBlocks"
                  type="button"
                  class="bip-mismatch-action ui-btn"
                  :disabled="bilingualImportPreviewConfirming || bilingualImportPreviewMismatches.length === 0"
                  @click="dispatch('import.preview.bilingual_accept_all_proposals')"
                >
                  {{ t('command.import.preview.bilingual_accept_all_proposals') }}
                </button>
                <button
                  v-if="bilingualImportPreviewCanSkipActiveRow"
                  type="button"
                  class="bip-mismatch-action ui-btn"
                  :disabled="bilingualImportPreviewConfirming"
                  @click="dispatch('import.preview.bilingual_skip_row')"
                >
                  {{ t('command.import.preview.bilingual_skip_row') }}
                </button>
              </div>

              <p v-if="!bilingualImportPreviewParagraphBlocks" class="bip-mismatch-hint">{{ t('mode.library.preview.bilingual_keyboard_hint') }}</p>
            </div>

            <BilingualRowsTable
              :rows="bilingualImportPreviewRowsAroundFocus.after"
              :disabled="bilingualImportPreviewConfirming"
            />
          </template>
        </section>
        </div>
        </div>
      </template>

      <p
        v-if="bilingualImportPreviewConfirmError !== null"
        class="bip-status bip-error"
        role="alert"
      >
        <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
        {{ tError(bilingualImportPreviewConfirmError) }}
      </p>

      <div class="bip-actions">
        <button
          v-if="bilingualImportPreviewMismatches.length > 0"
          type="button"
          class="bip-act ui-btn ui-btn--lg"
          :disabled="bilingualImportPreviewConfirming"
          @click="dispatch('import.preview.bilingual_focus_mismatch')"
        >
          {{ t('mode.library.preview.bilingual_view_mismatches', { count: String(bilingualImportPreviewMismatches.length) }) }}
        </button>
        <button
          v-if="bilingualImportPreviewMismatches.length > 0"
          type="button"
          class="bip-act ui-btn ui-btn--lg"
          data-bilingual-import-unlinked
          :disabled="bilingualImportPreviewConfirming || !bilingualImportPreviewCanImportUnlinked"
          @click="dispatch('import.preview.bilingual_confirm_unlinked')"
        >
          {{ t('command.import.preview.bilingual_confirm_unlinked') }}
        </button>
        <button
          type="button"
          class="bip-act bip-act-primary ui-btn ui-btn--lg ui-btn--primary ui-btn--pair"
          :disabled="bilingualImportPreviewConfirming || !bilingualImportPreviewCanConfirm"
          @click="dispatch('import.preview.bilingual_confirm')"
        >
          {{ t('command.import.preview.bilingual_confirm') }}
        </button>
        <button
          type="button"
          class="bip-act ui-btn ui-btn--lg ui-btn--pair"
          :disabled="bilingualImportPreviewConfirming"
          @click="dispatch('import.preview.bilingual_cancel')"
        >
          {{ t('command.import.preview.bilingual_cancel') }}
        </button>
        <p
          v-if="
            bilingualImportPreviewStatus === 'loaded' &&
            bilingualImportPreviewSelectedCandidate !== null &&
            bilingualImportPreviewSelectedCandidate.mismatches.length > 0
          "
          class="bip-tier-empty-reason"
          role="status"
        >
          {{
            t('mode.library.preview.bilingual_confirm_locked_reason', {
              count: String(bilingualImportPreviewSelectedCandidate.mismatches.length),
            })
          }}
        </p>
        <p
          v-if="bilingualImportPreviewEmptySourceMismatchCount > 0"
          class="bip-tier-empty-reason"
          role="status"
        >
          {{
            t('mode.library.preview.bilingual_unlinked_locked_reason', {
              count: String(bilingualImportPreviewEmptySourceMismatchCount),
            })
          }}
        </p>
        <p v-else-if="bilingualImportPreviewCanImportUnlinked" class="bip-tier-empty-reason" role="status">
          {{
            t(
              bilingualImportPreviewParagraphBlocks
                ? 'mode.library.preview.bilingual_unlinked_block_hint'
                : 'mode.library.preview.bilingual_unlinked_hint',
            )
          }}
        </p>
      </div>
    </section>
  </div>
</template>

<style scoped>
.bip-screen {
  width: 100%;
}

.bip-panel {
  width: 100%;
}


.bip-two {
  display: grid;
  grid-template-columns: 287px minmax(0, 1fr);
  gap: calc(var(--space-unit) * 3);
  align-items: start;
}

.bip-config,
.bip-main {
  min-width: 0;
}







.bip-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: var(--space-panel-inline);
  margin-bottom: var(--space-panel-block);
}

.bip-title {
  margin: 0;
  font-family: var(--face-read-title);
  font-size: var(--font-read-title);
  font-weight: var(--weight-read-title);
  line-height: var(--leading-read-title);
  color: var(--color-on-surface);
}

.bip-status {
  margin: 0 0 var(--space-panel-block) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.bip-empty {
  margin: 0 0 var(--space-panel-block) 0;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface-variant);
}

.bip-error {
  color: var(--color-error);
}

.bip-tier {
  margin: 0 0 var(--space-panel-block) 0;
  padding-bottom: 13px; /* aura-allow-spacing: 1px bottom border sits inside the 14px inset */
  border-bottom: 1px solid var(--color-outline);
}

.bip-tier-title {
  margin: 0;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  font-weight: var(--weight-ui-md-strong, var(--weight-ui-md));
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface);
}

.bip-strip {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
}

.bip-candidate {
  display: flex;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  padding: 6px; /* aura-allow-spacing: 1px border sits inside the 7px inset */
  border: 1px solid var(--color-outline);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface);
}

.bip-candidate:has(input:focus-visible) {
  border-color: var(--color-primary);
}

.bip-candidate-selected {
  border-color: var(--color-on-surface);
}

.bip-candidate-preview {
  overflow: hidden;
  color: var(--color-on-surface-variant);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.bip-candidate-undecodable {
  color: var(--color-error);
}

.bip-config .bip-tier {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 2);
}

.bip-config .bip-tier:last-child {
  padding-bottom: 0;
  border-bottom: none;
}

.bip-tier-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: var(--space-panel-inline);
}

.bip-tier-tag {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.bip-field-value {
  color: var(--color-on-surface);
}

.bip-columns {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  gap: calc(var(--space-unit) * 2);
}

.bip-columns > .bip-field {
  min-width: 0;
}

.bip-swap {
  align-self: flex-start;
}

.bip-field {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  min-width: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.bip-unit-field {
  display: flex;
  align-items: baseline;
  gap: calc(var(--space-unit) * 2);
}

.bip-checkbox-field {
  display: flex;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  margin-bottom: calc(var(--space-unit) * 1);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface);
}


/* Story 6.16b — chip "N cần xem · M sạch" + cờ tin cậy thấp, cùng khuôn
   `ImportPreviewOverlay.vue` §`.ip-chapter-filter-*`. */
.bip-stats {
  display: flex;
  flex-wrap: wrap;
  margin: 0 0 var(--space-panel-block) 0;
  padding: 0 0 13px 0; /* aura-allow-spacing: 1px bottom border sits inside the 14px inset */
  border-bottom: 1px solid var(--color-outline);
  list-style: none;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface);
}

.bip-stats li + li {
  margin-left: var(--space-panel-inline);
  padding-left: 13px; /* aura-allow-spacing: 1px left rule sits inside the 14px inset */
  border-left: 1px solid var(--color-outline);
}

.bip-chapter-filter-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  margin: 0 0 calc(var(--space-unit) * 1) 0;
}

.bip-chapter-filter-chip-clean {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.bip-chapter-filter-note {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
}

.bip-chapter-filter-low-confidence {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  padding: 6px; /* aura-allow-spacing: 1px border sits inside the 7px inset */
  border: 1px solid var(--color-error);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-error);
}

/* Story 6.16b — danh sách Chương của tầng tách Chương, cùng khuôn
   `ImportPreviewOverlay.vue` §`.ip-chapters-*` (không sắp theo độ dài/co gọn — ngoài phạm vi
   story này). */
.bip-chapters-list {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  padding: 0;
  list-style: none;
}

.bip-chapters-entry {
  display: flex;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  padding: 6px 6px 6px 5px; /* aura-allow-spacing: top/right/bottom/left border sits inside the 7px inset */
  border: 1px solid var(--color-outline);
  border-left: 2px solid transparent;
}

.bip-chapters-entry-needs-review {
  border-top-color: var(--color-error);
  border-right-color: var(--color-error);
  border-bottom-color: var(--color-error);
}

.bip-chapters-ord {
  flex: none;
  min-width: round(up, 3ch, 7px);
  font-family: var(--face-ui-mono);
  font-size: var(--font-ui-mono);
  color: var(--color-on-surface-variant);
  text-align: right;
}

.bip-chapters-title {
  flex: 1;
  min-width: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.bip-chapters-title-none {
  color: var(--color-on-surface-variant);
}

.bip-chapters-length {
  flex: none;
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  color: var(--color-on-surface-variant);
}

.bip-chapters-needs-review-badge {
  display: inline-flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  flex: none;
  padding: 0 6px; /* aura-allow-spacing: right/left border sits inside the 7px inset */
  border: 1px solid var(--color-error);
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  color: var(--color-error);
}

.bip-chapters-review-cause {
  color: var(--color-on-surface-variant);
}

.bip-rows-heading {
  margin: 0;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  font-weight: var(--weight-ui-md-strong);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface);
}

.bip-mismatch-focus {
  border: 1px solid var(--color-outline);
  background: var(--color-surface);
}

.bip-mismatch-focus:focus-visible {
  outline: none;
  border-color: var(--color-primary);
}

.bip-mismatch-heading {
  margin: 0;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  font-weight: var(--weight-ui-md-strong);
  line-height: var(--leading-ui-md);
  color: var(--color-error);
}

.bip-mismatch-heading--held {
  color: var(--color-on-surface);
}

.bip-mismatch-location {
  margin-left: var(--space-panel-inline);
  font-weight: var(--weight-ui-md);
  color: var(--color-on-surface-variant);
}

.bip-pairs {
  padding: 0 13px; /* aura-allow-spacing: 1px frame border sits inside the 14px inset */
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface);
}

.bip-pair {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  column-gap: calc(var(--space-unit) * 2);
  padding: calc(var(--space-unit) * 1) 0;
  border-top: 1px solid var(--color-outline);
}

/* LibraryMode's `.mode` scroller pads its top by --space-panel-block; WebKit sticks below that padding. */
.bip-pair--head {
  position: sticky;
  top: calc(-1 * var(--space-panel-block));
  border-top: none;
  border-bottom: 1px solid var(--color-outline);
  background: var(--color-surface);
  color: var(--color-on-surface-variant);
}

.bip-pair--head + .bip-pair {
  border-top: none;
}

.bip-cell {
  display: flex;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  min-width: 0;
}

.bip-cell-num {
  flex: none;
  min-width: calc(var(--space-unit) * 3);
  text-align: right;
  color: var(--color-on-surface-variant);
}

.bip-cell-text {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}

.bip-cell-empty,
.bip-pair--dropped .bip-cell--target .bip-cell-text {
  color: var(--color-on-surface-variant);
}

.bip-pair--dropped .bip-cell--target .bip-cell-text {
  text-decoration: line-through;
}

.bip-mark {
  flex: none;
  appearance: none;
  border: none;
  background: none;
  padding: 0;
  border-bottom: 1px solid var(--color-outline);
  cursor: pointer;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
  white-space: nowrap;
}

.bip-mark:hover {
  color: var(--color-on-surface);
  border-bottom-color: var(--color-on-surface-variant);
}

.bip-mark:focus-visible {
  outline: none;
  color: var(--color-on-surface);
  border-bottom-color: var(--color-primary);
}

.bip-mark:disabled {
  cursor: default;
  color: var(--color-outline);
}

.bip-mismatch-caret-line {
  margin: 0;
  padding: calc(var(--space-unit) * 1) 13px 0; /* aura-allow-spacing: 1px frame border sits inside the 14px inset */
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.bip-caret-line {
  font-family: var(--face-ui-sm);
  color: var(--color-on-surface);
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}

.bip-mismatch-heading-row {
  display: flex;
  align-items: center;
  gap: calc(var(--space-unit) * 1);
  min-height: calc(var(--space-unit) * 6);
  padding: 0 13px; /* aura-allow-spacing: 1px frame border sits inside the 14px inset */
  border-bottom: 1px solid var(--color-outline);
  background: var(--color-background);
}

.bip-mismatch-heading-row .bip-mismatch-heading {
  flex: 1;
  margin: 0;
}

.bip-cut-stop {
  display: inline-flex;
  box-sizing: border-box;
  height: calc(var(--space-unit) * 4);
  align-items: center;
  justify-content: center;
  vertical-align: middle;
  border-bottom: 2px solid transparent;
}

.bip-cut-target {
  width: calc(var(--space-unit) * 3);
  margin: 0;
  padding: 0;
  border-top: 0;
  border-right: 0;
  border-left: 0;
  background: none;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
  cursor: pointer;
}

.bip-cut-target:hover,
.bip-cut-target[aria-pressed='true'] {
  color: var(--color-on-surface);
}

.bip-cut-target:disabled {
  cursor: default;
}

.bip-cut-end {
  width: var(--space-unit);
  color: var(--color-on-surface);
}

.bip-cut-aimed {
  color: var(--color-on-surface);
  border-bottom-color: var(--color-on-surface);
}

.bip-mismatch-proposal {
  margin: 0;
  padding: calc(var(--space-unit) * 1) 13px 0; /* aura-allow-spacing: 1px frame border sits inside the 14px inset */
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.bip-mismatch-row-actions {
  display: flex;
  gap: calc(var(--space-unit) * 1);
  padding: calc(var(--space-unit) * 1) 13px; /* aura-allow-spacing: 1px frame border sits inside the 14px inset */
  border-top: 1px solid var(--color-outline);
}

.bip-mismatch-row-actions:empty {
  display: none;
}

.bip-mismatch-hint {
  margin: 0;
  padding: 0 13px calc(var(--space-unit) * 1); /* aura-allow-spacing: 1px frame border sits inside the 14px inset */
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.bip-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  margin-top: var(--space-panel-block);
}

.bip-tier-empty-reason {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}
</style>
