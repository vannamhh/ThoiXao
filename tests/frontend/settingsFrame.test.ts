/**
 * The Settings frame: one nav of sections that have a body, `⌘,` opens it, and the Glossary
 * threshold and Shortcuts screens live inside it instead of in overlays of their own.
 */
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { watch } from 'vue'

const putConfigMock = vi.fn()
const deleteConfigMock = vi.fn()

vi.mock('../../src/config/bootstrap', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/bootstrap')>()),
  putConfig: (...args: unknown[]) => putConfigMock(...args),
  deleteConfig: (...args: unknown[]) => deleteConfigMock(...args),
}))

vi.mock('../../src/config/project', () => ({
  listDomainLog: async () => ({ entries: [], error: null }),
}))

vi.mock('../../src/config/aiconfig', () => ({
  aiConfigGet: async () => ({ fields: [], workTierAvailable: false, keyConfigured: false, error: null }),
  aiConfigSaveField: vi.fn(),
  aiConfigClearOverride: vi.fn(),
  aiConfigSaveKey: vi.fn(),
  aiConfigDeleteKey: vi.fn(),
  aiConfigTestConnection: vi.fn(),
  aiConfigTestConnectionCancel: vi.fn(),
  aiConfigStoredModels: vi.fn(async () => ({ outcome: { kind: 'none' }, error: null })),
}))

const EXPECTED_SECTIONS = [
  'ai_and_model',
  'prompt',
  'genre',
  'glossary',
  'tm',
  'export',
  'shortcuts',
  'layout',
  'reading',
  'data',
  'update',
  'privacy',
]

const cleanups: Array<() => void> = []

// Without this the FIRST case pays the transform of the whole Settings graph inside its own 5 s
// budget — measured 1.129 ms of 5.000 ms on an idle machine, so a loaded one reds it. The
// `vi.resetModules()` below drops module instances, not Vite's transform cache, so one warm-up
// here is enough and no case's isolation changes.
beforeAll(async () => {
  await freshFrame()
})

beforeEach(() => {
  document.body.innerHTML = ''
  vi.resetModules()
  putConfigMock.mockReset()
  putConfigMock.mockResolvedValue(null)
  deleteConfigMock.mockReset()
  deleteConfigMock.mockResolvedValue(null)
})

afterEach(() => {
  while (cleanups.length > 0) cleanups.pop()?.()
})

async function freshFrame() {
  const settings = await import('../../src/settingsState')
  const SettingsOverlay = (await import('../../src/SettingsOverlay.vue')).default
  const i18n = await import('../../src/i18n')
  return { settings, SettingsOverlay, t: i18n.t }
}

async function freshCommands(deps: Record<string, unknown> = {}) {
  const commands = await import('../../src/commands')
  commands.installCommands({ isMac: true, setMode: () => {}, ...deps })
  return commands
}

describe('Settings nav', () => {
  it('lists exactly the sections that have a body, in mockup order with privacy last', async () => {
    const { settings, SettingsOverlay, t } = await freshFrame()
    expect([...settings.SETTINGS_SECTIONS]).toEqual(EXPECTED_SECTIONS)

    settings.openSettings()
    const wrapper = mount(SettingsOverlay, { attachTo: document.body })
    await flushPromises()

    const labels = wrapper.findAll('.set-nav-item').map((b) => b.text())
    expect(labels).toEqual(EXPECTED_SECTIONS.map((s) => t(`settings.nav.${s}`)))
    wrapper.unmount()
  })

  it('the Prompt entry opens the Prompt library straight away and keeps the section shown', async () => {
    const openPromptLibrary = vi.fn()
    await freshCommands({ openPromptLibrary })
    const { settings, SettingsOverlay } = await freshFrame()
    settings.openSettings()
    settings.selectSettingsSection('glossary')
    const wrapper = mount(SettingsOverlay, { attachTo: document.body })
    await flushPromises()

    await wrapper.get('[data-settings-section="prompt"]').element.closest('form')!.dispatchEvent(new Event('submit'))
    await flushPromises()

    expect(openPromptLibrary).toHaveBeenCalledTimes(1)
    expect(settings.settingsActiveSection.value).toBe('glossary')
    expect(wrapper.find('[data-prompt-library-open]').exists()).toBe(false)
    wrapper.unmount()
  })

  it('every nav entry other than Prompt opens a body, never an empty frame', async () => {
    await freshCommands({ openPromptLibrary: () => {} })
    const { settings, SettingsOverlay, t } = await freshFrame()
    settings.openSettings()
    const wrapper = mount(SettingsOverlay, { attachTo: document.body })
    await flushPromises()

    const bodyMarkers: Record<string, (root: typeof wrapper) => boolean> = {
      ai_and_model: (root) => root.find('.ai-key-field').exists(),
      genre: (root) => root.find('[data-settings-genre]').exists(),
      glossary: (root) => root.find('input.gs-input').exists(),
      export: (root) => root.find('[data-export-translator-input]').exists(),
      shortcuts: (root) => root.find('table.sc-table').exists(),
      layout: (root) => root.find('[data-settings-layout]').exists(),
      reading: (root) => root.find('[data-settings-reading-level]').exists(),
      data: (root) => root.find('[data-settings-data-root]').exists(),
      update: (root) => root.find('[data-settings-update]').exists(),
      privacy: (root) => root.find('.set-main').text().includes(t('settings.privacy.empty')),
    }
    const forms = wrapper.findAll('.set-nav-form')
    expect(forms).toHaveLength(EXPECTED_SECTIONS.length)
    for (const [index, section] of EXPECTED_SECTIONS.entries()) {
      if (section === 'prompt') continue
      await forms[index].trigger('submit')
      await flushPromises()
      expect(settings.settingsActiveSection.value).toBe(section)
      for (const [name, present] of Object.entries(bodyMarkers)) {
        expect(present(wrapper), `${section}: marker of ${name}`).toBe(name === section)
      }
    }
    wrapper.unmount()
  })

  it('the Update section has its own controls, and the scope bar locks to Global with the reason', async () => {
    const { settings, SettingsOverlay, t } = await freshFrame()
    settings.openSettings()
    settings.selectSettingsSection('update')
    const wrapper = mount(SettingsOverlay, { attachTo: document.body })
    await flushPromises()

    const body = wrapper.find('[data-settings-update]')
    expect(body.exists()).toBe(true)
    expect(body.findAll('button[data-update-toggle], button[data-update-check]')).toHaveLength(2)
    expect(body.findAll('input, a')).toHaveLength(0)
    expect(wrapper.find('[data-settings-scope-global]').attributes('disabled')).toBeDefined()
    expect(wrapper.find('[data-settings-scope-global]').attributes('aria-pressed')).toBe('true')
    expect(wrapper.find('[data-settings-scope-global]').classes()).toContain('ui-seg__item')
    expect(wrapper.find('[data-settings-scope-work]').attributes('disabled')).toBeDefined()
    expect(wrapper.find('[data-settings-scope-msg]').text()).toBe(t('settings.scope.locked_update'))

    settings.selectSettingsSection('ai_and_model')
    await flushPromises()
    expect(wrapper.find('[data-settings-scope-global]').attributes('disabled')).toBeUndefined()
    wrapper.unmount()
  })

  it('openSettingsToSection opens the one frame on the glossary and shortcuts sections', async () => {
    const { settings, SettingsOverlay } = await freshFrame()
    const wrapper = mount(SettingsOverlay, { attachTo: document.body })

    settings.openSettingsToSection('glossary')
    await flushPromises()
    expect(settings.settingsOverlayIsOpen.value).toBe(true)
    expect(wrapper.findAll('.set-panel')).toHaveLength(1)
    expect(wrapper.find('input.gs-input').exists()).toBe(true)

    settings.closeSettings()
    settings.openSettingsToSection('shortcuts')
    await flushPromises()
    expect(wrapper.findAll('.set-panel')).toHaveLength(1)
    expect(wrapper.find('table.sc-table').exists()).toBe(true)
    wrapper.unmount()
  })
})

describe('chords', () => {
  it('Mod+Comma resolves to settings.open and to nothing else; shortcuts.open has no default chord', async () => {
    const commands = await freshCommands()

    const holders = commands.effectiveBindings().filter((b) => b.chord === 'Mod+Comma')
    expect(holders.map((b) => b.id)).toEqual(['settings.open'])
    expect(commands.defaultChordsFor('shortcuts.open')).toEqual([])
    expect(commands.effectiveBindings().some((b) => b.id === 'shortcuts.open')).toBe(false)
  })

  it('pressing ⌘, dispatches settings.open', async () => {
    const openSettings = vi.fn()
    const commands = await freshCommands({ openSettings })
    cleanups.push(commands.attachKeyboard(document))

    document.body.dispatchEvent(new KeyboardEvent('keydown', { code: 'Comma', metaKey: true, bubbles: true }))

    expect(openSettings).toHaveBeenCalledTimes(1)
  })

  it('shortcuts.open and glossary.settings.open reach Settings through their injected ports', async () => {
    const openShortcuts = vi.fn()
    const openGlossarySettings = vi.fn()
    const commands = await freshCommands({ openShortcuts, openGlossarySettings })

    commands.dispatch('shortcuts.open')
    commands.dispatch('glossary.settings.open')

    expect(openShortcuts).toHaveBeenCalledTimes(1)
    expect(openGlossarySettings).toHaveBeenCalledTimes(1)
  })

  it('editor.clear_source_cuts still defaults to Escape', async () => {
    const commands = await freshCommands()
    const holders = commands.effectiveBindings().filter((b) => b.chord === 'Escape')
    expect(holders.map((b) => b.id)).toEqual(['editor.clear_source_cuts'])
  })
})

describe('Settings › Shortcuts', () => {
  async function openShortcutsSection(extraDeps: Record<string, unknown> = {}) {
    const shortcutsState = await import('../../src/config/shortcutsState')
    const commands = await freshCommands({
      captureShortcut: shortcutsState.captureShortcut,
      unassignShortcut: shortcutsState.unassignShortcut,
      resetShortcut: shortcutsState.resetShortcut,
      ...extraDeps,
    })
    const frame = await freshFrame()
    frame.settings.openSettingsToSection('shortcuts')
    const wrapper = mount(frame.SettingsOverlay, { attachTo: document.body })
    await flushPromises()
    cleanups.push(() => wrapper.unmount())
    return { ...frame, commands, shortcutsState, wrapper }
  }

  async function armCapture(wrapper: Awaited<ReturnType<typeof openShortcutsSection>>['wrapper'], id: string) {
    const row = wrapper.get(`tr[data-command-id="${id}"]`)
    await row.trigger('mousedown')
    const cell = row.get('[data-key-cell]')
    await cell.trigger('click')
    await flushPromises()
    return cell
  }

  it('reassigning a chord bumps the epoch once and the new chord dispatches', async () => {
    const setMode = vi.fn()
    const { commands, shortcutsState, wrapper } = await openShortcutsSection({ setMode })
    cleanups.push(commands.attachKeyboard(document))
    let recomputes = 0
    const stop = watch(
      () => shortcutsState.shortcutRows.value,
      () => {
        recomputes += 1
      },
      { flush: 'sync' },
    )
    cleanups.push(stop)

    const cell = await armCapture(wrapper, 'mode.reading')
    expect(shortcutsState.captureIsArmed.value).toBe(true)
    await cell.trigger('keydown', { code: 'KeyZ', metaKey: true, altKey: true })
    await flushPromises()

    expect(recomputes).toBe(1)
    expect(commands.effectiveBindings().filter((b) => b.id === 'mode.reading').map((b) => b.chord)).toEqual(['Meta+Alt+Z'])
    expect(putConfigMock).toHaveBeenCalledTimes(1)

    document.body.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyZ', metaKey: true, altKey: true, bubbles: true }))
    expect(setMode).toHaveBeenCalledWith('reading')
  })

  it('Escape while capturing cancels the capture: nothing is assigned and Settings stays open', async () => {
    const { commands, shortcutsState, settings, wrapper } = await openShortcutsSection()
    const before = commands.effectiveBindings().map((b) => `${b.id}=${b.chord}`)

    const cell = await armCapture(wrapper, 'mode.reading')
    expect(shortcutsState.captureIsArmed.value).toBe(true)
    expect(cell.classes()).toEqual(expect.arrayContaining(['sc-key-armed', 'ui-btn']))
    await cell.trigger('keydown', { code: 'Escape' })
    await flushPromises()

    expect(cell.classes()).not.toContain('sc-key-armed')
    expect(shortcutsState.captureIsArmed.value).toBe(false)
    expect(shortcutsState.shortcutNotice.value).toBeNull()
    expect(commands.effectiveBindings().map((b) => `${b.id}=${b.chord}`)).toEqual(before)
    expect(putConfigMock).not.toHaveBeenCalled()
    expect(settings.settingsOverlayIsOpen.value).toBe(true)
  })

  it('leaving the section drops a pending capture', async () => {
    const { settings, shortcutsState, wrapper } = await openShortcutsSection()
    await armCapture(wrapper, 'mode.reading')
    expect(shortcutsState.captureIsArmed.value).toBe(true)

    settings.selectSettingsSection('privacy')
    await flushPromises()

    expect(shortcutsState.captureIsArmed.value).toBe(false)
  })
})

describe('Settings control states drawn by ui-*', () => {
  const read = (path: string) => readFileSync(join(__dirname, '../..', path), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '')

  it('a locked scope segment that is pressed keeps the chosen fill: the pressed rule follows the disabled rule', () => {
    const css = read('src/tokens/controls.css')
    const disabled = css.indexOf('\n.ui-seg__item:disabled')
    const pressed = css.indexOf("\n.ui-seg__item[aria-pressed='true']")
    expect(disabled).toBeGreaterThan(-1)
    expect(pressed).toBeGreaterThan(disabled)
  })

  it('an armed key cell changes only its text colour, to primary', () => {
    const rule = /\.sc-key-armed\s*\{([^}]*)\}/.exec(read('src/SettingsShortcutsSection.vue'))
    expect(rule?.[1]?.split(';').map((d) => d.trim()).filter(Boolean)).toEqual(['color: var(--color-primary)'])
  })
})
