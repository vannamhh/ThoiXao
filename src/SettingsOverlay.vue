<script setup lang="ts">
// Settings overlay (NFR19, AD-41): one frame, five sections, each with a body. It is an overlay
// mounted by `App.vue`, not a fourth mode (AD-24).
//
// The nav is a list of `<form>`s with one submit button each: Check A wants every `@click` to be
// exactly one `dispatch('<id>')`, and a static section list needs no command per entry. Enter and
// Space still activate it (NFR17).
//
// No Vietnamese string in a `.vue` (NFR16, AD-21) and no `v-html` (AD-16): the domain log is
// plain text data.
import { computed, nextTick, useTemplateRef, watch } from 'vue'
import {
  AI_CONFIG_FIELDS,
  AI_PROVIDERS,
  aiConfigDraft,
  aiConfigEndpointPlaceholder,
  aiConfigKeyPlaceholder,
  aiConfigChipInputIsOpen,
  aiConfigChipInputValue,
  aiConfigChipIsOn,
  selectAiConfigChip,
  AI_CHIP_FIELDS,
  aiConfigChipChoices,
  aiConfigOverrideCount,
  aiConfigProviderChoice,
  aiConfigProviderIsOther,
  aiConfigTestError,
  aiConfigTestModelCount,
  aiConfigTestStatus,
  cancelAiConfigTest,
  commitAiConfigField,
  runAiConfigTest,
  selectAiConfigProvider,
  pickAiConfigModel,
  reloadAiConfigModelList,
  aiConfigPresetConfirm,
  aiConfigFieldWire,
  aiConfigViewTier,
  aiConfigWorkIsOpen,
  aiConfigValueAtViewTier,
  selectAiConfigViewTier,
  aiConfigIsSaving,
  aiConfigKeyBusy,
  aiConfigKeyOutcome,
  aiConfigKeyConfigured,
  aiConfigKeyProvider,
  aiConfigKeyDraft,
  aiConfigKeyError,
  aiConfigLoadError,
  aiConfigLoading,
  aiConfigSaveErrorFor,
  aiConfigSystemPromptCanRestore,
  aiConfigSystemPromptStatus,
  clearAiConfigOverride,
  restoreAiConfigSystemPrompt,
  deleteAiConfigKey,
  isAiConfigKeyValueValid,
  isAiConfigValueValid,
  saveAiConfigKey,
  setAiConfigDraft,
  setAiConfigKeyDraft,
} from './aiConfigState'
import type { AiChipChoice, AiChipField } from './aiConfigState'
import { keyStatusLine } from './config/keyProvider'
import type { KeyStatus } from './config/keyProvider'
import type { AiConfigField } from './config/aiconfig'
import { aiUsageVisible, aiUsageVisibleSaveError, setAiUsageVisible } from './aiUsageVisibleState'
import { providerMessageOf, t, tError } from './i18n'
import { dispatch } from './commands'
import { focusReturnTargetOnOpen } from './commands/focus'
import { cancelCapture, captureIsArmed, shortcutDisplayFor, unboundShortcutIds, shortcutTotalCount } from './config/shortcutsState'
import SettingsQuickAiSection from './SettingsQuickAiSection.vue'
import AiModelPicker from './AiModelPicker.vue'
import SettingsGenreSection from './SettingsGenreSection.vue'
import SettingsGlossarySection from './SettingsGlossarySection.vue'
import SettingsShortcutsSection from './SettingsShortcutsSection.vue'
import SettingsExportSection from './SettingsExportSection.vue'
import SettingsTmSection from './SettingsTmSection.vue'
import SettingsLayoutSection from './SettingsLayoutSection.vue'
import SettingsReadingSection from './SettingsReadingSection.vue'
import SettingsDataSection from './SettingsDataSection.vue'
import SettingsUpdateSection from './SettingsUpdateSection.vue'
import { useSelectionSurface } from './panels/selectionContract'
import {
  SETTINGS_SECTIONS,
  domainLogKindLabelKey,
  domainLogOutcomeLabelKey,
  domainLogReasonKey,
  selectSettingsSection,
  settingsActiveSection,
  settingsSectionHasWorkTier,
  settingsSectionLocksScope,
  settingsDomainLogError,
  settingsDomainLogIsEmpty,
  settingsDomainLogLoading,
  settingsDomainLogRows,
  settingsOverlayIsOpen,
  settingsSectionLabelKey,
} from './settingsState'
import type { SettingsSection } from './settingsState'

// Bảng chứa domain người dùng tự dán (DỮ LIỆU, không markup) — vai `'display'`, cùng lý do
// Bẫy 8 của `AttributionOverlay.vue`: đọc kỹ một dòng nhật ký mà phát ra một lượt tra cứu là
// thay chính đoạn đang đọc dưới tay người đọc.
const panel = useTemplateRef<HTMLElement>('panel')
useSelectionSurface(panel, 'display')

/** Trả tiêu điểm về chỗ cũ khi đóng (UX-DR17) — khuôn NGUYÊN VĂN `AttributionOverlay.vue`. */
let returnFocusTo: HTMLElement | null = null

watch(settingsOverlayIsOpen, (open) => {
  if (open) {
    returnFocusTo = focusReturnTargetOnOpen('[data-settings-open]')
    void nextTick(() => panel.value?.focus())
    return
  }

  const back = returnFocusTo
  returnFocusTo = null

  if (back !== null && back.isConnected) {
    back.focus()
    return
  }

  const opener = document.querySelector<HTMLElement>('[data-settings-open]')
  if (opener !== null) {
    opener.focus()
    return
  }
  console.warn('[settings] focus-return target is gone; focus falls back to body.')
})

/** Điểm dừng Tab thật, theo đúng thứ tự tài liệu — khuôn NGUYÊN VĂN `AttributionOverlay.vue`. */
function focusableWithin(root: HTMLElement): HTMLElement[] {
  return Array.from(
    root.querySelectorAll<HTMLElement>(
      'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), summary:not([aria-disabled="true"]), ' +
        'textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
    ),
  )
}

/** Bẫy tiêu điểm — `Tab` xoay vòng TRONG lớp phủ, khuôn NGUYÊN VĂN `AttributionOverlay.vue`. */
function trapTab(event: KeyboardEvent): void {
  const root = panel.value
  if (root === null) return

  event.preventDefault()
  const stops = focusableWithin(root)
  if (stops.length === 0) {
    root.focus()
    return
  }

  const active = document.activeElement
  const index = active instanceof HTMLElement ? stops.indexOf(active) : -1
  const step = event.shiftKey ? -1 : 1
  const next = index === -1 ? (event.shiftKey ? stops.length - 1 : 0) : index + step
  stops[(next + stops.length) % stops.length].focus()
}

function onEscape(): void {
  if (captureIsArmed.value) {
    cancelCapture()
    return
  }
  dispatch('settings.close')
}

function onSelectSection(section: SettingsSection): void {
  if (section === 'prompt') {
    dispatch('prompt.library.open')
    return
  }
  selectSettingsSection(section)
}

/** Định dạng thời điểm một bản ghi — DỮ LIỆU (giờ:phút:giây cục bộ của máy), không một
 * chuỗi giao diện dịch được (Consistency Conventions: "định dạng hiển thị chỉ ở frontend"). */
function formatCallTime(atEpochMs: number): string {
  return new Date(atEpochMs).toLocaleTimeString()
}

// ═══════════════════════════════════════════════════════════════════════════════
// 🔴 STORY 4.2 — "AI VÀ MÔ HÌNH" (FR68), mục THỨ NHẤT của lớp phủ có thân thật
// ═══════════════════════════════════════════════════════════════════════════════
//
// Năm ô, mỗi ô một `<form>` riêng cho Lưu — `<form>` KHÔNG lồng nhau (HTML cấm): nút
// "Trả về kế thừa" (chỉ hiện khi trường đang ghi đè ở tầng Tác phẩm) là một `<form>` THỨ HAI
// đứng CẠNH, không bên trong. Cùng khuôn `ImportPreviewOverlay.vue::onStartEditCleanupRule`/
// `onDeleteCleanupRule`: handler cục bộ nhận THAM SỐ (`field`), không một `dispatch('<id>')`
// — `check:commands` Kiểm A chỉ canh `@click`, không canh `@submit` (`src/AGENTS.md`).
function aiConfigFieldLabelKey(field: AiConfigField): string {
  return `settings.ai_config.field_${field}`
}

function aiConfigFieldInvalidKey(field: AiConfigField): string {
  return `settings.ai_config.invalid_${field}`
}

/**
 * Bốn trạng thái, không hai — vòng rà bắt được ca `shadowed === null` khi Work ghi đè một
 * trường mà Global CHƯA có gì (câu cũ nội suy `{value}` từ `shadowed ?? ''` ra một câu cụt
 * "...đang là "), và ca một trường CHƯA cấu hình ở tầng nào cũng không được đọc là "Kế thừa
 * Toàn cục" (không có gì để kế thừa). `wire.value === ''` là tín hiệu tin được cho "chưa cấu
 * hình ở đâu cả": mọi validator (Rust lẫn TS) từ chối chuỗi rỗng sau khi trim cho cả năm
 * trường, nên một tầng đã lưu THẬT không bao giờ mang `value === ''`.
 */
function aiConfigStatusKey(field: AiConfigField): string {
  const wire = aiConfigFieldWire(field)
  if (aiConfigViewTier.value === 'global') {
    if (aiConfigValueAtViewTier(field) === '') return 'settings.ai_config.status_unset'
    return wire?.tier === 'work'
      ? 'settings.ai_config.status_global_shadowed'
      : 'settings.ai_config.status_global'
  }
  if (wire === null || wire.value === '') return 'settings.ai_config.status_unset'
  if (wire.tier === 'work') {
    return wire.shadowed === null
      ? 'settings.ai_config.status_overridden_no_global'
      : 'settings.ai_config.status_overridden'
  }
  return 'settings.ai_config.status_inherited'
}

/** `true` cho cả hai trạng thái GHI ĐÈ — dùng để tô `.mark-over` thay vì lặp lại điều kiện
 * `tier === 'work'` ở hai chỗ (nhãn CHỮ và màu là hai lớp, UX-DR42/DR27). */
function aiConfigIsOverridden(field: AiConfigField): boolean {
  return aiConfigViewTier.value === 'work' && aiConfigFieldWire(field)?.tier === 'work'
}

function onSelectAiConfigTier(tier: 'global' | 'work'): void {
  selectAiConfigViewTier(tier)
}

function onAiConfigInput(field: AiConfigField, event: Event): void {
  const target = event.target
  if (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement) setAiConfigDraft(field, target.value)
}

/** Leaving the box (or Enter) saves a valid, changed value: there is no per-field Save button. */
function onCommitAiConfigField(field: AiConfigField): void {
  void commitAiConfigField(field)
}

function onSelectAiProvider(provider: (typeof AI_PROVIDERS)[number]): void {
  void selectAiConfigProvider(provider)
}

function onPickAiModel(id: string): void {
  void pickAiConfigModel(id)
}

function onReloadAiModels(): void {
  void reloadAiConfigModelList()
}

function onRunAiConfigTest(): void {
  void runAiConfigTest()
}

function onCancelAiConfigTest(): void {
  void cancelAiConfigTest()
}

function onToggleAiUsage(): void {
  void setAiUsageVisible(!aiUsageVisible.value)
}

function aiUsageStateKey(): string {
  return aiUsageVisible.value ? 'settings.ai_config.usage_on' : 'settings.ai_config.usage_off'
}

const AI_TEXT_FIELDS: readonly AiConfigField[] = AI_CONFIG_FIELDS.filter(
  (f) => f !== 'provider' && f !== 'system_prompt' && !(AI_CHIP_FIELDS as readonly AiConfigField[]).includes(f),
)

function aiSystemPromptStatusKey(): string {
  return `settings.ai_config.system_prompt_status_${aiConfigSystemPromptStatus()}`
}

function onRestoreAiSystemPrompt(): void {
  void restoreAiConfigSystemPrompt()
}

function onSelectAiChip(field: AiChipField, chip: AiChipChoice): void {
  void selectAiConfigChip(field, chip)
}

function aiChipLabelKey(field: AiChipField, chip: AiChipChoice): string {
  if (chip === 'default' || chip === 'custom') return `settings.ai_config.chip_${chip}`
  return `settings.ai_config.chip_${field}_${chip.replace('.', '_')}`
}

function aiPresetChangeValue(field: AiConfigField, value: string): string {
  const isChipField = field === 'temperature' || field === 'max_tokens'
  return isChipField && value === 'default' ? t('settings.ai_config.chip_default') : value
}

function aiProviderLabelKey(provider: (typeof AI_PROVIDERS)[number]): string {
  return `settings.ai_config.provider_${provider}`
}

function aiProviderIsOn(provider: (typeof AI_PROVIDERS)[number]): boolean {
  return aiConfigProviderChoice() === provider || (provider === 'custom' && aiConfigProviderIsOther())
}

const activeSection = computed(() => settingsActiveSection.value)
const scopeHasWorkTier = computed(() => settingsSectionHasWorkTier(activeSection.value))
const scopeIsLocked = computed(() => settingsSectionLocksScope(activeSection.value))
const scopeIsShown = computed(() => scopeHasWorkTier.value || scopeIsLocked.value)

function scopeMessageKey(): string {
  if (scopeIsLocked.value) return `settings.scope.locked_${activeSection.value}`
  return aiConfigViewTier.value === 'work' ? 'settings.scope.msg_work' : 'settings.scope.msg_global'
}

function onClearAiConfigOverride(field: AiConfigField): void {
  void clearAiConfigOverride(field)
}

/**
 * Ba trạng thái, không hai — I/O Matrix spec 4.3: `null` (keychain không trả lời thăm dò) là
 * một trạng thái RIÊNG, không được vẽ như `false` ("chưa cấu hình"). Khác `aiConfigStatusKey`
 * ở trên: khoá API không có khái niệm tầng để phân biệt ghi đè/kế thừa.
 */
function aiConfigKeyStatus(): KeyStatus {
  return keyStatusLine(aiConfigKeyConfigured.value, aiConfigKeyProvider.value, aiConfigValueAtViewTier('provider'), aiConfigValueAtViewTier('endpoint'), t)
}

function onAiConfigKeyInput(event: Event): void {
  const target = event.target
  if (target instanceof HTMLInputElement) setAiConfigKeyDraft(target.value)
}

function onSaveAiConfigKey(): void {
  void saveAiConfigKey()
}

function onDeleteAiConfigKey(): void {
  void deleteAiConfigKey()
}
</script>

<template>
  <div
    v-if="settingsOverlayIsOpen"
    class="set-scrim ui-overlay-scrim"
    @mousedown.self.prevent
    @keydown.esc="onEscape()"
    @keydown.tab="trapTab($event)"
  >
    <section
      ref="panel"
      class="set-panel ui-overlay"
      tabindex="-1"
      role="dialog"
      aria-modal="true"
      aria-labelledby="settings-title"
    >
      <div class="set-top ui-overlay__head">
      <header class="set-head">
        <h2 id="settings-title" class="set-title">{{ t('settings.title') }}</h2>
        <button type="button" class="set-close ui-btn ui-btn--quiet" @click="dispatch('settings.close')">
          {{ t('command.settings.close') }}
        </button>
      </header>
      </div>

      <div v-if="scopeIsShown" class="set-scope" data-settings-scope>
        <span class="set-scope-label">{{ t('settings.scope.label') }}</span>
        <span class="set-scope-seg ui-seg" role="group" :aria-label="t('settings.scope.label')">
          <form class="set-scope-form" @submit.prevent="onSelectAiConfigTier('global')">
            <button
              type="submit"
              class="set-scope-btn ui-seg__item"
              data-settings-scope-global
              :disabled="scopeIsLocked"
              :aria-pressed="scopeIsLocked || aiConfigViewTier === 'global'"
            >
              {{ t('settings.ai_config.tier_global') }}
            </button>
          </form>
          <form class="set-scope-form" @submit.prevent="onSelectAiConfigTier('work')">
            <button
              type="submit"
              class="set-scope-btn ui-seg__item"
              data-settings-scope-work
              :disabled="scopeIsLocked || !aiConfigWorkIsOpen"
              :aria-pressed="!scopeIsLocked && aiConfigViewTier === 'work'"
            >
              {{ t('settings.ai_config.tier_work') }}
            </button>
          </form>
        </span>
        <span class="set-scope-msg" data-settings-scope-msg>{{ t(scopeMessageKey()) }}</span>
        <span
          v-if="scopeHasWorkTier && !aiConfigWorkIsOpen"
          class="set-scope-msg"
          data-settings-scope-work-unavailable
        >
          {{ t('settings.ai_config.tier_work_unavailable') }}
        </span>
        <span v-if="scopeHasWorkTier && aiConfigViewTier === 'work'" class="set-scope-right" data-settings-scope-overrides>
          {{ t('settings.scope.override_count', { count: String(aiConfigOverrideCount) }) }}
          <!-- aura-allow-text: hợp âm đã định dạng — DỮ LIỆU. -->
          <span class="set-scope-chord">{{ shortcutDisplayFor('settings.ai_config.clear_all_overrides') }}</span>
        </span>
        <span v-else-if="activeSection === 'shortcuts'" class="set-scope-right" data-settings-scope-shortcut-count>
          {{
            t('settings.scope.shortcut_count', {
              total: String(shortcutTotalCount),
              unbound: String(unboundShortcutIds.length),
            })
          }}
        </span>
      </div>

      <div class="set-grid">
        <nav class="set-nav" aria-label="settings-nav">
          <form
            v-for="section in SETTINGS_SECTIONS"
            :key="section"
            class="set-nav-form"
            @submit.prevent="onSelectSection(section)"
          >
            <button
              type="submit"
              class="set-nav-item"
              :data-settings-section="section"
              :class="{ 'set-nav-item-on': settingsActiveSection === section }"
              :aria-current="settingsActiveSection === section ? 'true' : undefined"
            >
              {{ t(settingsSectionLabelKey(section)) }}
            </button>
          </form>
        </nav>

        <div class="set-main ui-overlay__body">
          <template v-if="settingsActiveSection === 'ai_and_model'">
            <h3 class="set-h2">{{ t('settings.nav.ai_and_model') }}</h3>

            <p v-if="aiConfigLoadError !== null" class="set-empty" role="alert">
              <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
              {{ tError(aiConfigLoadError) }}
            </p>
            <p v-else-if="aiConfigLoading" class="set-empty" role="status">
              {{ t('settings.ai_config.loading') }}
            </p>
            <template v-else>
              <h4 class="ai-sh">{{ t('settings.ai_config.group_connection') }}</h4>

              <div class="ai-field" data-ai-field="provider">
                <span class="ai-field-label-text">{{ t(aiConfigFieldLabelKey('provider')) }}</span>
                <div class="ai-pills" role="group" :aria-label="t(aiConfigFieldLabelKey('provider'))">
                  <form
                    v-for="provider in AI_PROVIDERS"
                    :key="provider"
                    class="ai-pill-form"
                    @submit.prevent="onSelectAiProvider(provider)"
                  >
                    <button
                      type="submit"
                      class="ai-pill ui-chip"
                      :data-ai-provider="provider"
                      :aria-pressed="aiProviderIsOn(provider)"
                      :disabled="aiConfigIsSaving('provider')"
                    >
                      {{ t(aiProviderLabelKey(provider)) }}
                    </button>
                  </form>
                </div>
                <div
                  v-if="aiConfigPresetConfirm !== null"
                  class="ai-preset-confirm"
                  role="alertdialog"
                  aria-labelledby="ai-preset-confirm-title"
                  aria-describedby="ai-preset-confirm-body"
                  data-ai-preset-confirm
                  :data-ai-preset-provider="aiConfigPresetConfirm.provider"
                >
                  <p id="ai-preset-confirm-title" class="ai-preset-confirm-title">
                    {{
                      t('settings.ai_config.preset_confirm_title', {
                        provider: t(aiProviderLabelKey(aiConfigPresetConfirm.provider)),
                      })
                    }}
                  </p>
                  <p id="ai-preset-confirm-body">{{ t('settings.ai_config.preset_confirm_body') }}</p>
                  <ul class="ai-preset-confirm-list">
                    <li v-for="change in aiConfigPresetConfirm.changes" :key="change.field" :data-ai-preset-change="change.field">
                      <!-- aura-allow-text: giá trị cấu hình người dùng, không phải chuỗi giao diện. -->
                      {{
                        t(`settings.ai_config.preset_confirm_${change.field}`, {
                          old: aiPresetChangeValue(change.field, change.oldValue),
                          new: aiPresetChangeValue(change.field, change.newValue),
                        })
                      }}
                    </li>
                  </ul>
                  <div class="ai-preset-confirm-actions">
                    <button type="button" class="ui-btn ui-btn--lg" data-ai-preset-apply @click="dispatch('settings.ai_config.preset_apply')">
                      {{ t('settings.ai_config.preset_apply') }}
                    </button>
                    <button type="button" class="ui-btn ui-btn--quiet ui-btn--lg" data-ai-preset-cancel @click="dispatch('settings.ai_config.preset_cancel')">
                      {{ t('settings.ai_config.preset_cancel') }}
                    </button>
                  </div>
                </div>
                <p class="ai-field-status">
                  <span :class="aiConfigIsOverridden('provider') ? 'mark-over' : 'mark-inh'">
                    {{
                      t(aiConfigStatusKey('provider'), {
                        value: aiConfigFieldWire('provider')?.shadowed ?? '',
                      })
                    }}
                  </span>
                </p>
                <p v-if="aiConfigSaveErrorFor('provider') !== null" class="ai-field-alert" role="alert">
                  <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                  {{ tError(aiConfigSaveErrorFor('provider')!) }}
                </p>
                <form
                  v-if="aiConfigViewTier === 'work' && aiConfigFieldWire('provider')?.tier === 'work'"
                  class="ai-field-clear-form"
                  @submit.prevent="onClearAiConfigOverride('provider')"
                >
                  <button type="submit" class="ui-btn ui-btn--quiet ai-field-clear ui-btn--lg" :disabled="aiConfigIsSaving('provider')">
                    {{ t('settings.ai_config.clear_override') }}
                  </button>
                </form>
              </div>

              <div v-for="field in AI_TEXT_FIELDS" :key="field" class="ai-field" :data-ai-field="field">
                <form class="ai-field-form" @submit.prevent="onCommitAiConfigField(field)">
                  <label class="ai-field-label">
                    <span>{{ t(aiConfigFieldLabelKey(field)) }}</span>
                    <input
                      class="ai-field-input ui-field ui-field--lg ui-field--full"
                      autocomplete="off"
                      :placeholder="field === 'endpoint' ? aiConfigEndpointPlaceholder() : undefined"
                      :value="aiConfigDraft(field)"
                      :disabled="aiConfigIsSaving(field)"
                      @input="onAiConfigInput(field, $event)"
                      @blur="onCommitAiConfigField(field)"
                    />
                  </label>

                  <p class="ai-field-status">
                    <span :class="aiConfigIsOverridden(field) ? 'mark-over' : 'mark-inh'">
                      {{
                        t(aiConfigStatusKey(field), {
                          value: aiConfigFieldWire(field)?.shadowed ?? '',
                        })
                      }}
                    </span>
                  </p>

                  <!-- "Chưa cấu hình" KHÔNG phải một lỗi: câu từ chối chỉ hiện SAU khi người dùng đã
                       gõ gì đó mà giá trị đó không hợp lệ. -->
                  <p
                    v-if="aiConfigDraft(field) !== '' && !isAiConfigValueValid(field, aiConfigDraft(field))"
                    class="ai-field-alert"
                  >
                    {{ t(aiConfigFieldInvalidKey(field)) }}
                  </p>
                  <p v-else-if="aiConfigSaveErrorFor(field) !== null" class="ai-field-alert" role="alert">
                    <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                    {{ tError(aiConfigSaveErrorFor(field)!) }}
                  </p>
                </form>

                <AiModelPicker
                  v-if="field === 'model'"
                  :scope="aiConfigViewTier"
                  :saved-model="aiConfigValueAtViewTier('model')"
                  :disabled="aiConfigIsSaving('model')"
                  @pick="onPickAiModel"
                  @reload="onReloadAiModels"
                />

                <form
                  v-if="aiConfigViewTier === 'work' && aiConfigFieldWire(field)?.tier === 'work'"
                  class="ai-field-clear-form"
                  @submit.prevent="onClearAiConfigOverride(field)"
                >
                  <button type="submit" class="ui-btn ui-btn--quiet ai-field-clear ui-btn--lg" :disabled="aiConfigIsSaving(field)">
                    {{ t('settings.ai_config.clear_override') }}
                  </button>
                </form>
              </div>

              <div v-for="field in AI_CHIP_FIELDS" :key="field" class="ai-field" :data-ai-field="field">
                <span class="ai-field-label-text">{{ t(aiConfigFieldLabelKey(field)) }}</span>
                <div class="ai-pills" role="group" :aria-label="t(aiConfigFieldLabelKey(field))">
                  <form
                    v-for="chip in aiConfigChipChoices(field)"
                    :key="chip"
                    class="ai-pill-form"
                    @submit.prevent="onSelectAiChip(field, chip)"
                  >
                    <button
                      type="submit"
                      class="ai-pill ui-chip"
                      :data-ai-chip="chip"
                      :aria-pressed="aiConfigChipIsOn(field, chip)"
                    >
                      {{ t(aiChipLabelKey(field, chip)) }}
                    </button>
                  </form>
                </div>

                <form v-if="aiConfigChipInputIsOpen(field)" class="ai-field-form" @submit.prevent="onCommitAiConfigField(field)">
                  <label class="ai-field-label">
                    <span>{{ t('settings.ai_config.chip_custom') }}</span>
                    <input
                      class="ai-field-input ui-field ui-field--lg ui-field--short"
                      autocomplete="off"
                      data-ai-chip-input
                      :value="aiConfigChipInputValue(field)"
                      :disabled="aiConfigIsSaving(field)"
                      @input="onAiConfigInput(field, $event)"
                      @blur="onCommitAiConfigField(field)"
                    />
                  </label>
                </form>

                <p class="ai-field-status">
                  <span :class="aiConfigIsOverridden(field) ? 'mark-over' : 'mark-inh'">
                    {{
                      t(aiConfigStatusKey(field), {
                        value: aiConfigFieldWire(field)?.shadowed ?? '',
                      })
                    }}
                  </span>
                </p>
                <p
                  v-if="aiConfigDraft(field) !== '' && !isAiConfigValueValid(field, aiConfigDraft(field))"
                  class="ai-field-alert"
                >
                  {{ t(aiConfigFieldInvalidKey(field)) }}
                </p>
                <p v-else-if="aiConfigSaveErrorFor(field) !== null" class="ai-field-alert" role="alert">
                  <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                  {{ tError(aiConfigSaveErrorFor(field)!) }}
                </p>
                <form
                  v-if="aiConfigViewTier === 'work' && aiConfigFieldWire(field)?.tier === 'work'"
                  class="ai-field-clear-form"
                  @submit.prevent="onClearAiConfigOverride(field)"
                >
                  <button type="submit" class="ui-btn ui-btn--quiet ai-field-clear ui-btn--lg" :disabled="aiConfigIsSaving(field)">
                    {{ t('settings.ai_config.clear_override') }}
                  </button>
                </form>
              </div>

              <div class="ai-field" data-ai-field="system_prompt">
                <form class="ai-field-form" @submit.prevent="onCommitAiConfigField('system_prompt')">
                  <label class="ai-field-label">
                    <span>{{ t('settings.ai_config.field_system_prompt') }}</span>
                    <textarea
                      class="ai-field-input ai-field-textarea ui-field ui-field--full"
                      rows="6"
                      spellcheck="false"
                      data-ai-system-prompt
                      :value="aiConfigDraft('system_prompt')"
                      :disabled="aiConfigIsSaving('system_prompt')"
                      @input="onAiConfigInput('system_prompt', $event)"
                      @blur="onCommitAiConfigField('system_prompt')"
                    ></textarea>
                  </label>
                  <p class="ai-field-status">{{ t('settings.ai_config.system_prompt_note') }}</p>
                  <p class="ai-field-status">
                    <span
                      :class="aiConfigIsOverridden('system_prompt') ? 'mark-over' : 'mark-inh'"
                      data-ai-system-prompt-status
                    >
                      {{ t(aiSystemPromptStatusKey()) }}
                    </span>
                  </p>
                  <p v-if="aiConfigSaveErrorFor('system_prompt') !== null" class="ai-field-alert" role="alert">
                    <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                    {{ tError(aiConfigSaveErrorFor('system_prompt')!) }}
                  </p>
                </form>
                <form
                  v-if="aiConfigSystemPromptCanRestore()"
                  class="ai-field-clear-form"
                  @submit.prevent="onRestoreAiSystemPrompt()"
                >
                  <button
                    type="submit"
                    class="ui-btn ui-btn--quiet ai-field-clear ui-btn--lg"
                    data-ai-system-prompt-restore
                    :disabled="aiConfigIsSaving('system_prompt')"
                  >
                    {{ t('settings.ai_config.system_prompt_restore') }}
                  </button>
                </form>
              </div>

              <!-- The key keeps its own Save/Delete buttons: it has no field wire and never returns over IPC. -->
              <div class="ai-field ai-key-field">
                <form id="ai-key-form" class="ai-field-form" @submit.prevent="onSaveAiConfigKey">
                  <label class="ai-field-label">
                    <span>{{ t('settings.ai_config.key_label') }}</span>
                    <input
                      class="ai-field-input ui-field ui-field--lg ui-field--full"
                      type="password"
                      autocomplete="off"
                      :placeholder="aiConfigKeyPlaceholder() || undefined"
                      :value="aiConfigKeyDraft()"
                      :disabled="aiConfigKeyBusy"
                      @input="onAiConfigKeyInput($event)"
                    />
                  </label>
                </form>

                <p class="ai-field-status">
                  <span
                    :class="{
                      'mark-over': aiConfigKeyConfigured === true,
                      'mark-inh': aiConfigKeyConfigured === false,
                      'mark-unknown': aiConfigKeyConfigured === null,
                    }"
                  >
                    {{ t(aiConfigKeyStatus().key, aiConfigKeyStatus().params) }}
                  </span>
                </p>

                <p
                  v-if="aiConfigKeyDraft() !== '' && !isAiConfigKeyValueValid(aiConfigKeyDraft())"
                  class="ai-field-alert"
                >
                  {{ t('settings.ai_config.key_invalid') }}
                </p>
                <p v-else-if="aiConfigKeyError !== null" class="ai-field-alert" role="alert">
                  <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                  {{ tError(aiConfigKeyError) }}
                </p>

                <div class="ai-key-actions">
                  <button
                    type="submit"
                    form="ai-key-form"
                    class="ui-btn ai-field-save ui-btn--lg"
                    :disabled="!isAiConfigKeyValueValid(aiConfigKeyDraft()) || aiConfigKeyBusy"
                  >
                    {{ t('settings.ai_config.key_save') }}
                  </button>
                  <form
                    v-if="aiConfigKeyConfigured !== false"
                    class="ai-field-clear-form"
                    @submit.prevent="onDeleteAiConfigKey"
                  >
                    <button type="submit" class="ui-btn ui-btn--danger ai-field-clear ui-btn--lg" :disabled="aiConfigKeyBusy">
                      {{ t('settings.ai_config.key_delete') }}
                    </button>
                  </form>
                  <span class="ai-key-outcome mark-over" role="status" data-ai-key-outcome>
                    <template v-if="aiConfigKeyOutcome === 'saved'">{{ t('settings.ai_config.key_saved') }}</template>
                    <template v-else-if="aiConfigKeyOutcome === 'deleted'">{{ t('settings.ai_config.key_deleted') }}</template>
                  </span>
                </div>
              </div>

              <h4 class="ai-sh">{{ t('settings.ai_config.group_cost') }}</h4>
              <div class="ai-field" data-ai-usage-switch>
                <span class="ai-field-label-text">{{ t('settings.ai_config.usage_label') }}</span>
                <form class="ai-field-form" @submit.prevent="onToggleAiUsage()">
                  <button type="submit" class="ui-btn ai-field-save ui-btn--lg" :aria-pressed="aiUsageVisible" data-ai-usage-toggle>
                    {{ t(aiUsageStateKey()) }}
                  </button>
                </form>
                <p class="ai-field-status">{{ t('settings.ai_config.usage_note') }}</p>
                <p v-if="aiUsageVisibleSaveError !== null" class="ai-field-alert" role="alert">
                  <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                  {{ tError(aiUsageVisibleSaveError) }}
                </p>
              </div>

              <div class="ai-actions">
                <form class="ai-field-clear-form" @submit.prevent="onRunAiConfigTest()">
                  <button
                    type="submit"
                    class="ui-btn ai-field-save ui-btn--lg"
                    data-ai-test-connection
                    :disabled="aiConfigTestStatus === 'running'"
                  >
                    {{ t('settings.ai_config.test_connection') }}
                  </button>
                </form>
                <form v-if="aiConfigTestStatus === 'running'" class="ai-field-clear-form" @submit.prevent="onCancelAiConfigTest()">
                  <button type="submit" class="ui-btn ai-field-clear ui-btn--lg" data-ai-test-cancel>
                    {{ t('settings.ai_config.test_cancel') }}
                  </button>
                </form>
                <button
                  type="button"
                  class="ui-btn ai-field-clear ui-btn--lg"
                  data-ai-clear-all
                  :disabled="aiConfigViewTier !== 'work' || aiConfigOverrideCount === 0"
                  @click="dispatch('settings.ai_config.clear_all_overrides')"
                >
                  {{ t('settings.ai_config.clear_all') }}
                </button>
                <span class="ai-field-status">{{ t('settings.ai_config.autosave_hint') }}</span>
              </div>
              <p v-if="aiConfigTestStatus === 'running'" class="ai-field-status" role="status" data-ai-test-result="running">
                {{ t('settings.ai_config.test_running') }}
              </p>
              <p v-else-if="aiConfigTestStatus === 'connected'" class="ai-field-status" role="status" data-ai-test-result="connected">
                {{ t('settings.ai_config.test_connected', { count: String(aiConfigTestModelCount) }) }}
              </p>
              <p v-else-if="aiConfigTestStatus === 'not_configured'" class="ai-field-status" role="status" data-ai-test-result="not_configured">
                {{ t('settings.ai_config.test_not_configured') }}
              </p>
              <p v-else-if="aiConfigTestStatus === 'cancelled'" class="ai-field-status" role="status" data-ai-test-result="cancelled">
                {{ t('settings.ai_config.test_cancelled') }}
              </p>
              <p
                v-else-if="aiConfigTestStatus === 'error' && aiConfigTestError !== null"
                class="ai-field-alert"
                role="alert"
                data-ai-test-result="error"
              >
                <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
                {{ tError(aiConfigTestError) }}
                <template v-if="providerMessageOf(aiConfigTestError) !== null">
                  <br />
                  {{ t('ai.error.provider_message', { message: providerMessageOf(aiConfigTestError)! }) }}
                </template>
              </p>
            </template>
            <SettingsQuickAiSection />
          </template>
          <template v-else-if="settingsActiveSection === 'genre'">
            <h3 class="set-h2">{{ t('settings.nav.genre') }}</h3>
            <SettingsGenreSection />
          </template>
          <template v-else-if="settingsActiveSection === 'glossary'">
            <h3 class="set-h2">{{ t('glossary.settings.title') }}</h3>
            <p class="set-h2s">{{ t('glossary.settings.intro') }}</p>
            <SettingsGlossarySection />
          </template>
          <template v-else-if="settingsActiveSection === 'tm'">
            <h3 class="set-h2">{{ t('tm.settings.title') }}</h3>
            <p class="set-h2s">{{ t('tm.settings.intro') }}</p>
            <SettingsTmSection />
          </template>
          <template v-else-if="settingsActiveSection === 'export'">
            <h3 class="set-h2">{{ t('export.settings.title') }}</h3>
            <SettingsExportSection />
          </template>
          <template v-else-if="settingsActiveSection === 'shortcuts'">
            <h3 class="set-h2">{{ t('shortcuts.title') }}</h3>
            <SettingsShortcutsSection />
          </template>
          <template v-else-if="settingsActiveSection === 'layout'">
            <h3 class="set-h2">{{ t('settings.nav.layout') }}</h3>
            <SettingsLayoutSection />
          </template>
          <template v-else-if="settingsActiveSection === 'reading'">
            <h3 class="set-h2">{{ t('settings.nav.reading') }}</h3>
            <SettingsReadingSection />
          </template>
          <template v-else-if="settingsActiveSection === 'data'">
            <h3 class="set-h2">{{ t('settings.nav.data') }}</h3>
            <SettingsDataSection />
          </template>
          <template v-else-if="settingsActiveSection === 'update'">
            <h3 class="set-h2">{{ t('settings.nav.update') }}</h3>
            <SettingsUpdateSection />
          </template>
          <template v-else-if="settingsActiveSection === 'privacy'">
            <!-- ═══════════════════ Quyền riêng tư — nhật ký domain (AD-41, NFR19) ═══════════════════ -->
            <h3 class="set-h2">{{ t('settings.privacy.title') }}</h3>
            <p class="set-h2s">{{ t('settings.privacy.intro') }}</p>

            <!--
              🔴 LỖI ĐỨNG TRƯỚC RỖNG (khuôn `AttributionOverlay.vue`, Ice chốt 2026-08-10):
              một lỗi đọc THẬT và "chưa gọi mạng lần nào" là hai nguyên nhân khác nhau, phải
              nói hai câu khác nhau.
            -->
            <p v-if="settingsDomainLogError !== null" class="set-empty" role="alert">
              <!-- aura-allow-text: KẾT QUẢ của `tError()`. -->
              {{ tError(settingsDomainLogError) }}
            </p>
            <p v-else-if="settingsDomainLogLoading" class="set-empty" role="status">
              {{ t('settings.privacy.loading') }}
            </p>
            <!--
              🔴 I/O Matrix spec 6.8 — "Rỗng im lặng là lớp lỗi trung tâm": một bảng trắng
              không được phép tự nói dối là "đang tải" hay im lặng. Câu này NÓI RA nhật ký
              sống theo phiên chạy — khởi động lại app là mất nó, không phải một lỗi.
            -->
            <p v-else-if="settingsDomainLogIsEmpty" class="set-empty" role="status">
              {{ t('settings.privacy.empty') }}
            </p>
            <template v-else>
              <table class="set-table">
                <thead>
                  <tr>
                    <th>{{ t('settings.privacy.col_time') }}</th>
                    <th>{{ t('settings.privacy.col_domain') }}</th>
                    <th>{{ t('settings.privacy.col_kind') }}</th>
                    <th>{{ t('settings.privacy.col_reason') }}</th>
                    <th>{{ t('settings.privacy.col_outcome') }}</th>
                    <th>{{ t('settings.privacy.col_result') }}</th>
                  </tr>
                </thead>
                <tbody>
                  <tr
                    v-for="row in settingsDomainLogRows"
                    :key="`${row.domain} ${row.kind} ${row.tier} ${row.outcome ?? 'null'}`"
                  >
                    <!-- aura-allow-text: thời điểm định dạng cục bộ — DỮ LIỆU, không một chuỗi giao diện. -->
                    <td class="set-mono">{{ formatCallTime(row.firstAtEpochMs) }}</td>
                    <!-- aura-allow-text: domain — DỮ LIỆU (URL người dùng tự dán). -->
                    <td class="set-mono">{{ row.domain }}</td>
                    <td>
                      <span class="set-tag">{{ t(domainLogKindLabelKey(row.kind)) }}</span>
                    </td>
                    <td>{{ t(domainLogReasonKey(row.tier, row.kind)) }}</td>
                    <!--
                      Story 6.11, mục A (vòng rà đối kháng 3 lớp) — cột MỚI, tách khỏi "Vì sao
                      được phép" (`tier`): một chặng ĐÃ được phép còn có thể tải xong hay
                      trượt mạng/MIME/quá cỡ, đây là câu trả lời cho câu hỏi đó.
                    -->
                    <td>{{ t(domainLogOutcomeLabelKey(row.outcome)) }}</td>
                    <td>{{ t('settings.privacy.col_result_count', { count: String(row.count) }) }}</td>
                  </tr>
                </tbody>
              </table>
            </template>
          </template>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.set-scrim {
  z-index: 10; /* aura-allow-z-index: xếp lớp CƠ HỌC — cùng lý do các lớp phủ khác (dockview dựng ngữ cảnh xếp lớp riêng cho mỗi nhóm panel). */
}

.set-head {
  display: flex;
  align-items: baseline;
  box-sizing: content-box;
  height: 28px;
  justify-content: space-between;
  padding: 13px 0; /* aura-allow-spacing: the panel's 1px border and the frame head's bottom border sit inside the 14px inset */
}

.set-title {
  margin: 0;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  color: var(--color-on-surface);
}

.set-grid {
  display: grid;
  grid-template-columns: 203px 1fr;
  grid-template-rows: minmax(0, 1fr);
  flex: 1;
  min-height: 0;
}

.set-nav {
  overflow-y: auto; /* aura-allow-scroll: cột điều hướng đứng cạnh .set-main, mỗi cột tự cuộn, không lồng. */
  border-right: 1px solid var(--color-outline);
  padding: calc(var(--space-unit) * 1) 0;
}

.set-nav-form {
  margin: 0;
}

.set-nav-item {
  display: block;
  width: 100%;
  text-align: left;
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 2) calc(var(--space-unit) * 1) 11px; /* aura-allow-spacing: the panel's 1px border and the 2px rule sit inside the 14px inset */
  background: none;
  border: none;
  border-left: 2px solid transparent;
  cursor: pointer;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
}

.set-nav-item-on {
  color: var(--color-primary);
  border-left-color: var(--color-primary);
}

.set-main {
  padding: var(--space-panel-block) 13px 13px; /* aura-allow-spacing: the panel's 1px border sits inside the 14px inset */
  min-width: 0;
}

.set-h2 {
  margin: 0 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  color: var(--color-on-surface);
}

.set-h2s {
  margin: 0 0 calc(var(--space-unit) * 2) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.set-empty {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
}

.set-table {
  width: 100%;
  border-collapse: collapse;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
}

.set-table th {
  text-align: left;
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 1) 6px 0; /* aura-allow-spacing: bottom border sits inside the 7px inset */
  border-bottom: 1px solid var(--color-outline);
  color: var(--color-on-surface-variant);
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  text-transform: uppercase;
  letter-spacing: var(--tracking-ui-label);
}

.set-table td {
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 1) 6px 0; /* aura-allow-spacing: bottom border sits inside the 7px inset */
  border-bottom: 1px solid var(--color-outline);
  color: var(--color-on-surface);
}

.set-mono {
  font-family: var(--face-ui-mono);
  font-size: var(--font-ui-mono);
}

/* 🔴 Nhãn TẦNG bằng CHỮ, không màu phân loại (UX-DR42, `check:tokens` Kiểm D). */
.set-tag {
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  text-transform: uppercase;
  letter-spacing: var(--tracking-ui-label);
  color: var(--color-on-surface-variant);
  border: 1px solid var(--color-outline);
  padding: 0 6px; /* aura-allow-spacing: right/left border sits inside the 7px inset */
}

.set-scope {
  flex: none;
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: calc(var(--space-unit) * 2);
  padding: calc(var(--space-unit) * 1) calc(var(--space-unit) * 2) 6px; /* aura-allow-spacing: bottom border sits inside the 7px inset */
  border-bottom: 1px solid var(--color-outline);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
}

.set-scope-label {
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  font-weight: var(--weight-ui-label);
  letter-spacing: var(--tracking-ui-label);
  text-transform: uppercase;
}

.set-scope-form {
  display: flex;
  margin: 0;
}

/* Each segment sits in its own <form>, so `.ui-seg__item + .ui-seg__item` never matches. */
.set-scope-form + .set-scope-form {
  border-left: 1px solid var(--color-control-rule);
}

.set-scope-form + .set-scope-form:has(:disabled) {
  border-left-style: dashed;
  border-left-color: var(--color-outline);
}

.set-scope-right {
  margin-left: auto;
}

.set-scope-chord {
  font-family: var(--face-ui-mono);
  font-size: var(--font-ui-mono);
}

.ai-sh {
  margin: calc(var(--space-unit) * 2) 0 calc(var(--space-unit) * 1) 0;
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  font-weight: var(--weight-ui-label);
  letter-spacing: var(--tracking-ui-label);
  text-transform: uppercase;
  color: var(--color-on-surface-variant);
}

.ai-field-label-text {
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  letter-spacing: var(--tracking-ui-label);
  text-transform: uppercase;
  color: var(--color-on-surface-variant);
}

.ai-pills {
  display: flex;
  flex-wrap: wrap;
  gap: calc(var(--space-unit) * 1);
}

.ai-pill-form {
  margin: 0;
}

.ai-preset-confirm {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  padding: 13px; /* aura-allow-spacing: 1px border sits inside the 14px inset */
  border: 1px solid var(--color-outline);
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
}

.ai-preset-confirm p,
.ai-preset-confirm-list {
  margin: 0;
}

.ai-preset-confirm-title {
  font-weight: var(--weight-ui-label);
  color: var(--color-on-surface);
}

.ai-preset-confirm-list {
  padding-left: calc(var(--space-unit) * 2);
  word-break: break-all;
}

.ai-preset-confirm-actions {
  display: flex;
  gap: calc(var(--space-unit) * 1);
}

.ai-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: var(--space-unit);
  margin-top: calc(var(--space-unit) * 2);
}

.ai-field {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  padding: calc(var(--space-unit) * 1) 0 6px; /* aura-allow-spacing: bottom border sits inside the 7px inset */
  border-bottom: 1px solid var(--color-outline);
}

.ai-field:first-child {
  padding-top: 0;
}

.ai-field-form {
  display: flex;
  flex-wrap: wrap;
  align-items: end;
  gap: var(--space-panel-inline);
}

.ai-field-label {
  display: flex;
  flex-direction: column;
  gap: calc(var(--space-unit) * 1);
  flex: 1 1 259px;
  font-family: var(--face-ui-label);
  font-size: var(--font-ui-label);
  text-transform: uppercase;
  letter-spacing: var(--tracking-ui-label);
  color: var(--color-on-surface-variant);
}

.ai-field-textarea {
  resize: vertical;
}

.ai-field-clear-form {
  margin: 0;
}

.ai-key-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: var(--space-unit);
}

.ai-key-outcome {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
}

.ai-field-form > .ai-field-status {
  flex: 1 0 100%;
}

.ai-field-status {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-on-surface-variant);
}

/* 🔴 Nhãn ghi đè/kế thừa bằng CHỮ, không màu một mình (UX-DR42/DR27) — màu ở đây chỉ là lớp
   thứ hai, cùng khuôn `.set-tag`. */
.mark-over {
  color: var(--color-primary);
}

.mark-inh {
  color: var(--color-on-surface-variant);
}

/* Trạng thái THỨ BA của khoá API — keychain từ chối trả lời thăm dò (I/O Matrix spec 4.3).
   Cùng tông màu một lỗi retryable khác trong mục này (`.ai-field-alert`), vì đây đúng là một
   sự cố tạm thời, không phải "chưa cấu hình" (đó là `.mark-inh`). */
.mark-unknown {
  color: var(--color-error);
}

.ai-field-alert {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  color: var(--color-error);
}
</style>
