<script setup lang="ts">
import { computed, nextTick, useTemplateRef, watch } from 'vue'
import { t, tError } from './i18n'
import type { IpcError } from './i18n'
import { dispatch } from './commands'
import { focusReturnTargetOnOpen } from './commands/focus'
import AppIcon from './AppIcon.vue'
import SelectMenu from './SelectMenu.vue'
import { useSelectionSurface } from './panels/selectionContract'
import { historyTimeLabel } from './panels/segmentHistoryTime'
import type {
  TmManagePairOriginFilter,
  TmManageSort,
  TmManageTier,
  TmManageTierFilter,
  TmPairOrigin,
} from './config/tm'
import { glossaryExchangeBusy } from './glossaryExchangeGate'
import { tmExchangeErrorText } from './tmExchangeError'
import { tmPolicyBusy, tmPolicyError, tmPolicyOnlyMine } from './tmPolicyState'
import {
  aimTmManageRow,
  cancelTmManageDeleteConfirm,
  setTmManageExchangeTier,
  setTmManageExportMineOnly,
  setTmManagePairOriginFilter,
  setTmManageSearch,
  setTmManageSort,
  setTmManageTierFilter,
  tmManageActionError,
  tmManageActionNotice,
  tmManageBulkDeleted,
  tmManageBulkPending,
  tmManageCurrentCopyCount,
  tmManageCurrentRow,
  tmManageCursor,
  tmManageDeletePending,
  tmManageEditTarget,
  tmManageEditing,
  tmManageEmptyReasonFor,
  tmManageExchangeTier,
  tmManageExportBusy,
  tmManageExportCount,
  tmManageExportCounts,
  tmManageExportMineCount,
  tmManageExportMineOnly,
  tmManageExportError,
  tmManageExportIpcUnavailable,
  tmManageExportLeftOutCount,
  tmManageExportedPath,
  tmManageFlatRows,
  tmManageHealth,
  tmManageHealthTotal,
  tmManageImportDone,
  tmManageLoadError,
  tmManagePairOriginFilter,
  tmManageOriginCounts,
  tmManageOthersCount,
  tmManageOverlayIsOpen,
  tmManageRowKey,
  tmManageSaving,
  tmManageSavingAction,
  tmManageSearchQuery,
  tmManageShownGroups,
  tmManageSort,
  tmManageStatus,
  tmManageTierFilter,
  tmManageTierTotals,
  tmManageTmEmpty,
  tmManageTotalGroups,
  tmManageWorkOpen,
} from './tmManageState'
import { trapTab } from './commands/focusTrap'

let returnFocusTo: HTMLElement | null = null

const panel = useTemplateRef<HTMLElement>('panel')
useSelectionSurface(panel, 'display')

const list = useTemplateRef<HTMLElement>('list')
const editInput = useTemplateRef<HTMLInputElement>('editInput')

function focusInitialTarget(): void {
  if (tmManageStatus.value === 'loaded' && tmManageFlatRows.value.length > 0 && list.value !== null) {
    list.value.focus()
    return
  }
  panel.value?.focus()
}

watch(tmManageOverlayIsOpen, (open) => {
  if (open) {
    returnFocusTo = focusReturnTargetOnOpen('[data-tm-manage-open]')
    void nextTick(focusInitialTarget)
    return
  }
  const back = returnFocusTo
  returnFocusTo = null
  if (back !== null && back.isConnected) {
    back.focus()
    return
  }
  document.querySelector<HTMLElement>('[data-tm-manage-open]')?.focus()
})

function focusIsStray(): boolean {
  const active = document.activeElement
  return (
    active === null ||
    active === document.body ||
    active === list.value ||
    (active instanceof HTMLButtonElement && active.disabled)
  )
}

watch(tmManageFlatRows, () => {
  if (!tmManageOverlayIsOpen.value) return
  const rows = tmManageFlatRows.value
  if (rows.length > 0 && document.activeElement === panel.value && tmManageStatus.value === 'loaded') {
    void nextTick(() => list.value?.focus())
    return
  }
  if (rows.length > 0) {
    void nextTick(() => {
      if (tmManageOverlayIsOpen.value && focusIsStray()) list.value?.focus()
    })
  }
  if (rows.length === 0) {
    void nextTick(() => {
      if (tmManageOverlayIsOpen.value && tmManageFlatRows.value.length === 0 && focusIsStray()) panel.value?.focus()
    })
  }
})

watch([tmManageCursor, tmManageFlatRows], () => {
  if (!tmManageOverlayIsOpen.value) return
  const current = tmManageCurrentRow.value
  if (current === null) return
  const id = optionId(current.tier, current.unit_id)
  if (mouseAimedRowId === id) return
  void nextTick(() => {
    document.getElementById(id)?.scrollIntoView({ block: 'nearest' })
  })
})

watch(tmManageEditing, (editing) => {
  if (!tmManageOverlayIsOpen.value) return
  void nextTick(() => {
    if (editing) editInput.value?.focus()
    else focusInitialTarget()
  })
})

function optionId(tier: string, unitId: number): string {
  return `tm-option-${tier}-${unitId}`
}

const TIER_OPTIONS: ReadonlyArray<{
  value: TmManageTierFilter
  labelKey: string
}> = [
  { value: 'work', labelKey: 'tm.fuzzy.tier_work' },
  { value: 'global', labelKey: 'tm.fuzzy.tier_global' },
  { value: 'both', labelKey: 'tm.manage.tier_both' },
]

const ORIGIN_PILLS: ReadonlyArray<{
  value: TmManagePairOriginFilter
  labelKey: string
  countKey: 'all' | 'self' | 'others'
}> = [
  { value: 'all', labelKey: 'tm.manage.origin_filter_all', countKey: 'all' },
  { value: 'self', labelKey: 'tm.manage.pill_self', countKey: 'self' },
  { value: 'others', labelKey: 'tm.manage.pill_others', countKey: 'others' },
]

const EXACT_ORIGIN_PILLS: ReadonlyArray<{
  value: TmManagePairOriginFilter
  labelKey: string
  countKey: 'other' | 'bilingual_import'
}> = [
  { value: 'other', labelKey: 'tm.manage.origin_other', countKey: 'other' },
  { value: 'bilingual_import', labelKey: 'tm.manage.origin_bilingual_import', countKey: 'bilingual_import' },
]

const SORT_OPTIONS: ReadonlyArray<{ value: TmManageSort; labelKey: string }> = [
  { value: 'newest', labelKey: 'tm.manage.sort_newest' },
  { value: 'oldest', labelKey: 'tm.manage.sort_oldest' },
  { value: 'source', labelKey: 'tm.manage.sort_source' },
  { value: 'target', labelKey: 'tm.manage.sort_target' },
  { value: 'side', labelKey: 'tm.manage.sort_side' },
]

function tierPillLabel(value: TmManageTierFilter, labelKey: string): string {
  const totals = tmManageTierTotals.value
  const count =
    value === 'work'
      ? totals?.work
      : value === 'global'
        ? totals?.global
        : totals === null
          ? null
          : totals.global + (totals.work ?? 0)
  return count === null || count === undefined
    ? t(labelKey)
    : t('tm.manage.count_label', { label: t(labelKey), count: formatCount(count) })
}

function pillLabel(labelKey: string, count: number): string {
  return t('tm.manage.count_label', { label: t(labelKey), count: formatCount(count) })
}

function formatCount(n: number): string {
  return n.toLocaleString('vi-VN')
}

function pairOriginLabel(pairOrigin: TmPairOrigin): string {
  return t(`tm.manage.origin_${pairOrigin}`)
}

function tierLabel(tier: string): string {
  return t(tier === 'global' ? 'tm.fuzzy.tier_global' : 'tm.fuzzy.tier_work')
}

function healthPercent(count: number): number {
  return tmManageHealthTotal.value === 0 ? 0 : Math.round((count * 100) / tmManageHealthTotal.value)
}

function healthShare(count: number): number {
  return tmManageHealthTotal.value === 0 ? 0 : (count * 100) / tmManageHealthTotal.value
}

const HEALTH_TONE: Readonly<Record<TmPairOrigin, string>> = {
  self: 'own',
  other: 'other',
  bilingual_import: 'import',
}

const othersOutweighMine = computed(
  () => tmManageOriginCounts.value.others > tmManageOriginCounts.value.self,
)

const othersPercent = computed(() => healthPercent(tmManageOriginCounts.value.others))

const exportTierCount = computed(() => {
  const counts = tmManageExportCounts.value
  return {
    work: counts.work === null ? null : counts.work.all,
    global: counts.global === null ? null : counts.global.all,
  }
})

function exchangeTierLabel(tier: TmManageTier): string {
  const count = exportTierCount.value[tier]
  const label = t(tier === 'global' ? 'tm.fuzzy.tier_global' : 'tm.fuzzy.tier_work')
  return count === null ? label : t('tm.manage.count_label', { label, count: formatCount(count) })
}

const exportButtonLabel = computed(() =>
  tmManageExportCount.value === null
    ? t('tm.exchange.export_tmx')
    : t('tm.exchange.export_tmx_count', { count: formatCount(tmManageExportCount.value) }),
)

const exportMineLabel = computed(() =>
  tmManageExportMineCount.value === null
    ? t('tm.exchange.export_mine_unknown')
    : t('tm.exchange.export_mine', { count: formatCount(tmManageExportMineCount.value) }),
)

const policyStateLabel = computed(() =>
  tmPolicyOnlyMine.value === null
    ? t('tm.policy.state_unknown')
    : t(tmPolicyOnlyMine.value ? 'tm.policy.state_on' : 'tm.policy.state_off'),
)

function sideTone(pairOrigin: TmPairOrigin): string {
  return HEALTH_TONE[pairOrigin]
}

let mouseAimedRowId: string | null = null

function onRowMouseDown(index: number): void {
  const before = tmManageCursor.value
  aimTmManageRow(index)
  if (before === index || tmManageCursor.value !== index) return
  const flat = tmManageFlatRows.value[index]
  mouseAimedRowId = optionId(flat.row.tier, flat.row.unit_id)
  void nextTick(() => {
    mouseAimedRowId = null
  })
}

const sortOptions = computed(() => SORT_OPTIONS.map((opt) => ({ value: opt.value, label: t(opt.labelKey) })))

function onSortChange(value: string): void {
  setTmManageSort(value as TmManageSort)
}

function onExportMineOnlyChange(event: Event): void {
  const target = event.target
  if (target instanceof HTMLInputElement) setTmManageExportMineOnly(target.checked)
}

function onTierRadio(value: TmManageTierFilter, event: Event): void {
  const target = event.target
  if (target instanceof HTMLInputElement && target.checked) setTmManageTierFilter(value)
}

function onOriginRadio(value: TmManagePairOriginFilter, event: Event): void {
  const target = event.target
  if (target instanceof HTMLInputElement && target.checked) setTmManagePairOriginFilter(value)
}

const nowMs = computed(() => {
  void tmManageFlatRows.value
  return Date.now()
})

function dateLabel(createdAt: string): string {
  const { key, params } = historyTimeLabel(createdAt, nowMs.value)
  return t(key, params)
}

const emptyReason = computed(() =>
  tmManageEmptyReasonFor(tmManageStatus.value, tmManageTmEmpty.value, tmManageFlatRows.value.length),
)

const bulkConfirmCount = computed(() => ({
  count: String(tmManageOthersCount.value),
}))

const BULK_BUTTON_KEYS = {
  both: 'tm.manage.delete_others_both',
  work: 'tm.manage.delete_others_work',
  global: 'tm.manage.delete_others_global',
} as const

const BULK_CONFIRM_BUTTON_KEYS = {
  both: 'tm.manage.bulk_confirm_button_both',
  work: 'tm.manage.bulk_confirm_button_work',
  global: 'tm.manage.bulk_confirm_button_global',
} as const

const BULK_CONFIRM_HINT_KEYS = {
  both: 'tm.manage.bulk_confirm_hint_both',
  work: 'tm.manage.bulk_confirm_hint_work',
  global: 'tm.manage.bulk_confirm_hint_global',
} as const

const bulkButtonLabel = computed(() =>
  tmManageBulkPending.value
    ? t(BULK_CONFIRM_BUTTON_KEYS[tmManageTierFilter.value], bulkConfirmCount.value)
    : t(BULK_BUTTON_KEYS[tmManageTierFilter.value]),
)

const deleteHintText = computed(() => {
  const hint =
    tmManageCurrentCopyCount.value > 1
      ? t('tm.manage.delete_confirm_hint', { count: String(tmManageCurrentCopyCount.value) })
      : t('tm.manage.delete_confirm_hint_one')
  const hasGlobal = tmManageCurrentRow.value?.copies.some((c) => c.tier === 'global') ?? false
  const withGlobal = hasGlobal ? `${hint} ${t('tm.manage.delete_global_note')}` : hint
  const hidden = hiddenCopiesNote.value
  return hidden === '' ? withGlobal : `${withGlobal} ${hidden}`
})

const hiddenCopiesCount = computed(() => tmManageCurrentRow.value?.hidden_copies ?? 0)

const hiddenCopiesNote = computed(() =>
  hiddenCopiesCount.value > 0 ? t('tm.manage.hidden_copies_note', { count: String(hiddenCopiesCount.value) }) : '',
)

const editHasGlobal = computed(() => tmManageCurrentRow.value?.copies.some((c) => c.tier === 'global') ?? false)

const bulkDoneText = computed(() => {
  const done = tmManageBulkDeleted.value
  if (done === null) return ''
  const params = { work: String(done.work), global: String(done.global) }
  if (tmManageTierFilter.value === 'global' || !tmManageWorkOpen.value) return t('tm.manage.bulk_done_global', params)
  if (tmManageTierFilter.value === 'work') return t('tm.manage.bulk_done_work', params)
  return t('tm.manage.bulk_done', params)
})

function copyTiers(copies: ReadonlyArray<{ tier: string }>): string[] {
  return Array.from(new Set(copies.map((c) => c.tier)))
}

function actionErrorText(err: IpcError): string {
  switch (err.code) {
    case 'tm.pair_not_found':
      return t('tm.fuzzy.pair_gone')
    case 'tm.global_pair_exists':
      return t('tm.manage.push_exists')
    case 'tm.target_empty':
      return t('tm.manage.target_empty')
    default:
      return tError(err)
  }
}

function onExchangeTierChange(value: TmManageTier, event: Event): void {
  const target = event.target
  if (target instanceof HTMLInputElement && target.checked) setTmManageExchangeTier(value)
}

function onSearchInput(event: Event): void {
  const target = event.target
  if (target instanceof HTMLInputElement) setTmManageSearch(target.value)
}

function onEscape(): void {
  if (tmManageEditing.value) {
    dispatch('tm.manage.cancel')
    return
  }
  if (tmManageDeletePending.value || tmManageBulkPending.value) {
    cancelTmManageDeleteConfirm()
    return
  }
  dispatch('tm.manage.close')
}

function onKeydown(event: KeyboardEvent): void {
  if (event.ctrlKey || event.metaKey || event.altKey) return

  const target = event.target
  const isFormField =
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    (target instanceof HTMLElement && target.tagName === 'SUMMARY') ||
    target instanceof HTMLButtonElement
  if (isFormField) return

  switch (event.key) {
    case 'ArrowDown':
      event.preventDefault()
      dispatch('tm.manage.next')
      return
    case 'ArrowUp':
      event.preventDefault()
      dispatch('tm.manage.prev')
      return
    case 'Enter':
      event.preventDefault()
      dispatch('tm.manage.edit')
      return
    case 'Backspace':
    case 'Delete':
      event.preventDefault()
      if (event.repeat) return
      dispatch('tm.manage.delete')
      return
    default:
      return
  }
}
</script>

<template>
  <div
    v-if="tmManageOverlayIsOpen"
    class="tm-scrim ui-overlay-scrim"
    @mousedown.self.prevent
    @keydown.esc="onEscape"
    @keydown.tab="trapTab($event, panel)"
    @keydown="onKeydown"
  >
    <section
      ref="panel"
      class="tm-panel ui-overlay"
      tabindex="-1"
      role="dialog"
      aria-modal="true"
      aria-labelledby="tm-manage-title"
    >
      <div class="tm-top ui-overlay__head">
      <header class="tm-head">
        <h2 id="tm-manage-title" class="tm-title">
          {{ t('tm.manage.title') }}
        </h2>
        <button type="button" class="tm-close ui-btn ui-btn--quiet" @click="dispatch('tm.manage.close')">
          {{ t('command.tm.manage.close') }}
        </button>
      </header>

      <p v-if="tmManageStatus === 'loaded' && !tmManageWorkOpen" class="tm-note">
        {{ t('tm.manage.work_note') }}
      </p>

      <div class="tm-toolbar">
        <label class="tm-field tm-field-search">
          <span class="tm-field-label">{{ t('tm.manage.search_label') }}</span>
          <input
            type="text"
            class="tm-input ui-field"
            autocomplete="off"
            :value="tmManageSearchQuery"
            :disabled="tmManageEditing || tmManageSaving"
            @input="onSearchInput"
          />
        </label>

        <fieldset class="tm-seg" :disabled="tmManageEditing || tmManageSaving">
          <legend class="tm-field-label">{{ t('tm.manage.tier_filter_label') }}</legend>
          <div class="ui-seg">
            <label v-for="opt in TIER_OPTIONS" :key="opt.value" class="tm-pill ui-seg__item">
              <input
                type="radio"
                name="tm-tier-filter"
                class="tm-sr-only"
                :value="opt.value"
                :checked="tmManageTierFilter === opt.value"
                :disabled="opt.value === 'work' && tmManageStatus === 'loaded' && !tmManageWorkOpen"
                @change="onTierRadio(opt.value, $event)"
              />
              <!-- aura-allow-text: result of t() computed in the script. -->
              {{ tierPillLabel(opt.value, opt.labelKey) }}
            </label>
          </div>
        </fieldset>

        <fieldset class="tm-seg" :disabled="tmManageEditing || tmManageSaving">
          <legend class="tm-field-label">{{ t('tm.manage.origin_filter_label') }}</legend>
          <label
            v-for="opt in ORIGIN_PILLS"
            :key="opt.value"
            class="tm-pill ui-chip ui-chip--md"
            :class="{ 'tm-pill-other': opt.value === 'others' }"
          >
            <input
              type="radio"
              name="tm-origin-filter"
              class="tm-sr-only"
              :value="opt.value"
              :checked="tmManagePairOriginFilter === opt.value"
              @change="onOriginRadio(opt.value, $event)"
            />
            <!-- aura-allow-text: result of t() computed in the script. -->
            {{ opt.value === 'all' ? t(opt.labelKey) : pillLabel(opt.labelKey, tmManageOriginCounts[opt.countKey]) }}
          </label>
          <label
            v-for="opt in EXACT_ORIGIN_PILLS"
            :key="opt.value"
            class="tm-pill tm-pill-minor ui-chip ui-chip--md"
          >
            <input
              type="radio"
              name="tm-origin-filter"
              class="tm-sr-only"
              :value="opt.value"
              :checked="tmManagePairOriginFilter === opt.value"
              @change="onOriginRadio(opt.value, $event)"
            />
            <!-- aura-allow-text: result of t() computed in the script. -->
            {{ pillLabel(opt.labelKey, tmManageOriginCounts[opt.countKey]) }}
          </label>
        </fieldset>

        <div class="tm-field tm-field-sort">
          <span class="tm-field-label">{{ t('tm.manage.sort_label') }}</span>
          <SelectMenu
            variant="chip"
            size="md"
            :model-value="tmManageSort"
            :options="sortOptions"
            :label="t('tm.manage.sort_label')"
            :disabled="tmManageEditing || tmManageSaving"
            @change="onSortChange"
          />
        </div>
      </div>

      </div>

      <div class="tm-scroll ui-overlay__body">
      <section v-if="tmManageStatus === 'loaded' && !tmManageTmEmpty" class="tm-health" :aria-label="t('tm.manage.health_label')">
        <div class="tm-mix">
          <div class="tm-track" aria-hidden="true">
            <i
              v-for="h in tmManageHealth"
              :key="h.translation_origin"
              class="tm-seg-fill"
              :class="`tm-seg-${HEALTH_TONE[h.translation_origin]}`"
              :style="{ width: `${healthShare(h.count)}%` }"
            />
          </div>
          <ul class="tm-legend">
            <li v-for="h in tmManageHealth" :key="h.translation_origin" class="tm-legend-item">
              <i class="tm-swatch" :class="`tm-seg-${HEALTH_TONE[h.translation_origin]}`" aria-hidden="true" />
              {{
                t('tm.manage.health_item', {
                  label: pairOriginLabel(h.translation_origin),
                  count: formatCount(h.count),
                  percent: String(healthPercent(h.count)),
                })
              }}
            </li>
          </ul>
        </div>
      </section>

      <p v-if="tmManageStatus === 'loaded' && !tmManageTmEmpty && othersOutweighMine" class="tm-box tm-box-warn" role="status">
        {{ t('tm.manage.others_outweigh', { percent: String(othersPercent) }) }}
      </p>

      <p v-if="emptyReason === 'not_loaded'" class="tm-status" role="status">
        {{ t('tm.manage.loading') }}
      </p>
      <p v-else-if="emptyReason === 'ipc_unavailable'" class="tm-empty">
        {{ t('tm.manage.empty_ipc_unavailable') }}
      </p>
      <p v-else-if="tmManageStatus === 'error' && tmManageLoadError !== null" class="tm-empty tm-error" role="alert">
        {{ tError(tmManageLoadError) }}
      </p>
      <div v-else-if="emptyReason === 'tm_empty'" class="tm-empty-block">
        <p class="tm-empty">{{ t('tm.manage.empty_tm') }}</p>
        <p class="tm-empty">
          {{ t('tm.manage.empty_import_prompt') }}
          <button type="button" class="tm-link ui-btn ui-btn--quiet" :disabled="glossaryExchangeBusy" @click="dispatch('tm.manage.import_tmx')">
            {{ t('tm.exchange.import_tmx') }}
          </button>
        </p>
      </div>

      <template v-else-if="tmManageStatus === 'loaded'">
        <p v-if="emptyReason === 'filter_no_match'" class="tm-empty">
          {{ t('tm.manage.empty_filter_no_match') }}
        </p>
        <template v-else>
          <p v-if="tmManageTotalGroups > tmManageShownGroups" class="tm-status" role="status">
            {{
              t('tm.manage.capped', {
                shown: String(tmManageShownGroups),
                total: String(tmManageTotalGroups),
              })
            }}
          </p>
          <ul
            ref="list"
            class="tm-list"
            role="grid"
            tabindex="-1"
            :aria-label="t('tm.manage.list_label')"
            :title="t('tm.manage.list_label')"
            :aria-activedescendant="
              tmManageCurrentRow === null ? undefined : optionId(tmManageCurrentRow.tier, tmManageCurrentRow.unit_id)
            "
          >
            <li class="tm-list-head" role="row">
              <span role="columnheader">{{ t('tm.manage.col_source') }}</span>
              <span role="columnheader">{{ t('tm.manage.col_target') }}</span>
              <span role="columnheader">{{ t('tm.manage.col_meta') }}</span>
              <span role="columnheader">{{ t('tm.manage.col_actions') }}</span>
            </li>
            <template v-for="(flat, i) in tmManageFlatRows" :key="tmManageRowKey(flat.row)">
              <li v-if="flat.groupHeader" class="tm-group" role="presentation">
                <!-- aura-allow-text: stored source text of the pair, user content. -->
                <span :id="`tm-source-${flat.groupKey}`" class="tm-source">{{ flat.source_text }}</span>
                <span class="tm-badge">{{
                  t('tm.manage.group_header', {
                    count: String(flat.groupDistinctTargets),
                  })
                }}</span>
              </li>
              <li
                :id="optionId(flat.row.tier, flat.row.unit_id)"
                class="tm-row"
                role="row"
                tabindex="-1"
                :aria-labelledby="
                  flat.showSource
                    ? undefined
                    : `tm-source-${flat.groupKey} ${optionId(flat.row.tier, flat.row.unit_id)}`
                "
                :aria-selected="i === tmManageCursor"
                :class="[
                  `tm-row-${sideTone(flat.row.translation_origin)}`,
                  {
                    'tm-row-current': i === tmManageCursor,
                    'tm-row-delete-pending': i === tmManageCursor && tmManageDeletePending,
                  },
                ]"
                @mousedown="onRowMouseDown(i)"
                @focusin="aimTmManageRow(i)"
              >
                <!-- aura-allow-text: stored source text of the pair, user content. -->
                <span v-if="flat.showSource" role="gridcell" class="tm-source tm-cell">{{ flat.source_text }}</span>
                <span v-else role="gridcell" class="tm-cell tm-same-source">{{ t('tm.manage.same_source') }}</span>
                <!-- aura-allow-text: stored target text of the pair, user content. -->
                <span role="gridcell" class="tm-target tm-cell">{{ flat.row.target_text }}</span>
                <span role="gridcell" class="tm-meta tm-cell">
                  <!-- aura-allow-text: result of t() computed in the script. -->
                  <b class="tm-origin" :class="`tm-origin-${sideTone(flat.row.translation_origin)}`">{{
                    pairOriginLabel(flat.row.translation_origin)
                  }}</b>
                  <span class="tm-meta-line">
                    <!-- aura-allow-text: result of t() computed in the script. -->
                    <span v-for="tier in copyTiers(flat.row.copies)" :key="tier" class="tm-badge">{{
                      tierLabel(tier)
                    }}</span>
                    <span v-if="flat.row.copies.length > 1" class="tm-badge">{{
                      t('tm.manage.copies', {
                        count: String(flat.row.copies.length),
                      })
                    }}</span>
                  </span>
                  <!-- aura-allow-text: result of t() computed in the script. -->
                  <span class="tm-date">{{ dateLabel(flat.row.created_at) }}</span>
                  <span v-if="i === tmManageCursor && tmManageDeletePending" class="tm-badge tm-badge-delete-pending">
                    {{ t('tm.manage.delete_confirm_badge') }}
                  </span>
                </span>
                <span role="gridcell" class="tm-row-acts ui-row-acts tm-cell">
                  <form @submit.prevent="dispatch('tm.manage.edit')">
                    <button
                      type="submit"
                      class="ui-icon-btn"
                      tabindex="-1"
                      :aria-label="t('tm.manage.edit')"
                      :title="t('tm.manage.edit')"
                      :disabled="tmManageSaving || tmManageEditing"
                      @mousedown.prevent
                    >
                      <AppIcon name="edit" />
                    </button>
                  </form>
                  <form @submit.prevent="dispatch('tm.manage.delete')">
                    <button
                      type="submit"
                      class="ui-icon-btn"
                      :class="{ 'tm-act-danger': i === tmManageCursor && tmManageDeletePending }"
                      tabindex="-1"
                      :aria-label="t(i === tmManageCursor && tmManageDeletePending ? 'tm.manage.delete_confirm_button' : 'tm.manage.delete')"
                      :title="t(i === tmManageCursor && tmManageDeletePending ? 'tm.manage.delete_confirm_button' : 'tm.manage.delete')"
                      :disabled="tmManageSaving || tmManageEditing"
                      @mousedown.prevent
                    >
                      <AppIcon name="delete" />
                    </button>
                  </form>
                </span>
              </li>
            </template>
          </ul>
        </template>
      </template>

      <form
        v-if="tmManageEditing && tmManageCurrentRow !== null"
        class="tm-edit-form"
        @submit.prevent="dispatch('tm.manage.save')"
        @keydown.esc.prevent.stop="dispatch('tm.manage.cancel')"
      >
        <label class="tm-field">
          <span class="tm-field-label">{{ t('tm.manage.target_label') }}</span>
          <input
            ref="editInput"
            v-model="tmManageEditTarget"
            type="text"
            class="tm-input ui-field ui-field--lg ui-field--on-sunken"
            autocomplete="off"
            :disabled="tmManageSaving"
          />
        </label>
        <p class="tm-status">{{ t('tm.manage.edit_hint') }}</p>
        <p v-if="editHasGlobal" class="tm-status">{{ t('tm.manage.edit_global_note') }}</p>
        <p v-if="hiddenCopiesCount > 0" class="tm-status">
          <!-- aura-allow-text: result of t() with the count interpolated. -->
          {{ t('tm.manage.hidden_copies_note', { count: String(hiddenCopiesCount) }) }}
        </p>
        <div class="tm-edit-actions">
          <button type="submit" class="tm-act tm-act-primary ui-btn ui-btn--lg ui-btn--primary ui-btn--pair" :disabled="tmManageSaving">
            {{ t('tm.manage.save') }}
          </button>
          <button type="button" class="tm-act ui-btn ui-btn--lg ui-btn--pair" :disabled="tmManageSaving" @click="dispatch('tm.manage.cancel')">
            {{ t('tm.manage.cancel') }}
          </button>
        </div>
      </form>

      <!-- aura-allow-text: result of t()/tError() computed in the script. -->
      <p v-if="tmManageActionError !== null" class="tm-status tm-error" role="alert">
        {{ actionErrorText(tmManageActionError) }}
      </p>
      <p v-else-if="tmManageActionNotice === 'push_not_applicable'" class="tm-status" role="status">
        {{ t('tm.manage.push_not_applicable') }}
      </p>
      <p v-else-if="tmManageActionNotice === 'work_not_open'" class="tm-status" role="status">
        {{ t('tm.manage.work_not_open') }}
      </p>
      <p v-else-if="tmManageActionNotice === 'pushed'" class="tm-status" role="status">
        {{ t('tm.manage.pushed') }}
      </p>
      <p v-else-if="tmManageActionNotice === 'pushed_unlisted'" class="tm-status" role="status">
        {{ t('tm.manage.pushed_unlisted') }}
      </p>
      <p v-else-if="tmManageSaving" class="tm-status" role="status">
        {{
          t(
            tmManageSavingAction === 'delete'
              ? 'tm.manage.deleting'
              : tmManageSavingAction === 'push'
                ? 'tm.manage.pushing'
                : tmManageSavingAction === 'bulk'
                  ? 'tm.manage.bulk_deleting'
                  : 'tm.manage.saving',
          )
        }}
      </p>
      <!-- aura-allow-text: result of t() computed in the script. -->
      <p v-else-if="tmManageDeletePending" class="tm-status tm-error" role="status">
        {{ deleteHintText }}
      </p>
      <p v-else-if="tmManageBulkPending" class="tm-status tm-error" role="status">
        {{ t(BULK_CONFIRM_HINT_KEYS[tmManageTierFilter], bulkConfirmCount) }}
      </p>
      <!-- aura-allow-text: result of t() computed in the script. -->
      <p v-else-if="tmManageBulkDeleted !== null" class="tm-status" role="status">
        {{ bulkDoneText }}
      </p>

      <div v-if="!tmManageEditing" class="tm-actions">
        <button
          type="button"
          class="tm-act ui-btn"
          :disabled="
            tmManageCurrentRow === null ||
            tmManageCurrentRow.copies.some((c) => c.tier === 'global') ||
            !tmManageWorkOpen
          "
          @click="dispatch('tm.manage.push')"
        >
          {{ t('tm.manage.push') }}
        </button>
        <!-- aura-allow-text: result of t() computed in the script. -->
        <button
          type="button"
          class="tm-act ui-btn"
          :class="{ 'tm-act-danger ui-btn--danger': tmManageBulkPending }"
          :disabled="tmManageOthersCount === 0"
          @click="dispatch('tm.manage.delete_others')"
        >
          {{ bulkButtonLabel }}
        </button>
        <button type="button" class="tm-act ui-btn" @click="dispatch('tm.manage.prev')">
          {{ t('tm.manage.prev') }}
        </button>
        <button type="button" class="tm-act ui-btn" @click="dispatch('tm.manage.next')">
          {{ t('tm.manage.next') }}
        </button>
        <span class="tm-hint">{{ t('tm.manage.keys_hint') }}</span>
      </div>

      <section v-if="!tmManageEditing && tmManageStatus === 'loaded'" class="tm-policy" :aria-label="t('tm.policy.heading')">
        <h3 class="tm-sub">{{ t('tm.policy.heading') }}</h3>
        <div class="tm-policy-row">
          <button
            type="button"
            class="tm-switch ui-switch"
            role="switch"
            :aria-checked="tmPolicyOnlyMine === true"
            :disabled="tmPolicyOnlyMine === null || !tmManageWorkOpen || tmPolicyBusy"
            @click="dispatch('tm.manage.only_mine_toggle')"
          >
            <span class="ui-switch__track" aria-hidden="true"></span>
            {{ t('tm.policy.switch_label') }}
            <!-- aura-allow-text: result of t() computed in the script. -->
            <b class="tm-switch-state">{{ policyStateLabel }}</b>
          </button>
        </div>
        <p class="tm-status">{{ t('tm.policy.switch_note') }}</p>
        <p v-if="tmPolicyError !== null" class="tm-status tm-error" role="alert">
          <!-- aura-allow-text: result of tError() computed in the script. -->
          {{ tError(tmPolicyError) }}
        </p>
      </section>

      <div v-if="!tmManageEditing" class="tm-exchange">
        <fieldset class="tm-exchange-tier" role="radiogroup" :aria-label="t('tm.exchange.tier_label')">
          <legend class="tm-field-label">{{ t('tm.exchange.tier_label') }}</legend>
          <label class="tm-radio-label ui-check">
            <input
              type="radio"
              name="tm-exchange-tier"
              :disabled="!tmManageWorkOpen"
              :checked="tmManageExchangeTier === 'work'"
              @change="onExchangeTierChange('work', $event)"
            />
            <!-- aura-allow-text: result of t() computed in the script. -->
            {{ exchangeTierLabel('work') }}
          </label>
          <label class="tm-radio-label ui-check">
            <input
              type="radio"
              name="tm-exchange-tier"
              :checked="tmManageExchangeTier === 'global'"
              @change="onExchangeTierChange('global', $event)"
            />
            <!-- aura-allow-text: result of t() computed in the script. -->
            {{ exchangeTierLabel('global') }}
          </label>
        </fieldset>
        <label class="tm-radio-label ui-check">
          <input
            type="checkbox"
            :checked="tmManageExportMineOnly"
            :disabled="tmManageExportBusy"
            @change="onExportMineOnlyChange"
          />
          {{ t('tm.exchange.mine_only_label') }}
        </label>
        <p v-if="!tmManageWorkOpen" class="tm-status" role="status">{{ t('tm.exchange.work_unavailable') }}</p>
        <p v-else-if="tmManageExchangeTier === 'global'" class="tm-status" role="status">
          {{ t('tm.exchange.global_note') }}
        </p>

        <div class="tm-exchange-actions">
          <button
            type="button"
            class="tm-act ui-btn"
            :disabled="glossaryExchangeBusy || tmManageExportCount === 0"
            @click="dispatch('tm.manage.export_tmx')"
          >
            <!-- aura-allow-text: result of t() computed in the script. -->
            {{ exportButtonLabel }}
          </button>
          <button
            type="button"
            class="tm-act ui-btn"
            :disabled="glossaryExchangeBusy || tmManageExportMineCount === null || tmManageExportMineCount === 0"
            @click="dispatch('tm.manage.export_mine')"
          >
            <!-- aura-allow-text: result of t() computed in the script. -->
            {{ exportMineLabel }}
          </button>
          <button
            type="button"
            class="tm-act ui-btn"
            data-tm-import-open
            :disabled="glossaryExchangeBusy"
            @click="dispatch('tm.manage.import_tmx')"
          >
            {{ t('tm.exchange.import_tmx') }}
          </button>
        </div>
        <p class="tm-status">{{ t('tm.exchange.origin_travels') }}</p>
        <pre class="tm-mono">{{ t('tm.exchange.origin_sample') }}</pre>

        <p v-if="glossaryExchangeBusy && !tmManageExportBusy" class="tm-status" role="status">
          {{ t('tm.exchange.busy_other') }}
        </p>
        <p v-else-if="tmManageExportError !== null" class="tm-status tm-error" role="alert">
          <!-- aura-allow-text: result of tmExchangeErrorText() computed in the script. -->
          {{ tmExchangeErrorText(tmManageExportError) }}
        </p>
        <p v-else-if="tmManageExportIpcUnavailable" class="tm-status" role="status">
          {{ t('tm.exchange.export_ipc_unavailable') }}
        </p>
        <p v-else-if="tmManageExportBusy" class="tm-status" role="status">{{ t('tm.exchange.exporting') }}</p>
        <p v-else-if="tmManageExportedPath !== null" class="tm-status" role="status">
          <!-- aura-allow-text: result of t() with the path interpolated. -->
          {{ t('tm.exchange.export_done', { path: tmManageExportedPath }) }}
          <template v-if="tmManageExportLeftOutCount > 0">
            {{ t('tm.exchange.export_left_out', { count: String(tmManageExportLeftOutCount) }) }}
          </template>
        </p>
        <p v-else-if="tmManageImportDone !== null" class="tm-status" role="status">
          <!-- aura-allow-text: result of t() with the counts interpolated. -->
          {{
            t('tm.exchange.import_done', {
              inserted: String(tmManageImportDone.inserted),
              already: String(tmManageImportDone.already_count),
            })
          }}
          <template v-if="tmManageImportDone.future_dated_count > 0">
            {{ t('tm.exchange.import_future_dated', { count: String(tmManageImportDone.future_dated_count) }) }}
          </template>
        </p>
      </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.tm-scrim {
  z-index: 10; /* aura-allow-z-index: mechanical overlay stacking, same as the other overlays. */
}

.tm-head {
  display: flex;
  align-items: baseline;
  height: 35px;
  justify-content: space-between;
  gap: var(--space-panel-inline);
  margin-bottom: var(--space-panel-block);
}

.tm-head > :last-child {
  align-self: center;
}

.tm-title {
  margin: 0;
  font-family: var(--face-read-title);
  font-size: var(--font-read-title);
  font-weight: var(--weight-read-title);
  line-height: var(--leading-read-title);
  color: var(--color-on-surface);
}

.tm-note,
.tm-status {
  margin: 0 0 var(--space-panel-block) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.tm-health {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 2);
  margin: 0 0 var(--space-panel-block) 0;
}

.tm-mix {
  flex: 1;
  min-width: 259px;
  max-width: 420px;
}

.tm-track {
  display: flex;
  height: calc(var(--space-unit) * 1);
  background: var(--color-surface-sunken);
  overflow: hidden;
}

.tm-seg-fill {
  display: block;
  height: 100%;
}

.tm-seg-own {
  background: var(--color-primary);
}

.tm-seg-other {
  background: var(--color-tm-rule);
}

.tm-seg-import {
  background: var(--color-outline);
}

.tm-legend {
  list-style: none;
  display: flex;
  flex-wrap: wrap;
  gap: calc(var(--space-unit) * 2);
  margin: calc(var(--space-unit) * 1) 0 0 0;
  padding: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.tm-legend-item {
  display: flex;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
}

.tm-swatch {
  display: inline-block;
  align-self: center;
  width: calc(var(--space-unit) * 1);
  height: calc(var(--space-unit) * 1);
}

.tm-box {
  margin: 0 0 var(--space-panel-block) 0;
  padding: calc(var(--space-unit) * 1) var(--space-panel-inline) calc(var(--space-unit) * 1) 12px; /* aura-allow-spacing: left border sits inside the 14px inset */
  border-left: 2px solid var(--color-primary);
  background: var(--color-surface-accent);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.tm-box-warn {
  border-left-color: var(--color-tm-rule);
  background: var(--color-surface-tm);
  color: var(--color-tm-text);
}

.tm-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: calc(var(--space-unit) * 2);
  margin-bottom: var(--space-unit);
}

.tm-sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: -1px; /* aura-allow-spacing: geometric size of the sr-only hiding technique, not a grid gap */
  padding: 0;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}

.tm-pill {
  position: relative;
}

.tm-seg {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  margin: 0;
  padding: 0;
  border: none;
}

.tm-seg > .tm-field-label {
  margin-bottom: calc(var(--space-unit) * 1);
}

.tm-field-search {
  flex: 2;
  min-width: 196px;
}

.tm-field {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  flex: 1;
  min-width: 133px;
}

.tm-field-label {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.tm-empty {
  margin: 0;
  font-family: var(--face-ui-md-wrap);
  font-size: var(--font-ui-md-wrap);
  line-height: var(--leading-ui-md-wrap);
  color: var(--color-on-surface-variant);
}

.tm-error {
  color: var(--color-error);
}

.tm-list {
  list-style: none;
  margin: 0 0 var(--space-panel-block) 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  border: 1px solid var(--color-outline);
}

.tm-list:focus-visible {
  outline: none; /* aura-allow-outline-none: the focused row carries the 2px primary bar, no frame around the whole table */
}

.tm-list-head,
.tm-row {
  display: grid;
  grid-template-columns: 1fr 1fr 147px 98px;
  gap: var(--space-panel-inline);
  padding: calc(var(--space-unit) * 1) var(--space-panel-inline) 6px calc(var(--space-unit) * 4); /* aura-allow-spacing: bottom border sits inside the 7px inset */
  align-items: start;
}

.tm-list-head {
  border-left: 2px solid transparent;
  padding-top: calc(var(--space-unit) * 1);
  padding-bottom: 6px; /* aura-allow-spacing: 1px bottom border sits inside the 7px inset */
  border-bottom: 1px solid var(--color-outline);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.tm-group {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: calc(var(--space-unit) * 2);
  padding: calc(var(--space-unit) * 1) var(--space-panel-inline) calc(var(--space-unit) * 1) calc(var(--space-unit) * 4);
  background: var(--color-surface-tm);
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface);
}

.tm-row {
  position: relative;
  border-left: 2px solid transparent;
  border-bottom: 1px solid var(--color-outline);
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface);
}

.tm-row::before {
  content: '';
  position: absolute;
  left: var(--space-panel-inline);
  top: calc(var(--space-unit) * 1);
  bottom: calc(var(--space-unit) * 1);
  width: 2px;
  background: var(--color-primary);
}

.tm-row-other::before {
  background: var(--color-tm-rule);
}

.tm-row-import::before {
  background: var(--color-outline);
}

.tm-row:last-child {
  border-bottom: none;
}

.tm-row-current {
  background: var(--color-surface-accent);
  border-left-color: var(--color-primary);
}

.tm-row-delete-pending {
  border-color: var(--color-error);
}

.tm-badge-delete-pending {
  color: var(--color-error);
}

.tm-cell {
  min-width: 0;
  overflow-wrap: anywhere;
}

.tm-same-source {
  color: var(--color-on-surface-variant);
}

.tm-meta {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.tm-meta-line {
  display: flex;
  flex-wrap: wrap;
  gap: calc(var(--space-unit) * 1);
}

.tm-origin {
  font-weight: var(--weight-ui-md-strong);
}

.tm-origin-own {
  color: var(--color-primary);
}

.tm-origin-other {
  color: var(--color-tm-text);
}

.tm-origin-import {
  color: var(--color-on-surface-variant);
}

.tm-row-acts {
  align-items: flex-start;
}

.tm-row-acts .tm-act-danger {
  color: var(--color-error);
}

.tm-row-acts form {
  display: contents;
}

.tm-source {
  font-weight: var(--weight-ui-md-strong);
}

.tm-target {
  flex: 1;
  min-width: 133px;
  color: var(--color-on-surface);
}

.tm-badge {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
  padding: 0 calc(var(--space-unit) * 1);
}

.tm-date {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.tm-edit-form {
  display: flex;
  flex-wrap: wrap;
  gap: calc(var(--space-unit) * 2);
  align-items: flex-end;
  margin-bottom: var(--space-panel-block);
  padding: 13px; /* aura-allow-spacing: 1px border sits inside the 14px inset */
  border: 1px solid var(--color-outline);
  background: var(--color-background);
}

.tm-edit-actions {
  display: flex;
  gap: calc(var(--space-unit) * 1);
}

.tm-actions {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-unit);
}

.tm-exchange {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  margin-top: var(--space-panel-block);
  padding-top: 13px; /* aura-allow-spacing: 1px top border sits inside the 14px inset */
  border-top: 1px solid var(--color-outline);
}

.tm-exchange-tier {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 2);
  margin: 0;
  padding: 0;
  border: none;
}

.tm-exchange-actions {
  display: flex;
  gap: calc(var(--space-unit) * 1);
}

.tm-hint {
  align-self: center;
  margin-left: auto;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.tm-sub {
  margin: 0;
  font-family: var(--face-ui-md-strong);
  font-size: var(--font-ui-md);
  font-weight: var(--weight-ui-md-strong);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface);
}

.tm-policy {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  margin-top: var(--space-panel-block);
  padding-top: 13px; /* aura-allow-spacing: 1px top border sits inside the 14px inset */
  border-top: 1px solid var(--color-outline);
}

.tm-policy-row {
  display: flex;
  gap: calc(var(--space-unit) * 1);
}

.tm-switch-state {
  margin-left: calc(var(--space-unit) * 1);
}

.tm-mono {
  margin: 0;
  padding: 6px 13px; /* aura-allow-spacing: 1px border sits inside the inset */
  overflow-x: auto;
  overflow-y: hidden;
  border: 1px solid var(--color-outline);
  background: var(--color-background);
  font-family: var(--face-ui-mono);
  font-size: var(--font-ui-mono);
  line-height: var(--leading-ui-mono);
  color: var(--color-on-surface-variant);
}
</style>
