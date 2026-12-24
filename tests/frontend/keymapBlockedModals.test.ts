import { readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { parse } from 'vue/compiler-sfc'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

vi.mock('@tauri-apps/api/core', () => ({ invoke: () => Promise.resolve([]) }))

/** Modals that leave the global chords running today. Each entry fails once it stops being true. */
const NOT_BLOCKED: Record<string, string> = {
  historyIsOpen: 'blocks only `editor.clear_source_cuts`, on purpose; see `editorClearSourceCuts.ts`',
  conventionImportIsOpen: 'opens on top of the convention manager, whose own flag already blocks',
}

interface TemplateNode {
  type: number
  props?: { type: number; name: string; value?: { content: string }; exp?: { content: string } }[]
  children?: unknown[]
}

const ELEMENT = 1
const ATTRIBUTE = 6
const DIRECTIVE = 7

/** The `v-if` expression that shows each `aria-modal="true"` element, `null` when it has none. */
function modalConditions(sfc: string): (string | null)[] {
  const found: (string | null)[] = []
  const walk = (node: TemplateNode, inherited: string | null): void => {
    const props = node.type === ELEMENT ? (node.props ?? []) : []
    const shown = props.find((p) => p.type === DIRECTIVE && p.name === 'if')?.exp?.content ?? inherited
    if (props.some((p) => p.type === ATTRIBUTE && p.name === 'aria-modal' && p.value?.content === 'true')) {
      found.push(shown)
    }
    for (const child of node.children ?? []) {
      if (typeof child === 'object' && child !== null) walk(child as TemplateNode, shown)
    }
  }
  const ast = parse(sfc).descriptor.template?.ast
  if (ast) walk(ast as unknown as TemplateNode, null)
  return found
}

function blockedFlags(): Set<string> {
  const source = readFileSync('src/keymapBlocked.ts', 'utf8')
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\/\/.*$/gm, '')
  const start = source.indexOf('export function keymapIsBlocked(')
  expect(start).toBeGreaterThan(-1)
  return new Set([...source.slice(start).matchAll(/\b(\w+)\.value\b/g)].map((m) => m[1] as string))
}

const modals = readdirSync('src', { recursive: true, encoding: 'utf8' })
  .filter((file) => file.endsWith('.vue'))
  .flatMap((file) =>
    modalConditions(readFileSync(join('src', file), 'utf8')).map((condition) => ({
      file,
      flag: condition?.match(/^\w+/)?.[0] ?? null,
    })),
  )

describe('global chords behind an aria-modal layer', () => {
  it('every modal is in keymapIsBlocked or exempted by name', () => {
    const blocked = blockedFlags()
    expect(modals.length).toBeGreaterThanOrEqual(20)
    const missing = modals.filter(({ flag }) => flag === null || (!blocked.has(flag) && !(flag in NOT_BLOCKED)))
    expect(missing).toEqual([])
  })

  it('every exemption names a modal that is still not blocked', () => {
    const blocked = blockedFlags()
    const flags = new Set(modals.map(({ flag }) => flag))
    expect(Object.keys(NOT_BLOCKED).filter((flag) => !flags.has(flag) || blocked.has(flag))).toEqual([])
  })

  it('reads the flag from the element itself or from its nearest ancestor, never from a comment', () => {
    expect(
      modalConditions(
        '<template><!-- <i v-if="x" aria-modal="true" /> --><b v-if="own" aria-modal="true" />' +
          '<div v-if="outer"><p><s aria-modal="true" /></p></div><u aria-modal="true" /></template>',
      ),
    ).toEqual(['own', 'outer', null])
  })
})

describe('the reading overlays and the Lookup drawer', () => {
  let detach: (() => void) | null = null

  beforeEach(() => {
    vi.resetModules()
    Object.defineProperty(navigator, 'platform', { value: 'MacIntel', configurable: true })
  })

  afterEach(() => {
    detach?.()
    detach = null
  })

  async function setup() {
    const commands = await import('../../src/commands')
    const modes = await import('../../src/modes/modeState')
    const reading = await import('../../src/modes/readingState')
    const drawer = await import('../../src/layout/lookupDrawerState')
    const { keymapIsBlocked } = await import('../../src/keymapBlocked')
    const ran = { theme: vi.fn(), pin: vi.fn(), concordance: vi.fn(), palette: vi.fn() }
    commands.installCommands({
      isMac: true,
      setMode: modes.setMode,
      toggleReadingTheme: ran.theme,
      toggleLookupPin: ran.pin,
      openTmConcordance: ran.concordance,
      openPalette: ran.palette,
    })
    detach = commands.attachKeyboard(document, { isBlocked: keymapIsBlocked })
    const press = (code: string, init: KeyboardEventInit = {}) =>
      document.body.dispatchEvent(new KeyboardEvent('keydown', { code, bubbles: true, ...init }))
    return { modes, reading, drawer, ran, press }
  }

  it.each([
    ['openTableOfContents', 'closeTableOfContents'],
    ['openReadingMarks', 'closeReadingMarks'],
  ] as const)('%s stops the chords behind it until it closes', async (open, close) => {
    const { modes, reading, ran, press } = await setup()
    modes.setMode('reading')
    press('KeyD')
    expect(ran.theme).toHaveBeenCalledTimes(1)

    await reading[open]()
    press('KeyD')
    press('KeyK', { metaKey: true })
    expect(ran.theme).toHaveBeenCalledTimes(1)
    expect(ran.palette).not.toHaveBeenCalled()

    reading[close]()
    press('KeyD')
    expect(ran.theme).toHaveBeenCalledTimes(2)
  })

  it('a table of contents left open does not block the chords of another mode', async () => {
    const { modes, reading, ran, press } = await setup()
    modes.setMode('reading')
    await reading.openTableOfContents()
    modes.setMode('workspace')
    expect(reading.readingTocOpen.value).toBe(true)
    press('KeyK', { metaKey: true })
    expect(ran.palette).toHaveBeenCalledTimes(1)
  })

  it('the drawer blocks the workspace chords and keeps those of the Lookup panel it holds', async () => {
    const { modes, drawer, ran, press } = await setup()
    modes.setMode('workspace')
    drawer.openLookupDrawer()
    press('KeyK', { metaKey: true })
    press('Digit1', { metaKey: true })
    expect(ran.palette).not.toHaveBeenCalled()
    expect(modes.currentMode.value).toBe('workspace')

    press('KeyD', { metaKey: true })
    press('F3')
    expect(ran.pin).toHaveBeenCalledTimes(1)
    expect(ran.concordance).toHaveBeenCalledTimes(1)

    drawer.closeLookupDrawer()
    press('KeyK', { metaKey: true })
    expect(ran.palette).toHaveBeenCalledTimes(1)
  })
})
