<script setup lang="ts">
import { computed, nextTick, useTemplateRef, watch } from 'vue'
import { t } from './i18n'
import QuickLookupResults from './QuickLookupResults.vue'
import QuickLookupRow from './QuickLookupRow.vue'
import { dispatch } from './commands'
import { focusReturnTargetOnOpen } from './commands/focus'
import {
  aimPaletteItem,
  paletteCommandItems,
  paletteCursor,
  paletteIsOpen,
  paletteIsSearching,
  paletteItems,
  paletteQuery,
  paletteWorkItems,
  paletteWorksAreFiltered,
  paletteWorksErrorText,
  paletteWorksState,
  exitPaletteLookupMode,
  setPaletteQuery,
} from './paletteState'
import { paletteLookup, paletteLookupActive, paletteLookupCursor, paletteLookupRows } from './paletteLookupState'
import { libraryWorksMatched, libraryWorksTotal } from './modes/libraryWorks'
import { trapTab } from './commands/focusTrap'

const panel = useTemplateRef<HTMLElement>('panel')
const input = useTemplateRef<HTMLInputElement>('input')

let returnFocusTo: HTMLElement | null = null

watch(paletteIsOpen, (open) => {
  if (open) {
    returnFocusTo = focusReturnTargetOnOpen('[data-palette-open]')
    void nextTick(() => input.value?.focus())
    return
  }

  const back = returnFocusTo
  returnFocusTo = null
  if (back !== null && back.isConnected) {
    back.focus()
    return
  }
  document.querySelector<HTMLElement>('[data-palette-open]')?.focus()
})

watch(paletteLookupActive, () => {
  void nextTick(() => input.value?.focus())
})

const activeId = computed(() => {
  if (paletteLookupActive.value) return paletteLookupRows.value.length === 0 ? undefined : optionId(paletteLookupCursor.value)
  return paletteItems.value.length === 0 ? undefined : optionId(paletteCursor.value)
})
const noResults = computed(
  () =>
    !paletteLookupActive.value &&
    paletteItems.value.length === 0 &&
    (!paletteIsSearching.value || paletteWorksState.value === 'ready'),
)
const worksNotice = computed(() => {
  if (!paletteIsSearching.value) return null
  if (paletteWorksState.value === 'ready') return paletteWorksAreFiltered.value ? 'filtered' : null
  return paletteWorksState.value
})
const bodyShown = computed(
  () => paletteLookupActive.value || paletteItems.value.length > 0 || worksNotice.value !== null || noResults.value,
)

function optionId(index: number): string {
  return `palette-option-${String(index)}`
}

function onInputKeydown(event: KeyboardEvent): void {
  if (event.isComposing) return
  if (event.key === 'Backspace' && paletteLookupActive.value && paletteQuery.value === '') {
    event.preventDefault()
    exitPaletteLookupMode()
    return
  }
  if (event.key === 'ArrowDown') {
    event.preventDefault()
    dispatch('palette.select_next')
  } else if (event.key === 'ArrowUp') {
    event.preventDefault()
    dispatch('palette.select_prev')
  } else if (event.key === 'Enter') {
    event.preventDefault()
    dispatch('palette.run_selected')
  }
}

function onInput(event: Event): void {
  const el = event.target
  if (!(el instanceof HTMLInputElement)) return
  setPaletteQuery(el.value, event instanceof InputEvent && event.isComposing)
  // The `/` that switched the mode is not part of the text, but the query may not have changed to re-render it.
  if (el.value !== paletteQuery.value) el.value = paletteQuery.value
}

function onCompositionEnd(event: CompositionEvent): void {
  if (event.target instanceof HTMLInputElement) setPaletteQuery(event.target.value)
}

function tabStops(root: HTMLElement): HTMLElement[] {
  return Array.from(root.querySelectorAll<HTMLElement>('input:not([disabled])'))
}
</script>

<template>
  <div
    v-if="paletteIsOpen"
    class="pal-scrim"
    @mousedown.self.prevent
    @click.self="dispatch('palette.close')"
    @keydown.esc="dispatch('palette.close')"
    @keydown.tab="trapTab($event, panel, tabStops)"
  >
    <section ref="panel" class="pal-panel" tabindex="-1" role="dialog" aria-modal="true" :aria-label="t('palette.title')">
      <div class="pal-search">
        <span v-if="paletteLookupActive" class="pal-mode" data-palette-mode="lookup">{{ t('palette.lookup.mode_label') }}</span>
        <input
          ref="input"
          class="ui-field ui-field--lg ui-field--full"
          type="text"
          role="combobox"
          aria-controls="palette-list"
          :aria-expanded="paletteLookupActive ? paletteLookupRows.length > 0 : paletteItems.length > 0"
          aria-autocomplete="list"
          :aria-activedescendant="activeId"
          :aria-label="t(paletteLookupActive ? 'palette.lookup.input_label' : 'palette.input_label')"
          :placeholder="t(paletteLookupActive ? 'palette.lookup.input_placeholder' : 'palette.input_placeholder')"
          :value="paletteQuery"
          autocomplete="off"
          @input="onInput($event)"
          @compositionend="onCompositionEnd($event)"
          @keydown="onInputKeydown($event)"
        />
        <button
          v-if="!paletteLookupActive"
          type="button"
          class="ui-btn ui-btn--quiet"
          data-palette-lookup-button
          @mousedown.prevent
          @click="dispatch('palette.lookup_mode')"
        >
          {{ t('palette.lookup.mode_button') }}
        </button>
      </div>
      <QuickLookupResults
        v-if="paletteLookupActive"
        class="pal-body--shown"
        data-palette-lookup-body
        id-prefix="palette"
        :search="paletteLookup"
        :idle-hint="t('palette.lookup.hint')"
      >
        <template #row="{ row, index, id, current }">
          <QuickLookupRow
            :id="id"
            :row="row"
            :current="current"
            data-palette-kind="lookup"
            @mousedown.prevent="aimPaletteItem(index)"
            @click="dispatch('palette.run_selected')"
          />
        </template>
      </QuickLookupResults>
      <div v-else class="pal-body" :class="{ 'pal-body--shown': bodyShown }">
        <p v-if="worksNotice === 'loading'" class="pal-status" role="status">{{ t('palette.works_loading') }}</p>
        <p v-else-if="worksNotice === 'error'" class="pal-status pal-status--error" role="alert">
          {{ t('palette.works_error') }}
          <!-- aura-allow-text: result of tError() on the Library load failure. -->
          <span>{{ paletteWorksErrorText }}</span>
        </p>
        <p v-else-if="worksNotice === 'filtered'" class="pal-status" role="status">
          {{ t('palette.works_filtered', { matched_count: String(libraryWorksMatched), total_count: String(libraryWorksTotal) }) }}
        </p>
        <div id="palette-list" class="pal-list" role="listbox" :aria-label="t('palette.title')">
          <div v-if="paletteWorkItems.length > 0" class="pal-group" role="group" aria-labelledby="palette-group-works">
            <h3 id="palette-group-works" class="pal-group-title">{{ t('palette.group_works') }}</h3>
            <div
              v-for="(item, i) in paletteWorkItems"
              :id="optionId(i)"
              :key="item.key"
              class="ui-menu-item pal-option"
              :class="{ 'pal-option-current': i === paletteCursor }"
              role="option"
              :aria-selected="i === paletteCursor"
              data-palette-kind="work"
              @mousedown.prevent="aimPaletteItem(i)"
              @click="dispatch('palette.run_selected')"
            >
              <!-- aura-allow-text: Work name typed by the user. -->
              <span class="pal-label">{{ item.label }}</span>
              <span v-if="item.kind === 'work' && item.doneCount !== null" class="pal-hint">{{
                t('palette.work_progress', { done_count: String(item.doneCount), chapter_count: String(item.chapterCount) })
              }}</span>
            </div>
          </div>
          <div v-if="paletteCommandItems.length > 0" class="pal-group" role="group" aria-labelledby="palette-group-commands">
            <h3 id="palette-group-commands" class="pal-group-title">{{ t('palette.group_commands') }}</h3>
            <div
              v-for="(item, i) in paletteCommandItems"
              :id="optionId(paletteWorkItems.length + i)"
              :key="item.key"
              class="ui-menu-item pal-option"
              :class="{ 'pal-option-current': paletteWorkItems.length + i === paletteCursor }"
              role="option"
              :aria-selected="paletteWorkItems.length + i === paletteCursor"
              data-palette-kind="command"
              @mousedown.prevent="aimPaletteItem(paletteWorkItems.length + i)"
              @click="dispatch('palette.run_selected')"
            >
              <!-- aura-allow-text: label already resolved through t(). -->
              <span class="pal-label">{{ item.label }}</span>
              <!-- aura-allow-text: chord already formatted for the platform by formatChord. -->
              <span v-if="item.kind === 'command'" class="pal-hint">{{ item.chords.join(' · ') }}</span>
            </div>
          </div>
        </div>
        <p v-if="noResults" class="pal-status" role="status">{{ t('palette.no_results') }}</p>
      </div>
    </section>
  </div>
</template>

<style scoped>
.pal-scrim {
  position: fixed;
  inset: 0;
  /* aura-allow-z-index: dockview gives each panel group its own stacking context, so DOM order alone cannot put this above the grid. */
  z-index: 10;
  display: flex;
  justify-content: center;
  align-items: flex-start;
  padding: calc(var(--space-unit) * 16) var(--space-panel-inline) var(--space-panel-inline);
  backdrop-filter: brightness(0.82);
}

.pal-panel {
  display: flex;
  flex-direction: column;
  width: min(637px, 100%);
  max-height: 60vh;
  overflow: hidden;
  border-radius: var(--radius-default);
  background: var(--color-surface);
  color: var(--color-on-surface);
  box-shadow: var(--shadow-popover);
}

.pal-panel:focus-visible {
  outline: 1px solid var(--color-primary);
}

.pal-search {
  flex: none;
  display: flex;
  align-items: center;
  gap: calc(var(--space-unit) * 1);
  padding: calc(var(--space-unit) * 1);
}

.pal-search .ui-field {
  flex: 1 1 0;
  min-width: 0;
}

.pal-mode {
  flex: none;
  padding: 0 calc(var(--space-unit) * 1);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  font-weight: var(--weight-ui-md-strong);
  line-height: var(--leading-ui-sm);
  color: var(--color-primary);
}

.pal-body {
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.pal-body--shown {
  padding-bottom: calc(var(--space-unit) * 1);
  border-top: 1px solid var(--color-outline-faint);
}

.pal-list {
  min-height: 0;
  overflow-y: auto;
}

.pal-group {
  padding-top: calc(var(--space-unit) * 1);
}

.pal-group-title {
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

.pal-option {
  justify-content: space-between;
}

.pal-option-current {
  background: var(--color-outline);
}

.pal-label {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.pal-hint {
  flex: none;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.pal-status {
  margin: 0;
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 2) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.pal-status--error {
  color: var(--color-error);
}
</style>
