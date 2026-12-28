<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, reactive, ref, useTemplateRef, watch } from 'vue'
import { t, tError } from './i18n'
import { dispatch } from './commands'
import { commandTitle, shortcutDisplayFor } from './config/shortcutsState'
import { focusReturnTargetOnOpen } from './commands/focus'
import { takeRecordedImportOpener } from './importOpener'
import { groupThousands, importFileName } from './importFormat'
import { aiUsageLine } from './aiUsageLine'
import { quickAiAutoEnabled, quickAiConfigReadiness, refreshQuickAiConfigReadiness } from './quickAiConfigState'
import { useSelectionSurface } from './panels/selectionContract'
import ChapterOrigin from './ChapterOrigin.vue'
import SelectMenu from './SelectMenu.vue'
import ConfigRow from './importPreview/ConfigRow.vue'
import DocxShapeSwitch from './importPreview/DocxShapeSwitch.vue'
import { switchDocxPreviewShape } from './modes/libraryImport'
import {
  importPreviewDocxSwitchBusy,
  importPreviewDocxSwitchError,
  importPreviewIsDocx,
} from './importPreviewState'
import { genreChoices, genreLabel } from './modes/libraryWorkCard'
import SourceLangChips from './modes/SourceLangChips.vue'
import {
  addImportPreviewCleanupRule,
  cancelImportPreviewCleanupDeletePending,
  commitImportPreviewChapterOrigin,
  deleteImportPreviewCleanupRule,
  editImportPreviewCleanupRule,
  importPreview,
  importPreviewBlockActionError,
  importPreviewBlockFocusedIndex,
  importPreviewBlockTranslationAt,
  importPreviewBlockTranslations,
  importPreviewQuickAutoPaused,
  importPreviewQuickBatchBusyElsewhere,
  importPreviewQuickBatchNote,
  importPreviewQuickBatchPendingCount,
  importPreviewQuickBatchRunning,
  importPreviewQuickBatchUsage,
  setImportPreviewVisibleBlocks,
  importPreviewBlockRows,
  importPreviewFocusedBand,
  setImportPreviewBandFocus,
  importPreviewBlockRangeMissingStartNotice,
  importPreviewBlockRangeConfirming,
  importPreviewBlockRangeStart,
  importPreviewBlockToggling,
  setImportPreviewBlockFocus,
  importPreviewCanConfirm,
  importPreviewChapterCursor,
  importPreviewChapterDetailError,
  importPreviewChapterDetailLoading,
  importPreviewChapterFilterActive,
  importPreviewChapterOriginError,
  importPreviewChapterPatternError,
  importPreviewChapterPatternKind,
  importPreviewChapterPatternSending,
  importPreviewChapterPatternText,
  importPreviewCleanupActionError,
  importPreviewCleanupAdding,
  importPreviewCleanupDeletePendingKey,
  importPreviewCleanupDeleting,
  importPreviewCleanupSavingEdit,
  importPreviewCleanupToggling,
  importPreviewConfirmError,
  importPreviewConfirming,
  importPreviewDestinationWorkId,
  importPreviewDomainLogDomainCount,
  importPreviewCurrentChapterOrigin,
  importPreviewFileImportBusy,
  importPreviewFileImportError,
  importPreviewGlossaryEstimate,
  importPreviewFileItems,
  importPreviewImageDownloadCancelling,
  importPreviewImageProgress,
  importPreviewIsOpen,
  importPreviewJumpToCleanupRulesSignal,
  importPreviewLastSubmittedFrom,
  importPreviewLoadError,
  importPreviewOpenPickerSignal,
  importPreviewPageProgress,
  importPreviewPendingGenre,
  importPreviewPendingName,
  importPreviewPendingSourceLang,
  importPreviewSourceLangAuto,
  importPreviewSplitPatternApplies,
  importPreviewTotalChars,
  setImportPreviewPendingGenre,
  setImportPreviewPendingName,
  setImportPreviewSourceLang,
  setImportPreviewStripForcedOpen,
  importPreviewSelectedBlocks,
  importPreviewSelectedCandidate,
  importPreviewSelectedChapters,
  importPreviewSelectedCleanup,
  importPreviewSelectedEncoding,
  importPreviewStatus,
  importPreviewStripIsOpen,
  importPreviewUrlDuplicatesDropped,
  importPreviewUrlImportBusy,
  importPreviewUrlImportError,
  importPreviewUrlItems,
  importPreviewUrlListHasBrokenItem,
  removeImportPreviewFileItem,
  removeImportPreviewUrlItem,
  reloadImportPreviewUrlItem,
  selectImportPreviewCandidate,
  setImportPreviewChapterPattern,
  toggleImportPreviewCleanupRule,
} from './importPreviewState'
import type { IpcError } from './i18n'
import type {
  BlockWire,
  ChapterPatternKindWire,
  ChapterSplitPreviewEntryWire,
  CleanupRuleKindWire,
  CleanupRuleReportWire,
  CleanupRuleTierWire,
  CleanupSpanWire,
  ImportConfidence,
  ReviewCauseWire,
} from './config/project'

/**
 * 🔴 SỬA (vòng rà đối kháng 2, mục 22) — hai hàm này thay cho việc GHÉP CHUỖI khoá i18n
 * bằng nội suy (`` `mode.library.preview.confidence_${…}` ``): một khoá dựng bằng nội suy vô
 * hình với BẤT KỲ cổng nào quét mã tìm literal `t('…')`/`` t(`…`) `` cố định (kể cả
 * `check:i18n`) — xoá nhầm một khoá `confidence_high` ở `vi.json` không lộ ra ở đây, chỉ lộ
 * lúc CHẠY THẬT. `switch` cạn (không nhánh `default`) buộc trình biên dịch TypeScript báo lỗi
 * nếu [`ImportConfidence`] thêm một biến thể
 * mới mà quên cập nhật ở đây — cùng an toàn của một BẢNG dữ liệu, không phải một chuỗi ghép.
 */
function confidenceMessageKey(confidence: ImportConfidence): string {
  switch (confidence) {
    case 'self_declared':
      return 'mode.library.preview.confidence_self_declared'
    case 'high':
      return 'mode.library.preview.confidence_high'
    case 'low':
      return 'mode.library.preview.confidence_low'
  }
}

/**
 * Tầng chuẩn hoá (Story 6.4, FR124/FR125) KHÔNG có bản dựng để hiện vì đúng MỘT trong hai lý
 * do — chưa CHỌN ứng viên nào (dải rỗng thật, nhánh tự khai `AlreadyText`/rỗng) hoặc ứng
 * viên ĐANG chọn "không ra chữ" (`candidate.normalized === null`, đồng bộ `preview === null`).
 */
function normalizedTierEmptyReason(): 'no_candidate' | 'undecodable' {
  return importPreviewSelectedCandidate.value === null ? 'no_candidate' : 'undecodable'
}

/**
 * Tầng làm sạch (Story 6.5) KHÔNG có bản dựng để hiện vì đúng MỘT trong hai lý do — CÙNG hai
 * lý do và CÙNG điều kiện với tầng chuẩn hoá ([`normalizedTierEmptyReason`]):
 * `candidate.cleanup`/`self_declared_cleanup` đồng bộ `null` với `candidate.normalized`/
 * `self_declared_normalized` (cả hai tính từ CÙNG lượt chạy chuỗi thật cho ứng viên đó).
 */
function cleanupTierEmptyMessageKey(reason: 'no_candidate' | 'undecodable'): string {
  switch (reason) {
    case 'no_candidate':
      return 'mode.library.preview.tier_cleanup_empty_no_candidate'
    case 'undecodable':
      return 'mode.library.preview.tier_cleanup_empty_undecodable'
  }
}

/** Một mảnh của văn bản tầng 3, cộng việc mảnh đó có bị MỘT (hoặc nhiều) luật ĐANG BẬT phủ
 * hay không — Story 6.5. Điểm mã, cùng quy ước `SegmentTermSpan`/`GridPanel.vue`. */
type CleanupTextPiece = { text: string; struck: boolean; rules: { tier: CleanupRuleTierWire; id: number }[] }

/**
 * Cắt `text` thành các mảnh LIỀN NHAU theo biên của `spans` (điểm mã, nửa-mở `[start,
 * end)`) — mỗi mảnh HOẶC hoàn toàn bị phủ HOÀN TOÀN không bị phủ, không bao giờ NỬA mảnh.
 * `spans` đã được Rust lọc còn ĐÚNG luật ĐANG BẬT (`commands::project::build_cleanup_preview_wire`),
 * nên "bị phủ" ở đây LUÔN đồng nghĩa "sẽ bị xoá khi xác nhận".
 *
 * Hai luật khớp CHỒNG NHAU (AD-18 hợp nhất, không khử trùng lặp trong `spans`) vẫn chỉ tạo
 * ĐÚNG một dải "bị phủ" ở đây — `some()` không đếm số luật, chỉ hỏi CÓ hay KHÔNG.
 */
function cleanupPiecesOf(text: string, spans: readonly CleanupSpanWire[]): CleanupTextPiece[] {
  if (spans.length === 0) return [{ text, struck: false, rules: [] }]
  const codepoints = [...text]
  if (codepoints.length === 0) return [{ text, struck: false, rules: [] }]

  const boundarySet = new Set<number>([0, codepoints.length])
  for (const span of spans) {
    boundarySet.add(Math.max(0, Math.min(span.start, codepoints.length)))
    boundarySet.add(Math.max(0, Math.min(span.end, codepoints.length)))
  }
  const boundaries = [...boundarySet].sort((a, b) => a - b)

  const pieces: CleanupTextPiece[] = []
  for (let i = 0; i < boundaries.length - 1; i += 1) {
    const start = boundaries[i]
    const end = boundaries[i + 1]
    if (start === end) continue
    const covering = spans.filter((span) => span.start <= start && end <= span.end)
    const rules: CleanupTextPiece['rules'] = []
    for (const span of covering) {
      if (!rules.some((rule) => rule.tier === span.tier && rule.id === span.id)) {
        rules.push({ tier: span.tier, id: span.id })
      }
    }
    pieces.push({ text: codepoints.slice(start, end).join(''), struck: covering.length > 0, rules })
  }
  return pieces
}

/** Mảnh văn bản của khối làm sạch ĐANG HIỆN — `[]` khi tầng này rỗng (xem
 * [`cleanupTierEmptyMessageKey`]). */
const cleanupPieces = computed<CleanupTextPiece[]>(() => {
  const cleanup = importPreviewSelectedCleanup.value
  if (cleanup === null || cleanup.text === '') return []
  return cleanupPiecesOf(cleanup.text, cleanup.spans)
})

function strikeLabelOf(piece: CleanupTextPiece): string {
  const rules = importPreviewSelectedCleanup.value?.rules ?? []
  return piece.rules
    .map((key) => {
      const rule = rules.find((r) => r.tier === key.tier && r.id === key.id)
      if (rule === undefined) return ''
      return t('mode.library.preview.cleanup_strike_label', {
        pattern: rule.pattern,
        kind: t(rule.kind === 'regex' ? 'mode.library.preview.cleanup_kind_regex' : 'mode.library.preview.cleanup_kind_literal'),
        tier: t(cleanupTierLabelKey(rule.tier)),
      })
    })
    .filter((label) => label !== '')
    .join('; ')
}

function blockPiecesOf(block: BlockWire): CleanupTextPiece[] {
  return cleanupPiecesOf(blockPlainText(block), block.cleanup_spans)
}

function cleanupTierLabelKey(tier: CleanupRuleTierWire): string {
  return tier === 'global' ? 'mode.library.preview.cleanup_tier_global' : 'mode.library.preview.cleanup_tier_work'
}

/** Handler `@change` của tick bật/tắt một luật — `<input type="checkbox">` nằm ngoài phạm vi
 * Kiểm A của `check:commands` (chỉ canh `@click`), cùng tiền lệ dải bảng mã. */
function onToggleCleanupRule(rule: CleanupRuleReportWire, event: Event): void {
  const target = event.target
  if (!(target instanceof HTMLInputElement)) return
  void toggleImportPreviewCleanupRule(rule.tier, rule.id, target.checked)
}

/** Khoá `${tier}:${id}` của DÒNG này — cùng phép dựng của `importPreviewState.ts::cleanupRuleKey`
 * (không export hàm đó; so bằng chuỗi ở đây là đủ, template chỉ cần một vị từ true/false). */
function ruleKey(rule: CleanupRuleReportWire): string {
  return `${rule.tier}:${rule.id}`
}

/** Dòng này đang ở NHỊP HAI (chờ bấm lại để xoá thật) hay chưa — khuôn
 * `GlossaryManageOverlay.vue::manageDeletePending`. */
function isDeletePending(rule: CleanupRuleReportWire): boolean {
  return importPreviewCleanupDeletePendingKey.value === ruleKey(rule)
}

/** Khoá i18n của nút xoá — `switch` cạn (thật ra hai nhánh, đủ để cạn), khuôn
 * `cleanupTierLabelKey`: KHÔNG ghép chuỗi bằng nội suy, để `check:i18n` thấy được literal. */
function cleanupDeleteLabelKey(pending: boolean): string {
  return pending
    ? 'mode.library.preview.cleanup_delete_rule_confirm'
    : 'mode.library.preview.cleanup_delete_rule'
}

function cleanupDeleteAriaLabelKey(pending: boolean): string {
  return pending
    ? 'mode.library.preview.cleanup_delete_rule_confirm_aria_label'
    : 'mode.library.preview.cleanup_delete_rule_aria_label'
}

function onDeleteCleanupRule(rule: CleanupRuleReportWire): void {
  void deleteImportPreviewCleanupRule(rule.tier, rule.id)
}

/** Luật đang được SỬA — `null` khi không luật nào đang mở form sửa. Cùng khuôn "một chế độ
 * sửa nội tuyến" của `GlossaryImportOverlay.vue`. */
const editingRule = ref<{ tier: CleanupRuleTierWire; id: number } | null>(null)
const editPattern = ref('')
const editKind = ref<CleanupRuleKindWire>('literal')

function isEditingRule(rule: CleanupRuleReportWire): boolean {
  return editingRule.value !== null && editingRule.value.tier === rule.tier && editingRule.value.id === rule.id
}

function onStartEditCleanupRule(rule: CleanupRuleReportWire): void {
  editingRule.value = { tier: rule.tier, id: rule.id }
  editPattern.value = rule.pattern
  editKind.value = rule.kind
  // Đổi ý sang SỬA khi một hàng KHÁC đang ở nhịp "chờ xác nhận xoá" — tan trạng thái đó, đúng
  // khuôn `discardOpenEdit` của Glossary (một hành động mới làm nhịp chờ cũ hết hiệu lực).
  cancelImportPreviewCleanupDeletePending()
}

function onCancelEditCleanupRule(): void {
  editingRule.value = null
  editPattern.value = ''
}

async function onSaveEditCleanupRule(): Promise<void> {
  const target = editingRule.value
  if (target === null || editPattern.value.trim() === '') return
  await editImportPreviewCleanupRule(target.tier, target.id, editPattern.value, editKind.value)
  editingRule.value = null
  editPattern.value = ''
}

/**
 * Ô "＋ thêm luật mới" — Story 6.5, khuôn mockup `web-import.html:355`.
 *
 * 🔴 **KHÔNG ô chọn tầng — CHỈ tạo luật tầng Toàn cục (vòng rà 2026-09-06, phán quyết Ice).**
 * `commands::project::store_for_tier` (qua `commands::cleanup`) phân giải tầng Tác phẩm từ
 * `OpenWorkState` — Tác phẩm ĐANG MỞ. Lượt nhập Library (nơi lớp phủ này sống) đang TẠO một
 * Tác phẩm CHƯA TỒN TẠI, nên một ô chọn "Tác phẩm" ở màn này hoặc trượt với
 * `cleanup.work_tier_unavailable`, hoặc — tệ hơn — âm thầm đính luật vào `project.db` của một
 * Tác phẩm KHÁC đang mở (đúng lớp "luật ẩn xoá nhầm" mà FR124 tồn tại để chặn). Nửa ĐỌC/hợp
 * nhất của tầng Tác phẩm giữ NGUYÊN (`ScopeResolver::apply_merge` không đổi) — chỉ bề mặt
 * SOẠN ở màn này bị thu hẹp. Ghi nợ có chủ ở `deferred-work.md` cho việc soạn luật tầng Tác
 * phẩm (cần một bề mặt riêng, sau khi Tác phẩm đã tồn tại — ví dụ màn Cài đặt của chính
 * Tác phẩm đó, không phải màn xem trước NHẬP).
 */
const newRulePattern = ref('')
const newRuleKind = ref<CleanupRuleKindWire>('literal')

async function onAddCleanupRule(): Promise<void> {
  if (newRulePattern.value.trim() === '') return
  await addImportPreviewCleanupRule('global', newRulePattern.value, newRuleKind.value)
  newRulePattern.value = ''
}

/**
 * Tầng tách Chương (tầng 4, Story 6.6) — CÙNG điều kiện rỗng với tầng làm sạch
 * ([`normalizedTierEmptyReason`]): `candidate.chapters`/`self_declared_chapters` đồng bộ
 * `null` với `candidate.cleanup`/`self_declared_cleanup` (cả hai tính từ CÙNG lượt chạy
 * chuỗi thật cho ứng viên đó).
 */
function chaptersTierEmptyMessageKey(reason: 'no_candidate' | 'undecodable'): string {
  switch (reason) {
    case 'no_candidate':
      return 'mode.library.preview.tier_chapters_empty_no_candidate'
    case 'undecodable':
      return 'mode.library.preview.tier_chapters_empty_undecodable'
  }
}

/**
 * Ô nhập mẫu phân tách Chương — bản NHÁP cục bộ, đồng bộ MỘT CHIỀU từ state module (reset
 * khi mở lượt xem trước mới/huỷ/xác nhận — §Ask First spec 6.6: KHÔNG nhớ mẫu giữa hai lượt
 * nhập). Hành động chỉ gửi lên Rust ở `@change` (mất tiêu điểm/Enter cho ô chữ, chọn lại cho
 * ô kind) — KHÔNG mỗi phím gõ, đúng "MỘT vòng IPC" của §I/O Matrix spec 6.6.
 */
const chapterPatternDraft = ref(importPreviewChapterPatternText.value)
const chapterPatternKindDraft = ref<ChapterPatternKindWire>(importPreviewChapterPatternKind.value)

watch(importPreviewChapterPatternText, (value) => {
  chapterPatternDraft.value = value
})
watch(importPreviewChapterPatternKind, (value) => {
  chapterPatternKindDraft.value = value
})

const cleanupKindOptions = computed(() => [
  { value: 'literal', label: t('mode.library.preview.cleanup_kind_literal') },
  { value: 'regex', label: t('mode.library.preview.cleanup_kind_regex') },
])

function onChapterPatternChange(): void {
  void setImportPreviewChapterPattern(chapterPatternDraft.value, chapterPatternKindDraft.value)
}

/**
 * Sắp theo độ dài — ĐƯỜNG DUY NHẤT để chỗ bắt nhầm tự lộ ra (AC5 spec 6.6, §Design Notes "Vì
 * sao KHÔNG có cờ đáng ngờ"). State HIỂN THỊ THUẦN, không một lượt IPC nào — Rust đã cấp sẵn
 * độ dài của MỌI Chương. Toggle qua `@change` của một checkbox (không `@click`, AD-34).
 */
const chapterSortByLength = ref(false)

function onToggleChapterSortByLength(event: Event): void {
  const target = event.target
  if (!(target instanceof HTMLInputElement)) return
  chapterSortByLength.value = target.checked
}

/** MỌI Chương, sắp NGẮN NHẤT trước — 14 mảnh 38-51 chữ lên đầu danh sách giữa những mảnh
 * 4.000 chữ (đúng ví dụ §Design Notes spec 6.6). */
const chapterEntriesSortedByLength = computed<ChapterSplitPreviewEntryWire[]>(() => {
  const chapters = importPreviewSelectedChapters.value
  if (chapters === null) return []
  return [...chapters.chapters].sort((a, b) => a.length - b.length)
})

/**
 * **THÊM (Story 6.10)** — bốn nhãn nguyên nhân *cần xem*, `switch` cạn (khuôn
 * [`confidenceMessageKey`] — bốn khoá literal riêng, `check:i18n` phải thấy được).
 */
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

/**
 * **THÊM (Story 6.10)** — một hàng của danh sách RENDER được, sau khi đã áp SẮP XẾP + LỌC +
 * CO GỌN. Một discriminated union (thay vì ba mảng `first`/`last`/`showEllipsis` rời) để MỘT
 * `v-for` DUY NHẤT vẽ được cả hàng Chương lẫn hàng `⋯` — đóng nợ "hợp nhất ba nhánh `v-for`"
 * (§Task list spec 6.10) TRƯỚC khi thêm chiều lọc thứ ba, đúng thứ tự spec đòi.
 */
type ChapterRenderRow = { kind: 'entry'; entry: ChapterSplitPreviewEntryWire } | { kind: 'ellipsis' }

/**
 * **THÊM (Story 6.10)** — `true` ⇒ hiện ĐỦ danh sách, không co gọn ba-đầu/`⋯`/ba-cuối. Sắp
 * theo độ dài (Story 6.6) và bộ lọc "cần xem" (Story 6.10) đều cần nhìn thấy MỌI hàng đang có
 * — co gọn một trong hai chế độ đó lại đúng là khuyết tật mà §Design Notes spec 6.10 "Vì sao
 * bộ lọc bật thì bỏ co gọn" mô tả (một `id` cho hàng đã bị lọc/nằm ngoài cửa sổ khỏi DOM ⇒
 * `aria-activedescendant` treo).
 *
 * 🔵 **THÊM nhánh thứ ba — con trỏ (`⌥←`/`⌥→`) đứng giữa vùng bị co gọn.** Đóng nợ 6.10a
 * *"con trỏ Chương VÔ HÌNH khi Chương đang chọn rơi vào phần bị co gọn"* NGAY TRÊN danh sách
 * này (§Design Notes spec 6.10), thay vì dựng một bề mặt thứ hai: khung nhìn mặc định chỉ
 * render `[0,3)` và `[N-3,N)` — một con trỏ nằm NGOÀI hai dải đó (`3 <= cursor < N-3`) không
 * có hàng nào trên DOM để mà trỏ tới, bất kể story này có tồn tại hay không.
 */
const chaptersShowAll = computed<boolean>(() => {
  if (chapterSortByLength.value || importPreviewChapterFilterActive.value) return true
  const chapters = importPreviewSelectedChapters.value
  if (chapters === null) return false
  const cursor = importPreviewChapterCursor.value
  return cursor >= 3 && cursor < chapters.chapter_count - 3
})

/**
 * Danh sách RENDER được của tầng 4 — MỘT nguồn sự thật cho cả `<ul>` LẪN [`currentChapterDomId`]
 * ngay dưới, thay ba nhánh `v-for` cũ (`chapterEntriesSortedByLength`/`.first`/`.last`).
 * Thứ tự áp: sắp xếp (nếu bật) → lọc "cần xem" (nếu bật) → co gọn (CHỈ khi cả hai đều tắt và
 * N > 6, đúng Task list spec 6.6).
 */
const chapterEntriesRendered = computed<ChapterRenderRow[]>(() => {
  const chapters = importPreviewSelectedChapters.value
  if (chapters === null) return []
  const sorted = chapterSortByLength.value ? chapterEntriesSortedByLength.value : chapters.chapters
  const filtered = importPreviewChapterFilterActive.value ? sorted.filter((entry) => entry.needs_review) : sorted

  if (chaptersShowAll.value || filtered.length <= 6) {
    return filtered.map((entry) => ({ kind: 'entry', entry }) as const)
  }
  const first = filtered.slice(0, 3).map((entry) => ({ kind: 'entry', entry }) as const)
  const last = filtered.slice(-3).map((entry) => ({ kind: 'entry', entry }) as const)
  return [...first, { kind: 'ellipsis' } as const, ...last]
})

/**
 * **THÊM (Story 6.10a)** — `id` DOM ổn định của một hàng tầng 4, dùng cho
 * `aria-activedescendant` — cùng khuôn `blockDomId` (Story 6.9). Khoá theo `ord` (1-based,
 * ổn định qua mọi lượt sắp xếp lại), KHÔNG theo chỉ số mảng (đổi khi sắp theo độ dài).
 */
function chapterDomId(ord: number): string {
  return `ip-chapter-${ord}`
}

/**
 * `id` của Chương con trỏ đang chọn, CHỈ khi nó thật sự có mặt trong khung nhìn ĐANG HIỆN —
 * `aria-activedescendant` trỏ vào một `id` không tồn tại là vô nghĩa với trình đọc màn hình
 * (con trỏ có thể đứng ở một Chương bị khung nhìn mặc định CO GỌN elide, hoặc — Story 6.10 —
 * bị chính bộ lọc "cần xem" lọc khỏi DOM). `undefined` (bỏ thuộc tính) an toàn hơn một tham
 * chiếu treo.
 */
const currentChapterDomId = computed<string | null>(() => {
  const ord = importPreviewChapterCursor.value + 1
  return chapterEntriesRendered.value.some((row) => row.kind === 'entry' && row.entry.ord === ord)
    ? chapterDomId(ord)
    : null
})

/** `<ul role="listbox">` của tầng 4 — cùng khuôn `blocksList` (Story 6.9): template ref RIÊNG
 * để `.focus()` được khi con trỏ dời, điều kiện để `aria-activedescendant` có nghĩa với
 * trình đọc màn hình (ARIA 1.2 chỉ tôn trọng thuộc tính đó trên phần tử ĐANG giữ tiêu điểm
 * DOM thật). */
const chaptersList = useTemplateRef<HTMLElement>('chaptersList')

let keepViewOnChapterMove = false

// The chapter list sits below the block tier: following it would pull ‹ › from under the pointer.
function holdViewForChapterMove(): void {
  keepViewOnChapterMove = true
}

function releaseViewForChapterMove(): void {
  keepViewOnChapterMove = false
}

/** `⌥←`/`⌥→` — cuộn Chương mới vào tầm nhìn VÀ chuyển tiêu điểm DOM sang `<ul>`, cùng khuôn
 * `watch(importPreviewBlockFocusedIndex, ...)` ngay dưới. No-op khi Chương hiện tại bị khung
 * nhìn mặc định elide (`currentChapterDomId === null`) — không có gì trên DOM để mà cuộn tới. */
watch(importPreviewChapterCursor, () => {
  if (keepViewOnChapterMove) {
    keepViewOnChapterMove = false
    // The block list unmounts while the Chapter loads; focus on body would kill the scrim's keys.
    focusHome()
    return
  }
  void nextTick(() => {
    const id = currentChapterDomId.value
    if (id === null) return
    document.getElementById(id)?.scrollIntoView({ block: 'nearest' })
    chaptersList.value?.focus()
  })
})

/** **THÊM (Story 6.10)** — cuộn tới hàng con trỏ đang chọn khi cờ SẮP XẾP hoặc LỌC đổi (tập
 * hàng đang render vừa đổi dưới chân con trỏ) — cùng thân với watch ngay trên, tách riêng vì
 * nguồn kích hoạt khác hẳn (đổi TẬP HÀNH ĐANG HIỆN, không đổi CON TRỎ). */
watch([chapterSortByLength, importPreviewChapterFilterActive], () => {
  void nextTick(() => {
    const id = currentChapterDomId.value
    if (id === null) return
    document.getElementById(id)?.scrollIntoView({ block: 'nearest' })
    chaptersList.value?.focus()
  })
})

/** 🔴 UX-DR17 — trả tiêu điểm về chỗ cũ. Khuôn và lý lẽ chép từ `GlossaryImportOverlay.vue`. */
let returnFocusTo: HTMLElement | null = null

const panel = useTemplateRef<HTMLElement>('panel')
// Lớp phủ chứa bản dựng thật của nội dung đang nhập (không phải nguồn từ điển).
useSelectionSurface(panel, 'display')

const mainScroll = useTemplateRef<HTMLElement>('mainScroll')

// PageDown and the arrows scroll only from inside the text column.
function focusHome(): void {
  ;(mainScroll.value ?? panel.value)?.focus({ preventScroll: true })
}

watch(importPreviewIsOpen, (open) => {
  if (open) {
    returnFocusTo = takeRecordedImportOpener() ?? focusReturnTargetOnOpen('[data-import-preview-open]')
    void nextTick(focusHome)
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
    console.warn('[import-preview] focus-return target is gone; focus falls back to body.')
  })
})

function onCandidateChange(encoding: string, event: Event): void {
  const target = event.target
  if (!(target instanceof HTMLInputElement) || !target.checked) return
  selectImportPreviewCandidate(encoding)
}

/**
 * **THÊM (Story 6.7)** — tải lại/bỏ MỘT mục của danh sách URL. Tham số `index` không diễn
 * đạt được qua `dispatch('<id>')` (không nhận tham số) — thao tác mang tham số đi qua
 * `@submit`, cùng khuôn `onDeleteCleanupRule`/`onStartEditCleanupRule` ngay trên.
 */
function onReloadUrlItem(index: number): void {
  void reloadImportPreviewUrlItem(index)
}
function onRemoveUrlItem(index: number): void {
  void removeImportPreviewUrlItem(index)
}

/**
 * **THÊM (Story 6.6b)** — bỏ MỘT tệp khỏi danh sách đang mở. Cùng lý do `onRemoveUrlItem`
 * ngay trên: `index` không diễn đạt được qua `dispatch('<id>')`, nên thao tác mang tham số
 * đi qua `@submit`, KHÔNG `@click` (`check:commands` Kiểm A chỉ canh `@click`).
 */
function onRemoveFileItem(index: number): void {
  void removeImportPreviewFileItem(index)
}

/**
 * 🔴 Vòng rà đối kháng 2, mục 4 — CHẶN THỊ GIÁC, lớp phòng thủ THỨ HAI. Lớp CHÍNH sống ở
 * `importPreviewState.ts::cancelImportPreview` (no-op khi `importPreviewConfirming`) — hàm
 * đó đóng cửa sổ đua triệt để, bất kể tầng `.vue` có gọi tới hay không. Chặn ở đây chỉ để
 * `Esc` không phát một `dispatch` vô ích trong lúc phím tắt khác (Tab) vẫn cần chạy —
 * `@keydown` nằm ngoài Kiểm A của `check:commands` (chỉ canh `@click`), nên một hàm thay vì
 * `dispatch(...)` trần ở đây không phải một lỗ hổng.
 */
function onEscapeCancel(): void {
  if (importPreviewConfirming.value) return
  if (importPreviewQuickBatchRunning.value) {
    dispatch('import.preview.quick_translate_cancel')
    return
  }
  dispatch('import.preview.cancel')
}

/**
 * ═══════════════════════════════════════════════════════════════════════════════
 * Story 6.9 — sửa ranh giới bóc bằng bàn phím (FR123)
 * ═══════════════════════════════════════════════════════════════════════════════
 *
 * Hai số ở đầu tầng — đếm CỤC BỘ trên `importPreviewSelectedBlocks.value.blocks` (dữ liệu đã
 * áp override, Rust đã tính `kept` HIỆU LỰC — không tính lại gì ở đây, chỉ đếm).
 */
const tier2Counts = computed<{ kept: number; excluded: number } | null>(() => {
  const blocks = importPreviewSelectedBlocks.value?.blocks
  if (blocks === undefined) return null
  let kept = 0
  for (const block of blocks) {
    if (block.kept) kept += 1
  }
  return { kept, excluded: blocks.length - kept }
})

/** **THÊM (Story 6.10a)** — tổng số Chương của lượt xem trước hiện hành, `0` khi chưa có gì
 * để đếm (đường tệp/dán tay không mẫu, hoặc chưa có `preview`) — dùng để quyết định có hiện
 * ghi chú vị trí con trỏ (`ip-chapter-cursor-note`) hay không. */
const chapterCursorTotal = computed<number>(() => importPreviewSelectedChapters.value?.chapter_count ?? 0)

/**
 * `true` ⇔ mẫu ĐÃ ÁP (không phải ô nháp còn đang gõ) là `regex` mở đầu bằng `^` VÀ chỉ nhận
 * ra ĐÚNG một Chương. `^` khớp đầu MỖI DÒNG (`multi_line(true)` luôn bật, `chapterpattern.rs`),
 * nhưng bước làm sạch nối dòng chạy TRƯỚC bước tách Chương trong thứ tự AD-39 (giữ nguyên,
 * không đổi thứ tự) — thiếu một dòng trống ngăn cách, tiêu đề Chương bị nối vào đoạn văn
 * TRƯỚC nó và không còn đứng đầu dòng nữa, nên `^` chỉ còn khớp Chương ĐẦU (vị trí 0 của toàn
 * văn bản). Chỉ hiện cho `kind === 'regex'` — `'literal'` không hề đọc `^` như một neo, nên
 * nguyên nhân này không áp dụng.
 */
const chapterPatternAnchoredSingleChapterHint = computed<boolean>(
  () =>
    importPreviewChapterPatternKind.value === 'regex' &&
    importPreviewChapterPatternText.value.startsWith('^') &&
    importPreviewSelectedChapters.value?.chapter_count === 1,
)

/** Ba vạch lề hiển thị — `switch` cạn, cùng khuôn [`confidenceMessageKey`]
 * (không ghép chuỗi khoá bằng nội suy). */
function blockStateMessageKey(block: BlockWire): string {
  if (!block.kept) return 'mode.library.preview.tier2_state_dropped'
  return block.confirmed
    ? 'mode.library.preview.tier2_state_kept_confirmed'
    : 'mode.library.preview.tier2_state_kept_guessed'
}

/** Class CSS của một khối — vạch lề (border-left) đổi màu theo TRẠNG THÁI, tiêu điểm bàn
 * phím đổi RIÊNG (khối `primary`, §Always spec 6.9: không qua `box-shadow`, Kiểm F cấm tuyệt
 * đối). Hai điều kiện ĐỘC LẬP — một khối có thể VỪA `dropped` VỪA đang giữ tiêu điểm. */
function blockStateClass(block: BlockWire, index: number): Record<string, boolean> {
  return {
    'ip-block-dropped': !block.kept,
    'ip-block-kept-guessed': block.kept && !block.confirmed,
    'ip-block-kept-confirmed': block.kept && block.confirmed,
    'ip-block-focused': index === importPreviewBlockFocusedIndex.value && importPreviewFocusedBand.value === null,
  }
}

const blockActionsDisabled = computed<boolean>(
  () =>
    importPreviewChapterCursor.value > 0 ||
    importPreviewBlockToggling.value ||
    importPreviewBlockRangeConfirming.value ||
    importPreviewConfirming.value,
)

function blockActionTitle(id: 'import.preview.block_toggle_kept' | 'import.preview.block_mark_range_start' | 'import.preview.block_confirm_range'): string {
  return importPreviewChapterCursor.value > 0
    ? t('mode.library.preview.tier2_action_first_chapter_only')
    : commandTitle(id)
}

/** `id` DOM ổn định của một khối — dùng cho `aria-activedescendant`, cùng khuôn
 * `GlossaryManageOverlay.vue::manageOptionId`. */
function blockDomId(index: number): string {
  return `ip-block-${index}`
}

function blockAt(index: number): BlockWire {
  return (importPreviewSelectedBlocks.value?.blocks ?? [])[index]
}

function blockRowFocused(index: number): boolean {
  return index === importPreviewBlockFocusedIndex.value && importPreviewFocusedBand.value === null
}

function bandDomId(start: number): string {
  return `ip-band-${start}`
}

const focusedRowDomId = computed<string>(() => {
  const band = importPreviewFocusedBand.value
  return band !== null ? bandDomId(band.start) : blockDomId(importPreviewBlockFocusedIndex.value)
})

const BAND_SAMPLE_BLOCKS = 4

function blockPlainText(block: BlockWire): string {
  return block.body.kind === 'paragraph' || block.body.kind === 'caption'
    ? block.body.text
    : (block.body.alt ?? block.body.src ?? '')
}

function bandSample(start: number, end: number): string {
  const blocks = importPreviewSelectedBlocks.value?.blocks ?? []
  const last = Math.min(end, start + BAND_SAMPLE_BLOCKS - 1)
  return blocks
    .slice(start, last + 1)
    .map((block) => blockPlainText(block).trim().replace(/\s+/g, ' '))
    .join(' · ')
}

// A config row head takes no typing, so only Space belongs to it; the other keys keep working.
function isRowHead(target: EventTarget | null): boolean {
  return target instanceof HTMLElement && target.classList.contains('ip-row-head')
}

/**
 * Handler DOM CỤC BỘ trên `.ip-scrim` — KHÔNG một hợp âm toàn cục (xem doc-comment
 * `commands/index.ts` tại chỗ đăng ký sáu command tương ứng). Cùng khuôn
 * `GlossaryManageOverlay.vue::onKeydown`: lọc `ctrl/meta/alt` VÀ target là trường nhập
 * (kể cả `<button>`/`contenteditable`) TRƯỚC MỌI NHÁNH — nếu không, `Space` trên nút
 * "Xác nhận"/"Huỷ"/dải bảng mã sẽ bị `preventDefault()` cướp mất, đúng khuyết tật mà spec 6.9
 * đo được ở `keys.ts`.
 *
 * 🔴 **SỬA 2026-09-07 (vòng rà bước 4, mục 8) — thêm `contenteditable` vào bộ lọc trường
 * nhập.** Bốn kiểu `HTMLInputElement`/`HTMLTextAreaElement`/`HTMLSelectElement`/
 * `HTMLButtonElement` không phủ một vùng `contenteditable` (không tồn tại trong màn HIỆN
 * TẠI, nhưng đây là bộ lọc CHUNG cho cả `.ip-scrim` — một trường soạn thảo thêm sau sẽ lặng
 * lẽ lọt qua nếu bộ lọc không tự khai đủ điều kiện của chính nó).
 *
 * 🔴 **SỬA 2026-09-07 (vòng rà bước 4, mục 8) — return sớm khi `importPreviewSelectedBlocks
 * === null`.** Đường KHÔNG phải URL (dán văn bản/tệp) không có khái niệm "khối" — trước bản
 * vá này, `Space` ở đó vẫn bị `preventDefault()` (dispatch rơi vào no-op ở tầng state, nhưng
 * phím GIỮ NGUYÊN bị cướp mất khỏi mọi chỗ khác trên trang, ví dụ một `<textarea>` KHÔNG bị
 * bộ lọc `isFormField` bắt vì nó nằm NGOÀI cây `.ip-scrim` nhưng vẫn nhận `keydown` bị bọc
 * — điều này không xảy ra ở đây vì `.ip-scrim` chỉ bắt sự kiện bên trong nó, nhưng giữ return
 * sớm là đúng ĐẦU TIÊN vì lý do ngữ nghĩa: các phím này không có gì để làm khi tầng 2 không
 * tồn tại).
 */
function onTier2Keydown(event: KeyboardEvent): void {
  if (event.key === ' ' && isRowHead(event.target)) return
  if (event.ctrlKey || event.metaKey || event.altKey) return

  const target = event.target
  const isFormField =
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    (target instanceof HTMLElement && target.tagName === 'SUMMARY' && !isRowHead(target)) ||
    target instanceof HTMLButtonElement ||
    (target instanceof HTMLElement && target.isContentEditable)
  if (isFormField) return

  if (importPreviewSelectedBlocks.value === null) return

  switch (event.key) {
    case 'j':
    case 'J':
      event.preventDefault()
      dispatch('import.preview.block_next')
      return
    case 'k':
    case 'K':
      event.preventDefault()
      dispatch('import.preview.block_prev')
      return
    case ' ':
    case 'Spacebar': // Safari cũ
      // 🔴 SỬA 2026-09-07 (vòng rà bước 4, mục 7) — chặn AUTO-REPEAT. Giữ `Space` xuống phát
      // một chuỗi `keydown` lặp (`event.repeat === true` từ lần thứ hai) — không chặn thì
      // MỘT lượt giữ phím gửi NHIỀU lệnh `tier2_block_set_kept` chồng nhau (mỗi lệnh MỘT lượt
      // ghi thật, §Always spec 6.9), đảo trạng thái qua lại vô ích và tốn N lượt IPC cho một
      // cử chỉ người dùng chỉ định làm MỘT LẦN — cùng khuôn `GlossaryManageOverlay.vue:336`
      // (gác `event.repeat` trên một hành động phá huỷ/đảo trạng thái).
      if (event.repeat) return
      event.preventDefault()
      dispatch('import.preview.block_toggle_kept')
      return
    case '[':
      event.preventDefault()
      dispatch('import.preview.block_mark_range_start')
      return
    case ']':
      event.preventDefault()
      dispatch('import.preview.block_confirm_range')
      return
    case 'r':
    case 'R':
      event.preventDefault()
      dispatch('import.preview.jump_to_cleanup_rules')
      return
    default:
      return
  }
}

/**
 * Handler DOM CỤC BỘ THỨ HAI trên `.ip-scrim` — **Story 6.10a** (`⌥←`/`⌥→`, con trỏ Chương).
 *
 * 🔴 **KHÔNG nới [`onTier2Keydown`] ngay trên** — vị từ chặn ở đó (`event.altKey` ⇒ `return`
 * sớm) đúng Ý, không phải một lỗ hổng: nới nó ra để cho `⌥` lọt qua sẽ làm `⌥`+`j` rơi vào
 * nhánh `j` (`:539`) và bật/tắt một khối trong khi người dùng đang định đi Chương — một thao
 * tác PHÁ HUỶ nhìn thấy được, trên một bề mặt sắp ghi xuống đĩa (§Design Notes spec 6.10a).
 * Handler NÀY làm NGƯỢC LẠI: CHỈ nhận `altKey === true` VÀ `ctrl`/`meta` đều `false` — hai vị
 * từ tách bạch giữ mỗi handler nói đúng một chuyện.
 */
function onChapterCursorKeydown(event: KeyboardEvent): void {
  if (!event.altKey || event.ctrlKey || event.metaKey) return
  if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return

  const target = event.target
  const isFormField =
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    (target instanceof HTMLElement && target.tagName === 'SUMMARY' && !isRowHead(target)) ||
    target instanceof HTMLButtonElement ||
    (target instanceof HTMLElement && target.isContentEditable)
  if (isFormField) return

  // Giữ phím xuống phát một chuỗi `keydown` lặp — cùng khuôn guard `event.repeat` của `Space`
  // ở [`onTier2Keydown`] ngay trên: không chặn thì một lượt giữ phím bắn một tràng lời gọi
  // IPC (I/O Matrix spec 6.10a: "không bắn một tràng IPC").
  if (event.repeat) return

  event.preventDefault()
  dispatch(event.key === 'ArrowRight' ? 'import.preview.chapter_next' : 'import.preview.chapter_prev')
}

/**
 * Handler DOM CỤC BỘ THỨ BA trên `.ip-scrim` — **Story 6.10** (`⌥W`, bộ lọc "cần xem").
 *
 * 🔴 **`event.code === 'KeyW'`, KHÔNG `event.key`.** Trên macOS `⌥W` gõ ra `∑` — `event.key`
 * sẽ KHÔNG BAO GIỜ là `'w'` (khuyết tật cùng lớp mà `keys.ts:406` đã ghi đích danh cho
 * `Alt+M` → `µ`; `keys.ts:509` so `code` cho đúng lý do này). Cặp `⌥←`/`⌥→` của
 * [`onChapterCursorKeydown`] né được khuyết tật này vì `⌥` không biến đổi phím mũi tên — khuôn
 * của nó KHÔNG chép thẳng sang được ở đây (§Design Notes spec 6.10 "Vì sao `event.code`").
 *
 * 🔴 **KHÔNG nới [`onTier2Keydown`] hay [`onChapterCursorKeydown`]** — mỗi handler tự gác vị
 * từ của mình, cùng lý lẽ đã áp cho cặp handler thứ nhất/thứ hai.
 */
function onChapterFilterKeydown(event: KeyboardEvent): void {
  if (!event.altKey || event.ctrlKey || event.metaKey) return
  if (event.code !== 'KeyW') return

  const target = event.target
  const isFormField =
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    (target instanceof HTMLElement && target.tagName === 'SUMMARY' && !isRowHead(target)) ||
    target instanceof HTMLButtonElement ||
    (target instanceof HTMLElement && target.isContentEditable)
  if (isFormField) return

  // Giữ phím xuống phát một chuỗi `keydown` lặp — cùng khuôn guard `event.repeat` của hai
  // handler ngay trên.
  if (event.repeat) return

  event.preventDefault()
  dispatch('import.preview.chapter_filter_toggle')
}

/**
 * Điểm nối DUY NHẤT của scrim tới BA handler độc lập ngay trên — Vue chỉ cho MỘT `@keydown`
 * trần trên một phần tử (một `@keydown` thứ hai là lỗi biên dịch "duplicate attribute"), nên
 * đây là một hàm TỔNG HỢP thuần tuý gọi cả ba theo thứ tự, KHÔNG đọc/ghi gì của riêng nó —
 * mỗi handler vẫn tự gác vị từ của chính nó (`altKey` cho cái này, phủ định `altKey` cho cái
 * kia), không phải một lượt "nới" cái nào cả.
 */
function onScrimKeydown(event: KeyboardEvent): void {
  onTier2Keydown(event)
  onChapterCursorKeydown(event)
  onChapterFilterKeydown(event)
}

/**
 * `<ol role="listbox">` — template ref RIÊNG (khuôn `GlossaryManageOverlay.vue::list`,
 * §doc-comment tại đó). `tabindex="-1"` (template) + `.focus()` ở đây khi tiêu điểm khối đổi
 * (`J`/`K`) là ĐIỀU KIỆN để `aria-activedescendant` trên chính `<ol>` có nghĩa với trình đọc
 * màn hình — ARIA 1.2 chỉ tôn trọng thuộc tính đó trên phần tử ĐANG giữ tiêu điểm DOM thật,
 * và trước bản vá này không phần tử nào trong tầng 2 từng nhận `focus()` cả (mục 10, vòng rà
 * bước 4).
 */
const blocksList = useTemplateRef<HTMLElement>('blocksList')

/** `J`/`K` — cuộn khối mới vào tầm nhìn (mục 9) VÀ chuyển tiêu điểm DOM sang `<ol>` (mục 10).
 * Không `{ immediate: true }` — chỉ cuộn/focus khi tiêu điểm THẬT SỰ đổi qua một thao tác
 * điều hướng, không phải lúc mở màn (tiêu điểm ban đầu vẫn ở `panel`, giữ khuôn hiện có). */
watch(focusedRowDomId, (id) => {
  void nextTick(() => {
    document.getElementById(id)?.scrollIntoView({ block: 'nearest' })
    blocksList.value?.focus({ preventScroll: true })
  })
})

/** **THÊM (Story 6.7b)** — nhãn hiển thị của `importPreviewPendingSourceLang` — hai mã khớp
 * `LibraryMode.vue` (`mode.library.lang_zh`/`lang_en`); một mã khác (không nên xảy ra —
 * `work.source_lang` chỉ nhận hai giá trị này, `LibraryMode.vue::sourceLang`) hiện NGUYÊN
 * VĂN thay vì rơi vào một khoá dịch sai. */
const destinationSourceLangLabel = computed<string>(() => {
  const base =
    importPreviewPendingSourceLang.value === 'zh'
      ? t('mode.library.lang_zh')
      : importPreviewPendingSourceLang.value === 'en'
        ? t('mode.library.lang_en')
        : importPreviewPendingSourceLang.value
  return importPreviewSourceLangAuto.value ? t('mode.library.lang_auto_detected', { lang: base }) : base
})

const genreOptions = computed(() => genreChoices())

const isNewWork = computed<boolean>(() => importPreviewDestinationWorkId.value === null)

const openRows = reactive({ source: false, cleanup: false, split: false, chapterOrigin: false })
watch(importPreviewIsOpen, () => {
  openRows.source = false
  openRows.cleanup = false
  openRows.split = false
  openRows.chapterOrigin = false
})

const encodingRowOpen = computed<boolean>({
  get: () => importPreviewStripIsOpen.value,
  set: setImportPreviewStripForcedOpen,
})

const processingTitle = computed<string>(() =>
  t(
    importPreviewLastSubmittedFrom.value === 'text'
      ? 'mode.library.preview.processing_title_text'
      : 'mode.library.preview.processing_title',
  ),
)

const urlRowValue = computed<string>(() => {
  const items = importPreviewUrlItems.value
  const broken = items.filter((item) => !item.ok).length
  if (items.length === 0) return t('mode.library.preview.row_urls_none')
  return broken > 0
    ? t('mode.library.preview.row_urls_broken', { broken: String(broken), count: String(items.length) })
    : t('mode.library.preview.row_urls_ok', { count: String(items.length) })
})

const fileRowValue = computed<string>(() => {
  const items = importPreviewFileItems.value
  const broken = items.filter((item) => !item.ok).length
  if (items.length === 0) return t('mode.library.preview.row_files_none')
  if (broken > 0) return t('mode.library.preview.row_files_broken', { broken: String(broken), count: String(items.length) })
  return items.length === 1
    ? importFileName(items[0].path)
    : t('mode.library.preview.row_files_ok', { count: String(items.length) })
})

const encodingRowValue = computed<string>(() => {
  const name = importPreviewSelectedCandidate.value?.label
  if (name === undefined) return t('mode.library.preview.row_encoding_none')
  switch (importPreview.value?.confidence) {
    case 'high':
      return t('mode.library.preview.row_encoding_high', { name })
    case 'low':
      return t('mode.library.preview.row_encoding_low', { name })
    default:
      return name
  }
})

const cleanupRowValue = computed<string>(() => {
  const rules = importPreviewSelectedCleanup.value?.rules
  if (rules === undefined) {
    return importPreviewChapterDetailLoading.value
      ? t('mode.library.preview.chapter_cursor_loading')
      : t('mode.library.preview.row_cleanup_unknown')
  }
  if (rules.length === 0) return t('mode.library.preview.row_cleanup_none')
  const enabled = rules.filter((rule) => rule.enabled).length
  return enabled === 0
    ? t('mode.library.preview.row_cleanup_all_off', { count: String(rules.length) })
    : t('mode.library.preview.row_cleanup_enabled', { count: String(enabled) })
})

const splitRowValue = computed<string>(() =>
  importPreviewChapterPatternText.value === ''
    ? t('mode.library.preview.row_split_none')
    : importPreviewChapterPatternText.value,
)

const originRowValue = computed<string>(() => {
  const chapterOrigin = importPreviewCurrentChapterOrigin.value
  const blank = (value: string | null): boolean => value === null || value.trim() === ''
  const missing: string[] = []
  if (blank(chapterOrigin.author)) missing.push(t('mode.library.preview.row_origin_author'))
  if (blank(chapterOrigin.site_name)) missing.push(t('mode.library.preview.row_origin_site'))
  if (blank(chapterOrigin.url)) missing.push(t('mode.library.preview.row_origin_url'))
  if (blank(chapterOrigin.published_at)) missing.push(t('mode.library.preview.row_origin_date'))
  if (missing.length === 4) return t('mode.library.preview.row_origin_none')
  if (missing.length > 0) return t('mode.library.preview.row_origin_missing', { fields: missing.join(', ') })
  return chapterOrigin.site_name ?? ''
})

const lockedReason = computed<string | null>(() => {
  const from = importPreviewLastSubmittedFrom.value
  if (from === 'urls') {
    if (!importPreviewUrlListHasBrokenItem.value) return null
    const broken = importPreviewUrlItems.value.filter((item) => !item.ok).length
    return broken === 0
      ? t('mode.library.preview.url_list_empty')
      : t('mode.library.preview.url_list_locked', { count: String(broken) })
  }
  if (from !== 'file' || importPreview.value !== null) return null
  const broken = importPreviewFileItems.value.filter((item) => !item.ok).length
  return broken === 0
    ? t('mode.library.preview.file_list_empty')
    : t('mode.library.preview.file_list_locked', { count: String(broken) })
})

function findScroller(from: HTMLElement): HTMLElement | null {
  for (let node = from.parentElement; node !== null; node = node.parentElement) {
    const overflow = getComputedStyle(node).overflowY
    if (overflow === 'auto' || overflow === 'scroll') return node
  }
  return null
}

const nameInput = useTemplateRef<HTMLTextAreaElement>('nameInput')

function growNameInput(): void {
  const el = nameInput.value
  if (el === null) return
  el.style.height = 'auto'
  el.style.height = `${el.scrollHeight}px`
}

function onNameInput(event: Event): void {
  const target = event.target
  if (!(target instanceof HTMLTextAreaElement)) return
  setImportPreviewPendingName(target.value)
  growNameInput()
}

watch([nameInput, importPreviewPendingName], () => void nextTick(growNameInput), { flush: 'post' })

function onPreviewSourceLangChange(value: string): void {
  if (value === 'zh' || value === 'en') void setImportPreviewSourceLang(value)
}

function blockTranslationText(index: number): string {
  const entry = importPreviewBlockTranslationAt(index)
  return entry !== null && (entry.kind === 'done' || entry.kind === 'running') ? entry.text : ''
}

function blockTranslationModel(index: number): string {
  const entry = importPreviewBlockTranslationAt(index)
  return entry !== null && entry.kind === 'done' ? entry.model : ''
}

function blockTranslationError(index: number): IpcError | null {
  const entry = importPreviewBlockTranslationAt(index)
  return entry !== null && entry.kind === 'failed' ? entry.error : null
}

const quickUnconfigured = computed<boolean>(
  () => quickAiConfigReadiness.value === 'unconfigured' || importPreviewQuickBatchNote.value === 'not_configured',
)
const quickStoreUnavailable = computed<boolean>(() => importPreviewQuickBatchNote.value === 'store_unavailable')
const quickBusyMessage = computed<boolean>(
  () => importPreviewQuickBatchBusyElsewhere.value || importPreviewQuickBatchNote.value === 'busy',
)
const quickTranslateDisabled = computed<boolean>(
  () =>
    quickAiConfigReadiness.value === 'unconfigured' ||
    quickStoreUnavailable.value ||
    importPreviewQuickBatchBusyElsewhere.value,
)
const quickUsageText = computed<string>(() => {
  const last = importPreviewQuickBatchUsage.value
  if (last === null) return ''
  const line = aiUsageLine(last.usage)
  return `${last.model} · ${t(line.key, line.params)}`
})

watch(
  importPreviewIsOpen,
  (open) => {
    if (open) void refreshQuickAiConfigReadiness()
  },
  { immediate: true },
)

watch(importPreviewQuickBatchRunning, (running) => {
  void nextTick(() => {
    const active = document.activeElement
    const lost = active === null || active === document.body || !active.isConnected
    if (running) {
      if (lost) panel.value?.querySelector<HTMLElement>('[data-ip-quick-cancel]')?.focus()
      return
    }
    if (!lost) return
    const next = panel.value?.querySelector<HTMLButtonElement>('[data-ip-quick-translate]')
    if (next !== null && next !== undefined && !next.disabled) next.focus({ preventScroll: true })
    else if (blocksList.value !== null) blocksList.value.focus({ preventScroll: true })
    else focusHome()
  })
})

let blockObserver: IntersectionObserver | null = null
const blocksOnScreen = new Set<number>()

function observeBlocks(): void {
  blockObserver?.disconnect()
  blockObserver = null
  blocksOnScreen.clear()
  const list = blocksList.value
  if (list === null) {
    setImportPreviewVisibleBlocks([])
    return
  }
  if (typeof IntersectionObserver === 'undefined') return
  blockObserver = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      const index = Number((entry.target as HTMLElement).dataset.ipBlockIndex)
      if (!Number.isInteger(index)) continue
      if (entry.isIntersecting) blocksOnScreen.add(index)
      else blocksOnScreen.delete(index)
    }
    setImportPreviewVisibleBlocks([...blocksOnScreen])
  })
  for (const el of list.querySelectorAll<HTMLElement>('li.ip-block')) blockObserver.observe(el)
}

watch([blocksList, importPreviewBlockRows], () => observeBlocks(), { flush: 'post' })
onBeforeUnmount(() => blockObserver?.disconnect())

// A translation growing above the cursor block must not move it under the pointer.
watch(
  importPreviewBlockTranslations,
  () => {
    const el = document.getElementById(blockDomId(importPreviewBlockFocusedIndex.value))
    const scroller = el === null ? null : findScroller(el)
    if (el === null || scroller === null) return
    const view = scroller.getBoundingClientRect()
    const before = el.getBoundingClientRect().top
    if (before < view.top || before > view.bottom) return
    void nextTick(() => {
      if (!el.isConnected) return
      const delta = el.getBoundingClientRect().top - before
      if (Math.abs(delta) >= 0.5) scroller.scrollTop += delta
    })
  },
  { flush: 'pre', deep: true },
)

const glossaryEstimateText = computed<string>(() => {
  const estimate = importPreviewGlossaryEstimate.value
  switch (estimate.kind) {
    case 'running':
      return t('mode.library.preview.glossary_estimate_running')
    case 'estimated':
      return t('mode.library.preview.glossary_estimate_value', { count: groupThousands(estimate.count) })
    case 'unavailable':
      return t('mode.library.preview.glossary_estimate_unavailable')
    case 'idle':
      return t('mode.library.preview.glossary_estimate_idle')
  }
})

const confirmLabel = computed<string>(() => {
  const chapters = importPreviewSelectedChapters.value
  if (chapters === null) return t('command.import.preview.confirm')
  return t('mode.library.preview.confirm_with_count', { count: groupThousands(chapters.chapter_count) })
})

const encodingRow = useTemplateRef<InstanceType<typeof ConfigRow>>('encodingRow')
const cleanupRow = useTemplateRef<InstanceType<typeof ConfigRow>>('cleanupRow')

// Both signals drop to 0 when a new source loads; that is not a request to move focus.
watch(importPreviewJumpToCleanupRulesSignal, (count) => {
  if (count === 0) return
  openRows.cleanup = true
  void nextTick(() => cleanupRow.value?.focus())
})

watch(importPreviewOpenPickerSignal, (count) => {
  if (count === 0) return
  void nextTick(() => encodingRow.value?.focus())
})
</script>

<template>
  <div v-if="importPreviewIsOpen" class="ip-screen" @mousedown.self.prevent @keydown.esc="onEscapeCancel" @keydown="onScrimKeydown">
    <section ref="panel" class="ip-panel" tabindex="-1" aria-labelledby="ip-title">
      <header class="ip-head">
        <h2 id="ip-title" class="ip-title">{{ t('mode.library.preview.title') }}</h2>
        <DocxShapeSwitch
          v-if="importPreviewIsDocx"
          current="text"
          prefix="ip"
          :disabled="importPreviewConfirming || importPreviewDocxSwitchBusy"
          :error="importPreviewDocxSwitchError"
          @change="(target) => void switchDocxPreviewShape(target)"
        />
      </header>

      <p v-if="importPreviewStatus === 'unknown'" class="ip-status" role="status">
        <!-- aura-allow-text: qua t() cả hai nhánh, Kiểm A2 không đọc tĩnh được toán tử ba ngôi. -->
        {{
          importPreviewPageProgress !== null
            ? t('mode.library.preview.url_page_progress', {
                completed: String(importPreviewPageProgress.completed),
                total: String(importPreviewPageProgress.total),
              })
            : t('mode.library.preview.loading')
        }}
      </p>
      <p v-else-if="importPreviewStatus === 'ipc_unavailable'" class="ip-empty">
        {{ t('mode.library.preview.empty_ipc_unavailable') }}
      </p>
      <p v-else-if="importPreviewStatus === 'error' && importPreviewLoadError !== null" class="ip-empty ip-error" role="alert">
        <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
        {{ tError(importPreviewLoadError) }}
      </p>

      <template v-else-if="importPreviewStatus === 'loaded'">
        <div class="ip-two" :class="{ 'ip-two--sources': importPreview === null }">
          <aside class="ip-config" :aria-label="t('mode.library.preview.config_label')">
            <section
              v-if="importPreview !== null"
              class="ip-group"
              aria-labelledby="ip-work-title"
              data-ip-destination
            >
              <div class="ip-group-head">
                <h3 id="ip-work-title" class="ip-group-title">{{ t('mode.library.preview.work_section_title') }}</h3>
                <!-- aura-allow-text: both branches go through t(). -->
                <span class="ip-group-tag" role="status">
                  {{ t(isNewWork ? 'mode.library.preview.destination_tag_new' : 'mode.library.preview.destination_tag_existing') }}
                </span>
              </div>
              <div class="ip-field">
                <label v-if="isNewWork" for="ip-work-name">{{ t('mode.library.preview.summary_work_name') }}</label>
                <span v-else>{{ t('mode.library.preview.summary_work_name') }}</span>
                <textarea
                  v-if="isNewWork"
                  id="ip-work-name"
                  ref="nameInput"
                  class="ip-name-input ui-field ui-field--full ui-field--grow"
                  rows="1"
                  :value="importPreviewPendingName"
                  :disabled="importPreviewConfirming"
                  data-ip-work-name
                  @input="onNameInput"
                  @keydown.enter.prevent
                ></textarea>
                <!-- aura-allow-text: DỮ LIỆU (tên Tác phẩm người dùng tự đặt). -->
                <span v-else class="ip-name-value">{{ importPreviewPendingName }}</span>
              </div>
              <div class="ip-field">
                <span>{{ t('mode.library.preview.summary_source_lang') }}</span>
                <SourceLangChips
                  v-if="isNewWork"
                  :model-value="importPreviewPendingSourceLang"
                  name="import-preview-source-lang"
                  :include-auto="false"
                  data-ip-source-lang
                  @update:model-value="onPreviewSourceLangChange"
                />
                <!-- aura-allow-text: KẾT QUẢ của `t()`, nhãn ngôn ngữ nguồn. -->
                <span v-else class="ip-field-value" data-ip-source-lang-label>{{ destinationSourceLangLabel }}</span>
              </div>
              <div class="ip-field">
                <span>{{ t('mode.library.preview.summary_genre') }}</span>
                <SelectMenu
                  v-if="isNewWork"
                  :model-value="importPreviewPendingGenre"
                  variant="field"
                  :columns="3"
                  :options="genreOptions"
                  :label="t('mode.library.preview.summary_genre')"
                  :disabled="importPreviewConfirming"
                  data-ip-genre
                  @update:model-value="setImportPreviewPendingGenre"
                />
                <!-- aura-allow-text: KẾT QUẢ của `genreLabel()`, thể loại của Tác phẩm đã có. -->
                <span v-else class="ip-field-value" data-ip-genre-label>{{ genreLabel(importPreviewPendingGenre) ?? t('mode.library.genre_unset') }}</span>
              </div>
            </section>

            <section class="ip-group ip-group--rows" :aria-label="processingTitle">
              <!-- aura-allow-text: the output of t(). -->
              <h3 v-if="importPreview !== null" class="ip-group-title">{{ processingTitle }}</h3>
              <ConfigRow
                v-if="importPreviewLastSubmittedFrom === 'urls'"
                v-model:open="openRows.source"
                class="ip-url-list"
                title-id="ip-url-list-title"
                :label="t('mode.library.preview.row_urls')"
                :value="urlRowValue"
                :action="t('mode.library.preview.row_view')"
                :forced="importPreview === null || importPreviewUrlListHasBrokenItem || importPreviewUrlImportError !== null"
                :invalid="importPreviewUrlListHasBrokenItem || importPreviewUrlImportError !== null"
              >
                <p v-if="importPreviewUrlImportError !== null" class="ip-status ip-error" role="alert">
                  <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                  {{ tError(importPreviewUrlImportError) }}
                </p>
                <ul class="ip-url-items">
                  <!--
                    Story 6.10 — `⌥W` co danh sách này về mục HỎNG (cùng thao tác với tầng 4 ngay
                    dưới). `v-if` trên `<li>` BÊN TRONG `<template v-for>` (KHÔNG cùng phần tử với
                    `v-for` — Vue 3 tính `v-if` TRƯỚC `v-for` trên CÙNG một thẻ, nên `item` sẽ chưa
                    vào phạm vi) — chỉ số `i` giữ NGUYÊN vị trí thật trong `importPreviewUrlItems`
                    cho `onReloadUrlItem(i)`/`onRemoveUrlItem(i)`, hai hàm đó gọi Rust bằng CHÍNH
                    chỉ số đó.
                  -->
                  <template v-for="(item, i) in importPreviewUrlItems" :key="i">
                    <li
                      v-if="!importPreviewChapterFilterActive || !item.ok"
                      class="ip-url-item"
                      :class="{ 'ip-url-item-broken': !item.ok }"
                    >
                      <!-- aura-allow-text: DỮ LIỆU (vị trí 1-based trong danh sách, KHÔNG markup — AD-16). -->
                      <span class="ip-url-position">{{ i + 1 }}</span>
                      <!-- aura-allow-text: DỮ LIỆU (URL người dùng tự dán). -->
                      <span class="ip-url-address">{{ item.url }}</span>
                      <span v-if="item.ok" class="ip-url-ok">{{ t('mode.library.preview.url_item_ok') }}</span>
                      <span v-else-if="item.error !== null" class="ip-url-reason" role="alert">
                        <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                        {{ tError(item.error) }}
                      </span>
                      <form class="ip-url-action-form" @submit.prevent="onReloadUrlItem(i)">
                        <button
                          v-if="!item.ok"
                          type="submit"
                          class="ip-url-reload ui-btn"
                          :disabled="importPreviewConfirming || importPreviewUrlImportBusy"
                        >
                          {{ t('mode.library.preview.url_item_reload') }}
                        </button>
                      </form>
                      <form class="ip-url-action-form" @submit.prevent="onRemoveUrlItem(i)">
                        <button
                          type="submit"
                          class="ip-url-remove ui-btn"
                          :disabled="importPreviewConfirming || importPreviewUrlImportBusy"
                          :aria-label="t('mode.library.preview.url_item_remove_aria_label', { url: item.url })"
                        >
                          {{ t('mode.library.preview.url_item_remove') }}
                        </button>
                      </form>
                    </li>
                  </template>
                </ul>
                <!--
                  🔴 SỬA (vòng rà đối kháng bước 4, 2026-09-08) — RỖNG CÓ LÝ DO, không RỖNG IM LẶNG.
                  Bộ lọc bật được vì tầng 4 có Chương `needs_review` trong khi `broken_item_count ===
                  0` ⇒ `<ul>` phía trên render 0 `<li>` (mọi mục đều `ok`) mà không một dòng nào nói
                  vì sao — đúng lớp lỗi trung tâm của kho (`AGENTS.md` §Known pitfalls). Cùng khuôn
                  `chapter_filter_none_needs_review` của tầng 4.
                -->
                <p
                  v-if="importPreviewChapterFilterActive && importPreviewUrlItems.every((item) => item.ok)"
                  class="ip-tier-empty-reason"
                  role="status"
                >
                  {{ t('mode.library.preview.url_list_none_broken') }}
                </p>
              </ConfigRow>

              <ConfigRow
                v-if="importPreviewLastSubmittedFrom === 'file'"
                v-model:open="openRows.source"
                class="ip-url-list"
                title-id="ip-file-list-title"
                :label="t('mode.library.preview.row_files')"
                :value="fileRowValue"
                :action="t('mode.library.preview.row_view')"
                :forced="importPreview === null || importPreviewFileImportError !== null"
                :invalid="importPreview === null || importPreviewFileImportError !== null"
              >
                <p v-if="importPreviewFileImportError !== null" class="ip-status ip-error" role="alert">
                  <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                  {{ tError(importPreviewFileImportError) }}
                </p>
                <ul class="ip-url-items">
                  <!--
                    Cùng khuôn danh sách URL ngay trên — `v-if` trên `<li>` BÊN TRONG `<template
                    v-for>`, chỉ số `i` giữ NGUYÊN vị trí thật trong `importPreviewFileItems` cho
                    `onRemoveFileItem(i)`.
                  -->
                  <template v-for="(item, i) in importPreviewFileItems" :key="i">
                    <li
                      v-if="!importPreviewChapterFilterActive || !item.ok"
                      class="ip-url-item"
                      :class="{ 'ip-url-item-broken': !item.ok }"
                    >
                      <!-- aura-allow-text: DỮ LIỆU (vị trí 1-based trong danh sách, KHÔNG markup — AD-16). -->
                      <span class="ip-url-position">{{ i + 1 }}</span>
                      <!-- aura-allow-text: DỮ LIỆU (đường dẫn tệp người dùng đã chọn). -->
                      <span class="ip-url-address">{{ item.path }}</span>
                      <span v-if="item.ok" class="ip-url-ok">{{ t('mode.library.preview.file_item_ok') }}</span>
                      <span v-else-if="item.error !== null" class="ip-url-reason" role="alert">
                        <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                        {{ tError(item.error) }}
                      </span>
                      <form class="ip-url-action-form" @submit.prevent="onRemoveFileItem(i)">
                        <button
                          type="submit"
                          class="ip-url-remove ui-btn"
                          :disabled="importPreviewConfirming || importPreviewFileImportBusy"
                          :aria-label="t('mode.library.preview.file_item_remove_aria_label', { path: item.path })"
                        >
                          {{ t('mode.library.preview.file_item_remove') }}
                        </button>
                      </form>
                    </li>
                  </template>
                </ul>
                <p
                  v-if="importPreviewChapterFilterActive && importPreviewFileItems.every((item) => item.ok)"
                  class="ip-tier-empty-reason"
                  role="status"
                >
                  {{ t('mode.library.preview.file_list_none_broken') }}
                </p>
              </ConfigRow>
              <template v-if="importPreview !== null">
                <ConfigRow
                  v-if="importPreview.candidates.length > 0"
                  ref="encodingRow"
                  v-model:open="encodingRowOpen"
                  class="ip-tier-1"
                  title-id="ip-tier-1-title"
                  :label="t('mode.library.preview.tier1_title')"
                  :value="encodingRowValue"
                  :action="t('mode.library.preview.row_change')"
                  :shortcut="shortcutDisplayFor('import.preview.open_picker')"
                  :forced="importPreview.confidence === 'low'"
                  :invalid="importPreview.confidence === 'low'"
                >
                  <template v-if="importPreviewStripIsOpen">
                    <!-- aura-allow-text: KẾT QUẢ của `t()`. -->
                    <p class="ip-strip-hint ip-confidence-note" :data-confidence="importPreview.confidence">{{ t(confidenceMessageKey(importPreview.confidence)) }}</p>
                    <p class="ip-strip-hint">{{ t('mode.library.preview.strip_hint') }}</p>
                    <div class="ip-strip" role="radiogroup" :aria-label="t('mode.library.preview.strip_hint')">
                      <label
                        v-for="candidate in importPreview.candidates"
                        :key="candidate.encoding"
                        class="ip-candidate ui-check"
                        :class="{ 'ip-candidate-selected': importPreviewSelectedEncoding === candidate.encoding }"
                      >
                        <input
                          type="radio"
                          name="ip-candidate"
                          class="ip-candidate-radio"
                          :checked="importPreviewSelectedEncoding === candidate.encoding"
                          :disabled="importPreviewConfirming"
                          @change="onCandidateChange(candidate.encoding, $event)"
                        />
                        <!-- aura-allow-text: DỮ LIỆU (nhãn FR126, một trong năm chuỗi cố định). -->
                        <span class="ip-candidate-label">{{ candidate.label }}</span>
                        <span v-if="candidate.preview !== null" class="ip-candidate-preview">
                          <!-- aura-allow-text: DỮ LIỆU (bản dựng thật từ Rust, KHÔNG markup — AD-16). -->
                          {{ candidate.preview }}
                        </span>
                        <span v-else class="ip-candidate-preview ip-candidate-undecodable">
                          {{ t('mode.library.preview.candidate_undecodable') }}
                        </span>
                      </label>
                    </div>
                  </template>
                </ConfigRow>
                <ConfigRow
                  ref="cleanupRow"
                  v-model:open="openRows.cleanup"
                  title-id="ip-tier-3-title"
                  :label="t('mode.library.preview.tier3_title')"
                  :value="cleanupRowValue"
                  :action="t(importPreviewSelectedCleanup?.rules.length === 0 ? 'mode.library.preview.row_add' : 'mode.library.preview.row_view')"
                  :forced="importPreviewCleanupActionError !== null"
                  :invalid="importPreviewCleanupActionError !== null"
                >
                  <template v-if="importPreviewSelectedCleanup !== null">
                    <div v-if="importPreviewSelectedCleanup.rules.length > 0" class="ip-cleanup-rules">
                      <div
                        v-for="rule in importPreviewSelectedCleanup.rules"
                        :key="`${rule.tier}-${rule.id}`"
                        class="ip-cleanup-rule"
                        :class="{ 'ip-cleanup-rule-off': !rule.enabled }"
                      >
                        <!--
                          🔴 KHÔNG một `@click` nào ở block này — `check:commands` Kiểm A đòi MỌI
                          `@click` là ĐÚNG MỘT `dispatch('<id>')`, và bốn thao tác dưới đây (sửa/lưu/
                          huỷ/xoá) đều mang THAM SỐ (`rule.tier`/`rule.id`) mà `dispatch()` không
                          nhận được (§Design Notes spec 6.3, cùng lý do dải bảng mã dùng `@change`
                          thay vì `dispatch`). Mỗi nút bọc trong một `<form>` riêng và kích hoạt qua
                          `@submit`/`@reset` — CẢ HAI đều NGOÀI phạm vi Kiểm A (script cổng liệt rõ:
                          "Chỉ @click. @keydown, @input, @change, @submit KHÔNG thuộc luật Kiểm A"),
                          và giữ nguyên khả năng bấm Enter/Space bằng bàn phím trên một `<button
                          type="submit">`/`type="reset"` bên trong `<form>` (khác `@mousedown`, thứ
                          sẽ mất lối vào bằng bàn phím).
                        -->
                        <template v-if="isEditingRule(rule)">
                          <form
                            class="ip-cleanup-edit-form"
                            @submit.prevent="onSaveEditCleanupRule"
                            @reset.prevent="onCancelEditCleanupRule"
                          >
                            <!-- 🔴 `<fieldset :disabled>` — MỘT thuộc tính HTML gốc khoá NGUYÊN khối
                              điều khiển con (khuôn `GlossaryQuickAdd.vue`, cùng lý do tại đó: Enter
                              không được đi qua một control còn BẬT trong lúc lượt LƯU đang bay). Cờ
                              RIÊNG `importPreviewCleanupSavingEdit` — không còn mượn
                              `importPreviewConfirming` (vòng rà 2026-09-06). -->
                            <fieldset
                              class="ip-cleanup-fieldset-inline"
                              :disabled="importPreviewConfirming || importPreviewCleanupSavingEdit"
                            >
                              <input v-model="editPattern" type="text" class="ip-cleanup-edit-pattern ui-field" />
                              <SelectMenu
                                v-model="editKind"
                                variant="field"
                                class="ip-cleanup-edit-kind"
                                :options="cleanupKindOptions"
                                :label="t('mode.library.preview.cleanup_kind_literal')"
                                :disabled="importPreviewConfirming || importPreviewCleanupSavingEdit"
                              />
                              <button type="submit" class="ip-cleanup-save ui-btn" :disabled="editPattern.trim() === ''">
                                {{ t('mode.library.preview.cleanup_save_rule') }}
                              </button>
                              <button type="reset" class="ip-cleanup-cancel ui-btn ui-btn--quiet">
                                {{ t('mode.library.preview.cleanup_cancel_edit') }}
                              </button>
                            </fieldset>
                          </form>
                        </template>
                        <template v-else>
                          <!-- 🔴 `aria-label` nêu MẪU luật — vòng rà 2026-09-06: một `<input
                            type="checkbox">` trần đọc ra trợ năng là "checkbox", không nói bật/tắt
                            LUẬT NÀO khi trang có nhiều hàng. `id`/`for` không dùng được ở đây (mẫu
                            luật không phải một định danh HTML hợp lệ), nên gắn thẳng `aria-label` lên
                            chính ô tick; `<label>` bọc ngoài chỉ để vẽ ô theo `ui-check`. -->
                          <label class="ui-check ui-check--bare">
                            <input
                              type="checkbox"
                              class="ip-cleanup-tick"
                              :checked="rule.enabled"
                              :disabled="importPreviewConfirming || importPreviewCleanupToggling"
                              :aria-label="t('mode.library.preview.cleanup_toggle_aria_label', { pattern: rule.pattern })"
                              @change="onToggleCleanupRule(rule, $event)"
                            />
                          </label>
                          <div class="ip-cleanup-rule-body">
                            <!-- aura-allow-text: DỮ LIỆU (mẫu luật do người dùng tự soạn). -->
                            <p class="ip-cleanup-pattern">{{ rule.pattern }}</p>
                            <p class="ip-cleanup-meta">
                              {{
                                t('mode.library.preview.cleanup_rule_meta', {
                                  chapter_count: String(rule.count_in_chapter),
                                  import_count: String(rule.count_in_import),
                                })
                              }}
                            </p>
                          </div>
                          <span class="ip-cleanup-tier">{{ t(cleanupTierLabelKey(rule.tier)) }}</span>
                          <form class="ip-cleanup-action-form" @submit.prevent="onStartEditCleanupRule(rule)">
                            <button
                              type="submit"
                              class="ip-cleanup-edit ui-btn"
                              :disabled="importPreviewConfirming || importPreviewCleanupDeleting"
                            >
                              {{ t('mode.library.preview.cleanup_edit_rule') }}
                            </button>
                          </form>
                          <!-- 🔴 HAI NHỊP — vòng rà 2026-09-06 (khuôn `GlossaryManageOverlay.vue`,
                            `manageDeletePending`): xoá một luật KHÔNG HOÀN TÁC ĐƯỢC, nên nút này đổi
                            nhãn/`aria-label` sang "bấm lại để xoá thật" ở nhịp hai, cùng CHỖ GỌI
                            (`onDeleteCleanupRule`/`deleteImportPreviewCleanupRule` tự phân biệt hai
                            nhịp bằng khoá `(tier, id)`, không phải hai command khác nhau). -->
                          <form class="ip-cleanup-action-form" @submit.prevent="onDeleteCleanupRule(rule)">
                            <button
                              type="submit"
                              class="ip-cleanup-delete ui-btn"
                              :class="{
                                'ip-cleanup-delete-pending': isDeletePending(rule),
                                'ui-btn--danger': isDeletePending(rule),
                              }"
                              :disabled="importPreviewConfirming || importPreviewCleanupDeleting"
                              :aria-label="t(cleanupDeleteAriaLabelKey(isDeletePending(rule)), { pattern: rule.pattern })"
                            >
                              {{ t(cleanupDeleteLabelKey(isDeletePending(rule))) }}
                            </button>
                          </form>
                        </template>
                      </div>
                    </div>

                    <form class="ip-cleanup-add" @submit.prevent="onAddCleanupRule">
                      <!-- KHÔNG ô chọn tầng — bề mặt này chỉ tạo luật tầng Toàn cục (xem doc-comment
                        `onAddCleanupRule`). -->
                      <fieldset
                        class="ip-cleanup-fieldset-inline"
                        :disabled="importPreviewConfirming || importPreviewCleanupAdding"
                      >
                        <input
                          v-model="newRulePattern"
                          type="text"
                          class="ip-cleanup-add-pattern ui-field"
                          :placeholder="t('mode.library.preview.cleanup_add_pattern_placeholder')"
                        />
                        <SelectMenu
                          v-model="newRuleKind"
                          variant="field"
                          class="ip-cleanup-add-kind"
                          :options="cleanupKindOptions"
                          :label="t('mode.library.preview.cleanup_kind_literal')"
                          :disabled="importPreviewConfirming || importPreviewCleanupAdding"
                        />
                        <button type="submit" class="ip-cleanup-add-submit ui-btn" :disabled="newRulePattern.trim() === ''">
                          {{ t('mode.library.preview.cleanup_add_rule') }}
                        </button>
                      </fieldset>
                    </form>

                    <p v-if="importPreviewCleanupActionError !== null" class="ip-cleanup-error" role="alert">
                      <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                      {{ tError(importPreviewCleanupActionError) }}
                    </p>
                  </template>
                  <p v-else class="ip-tier-empty-reason">
                    {{ t(cleanupTierEmptyMessageKey(normalizedTierEmptyReason())) }}
                  </p>
                </ConfigRow>
                <ConfigRow
                  v-if="importPreviewSplitPatternApplies"
                  v-model:open="openRows.split"
                  title-id="ip-split-title"
                  :label="t('mode.library.preview.tier4_title')"
                  :value="splitRowValue"
                  :action="t(importPreviewChapterPatternText === '' ? 'mode.library.preview.row_set' : 'mode.library.preview.row_change')"
                  :forced="importPreviewChapterPatternError !== null || chapterPatternAnchoredSingleChapterHint"
                  :invalid="importPreviewChapterPatternError !== null"
                >
                  <form class="ip-chapters-pattern-row" @submit.prevent>
                    <input
                      v-model="chapterPatternDraft"
                      type="text"
                      class="ip-chapters-pattern-input ui-field"
                      :aria-label="t('mode.library.preview.chapters_pattern_label')"
                      :placeholder="t('mode.library.preview.chapters_pattern_placeholder')"
                      :disabled="importPreviewConfirming || importPreviewChapterPatternSending"
                      @change="onChapterPatternChange"
                    />
                    <SelectMenu
                      v-model="chapterPatternKindDraft"
                      variant="field"
                      class="ip-chapters-pattern-kind"
                      :options="cleanupKindOptions"
                      :label="t('mode.library.preview.cleanup_kind_literal')"
                      :disabled="importPreviewConfirming || importPreviewChapterPatternSending"
                      @change="onChapterPatternChange"
                    />
                  </form>
                  <p v-if="importPreviewChapterPatternError !== null" class="ip-chapters-error" role="alert">
                    <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                    {{ tError(importPreviewChapterPatternError) }}
                  </p>
                  <p v-if="chapterPatternAnchoredSingleChapterHint" class="ip-chapters-anchor-hint" role="status">
                    {{ t('mode.library.preview.chapters_anchor_single_chapter_hint') }}
                  </p>
                </ConfigRow>

                <ConfigRow
                  v-if="importPreviewLastSubmittedFrom === 'urls'"
                  v-model:open="openRows.chapterOrigin"
                  title-id="ip-origin-title"
                  :label="t('mode.library.preview.row_origin')"
                  :value="originRowValue"
                  :action="t('mode.library.preview.row_edit')"
                  :forced="importPreviewChapterOriginError !== null"
                  :invalid="importPreviewChapterOriginError !== null"
                >
                  <!-- `@commit` writes the draft + `ChapterOriginOverridesState` only; nothing hits disk before confirm. -->
                  <ChapterOrigin
                    :author="importPreviewCurrentChapterOrigin.author"
                    :site-name="importPreviewCurrentChapterOrigin.site_name"
                    :url="importPreviewCurrentChapterOrigin.url"
                    :published-at="importPreviewCurrentChapterOrigin.published_at"
                    :disabled="importPreviewConfirming"
                    hide-heading
                    @commit="(edit) => commitImportPreviewChapterOrigin(edit)"
                  />
                  <p v-if="importPreviewChapterOriginError !== null" class="ip-tier2-range-notice" role="alert">
                    <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                    {{ tError(importPreviewChapterOriginError) }}
                  </p>
                </ConfigRow>
              </template>
            </section>
          </aside>
          <div v-if="importPreview !== null" class="ip-main">
            <header v-if="importPreviewLastSubmittedFrom === 'urls' || chapterCursorTotal > 1" class="ip-main-head">
              <h3 :id="importPreviewLastSubmittedFrom === 'urls' ? 'ip-tier-2-title' : 'ip-tier-4-title'" class="ip-tier-title">
                <!-- aura-allow-text: KẾT QUẢ của `t()`, tham số là DỮ LIỆU (con trỏ + tổng số Chương). -->
                <span v-if="importPreviewLastSubmittedFrom === 'urls' && chapterCursorTotal > 1" class="ip-chapter-cursor-note" role="status">{{
                  t('mode.library.preview.chapter_cursor_note', {
                    current: String(importPreviewChapterCursor + 1),
                    total: String(chapterCursorTotal),
                  })
                }}</span>
                <template v-else-if="importPreviewLastSubmittedFrom === 'urls'">{{ t('mode.library.preview.tier2_title') }}</template>
                <!-- aura-allow-text: KẾT QUẢ của `t()`, số đếm từ Rust. -->
                <template v-else>{{ t('mode.library.preview.chapters_total', { count: groupThousands(chapterCursorTotal) }) }}</template>
              </h3>
              <div
                v-if="importPreviewLastSubmittedFrom === 'urls' && chapterCursorTotal > 1"
                class="ip-chapter-cursor-row"
              >
                <button
                  type="button"
                  class="ui-icon-btn"
                  :aria-label="t('command.import.preview.chapter_prev')"
                  :title="commandTitle('import.preview.chapter_prev')"
                  :disabled="importPreviewChapterCursor <= 0 || importPreviewChapterDetailLoading"
                  @mousedown.prevent="holdViewForChapterMove"
                  @mouseleave="releaseViewForChapterMove"
                  @click="dispatch('import.preview.chapter_prev')"
                >
                  ‹
                </button>
                <button
                  type="button"
                  class="ui-icon-btn"
                  :aria-label="t('command.import.preview.chapter_next')"
                  :title="commandTitle('import.preview.chapter_next')"
                  :disabled="importPreviewChapterCursor >= chapterCursorTotal - 1 || importPreviewChapterDetailLoading"
                  @mousedown.prevent="holdViewForChapterMove"
                  @mouseleave="releaseViewForChapterMove"
                  @click="dispatch('import.preview.chapter_next')"
                >
                  ›
                </button>
              </div>
              <span v-if="importPreviewChapterDetailLoading" class="ip-quick-status" role="status">{{ t('mode.library.preview.chapter_cursor_loading') }}</span>
              <!-- aura-allow-text: KẾT QUẢ của `t()`, tham số là DỮ LIỆU (số đếm từ Rust). -->
              <p v-if="tier2Counts !== null" class="ip-tier2-counts">
                {{ t('mode.library.preview.tier2_counts', { kept: String(tier2Counts.kept), excluded: String(tier2Counts.excluded) }) }}
              </p>
              <div v-if="importPreviewSelectedChapters !== null && chapterCursorTotal > 1" class="ip-chapter-strip ip-chapter-filter-bar">
                <!-- `:disabled` must never lock the filter ON: `!importPreviewChapterFilterActive`
                     keeps a currently active filter always toggle-able off, even if
                     `needs_review_count` drops to 0 after a reload/removal. -->
                <button
                  type="button"
                  class="ip-chapter-filter-chip ip-chapter-filter-chip-needs-review ui-chip"
                  :aria-pressed="importPreviewChapterFilterActive"
                  :disabled="importPreviewSelectedChapters.needs_review_count === 0 && !importPreviewChapterFilterActive"
                  @click="dispatch('import.preview.chapter_filter_toggle')"
                >
                  <!-- aura-allow-text: KẾT QUẢ của `t()`, tham số là DỮ LIỆU (số đếm từ Rust). -->
                  {{
                    t('mode.library.preview.chapter_filter_chip_needs_review', {
                      count: String(importPreviewSelectedChapters.needs_review_count),
                    })
                  }}
                </button>
                <span
                  v-if="importPreviewSelectedChapters.any_signal_participated"
                  class="ip-chapter-filter-chip-clean"
                >
                  {{
                    t('mode.library.preview.chapter_filter_chip_clean', {
                      count: String(importPreviewSelectedChapters.clean_count),
                    })
                  }}
                </span>
                <!-- aura-allow-text: hợp âm bàn phím CỐ ĐỊNH (⌥W) — DỮ LIỆU ký hiệu phím, không
                     phải câu văn cần dịch, cùng khuôn `ShortcutsOverlay.vue` (hợp âm đã định
                     dạng). -->
                <kbd class="ip-chapter-filter-key ui-kbd" aria-hidden="true">⌥W</kbd>
                <p v-if="importPreviewSelectedChapters.needs_review_count === 0" class="ip-chapter-filter-note">
                  {{ t('mode.library.preview.chapter_filter_none_needs_review') }}
                </p>

                <p v-if="importPreviewSelectedChapters.broken_item_count > 0" class="ip-chapter-filter-breakdown">
                  <!-- aura-allow-text: KẾT QUẢ của `t()`, hai tham số là DỮ LIỆU (Rust đã cộng). -->
                  {{
                    t('mode.library.preview.chapter_filter_breakdown', {
                      chapters: String(importPreviewSelectedChapters.chapter_count),
                      broken: String(importPreviewSelectedChapters.broken_item_count),
                    })
                  }}
                </p>

                <!-- 🔴 Cờ bảng mã tin cậy thấp — NGOÀI hai con số (§Never spec 6.10: "không nhân
                     cờ tin cậy thấp thành N Chương cần xem"). -->
                <p v-if="importPreview?.confidence === 'low'" class="ip-chapter-filter-low-confidence" role="status">
                  {{ t('mode.library.preview.chapter_filter_low_confidence_warning') }}
                </p>
              </div>
              <div v-if="importPreviewLastSubmittedFrom === 'urls' && importPreviewSelectedBlocks !== null" class="ip-main-acts">
                <button
                  v-if="!importPreviewQuickBatchRunning && (!quickAiAutoEnabled || importPreviewQuickAutoPaused)"
                  type="button"
                  class="ui-btn"
                  data-ip-quick-translate
                  :title="commandTitle('import.preview.quick_translate_visible')"
                  :disabled="quickTranslateDisabled"
                  @mousedown.prevent
                  @click="dispatch('import.preview.quick_translate_visible')"
                >
                  {{ t('mode.library.preview.tier2_quick_translate') }}
                </button>
              </div>
              <div
                v-if="importPreviewLastSubmittedFrom === 'urls' && importPreviewSelectedBlocks !== null"
                class="ip-quick"
                data-ip-quick
              >
                <p class="ip-quick-note">{{ t('mode.library.preview.tier2_quick_note') }}</p>
                <template v-if="importPreviewQuickBatchRunning">
                  <!-- aura-allow-text: KẾT QUẢ của `t()`, tham số là DỮ LIỆU (số khối đang chờ). -->
                  <span class="ip-quick-status" role="status" data-ip-quick-running>{{
                    t('mode.library.preview.tier2_quick_running', { count: String(importPreviewQuickBatchPendingCount) })
                  }}</span>
                  <button
                    type="button"
                    class="ui-btn"
                    data-ip-quick-cancel
                    :title="commandTitle('import.preview.quick_translate_cancel')"
                    @mousedown.prevent
                    @click="dispatch('import.preview.quick_translate_cancel')"
                  >
                    {{ t('mode.library.preview.tier2_quick_cancel') }}
                  </button>
                </template>
                <span v-else-if="importPreviewQuickAutoPaused" class="ip-quick-status" role="status" data-ip-quick-paused>{{
                  t('mode.library.preview.tier2_quick_paused')
                }}</span>
                <!-- aura-allow-text: KẾT QUẢ của `t()` (aiUsageLine) và tên mô hình do nhà cung cấp trả về. -->
                <span v-if="quickUsageText !== ''" class="ip-quick-status" data-ip-quick-usage>{{ quickUsageText }}</span>
                <span v-if="quickBusyMessage" class="ip-quick-status" role="status" data-ip-quick-busy>{{
                  t('mode.library.preview.tier2_quick_busy')
                }}</span>
                <span v-if="quickStoreUnavailable" class="ip-quick-status" role="status" data-ip-quick-store>{{
                  t('mode.library.preview.tier2_quick_store_unavailable')
                }}</span>
                <template v-if="quickUnconfigured">
                  <span class="ip-quick-status" data-ip-quick-unconfigured>{{ t('mode.library.preview.tier2_quick_unconfigured') }}</span>
                  <button
                    type="button"
                    class="ui-btn ui-btn--quiet"
                    data-ip-quick-open-settings
                    @mousedown.prevent
                    @click="dispatch('settings.ai_config.open')"
                  >
                    {{ t('mode.library.preview.tier2_quick_open_settings') }}
                  </button>
                </template>
              </div>
            </header>
            <div
              ref="mainScroll"
              class="ip-main-scroll"
              role="region"
              :aria-label="t('mode.library.preview.tier2_text_title')"
              tabindex="0"
            >
              <section
                v-if="importPreviewLastSubmittedFrom === 'urls'"
                class="ip-tier"
                aria-labelledby="ip-tier-2-title"
              >
                <p v-if="importPreviewChapterDetailError !== null" class="ip-tier2-range-notice" role="alert">
                  <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                  {{ tError(importPreviewChapterDetailError) }}
                </p>
                <p
                  v-if="importPreviewBlockRangeMissingStartNotice"
                  class="ip-tier2-range-notice"
                  role="status"
                >
                  {{ t('mode.library.preview.tier2_range_missing_start') }}
                </p>
                <p v-if="importPreviewBlockActionError !== null" class="ip-tier2-range-notice" role="alert">
                  <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                  {{ tError(importPreviewBlockActionError) }}
                </p>
                <ol
                  v-if="importPreviewSelectedBlocks !== null && importPreviewSelectedBlocks.blocks.length > 0"
                  ref="blocksList"
                  class="ip-blocks"
                  :class="{ 'ip-blocks-ranging': importPreviewBlockRangeStart !== null }"
                  role="listbox"
                  tabindex="-1"
                  :aria-label="t('mode.library.preview.tier2_title')"
                  :aria-activedescendant="focusedRowDomId"
                >
                  <template v-for="row in importPreviewBlockRows" :key="row.kind === 'band' ? `band-${row.start}` : row.index">
                    <li
                      v-if="row.kind === 'band'"
                      :id="bandDomId(row.start)"
                      class="ip-band"
                      :class="{ 'ip-band-open': row.open, 'ip-band-focused': importPreviewFocusedBand !== null && importPreviewFocusedBand.start === row.start }"
                      role="option"
                      :aria-selected="importPreviewFocusedBand !== null && importPreviewFocusedBand.start === row.start"
                      :aria-expanded="row.open"
                      @mousedown="setImportPreviewBandFocus(row.start)"
                      @click="dispatch('import.preview.block_toggle_kept')"
                    >
                      <span class="ip-band-title">{{ t('mode.library.preview.tier2_band_title', { count: String(row.end - row.start + 1) }) }}</span>
                      <!-- aura-allow-text: DỮ LIỆU (chữ đầu của các khối loại, KHÔNG markup — AD-16). -->
                      <span class="ip-band-sample">{{ bandSample(row.start, row.end) }}</span>
                      <span class="ip-band-toggle">{{ t(row.open ? 'mode.library.preview.tier2_band_close' : 'mode.library.preview.tier2_band_open') }}</span>
                    </li>
                    <template v-else>
                      <!--
                        Mốc `[` — vạch "Giữ từ đây" đứng NGAY TRƯỚC khối tại `importPreviewBlockRangeStart`
                        (mục 9, vòng rà bước 4; bản dựng khoá `web-import.html:284`). CHỈ trên đường
                        URL (`v-if` cha đã chốt `importPreviewLastSubmittedFrom === 'urls'`) — mốc
                        không có nghĩa gì ở đường khác vì tầng 2 rỗng ở đó.
                      -->
                      <li v-if="importPreviewBlockRangeStart === row.index" class="ip-block-range-marker" role="presentation">
                        {{ t('mode.library.preview.tier2_range_start_marker') }}
                      </li>
                      <li
                        :id="blockDomId(row.index)"
                        :data-ip-block-index="row.index"
                        class="ip-block"
                        :class="blockStateClass(blockAt(row.index), row.index)"
                        role="option"
                        :aria-selected="blockRowFocused(row.index)"
                        :aria-description="t(blockStateMessageKey(blockAt(row.index)))"
                        @mousedown="setImportPreviewBlockFocus(row.index)"
                      >
                        <div class="ip-block-gutter" aria-hidden="true"></div>
                        <div class="ip-block-body">
                          <p class="ip-block-text"
                            ><!-- aura-allow-text: DỮ LIỆU (thân khối đã bóc thật từ Rust, hoặc alt/src ảnh; KHÔNG markup — AD-16). --><span
                              v-for="(piece, i) in blockPiecesOf(blockAt(row.index))"
                              :key="i"
                              :class="{ 'ip-cleanup-struck': piece.struck }"
                              >{{ piece.text }}<!-- aura-allow-text: KẾT QUẢ của `t()`, tham số là DỮ LIỆU (mẫu luật). --><span
                                v-if="piece.struck"
                                class="ip-cleanup-hint"
                                >{{ strikeLabelOf(piece) }}</span
                              ></span
                            ></p
                          >
                          <div
                            v-if="importPreviewBlockTranslationAt(row.index) !== null"
                            class="ip-block-tr"
                            data-ip-block-translation
                            :data-kind="importPreviewBlockTranslationAt(row.index)?.kind"
                          >
                            <!-- aura-allow-text: DỮ LIỆU (câu dịch tham khảo của khối, không markup — AD-16). -->
                            <p
                              v-if="blockTranslationText(row.index) !== ''"
                              class="ip-block-tr-text"
                              data-ip-block-translation-text
                              >{{ blockTranslationText(row.index) }}</p
                            >
                            <div class="ip-block-tr-line" role="status" data-ip-block-translation-line>
                              <span v-if="importPreviewBlockTranslationAt(row.index)?.kind === 'running'" class="ip-block-tr-source">{{
                                t('mode.library.preview.tier2_quick_block_running')
                              }}</span>
                              <!-- aura-allow-text: DỮ LIỆU (tên mô hình do nhà cung cấp trả về). -->
                              <span v-else-if="importPreviewBlockTranslationAt(row.index)?.kind === 'done'" class="ip-block-tr-source">{{
                                blockTranslationModel(row.index)
                              }}</span>
                              <span v-else-if="importPreviewBlockTranslationAt(row.index)?.kind === 'missing'" class="ip-block-tr-source">{{
                                t('mode.library.preview.tier2_quick_block_missing')
                              }}</span>
                              <span v-else-if="blockTranslationError(row.index) !== null" class="ip-block-tr-source">
                                <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                                {{ tError(blockTranslationError(row.index)!) }}
                              </span>
                              <button
                                v-if="importPreviewBlockTranslationAt(row.index)?.kind === 'done'"
                                type="button"
                                class="ui-btn ui-btn--quiet"
                                data-ip-block-translation-retranslate
                                :tabindex="blockRowFocused(row.index) ? undefined : -1"
                                :disabled="quickTranslateDisabled || importPreviewQuickBatchRunning"
                                @mousedown.prevent
                                @click="dispatch('import.preview.quick_retranslate_block')"
                              >
                                {{ t('mode.library.preview.tier2_quick_block_retranslate') }}
                              </button>
                              <button
                                v-if="
                                  importPreviewBlockTranslationAt(row.index)?.kind === 'missing' ||
                                  importPreviewBlockTranslationAt(row.index)?.kind === 'failed'
                                "
                                type="button"
                                class="ui-btn ui-btn--quiet"
                                data-ip-block-translation-retry
                                :tabindex="blockRowFocused(row.index) ? undefined : -1"
                                :disabled="quickTranslateDisabled || importPreviewQuickBatchRunning"
                                @mousedown.prevent
                                @click="dispatch('import.preview.quick_translate_block')"
                              >
                                {{ t('mode.library.preview.tier2_quick_block_retry') }}
                              </button>
                            </div>
                          </div>
                          <div v-if="blockRowFocused(row.index)" class="ip-block-actions">
                            <button
                              type="button"
                              class="ui-btn"
                              :title="blockActionTitle('import.preview.block_toggle_kept')"
                              :disabled="blockActionsDisabled"
                              @mousedown.prevent
                              @click="dispatch('import.preview.block_toggle_kept')"
                            >
                              {{ t(blockAt(row.index).kept ? 'mode.library.preview.tier2_action_drop' : 'mode.library.preview.tier2_action_keep') }}
                            </button>
                            <button
                              type="button"
                              class="ui-btn"
                              :title="blockActionTitle('import.preview.block_mark_range_start')"
                              :disabled="blockActionsDisabled"
                              @mousedown.prevent
                              @click="dispatch('import.preview.block_mark_range_start')"
                            >
                              {{ t('mode.library.preview.tier2_action_range_start') }}
                            </button>
                            <button
                              v-if="importPreviewBlockRangeStart !== null && importPreviewBlockRangeStart !== row.index"
                              type="button"
                              class="ui-btn"
                              :title="blockActionTitle('import.preview.block_confirm_range')"
                              :disabled="blockActionsDisabled"
                              @mousedown.prevent
                              @click="dispatch('import.preview.block_confirm_range')"
                            >
                              {{ t('mode.library.preview.tier2_action_range_end') }}
                            </button>
                          </div>
                        </div>
                      </li>
                  </template>
                  </template>
                </ol>
                <p v-else-if="importPreviewSelectedBlocks !== null" class="ip-tier-empty-reason">
                  {{ t('mode.library.preview.tier2_empty_blocks') }}
                </p>
                <p v-else class="ip-tier-empty-reason">
                  {{ t(cleanupTierEmptyMessageKey(normalizedTierEmptyReason())) }}
                </p>
              </section>
              <section
                v-if="importPreviewSelectedChapters !== null && importPreviewSelectedChapters.chapter_count > 1"
                class="ip-tier ip-tier-chapters"
                aria-labelledby="ip-tier-4-title"
              >
                <!-- aura-allow-text: KẾT QUẢ của `t()`, số đếm từ Rust. -->
                <h3 v-if="importPreviewLastSubmittedFrom === 'urls'" id="ip-tier-4-title" class="ip-tier-title">{{ t('mode.library.preview.chapters_total', { count: groupThousands(chapterCursorTotal) }) }}</h3>
                <label class="ip-chapters-sort-toggle ui-check">
                  <input
                    type="checkbox"
                    :checked="chapterSortByLength"
                    @change="onToggleChapterSortByLength($event)"
                  />
                  {{ t('mode.library.preview.chapters_sort_by_length') }}
            </label>

                <!--
                  ═══════ MỘT `v-for` DUY NHẤT cho tầng 4 (Story 6.10) ═══════
                  Thay ba nhánh cũ (`chapterEntriesSortedByLength`/`.first`/`.last`) —
                  [`chapterEntriesRendered`] đã áp sẵn sắp xếp + lọc + co gọn theo ĐÚNG một thứ tự;
                  `⋯` giờ là một PHẦN TỬ trong CHÍNH mảng đó, không một `<li v-if>` rời đứng cạnh.
                -->
                <ul
                  ref="chaptersList"
                  class="ip-chapters-list"
                  role="listbox"
                  tabindex="-1"
                  :aria-label="t('mode.library.preview.tier4_title')"
                  :aria-activedescendant="currentChapterDomId ?? undefined"
                >
                  <template v-for="row in chapterEntriesRendered" :key="row.kind === 'entry' ? row.entry.ord : 'ellipsis'">
                    <li v-if="row.kind === 'ellipsis'" class="ip-chapters-ellipsis" aria-hidden="true">⋯</li>
                    <li
                      v-else
                      :id="chapterDomId(row.entry.ord)"
                      class="ip-chapters-entry"
                      :class="{
                        'ip-chapters-entry-current': row.entry.ord - 1 === importPreviewChapterCursor,
                        'ip-chapters-entry-needs-review': row.entry.needs_review,
                      }"
                      role="option"
                      :aria-selected="row.entry.ord - 1 === importPreviewChapterCursor"
                    >
                      <!-- aura-allow-text: DỮ LIỆU (số thứ tự Chương từ Rust, KHÔNG markup — AD-16). -->
                      <span class="ip-chapters-ord">{{ row.entry.ord }}</span>
                      <span v-if="row.entry.title !== null" class="ip-chapters-title">
                        <!-- aura-allow-text: DỮ LIỆU (dòng khớp mẫu, KHÔNG markup — AD-16). -->
                        {{ row.entry.title }}
                      </span>
                      <span v-else class="ip-chapters-title ip-chapters-title-none">
                        {{ t('mode.library.preview.chapters_no_title') }}
                      </span>
                      <!--
                        **THÊM (Story 6.6b)** — tên tệp NGUỒN của Chương này, chỉ có mặt trên
                        đường N tệp (`row.entry.source_file` là `null` cho MỌI đường khác — xem
                        doc-comment `ChapterSplitPreviewEntryWire::source_file`).
                      -->
                      <span v-if="row.entry.source_file !== null" class="ip-chapters-source-file">
                        <!-- aura-allow-text: DỮ LIỆU (đường dẫn tệp, KHÔNG markup — AD-16). -->
                        {{ row.entry.source_file }}
                      </span>
                      <span class="ip-chapters-length">
                        {{ t('mode.library.preview.chapters_length', { count: String(row.entry.length) }) }}
                      </span>
                      <span v-if="row.entry.needs_review" class="ip-chapters-needs-review-badge">
                        {{ t('mode.library.preview.chapters_needs_review_badge') }}
                        <span
                          v-for="cause in row.entry.review_causes"
                          :key="cause"
                          class="ip-chapters-review-cause"
                        >
                          {{ t(reviewCauseMessageKey(cause)) }}
                        </span>
                      </span>
                    </li>
                  </template>
                </ul>
              </section>
              <section v-else-if="importPreviewSelectedChapters === null" class="ip-tier" aria-labelledby="ip-tier-4-title">
                <h3 id="ip-tier-4-title" class="ip-tier-title">{{ t('mode.library.preview.tier4_title') }}</h3>
                <p class="ip-tier-empty-reason">
                  {{ t(chaptersTierEmptyMessageKey(normalizedTierEmptyReason())) }}
                </p>
              </section>
              <section
                v-if="importPreviewLastSubmittedFrom !== 'urls'"
                class="ip-tier ip-tier-text"
                aria-labelledby="ip-tier-2-title"
              >
                <h3 id="ip-tier-2-title" class="ip-tier-title">{{ t('mode.library.preview.tier2_text_title') }}</h3>
                <template v-if="importPreviewSelectedCleanup !== null">
                  <p v-if="importPreviewSelectedCleanup.window_truncated" class="ip-cleanup-window-note">
                    {{ t('mode.library.preview.tier_cleanup_window_truncated') }}
                  </p>
                  <!-- AD-16: text pieces are data, written without whitespace between the spans. -->
                  <p v-if="cleanupPieces.length > 0" class="ip-cleanup-text"
                    ><!-- aura-allow-text: DỮ LIỆU (văn bản Chương thật, không phải chuỗi giao diện). --><span
                      v-for="(piece, i) in cleanupPieces"
                      :key="i"
                      :class="{ 'ip-cleanup-struck': piece.struck }"
                      :tabindex="piece.struck ? 0 : undefined"
                      >{{ piece.text }}<!-- aura-allow-text: KẾT QUẢ của `t()`, tham số là DỮ LIỆU (mẫu luật). --><span
                        v-if="piece.struck"
                        class="ip-cleanup-hint"
                        >{{ strikeLabelOf(piece) }}</span
                      ></span
                    ></p
                  >
                  <p v-else class="ip-tier-empty-reason">
                    {{ t('mode.library.preview.tier_cleanup_text_empty') }}
                  </p>
                </template>
                <p v-else class="ip-tier-empty-reason">
                  {{ t(cleanupTierEmptyMessageKey(normalizedTierEmptyReason())) }}
                </p>
              </section>
            </div>
          </div>
        </div>
        <footer class="ip-footer">
          <div class="ip-footer-notes">
            <p v-if="lockedReason !== null" class="ip-tier-empty-reason ip-url-locked-reason" role="status">
              <!-- aura-allow-text: the output of t(). -->
              {{ lockedReason }}
            </p>
            <p v-if="importPreviewConfirmError !== null" class="ip-status ip-error" role="alert">
              <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
              {{ tError(importPreviewConfirmError) }}
            </p>
            <p v-else-if="importPreviewConfirming" class="ip-status" role="status">
              {{ t('mode.library.preview.confirming') }}
            </p>
            <p v-if="importPreviewImageProgress !== null" class="ip-status ip-image-progress" role="status">
              {{
                t('mode.library.preview.url_image_progress', {
                  completed: String(importPreviewImageProgress.completed),
                  total: String(importPreviewImageProgress.total),
                })
              }}
              <button
                type="button"
                class="ip-act ui-btn"
                :disabled="importPreviewImageDownloadCancelling"
                @click="dispatch('import.preview.cancel_image_download')"
              >
                <!-- aura-allow-text: qua t() cả hai nhánh, Kiểm A2 không đọc tĩnh được toán tử ba ngôi. -->
                {{
                  importPreviewImageDownloadCancelling
                    ? t('mode.library.preview.url_image_progress_cancelling')
                    : t('mode.library.preview.url_image_progress_cancel')
                }}
              </button>
            </p>

            <!--
              🔴 Story 6.8 (NFR19) — dòng tóm tắt nhật ký domain. ĐẶT Ở ĐÂY, NGOÀI khối bốn tầng
              (khối đó đóng ở `</template>` phía trên, xem doc-comment §Code Map spec 6.8): một
              mục hỏng làm bốn tầng biến mất (`importPreview === null`), nhưng đây chính là lúc
              mạng đã bị gọi NHIỀU NHẤT — dòng này phải sống sót qua chính ca đó. `v-if > 0`: một
              lượt dán chưa bấm tải chưa hề gọi mạng, chân màn không được có dòng domain nào
              (I/O Matrix spec 6.8, hàng 1).
            -->
            <p v-if="importPreviewDomainLogDomainCount > 0" class="ip-domain-log-summary" role="status">
              {{ t('mode.library.preview.domain_log_summary', { count: String(importPreviewDomainLogDomainCount) }) }}
              <button type="button" class="ip-domain-log-view ui-btn ui-btn--quiet" @click="dispatch('settings.privacy.open')">
                {{ t('mode.library.preview.domain_log_view') }}
              </button>
            </p>
            <p v-if="importPreviewUrlDuplicatesDropped > 0" class="ip-domain-log-summary" role="status">
              {{ t('mode.library.preview.url_duplicates_dropped', { count: String(importPreviewUrlDuplicatesDropped) }) }}
            </p>

            <p v-if="importPreview !== null" class="ip-footer-meta">
              <strong v-if="importPreviewSelectedChapters !== null" class="ip-footer-chapters" data-ip-footer-chapters>
                <!-- aura-allow-text: KẾT QUẢ của `t()`, số đếm từ Rust. -->
                {{ t('mode.library.preview.chapters_total', { count: groupThousands(importPreviewSelectedChapters.chapter_count) }) }}
              </strong>
              <span v-if="importPreviewTotalChars !== null" data-ip-footer-chars>
                <!-- aura-allow-text: KẾT QUẢ của `groupThousands()`, tổng độ dài Chương webview cộng. -->
                {{ t('mode.library.preview.chapters_length', { count: groupThousands(importPreviewTotalChars) }) }}
              </span>
              <span data-ip-glossary-estimate role="status">
                {{ t('mode.library.preview.summary_glossary_estimate') }}
                <!-- aura-allow-text: qua t() ở mọi nhánh, Kiểm A2 không đọc tĩnh được chuỗi nhánh. -->
                {{ glossaryEstimateText }}
              </span>
            </p>
          </div>
          <div class="ip-actions">
            <button
              type="button"
              class="ip-act ui-btn ui-btn--lg ui-btn--pair"
              :disabled="importPreviewConfirming"
              @click="dispatch('import.preview.cancel')"
            >
              {{ t('command.import.preview.cancel') }}
            </button>
            <button
              type="button"
              class="ip-act ip-act-primary ui-btn ui-btn--lg ui-btn--primary ui-btn--pair"
              :disabled="
                importPreviewConfirming ||
                !importPreviewCanConfirm ||
                importPreviewUrlImportBusy ||
                importPreviewFileImportBusy
              "
              @click="dispatch('import.preview.confirm')"
            >
              <!-- aura-allow-text: KẾT QUẢ của `t()`, nhãn có số Chương. -->
              {{ confirmLabel }}
              <!-- aura-allow-text: tên phím lấy từ `shortcutDisplayFor`, không phải câu văn. -->
              <kbd class="ui-kbd" aria-hidden="true">{{ shortcutDisplayFor('import.preview.confirm') }}</kbd>
            </button>
          </div>
        </footer>
      </template>
    </section>
  </div>
</template>

<style scoped>
.ip-screen {
  width: 100%;
  height: 100%;
}

.ip-panel {
  display: flex;
  flex-direction: column;
  width: 100%;
  height: 100%;
}

.ip-two {
  display: grid;
  flex: 1;
  grid-template-columns: 343px minmax(0, 1fr);
  grid-template-rows: minmax(0, 1fr);
  gap: calc(var(--space-unit) * 2);
  min-height: 0;
}

.ip-two--sources {
  grid-template-columns: minmax(0, 1fr);
}

.ip-main {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  border-radius: var(--radius-default);
  background: var(--color-surface-page);
  box-shadow: var(--shadow-panel);
}

.ip-main-head {
  display: flex;
  flex: none;
  flex-wrap: wrap;
  align-items: center;
  gap: calc(var(--space-unit) * 1) calc(var(--space-unit) * 2);
  padding: calc(var(--space-unit) * 2) calc(var(--space-unit) * 3) calc(var(--space-unit) * 1);
}

.ip-main-head .ip-tier-title {
  margin: 0;
}

.ip-main-acts {
  display: flex;
  gap: calc(var(--space-unit) * 1);
  margin-left: auto;
}

.ip-main-scroll {
  container: ip-text / inline-size;
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 3) calc(var(--space-unit) * 3);
}

.ip-main-scroll:first-child {
  padding-top: calc(var(--space-unit) * 2);
}

.ip-main-scroll:focus-visible {
  outline: 2px solid var(--color-primary);
  outline-offset: -2px;
}

.ip-group + .ip-group:not(:empty) {
  margin-top: calc(var(--space-unit) * 4);
  padding-top: calc(var(--space-unit) * 3);
  border-top: 1px solid var(--color-outline);
}

.ip-group-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: calc(var(--space-unit) * 1);
  margin-bottom: calc(var(--space-unit) * 2);
}

.ip-group-title {
  margin: 0;
  font-family: var(--face-ui-md-strong);
  font-size: var(--font-ui-md-strong);
  font-weight: var(--weight-ui-md-strong);
  line-height: var(--leading-ui-md-strong);
  color: var(--color-on-surface);
}

.ip-group--rows > .ip-group-title {
  margin-bottom: calc(var(--space-unit) * 1);
}

.ip-group-tag,
.ip-field > label,
.ip-field > span:first-child {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.ip-field {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: calc(var(--space-unit) * 1);
}

.ip-field + .ip-field {
  margin-top: calc(var(--space-unit) * 2);
}

.ip-name-value {
  font-family: var(--face-read-md);
  font-size: var(--font-read-md);
  font-weight: var(--weight-ui-md-strong);
  line-height: var(--leading-read-md);
  color: var(--color-on-surface);
  word-break: break-word;
}

.ip-field-value {
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface);
}

.ip-config {
  align-self: start;
  min-width: 0;
  max-height: 100%;
  overflow-y: auto;
  padding: calc(var(--space-unit) * 2);
  border-radius: var(--radius-default);
  background: var(--color-surface);
  box-shadow: var(--shadow-panel);
}

.ip-name-input {
  font-family: var(--face-read-md);
  font-size: var(--font-read-md);
  font-weight: var(--weight-ui-md-strong);
  line-height: var(--leading-read-md);
}

.ip-footer {
  display: flex;
  flex: none;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-panel-inline);
  margin: calc(var(--space-unit) * 2) calc(var(--space-unit) * -3) calc(var(--space-unit) * -2);
  padding: calc(var(--space-unit) * 2) var(--space-screen-inline);
  border-top: 1px solid var(--color-outline);
  background: var(--color-surface);
}

.ip-footer-notes {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1) calc(var(--space-unit) * 3);
  min-width: 0;
}

.ip-footer-meta {
  display: flex;
  order: -1;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1) calc(var(--space-unit) * 3);
  margin: 0;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface-variant);
}

.ip-footer-chapters {
  font-weight: var(--weight-ui-md-strong);
  color: var(--color-on-surface);
}

.ip-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: var(--space-panel-inline);
  margin-bottom: var(--space-panel-block);
}

.ip-title {
  margin: 0;
  font-family: var(--face-read-title);
  font-size: var(--font-read-title);
  font-weight: var(--weight-read-title);
  line-height: var(--leading-read-title);
  color: var(--color-on-surface);
}

.ip-status {
  margin: 0 0 var(--space-panel-block) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.ip-empty {
  margin: 0 0 var(--space-panel-block) 0;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface-variant);
}

.ip-error {
  color: var(--color-error);
}

.ip-tier {
  margin: 0;
}

.ip-tier + .ip-tier {
  margin-top: calc(var(--space-unit) * 2);
  padding-top: calc(var(--space-unit) * 2);
  border-top: 1px solid var(--color-outline);
}

.ip-tier-title {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  font-weight: var(--weight-ui-md-strong, var(--weight-ui-md));
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface);
}

.ip-strip-hint {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.ip-strip {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
  gap: calc(var(--space-unit) * 1);
}

.ip-candidate {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: calc(var(--space-unit) * 1);
  padding: 6px; /* aura-allow-spacing: 1px border sits inside the 7px inset */
  border: 1px solid var(--color-outline);
  cursor: pointer;
}

.ip-candidate:not(.ip-candidate-selected):has(input:focus-visible) {
  border-color: var(--color-primary);
}

.ip-candidate-selected {
  border-color: var(--color-primary);
}

.ip-candidate::before {
  display: none;
}

.ip-candidate-radio {
  align-self: center;
  margin-top: 0;
}

.ip-candidate-label {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  font-weight: var(--weight-ui-md-strong, var(--weight-ui-md));
  color: var(--color-on-surface);
}

/* 🔴 §Always spec 6.3 — mẫu chữ trong dải đặt ở CỠ `read`, không cỡ giao diện. */
.ip-candidate-preview {
  font-family: var(--face-read-md);
  font-size: var(--font-read-md);
  line-height: var(--leading-read-md);
  color: var(--color-on-surface);
  word-break: break-word;
}

.ip-candidate-undecodable {
  color: var(--color-on-surface-variant);
}

/* ── Story 6.9 — tầng 2, dãy khối cả trang (FR123) ──────────────────────────────── */

.ip-tier2-counts {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.ip-tier2-range-notice {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-error);
}

.ip-chapter-cursor-row {
  display: flex;
}

.ip-quick {
  display: flex;
  flex: 1 0 100%;
  flex-wrap: wrap;
  align-items: center;
  gap: calc(var(--space-unit) * 1) calc(var(--space-unit) * 2);
}

.ip-quick-note,
.ip-quick-status,
.ip-block-tr-source {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.ip-block-tr {
  max-width: round(up, 68ch, 7px);
  margin-top: calc(var(--space-unit) * 1);
}

.ip-block-tr-text {
  margin: 0;
  font-family: var(--face-read-md);
  font-size: var(--font-read-md);
  line-height: var(--leading-read-md);
  color: var(--color-on-surface);
  word-break: break-word;
  white-space: pre-wrap;
}

.ip-block-tr-line {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: calc(var(--space-unit) * 1) calc(var(--space-unit) * 2);
}

/* Out of flow: moving the focus must not move the rows under the pointer. */
.ip-block-actions {
  position: absolute;
  top: calc(var(--space-unit) * 1.5); /* aura-allow-spacing: centres a 28px button on the 35px first line */
  right: calc(var(--space-unit) * 1);
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: calc(var(--space-unit) * 1);
  max-width: calc(var(--space-unit) * 32);
}

.ip-blocks-ranging .ip-block {
  min-height: calc(var(--space-unit) * 12);
}

@container ip-text (max-width: 819px) {
  .ip-block .ip-block-body {
    padding-bottom: calc(var(--space-unit) * 6);
  }

  .ip-block-actions {
    top: auto;
    bottom: calc(var(--space-unit) * 1);
    max-width: none;
  }
}

.ip-blocks {
  margin: 0 calc(var(--space-unit) * -2);
  padding: 0;
  list-style: none;
  border: 1px solid transparent;
  border-radius: var(--radius-default);
}

.ip-blocks:focus-visible {
  outline: none;
  border-color: var(--color-primary);
}

/* Mốc `[` — vạch "Giữ từ đây" (mục 9, vòng rà bước 4). Cùng chữ `.ip-tier2-range-notice`
   (một cảnh báo/hướng dẫn tầng 2), khác MÀU — đây KHÔNG phải lỗi, dùng `primary` (cùng tông
   tiêu điểm bàn phím `.ip-block-focused`) thay `error`. */
.ip-block-range-marker {
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 1) 6px; /* aura-allow-spacing: bottom border sits inside the 7px inset */
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-primary);
  border-bottom: 1px solid var(--color-outline);
}

/* 🔴 §Always spec 6.9 — tiêu điểm bàn phím dùng `primary` qua `border-left`, KHÔNG
   `box-shadow` (Kiểm F cấm tuyệt đối, không miễn trừ). Vạch TRẠNG THÁI (giữ/loại) sống RIÊNG
   ở `.ip-block-gutter` — hai tín hiệu độc lập, một khối có thể vừa `dropped` vừa đang giữ
   tiêu điểm. */
.ip-block {
  display: flex;
  border-left: 2px solid transparent;
  border-radius: var(--radius-default);
}

.ip-block-focused {
  border-left-color: var(--color-primary);
  background: var(--color-surface-accent);
}

.ip-block:not(.ip-block-focused) {
  cursor: pointer;
}

/* Vạch TRẠNG THÁI — cùng ngữ pháp vạch lề segment của `GridPanel.vue`
   (`confirmed`/`tm-rule`/`ornament`, EXPERIENCE.md:89-92). Mặc định "Đoán là nội dung". */
.ip-block-gutter {
  flex: none;
  width: 2px;
  margin: calc(var(--space-unit) * 1) 0;
  background-color: var(--color-tm-rule);
}

.ip-block-kept-confirmed .ip-block-gutter {
  background-color: var(--color-confirmed);
}

.ip-block-dropped .ip-block-gutter {
  background-color: var(--color-ornament);
}

.ip-block-body {
  position: relative;
  flex: 1 1 auto;
  min-width: 0;
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 2);
}

.ip-block-text {
  max-width: round(up, 68ch, 7px);
  margin: 0;
  font-family: var(--face-read-md);
  font-size: var(--font-read-md);
  line-height: var(--leading-read-md);
  color: var(--color-on-surface);
  word-break: break-word;
  white-space: pre-wrap;
}

/* §Always spec 6.9 — khối đã loại đổi CẢ thang chữ (đọc → giao diện), không chỉ màu. Token
   `ui-md-wrap` — token họ `ui` DUY NHẤT khai `wraps: true`, đúng vai cho thân khối nhiều
   dòng (KHÔNG `ui-label`, 11px/`wraps: false`, sai vai — xem doc-comment Task list spec 6.9). */
.ip-block-dropped .ip-block-text {
  font-family: var(--face-ui-md-wrap);
  font-size: var(--font-ui-md-wrap);
  line-height: var(--leading-ui-md-wrap);
  color: var(--color-on-surface-variant);
}

.ip-band {
  display: flex;
  align-items: center;
  gap: calc(var(--space-unit) * 2);
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 2);
  border-bottom: 1px solid var(--color-outline);
  border-left: 2px solid transparent;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
  cursor: pointer;
}

.ip-band-focused {
  border-left-color: var(--color-primary);
}

.ip-band-title {
  flex: none;
  color: var(--color-on-surface);
}

.ip-band-sample {
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ip-band-toggle {
  flex: none;
  color: var(--color-primary);
}

/* ── Story 6.5 — tầng 3, luật làm sạch ──────────────────────────────────────────── */

.ip-cleanup-window-note {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

/* 🔴 §Always spec 6.5 — cùng luật tầng bảng mã/chuẩn hoá: mẫu chữ ở CỠ `read`. */
.ip-cleanup-text {
  max-width: round(up, 68ch, 7px);
  margin: 0 0 calc(var(--space-unit) * 2) 0;
  font-family: var(--face-read-md);
  font-size: var(--font-read-md);
  line-height: var(--leading-read-md);
  color: var(--color-on-surface);
  word-break: break-word;
  white-space: pre-wrap;
}

/* 🔴 `ornament` là màu của NÉT, KHÔNG BAO GIỜ là màu của chữ (`DESIGN.md:213`,
   `check:tokens` `neverTextTokens`, đo 2,44/2,64 — trượt AA). Gạch ngang dùng
   `text-decoration-color`, KHÔNG `color` — đúng mockup `web-import.html:103`. */
.ip-cleanup-struck {
  color: var(--color-on-surface-variant);
  text-decoration-line: line-through;
  text-decoration-color: var(--color-ornament);
  text-decoration-thickness: 1px;
  position: relative;
}

.ip-cleanup-hint {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}

.ip-cleanup-struck:hover > .ip-cleanup-hint,
.ip-cleanup-struck:focus-visible > .ip-cleanup-hint,
.ip-block-focused .ip-cleanup-hint {
  top: 100%;
  left: 0;
  width: auto;
  height: auto;
  overflow: visible;
  clip-path: none;
  padding: 0 calc(var(--space-unit) * 1);
  border: 1px solid var(--color-outline);
  background: var(--color-surface);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface);
  text-decoration-line: none;
  box-shadow: var(--shadow-popover);
}

.ip-cleanup-rules {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  margin: 0 0 calc(var(--space-unit) * 2) 0;
}

.ip-cleanup-rule {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: calc(var(--space-unit) * 1);
}

/* `<form>` bọc riêng mỗi thao tác (xem chú thích tại template) — `display: contents` để
   thẻ `<form>` không tự thành một hộp bố cục, giữ nút BÊN TRONG cư xử như một con trực
   tiếp của flex `.ip-cleanup-rule`. */
.ip-cleanup-action-form,
.ip-cleanup-edit-form {
  display: contents;
}

.ip-cleanup-rule-body {
  flex: 1 1 calc(100% - var(--space-unit) * 5);
  min-width: 0;
}

/* 🔴 Mẫu luật là dữ liệu người dùng tự soạn (regex/chuỗi con) — cỡ `mono` để phân biệt CHỮ
   THẬT với CÚ PHÁP MẪU, đúng vai trò cột "rx" của mockup. */
.ip-cleanup-pattern {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-mono);
  font-size: var(--font-ui-mono);
  line-height: var(--leading-ui-mono);
  color: var(--color-on-surface);
  word-break: break-all;
}

.ip-cleanup-rule-off .ip-cleanup-pattern {
  color: var(--color-on-surface-variant);
}

.ip-cleanup-meta {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.ip-cleanup-tier {
  flex: none;
  margin: 0 auto 0 calc(var(--space-unit) * 4);
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  line-height: var(--leading-ui-label);
  font-weight: var(--weight-ui-md-strong, var(--weight-ui-md));
  text-transform: uppercase;
  letter-spacing: var(--tracking-ui-label);
  color: var(--color-on-surface-variant);
  border: 1px solid var(--color-outline);
  padding: 0 6px; /* aura-allow-spacing: right/left border sits inside the 7px inset */
}

.ip-cleanup-edit,
.ip-cleanup-delete,
.ip-cleanup-save,
.ip-cleanup-cancel {
  flex: none;
}

/* `<fieldset>` bọc nhóm điều khiển của mỗi form CRUD (khuôn `GlossaryQuickAdd.vue` —
   `:disabled` trên CHÍNH `<fieldset>` khoá nguyên khối bằng một thuộc tính HTML gốc, không
   lặp `:disabled` trên từng ô). Reset toàn bộ khung mặc định của trình duyệt VÀ giữ
   `display: contents` để nó không tự thành một hộp bố cục — các control bên trong vẫn cư xử
   như con trực tiếp của flex `.ip-cleanup-rule`/`.ip-cleanup-add`, đúng lý do `.ip-cleanup-action-form`/
   `.ip-cleanup-edit-form` đã dùng `display: contents` ở trên. */
.ip-cleanup-fieldset-inline {
  display: contents;
  margin: 0;
  padding: 0;
  border: 0;
  min-width: 0;
}

.ip-cleanup-edit-pattern {
  flex: 1;
  min-width: 0;
}

.ip-cleanup-edit-kind,
.ip-cleanup-add-kind {
  flex: none;
}

.ip-cleanup-add {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: calc(var(--space-unit) * 1);
  margin: 0 0 calc(var(--space-unit) * 1) 0;
}

.ip-cleanup-add-pattern {
  flex: 1;
  min-width: round(up, 12ch, 7px);
}

.ip-cleanup-add-submit {
  flex: none;
}

.ip-cleanup-error {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-error);
}

/* ── Story 6.6 — tầng 4, tách Chương ────────────────────────────────────────────── */

.ip-chapters-pattern-row {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  margin: 0 0 calc(var(--space-unit) * 1) 0;
}

.ip-chapters-pattern-kind {
  flex: none;
  align-self: flex-end;
}

.ip-chapters-error {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-error);
}

.ip-chapters-sort-toggle {
  display: inline-flex;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
  cursor: pointer;
}

.ip-chapters-list {
  margin: 0;
  padding: 0;
  list-style: none;
}

.ip-chapters-entry {
  display: flex;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 1) calc(var(--space-unit) * 1) 5px; /* aura-allow-spacing: 2px left border sits inside the 7px inset */
  border-left: 2px solid transparent;
}

/* Story 6.10a — Chương con trỏ đang chọn, cùng khuôn `.ip-block-focused` (§Always spec 6.9:
   `border-left` màu `primary`, KHÔNG `box-shadow`). */
.ip-chapters-entry-current {
  border-left-color: var(--color-primary);
}

.ip-chapters-ord {
  flex: none;
  min-width: round(up, 3ch, 7px);
  font-family: var(--face-ui-mono);
  font-size: var(--font-ui-mono);
  color: var(--color-on-surface-variant);
  text-align: right;
}

.ip-chapters-title {
  flex: 1;
  min-width: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ip-chapters-title-none {
  color: var(--color-on-surface-variant);
}

.ip-chapters-length {
  flex: none;
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  color: var(--color-on-surface-variant);
}

/* Story 6.6b — tên tệp nguồn, cùng khuôn `.ip-chapters-length` (nhãn phụ, cùng cấp). */
.ip-chapters-source-file {
  flex: none;
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  color: var(--color-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  max-width: 196px;
}

.ip-chapters-ellipsis {
  text-align: center;
  color: var(--color-on-surface-variant);
}

.ip-chapters-needs-review-badge {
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

.ip-chapters-review-cause {
  color: var(--color-on-surface-variant);
}

/* Story 6.10 — chip "N cần xem · M sạch" + dòng tách hai vế + cờ tin cậy thấp. */
.ip-chapter-filter-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: calc(var(--space-unit) * 1);
}

.ip-chapter-filter-chip-clean {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.ip-chapter-filter-note,
.ip-chapter-filter-breakdown {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
}

.ip-chapter-filter-low-confidence {
  margin: 0;
  padding: 6px; /* aura-allow-spacing: 1px border sits inside the 7px inset */
  border: 1px solid var(--color-error);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-error);
}

.ip-tier-empty-reason {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

/* Story 6.7 — danh sách mục-theo-link. Cùng khuôn `.ip-chapters-*` ngay trên. */
.ip-url-items {
  margin: 0;
  padding: 0;
  list-style: none;
}

.ip-url-item {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: calc(var(--space-unit) * 1);
  padding: calc(var(--space-unit) * 1) 0;
}

.ip-url-position {
  flex: none;
  min-width: round(up, 3ch, 7px);
  font-family: var(--face-ui-mono);
  font-size: var(--font-ui-mono);
  color: var(--color-on-surface-variant);
  text-align: right;
}

.ip-url-address {
  flex: 1;
  min-width: round(up, 20ch, 7px);
  font-family: var(--face-ui-mono);
  font-size: var(--font-ui-mono);
  color: var(--color-on-surface);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ip-url-ok {
  flex: none;
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  color: var(--color-on-surface-variant);
}

.ip-url-reason {
  min-width: 0;
  overflow-wrap: anywhere;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-error);
}

.ip-url-action-form {
  display: contents;
}

.ip-url-reload,
.ip-url-remove {
  flex: none;
}

.ip-url-locked-reason {
  color: var(--color-error);
}

.ip-footer-notes > p {
  margin: 0;
}

.ip-domain-log-summary {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.ip-domain-log-view {
  margin-left: calc(var(--space-unit) * 1);
}

.ip-actions {
  display: flex;
  flex: none;
  gap: calc(var(--space-unit) * 1);
}

</style>
