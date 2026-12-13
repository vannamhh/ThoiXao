<script setup lang="ts">
import { t } from '../i18n'
import type { BilingualRowWire } from '../config/project'
import { focusBilingualMismatchRow } from '../bilingualImportPreviewState'

defineProps<{
  rows: readonly BilingualRowWire[]
  disabled: boolean
}>()

function onFocusRow(rowNumber: number): void {
  focusBilingualMismatchRow(rowNumber)
}
</script>

<template>
  <div v-if="rows.length > 0" class="bir-rows" role="table">
    <div
      v-for="row in rows"
      :key="row.row_number"
      class="bir-row"
      :class="`bir-row--${row.status}`"
      role="row"
      data-bip-row
      :data-status="row.status"
      :data-row-number="row.row_number"
    >
      <div class="bir-head" role="cell">
        <span class="bir-location">
          {{
            t('mode.library.preview.bilingual_mismatch_location', {
              row: String(row.row_number),
              chapter: String(row.chapter_index + 1),
            })
          }}
        </span>
        <button
          v-if="row.status === 'mismatch'"
          type="button"
          class="bir-status bir-status--action"
          :disabled="disabled"
          :title="t('mode.library.preview.bilingual_row_focus')"
          @mousedown.left.prevent="onFocusRow(row.row_number)"
          @keydown.enter.prevent="onFocusRow(row.row_number)"
          @keydown.space.prevent="onFocusRow(row.row_number)"
        >
          {{ t('mode.library.preview.bilingual_row_status_mismatch') }}
        </button>
        <span v-else class="bir-status">
          {{ t(`mode.library.preview.bilingual_row_status_${row.status}`) }}
        </span>
      </div>
      <div class="bir-pairs" role="cell">
        <div v-for="(pair, index) in row.pairs" :key="index" class="bir-pair">
          <!-- aura-allow-text: DỮ LIỆU (câu nguồn thật từ Rust). -->
          <span class="bir-text" v-text="pair.source" />
          <!-- aura-allow-text: DỮ LIỆU (câu đích thật từ Rust). -->
          <span class="bir-text" v-text="pair.target === '' ? t('mode.library.preview.bilingual_empty_piece') : pair.target" />
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.bir-rows {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface);
}

.bir-row {
  display: grid;
  grid-template-columns: calc(var(--space-unit) * 22) minmax(0, 1fr);
  column-gap: calc(var(--space-unit) * 2);
  padding: calc(var(--space-unit) * 1) 0;
  border-top: 1px solid var(--color-outline);
}

.bir-head {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  min-width: 0;
}

.bir-location,
.bir-row--skipped .bir-text {
  color: var(--color-on-surface-variant);
}

.bir-status {
  appearance: none;
  border: none;
  background: none;
  padding: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.bir-row--mismatch .bir-status {
  color: var(--color-error);
}

.bir-status--action {
  cursor: pointer;
  border-bottom: 1px solid var(--color-error);
}

.bir-status--action:focus-visible {
  outline: none;
  border-bottom-color: var(--color-primary);
}

.bir-status--action:disabled {
  cursor: default;
}

.bir-pair {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  column-gap: calc(var(--space-unit) * 2);
}

.bir-text {
  min-width: 0;
  overflow-wrap: anywhere;
}
</style>
