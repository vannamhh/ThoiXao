/**
 * State của lớp phủ **Duyệt hàng loạt một phím** — Story 3.8, FR53/FR55.
 *
 * ─────────────────────────────────────────────────────────────────────────────
 * 🔴 VÌ SAO STATE SỐNG Ở ĐÂY (`src/`, không `src/panels/`)
 * ─────────────────────────────────────────────────────────────────────────────
 * Cùng lý do `glossarySettingsState.ts`/`glossaryQuickAddState.ts`: lớp phủ không phải một
 * panel của một chế độ cụ thể — nó nói về **cả ứng dụng** (danh sách toàn bộ bảng chờ của
 * Tác phẩm đang mở), đúng khuôn `ShortcutsOverlay.vue`/`GlossarySettingsOverlay.vue`.
 *
 * ⚠️ Tệp này dùng `ref`/`computed` của Vue **và** gọi `@tauri-apps/api` xuyên qua
 * `config/glossary.ts` — KHÔNG được `import` vào `src/commands/index.ts` (Kiểm C/D/E của
 * `npm run check:commands` nạp tệp đó bằng Node thuần). Sáu handler được TIÊM VÀO qua
 * `CommandDeps`, nối thật ở `src/main.ts`.
 *
 * ─────────────────────────────────────────────────────────────────────────────
 * 🔴 "CHƯA MỞ TÁC PHẨM" VS "ĐÃ MỞ, BẢNG CHỜ SẠCH" — HAI CA CÙNG HÌNH DẠNG `Ok([])`
 * ─────────────────────────────────────────────────────────────────────────────
 * `glossary_pending_candidates(open, ..)` phía Rust trả `Ok(vec![])` cho CẢ HAI ca (xem
 * doc-comment của nó, `commands/glossary.rs`) — và Rust của story này CHỈ được thêm một vỏ
 * IPC (bỏ ứng viên) cộng một `ORDER BY`, không được đổi hình dạng trả về của
 * `glossary_pending_candidates` để tự nó phân biệt hai ca đó (đúng ranh giới §Code Map).
 * Cách phân biệt: khi danh sách rỗng, hỏi THÊM một lượt `lookupGlossaryTerm('')` — adapter
 * ĐÃ CÓ SẴN (Story 3.3), không một vỏ IPC mới — chỉ để đọc `workTierAvailable`, đúng cờ mà
 * `GlossaryQuickAdd`/`quickAddWorkTierAvailable` đã dùng để biết "có Tác phẩm đang mở hay
 * không". Khi danh sách CÓ hàng, câu hỏi tự trả lời (bảng chờ chỉ tồn tại ở `project.db`,
 * có hàng ⇒ chắc chắn có Tác phẩm đang mở) — lượt hỏi thêm chỉ chạy đúng khi cần.
 */
import { computed, readonly, ref, watch } from 'vue'
import type { DeepReadonly, Ref } from 'vue'
import {
  approveGlossaryCandidate,
  lookupGlossaryTerm,
  pendingGlossaryCandidates,
  rejectGlossaryCandidate,
  glossaryImportScanUnfinished,
  rescanGlossaryCandidates,
} from './config/glossary'
import type { GlossaryCandidate, GlossaryCategory, GlossaryRescan } from './config/glossary'
import {
  cancelContextReference,
  lookupContextTranslation,
  quickTranslationLookup,
  translateContextReference,
} from './config/glossaryContextReference'
import type { AiTranslateUsageWire } from './config/aitranslate'
import { UNKNOWN_IPC_ERROR } from './config/aitranslate'
import { refreshWorkspaceCounts } from './workspaceCountsState'
import { beginQuickRun, endQuickRun, quickPurgeCount, quickRunBusyFor } from './quickTranslateRun'
import type { IpcError } from './i18n'
import { quickAiAutoEnabled, quickAiConfigRevision, refreshQuickAiConfigReadiness } from './quickAiConfigState'
import { aiTranslateActivity, aiTranslateActivityError } from './config/aiTranslateActivity'

/** Một hàng của bảng chờ, cùng phân loại đang chọn (mặc định `'other'` — §Design Notes của
 * spec: máy KHÔNG đoán phân loại) và kết quả quyết (nếu đã xử lý trong PHIÊN NÀY). */
export type GlossaryQueueRow = {
  candidate: GlossaryCandidate
  category: GlossaryCategory
  /** `null` == chưa xử lý. Đặt CHỈ KHI lượt ghi thành công — lỗi KHÔNG đổi trường này
   * (§I/O Matrix: "Lỗi ⇒ hàng KHÔNG đổi"). */
  outcome: 'accepted' | 'rejected' | null
  /** Marked "leave for later" in this session only; no write happens and `resolution` stays `NULL`. */
  left: boolean
}

/**
 * 🔴 Vị từ *"…HasLoaded"* mở rộng — Known pitfall trung tâm của dự án (`AGENTS.md`): một
 * danh sách rỗng không tự nói vì sao nó rỗng. NĂM trạng thái:
 * - `'unknown'` — chưa nạp lần nào (lớp phủ vừa mở, lượt tra đang bay);
 * - `'ipc_unavailable'` — cầu IPC vắng (chạy ngoài Tauri) — KHÔNG một lỗi, xem
 *   `pendingGlossaryCandidates`;
 * - `'error'` — lượt tải trượt THẬT (một `IpcError` đọc được qua [`queueLoadError`]);
 * - `'no_work'` — đã tải xong, nhưng chưa mở Tác phẩm nào;
 * - `'loaded'` — đã tải xong, có Tác phẩm đang mở (`queueRows` có thể rỗng == đã duyệt hết).
 */
export type GlossaryQueueStatus = 'unknown' | 'ipc_unavailable' | 'error' | 'no_work' | 'loaded'

// ─────────────────────────────────────────────────────────────────────────────
// State module-level — singleton của cả tiến trình, cùng khuôn glossaryQuickAddState.ts.
// ─────────────────────────────────────────────────────────────────────────────

const overlayOpen = ref(false)
const status = ref<GlossaryQueueStatus>('unknown')
const loadError = ref<IpcError | null>(null)
const rows = ref<GlossaryQueueRow[]>([])
const cursor = ref(0)
const saving = ref(false)
const actionError = ref<IpcError | null>(null)
const rescanning = ref(false)
const rescanResult = ref<GlossaryRescan | null>(null)
const decisionStamps = ref<number[]>([])
/** Survives close/reopen so the cursor returns to where the user stopped. */
let rememberedCandidateId: number | null = null

/** Số thứ tự lượt mở — chặn một lượt tải CHẬM ghi đè lên một lượt mở SAU nó đã về nhanh
 * hơn (đua round-trip IPC), cùng khuôn `sequence` của các state Glossary khác. Cũng vô hiệu
 * hoá một lượt Nhận/Bỏ đang bay từ một PHIÊN MỞ trước đó. */
let sequence = 0

/** Client-only error (no IPC round-trip) for accepting/rejecting an already-decided row,
 * instead of silently no-op'ing. Shaped like `IpcError` so `queueActionError`/`tError()`
 * can display it unchanged. */
const ALREADY_DECIDED_ERROR: IpcError = {
  code: 'glossary.queue_already_decided',
  message_key: 'err.glossary.queue_already_decided',
  params: {},
  retryable: false,
}

/**
 * Translation shown under the Context sentence of the current row. `chapter` is the Work's own
 * translation; `cached` came from the shared store; `ai` was produced by the click just made
 * and carries its usage. All three AI kinds are references only. `none` and `failed` offer
 * the button, the AI kinds offer `Dịch lại`; `not_configured` offers the way to Settings.
 */
export type ContextReference =
  | { kind: 'looking' }
  | { kind: 'chapter'; text: string }
  | { kind: 'none' }
  | { kind: 'failed'; error: IpcError | null }
  | { kind: 'running'; text: string }
  | { kind: 'ai'; text: string; model: string; usage: AiTranslateUsageWire | null }
  | { kind: 'cached'; text: string; model: string }
  | { kind: 'truncated'; text: string; model: string; usage: AiTranslateUsageWire | null }
  | { kind: 'store_unavailable' }
  | { kind: 'not_configured' }
  | { kind: 'busy' }
  | { kind: 'paused' }

/** Per candidate id, so a late result can only land on the row it was asked for. */
const references = ref<Partial<Record<number, ContextReference>>>({})
/** The run whose tokens and result may still land; `null` once aborted or finished. */
let activeRunId: number | null = null
let runningCandidateId: number | null = null
let runningTrigger: 'auto' | 'manual' | null = null
/** What the running row showed before `Dịch lại`, restored when that run is cancelled. */
let runningPrevious: ContextReference | undefined

export const QUICK_AUTO_WAIT_MS = 800
let autoTimer: ReturnType<typeof setTimeout> | null = null
const autoWaiting = ref(false)
const failedAutomaticRows = new Set<number>()

function clearAutoTimer(): void {
  if (autoTimer !== null) clearTimeout(autoTimer)
  autoTimer = null
  autoWaiting.value = false
}

function contextOf(row: GlossaryQueueRow | undefined): string | null {
  const context = row?.candidate.context_example
  return context === undefined || context === null || context === '' ? null : context
}

function referenceOf(id: number): ContextReference | undefined {
  return references.value[id]
}

function settled(): ContextReference {
  return runningPrevious ?? { kind: 'none' }
}

function abortContextReference(): void {
  if (runningCandidateId === null || activeRunId === null) return
  const id = runningCandidateId
  const runId = activeRunId
  references.value[id] = settled()
  endQuickRun(runId)
  runningCandidateId = null
  activeRunId = null
  runningTrigger = null
  runningPrevious = undefined
  void cancelContextReference(runId)
}

export const queueContextAutoWaiting = readonly(autoWaiting)
export const queueContextBusyElsewhere = quickRunBusyFor('glossary_queue')

export const queueContextReference = computed<ContextReference | null>(() => {
  const row = rows.value.at(cursor.value)
  return row === undefined ? null : (references.value[row.candidate.id] ?? null)
})

async function loadContextReference(): Promise<void> {
  const row = rows.value.at(cursor.value)
  const context = contextOf(row)
  if (!overlayOpen.value || row === undefined || row.outcome !== null || context === null) return
  const id = row.candidate.id
  if (references.value[id] !== undefined) return

  const mySequence = sequence
  const myPurge = quickPurgeCount.value
  const isStale = (): boolean => mySequence !== sequence || myPurge !== quickPurgeCount.value
  references.value[id] = { kind: 'looking' }
  const found = await lookupContextTranslation(context)
  if (isStale()) return
  if (found.value !== null) {
    references.value[id] = { kind: 'chapter', text: found.value }
    return
  }
  if (found.failed && found.error !== null) {
    failedAutomaticRows.add(id)
    references.value[id] = { kind: 'failed', error: found.error }
    return
  }
  const stored = await quickTranslationLookup(context)
  if (isStale()) return
  if (stored.error !== null) {
    failedAutomaticRows.add(id)
    references.value[id] = { kind: 'failed', error: stored.error }
  }
  else if (stored.value?.state === 'hit') {
    references.value[id] = { kind: 'cached', text: stored.value.text, model: stored.value.model }
  } else if (stored.value?.state === 'store_unavailable') references.value[id] = { kind: 'store_unavailable' }
  else references.value[id] = { kind: 'none' }
}

function scheduleAutomaticReference(): void {
  clearAutoTimer()
  const row = rows.value.at(cursor.value)
  if (!overlayOpen.value || row === undefined || row.outcome !== null || contextOf(row) === null ||
    !quickAiAutoEnabled.value || failedAutomaticRows.has(row.candidate.id) || activeRunId !== null) return
  const reference = references.value[row.candidate.id]
  if (reference?.kind !== 'none' && reference?.kind !== 'paused') return
  if (queueContextBusyElsewhere.value) return
  const activity = aiTranslateActivity.value
  if (activity === null || aiTranslateActivityError.value !== null) return
  if (activity.active_count > 0) {
    references.value[row.candidate.id] = { kind: 'paused' }
    return
  }
  references.value[row.candidate.id] = { kind: 'none' }
  const id = row.candidate.id
  const mySequence = sequence
  autoWaiting.value = true
  autoTimer = setTimeout(() => {
    autoTimer = null
    autoWaiting.value = false
    if (sequence !== mySequence || rows.value.at(cursor.value)?.candidate.id !== id) return
    void runContextReference(false, 'auto')
  }, QUICK_AUTO_WAIT_MS)
}

watch(
  [overlayOpen, () => rows.value.at(cursor.value)?.candidate.id, () => rows.value.at(cursor.value)?.outcome],
  () => {
    clearAutoTimer()
    abortContextReference()
    void loadContextReference().then(scheduleAutomaticReference)
  },
  { flush: 'sync' },
)

watch([quickAiAutoEnabled, quickAiConfigRevision], () => {
  clearAutoTimer()
  if (runningTrigger === 'auto') abortContextReference()
  const row = rows.value.at(cursor.value)
  if (row !== undefined && references.value[row.candidate.id]?.kind === 'paused') references.value[row.candidate.id] = { kind: 'none' }
  scheduleAutomaticReference()
}, { flush: 'sync' })

watch([() => aiTranslateActivity.value?.active_count, aiTranslateActivityError], scheduleAutomaticReference, { flush: 'sync' })

watch(quickPurgeCount, () => {
  clearAutoTimer()
  abortContextReference()
  for (const key of Object.keys(references.value)) {
    const id = Number(key)
    if (references.value[id]?.kind !== 'chapter') delete references.value[id]
  }
  void loadContextReference().then(scheduleAutomaticReference)
})

async function runContextReference(retranslate: boolean, trigger: 'auto' | 'manual' = 'manual'): Promise<void> {
  clearAutoTimer()
  const row = rows.value.at(cursor.value)
  const context = contextOf(row)
  if (row === undefined || row.outcome !== null || context === null) return
  const id = row.candidate.id
  if (trigger === 'auto' && (!quickAiAutoEnabled.value || failedAutomaticRows.has(id) ||
    aiTranslateActivity.value === null || aiTranslateActivityError.value !== null || aiTranslateActivity.value.active_count > 0)) return
  if (runningCandidateId !== null || queueContextBusyElsewhere.value) return
  const current = references.value[id]
  if (!overlayOpen.value || current === undefined) return
  const allowed = retranslate
    ? current.kind === 'cached' || current.kind === 'ai' || current.kind === 'truncated'
    : current.kind === 'none' || current.kind === 'failed' || current.kind === 'not_configured' || current.kind === 'busy' || current.kind === 'paused'
  if (!allowed) return

  const mine = beginQuickRun('glossary_queue')
  activeRunId = mine
  runningCandidateId = id
  runningTrigger = trigger
  runningPrevious = retranslate ? current : undefined
  references.value[id] = { kind: 'running', text: '' }

  const result = await translateContextReference(context, mine, retranslate, (token) => {
    if (activeRunId !== mine) return
    const entry = referenceOf(id)
    if (entry?.kind === 'running') references.value[id] = { kind: 'running', text: entry.text + token }
  }, trigger)
  if (activeRunId !== mine) return
  endQuickRun(mine)

  const entry = referenceOf(id)
  const text = entry?.kind === 'running' ? entry.text : ''
  const fallback = settled()
  runningCandidateId = null
  activeRunId = null
  runningTrigger = null
  runningPrevious = undefined
  const outcome = result.value
  if (result.error !== null) references.value[id] = { kind: 'failed', error: result.error }
  else if (outcome === null || outcome.state === 'cancelled') references.value[id] = fallback
  else if (outcome.state === 'auto_off') references.value[id] = { kind: 'none' }
  else if (outcome.state === 'paused') references.value[id] = { kind: 'paused' }
  else if (outcome.state === 'busy') references.value[id] = retranslate ? fallback : { kind: 'busy' }
  else if (outcome.state === 'not_configured') references.value[id] = { kind: 'not_configured' }
  else if (outcome.state === 'store_unavailable') references.value[id] = { kind: 'store_unavailable' }
  else if (outcome.state === 'cached') references.value[id] = { kind: 'cached', text: outcome.text, model: outcome.model }
  else if (text.trim() === '') references.value[id] = { kind: 'failed', error: UNKNOWN_IPC_ERROR }
  else if (outcome.maybe_truncated) {
    references.value[id] = { kind: 'truncated', text, model: outcome.model, usage: outcome.usage }
  } else references.value[id] = { kind: 'ai', text, model: outcome.model, usage: outcome.usage }
  const final = references.value[id]
  if (final.kind === 'failed' || final.kind === 'truncated') failedAutomaticRows.add(id)
  if (final.kind === 'paused') scheduleAutomaticReference()
}

/**
 * Translates the Context sentence of the current row once, on a click. Streams into the
 * row's own entry; a result that arrives after the row changed is dropped.
 */
export function translateGlossaryContextReference(): Promise<void> {
  return runContextReference(false)
}

/** Replaces the stored translation of the current row's Context sentence. */
export function retranslateGlossaryContextReference(): Promise<void> {
  return runContextReference(true)
}

export function cancelGlossaryContextReference(): void {
  clearAutoTimer()
  abortContextReference()
}

export const queueOverlayIsOpen: DeepReadonly<Ref<boolean>> = readonly(overlayOpen)
export const queueStatus: DeepReadonly<Ref<GlossaryQueueStatus>> = readonly(status)
export const queueLoadError: DeepReadonly<Ref<IpcError | null>> = readonly(loadError)
export const queueRows: DeepReadonly<Ref<readonly GlossaryQueueRow[]>> = readonly(rows)
export const queueCursor: DeepReadonly<Ref<number>> = readonly(cursor)
export const queueSaving: DeepReadonly<Ref<boolean>> = readonly(saving)
export const queueActionError: DeepReadonly<Ref<IpcError | null>> = readonly(actionError)
export const queueRescanning: DeepReadonly<Ref<boolean>> = readonly(rescanning)
const scanUnfinished = ref(false)

/** An import scan of this Work was cut short, so an empty list does not mean everything was reviewed. */
export const queueScanUnfinished: DeepReadonly<Ref<boolean>> = readonly(scanUnfinished)
export const queueRescanResult: DeepReadonly<Ref<GlossaryRescan | null>> = readonly(rescanResult)

/**
 * Hàng ĐANG CHỌN, hoặc `null` nếu con trỏ ngoài phạm vi (danh sách rỗng).
 *
 * 🔴 `.at(cursor.value)`, KHÔNG `[cursor.value]` — `noUncheckedIndexedAccess` KHÔNG bật
 * trong `tsconfig.json`, nên phép lập chỉ số trần kiểu `GlossaryQueueRow` (không
 * `| undefined`) dù chỉ số có thể NGOÀI mảng lúc chạy. `.at()` khai đúng `T | undefined`
 * bất kể cờ đó — cùng khuôn `editorPanelState.ts:1044,2151` ("sửa KIỂU cho nó nói thật").
 */
export const queueCurrentRow = computed<GlossaryQueueRow | null>(() => rows.value.at(cursor.value) ?? null)

/**
 * Số hàng CHƯA XỬ LÝ (`outcome === null`) — cụm D vá. Thước đo đúng cho "đã duyệt hết",
 * KHÁC `queueRows.length` (một hằng số trong một phiên mở, xem doc-comment
 * [`queueEmptyReasonFor`]).
 */
export const queueUnprocessedCount = computed<number>(() => rows.value.filter((r) => r.outcome === null).length)

export type GlossaryQueueSessionCounts = {
  total: number
  accepted: number
  rejected: number
  left: number
  remaining: number
}

/** Counts within this opening of the queue only (the rows loaded by `openGlossaryQueue`). */
export const queueSessionCounts = computed<GlossaryQueueSessionCounts>(() => {
  let accepted = 0
  let rejected = 0
  let left = 0
  let remaining = 0
  for (const row of rows.value) {
    if (row.outcome === 'accepted') accepted += 1
    else if (row.outcome === 'rejected') rejected += 1
    else if (row.left) left += 1
    else remaining += 1
  }
  return { total: rows.value.length, accepted, rejected, left, remaining }
})

/**
 * Mean seconds between the decisions of this session, or `null` until two exist: one decision
 * has no interval, and showing 0 would read as an instant pace.
 */
export const queuePaceSeconds = computed<number | null>(() => {
  const stamps = decisionStamps.value
  if (stamps.length < 2) return null
  const first = stamps[0]
  const last = stamps[stamps.length - 1]
  return (last - first) / 1000 / (stamps.length - 1)
})

/**
 * Đúng khuôn `quickAddLookupHasLoaded` — chỉ `'loaded'` cho phép khẳng định "bảng chờ sạch";
 * bốn trạng thái còn lại phải hiện câu giải thích RIÊNG của chúng, không im lặng.
 *
 * 🔴 **SỬA (cụm D vá, vòng rà Epic 3) — hai vá gộp:**
 * ① `'unknown'` nay có một ca **CÓ TÊN** (`'loading'`) thay vì rơi vào `return null` — bản
 *    trước để `GlossaryQueueOverlay.vue` tự canh `queueStatus === 'unknown'` bằng một `v-if`
 *    RIÊNG ở template, hai chỗ cùng canh một mệnh đề là hai nguồn sự thật (§Design Notes).
 * ② tham số đổi từ `rowCount` (`queueRows.length`, một HẰNG SỐ trong một phiên mở — `rows`
 *    chỉ bị GÁN LẠI ở `openGlossaryQueue`/`resetGlossaryQueue`, còn Nhận/Bỏ chỉ đổi
 *    `row.outcome`, KHÔNG BAO GIỜ co mảng) sang `unprocessedCount` (số hàng `outcome ===
 *    null`, đo bằng [`queueUnprocessedCount`] — một `computed` lọc TRỌN mảng, KHÔNG
 *    `firstPendingIndexFrom` bên dưới: hàm đó chỉ cần biết CÓ hàng chưa xử lý hay không, kể
 *    từ một điểm bắt đầu, để tiến con trỏ — nó dừng ở phần tử ĐẦU TIÊN khớp, không đếm hết).
 *    Bản trước `rowCount === 0` là mã CHẾT cho mục đích "đã duyệt hết": nó chỉ đúng khi bảng
 *    chờ RỖNG NGAY TỪ ĐẦU (đã đi qua nhánh `no_work`/danh sách rỗng ở `openGlossaryQueue` từ
 *    trước), không bao giờ đúng SAU KHI người dùng Nhận/Bỏ hết mọi hàng của một phiên có dữ liệu.
 */
export function queueEmptyReasonFor(
  s: GlossaryQueueStatus,
  unprocessedCount: number,
  scanUnfinished: boolean,
): 'loading' | 'no_work' | 'ipc_unavailable' | 'scan_unfinished' | 'all_reviewed' | null {
  if (s === 'unknown') return 'loading'
  if (s === 'no_work') return 'no_work'
  if (s === 'ipc_unavailable') return 'ipc_unavailable'
  if (s === 'loaded' && unprocessedCount === 0) return scanUnfinished ? 'scan_unfinished' : 'all_reviewed'
  return null
}

/**
 * Tìm chỉ số hàng CHƯA XỬ LÝ đầu tiên từ `from` (bao gồm), tiến VỀ SAU — không lùi, không
 * vòng. Dùng để con trỏ TỰ TIẾN sau một lượt Nhận/Bỏ thành công (§I/O Matrix).
 */
function firstPendingIndexFrom(from: number): number | null {
  for (let i = from; i < rows.value.length; i += 1) {
    if (rows.value.at(i)?.outcome === null) return i
  }
  return null
}

/**
 * Mở lớp phủ — điểm vào DUY NHẤT, gọi từ handler của lệnh `glossary.queue.open`.
 *
 * 🔴 CHỐT TÁI MỞ — cùng lý do `openGlossaryQuickAdd`: hợp âm mặc định có thể bắn lần hai
 * trong khi lớp phủ đã mở; mở lại là VÔ HẠI (bỏ qua), không một lượt tải thứ hai đè lên
 * lượt đang có trên màn hình.
 */
export async function openGlossaryQueue(): Promise<void> {
  if (overlayOpen.value) return

  sequence += 1
  const mySequence = sequence

  clearAutoTimer()
  abortContextReference()
  failedAutomaticRows.clear()
  references.value = {}
  overlayOpen.value = true
  status.value = 'unknown'
  loadError.value = null
  rows.value = []
  cursor.value = 0
  saving.value = false
  actionError.value = null
  decisionStamps.value = []

  rescanning.value = false
  rescanResult.value = null
  scanUnfinished.value = false

  void refreshQuickAiConfigReadiness()
  await loadPendingRows(mySequence)
}

async function loadPendingRows(mySequence: number): Promise<void> {
  // Asked before the list: a scan ending in between then reads as unfinished, never as "all reviewed".
  const scan = await glossaryImportScanUnfinished()
  const pending = await pendingGlossaryCandidates()
  if (mySequence !== sequence) return // bị một lượt mở SAU vượt mặt.
  scanUnfinished.value = scan.value === true

  if (pending.candidates === null) {
    status.value = pending.error === null ? 'ipc_unavailable' : 'error'
    loadError.value = pending.error
    return
  }

  if (pending.candidates.length > 0) {
    status.value = 'loaded'
    rows.value = pending.candidates.map((candidate) => ({
      candidate,
      category: 'other' as GlossaryCategory,
      outcome: null,
      left: false,
    }))
    const remembered = rows.value.findIndex((r) => r.candidate.id === rememberedCandidateId)
    cursor.value = remembered === -1 ? 0 : remembered
    return
  }

  // Rỗng — hỏi thêm MỘT lượt (adapter đã có sẵn từ Story 3.3) để phân biệt "chưa mở Tác
  // phẩm" với "đã mở, bảng chờ sạch". Xem doc-comment đầu tệp.
  const probe = await lookupGlossaryTerm('')
  if (mySequence !== sequence) return

  if (probe.found === 'unknown') {
    status.value = probe.error === null ? 'ipc_unavailable' : 'error'
    loadError.value = probe.error
    return
  }

  if (probe.workTierAvailable && scan.error !== null) {
    status.value = 'error'
    loadError.value = scan.error
    return
  }

  status.value = probe.workTierAvailable ? 'loaded' : 'no_work'
  rows.value = []
}

/**
 * Rescans the open Work, then reloads the list in place. A rescan that wrote nothing
 * (`dictionary_inconclusive`, `cancelled`) leaves the list as it was and says why.
 */
function queueBusy(): boolean {
  return rescanning.value || saving.value
}

export async function rescanGlossaryQueue(): Promise<void> {
  if (queueBusy()) return
  if (!overlayOpen.value) await openGlossaryQueue()
  if (!overlayOpen.value || queueBusy()) return

  const mySequence = sequence
  rescanning.value = true
  rescanResult.value = null
  actionError.value = null

  const result = await rescanGlossaryCandidates()
  if (mySequence !== sequence) return

  if (result.value === null) {
    actionError.value = result.error
    rescanning.value = false
    return
  }

  if (result.value.outcome === 'completed') {
    clearAutoTimer()
    abortContextReference()
    failedAutomaticRows.clear()
    references.value = {}
    await loadPendingRows(mySequence)
    if (mySequence !== sequence) return
  }
  rescanResult.value = result.value
  rescanning.value = false
}

/**
 * Đóng lớp phủ — `Esc` hoặc nút Đóng. **KHÔNG dọn state** (§Tasks của spec: "không reset
 * trong hàm đóng") — mở lại luôn tải lại từ đầu (`openGlossaryQueue`), nên giữ nguyên state
 * cũ trong lúc đóng không có hệ quả sai; dọn nó ở đây chỉ xoá mất cơ hội debug/đọc lại của
 * chính phiên vừa xong.
 *
 * 🔴 Chặn trong lúc một lượt Nhận/Bỏ đang bay — cùng khuôn `closeGlossarySettings`/
 * `closeGlossaryQuickAdd`: đóng giữa chừng làm người dùng mất bề mặt báo lỗi nếu lượt ghi
 * trượt.
 */
export function closeGlossaryQueue(): void {
  if (saving.value) return
  clearAutoTimer()
  failedAutomaticRows.clear()
  abortContextReference()
  const row = rows.value.at(cursor.value)
  rememberedCandidateId = row !== undefined && row.outcome === null ? row.candidate.id : null
  overlayOpen.value = false
}

/**
 * Marks the current row "leave for later" and moves to the next undecided row. Never writes:
 * the candidate stays pending in the store (AD-20).
 */
export function leaveGlossaryQueueCandidate(): void {
  if (saving.value) return
  const index = cursor.value
  const row = rows.value.at(index)
  if (row === undefined) return
  if (row.outcome === null) row.left = true
  const next = firstPendingIndexFrom(index + 1)
  if (next !== null) cursor.value = next
}

/** Bounds-checked to `[0, rows.length)`. The one shared setter both mouse (a row's hidden
 * radio) and keyboard navigation call — row selection is data (AD-34 §1). */
export function setGlossaryQueueCursor(index: number): void {
  if (rows.value.length === 0) return
  cursor.value = Math.min(Math.max(index, 0), rows.value.length - 1)
}

/** Chuyển con trỏ xuống hàng kế tiếp (mọi hàng, kể cả đã xử lý) — không vòng. */
export function nextGlossaryQueueCandidate(): void {
  setGlossaryQueueCursor(cursor.value + 1)
}

/** Chuyển con trỏ lên hàng trước (mọi hàng, kể cả đã xử lý) — không vòng. */
export function prevGlossaryQueueCandidate(): void {
  setGlossaryQueueCursor(cursor.value - 1)
}

/**
 * Đổi phân loại của hàng ĐANG CHỌN — phím `1`–`4`, xử lý CỤC BỘ trong `.vue`, KHÔNG qua
 * `CommandRegistry` (đúng tiền lệ `GlossaryQuickAdd.vue:55-60`, xem §Always của spec).
 * **0** lượt ghi — chỉ đổi state của phiên, dùng khi bấm Nhận.
 *
 * Không làm gì nếu hàng đã xử lý (phân loại của nó đã ghi hoặc không còn ý nghĩa).
 */
export function setGlossaryQueueCategory(category: GlossaryCategory): void {
  const row = rows.value.at(cursor.value) // 🔴 `.at()` — xem doc-comment `queueCurrentRow`.
  if (row === undefined || row.outcome !== null) return
  row.category = category
}

/**
 * Nhận ứng viên ĐANG CHỌN — lệnh `glossary.queue.accept`.
 *
 * `translation` truyền vào `approveGlossaryCandidate` theo ĐÚNG hai nhánh của §I/O Matrix:
 * `han_viet_status === 'ok'` ⇒ đề xuất Hán Việt; bốn nhánh còn lại ⇒ `null` (mục sinh ra ở
 * trạng thái chờ chốt, FR114).
 *
 * Thành công ⇒ hàng lùi màu + `✓`, con trỏ TỰ TIẾN tới hàng chưa xử lý kế tiếp -- CHỈ KHI
 * con trỏ vẫn đứng ở hàng vừa quyết lúc lượt ghi về (chưa bị `next`/`prev` dời đi trong lúc
 * `await`) -- xem chú thích tại chỗ.
 * Trượt ⇒ hàng KHÔNG đổi, con trỏ KHÔNG tiến, lỗi hiện qua [`queueActionError`].
 */
export async function acceptGlossaryQueueCandidate(): Promise<void> {
  if (saving.value) return
  const index = cursor.value
  const row = rows.value.at(index) // 🔴 `.at()` — xem doc-comment `queueCurrentRow`.
  if (row === undefined) return
  if (row.outcome !== null) {
    actionError.value = ALREADY_DECIDED_ERROR
    return
  }

  saving.value = true
  actionError.value = null
  const mySequence = sequence

  const translation =
    row.candidate.candidate_origin === 'review_harvest'
      ? row.candidate.proposed_translation
      : row.candidate.han_viet_status === 'ok'
        ? row.candidate.han_viet_suggestion
        : null
  const result = await approveGlossaryCandidate(row.candidate.id, translation, row.category)
  if (mySequence !== sequence) return // lớp phủ đã đóng rồi mở lại — bỏ, không ghi đè.

  saving.value = false
  if (result.error !== null) {
    actionError.value = result.error
    return
  }

  void refreshWorkspaceCounts()
  row.outcome = 'accepted'
  decisionStamps.value.push(Date.now())
  // 🔴 SỬA 2026-08-24 (vòng rà ba lớp) — chỉ TỰ TIẾN khi con trỏ VẪN đứng ở `index`. Trong
  // lúc `await` ở trên, người dùng có thể đã bấm Chuyển (`next`/`prev`) và dời con trỏ sang
  // một hàng KHÁC — `cursor.value = next` vô điều kiện ở đây sẽ ĐÈ MẤT lượt điều hướng đó
  // ngay khi lượt ghi (đang bay TỪ TRƯỚC lượt điều hướng) về tới. Đúng khuôn `sequence`:
  // không phải mọi cuộc đua đều là đua round-trip IPC, đây là đua giữa MỘT async write và
  // MỘT thao tác đồng bộ khác trên cùng ô nhớ.
  const next = firstPendingIndexFrom(index + 1)
  if (next !== null && cursor.value === index) cursor.value = next
}

/**
 * Bỏ ứng viên ĐANG CHỌN — lệnh `glossary.queue.reject`. Cùng khuôn
 * [`acceptGlossaryQueueCandidate`], không tham số `translation`/`category`.
 */
export async function rejectGlossaryQueueCandidate(): Promise<void> {
  if (saving.value) return
  const index = cursor.value
  const row = rows.value.at(index) // 🔴 `.at()` — xem doc-comment `queueCurrentRow`.
  if (row === undefined) return
  if (row.outcome !== null) {
    actionError.value = ALREADY_DECIDED_ERROR
    return
  }

  saving.value = true
  actionError.value = null
  const mySequence = sequence

  const result = await rejectGlossaryCandidate(row.candidate.id)
  if (mySequence !== sequence) return

  saving.value = false
  if (result.error !== null) {
    actionError.value = result.error
    return
  }

  row.outcome = 'rejected'
  decisionStamps.value.push(Date.now())
  // 🔴 Cùng vệ — xem chú thích ở `acceptGlossaryQueueCandidate`.
  const next = firstPendingIndexFrom(index + 1)
  if (next !== null && cursor.value === index) cursor.value = next
}

/**
 * Drops all overlay state, including the remembered cursor id (candidate ids are per Work
 * store). Called wherever the open Work changes: `modes/libraryImport.ts` and `modes/libraryChapters.ts`.
 */
export function resetGlossaryQueue(): void {
  clearAutoTimer()
  abortContextReference()
  failedAutomaticRows.clear()
  references.value = {}
  sequence += 1
  overlayOpen.value = false
  status.value = 'unknown'
  loadError.value = null
  rows.value = []
  cursor.value = 0
  saving.value = false
  actionError.value = null
  rescanning.value = false
  rescanResult.value = null
  scanUnfinished.value = false
  decisionStamps.value = []
  rememberedCandidateId = null
}

/** Reviewer changed this term in at most half of the places it occurs. */
export function isInconsistentHarvest(candidate: GlossaryCandidate): boolean {
  if (candidate.candidate_origin !== 'review_harvest') return false
  const { changed_count: changed, seen_count: seen } = candidate
  return changed !== null && seen !== null && seen > 0 && changed * 2 <= seen
}
