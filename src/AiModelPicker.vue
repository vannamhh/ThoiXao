<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { t, tError } from './i18n'
import { aiModelLists } from './aiModelListState'
import type { AiModelListScope } from './aiModelListState'
import type { AiListedModel } from './config/aiconfig'

const props = defineProps<{
  scope: AiModelListScope
  savedModel: string
  disabled: boolean
}>()
const emit = defineEmits<{ pick: [id: string]; reload: [] }>()

function onPick(id: string): void {
  emit('pick', id)
}
function onReload(): void {
  emit('reload')
}

const entry = computed(() => aiModelLists.value[props.scope])
const listed = computed(() => entry.value.listed)
const loading = computed(() => entry.value.status === 'loading')

const MAX_ROWS = 10
const filterText = ref('')

function onFilterInput(event: Event): void {
  if (event.target instanceof HTMLInputElement) filterText.value = event.target.value
}

watch([() => props.scope, () => listed.value === null], () => {
  filterText.value = ''
})

const filterWords = computed(() => filterText.value.toLowerCase().split(/\s+/).filter((word) => word !== ''))
const matched = computed(() =>
  (listed.value?.models ?? []).filter((model) => {
    const id = model.id.toLowerCase()
    return filterWords.value.every((word) => id.includes(word))
  }),
)
const shown = computed(() => matched.value.slice(0, MAX_ROWS))
const filterVisible = computed(() => (listed.value?.models.length ?? 0) > MAX_ROWS || filterText.value !== '')

function usd(value: number): string {
  const text = value.toFixed(4).replace(/\.?0+$/, '')
  return text === '' || text === '0' ? '<0,0001' : text.replace('.', ',')
}

function hasPrice(model: AiListedModel): boolean {
  return (
    model.price_source !== null &&
    model.input_usd_per_million !== null &&
    model.output_usd_per_million !== null &&
    model.input_usd_per_million > 0 &&
    model.output_usd_per_million > 0
  )
}

function priceText(model: AiListedModel): string {
  if (!hasPrice(model)) return t('settings.ai_config.models_no_price')
  const base = t('settings.ai_config.models_price', {
    input: usd(model.input_usd_per_million ?? 0),
    output: usd(model.output_usd_per_million ?? 0),
  })
  if (model.price_source === 'bundled' && model.price_as_of !== null) {
    return `${base} ${t('settings.ai_config.models_price_bundled', { date: model.price_as_of })}`
  }
  return base
}

function pad(n: number): string {
  return String(n).padStart(2, '0')
}

const listedAtText = computed<string>(() => {
  const ms = listed.value?.listed_at ?? null
  if (ms === null) return ''
  const d = new Date(ms)
  return `${pad(d.getDate())}/${pad(d.getMonth() + 1)}/${d.getFullYear()} ${pad(d.getHours())}:${pad(d.getMinutes())}`
})

function readTime(ms: number | null): string {
  if (ms === null) return ''
  return new Date(ms).toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit' })
}

const sourceLine = computed<string>(() => {
  const value = listed.value
  if (value === null) return ''
  const host = value.price_host ?? ''
  switch (value.price_status) {
    case 'read':
      return t('settings.ai_config.models_source_read', { host, time: readTime(value.price_read_at) })
    case 'unreadable':
      return t('settings.ai_config.models_source_unreadable', { host })
    case 'network_error':
      return t('settings.ai_config.models_source_network', { host })
    case 'not_applicable':
      return value.models.some((m) => m.price_source === 'openrouter')
        ? t('settings.ai_config.models_source_openrouter')
        : ''
  }
})

const sourceIsWarning = computed(() => {
  const status = listed.value?.price_status
  return status === 'unreadable' || status === 'network_error'
})
</script>

<template>
  <div class="model-picker" :data-model-picker="scope">
    <form class="model-picker-reload" @submit.prevent="onReload()">
      <button type="submit" class="ui-btn ui-btn--quiet ui-btn--lg" data-model-reload :disabled="disabled || loading">
        {{ t(listed === null ? 'settings.ai_config.models_load' : 'settings.ai_config.models_update') }}
      </button>
    </form>
    <p v-if="loading" class="model-picker-note" role="status" data-model-list="loading">
      {{ t('settings.ai_config.models_loading') }}
    </p>
    <p v-else-if="entry.status === 'error' && entry.error !== null" class="model-picker-alert" role="alert" data-model-list="error">
      {{ tError(entry.error) }}
    </p>
    <p v-else-if="entry.status === 'not_configured'" class="model-picker-note" role="status" data-model-list="not_configured">
      {{ t('settings.ai_config.models_not_configured') }}
    </p>
    <template v-if="listed !== null">
      <p v-if="listedAtText !== ''" class="model-picker-note" role="status" data-model-listed-at>
        {{ t('settings.ai_config.models_listed_at', { time: listedAtText }) }}
      </p>
      <p v-if="listed.saved_model_listed === false && savedModel !== ''" class="model-picker-alert" role="status" data-model-saved-missing>
        {{ t('settings.ai_config.models_saved_missing', { model: savedModel }) }}
      </p>
      <p v-if="sourceLine !== ''" :class="sourceIsWarning ? 'model-picker-alert' : 'model-picker-note'" role="status" data-model-source>
        <!-- aura-allow-text: KẾT QUẢ của `t()` ở `sourceLine`. -->
        {{ sourceLine }}
      </p>
      <p v-if="listed.models.length === 0" class="model-picker-note" role="status" data-model-list="empty">
        {{ t('settings.ai_config.models_empty') }}
      </p>
      <template v-else-if="filterVisible">
        <input
          class="ui-field ui-field--lg"
          type="text"
          autocomplete="off"
          spellcheck="false"
          data-model-filter
          :placeholder="t('settings.ai_config.models_filter')"
          :aria-label="t('settings.ai_config.models_filter')"
          :value="filterText"
          @input="onFilterInput($event)"
        />
        <p v-if="matched.length === 0" class="model-picker-note" role="status" data-model-list="no_match">
          {{ t('settings.ai_config.models_no_match', { query: filterText.trim() }) }}
        </p>
        <p v-else class="model-picker-note" role="status" data-model-count>
          {{
            t(filterWords.length === 0 ? 'settings.ai_config.models_count' : 'settings.ai_config.models_count_matched', {
              shown: String(shown.length),
              total: String(matched.length),
            })
          }}
        </p>
      </template>
      <ul v-if="shown.length > 0" class="model-picker-list" data-model-list="listed">
        <li v-for="model in shown" :key="model.id" class="model-picker-row">
          <form @submit.prevent="onPick(model.id)">
            <button
              type="submit"
              class="model-picker-item ui-btn ui-btn--quiet"
              :data-model-id="model.id"
              :aria-pressed="model.id === savedModel"
              :disabled="disabled"
            >
              <!-- aura-allow-text: mã mô hình do nhà cung cấp trả, không phải chuỗi giao diện. -->
              <span class="model-picker-id">{{ model.id }}</span>
              <span v-if="model.recommended" class="model-picker-tag" data-model-recommended>
                {{ t('settings.ai_config.models_recommended') }}
              </span>
              <!-- aura-allow-text: KẾT QUẢ của `t()` ở `priceText`. -->
              <span class="model-picker-price" data-model-price>{{ priceText(model) }}</span>
            </button>
          </form>
        </li>
      </ul>
    </template>
  </div>
</template>

<style scoped>
.model-picker {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
}

.model-picker-reload {
  margin: 0;
}

.model-picker-note,
.model-picker-alert {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
}

.model-picker-alert {
  color: var(--color-error);
}

.model-picker-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
}

.model-picker-item {
  width: 100%;
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 2);
  text-align: left;
}

.model-picker-id {
  font-family: var(--face-ui-mono);
  font-size: var(--font-ui-mono);
}

.model-picker-tag {
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  color: var(--color-primary);
}

.model-picker-price {
  margin-left: auto;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
}
</style>
