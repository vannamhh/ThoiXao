<script setup lang="ts">
import { toneMarkedReading } from './panels/pinyin'
import type { QuickRow } from './config/dict'

defineProps<{ row: QuickRow; current: boolean }>()
</script>

<template>
  <div class="ui-menu-item ql-row" :class="{ 'ql-row-current': current }" role="option" :aria-selected="current">
    <!-- aura-allow-text: dictionary headword — DATA. -->
    <span class="ql-headword">{{ row.headword }}</span>
    <!-- aura-allow-text: reading — dictionary DATA, tone-marked by toneMarkedReading. -->
    <span v-if="row.reading !== null" class="ql-reading">{{ toneMarkedReading(row.reading) }}</span>
    <!-- aura-allow-text: first gloss — dictionary DATA. -->
    <span class="ql-gloss">{{ row.gloss ?? '' }}</span>
  </div>
</template>

<style scoped>
.ql-row {
  overflow: hidden;
  justify-content: space-between;
}

.ql-row-current {
  background: var(--color-outline);
}

.ql-headword {
  flex: none;
  font-weight: var(--weight-ui-md-strong);
}

.ql-reading {
  flex: none;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.ql-gloss {
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  text-align: end;
  color: var(--color-on-surface-variant);
}
</style>
