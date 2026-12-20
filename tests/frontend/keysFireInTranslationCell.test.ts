import { describe, expect, it, vi } from 'vitest'
import { createRegistry } from '../../src/commands/registry'
import { createKeymap } from '../../src/commands/keys'
import type { ChordEvent } from '../../src/commands/keys'

const TRANSLATION_CELL = { tagName: 'SPAN', isContentEditable: true }

function enterIn(target: object, mods: Partial<ChordEvent> = {}) {
  const preventDefault = vi.fn()
  const event: ChordEvent = { code: 'Enter', target, preventDefault, ...mods }
  return { event, preventDefault }
}

describe('Enter mặc định và gán lại cho editor.confirm_segment (R1–R7)', () => {
  it('R1: mặc định, Enter trong ô bản dịch xác nhận câu và preventDefault qua installCommands thật', async () => {
    vi.resetModules()
    const commands = await import('../../src/commands')
    const confirmSegment = vi.fn()
    const keymap = commands.installCommands({
      isMac: true,
      setMode: () => {},
      confirmSegment,
    })
    const { event, preventDefault } = enterIn(TRANSLATION_CELL)

    expect(keymap.handle(event)).toBe(true)
    expect(confirmSegment).toHaveBeenCalledOnce()
    expect(preventDefault).toHaveBeenCalledOnce()
  })

  it('R2: mặc định, Shift+Enter trong ô bản dịch nhường để xuống dòng và không gọi library.continue_translation', async () => {
    vi.resetModules()
    const commands = await import('../../src/commands')
    const confirmSegment = vi.fn()
    const continueCurrentLibraryTranslation = vi.fn()
    const keymap = commands.installCommands({
      isMac: true,
      setMode: () => {},
      confirmSegment,
      continueCurrentLibraryTranslation,
    })
    const { event, preventDefault } = enterIn(TRANSLATION_CELL, { shiftKey: true })

    expect(keymap.handle(event)).toBe(false)
    expect(confirmSegment).not.toHaveBeenCalled()
    expect(continueCurrentLibraryTranslation).not.toHaveBeenCalled()
    expect(preventDefault).not.toHaveBeenCalled()

    const outside = enterIn({ tagName: 'DIV', isContentEditable: false }, { shiftKey: true })
    expect(keymap.handle(outside.event)).toBe(true)
    expect(continueCurrentLibraryTranslation).toHaveBeenCalledOnce()
  })

  it.each([
    ['button', { tagName: 'BUTTON', isContentEditable: false }],
    ['link', { tagName: 'A', isContentEditable: false }],
    ['thẻ Thư viện', { tagName: 'DIV', isContentEditable: false }],
    ['hàng Chương', { tagName: 'LI', isContentEditable: false }],
    ['câu Chế độ đọc', { tagName: 'P', isContentEditable: false }],
    ['strip', { tagName: 'DIV' }],
    ['body', { tagName: 'BODY' }],
  ])('R3: mặc định, Enter ngoài ô bản dịch (%s) trả false và không preventDefault', async (_label, target) => {
    vi.resetModules()
    const commands = await import('../../src/commands')
    const confirmSegment = vi.fn()
    const keymap = commands.installCommands({
      isMac: true,
      setMode: () => {},
      confirmSegment,
    })
    const { event, preventDefault } = enterIn(target)

    expect(keymap.handle(event)).toBe(false)
    expect(confirmSegment).not.toHaveBeenCalled()
    expect(preventDefault).not.toHaveBeenCalled()
  })

  it.each([
    ['input', { tagName: 'INPUT', type: 'text' }],
    ['textarea', { tagName: 'TEXTAREA' }],
  ])('R4: mặc định, Enter trong %s trả false và không xác nhận', async (_label, target) => {
    vi.resetModules()
    const commands = await import('../../src/commands')
    const confirmSegment = vi.fn()
    const keymap = commands.installCommands({
      isMac: true,
      setMode: () => {},
      confirmSegment,
    })
    const { event, preventDefault } = enterIn(target)

    expect(keymap.handle(event)).toBe(false)
    expect(confirmSegment).not.toHaveBeenCalled()
    expect(preventDefault).not.toHaveBeenCalled()
  })

  it.each([
    ['isComposing: true', { isComposing: true }],
    ['keyCode: 229', { keyCode: 229 }],
  ])('R5: IME (%s) trong ô bản dịch không xác nhận và không preventDefault', async (_label, mods) => {
    vi.resetModules()
    const commands = await import('../../src/commands')
    const confirmSegment = vi.fn()
    const keymap = commands.installCommands({
      isMac: true,
      setMode: () => {},
      confirmSegment,
    })
    const { event, preventDefault } = enterIn(TRANSLATION_CELL, mods)

    expect(keymap.handle(event)).toBe(false)
    expect(confirmSegment).not.toHaveBeenCalled()
    expect(preventDefault).not.toHaveBeenCalled()
  })

  it('R6: giữ phím Enter (repeat: true) trong ô chặn mặc định nhưng không xác nhận lặp', async () => {
    vi.resetModules()
    const commands = await import('../../src/commands')
    const confirmSegment = vi.fn()
    const keymap = commands.installCommands({
      isMac: true,
      setMode: () => {},
      confirmSegment,
    })
    const { event, preventDefault } = enterIn(TRANSLATION_CELL, { repeat: true })

    expect(keymap.handle(event)).toBe(true)
    expect(preventDefault).toHaveBeenCalledOnce()
    expect(confirmSegment).not.toHaveBeenCalled()
  })

  it('R7: gán lại sang Mod+Enter ⇒ Enter trần trả false (xuống dòng), Mod+Enter xác nhận', async () => {
    vi.resetModules()
    const commands = await import('../../src/commands')
    const confirmSegment = vi.fn()
    const keymap = commands.installCommands({
      isMac: true,
      setMode: () => {},
      confirmSegment,
      bindings: { 'editor.confirm_segment': ['Mod+Enter'] },
    })
    const bare = enterIn(TRANSLATION_CELL)
    expect(keymap.handle(bare.event)).toBe(false)
    expect(bare.preventDefault).not.toHaveBeenCalled()
    expect(confirmSegment).not.toHaveBeenCalled()

    const mod = enterIn(TRANSLATION_CELL, { metaKey: true })
    expect(keymap.handle(mod.event)).toBe(true)
    expect(mod.preventDefault).toHaveBeenCalledOnce()
    expect(confirmSegment).toHaveBeenCalledOnce()
  })

  it('R7: gán lại sang Shift+Enter ⇒ Enter trần trả false, Shift+Enter xác nhận trong ô và nhường input ngoài lưới', async () => {
    vi.resetModules()
    const commands = await import('../../src/commands')
    const confirmSegment = vi.fn()
    const keymap = commands.installCommands({
      isMac: true,
      setMode: () => {},
      confirmSegment,
      bindings: { 'editor.confirm_segment': ['Shift+Enter'], 'library.continue_translation': [] },
    })

    const bare = enterIn(TRANSLATION_CELL)
    expect(keymap.handle(bare.event)).toBe(false)
    expect(bare.preventDefault).not.toHaveBeenCalled()

    const shift = enterIn(TRANSLATION_CELL, { shiftKey: true })
    expect(keymap.handle(shift.event)).toBe(true)
    expect(confirmSegment).toHaveBeenCalledOnce()
    expect(shift.preventDefault).toHaveBeenCalledOnce()

    const composing = enterIn(TRANSLATION_CELL, { shiftKey: true, isComposing: true })
    expect(keymap.handle(composing.event)).toBe(false)
    expect(confirmSegment).toHaveBeenCalledOnce()

    const inInput = enterIn({ tagName: 'INPUT', type: 'text' }, { shiftKey: true })
    expect(keymap.handle(inInput.event)).toBe(false)
    expect(inInput.preventDefault).not.toHaveBeenCalled()
    expect(confirmSegment).toHaveBeenCalledOnce()
  })
})

describe('quy tắc Enter và Shift+Enter cho lệnh khai firesInEditingHost', () => {
  function keymapWith(chord: string, firesInEditingHost: boolean) {
    const registry = createRegistry()
    const run = vi.fn()
    registry.register({ id: 'x.confirm', labelKey: 'command.x.confirm', run, keys: [chord], firesInEditingHost })
    return { keymap: createKeymap(registry, { isMac: true }), run }
  }

  it('Enter trần của lệnh có cờ bắn trong ô bản dịch và nhường phần tử ngoài ô', () => {
    const { keymap, run } = keymapWith('Enter', true)
    const inCell = enterIn(TRANSLATION_CELL)

    expect(keymap.handle(inCell.event)).toBe(true)
    expect(run).toHaveBeenCalledOnce()
    expect(inCell.preventDefault).toHaveBeenCalledOnce()

    const onButton = enterIn({ tagName: 'BUTTON', isContentEditable: false })
    expect(keymap.handle(onButton.event)).toBe(false)
    expect(run).toHaveBeenCalledOnce()
    expect(onButton.preventDefault).not.toHaveBeenCalled()
  })

  it('Enter trần của lệnh không khai cờ vẫn nhường ô bản dịch', () => {
    const { keymap, run } = keymapWith('Enter', false)
    const { event, preventDefault } = enterIn(TRANSLATION_CELL)

    expect(keymap.handle(event)).toBe(false)
    expect(run).not.toHaveBeenCalled()
    expect(preventDefault).not.toHaveBeenCalled()
  })

  it('Alt+Enter của lệnh có cờ vẫn nhường ô bản dịch', () => {
    const { keymap, run } = keymapWith('Alt+Enter', true)

    expect(keymap.handle(enterIn(TRANSLATION_CELL, { altKey: true }).event)).toBe(false)
    expect(run).not.toHaveBeenCalled()
  })

  it('Alt+Shift+Enter của lệnh có cờ vẫn nhường ô bản dịch', () => {
    const { keymap, run } = keymapWith('Alt+Shift+Enter', true)

    expect(keymap.handle(enterIn(TRANSLATION_CELL, { altKey: true, shiftKey: true }).event)).toBe(false)
    expect(run).not.toHaveBeenCalled()
  })

  it('Shift+Enter của lệnh không khai cờ vẫn nhường ô bản dịch', () => {
    const { keymap, run } = keymapWith('Shift+Enter', false)

    expect(keymap.handle(enterIn(TRANSLATION_CELL, { shiftKey: true }).event)).toBe(false)
    expect(run).not.toHaveBeenCalled()
  })

  it('Shift+Enter của lệnh có cờ chạy trong ô bản dịch', () => {
    const { keymap, run } = keymapWith('Shift+Enter', true)

    expect(keymap.handle(enterIn(TRANSLATION_CELL, { shiftKey: true }).event)).toBe(true)
    expect(run).toHaveBeenCalledOnce()
  })
})

describe('hợp âm không ⌘ của lệnh có cờ trong ô bản dịch', () => {
  function keymapWith(chord: string, flag = true) {
    const registry = createRegistry()
    const run = vi.fn()
    registry.register({ id: 'x.go', labelKey: 'command.x.go', run, keys: [chord], firesInEditingHost: flag })
    return { keymap: createKeymap(registry, { isMac: true }), run }
  }
  const press = (target: object, code: string, mods: Partial<ChordEvent> = {}) => {
    const preventDefault = vi.fn()
    return { event: { code, target, preventDefault, ...mods } as ChordEvent, preventDefault }
  }

  it('R1: F2 chạy và chặn mặc định', () => {
    const { keymap, run } = keymapWith('F2')
    const { event, preventDefault } = press(TRANSLATION_CELL, 'F2')
    expect(keymap.handle(event)).toBe(true)
    expect(run).toHaveBeenCalledOnce()
    expect(preventDefault).toHaveBeenCalledOnce()
  })

  it('R2: Alt+ArrowRight chạy', () => {
    const { keymap, run } = keymapWith('Alt+ArrowRight')
    expect(keymap.handle(press(TRANSLATION_CELL, 'ArrowRight', { altKey: true }).event)).toBe(true)
    expect(run).toHaveBeenCalledOnce()
  })

  it('R3: Alt+Shift+ArrowDown nhường ô', () => {
    const { keymap, run } = keymapWith('Alt+Shift+ArrowDown')
    expect(keymap.handle(press(TRANSLATION_CELL, 'ArrowDown', { altKey: true, shiftKey: true }).event)).toBe(false)
    expect(run).not.toHaveBeenCalled()
  })

  it('R4: Alt+N nhường ô', () => {
    const { keymap, run } = keymapWith('Alt+N')
    expect(keymap.handle(press(TRANSLATION_CELL, 'KeyN', { altKey: true }).event)).toBe(false)
    expect(run).not.toHaveBeenCalled()
  })

  it('R5: lệnh không cờ, F2 trong ô nhường, ngoài ô chạy', () => {
    const { keymap, run } = keymapWith('F2', false)
    expect(keymap.handle(press(TRANSLATION_CELL, 'F2').event)).toBe(false)
    expect(run).not.toHaveBeenCalled()
    expect(keymap.handle(press({ tagName: 'DIV', isContentEditable: false }, 'F2').event)).toBe(true)
    expect(run).toHaveBeenCalledOnce()
  })

  it('R6: ô input ngoài lưới nhường', () => {
    const { keymap, run } = keymapWith('F2')
    expect(keymap.handle(press({ tagName: 'INPUT', type: 'text' }, 'F2').event)).toBe(false)
    expect(run).not.toHaveBeenCalled()
  })

  it('R7: IME đang dựng chữ thì không chạy', () => {
    const { keymap, run } = keymapWith('F2')
    expect(keymap.handle(press(TRANSLATION_CELL, 'F2', { isComposing: true }).event)).toBe(false)
    expect(run).not.toHaveBeenCalled()
  })

  it('R1 qua installCommands thật: F2 gán cho editor.next_unconfirmed', async () => {
    vi.resetModules()
    const commands = await import('../../src/commands')
    const nextUnconfirmed = vi.fn()
    const keymap = commands.installCommands({
      isMac: true,
      setMode: () => {},
      goToNextUnconfirmed: nextUnconfirmed,
      bindings: { 'editor.next_unconfirmed': ['F2'], 'library.continue_translation': [] },
    } as never)
    const { event, preventDefault } = press(TRANSLATION_CELL, 'F2')
    expect(keymap.handle(event)).toBe(true)
    expect(nextUnconfirmed).toHaveBeenCalledOnce()
    expect(preventDefault).toHaveBeenCalledOnce()
  })
})
