/** The search box of the Dictionary tab. Only the IPC adapters are faked; panel, commands and state are real. */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import type { VueWrapper } from '@vue/test-utils'
import type { QuickGroup, QuickLookupResponse, QuickRow } from '../../src/config/dict'
import { group as sourceGroup, hit, response, sense } from './support/lookupFixtures'

const quickLookup = vi.fn()
const lookupDictionary = vi.fn()
const pinEntry = vi.fn()

vi.mock('../../src/config/dict', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/dict')>()),
  quickLookup: (...args: unknown[]) => quickLookup(...args),
  lookupDictionary: (...args: unknown[]) => lookupDictionary(...args),
}))
vi.mock('../../src/config/pinned', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/pinned')>()),
  pinEntry: (...args: unknown[]) => pinEntry(...args),
}))
vi.mock('../../src/config/bootstrap', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/bootstrap')>()),
  putConfig: () => Promise.resolve(null),
}))

function row(headword: string, gloss: string): QuickRow {
  return { headword, headword_simp: null, reading: 'ni3', gloss, source_code: 'cvdict', source_name: 'CVDict', source_count: 1 }
}

function group(id: QuickGroup['id'], rows: QuickRow[], extra: Partial<QuickGroup> = {}): QuickGroup {
  return { id, status: rows.length > 0 ? 'rows' : 'empty', rows, has_more: false, incomplete: false, error: null, ...extra }
}

function quick(groups: QuickGroup[], extra: Partial<QuickLookupResponse> = {}) {
  return { response: { route: 'en', query_truncated: false, layers_loaded: true, skipped: [], groups, ...extra }, error: null }
}

function record(headword: string) {
  return {
    response: response([sourceGroup('core', 'cvdict', 'CVDict', [hit('cvdict', 1, headword, null)])], {
      core: [sense(1, 1, `nghia-${headword}`)],
    }),
    error: null,
  }
}

const TWO_ROWS = quick([group('pinyin', [row('你好', 'xin chào'), row('你们', 'các bạn')]), group('vi_zh', []), group('en_vi', [])])

function deferred<T>() {
  let resolve!: (value: T) => void
  const promise = new Promise<T>((r) => (resolve = r))
  return { promise, resolve }
}

async function setup() {
  vi.resetModules()
  const commands = await import('../../src/commands')
  const search = await import('../../src/panels/lookupSearchState')
  const history = await import('../../src/panels/lookupHistoryState')
  const lookup = await import('../../src/panels/lookupPanelState')
  const palette = await import('../../src/paletteLookupState')
  const sources = await import('../../src/panels/dictSourcesState')
  let selection = ''
  commands.installCommands({
    setMode: vi.fn(),
    isMac: true,
    runLookup: search.runLookupInRecord,
    currentSelection: () => selection,
    selectLookupTab: history.selectLookupTab,
    toggleLookupPin: search.toggleVisibleLookupPin,
    openLookupSearchResult: search.openLookupSearchResult,
  } as unknown as import('../../src/commands').CommandDeps)
  const Panel = (await import('../../src/panels/LookupPanel.vue')).default
  const w: VueWrapper = mount(Panel, { attachTo: document.body, props: { params: {} } as never })
  await flushPromises()
  const selectInSource = async (text: string) => {
    selection = text
    commands.dispatch('lookup.lookup_selection')
    await flushPromises()
  }
  return { commands, search, history, lookup, palette, sources, w, selectInSource }
}

const INPUT = '[data-lookup-search-input]'
const ROW = '[data-lookup-search-row]'
const PREVIEW = '[data-lookup-search-preview]'

async function type(w: VueWrapper, value: string) {
  await w.get(INPUT).setValue(value)
  await flushPromises()
}

async function press(w: VueWrapper, key: string) {
  await w.get(INPUT).trigger('keydown', { key })
  await flushPromises()
}

const recordShown = (w: VueWrapper) => (w.get('#lookup-tabpanel').element as HTMLElement).style.display !== 'none'
const currentRow = (w: VueWrapper) => w.get(`${ROW}[aria-selected="true"]`).text()

beforeEach(() => {
  document.body.innerHTML = ''
  Element.prototype.scrollIntoView = vi.fn()
  pinEntry.mockReset().mockResolvedValue({ entries: [], error: null })
  quickLookup.mockReset().mockResolvedValue(TWO_ROWS)
  lookupDictionary.mockReset().mockImplementation((q: string) => Promise.resolve(record(q)))
})

afterEach(() => {
  document.body.innerHTML = ''
})

describe('search box of the Dictionary tab', () => {
  it('shares one row with the sources button and stands before it', async () => {
    const { w } = await setup()
    const children = Array.from(w.get('[data-lookup-search-input]').element.parentElement?.children ?? [])
    expect(children[0]?.hasAttribute('data-lookup-search-input')).toBe(true)
    expect(children[1]?.querySelector('[data-sources-trigger]')).not.toBeNull()
  })

  it('stands on the Dictionary tab only, and keeps text and results across a tab change', async () => {
    const { w, commands } = await setup()
    await type(w, 'nihao')
    commands.dispatch('lookup.select_tab_history')
    await flushPromises()
    expect(w.find(INPUT).exists()).toBe(false)
    expect(w.find(ROW).exists()).toBe(false)
    expect(recordShown(w)).toBe(true)
    commands.dispatch('lookup.select_tab_record')
    await flushPromises()
    expect((w.get(INPUT).element as HTMLInputElement).value).toBe('nihao')
    expect(w.findAll(ROW)).toHaveLength(2)
    expect(quickLookup).toHaveBeenCalledTimes(1)
  })

  it('sends the trimmed text once, replaces the record with the rows and previews the first', async () => {
    const { w, history } = await setup()
    await type(w, ' nihao ')
    expect(quickLookup.mock.calls).toEqual([['nihao']])
    expect(recordShown(w)).toBe(false)
    expect((w.get('.lookup-head').element as HTMLElement).style.display).toBe('none')
    expect(currentRow(w)).toContain('你好')
    expect(w.get(PREVIEW).text()).toContain('nghia-你好')
    expect(history.lookupHistory.value).toHaveLength(0)
  })

  it('arrows move the row and the preview without writing history', async () => {
    const { w, history } = await setup()
    await type(w, 'nihao')
    await press(w, 'ArrowDown')
    expect(currentRow(w)).toContain('你们')
    expect(w.get(PREVIEW).text()).toContain('nghia-你们')
    expect(w.get(INPUT).attributes('aria-activedescendant')).toBe(w.get(`${ROW}[aria-selected="true"]`).attributes('id'))
    await press(w, 'ArrowUp')
    expect(currentRow(w)).toContain('你好')
    expect(history.lookupHistory.value).toHaveLength(0)
  })

  it('Enter opens the record in place with exactly one history entry; a second Enter does nothing', async () => {
    const { w, history } = await setup()
    await type(w, 'nihao')
    await press(w, 'Enter')
    expect(recordShown(w)).toBe(true)
    expect(w.find(ROW).exists()).toBe(false)
    expect(w.get('.lookup-headword').text()).toBe('你好')
    expect(w.get('#lookup-tabpanel').text()).toContain('nghia-你好')
    await press(w, 'Enter')
    expect(recordShown(w)).toBe(true)
    expect(history.lookupHistory.value.map((h) => [h.query, h.count])).toEqual([['你好', 1]])
  })

  it('a click on a row opens that row', async () => {
    const { w, history } = await setup()
    await type(w, 'nihao')
    const second = w.findAll(ROW)[1]
    await second.trigger('mousedown')
    await second.trigger('click')
    await flushPromises()
    expect(w.get('.lookup-headword').text()).toBe('你们')
    expect(history.lookupHistory.value.map((h) => h.query)).toEqual(['你们'])
  })

  it('Enter does nothing while a newer query is in flight, and an older late reply is dropped', async () => {
    const { w, lookup } = await setup()
    const old = deferred<unknown>()
    const fresh = deferred<unknown>()
    quickLookup.mockReturnValueOnce(old.promise).mockReturnValueOnce(fresh.promise)
    await type(w, 'ni')
    await type(w, 'nihao')
    await press(w, 'Enter')
    expect(lookup.currentQuery.value).toBeNull()
    fresh.resolve(quick([group('pinyin', [row('你好', 'mới')])]))
    await flushPromises()
    old.resolve(quick([group('pinyin', [row('泥', 'cũ')])]))
    await flushPromises()
    expect(w.findAll(ROW).map((r) => r.text())).toEqual([expect.stringContaining('你好')])
  })

  it('sends nothing while an IME composition is open', async () => {
    const { w } = await setup()
    const el = w.get(INPUT).element as HTMLInputElement
    el.value = 'ni'
    el.dispatchEvent(new InputEvent('input', { isComposing: true }))
    await flushPromises()
    expect(quickLookup).not.toHaveBeenCalled()
    expect(recordShown(w)).toBe(true)
    el.value = '你'
    await w.get(INPUT).trigger('compositionend')
    await flushPromises()
    expect(quickLookup.mock.calls).toEqual([['你']])
  })

  it('a word selected in the source shows its record and keeps the typed text; ArrowDown or a press brings the list back', async () => {
    const { w, selectInSource } = await setup()
    await type(w, 'nihao')
    await selectInSource('走廊')
    expect(recordShown(w)).toBe(true)
    expect(w.get('.lookup-headword').text()).toBe('走廊')
    expect((w.get(INPUT).element as HTMLInputElement).value).toBe('nihao')
    await press(w, 'ArrowDown')
    expect(recordShown(w)).toBe(false)
    expect(currentRow(w)).toContain('你好')
    await selectInSource('走廊')
    await w.get(INPUT).trigger('mousedown')
    expect(recordShown(w)).toBe(false)
  })

  it('Esc and an emptied box bring the previous record back; Esc reaches the surroundings only when no list is open', async () => {
    const { w, selectInSource } = await setup()
    const outer = vi.fn()
    document.body.addEventListener('keydown', outer)
    await selectInSource('走廊')
    await type(w, 'nihao')
    await press(w, 'Escape')
    expect(recordShown(w)).toBe(true)
    expect(outer).not.toHaveBeenCalled()
    await press(w, 'Escape')
    expect(outer).toHaveBeenCalledTimes(1)
    document.body.removeEventListener('keydown', outer)
    await type(w, 'nihao')
    await type(w, '')
    expect(recordShown(w)).toBe(true)
    expect(w.get('.lookup-headword').text()).toBe('走廊')
  })

  it('Mod+D never pins the record behind the list and says so on screen', async () => {
    const { w, commands, history, selectInSource } = await setup()
    await selectInSource('走廊')
    await type(w, 'nihao')
    commands.dispatch('lookup.toggle_pin')
    await flushPromises()
    expect(pinEntry).not.toHaveBeenCalled()
    const { t } = await import('../../src/i18n')
    const notice = w.findAll('.lookup-banner').filter((b) => b.element.closest('#lookup-tabpanel') === null)
    expect(notice.map((b) => b.text())).toEqual([t(history.pinNoticeKey.value ?? 'missing')])
    await press(w, 'Escape')
    commands.dispatch('lookup.toggle_pin')
    await flushPromises()
    expect(pinEntry).toHaveBeenCalledTimes(1)
  })

  it('a Work switch clears the text and the results', async () => {
    const { w } = await setup()
    await type(w, 'nihao')
    const { resetWorkScopedState } = await import('../../src/workScopedState')
    resetWorkScopedState()
    await flushPromises()
    expect((w.get(INPUT).element as HTMLInputElement).value).toBe('')
    expect(w.find(ROW).exists()).toBe(false)
    expect(recordShown(w)).toBe(true)
  })

  it('the Mod+K box and this box do not share a query, a cursor or results', async () => {
    const { w, palette, search } = await setup()
    await type(w, 'nihao')
    await press(w, 'ArrowDown')
    palette.enterPaletteLookup()
    expect(search.lookupSearch.rows.value).toHaveLength(2)
    quickLookup.mockResolvedValue(quick([group('en_vi', [row('an', 'một')])]))
    await palette.queryPaletteLookup('an')
    expect(palette.paletteLookupRows.value.map((r) => r.row.headword)).toEqual(['an'])
    expect(palette.paletteLookupCursor.value).toBe(0)
    expect(currentRow(w)).toContain('你们')
  })

  it('names loading, an empty answer, a failure, a missing reply and an outdated group', async () => {
    const { w } = await setup()
    const { t } = await import('../../src/i18n')
    const slow = deferred<unknown>()
    quickLookup.mockReturnValueOnce(slow.promise)
    await type(w, 'a')
    expect(w.text()).toContain(t('palette.lookup.loading'))
    slow.resolve(quick([group('pinyin', []), group('en_vi', [])]))
    await flushPromises()
    expect(w.text()).toContain(t('palette.lookup.no_results'))
    quickLookup.mockResolvedValueOnce({ response: null, error: { code: 'dict.x', message_key: 'error.unknown', params: {} } })
    await type(w, 'b')
    expect(w.text()).toContain(t('palette.lookup.error'))
    expect(w.text()).not.toContain(t('palette.lookup.no_results'))
    quickLookup.mockResolvedValueOnce({ response: null, error: null })
    await type(w, 'c')
    expect(w.text()).toContain(t('palette.lookup.unavailable'))
    quickLookup.mockResolvedValueOnce(
      quick([group('pinyin', [], { status: 'outdated_dictionary' }), group('en_vi', [row('an', 'một')], { has_more: true })]),
    )
    await type(w, 'd')
    expect(w.text()).toContain(t('palette.lookup.group_outdated'))
    expect(w.text()).toContain(t('palette.lookup.group_more'))
    expect(w.findAll(ROW)).toHaveLength(1)
  })

  it('switching a source off asks the typed query again and leaves the list open', async () => {
    const { w, sources, selectInSource } = await setup()
    await selectInSource('走廊')
    await type(w, 'nihao')
    const { source } = await import('./support/lookupFixtures')
    vi.spyOn(await import('../../src/config/dict'), 'listDictSources').mockResolvedValue({
      sources: [source('cvdict', 'CVDict', 'core')],
      skipped: [],
      error: null,
    })
    await sources.loadDictSources('')
    sources.toggleDictSource('cvdict')
    await flushPromises()
    expect(quickLookup.mock.calls).toEqual([['nihao'], ['nihao']])
    expect(recordShown(w)).toBe(false)
  })
})

describe('Auto-Lookup while the list hides the record', () => {
  it('selecting the hidden word again in the source brings its record back; a release elsewhere leaves the list', async () => {
    const { w, commands, search, selectInSource } = await setup()
    const { attachSelectionWatcher, registerSelectionSurface } = await import('../../src/panels/selectionContract')
    await selectInSource('走廊')
    const source = document.createElement('p')
    source.textContent = '走廊'
    document.body.append(source)
    const release = registerSelectionSurface(source, 'source')
    const detach = attachSelectionWatcher(document, () => {
      commands.dispatch('lookup.lookup_selection')
    })
    await type(w, 'nihao')
    const text = source.firstChild as Text
    window.getSelection()?.setBaseAndExtent(text, 0, text, 2)

    w.findAll(ROW)[1].element.dispatchEvent(new MouseEvent('mouseup', { bubbles: true, detail: 1 }))
    await flushPromises()
    expect(search.lookupSearchIsShowing.value).toBe(true)

    source.dispatchEvent(new MouseEvent('mouseup', { bubbles: true, detail: 1 }))
    await flushPromises()
    expect(recordShown(w)).toBe(true)
    expect(w.get('.lookup-headword').text()).toBe('走廊')
    await type(w, 'nihao')
    commands.dispatch('lookup.select_tab_history')
    const lookups = lookupDictionary.mock.calls.length
    source.dispatchEvent(new MouseEvent('mouseup', { bubbles: true, detail: 1 }))
    await flushPromises()
    expect(lookupDictionary).toHaveBeenCalledTimes(lookups)
    detach()
    release()
  })
})
