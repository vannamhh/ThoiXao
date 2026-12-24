<script setup lang="ts">
import { nextTick, useTemplateRef, watch } from 'vue'
import { t, tError } from './i18n'
import { dispatch } from './commands'
import { focusReturnTargetOnOpen } from './commands/focus'
import { useSelectionSurface } from './panels/selectionContract'
import {
  chapterSplitBusy,
  chapterSplitCanConfirm,
  chapterSplitChapter,
  chapterSplitFailure,
  chapterSplitLoadStatus,
  chapterSplitOverlayIsOpen,
  chapterSplitPickedId,
  chapterSplitSentences,
  pickChapterSplitSentence,
} from './chapterSplitState'
import { chapterTitleLabel } from './modes/libraryChapterLabels'
import { trapTab } from './commands/focusTrap'

let returnFocusTo: HTMLElement | null = null

const panel = useTemplateRef<HTMLElement>('panel')
useSelectionSurface(panel, 'display')

watch(chapterSplitOverlayIsOpen, (open) => {
  if (open) {
    returnFocusTo = focusReturnTargetOnOpen('[data-library-chapter-split-open]')
    void nextTick(() => panel.value?.focus())
    return
  }
  const back = returnFocusTo
  returnFocusTo = null
  if (back !== null && back.isConnected && !(back instanceof HTMLButtonElement && back.disabled)) {
    back.focus()
    return
  }
  const list = document.querySelector<HTMLElement>('[data-library-chapters-list]')
  if (list !== null) {
    list.focus()
    return
  }
  console.warn('[chapter-split] focus-return target is gone; focus falls back to body.')
})

</script>

<template>
  <div
    v-if="chapterSplitOverlayIsOpen"
    class="cs-scrim ui-overlay-scrim"
    data-library-chapter-split-overlay
    @mousedown.self.prevent
    @keydown.esc="dispatch('library.chapter_split.close')"
    @keydown.tab="trapTab($event, panel)"
  >
    <section ref="panel" class="cs-panel ui-overlay" tabindex="-1" role="dialog" aria-modal="true" aria-labelledby="cs-title">
      <div class="cs-top ui-overlay__head">
      <header class="cs-head">
        <h2 id="cs-title" class="cs-title">
          <!-- aura-allow-text: ghép từ t() với dữ liệu Chương. -->
          {{
            chapterSplitChapter === null
              ? ''
              : t('library.chapter_split.title', { name: chapterTitleLabel(chapterSplitChapter) })
          }}
        </h2>
        <button type="button" class="cs-close ui-btn ui-btn--quiet" data-library-chapter-split-close @click="dispatch('library.chapter_split.close')">
          {{ t('command.library.chapter_split.close') }}
        </button>
      </header>
      </div>

      <div class="cs-scroll ui-overlay__body">
      <p v-if="chapterSplitLoadStatus === 'loading'" class="cs-note" role="status">{{ t('library.chapter_split.loading') }}</p>
      <p v-else-if="chapterSplitLoadStatus === 'failed'" class="cs-error" role="alert">{{ t('library.chapter_split.load_failed') }}</p>
      <template v-else>
        <p class="cs-note">{{ t('library.chapter_split.intro') }}</p>
        <p class="cs-note">{{ t('library.chapter_split.first_note') }}</p>
        <ul class="cs-list" data-library-chapter-split-list>
          <li v-for="(sentence, index) in chapterSplitSentences" :key="sentence.id" class="cs-row">
            <label class="cs-label ui-check">
              <input
                type="radio"
                name="chapter-split-at"
                :value="sentence.id"
                :checked="chapterSplitPickedId === sentence.id"
                :disabled="index === 0 || chapterSplitBusy"
                :data-library-chapter-split-sentence="sentence.id"
                @change="pickChapterSplitSentence(sentence.id)"
              />
              <!-- aura-allow-text: số thứ tự câu là số đếm (dữ liệu). -->
              <span class="cs-ord">{{ index + 1 }}</span>
              <!-- aura-allow-text: câu nguồn là dữ liệu người dùng. -->
              <span class="cs-text">{{ sentence.source_text }}</span>
            </label>
          </li>
        </ul>
      </template>
      </div>

      <div v-if="chapterSplitLoadStatus === 'loaded'" class="cs-bottom ui-overlay__foot">
      <!-- aura-allow-text: mọi nhánh đều qua t()/tError(). -->
      <p class="cs-error" role="alert">
        {{
          chapterSplitFailure === null
            ? ''
            : chapterSplitFailure.error !== null
              ? tError(chapterSplitFailure.error)
              : chapterSplitFailure.notice === 'flush-failed'
                ? t('mode.library.chapter_reorg_flush_failed')
                : t('library.chapter_split.refused')
        }}
      </p>

      <div class="cs-actions">
        <button
          type="button"
          class="cs-act cs-act-primary ui-btn ui-btn--lg ui-btn--primary"
          data-library-chapter-split-confirm
          :disabled="chapterSplitLoadStatus !== 'loaded' || !chapterSplitCanConfirm()"
          @click="dispatch('library.chapter_split.confirm')"
        >
          {{ t('command.library.chapter_split.confirm') }}
        </button>
      </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.cs-scrim {
  z-index: 10; /* aura-allow-z-index: above the shell like the other overlays. */
}

.cs-bottom {
  flex-direction: column;
  align-items: stretch;
  gap: calc(var(--space-unit) * 1);
}

.cs-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: var(--space-panel-inline);
  padding: calc(var(--space-unit) * 1) 0;
}

.cs-title {
  margin: 0;
  font-family: var(--face-read-title);
  font-size: var(--font-read-title);
  font-weight: var(--weight-read-title);
  line-height: var(--leading-read-title);
  color: var(--color-on-surface);
}

.cs-note {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.cs-list {
  list-style: none;
  margin: 0 0 var(--space-panel-block) 0;
  padding: 0;
  border: 1px solid var(--color-outline);
}

.cs-row {
  border-bottom: 1px solid var(--color-outline);
}

.cs-label::before {
  margin-right: calc(var(--space-unit) * -2);
}

.cs-label {
  display: flex;
  align-items: baseline;
  gap: calc(var(--space-unit) * 2);
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 1) 6px; /* aura-allow-spacing: the row's 1px bottom border sits inside the 7px inset */
}

.cs-ord {
  min-width: calc(var(--space-unit) * 5);
  color: var(--color-on-surface-variant);
}

.cs-text {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.cs-error {
  min-height: 21px;
  margin: 0;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  line-height: var(--leading-ui-md);
  color: var(--color-error);
}

.cs-actions {
  display: flex;
  justify-content: flex-end;
}

</style>
