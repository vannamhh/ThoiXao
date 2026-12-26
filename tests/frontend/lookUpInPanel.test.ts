/** Enter on a word in the Mod+K lookup list puts the Lookup panel on screen, wherever it was hidden. */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, h, KeepAlive } from 'vue'

const quickLookup = vi.fn()
const lookupDictionary = vi.fn()

vi.mock('@tauri-apps/api/core', () => ({ invoke: () => Promise.resolve(null) }))
vi.mock('../../src/config/dict', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/dict')>()),
  quickLookup: (...args: unknown[]) => quickLookup(...args),
  lookupDictionary: (...args: unknown[]) => lookupDictionary(...args),
}))

import WorkspaceDock from '../../src/layout/WorkspaceDock.vue'
import { isDockSuspended, setDockSuspended, togglePanel } from '../../src/layout/dockController'
import { closeLookupDrawer, lookupDrawerIsOpen } from '../../src/layout/lookupDrawerState'
import { visibleDockPanels } from '../../src/layout/panelVisibilityState'
import { lookUpInPanel } from '../../src/lookUpInPanel'
import { currentMode, setMode } from '../../src/modes/modeState'
import { enterPaletteLookupMode, paletteCommandDeps, paletteIsOpen, setPaletteQuery } from '../../src/paletteState'
import { lookupTab, selectLookupTab } from '../../src/panels/lookupHistoryState'

type Leaf = { views: string[]; activeView: string }

const PANEL = (id: string, component: string) => ({
  id,
  contentComponent: component,
  tabComponent: 'aura',
  params: { titleKey: `${id}.title` },
  title: id,
})

function layout(left: Leaf, right: Leaf): string {
  return JSON.stringify({
    grid: {
      root: {
        type: 'branch',
        data: [
          { type: 'leaf', data: { ...left, id: '1' }, size: 578 },
          { type: 'leaf', data: { ...right, id: '2' }, size: 622 },
        ],
        size: 926,
      },
      width: 1200,
      height: 926,
      orientation: 'HORIZONTAL',
    },
    panels: {
      'panel.grid': PANEL('panel.grid', 'grid'),
      'panel.lookup': PANEL('panel.lookup', 'lookup'),
      'panel.ai_translation': PANEL('panel.ai_translation', 'aiTranslation'),
    },
    activeGroup: '1',
  })
}

const GRID_ALONE: Leaf = { views: ['panel.grid'], activeView: 'panel.grid' }
const AI_ALONE: Leaf = { views: ['panel.ai_translation'], activeView: 'panel.ai_translation' }
const AI_OVER_LOOKUP: Leaf = { views: ['panel.lookup', 'panel.ai_translation'], activeView: 'panel.ai_translation' }
const GRID_OVER_LOOKUP: Leaf = { views: ['panel.grid', 'panel.lookup'], activeView: 'panel.grid' }

async function settle(): Promise<void> {
  await flushPromises()
  await new Promise((resolve) => setTimeout(resolve, 0))
  await flushPromises()
}

let host: ReturnType<typeof mount> | null = null

/** The dock lives under `<KeepAlive>` and only while the Workspace is the mode on screen, as in `App.vue`. */
async function mountApp(saved: string): Promise<void> {
  const Host = defineComponent({
    render: () => h(KeepAlive, () => (currentMode.value === 'workspace' ? h(WorkspaceDock, { savedLayout: saved }) : null)),
  })
  host = mount(Host, { attachTo: document.body })
  await settle()
}

/** What a user can see: the word heads a Lookup record that is attached and not a covered tab. */
function shownHeadword(): string | undefined {
  return document.querySelector('.lookup-headword')?.textContent.trim()
}

async function pressEnterOn(word: string): Promise<void> {
  quickLookup.mockResolvedValue({
    response: {
      route: 'zh',
      query_truncated: false,
      layers_loaded: true,
      skipped: [],
      groups: [
        {
          id: 'zh_vi',
          status: 'rows',
          rows: [{ headword: word, headword_simp: null, reading: null, gloss: 'g', source_code: 's', source_name: 'S', source_count: 1 }],
          has_more: false,
          incomplete: false,
          error: null,
        },
      ],
    },
    error: null,
  })
  enterPaletteLookupMode()
  setPaletteQuery(word)
  await settle()
  paletteCommandDeps({ runLookup: lookUpInPanel }).runSelectedPaletteItem?.()
  await settle()
}

function setWindow(width: number, height: number): void {
  Object.defineProperty(window, 'innerWidth', { configurable: true, value: width })
  Object.defineProperty(window, 'innerHeight', { configurable: true, value: height })
}

beforeEach(() => {
  document.documentElement.style.setProperty('--space-titlebar-height', '40px')
  document.documentElement.style.setProperty('--space-status-height', '34px')
  setWindow(1200, 1000)
  quickLookup.mockReset()
  lookupDictionary.mockReset()
  lookupDictionary.mockResolvedValue({ response: null, error: null })
  setMode('workspace')
  selectLookupTab('record')
})

afterEach(() => {
  host?.unmount()
  host = null
  closeLookupDrawer()
  setDockSuspended(false)
  document.body.innerHTML = ''
})

describe('Enter in the palette lookup list opens the Lookup panel', () => {
  it('restores a Lookup panel the user had hidden', async () => {
    await mountApp(layout(GRID_ALONE, AI_OVER_LOOKUP))
    expect(togglePanel('panel.lookup')).toBe(true)
    await settle()
    expect(visibleDockPanels.value.has('panel.lookup')).toBe(false)
    await pressEnterOn('你好')
    expect(paletteIsOpen.value).toBe(false)
    expect(visibleDockPanels.value.has('panel.lookup')).toBe(true)
    expect(shownHeadword()).toBe('你好')
  })

  it.each([
    ['the AI tab', layout(GRID_ALONE, AI_OVER_LOOKUP)],
    ['the grid tab', layout(GRID_OVER_LOOKUP, AI_ALONE)],
  ])('brings Lookup in front of %s', async (_name, saved) => {
    await mountApp(saved)
    expect(shownHeadword()).toBeUndefined()
    await pressEnterOn('你好')
    expect(shownHeadword()).toBe('你好')
  })

  it('leaves another Lookup tab for the record tab', async () => {
    await mountApp(layout(GRID_ALONE, AI_OVER_LOOKUP))
    selectLookupTab('concordance')
    await pressEnterOn('你好')
    expect(lookupTab.value).toBe('record')
  })

  it.each(['library', 'reading'] as const)('from %s, goes to a Workspace that was never opened', async (mode) => {
    setMode(mode)
    await mountApp(layout(GRID_ALONE, AI_OVER_LOOKUP))
    expect(document.querySelector('.dv-groupview')).toBeNull()
    await pressEnterOn('你好')
    expect(currentMode.value).toBe('workspace')
    expect(shownHeadword()).toBe('你好')
  })

  it('from Library, finds the Workspace dock kept alive with Lookup hidden', async () => {
    await mountApp(layout(GRID_ALONE, AI_OVER_LOOKUP))
    togglePanel('panel.lookup')
    await settle()
    setMode('library')
    await settle()
    await pressEnterOn('你好')
    expect(shownHeadword()).toBe('你好')
  })

  it('leaves Review Mode, which covers the dock', async () => {
    await mountApp(layout(GRID_ALONE, AI_OVER_LOOKUP))
    setDockSuspended(true)
    await pressEnterOn('你好')
    expect(isDockSuspended()).toBe(false)
    expect(shownHeadword()).toBe('你好')
  })

  it('opens the drawer when the window is too narrow for a docked Lookup', async () => {
    setWindow(700, 1000)
    await mountApp(layout(GRID_ALONE, AI_OVER_LOOKUP))
    expect(visibleDockPanels.value.has('panel.lookup')).toBe(false)
    await pressEnterOn('你好')
    expect(lookupDrawerIsOpen.value).toBe(true)
    expect(visibleDockPanels.value.has('panel.lookup')).toBe(false)
  })
})
