<script setup lang="ts">
import { computed, nextTick, useTemplateRef, watch } from 'vue'
import { t, tError } from './i18n'
import LookupRecord from './panels/LookupRecord.vue'
import { enabledSourceCount } from './panels/dictSourcesState'
import { sensesOfGroup } from './panels/lookupView'
import type { QuickRow } from './config/dict'
import type { QuickLookup } from './quickLookupState'

/** `idPrefix` separates the ids and test seams of two lists that can be on screen together. */
const props = defineProps<{ search: QuickLookup; idPrefix: string; idleHint?: string }>()

defineSlots<{ row(props: { row: QuickRow; index: number; id: string; current: boolean }): unknown }>()

const {
  cursor,
  error,
  groups,
  previewBody,
  previewError,
  previewHeadword,
  previewPending,
  previewResponse,
  queryTruncated,
  rows,
  skipped,
  status,
} = props.search

const root = useTemplateRef<HTMLElement>('root')

const errorText = computed(() => (error.value === null ? null : tError(error.value)))
const previewErrorText = computed(() => (previewError.value === null ? null : tError(previewError.value)))
const previewGroups = computed(() => previewResponse.value?.grouped.groups ?? [])
/** First row index of each visible group in the flat cursor order. */
const groupStarts = computed(() => {
  let start = 0
  return groups.value.map((group) => {
    const at = start
    start += group.rows.length
    return at
  })
})

function optionId(index: number): string {
  return `${props.idPrefix}-option-${String(index)}`
}

function seam(name: string, value = ''): Record<string, string> {
  return { [`data-${props.idPrefix}-${name}`]: value }
}

watch(
  [cursor, rows],
  () => {
    void nextTick(() => {
      root.value?.querySelector(`#${optionId(cursor.value)}`)?.scrollIntoView({ block: 'nearest' })
    })
  },
  { immediate: true },
)
</script>

<template>
  <div ref="root" class="ql-body">
    <!-- aura-allow-text: result of t() passed in by the surface. -->
    <p v-if="status === 'idle'" class="ql-status" role="status">{{ idleHint }}</p>
    <p v-else-if="status === 'loading'" class="ql-status" role="status">{{ t('palette.lookup.loading') }}</p>
    <p v-else-if="status === 'error'" class="ql-status ql-status--error" role="alert" v-bind="seam('lookup-error')">
      {{ t('palette.lookup.error') }}
      <!-- aura-allow-text: result of tError() on the quick-lookup failure. -->
      <span>{{ errorText }}</span>
    </p>
    <p v-else-if="status === 'unavailable'" class="ql-status ql-status--error" role="alert">
      {{ t('palette.lookup.unavailable') }}
    </p>
    <p v-else-if="status === 'no_layers'" class="ql-status" role="status">{{ t('palette.lookup.no_layers') }}</p>
    <p v-else-if="status === 'no_results'" class="ql-status" role="status" v-bind="seam('lookup-empty')">
      {{ t('palette.lookup.no_results') }}
    </p>
    <p v-if="queryTruncated" class="ql-status" role="status">{{ t('palette.lookup.truncated') }}</p>
    <p v-if="skipped.length > 0" class="ql-status" role="status">{{ t('palette.lookup.skipped') }}</p>
    <div :id="`${idPrefix}-list`" class="ql-list" role="listbox" :aria-label="t('palette.lookup.mode_label')">
      <div
        v-for="(group, g) in groups"
        :key="group.id"
        class="ql-group"
        role="group"
        :aria-labelledby="`${idPrefix}-lookup-group-${group.id}`"
        v-bind="seam('lookup-group', group.id)"
      >
        <h3 :id="`${idPrefix}-lookup-group-${group.id}`" class="ql-group-title">{{ t(`palette.lookup.group_${group.id}`) }}</h3>
        <p v-if="group.status === 'outdated_dictionary'" class="ql-status" role="status">{{ t('palette.lookup.group_outdated') }}</p>
        <p v-else-if="group.status === 'error'" class="ql-status ql-status--error" role="alert">
          {{ t('palette.lookup.group_error') }}
          <!-- aura-allow-text: result of tError() on the group failure. -->
          <span>{{ group.error === null ? '' : tError(group.error) }}</span>
        </p>
        <p v-if="group.incomplete" class="ql-status" role="status">{{ t('palette.lookup.group_incomplete') }}</p>
        <template v-for="(row, i) in group.rows" :key="`${group.id}:${String(i)}`">
          <slot
            :id="optionId(groupStarts[g] + i)"
            name="row"
            :row="row"
            :index="groupStarts[g] + i"
            :current="groupStarts[g] + i === cursor"
          />
        </template>
        <p v-if="group.has_more" class="ql-status" role="status">{{ t('palette.lookup.group_more') }}</p>
      </div>
    </div>
    <section
      v-if="previewHeadword !== null"
      class="ql-preview"
      :aria-label="t('palette.lookup.preview_label')"
      v-bind="seam('preview')"
    >
      <p v-if="previewBody === 'waiting' && previewPending" class="ql-status" role="status">
        {{ t('palette.lookup.preview_loading') }}
      </p>
      <p v-else-if="previewBody === 'waiting'" class="ql-status ql-status--error" role="alert">
        {{ t('palette.lookup.unavailable') }}
      </p>
      <p v-else-if="previewBody === 'error'" class="ql-status ql-status--error" role="alert">
        {{ t('panel.lookup.lookup_failed') }}
        <!-- aura-allow-text: result of tError() on the preview failure. -->
        <span>{{ previewErrorText }}</span>
      </p>
      <p v-else-if="previewBody === 'no_layers'" class="ql-status">{{ t('panel.lookup.no_layers') }}</p>
      <p v-else-if="previewBody === 'too_short'" class="ql-status">{{ t('panel.lookup.query_too_short') }}</p>
      <p v-else-if="previewBody === 'all_sources_off'" class="ql-status">{{ t('panel.lookup.all_sources_off') }}</p>
      <template v-else-if="previewBody === 'not_found'">
        <!-- aura-allow-text: not-found title — the headword is DATA passed to t(). -->
        <p class="ql-status">{{ t('panel.lookup.not_found', { query: previewHeadword }) }}</p>
        <p class="ql-status">{{ t('panel.lookup.not_found_checked', { n: String(enabledSourceCount) }) }}</p>
      </template>
      <template v-else-if="previewBody === 'results'">
        <LookupRecord
          v-for="group in previewGroups"
          :key="`${group.layer}:${group.source.code}`"
          :group="group"
          :senses="sensesOfGroup(group, previewResponse?.senses_by_layer ?? {})"
          :senses-failed="(previewResponse?.senses_failed ?? []).includes(group.layer)"
          no-pin
        />
      </template>
    </section>
  </div>
</template>

<style scoped>
.ql-body {
  display: flex;
  flex-direction: column;
  min-height: 0;
  overflow: hidden;
}

.ql-list {
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
}

.ql-group {
  padding-top: calc(var(--space-unit) * 1);
}

.ql-group-title {
  display: flex;
  align-items: center;
  height: 28px;
  margin: 0;
  padding: 0 calc(var(--space-unit) * 2);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  font-weight: var(--weight-ui-md-strong);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.ql-preview {
  flex: 0 1 auto;
  max-height: var(--quick-lookup-preview-max, 24vh);
  overflow-y: auto;
  margin-top: calc(var(--space-unit) * 1);
  padding: 0 calc(var(--space-unit) * 2) calc(var(--space-unit) * 1);
  border-top: 1px solid var(--color-outline-faint);
}

.ql-status {
  margin: 0;
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 2) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.ql-status--error {
  color: var(--color-error);
}
</style>
