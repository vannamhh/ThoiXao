<script setup lang="ts">
import { watch } from 'vue'
import { dispatch } from './commands'
import { t, tError } from './i18n'
import {
  quickAiAutoEnabled, quickAiAutoEligible, quickAiAutoSaving, quickAiAutoError,
  QUICK_AI_FIELDS, quickAiConfig, quickAiConfigDrafts, quickAiConfigLocked,
  quickAiConfigLoadError, quickAiConfigSaveError, quickAiConfigSaving,
  quickAiConfigKeyDraft, quickAiConfigKeyBusy, quickAiConfigKeyError,
  quickAiConfigTestStatus, quickAiConfigTestError, quickAiConfigTestModelCount,
  setQuickAiConfigDraft, setQuickAiConfigKeyDraft, discardQuickAiConfigKeyDraft, commitQuickAiConfigDrafts,
} from './quickAiConfigState'
import type { QuickAiConfigField } from './config/quickAiConfig'
import { keyStatusLine } from './config/keyProvider'
import type { KeyStatus } from './config/keyProvider'
import AiModelPicker from './AiModelPicker.vue'
import { AI_PROVIDERS } from './config/aiProviderPresets'
import type { AiProvider } from './config/aiProviderPresets'
import {
  cancelQuickAiPreset, confirmQuickAiPreset, pickQuickAiModel, quickAiPresetConfirm,
  reloadQuickAiModelList, selectQuickAiProvider,
} from './quickAiConfigState'

function providerIsOn(provider: AiProvider): boolean {
  return fieldValue('quick_provider').trim().toLowerCase() === provider
}
function onSelectProvider(provider: AiProvider): void {
  void selectQuickAiProvider(provider)
}
function onPickModel(id: string): void {
  void pickQuickAiModel(id)
}
function onReloadModels(): void {
  void reloadQuickAiModelList()
}
function onApplyPreset(): void {
  void confirmQuickAiPreset()
}
function onCancelPreset(): void {
  cancelQuickAiPreset()
}

function fieldValue(field: QuickAiConfigField): string {
  return quickAiConfigLocked.value ? quickAiConfig.value?.fields.find(entry => entry.field === field)?.value ?? '' : quickAiConfigDrafts.value[field]
}
function onInput(field: QuickAiConfigField, event: Event): void {
  if (event.target instanceof HTMLInputElement) setQuickAiConfigDraft(field, event.target.value)
}
function onKeyInput(event: Event): void {
  if (event.target instanceof HTMLInputElement) setQuickAiConfigKeyDraft(event.target.value)
}
function fieldLabel(field: QuickAiConfigField): string {
  switch (field) {
    case 'quick_provider': return 'settings.ai_config.field_provider'
    case 'quick_endpoint': return 'settings.ai_config.field_endpoint'
    case 'quick_model': return 'settings.ai_config.field_model'
  }
}
function keyStatus(): KeyStatus {
  const config = quickAiConfig.value
  const provider = config === null || config === undefined || config.source === 'main_global' ? '' : fieldValue('quick_provider')
  return keyStatusLine(config?.key_configured ?? null, config?.key_provider, provider, fieldValue('quick_endpoint'), t)
}
function configStatus(): string {
  switch (quickAiConfig.value?.source) {
    case 'main_global': return 'settings.quick_ai.fallback'
    case 'incomplete': return 'settings.quick_ai.incomplete'
    default: return 'settings.quick_ai.dedicated'
  }
}
watch(quickAiConfigLocked, (locked) => {
  if (locked) {
    discardQuickAiConfigKeyDraft()
    cancelQuickAiPreset()
  }
})
</script>

<template>
  <section class="quick-ai" data-quick-ai-section :aria-label="t('settings.quick_ai.title')">
    <h4>{{ t('settings.quick_ai.title') }}</h4>
    <p>{{ t('settings.quick_ai.shared') }}</p>
    <p v-if="quickAiConfigLocked" data-quick-ai-locked>{{ t('settings.quick_ai.locked') }}</p>
    <p v-if="quickAiConfigLoadError !== null" role="alert">{{ tError(quickAiConfigLoadError) }}</p>
    <fieldset :disabled="quickAiConfigLocked || quickAiConfigSaving" class="quick-ai-fields">
      <div class="quick-ai-provider" data-quick-ai-providers role="group" :aria-label="t(fieldLabel('quick_provider'))">
        <span>{{ t(fieldLabel('quick_provider')) }}</span>
        <div class="quick-ai-pills">
          <form v-for="provider in AI_PROVIDERS" :key="provider" class="quick-ai-pill-form" @submit.prevent="onSelectProvider(provider)">
            <button type="submit" class="ui-chip" :data-quick-ai-provider="provider" :aria-pressed="providerIsOn(provider)">{{ t(`settings.ai_config.provider_${provider}`) }}</button>
          </form>
        </div>
      </div>
      <label v-for="field in QUICK_AI_FIELDS.filter(f => f !== 'quick_provider')" :key="field">
        <span>{{ t(fieldLabel(field)) }}</span>
        <input class="ui-field" type="text" :data-quick-ai-field="field" :value="fieldValue(field)" @input="onInput(field, $event)" @blur="commitQuickAiConfigDrafts()" />
      </label>
    </fieldset>
    <div v-if="quickAiPresetConfirm !== null" class="quick-ai-confirm" role="alertdialog" aria-labelledby="quick-ai-confirm-title" data-quick-ai-preset-confirm :data-quick-ai-preset-provider="quickAiPresetConfirm.provider">
      <p id="quick-ai-confirm-title">{{ t('settings.quick_ai.preset_confirm_title', { provider: t(`settings.ai_config.provider_${quickAiPresetConfirm.provider}`) }) }}</p>
      <p>{{ t('settings.quick_ai.preset_confirm_body') }}</p>
      <ul>
        <li v-for="change in quickAiPresetConfirm.changes" :key="change.field" :data-quick-ai-preset-change="change.field">{{ t(`settings.quick_ai.preset_confirm_${change.field}`, { old: change.oldValue, new: change.newValue }) }}</li>
      </ul>
      <div class="quick-ai-actions">
        <form @submit.prevent="onApplyPreset()">
          <button type="submit" class="ui-btn ui-btn--lg" data-quick-ai-preset-apply>{{ t('settings.quick_ai.preset_apply') }}</button>
        </form>
        <form @submit.prevent="onCancelPreset()">
          <button type="submit" class="ui-btn ui-btn--quiet ui-btn--lg" data-quick-ai-preset-cancel>{{ t('settings.quick_ai.preset_cancel') }}</button>
        </form>
      </div>
    </div>
    <AiModelPicker scope="quick" :saved-model="quickAiConfig?.fields.find(entry => entry.field === 'quick_model')?.value ?? ''" :disabled="quickAiConfigLocked || quickAiConfigSaving" @pick="onPickModel" @reload="onReloadModels" />
    <p v-if="quickAiConfigSaveError !== null" role="alert">{{ tError(quickAiConfigSaveError) }}</p>
    <label class="quick-ai-key">
      <span>{{ t('settings.ai_config.key_label') }}</span>
      <input class="ui-field" type="password" autocomplete="new-password" :value="quickAiConfigKeyDraft" :disabled="quickAiConfigLocked || quickAiConfigKeyBusy" data-quick-ai-key @input="onKeyInput" />
    </label>
    <p data-quick-ai-key-status>{{ t(keyStatus().key, keyStatus().params) }}</p>
    <p v-if="quickAiConfigKeyError !== null" role="alert">{{ tError(quickAiConfigKeyError) }}</p>
    <div class="quick-ai-actions">
      <button class="ui-btn ui-btn--lg" type="button" :disabled="quickAiConfigLocked || quickAiConfigKeyBusy || quickAiConfigKeyDraft === ''" @click="dispatch('settings.quick_ai.key_save')">{{ t('settings.ai_config.key_save') }}</button>
      <button class="ui-btn ui-btn--danger ui-btn--lg" type="button" :disabled="quickAiConfigLocked || quickAiConfigKeyBusy || quickAiConfig?.key_configured === false" @click="dispatch('settings.quick_ai.key_delete')">{{ t('settings.ai_config.key_delete') }}</button>
      <button class="ui-btn ui-btn--lg" type="button" :disabled="quickAiConfigLocked || quickAiConfigTestStatus === 'running'" @click="dispatch('settings.quick_ai.test')">{{ t('settings.ai_config.test_connection') }}</button>
      <button v-if="quickAiConfigTestStatus === 'running'" class="ui-btn ui-btn--quiet ui-btn--lg" type="button" @click="dispatch('settings.quick_ai.test_cancel')">{{ t('settings.ai_config.test_cancel') }}</button>
    </div>
    <p v-if="quickAiConfigTestStatus === 'running'" role="status" data-quick-ai-test="running">{{ t('settings.ai_config.test_running') }}</p>
    <p v-else-if="quickAiConfigTestStatus === 'connected'" role="status" data-quick-ai-test="connected">{{ t('settings.ai_config.test_connected', { count: String(quickAiConfigTestModelCount) }) }}</p>
    <p v-else-if="quickAiConfigTestStatus === 'not_configured'" role="status" data-quick-ai-test="not_configured">{{ t('settings.ai_config.test_not_configured') }}</p>
    <p v-else-if="quickAiConfigTestStatus === 'cancelled'" role="status" data-quick-ai-test="cancelled">{{ t('settings.ai_config.test_cancelled') }}</p>
    <p v-else-if="quickAiConfigTestError !== null" role="alert" data-quick-ai-test="error">{{ tError(quickAiConfigTestError) }}</p>
    <button class="ui-switch" type="button" role="switch" :aria-checked="quickAiAutoEnabled" :disabled="quickAiConfigLocked || quickAiConfigSaving || quickAiAutoSaving || !quickAiAutoEligible" data-quick-ai-auto @click="dispatch('settings.quick_ai.auto_toggle')"><span class="ui-switch__track" aria-hidden="true"></span>{{ t('settings.quick_ai.auto') }} · {{ t(quickAiAutoEnabled ? 'settings.quick_ai.auto_on' : 'settings.quick_ai.auto_off') }}</button>
    <p v-if="quickAiAutoError !== null" role="alert">{{ tError(quickAiAutoError) }}</p>
    <p v-if="quickAiConfig !== null" data-quick-ai-config-status>{{ t(configStatus()) }}</p>
  </section>
</template>

<style scoped>
.quick-ai { border-top: 1px solid var(--color-outline); margin-top: calc(var(--space-unit) * 4); padding-top: calc(var(--space-unit) * 4); }
.quick-ai-fields { border: 0; padding: 0; margin: 0; display: grid; gap: calc(var(--space-unit) * 3); }
.quick-ai-fields label, .quick-ai-key { display: grid; gap: var(--space-unit); }
.quick-ai-provider { display: grid; gap: var(--space-unit); }
.quick-ai-pills { display: flex; flex-wrap: wrap; gap: var(--space-unit); }
.quick-ai-pill-form { margin: 0; }
.quick-ai-confirm { display: grid; gap: var(--space-unit); border: 1px solid var(--color-outline); padding: calc(var(--space-unit) * 3); }
.quick-ai-confirm p, .quick-ai-confirm ul { margin: 0; }
.quick-ai-actions { display: flex; flex-wrap: wrap; gap: calc(var(--space-unit) * 2); }
</style>
