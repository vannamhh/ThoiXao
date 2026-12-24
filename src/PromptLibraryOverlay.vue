<script setup lang="ts">
// Lớp phủ **Thư viện prompt** — Story 4.4 (FR69), lớp phủ THỨ MƯỜI MỘT.
//
// ─────────────────────────────────────────────────────────────────────────────
// 🔴 MỘT LỚP PHỦ, KHÔNG MỘT CHẾ ĐỘ THỨ TƯ — khuôn `SettingsOverlay.vue`/`AttributionOverlay.vue`
// ─────────────────────────────────────────────────────────────────────────────
// §Never của spec 4.4: "Do not add a fourth mode. A big screen is the 11th overlay
// (`src/SettingsOverlay.vue:4-8`)." AD-24 khai BA chế độ ngang hàng; đây là một lớp phủ dựng
// ở `App.vue`, cùng tầng với mười lớp phủ đã có.
//
// ─────────────────────────────────────────────────────────────────────────────
// 🔴 MỖI THAO TÁC CÓ THAM SỐ ĐI QUA `<form>+submit`, KHÔNG `@click` TRẦN
// ─────────────────────────────────────────────────────────────────────────────
// `check:commands` Kiểm A đòi MỌI `@click` là ĐÚNG MỘT `dispatch('<id>')` — chọn một hàng,
// tạo/đổi tên/sửa/xoá một bộ đều cần THAM SỐ (hàng nào, tầng nào), nên mỗi thao tác đó là một
// `<form>` một nút `type="submit"` + `@submit.prevent`, khuôn NGUYÊN VĂN `SettingsOverlay.vue`
// (nav 11 mục) và `ImportPreviewOverlay.vue::onStartEditCleanupRule`.
//
// ─────────────────────────────────────────────────────────────────────────────
// 🔵 DỮ LIỆU SỐNG Ở `promptSetState.ts` (Phase 4a) — TỆP NÀY CHỈ TIÊU THỤ
// ─────────────────────────────────────────────────────────────────────────────
// Lựa chọn hàng đang xem/sửa, hai ô soạn (tên/thân), và trạng thái "đang tạo mới"/"chờ xác
// nhận xoá" là state CỤC BỘ của MÀN HÌNH — không sống trong `promptSetState.ts`, vì tệp đó là
// tầng dữ liệu hai tầng đã phân giải, không phải tầng UI của một màn soạn cụ thể (khác
// `aiConfigState.ts`, nơi có ĐÚNG NĂM trường cố định nên draft-theo-trường hợp lý ở tầng dữ
// liệu — ở đây tập bộ dài tuỳ ý, không có một tập khoá cố định).
//
// Không chuỗi tiếng Việt nào trong `.vue` (NFR16, AD-21) — mọi văn bản qua `t()`/`tError()`.
import { computed, nextTick, onMounted, onUnmounted, ref, useTemplateRef, watch } from 'vue'
import { t, tError } from './i18n'
import { dispatch } from './commands'
import { focusReturnTargetOnOpen } from './commands/focus'
import { useSelectionSurface } from './panels/selectionContract'
import { promptLibraryOverInspector, promptLibraryOverlayIsOpen, setPromptLibraryLeaveCheck } from './promptLibraryState'
import { splitPromptBody } from './promptMarkers'
import PromptTemplatePicker from './PromptTemplatePicker.vue'
import SelectMenu from './SelectMenu.vue'
import type { SelectOption } from './SelectMenu.vue'
// Story 4.5 review fix — kết quả lượt Nhập gần nhất (`prompt.import.confirm`) không được hiện
// ở đâu cả: lớp phủ Xem trước tự đóng ngay khi thành công, nên đây (màn Thư viện, vẫn mở bên
// dưới) là chỗ RẺ NHẤT để nói cho người dùng biết lượt nhập đã tạo/thay/không ghi gì.
import { promptImportConfirmedKind, promptImportConfirmedOutcome, promptImportOverlayIsOpen } from './promptSetImportState'
import {
  chooseProofreadGlobal,
  chooseProofreadWork,
  clearPromptSetActionFeedback,
  createPromptSet,
  deletePromptSet,
  duplicatePromptSetName,
  exportPromptSet,
  exportPromptSets,
  isPromptSetNameValid,
  loadProofreadInstructions,
  loadPromptSets,
  promptSetActionError,
  promptSetActionWarnings,
  promptSetBusy,
  promptSetChoiceError,
  promptSetExchangeBusy,
  promptSetExportError,
  promptSetExportManyError,
  promptSetExportFiles,
  promptSetLoadError,
  promptSetLoading,
  promptSets,
  promptSetVariables,
  promptSetWorkTierAvailable,
  proofreadChoiceReadFailure,
  proofreadChoiceWriteFailure,
  proofreadDeleteConsequence,
  proofreadInstructionChoice,
  proofreadInstructionSets,
  renamePromptSet,
  selectedPromptSetName,
  setSelectedPromptSetName,
  updatePromptSetBody,
} from './promptSetState'
import type { ProofreadDeleteConsequence, PromptSetKind, PromptSetTier } from './config/promptset'
import type { PromptBodySegment } from './promptMarkers'
import { trapTab } from './commands/focusTrap'

const panel = useTemplateRef<HTMLElement>('panel')
// Lớp phủ chứa chữ thật (tên bộ, thân prompt) nhưng không phải nguồn từ điển — vai `'display'`,
// cùng lý do `GlossaryManageOverlay.vue`/`SettingsOverlay.vue`.
useSelectionSurface(panel, 'display')

/** 🔴 UX-DR17 — trả tiêu điểm về chỗ cũ. Khuôn chép từ `SettingsOverlay.vue`. */
let returnFocusTo: HTMLElement | null = null

watch(promptLibraryOverlayIsOpen, (open) => {
  if (open) {
    returnFocusTo = focusReturnTargetOnOpen('[data-prompt-library-open]')
    void nextTick(() => panel.value?.focus())
    return
  }

  const back = returnFocusTo
  returnFocusTo = null

  if (back !== null && back.isConnected) {
    back.focus()
    return
  }

  const opener = document.querySelector<HTMLElement>('[data-prompt-library-open]')
  if (opener !== null) {
    opener.focus()
    return
  }
  console.warn('[prompt-library] focus-return target is gone; focus falls back to body.')
})

// ═══════════════════════════════════════════════════════════════════════════════
// 🔴 BA BIẾN SỐ RATIFY, ĐỌC TỪ MỘT NƠI DUY NHẤT PHÍA RUST — Quyết định #2 spec 4.4
// ═══════════════════════════════════════════════════════════════════════════════
//
// Phase 4c đóng khoảng hở Phase 4b để lại: `core::promptset::vars::PromptVariable::ALL`
// (`src-tauri/src/core/promptset/vars.rs`) giờ đi trên dây qua `PromptSetListWire::variables`
// (`commands/promptset.rs`, gói vào phong bì `prompt_set_list` ĐÃ CÓ — không một command thứ
// sáu, Phase 2 đã khoá đúng năm wire). `promptSetVariables` bên dưới là state đã nạp từ đó
// (`promptSetState.ts`) — KHÔNG một mảng gõ tay ở tệp này. Khoá i18n của mỗi mô tả suy ra
// theo QUY ƯỚC [`varDescKey`] (`prompt.library.var_<name>_desc`), không một bảng tra tên thứ
// hai keyed lại đúng ba chuỗi đó.
function varDescKey(name: string): string {
  return `prompt.library.var_${name}_desc`
}

function varNeedKey(name: string): string {
  return `prompt.library.var_${name}_need`
}

// ═══════════════════════════════════════════════════════════════════════════════
// Hàng đang xem/sửa — state CỤC BỘ (xem khối 🔵 đầu tệp)
// ═══════════════════════════════════════════════════════════════════════════════

type LibraryScope = 'global' | 'work' | 'both'
const scope = ref<LibraryScope>('both')
const SCOPE_OPTIONS: ReadonlyArray<{ value: LibraryScope; labelKey: string }> = [
  { value: 'global', labelKey: 'prompt.library.tier_global' },
  { value: 'work', labelKey: 'prompt.library.tier_work' },
  { value: 'both', labelKey: 'prompt.library.scope_both' },
]

const libraryKind = ref<PromptSetKind>('translate')
const isProofread = computed(() => libraryKind.value === 'proofread')
const activeSets = computed(() => (isProofread.value ? proofreadInstructionSets.value : promptSets.value))

const selectedTier = ref<PromptSetTier | null>(null)
const selectedId = ref<number | null>(null)
const nameDraft = ref('')
const bodyDraft = ref('')
const deletePending = ref(false)

const createOpen = ref(false)
const templateOpen = ref(false)
const createTier = ref<PromptSetTier>('global')
const createNameDraft = ref('')
const createBodyDraft = ref('')
/** `true` khi lượt Tạo GẦN NHẤT thành công nhưng bộ vừa tạo là một bộ Global cùng tên với một
 * bộ Work đang mở — `resolve_two_tiers` gộp cặp đó thành MỘT hàng mang `tier: 'work'` (Quyết
 * định #1), nên `(tier, name)` không còn khớp hàng nào để mà chọn. Không suy `id` của hàng
 * Global vừa tạo (nợ có chủ của Story 4.5) — chỉ báo cho người dùng biết lượt ghi đã thành
 * công nhưng chưa hiện hiệu lực, thay vì đóng form vào một màn hình không đổi gì mà không giải
 * thích. */
const createShadowedNote = ref(false)

// `workRows`/`globalRows` khai NGAY DƯỚI ĐÂY — dùng `computed` lồng (Vue cho phép đọc một
// computed trong một computed khác định nghĩa sau, vì cả hai chỉ THẬT SỰ tính khi được đọc).

/** Hàng đang chọn, đọc từ chính hai danh sách HIỂN THỊ (`workRows`/`globalRows`) — KHÔNG
 * trực tiếp từ `promptSets` như trước Story 4.5.
 *
 * 🔵 **SỬA Story 4.5, Quyết định #3.** `promptSets` (danh sách ĐÃ PHÂN GIẢI) mang ĐÚNG MỘT
 * hàng cho mỗi TÊN — hàng ĐANG THẮNG. Một bộ Global đang bị che không có mặt ở đó dưới hình
 * dạng của CHÍNH NÓ (`tier: 'global'`, `id` riêng) — nó chỉ lộ ra qua trường `shadowed_body`/
 * `shadowed_id` của hàng Work đang thắng. Tra thẳng `promptSets` theo `(selectedTier,
 * selectedId)` vì thế luôn trả `null` cho hàng bị che vừa chọn, dù `shadowed_id` giờ đã cho
 * nó chọn được — khoá cả màn soạn ngay sau lượt chọn. `workRows`/`globalRows` đã tự tách hai
 * hình dạng đó ra thành các `DisplayRow` riêng biệt (đúng việc UI cần); tra ở ĐÓ khớp đúng
 * điều `selectRow` vừa ghi vào `(selectedTier, selectedId)`, cho CẢ hàng thường lẫn hàng bị
 * che. Tự cập nhật sau mỗi lượt nạp lại (đổi tên/sửa thân không đổi `id`), và tự về `null`
 * nếu hàng vừa bị xoá ở nơi khác — cùng tính chất bản cũ giữ được. */
const selectedRow = computed<DisplayRow | null>(() => {
  if (selectedTier.value === null || selectedId.value === null) return null
  const all: DisplayRow[] = [...workRows.value, ...globalRows.value]
  return all.find((r) => r.tier === selectedTier.value && r.id === selectedId.value) ?? null
})

function isCurrent(row: { tier: PromptSetTier; id: number }): boolean {
  return selectedTier.value === row.tier && selectedId.value === row.id
}

/** Một hàng hiển thị — Quyết định #1: "the shadowed global stays visible in the list".
 *
 * 🔵 **SỬA Story 4.5, Quyết định #3.** Trước story này, hàng Global bị che mang `id: null`
 * (không chọn/sửa/xoá/xuất được — `deferred-work.md §*Deferred from: 4-2-cau-hinh-nha-cung-cap-ai (2026-09-16)*`). `PromptSetWire.shadowed_id`
 * nay mang `id` THẬT của hàng đó, nên `id` ở đây LUÔN là một số — `isShadowedDisplay` vẫn
 * còn (để đổi kiểu hiển thị: hàng bị che vẫn vẽ mờ đi và mang huy hiệu riêng), nhưng nó không
 * còn đồng nghĩa với "không chọn được" nữa. */
type DisplayRow = {
  key: string
  tier: PromptSetTier
  id: number
  name: string
  body: string
  shadowsGlobal: boolean
  isShadowedDisplay: boolean
}

const workRows = computed<DisplayRow[]>(() =>
  activeSets.value
    .filter((s) => s.tier === 'work')
    .map((s) => ({
      key: `work-${s.id}`,
      tier: 'work' as const,
      id: s.id,
      name: s.name,
      body: s.body,
      shadowsGlobal: s.shadowed_body !== null,
      isShadowedDisplay: false,
    })),
)

const globalRows = computed<DisplayRow[]>(() => {
  const rows: DisplayRow[] = []
  for (const s of activeSets.value) {
    if (s.tier === 'global') {
      rows.push({
        key: `global-${s.id}`,
        tier: 'global',
        id: s.id,
        name: s.name,
        body: s.body,
        shadowsGlobal: false,
        isShadowedDisplay: false,
      })
      continue
    }
    if (s.shadowed_body !== null && s.shadowed_id !== null) {
      rows.push({
        key: `shadow-${s.shadowed_id}`,
        tier: 'global',
        id: s.shadowed_id,
        name: s.name,
        body: s.shadowed_body,
        shadowsGlobal: false,
        isShadowedDisplay: true,
      })
    }
  }
  return rows
})

function scopeLabel(opt: { value: LibraryScope; labelKey: string }): string {
  if (opt.value === 'both') return t(opt.labelKey)
  const count = opt.value === 'work' ? workRows.value.length : globalRows.value.length
  return t('prompt.library.count_label', { label: t(opt.labelKey), count: String(count) })
}

function onScopeChange(value: LibraryScope, event: Event): void {
  const target = event.target
  if (target instanceof HTMLInputElement && target.checked) scope.value = value
}

/** Name of the instruction the next scan resolves to, from Rust's two choices; `null` for none or off. */
const proofreadEffectiveName = computed<string | null>(() => {
  const choice = proofreadInstructionChoice.value
  if (choice === null) return null
  if (choice.work !== null) {
    if (choice.work.mode === 'off') return null
    if (choice.work.mode === 'named') return choice.work.name
  }
  return choice.global?.name ?? null
})

const inUseName = computed(() => (isProofread.value ? proofreadEffectiveName.value : selectedPromptSetName.value))

function isInUse(row: { name: string }): boolean {
  return row.name === inUseName.value
}

const inUseLine = computed(() =>
  inUseName.value === null
    ? t('prompt.library.in_use_none')
    : t('prompt.library.in_use_line', { name: inUseName.value }),
)

const bodySegments = computed<PromptBodySegment[]>(() =>
  isProofread.value ? [{ text: bodyDraft.value, kind: 'plain' }] : splitPromptBody(bodyDraft.value, promptSetVariables.value),
)

const KIND_OPTIONS: ReadonlyArray<{ value: PromptSetKind; labelKey: string }> = [
  { value: 'translate', labelKey: 'prompt.library.kind_translate' },
  { value: 'proofread', labelKey: 'prompt.library.kind_proofread' },
]

const NAMED_PREFIX = 'named:'

const globalChoiceValue = computed(() => proofreadInstructionChoice.value?.global?.name ?? '')
const workChoiceValue = computed(() => {
  const work = proofreadInstructionChoice.value?.work
  if (work === null || work === undefined) return 'follow'
  if (work.mode === 'named') return `${NAMED_PREFIX}${work.name ?? ''}`
  return work.mode === 'off' ? 'off' : 'follow'
})
const globalChoiceNames = computed(() => globalRows.value.map((r) => r.name))
const workChoiceNames = computed(() => activeSets.value.map((s) => s.name))
const missingGlobalName = computed(() => {
  const g = proofreadInstructionChoice.value?.global
  return g?.missing === true ? g.name : null
})
const unlistedGlobalName = computed(() => {
  const g = proofreadInstructionChoice.value?.global
  return g !== null && g !== undefined && !g.missing && !globalChoiceNames.value.includes(g.name) ? g.name : null
})
const missingWorkName = computed(() => {
  const w = proofreadInstructionChoice.value?.work
  return w?.missing === true ? w.name : null
})
const workChoiceOpen = computed(() => proofreadInstructionChoice.value?.work != null)

const globalChoiceOptions = computed<SelectOption[]>(() => [
  { value: '', label: t('prompt.library.choice_global_none') },
  ...(missingGlobalName.value === null
    ? []
    : [{ value: missingGlobalName.value, label: t('prompt.library.choice_missing_option', { name: missingGlobalName.value }) }]),
  ...(unlistedGlobalName.value === null ? [] : [{ value: unlistedGlobalName.value, label: unlistedGlobalName.value }]),
  ...globalChoiceNames.value.map((name) => ({ value: name, label: name })),
])

const workChoiceOptions = computed<SelectOption[]>(() => [
  { value: 'follow', label: t('prompt.library.choice_work_follow') },
  { value: 'off', label: t('prompt.library.choice_work_off') },
  ...(missingWorkName.value === null
    ? []
    : [{ value: NAMED_PREFIX + missingWorkName.value, label: t('prompt.library.choice_missing_option', { name: missingWorkName.value }) }]),
  ...workChoiceNames.value.map((name) => ({ value: NAMED_PREFIX + name, label: name })),
])

function onGlobalChoiceChange(value: string): void {
  void chooseProofreadGlobal(value === '' ? null : value)
}

function onWorkChoiceChange(value: string): void {
  if (value === 'off') void chooseProofreadWork('off', null)
  else if (value.startsWith(NAMED_PREFIX)) void chooseProofreadWork('named', value.slice(NAMED_PREFIX.length))
  else void chooseProofreadWork('follow_global', null)
}

const deleteConsequence = ref<ProofreadDeleteConsequence>('none')
const deleteHintKey = computed(() => {
  if (deleteConsequence.value === 'global_takes_over') return 'prompt.library.delete_consequence_global_takes_over'
  if (deleteConsequence.value === 'set_missing') return 'prompt.library.delete_consequence_set_missing'
  return 'prompt.library.delete_confirm_hint'
})

function whenIdle(): Promise<void> {
  if (!promptSetBusy.value) return Promise.resolve()
  return new Promise((resolve) => {
    const stop = watch(promptSetBusy, (busy) => {
      if (busy) return
      stop()
      resolve()
    })
  })
}

let flushChain: Promise<boolean> = Promise.resolve(true)

function bodyIsDirty(): boolean {
  const row = selectedRow.value
  return row !== null && !createOpen.value && bodyDraft.value !== row.body
}

async function saveBodyIfChanged(): Promise<boolean> {
  await whenIdle()
  const row = selectedRow.value
  if (row === null || createOpen.value || bodyDraft.value === row.body) return true
  deletePending.value = false
  await updatePromptSetBody(row.tier, row.id, bodyDraft.value, libraryKind.value)
  return promptSetActionError.value === null
}

/** Saves a changed body and answers whether it is safe to leave it; a failed save keeps the draft in the box. */
function flushBody(): Promise<boolean> {
  flushChain = flushChain.then(saveBodyIfChanged)
  return flushChain
}

watch(promptLibraryOverlayIsOpen, (open) => {
  if (open) {
    scope.value = 'both'
    libraryKind.value = 'translate'
    return
  }
  void flushBody()
})

async function selectRow(row: DisplayRow): Promise<void> {
  if (!isCurrent(row) && bodyIsDirty() && !(await flushBody())) return
  selectedTier.value = row.tier
  selectedId.value = row.id
  nameDraft.value = row.name
  bodyDraft.value = row.body
  deletePending.value = false
  createOpen.value = false
  templateOpen.value = false
  clearPromptSetActionFeedback() // banner lỗi/cảnh báo của bộ TRƯỚC không được sống sót sang bộ này
}

function clearSelection(): void {
  selectedTier.value = null
  selectedId.value = null
  deletePending.value = false
}

async function switchKind(kind: PromptSetKind): Promise<void> {
  if (kind === libraryKind.value) return
  if (bodyIsDirty() && !(await flushBody())) return
  libraryKind.value = kind
  clearSelection()
  createOpen.value = false
  templateOpen.value = false
  clearPromptSetActionFeedback()
  await (kind === 'proofread' ? loadProofreadInstructions() : loadPromptSets())
}

watch(promptImportOverlayIsOpen, (open) => {
  if (open || !promptLibraryOverlayIsOpen.value) return
  const kind = promptImportConfirmedKind.value
  if (promptImportConfirmedOutcome.value === null || kind === null) return
  clearSelection()
  createOpen.value = false
  templateOpen.value = false
  libraryKind.value = kind
  void (kind === 'proofread' ? loadProofreadInstructions() : loadPromptSets())
})

function onNameInput(event: Event): void {
  const target = event.target
  if (target instanceof HTMLInputElement) nameDraft.value = target.value
}

function onBodyInput(event: Event): void {
  const target = event.target
  if (target instanceof HTMLTextAreaElement) bodyDraft.value = target.value
}

async function onOpenCreate(): Promise<void> {
  if (bodyIsDirty() && !(await flushBody())) return
  createOpen.value = true
  templateOpen.value = false
  createTier.value = promptSetWorkTierAvailable.value ? 'work' : 'global'
  createNameDraft.value = ''
  createBodyDraft.value = ''
  createShadowedNote.value = false
  clearSelection()
  clearPromptSetActionFeedback() // banner lỗi/cảnh báo của bộ ĐANG chọn không được sống sót sang form Tạo
}

async function onOpenTemplates(): Promise<void> {
  if (bodyIsDirty() && !(await flushBody())) return
  createOpen.value = false
  templateOpen.value = true
  clearSelection()
  clearPromptSetActionFeedback()
}

function onCancelCreate(): void {
  createOpen.value = false
}

/** Khoá `vi.json` cho kết quả lượt Nhập GẦN NHẤT — `null` khi chưa nhập lần nào trong phiên
 * này, hoặc lượt gần nhất bị huỷ (Story 4.5 review fix: trước bản vá này ba khoá
 * `prompt.import.outcome_*` tồn tại trong `vi.json` nhưng không nơi nào đọc chúng). */
const importOutcomeKey = computed<string | null>(() => {
  switch (promptImportConfirmedOutcome.value) {
    case 'inserted':
      return 'prompt.import.outcome_inserted'
    case 'updated':
      return 'prompt.import.outcome_updated'
    case 'skipped':
      return 'prompt.import.outcome_skipped'
    case null:
      return null
  }
})

function onCreateNameInput(event: Event): void {
  const target = event.target
  if (target instanceof HTMLInputElement) createNameDraft.value = target.value
}

function onCreateBodyInput(event: Event): void {
  const target = event.target
  if (target instanceof HTMLTextAreaElement) createBodyDraft.value = target.value
}

function onCreateTierChange(tier: PromptSetTier, event: Event): void {
  const target = event.target
  if (!(target instanceof HTMLInputElement) || !target.checked) return
  createTier.value = tier
}

/** Tạo xong ⇒ CHỌN NGAY bộ vừa tạo (tìm lại theo `(tier, name)` sau khi danh sách nạp lại —
 * `createPromptSet` không trả `id`, chỉ trả `Promise<void>`, cùng khuôn `promptSetState.ts`).
 *
 * ⚠️ Một bộ Global vừa tạo có thể KHÔNG khớp `(tier, name)` nào trong `promptSets` — khi một bộ
 * Work cùng tên đang mở che nó, `resolve_two_tiers` gộp cặp đó thành MỘT hàng mang
 * `tier: 'work'` (Quyết định #1). Lượt ghi đã thành công (không một `IpcError` nào).
 *
 * 🔵 **SỬA Story 4.5, Quyết định #3.** Trước story này, hàng Work đang thắng không mang `id`
 * của hàng Global vừa che nó — không có gì để chọn, nên bản trước chỉ báo `createShadowedNote`
 * và để form MỞ. `shadowed_id` nay có mặt: khi bộ vừa tạo là Global và trùng tên, tra ĐÚNG
 * hàng Work đang thắng cùng tên, đọc `shadowed_id` của nó, và CHỌN THẲNG hàng Global vừa tạo
 * qua `(tier: 'global', id: shadowed_id)` — đúng hàng `globalRows` sẽ vẽ ở nhánh bị che. Chỉ
 * còn rơi về `createShadowedNote` khi vì lý do nào đó `shadowed_id` vẫn vắng (không nên xảy ra
 * trên đường gọi đúng — một lời khai phòng thủ, không phải nhánh bình thường). */
async function onSubmitCreate(): Promise<void> {
  const tier = createTier.value
  const name = createNameDraft.value.trim()
  const body = createBodyDraft.value
  await createPromptSet(tier, createNameDraft.value, body, libraryKind.value)
  if (promptSetActionError.value !== null) return // ở lại form Tạo để hiện lỗi

  const created = activeSets.value.find((s) => s.tier === tier && s.name === name)
  if (created !== undefined) {
    createOpen.value = false
    createShadowedNote.value = false
    selectedTier.value = tier
    selectedId.value = created.id
    nameDraft.value = created.name
    bodyDraft.value = created.body
    return
  }

  if (tier === 'global') {
    const winning = activeSets.value.find((s) => s.name === name && s.shadowed_id !== null)
    if (winning?.shadowed_id != null) {
      createOpen.value = false
      createShadowedNote.value = false
      selectedTier.value = 'global'
      selectedId.value = winning.shadowed_id
      nameDraft.value = name
      bodyDraft.value = body
      return
    }
  }

  createShadowedNote.value = true
}

async function onSubmitRename(): Promise<void> {
  if (selectedTier.value === null || selectedId.value === null) return
  deletePending.value = false // đổi tên là một Ý ĐỊNH KHÁC xoá — nhịp chờ xoá không được sống sót qua nó
  await renamePromptSet(selectedTier.value, selectedId.value, nameDraft.value, libraryKind.value)
}

function onBodyBlur(): void {
  void flushBody()
}

onMounted(() => setPromptLibraryLeaveCheck(flushBody))
onUnmounted(() => setPromptLibraryLeaveCheck(null))

const inspectorButton = useTemplateRef<HTMLButtonElement>('inspectorButton')

async function onOpenInspector(): Promise<void> {
  if (!(await flushBody())) return
  inspectorButton.value?.focus()
  dispatch('ai.prompt_inspector.open')
}

async function onDuplicate(): Promise<void> {
  const source = selectedRow.value
  if (source === null) return
  if (!(await flushBody())) return
  await whenIdle()
  const body = bodyDraft.value
  const taken = new Set(
    [...workRows.value, ...globalRows.value].filter((r) => r.tier === source.tier).map((r) => r.name),
  )
  const suffix = t('prompt.library.copy_suffix')
  for (let retry = 0; retry < DUPLICATE_ATTEMPTS; retry += 1) {
    const name = duplicatePromptSetName(source.name, suffix, taken, retry)
    await createPromptSet(source.tier, name, body, libraryKind.value)
    const error = promptSetActionError.value
    if (error === null) {
      const created = activeSets.value.find((s) => s.tier === source.tier && s.name === name)
      if (created !== undefined) {
        selectedTier.value = created.tier
        selectedId.value = created.id
        nameDraft.value = created.name
        bodyDraft.value = created.body
      }
      return
    }
    if (error.code !== 'prompt_set.name_taken') return
  }
}

/** Xoá hai nhịp — khuôn Cụm D `GlossaryManageOverlay.vue`: nhịp MỘT chỉ đặt cờ chờ, nhịp HAI
 * (cùng nút, đã đổi chữ) mới gọi IPC thật. */
async function onDeleteSubmit(): Promise<void> {
  await whenIdle()
  if (selectedTier.value === null || selectedId.value === null) return
  if (!deletePending.value) {
    if (isProofread.value) {
      const consequence = await proofreadDeleteConsequence(selectedTier.value, selectedId.value)
      if (consequence === null) return
      deleteConsequence.value = consequence
    } else {
      deleteConsequence.value = 'none'
    }
    deletePending.value = true
    return
  }
  deletePending.value = false
  const tier = selectedTier.value
  const id = selectedId.value
  await deletePromptSet(tier, id, libraryKind.value)
  if (promptSetActionError.value === null) clearSelection()
}

/** Xuất bộ ĐANG CHỌN ra file — Story 4.5, Quyết định #2 (một bộ mỗi lượt). Tham số (`tier`,
 * `id`) đến từ `selectedRow`, nên đây là một `<form>+submit` gọi hàm cục bộ, không `dispatch`
 * (khuôn Rename/Delete/Save body cùng màn hình). */
async function onExportSelected(): Promise<void> {
  if (selectedRow.value === null) return
  if (!(await flushBody())) return
  await exportPromptSet(selectedRow.value.tier, selectedRow.value.id, libraryKind.value)
}

const DUPLICATE_ATTEMPTS = 20

const exportPicked = ref<string[]>([])
const exportManyOpen = ref(false)

function onOpenExportMany(): void {
  exportManyOpen.value = true
}

function onCloseExportMany(): void {
  exportManyOpen.value = false
  exportPicked.value = []
  clearPromptSetActionFeedback()
}

function exportKey(row: { tier: PromptSetTier; id: number }): string {
  return `${row.tier}:${row.id}`
}

function onTogglePickedForExport(row: DisplayRow, event: Event): void {
  const target = event.target
  if (!(target instanceof HTMLInputElement)) return
  const key = exportKey(row)
  exportPicked.value = target.checked
    ? [...exportPicked.value.filter((k) => k !== key), key]
    : exportPicked.value.filter((k) => k !== key)
}

const pickedRows = computed(() =>
  [...workRows.value, ...globalRows.value].filter((r) => exportPicked.value.includes(exportKey(r))),
)

async function onExportPicked(): Promise<void> {
  await exportPromptSets(
    pickedRows.value.map((r) => ({ tier: r.tier, id: r.id })),
    libraryKind.value,
  )
}

function exportFileLabel(file: { tier: PromptSetTier; id: number }): string {
  const row = [...workRows.value, ...globalRows.value].find((r) => r.tier === file.tier && r.id === file.id)
  return row?.name ?? ''
}

/** "Dùng bộ này" — Quyết định 🔵 đầu `promptSetState.ts`: 0 lượt `invoke`, chỉ đổi lựa chọn
 * HIỂN THỊ cục bộ. Đây là nửa "từ màn Thư viện prompt" của I/O Matrix "Switch effective set" —
 * nửa "từ AI panel, không cần mở Cài đặt" đóng ở `AiTranslationPanel.vue`. */
/**
 * Toàn văn dấu ngoặc của một biến (`"{{glossary_terms}}"`) — hàm RIÊNG, không một template
 * literal viết thẳng trong `<template>`: `{{ \`{{${x}}}\` }}` làm tokenizer của Vue đọc cặp
 * `}}` ĐẦU TIÊN bên trong chuỗi thành dấu ĐÓNG của chính mustache đang mở, vỡ cú pháp SFC
 * (đo được: `vue-tsc`/`vite build` từ chối biên dịch tệp, không phải một lỗi runtime).
 */
function marker(name: string): string {
  return `{{${name}}}`
}

function onUseSelected(): void {
  if (selectedRow.value === null) return
  setSelectedPromptSetName(selectedRow.value.name)
}

/**
 * `Escape` khi đang chờ xác nhận xoá HUỶ nhịp đó; khi form Tạo đang mở thì đóng form đó;
 * ngoài hai ca đó mới đóng cả lớp phủ — cùng luật "Escape huỷ nhịp một trước" của
 * `GlossaryManageOverlay.vue::onEscape`.
 */
function onEscape(): void {
  if (deletePending.value) {
    deletePending.value = false
    return
  }
  if (createOpen.value || templateOpen.value) {
    createOpen.value = false
    templateOpen.value = false
    return
  }
  dispatch('prompt.library.close')
}
</script>

<template>
  <div
    v-if="promptLibraryOverlayIsOpen"
    class="pl-scrim ui-overlay-scrim"
    :class="{ 'pl-scrim-above': promptLibraryOverInspector }"
    @mousedown.self.prevent
    @keydown.esc="onEscape"
    @keydown.tab="trapTab($event, panel)"
  >
    <section
      ref="panel"
      class="pl-panel ui-overlay"
      tabindex="-1"
      role="dialog"
      aria-modal="true"
      aria-labelledby="pl-title"
    >
      <div class="pl-top ui-overlay__head">
      <header class="pl-head">
        <h2 id="pl-title" class="pl-title">{{ t('prompt.library.title') }}</h2>
        <form @submit.prevent="dispatch('prompt.library.close')">
          <button type="submit" class="pl-close ui-btn ui-btn--quiet">
            {{ t('command.prompt.library.close') }}
          </button>
        </form>
      </header>
      </div>

      <div class="pl-kind" role="tablist" :aria-label="t('prompt.library.kind_label')" data-prompt-kind>
        <form v-for="opt in KIND_OPTIONS" :key="opt.value" class="pl-tab-form" @submit.prevent="switchKind(opt.value)">
          <button
            type="submit"
            role="tab"
            class="ui-tab"
            :aria-selected="libraryKind === opt.value"
            :data-prompt-kind-option="opt.value"
          >
            {{ t(opt.labelKey) }}
          </button>
        </form>
      </div>

      <div v-if="promptSetLoadError === null && !promptSetLoading" class="pl-bar">
        <fieldset class="pl-seg" role="radiogroup" :aria-label="t('prompt.library.scope_label')">
          <legend class="pl-seg-legend">{{ t('prompt.library.scope_label') }}</legend>
          <div class="ui-seg">
            <label v-for="opt in SCOPE_OPTIONS" :key="opt.value" class="pl-pill ui-seg__item">
              <input
                type="radio"
                class="pl-sr-only"
                name="pl-scope"
                :value="opt.value"
                :checked="scope === opt.value"
                @change="onScopeChange(opt.value, $event)"
              />
              <!-- aura-allow-text: result of t() computed in the script. -->
              {{ scopeLabel(opt) }}
            </label>
          </div>
        </fieldset>
        <span class="pl-bar-msg">{{ t('prompt.library.scope_msg') }}</span>
        <!-- aura-allow-text: result of t() computed in the script. -->
        <span class="pl-bar-use" data-prompt-in-use>{{ inUseLine }}</span>
      </div>

      <p v-if="promptSetChoiceError !== null" class="pl-alert" role="alert" data-prompt-choice-error>
        <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
        {{ tError(promptSetChoiceError) }}
      </p>

      <p v-if="!promptSetWorkTierAvailable" class="pl-note">
        {{ t('prompt.library.work_tier_unavailable_note') }}
      </p>

      <p v-if="promptSetLoadError !== null" class="pl-empty" role="alert">
        <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
        {{ tError(promptSetLoadError) }}
      </p>
      <p v-else-if="promptSetLoading" class="pl-empty" role="status">{{ t('prompt.library.loading') }}</p>

      <!--
        🔴 KHÔNG chặn cột "Bộ mới" khi `promptSets.length === 0` — I/O Matrix "List with zero
        sets anywhere ... Empty state saying nothing is configured" nói RỖNG phải NÓI RÕ vì
        sao rỗng, không nói nó phải CẤM tạo bộ đầu tiên. Câu rỗng đứng NGAY TRONG `.pl-list`,
        cột soạn vẫn còn nút "Bộ mới" — nếu không, một kho chưa ai tạo gì thì không có đường
        nào tạo được bộ ĐẦU TIÊN từ chính màn hình này.
      -->
      <template v-else>
      <section v-if="isProofread" class="pl-choice" data-proofread-choice>
        <h3 class="pl-sh">{{ t('prompt.library.choice_heading') }}</h3>
        <div class="pl-field">
          <span class="pl-field-label">{{ t('prompt.library.choice_global_label') }}</span>
          <SelectMenu
            variant="field"
            class="ui-field--medium"
            data-proofread-choice-global
            option-attr="data-proofread-choice-option"
            :model-value="globalChoiceValue"
            :options="globalChoiceOptions"
            :label="t('prompt.library.choice_global_label')"
            @change="onGlobalChoiceChange"
          />
        </div>
        <p v-if="missingGlobalName !== null" class="pl-alert" role="status" data-proofread-choice-missing="global">
          {{ t('prompt.library.choice_missing_note', { name: missingGlobalName }) }}
        </p>
        <div class="pl-field">
          <span class="pl-field-label">{{ t('prompt.library.choice_work_label') }}</span>
          <SelectMenu
            variant="field"
            class="ui-field--medium"
            data-proofread-choice-work
            option-attr="data-proofread-choice-option"
            :model-value="workChoiceValue"
            :options="workChoiceOptions"
            :label="t('prompt.library.choice_work_label')"
            :disabled="!workChoiceOpen"
            @change="onWorkChoiceChange"
          />
        </div>
        <p v-if="!workChoiceOpen" class="pl-note">{{ t('prompt.library.choice_no_work') }}</p>
        <p v-if="missingWorkName !== null" class="pl-alert" role="status" data-proofread-choice-missing="work">
          {{ t('prompt.library.choice_missing_note', { name: missingWorkName }) }}
        </p>
        <p v-if="proofreadChoiceWriteFailure !== null" class="pl-alert" role="alert" data-proofread-choice-error>
          <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
          {{ tError(proofreadChoiceWriteFailure) }}
        </p>
        <p v-if="proofreadChoiceReadFailure !== null" class="pl-alert" role="alert">
          <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
          {{ tError(proofreadChoiceReadFailure) }}
        </p>
      </section>
      <div class="pl-cols">
        <nav class="pl-list" aria-label="prompt-library-list">
          <div class="pl-tools">
            <form class="pl-tool-form" @submit.prevent="dispatch('prompt.import.open')">
              <button type="submit" class="pl-row-import ui-btn ui-btn--quiet" data-prompt-import-open>
                {{ t('prompt.library.import_button') }}
              </button>
            </form>
            <form v-if="!isProofread" class="pl-tool-form" @submit.prevent="onOpenTemplates">
              <button type="submit" class="pl-row-import ui-btn ui-btn--quiet" data-prompt-template-open>
                {{ t('prompt.library.template_open') }}
              </button>
            </form>
            <form class="pl-tool-form" @submit.prevent="onOpenCreate">
              <button type="submit" class="pl-row-new ui-btn ui-btn--quiet">{{ t('prompt.library.new_set') }}</button>
            </form>
            <form v-if="activeSets.length > 0 && !exportManyOpen" class="pl-tool-form" @submit.prevent="onOpenExportMany">
              <button type="submit" class="pl-row-import ui-btn ui-btn--quiet" data-prompt-export-many-open>
                {{ t('prompt.library.export_many_open') }}
              </button>
            </form>
          </div>
          <p v-if="importOutcomeKey !== null" class="pl-status" role="status">{{ t(importOutcomeKey) }}</p>

          <div class="pl-list-body">
          <p v-if="activeSets.length === 0" class="pl-group-empty">{{ t('prompt.library.empty') }}</p>

          <template v-if="exportManyOpen && activeSets.length > 0">
          <form
            class="pl-export-many"
            data-prompt-export-many
            @submit.prevent="onExportPicked"
          >
            <fieldset class="pl-export-set">
              <legend class="pl-group-h">{{ t('prompt.library.export_many_title') }}</legend>
              <label v-for="row in [...workRows, ...globalRows]" :key="'x' + row.key" class="pl-radio-label ui-check">
                <input
                  type="checkbox"
                  :checked="exportPicked.includes(exportKey(row))"
                  @change="onTogglePickedForExport(row, $event)"
                />
                <!-- aura-allow-text: DỮ LIỆU (tên bộ do người dùng đặt). -->
                <span>{{ row.name }}</span>
                <span class="pl-badge">{{ t(row.tier === 'work' ? 'prompt.library.tier_work' : 'prompt.library.tier_global') }}</span>
              </label>
            </fieldset>
            <div class="pl-export-foot">
              <button type="submit" class="pl-act ui-btn" :disabled="promptSetExchangeBusy || pickedRows.length === 0">
                {{ t('prompt.library.export_many_button', { count: String(pickedRows.length) }) }}
              </button>
              <button type="submit" form="pl-export-many-close" class="pl-act ui-btn ui-btn--quiet" data-prompt-export-many-close>
                {{ t('prompt.library.export_many_close') }}
              </button>
              <p v-if="promptSetExportManyError !== null" class="pl-status pl-alert" role="alert">
                <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                {{ tError(promptSetExportManyError) }}
              </p>
              <ul v-if="promptSetExportFiles !== null" class="pl-export-files" role="status">
                <li v-for="file in promptSetExportFiles" :key="exportKey(file)">
                  <!-- aura-allow-text: DỮ LIỆU (tên tệp/tên bộ) và KẾT QUẢ của `tError()`. -->
                  <span v-if="file.error === null">{{ t('prompt.library.export_many_file_done', { name: exportFileLabel(file), file: file.file_name ?? '' }) }}</span>
                  <span v-else class="pl-alert">{{ t('prompt.library.export_many_file_failed', { name: exportFileLabel(file), reason: tError(file.error) }) }}</span>
                </li>
              </ul>
            </div>
          </form>
          <form id="pl-export-many-close" @submit.prevent="onCloseExportMany"></form>
          </template>

          <template v-else>
            <h3 v-if="scope !== 'global'" class="pl-group-h">{{ t('prompt.library.group_work') }}</h3>
            <p v-if="scope !== 'global' && workRows.length === 0 && activeSets.length > 0" class="pl-group-empty">{{ t('prompt.library.group_work_empty') }}</p>
            <form v-for="row in scope === 'global' ? [] : workRows" :key="row.key" class="pl-row-form" @submit.prevent="selectRow(row)">
              <button type="submit" class="pl-row" :class="{ 'pl-row-on': isCurrent(row) }" :aria-current="isCurrent(row) ? 'true' : undefined">
                <!-- aura-allow-text: DỮ LIỆU (tên bộ do người dùng đặt). -->
                <span class="pl-row-name">{{ row.name }}</span>
                <span v-if="isInUse(row)" class="pl-badge">{{ t('prompt.library.in_use_badge') }}</span>
                <span v-if="row.shadowsGlobal" class="pl-badge pl-badge-info">{{ t('prompt.library.shadows_badge') }}</span>
              </button>
            </form>

            <h3 v-if="scope !== 'work'" class="pl-group-h">{{ t('prompt.library.group_global') }}</h3>
            <p v-if="scope !== 'work' && globalRows.length === 0 && activeSets.length > 0" class="pl-group-empty">{{ t('prompt.library.group_global_empty') }}</p>
            <!--
              🔵 SỬA Story 4.5, Quyết định #3 — hàng Global bị che nay CHỌN ĐƯỢC (mang `shadowed_id`
              thật), nên nó dùng CHUNG một `<form>` với mọi hàng Global khác thay vì một `<div>`
              chỉ-hiển-thị riêng. `isShadowedDisplay` chỉ còn quyết định lớp CSS/huy hiệu.
            -->
            <form v-for="row in scope === 'work' ? [] : globalRows" :key="row.key" class="pl-row-form" @submit.prevent="selectRow(row)">
              <button
                type="submit"
                class="pl-row"
                :class="{ 'pl-row-on': isCurrent(row), 'pl-row-shadowed': row.isShadowedDisplay }"
                :aria-current="isCurrent(row) ? 'true' : undefined"
              >
                <!-- aura-allow-text: DỮ LIỆU (tên bộ do người dùng đặt). -->
                <span class="pl-row-name">{{ row.name }}</span>
                <span v-if="isInUse(row)" class="pl-badge">{{ t('prompt.library.in_use_badge') }}</span>
                <span v-if="row.isShadowedDisplay" class="pl-badge pl-badge-shadowed">{{ t('prompt.library.shadowed_badge') }}</span>
              </button>
            </form>
          </template>
          </div>
        </nav>

        <div class="pl-ed">
          <PromptTemplatePicker v-if="templateOpen" @close="templateOpen = false" />
          <template v-else-if="createOpen">
            <h3 class="pl-h2">{{ t('prompt.library.create_title') }}</h3>

            <form class="pl-create-form" @submit.prevent="onSubmitCreate">
              <fieldset class="pl-tier" role="radiogroup" :aria-label="t('prompt.library.tier_label')">
                <legend class="pl-field-label">{{ t('prompt.library.tier_label') }}</legend>
                <label class="pl-radio-label ui-check">
                  <input type="radio" name="pl-create-tier" :checked="createTier === 'global'" @change="onCreateTierChange('global', $event)" />
                  {{ t('prompt.library.tier_global') }}
                </label>
                <label class="pl-radio-label ui-check">
                  <input
                    type="radio"
                    name="pl-create-tier"
                    :disabled="!promptSetWorkTierAvailable"
                    :checked="createTier === 'work'"
                    @change="onCreateTierChange('work', $event)"
                  />
                  {{ t('prompt.library.tier_work') }}
                </label>
              </fieldset>

              <label class="pl-field">
                <span class="pl-field-label">{{ t('prompt.library.name_label') }}</span>
                <input class="pl-input ui-field ui-field--lg ui-field--full" autocomplete="off" :value="createNameDraft" :disabled="promptSetBusy" @input="onCreateNameInput" />
              </label>
              <p v-if="createNameDraft !== '' && !isPromptSetNameValid(createNameDraft)" class="pl-alert">
                {{ t('err.prompt_set.invalid_name') }}
              </p>

              <label class="pl-field">
                <span class="pl-field-label">{{ t('prompt.library.body_label') }}</span>
                <div class="pl-ta-wrap">
                  <!-- aura-allow-text: prompt body text, user data. -->
                  <pre class="pl-ta-mirror" aria-hidden="true">{{ createBodyDraft }}</pre>
                  <textarea class="pl-textarea pl-ta-input ui-field ui-field--full" rows="4" :value="createBodyDraft" :disabled="promptSetBusy" @input="onCreateBodyInput"></textarea>
                </div>
              </label>

              <p v-if="promptSetActionError !== null" class="pl-alert" role="alert">
                <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                {{ tError(promptSetActionError) }}
              </p>
              <p v-if="createShadowedNote" class="pl-note" role="status">
                {{ t('prompt.library.create_shadowed_note') }}
              </p>

              <div class="pl-actions">
                <button type="submit" class="pl-act pl-act-primary ui-btn ui-btn--lg ui-btn--primary ui-btn--pair" :disabled="!isPromptSetNameValid(createNameDraft) || promptSetBusy">
                  {{ t('prompt.library.create_button') }}
                </button>
              </div>
            </form>
            <!-- `<form>` THỨ HAI, ĐỨNG CẠNH — `<form>` không lồng nhau được trong HTML, khuôn
                 `SettingsOverlay.vue::ai-field-clear-form`. -->
            <form class="pl-actions" @submit.prevent="onCancelCreate">
              <button type="submit" class="pl-act ui-btn ui-btn--lg ui-btn--pair" :disabled="promptSetBusy">
                {{ t('prompt.library.create_cancel') }}
              </button>
            </form>
          </template>

          <template v-else-if="selectedRow !== null">
            <!-- aura-allow-text: DỮ LIỆU (tên bộ do người dùng đặt). -->
            <h3 class="pl-h2">{{ selectedRow.name }}</h3>
            <p class="pl-h2s">
              {{ t(selectedRow.tier === 'work' ? 'prompt.library.editing_work_note' : 'prompt.library.editing_global_note') }}
            </p>

            <form class="pl-rename-form" @submit.prevent="onSubmitRename">
              <label class="pl-field">
                <span class="pl-field-label">{{ t('prompt.library.name_label') }}</span>
                <input class="pl-input ui-field ui-field--lg ui-field--full" autocomplete="off" :value="nameDraft" :disabled="promptSetBusy" @input="onNameInput" />
              </label>
              <button type="submit" class="pl-act ui-btn ui-btn--lg" :disabled="!isPromptSetNameValid(nameDraft) || promptSetBusy">
                {{ t('prompt.library.rename_button') }}
              </button>
              <p v-if="nameDraft !== '' && !isPromptSetNameValid(nameDraft)" class="pl-alert">
                {{ t('err.prompt_set.invalid_name') }}
              </p>
            </form>

            <h4 v-if="!isProofread" class="pl-sh">{{ t('prompt.library.vars_heading') }}</h4>
            <div v-if="!isProofread" class="pl-vars">
              <div v-for="v in promptSetVariables" :key="v" class="pl-vrow">
                <!-- aura-allow-text: định danh máy đọc (tên biến), không phải chữ giao diện. -->
                <code>{{ marker(v) }}</code>
                <span class="pl-vd">{{ t(varDescKey(v)) }}</span>
                <span class="pl-vs">{{ t(varNeedKey(v)) }}</span>
              </div>
            </div>

            <div class="pl-body-form">
              <div class="pl-field">
                <label class="pl-field-label" for="pl-body-input">{{ t('prompt.library.body_label') }}</label>
                <div class="pl-ta-wrap">
                  <pre class="pl-ta-mirror" aria-hidden="true"><template v-for="(seg, i) in bodySegments" :key="i"><!-- aura-allow-text: prompt body text, user data. --><span v-if="seg.kind === 'plain'">{{ seg.text }}</span><!-- aura-allow-text: prompt body text, user data. --><span v-else class="pl-var" :class="{ 'pl-var-unknown': seg.kind === 'unknown' }">{{ seg.text }}</span></template></pre>
                  <textarea
                    id="pl-body-input"
                    class="pl-textarea pl-ta-input ui-field ui-field--full"
                    rows="4"
                    :value="bodyDraft"
                    :disabled="promptSetBusy"
                    @input="onBodyInput"
                    @blur="onBodyBlur"
                  ></textarea>
                </div>
              </div>

              <p v-if="promptSetActionWarnings !== null && promptSetActionWarnings.unknown_markers.length > 0" class="pl-warn">
                {{ t('prompt.library.warning_unknown_markers', { tokens: promptSetActionWarnings.unknown_markers.join(', ') }) }}
              </p>
              <p v-if="promptSetActionWarnings !== null && promptSetActionWarnings.glossary_terms_missing" class="pl-warn">
                {{ t('prompt.library.warning_glossary_terms_missing') }}
              </p>
              <p v-if="promptSetActionError !== null" class="pl-alert" role="alert">
                <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                {{ tError(promptSetActionError) }}
              </p>
            </div>

            <div class="pl-actions">
              <form v-if="!isProofread" class="pl-use-form" @submit.prevent="onUseSelected">
                <button type="submit" class="pl-act ui-btn" :disabled="selectedRow.name === selectedPromptSetName">
                  {{ t('prompt.library.use_button') }}
                </button>
              </form>
              <form v-if="!isProofread" class="pl-inspect-form" @submit.prevent="onOpenInspector">
                <button ref="inspectorButton" type="submit" class="pl-act ui-btn" data-prompt-inspector-open>
                  {{ t('prompt.library.inspect_button') }}
                </button>
              </form>
              <form class="pl-dup-form" @submit.prevent="onDuplicate">
                <button type="submit" class="pl-act ui-btn">
                  {{ t('prompt.library.duplicate_button') }}
                </button>
              </form>
              <form class="pl-export-form" @submit.prevent="onExportSelected">
                <button type="submit" class="pl-act ui-btn" :disabled="promptSetExchangeBusy">
                  {{ t('prompt.library.export_button') }}
                </button>
              </form>
              <form class="pl-delete-form" @submit.prevent="onDeleteSubmit">
                <button type="submit" class="pl-act ui-btn" :class="{ 'pl-act-danger': deletePending, 'ui-btn--danger': deletePending }">
                  {{ t(deletePending ? 'prompt.library.delete_confirm_button' : 'prompt.library.delete_button') }}
                </button>
              </form>
            </div>
            <p class="pl-status pl-hint-line">{{ t('prompt.library.autosave_hint') }}</p>
            <p v-if="deletePending" class="pl-status pl-alert" role="status" data-delete-hint :data-delete-consequence="deleteConsequence">{{ t(deleteHintKey, { name: selectedRow.name }) }}</p>
            <p v-if="promptSetExportError !== null" class="pl-status pl-alert" role="alert">
              <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
              {{ tError(promptSetExportError) }}
            </p>
          </template>

          <p v-else class="pl-hint">{{ t('prompt.library.select_hint') }}</p>
        </div>
      </div>
      </template>
    </section>
  </div>
</template>

<style scoped>
.pl-scrim {
  z-index: 10; /* aura-allow-z-index: xếp lớp CƠ HỌC — cùng lý do các lớp phủ khác. */
}

.pl-scrim-above {
  z-index: 11; /* aura-allow-z-index: opened from the Prompt screen, which renders after this overlay. */
}

.pl-panel > :not(.pl-top, .pl-cols) {
  flex: none;
  margin-inline: 13px; /* aura-allow-spacing: 1px frame border sits inside the 14px inset */
}

.pl-top + * {
  margin-top: var(--space-panel-block);
}

.pl-panel > .pl-empty {
  padding-bottom: 13px; /* aura-allow-spacing: 1px frame border sits inside the 14px inset */
}

.pl-head {
  display: flex;
  align-items: baseline;
  height: 35px;
  justify-content: space-between;
  gap: var(--space-panel-inline);
}

.pl-head > :last-child {
  align-self: center;
}

.pl-title {
  margin: 0;
  font-family: var(--face-read-title);
  font-size: var(--font-read-title);
  font-weight: var(--weight-read-title);
  line-height: var(--leading-read-title);
  color: var(--color-on-surface);
}

.pl-note {
  margin: 0 0 var(--space-panel-block) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.pl-empty {
  margin: 0;
  font-family: var(--face-ui-md-wrap);
  font-size: var(--font-ui-md-wrap);
  line-height: var(--leading-ui-md-wrap);
  color: var(--color-on-surface-variant);
}

.pl-cols {
  display: grid;
  grid-template-columns: 259px 1fr;
  grid-template-rows: minmax(0, 1fr);
  flex: 1;
  min-height: 0;
}

.pl-list {
  border-right: 1px solid var(--color-outline);
  padding: 0 13px 13px; /* aura-allow-spacing: 1px frame border and 1px right border sit inside the 14px inset */
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  min-height: 0;
}

.pl-tools {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: calc(var(--space-unit) * 1);
}

.pl-tools .ui-btn {
  width: 100%;
}

.pl-list-body {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  flex: 1;
  min-height: 0;
  overflow-y: auto; /* aura-allow-scroll: cột đứng cạnh .pl-ed, mỗi cột tự cuộn, không lồng. */
}

.pl-group-h {
  margin: calc(var(--space-unit) * 2) 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  text-transform: uppercase;
  letter-spacing: var(--tracking-ui-label);
  color: var(--color-on-surface-variant);
}

.pl-group-h:first-child {
  margin-top: 0;
}

.pl-group-empty {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
}

.pl-row-form,
.pl-tool-form {
  margin: 0;
}

.pl-row {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: calc(var(--space-unit) * 1);
  width: 100%;
  text-align: left;
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 1) calc(var(--space-unit) * 1) 5px; /* aura-allow-spacing: left border sits inside the 7px inset */
  background: none;
  border: none;
  border-left: 2px solid transparent;
  cursor: pointer;
  font-family: var(--family-read);
  font-size: var(--font-ui-md);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface);
}

.pl-row-on {
  color: var(--color-primary);
  border-left-color: var(--color-primary);
  background: var(--color-surface-accent);
}

.pl-row-shadowed .pl-row-name {
  color: var(--color-on-surface-variant);
}

.pl-badge {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-primary);
  padding: 0 calc(var(--space-unit) * 1);
}

.pl-badge-info {
  color: var(--color-on-surface-variant);
}

.pl-badge-shadowed {
  color: var(--color-on-surface-variant);
}

.pl-ed {
  min-width: 0;
  overflow-y: auto; /* aura-allow-scroll: cột đứng cạnh .pl-list, mỗi cột tự cuộn, không lồng. */
  padding: 0 13px 13px var(--space-panel-inline); /* aura-allow-spacing: 1px frame border sits inside the 14px inset */
}

.pl-h2 {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-read-title);
  font-size: var(--font-read-title);
  font-weight: var(--weight-read-title);
  color: var(--color-on-surface);
}

.pl-h2s {
  margin: 0 0 calc(var(--space-unit) * 2) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.pl-sh {
  font-size: var(--font-ui-label);
  font-family: var(--face-ui-label);
  text-transform: uppercase;
  letter-spacing: var(--tracking-ui-label);
  color: var(--color-on-surface-variant);
  margin: calc(var(--space-unit) * 2) 0 calc(var(--space-unit) * 1) 0;
  padding-bottom: 6px; /* aura-allow-spacing: 1px bottom border sits inside the 7px inset */
  border-bottom: 1px solid var(--color-outline);
}

.pl-vars {
  margin-bottom: calc(var(--space-unit) * 2);
}

.pl-vrow {
  display: flex;
  align-items: baseline;
  gap: calc(var(--space-unit) * 2);
  padding: calc(var(--space-unit) * 1) 0 6px; /* aura-allow-spacing: bottom border sits inside the 7px inset */
  border-bottom: 1px solid var(--color-outline);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
}

.pl-vrow:last-child {
  border-bottom: none;
}

.pl-vrow code {
  font-family: var(--face-ui-mono);
  font-size: var(--font-ui-mono);
  color: var(--color-primary);
  min-width: 203px;
}

.pl-vd {
  color: var(--color-on-surface-variant);
  flex: 1;
}

.pl-field {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  margin-bottom: calc(var(--space-unit) * 1);
}

.pl-rename-form {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1) var(--space-panel-inline);
  margin-bottom: calc(var(--space-unit) * 1);
}

.pl-rename-form .pl-input {
  flex: 1;
}

.pl-rename-form .pl-field {
  flex: 1;
  min-width: 0;
  flex-direction: row;
  align-items: baseline;
  height: 35px;
  gap: var(--space-panel-inline);
  margin-bottom: 0;
}

.pl-rename-form .pl-alert {
  flex-basis: 100%;
  margin: 0;
}

.pl-field-label {
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  text-transform: uppercase;
  letter-spacing: var(--tracking-ui-label);
  color: var(--color-on-surface-variant);
}

.pl-ta-wrap {
  display: grid;
  border-radius: var(--radius-default);
  background: var(--color-surface-sunken);
}

.pl-ta-mirror {
  grid-area: 1 / 1;
  margin: 0;
  padding: 6px; /* aura-allow-spacing: matches textarea.ui-field so mirror and textarea text coincide */
  border: 1px solid transparent;
  overflow: hidden;
  pointer-events: none;
  white-space: pre-wrap;
  overflow-wrap: break-word;
  font-family: var(--face-ui-md-wrap);
  font-size: var(--font-ui-md-wrap);
  line-height: var(--leading-ui-md-wrap);
  color: var(--color-on-surface);
}

.pl-ta-input {
  grid-area: 1 / 1;
  position: relative;
  display: block;
  width: 100%;
  box-sizing: border-box;
  overflow: hidden;
  resize: none;
  caret-color: var(--color-on-surface);
}

.pl-ta-wrap .pl-ta-input {
  background: transparent;
  color: transparent;
}

.pl-ta-mirror::after {
  content: '\A';
  white-space: pre;
}

.pl-var {
  background: var(--color-surface-accent);
  color: var(--color-primary);
}

.pl-var-unknown {
  background: var(--color-surface-tm);
  color: var(--color-error);
  text-decoration: underline;
}

.pl-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 2);
  margin-bottom: var(--space-panel-block);
  padding: calc(var(--space-unit) * 1) var(--space-panel-inline) 6px; /* aura-allow-spacing: bottom border sits inside the 7px inset */
  background: var(--color-surface-sunken);
  border-bottom: 1px solid var(--color-outline);
}

.pl-kind {
  display: flex;
  align-items: center;
  gap: calc(var(--space-unit) * 3);
  padding-bottom: 6px; /* aura-allow-spacing: 1px bottom border sits inside the 7px inset */
  margin-bottom: var(--space-panel-block);
  border-bottom: 1px solid var(--color-outline);
}

.pl-choice {
  margin-bottom: var(--space-panel-block);
}

.pl-tab-form {
  margin: 0;
}

.pl-seg {
  display: flex;
  align-items: baseline;
  height: 28px;
  gap: calc(var(--space-unit) * 1);
  margin: 0;
  padding: 0;
  border: none;
}

.pl-seg-legend {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
}

.pl-pill {
  position: relative;
}

.pl-sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: -1px; /* aura-allow-spacing: geometry of the sr-only hiding technique, not a grid gap */
  padding: 0;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}

.pl-bar-msg {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.pl-bar-use {
  margin-left: auto;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface);
}

.pl-vs {
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
  white-space: nowrap;
}

.pl-hint-line {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
}

.pl-export-many {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  margin: 0;
}

.pl-export-foot {
  position: sticky;
  bottom: 0;
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  padding: calc(var(--space-unit) * 1) 0;
  background: var(--color-surface);
}

.pl-export-set {
  margin: 0;
  padding: 0;
  border: none;
}

.pl-export-files {
  margin: 0;
  padding-left: calc(var(--space-unit) * 2);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface);
}

.pl-tier {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 2);
  margin: 0 0 calc(var(--space-unit) * 2) 0;
  padding: 0;
  border: none;
}

.pl-radio-label {
  display: flex;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  color: var(--color-on-surface);
  cursor: pointer;
}

.pl-alert {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-error);
}

.pl-warn {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-error);
}

.pl-status {
  margin: calc(var(--space-unit) * 1) 0 0 0;
}

.pl-actions {
  display: flex;
  flex-wrap: wrap;
  gap: calc(var(--space-unit) * 1);
  margin-top: calc(var(--space-unit) * 1);
}

.pl-hint {
  margin: 0;
  font-family: var(--face-ui-md-wrap);
  font-size: var(--font-ui-md-wrap);
  line-height: var(--leading-ui-md-wrap);
  color: var(--color-on-surface-variant);
}
</style>
