<script setup lang="ts">
import { useTemplateRef, watch } from 'vue'
import { t } from '../i18n'

const props = defineProps<{
  titleId: string
  label: string
  value: string
  action: string
  /** Something in the row needs attention: it opens and cannot be collapsed. */
  forced: boolean
  invalid?: boolean
  shortcut?: string
}>()

const open = defineModel<boolean>('open', { required: true })
const root = useTemplateRef<HTMLDetailsElement>('root')

// Stays open once the cause is gone: collapsing by itself would hide the field being edited.
watch(
  () => props.forced,
  (forced) => {
    if (forced) open.value = true
  },
  { immediate: true },
)

function onToggle(): void {
  const el = root.value
  if (el === null) return
  if (props.forced && !el.open) {
    el.open = true
    return
  }
  open.value = el.open
}

function focus(): void {
  root.value?.scrollIntoView({ block: 'nearest' })
  root.value?.querySelector('summary')?.focus()
}

defineExpose({ focus })
</script>

<template>
  <details
    ref="root"
    class="ip-row"
    :class="{ 'ip-row--forced': forced }"
    :open="open"
    :aria-labelledby="titleId"
    @toggle="onToggle"
  >
    <summary class="ip-row-head" :tabindex="forced ? -1 : undefined">
      <!-- aura-allow-text: the caller passes the output of t(). -->
      <span :id="titleId" class="ip-row-label">{{ label }}</span>
      <!-- aura-allow-text: the caller passes the output of t() or user data. -->
      <span class="ip-row-value" :class="{ 'ip-row-value--invalid': invalid }" :title="value">{{ value }}</span>
      <span v-if="!forced" class="ip-row-action">
        <!-- aura-allow-text: both branches are the output of t(). -->
        {{ open ? t('mode.library.preview.row_close') : action }}
        <!-- aura-allow-text: key name from `shortcutDisplayFor`. -->
        <kbd v-if="shortcut !== undefined && !open" class="ui-kbd" aria-hidden="true">{{ shortcut }}</kbd>
      </span>
    </summary>
    <div class="ip-row-body">
      <slot />
    </div>
  </details>
</template>

<style scoped>
.ip-row {
  margin: 0 calc(var(--space-unit) * -1);
  border-radius: var(--radius-default);
}

.ip-row-head:focus-visible {
  outline: 2px solid var(--color-primary);
  outline-offset: 1px;
}

.ip-row-head {
  display: grid;
  grid-template-columns: 98px minmax(0, 1fr) auto;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
  padding: calc(var(--space-unit) * 1);
  border-radius: var(--radius-default);
  list-style: none;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface-variant);
  cursor: pointer;
}

.ip-row-head::-webkit-details-marker {
  display: none;
}

.ip-row-head:hover {
  background: var(--color-surface-sunken);
}

.ip-row--forced > .ip-row-head {
  pointer-events: none;
}

.ip-row-value {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--color-on-surface);
}

.ip-row-value--invalid {
  color: var(--color-error);
}

.ip-row-action {
  display: inline-flex;
  align-items: baseline;
  gap: calc(var(--space-unit) * 1);
}

.ip-row-body {
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 1) calc(var(--space-unit) * 2);
}
</style>
