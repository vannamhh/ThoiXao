import { beforeEach, describe, expect, it, vi } from 'vitest'
import viMessages from '../../src/i18n/vi.json'

const putConfigMock = vi.fn()

vi.mock('../../src/config/bootstrap', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../src/config/bootstrap')>()),
  putConfig: (...args: unknown[]) => putConfigMock(...args),
  deleteConfig: vi.fn().mockResolvedValue(null),
  bootstrapShortcutRowIds: { value: [] as string[] },
}))

async function fresh() {
  vi.resetModules()
  Object.defineProperty(navigator, 'platform', { value: 'MacIntel', configurable: true })
  const commands = await import('../../src/commands')
  commands.installCommands({ isMac: true, setMode: () => {} })
  const state = await import('../../src/config/shortcutsState')
  return { commands, state }
}

type State = Awaited<ReturnType<typeof fresh>>['state']

function assign(state: State, id: string, event: Record<string, unknown>): void {
  const row = document.createElement('div')
  row.setAttribute('data-command-id', id)
  const cell = document.createElement('span')
  cell.setAttribute('data-key-cell', '')
  cell.tabIndex = 0
  row.appendChild(cell)
  document.body.appendChild(row)
  row.addEventListener('focusin', state.aimRowFrom)
  cell.focus()
  state.captureShortcut()
  expect(state.handleCaptureKey(event as never)).toBe(true)
}

describe('màn Phím tắt báo hợp âm không chạy trong ô bản dịch', () => {
  beforeEach(() => {
    document.body.innerHTML = ''
    putConfigMock.mockReset().mockResolvedValue(null)
  })

  it('R9: F5 được ghi và hiện trong bảng', async () => {
    const { state } = await fresh()
    assign(state, 'editor.next_unconfirmed', { code: 'F5' })
    expect(putConfigMock.mock.calls.map((c) => [c[1], c[2]])).toEqual([['editor.next_unconfirmed', 'F5']])
    expect(state.shortcutRows.value.find((r) => r.id === 'editor.next_unconfirmed')!.display).toEqual(['F5'])
  })

  it('R10: Alt+N cho lệnh có cờ hiện câu báo có nêu Enter', async () => {
    const { state } = await fresh()
    assign(state, 'editor.next_unconfirmed', { code: 'KeyN', altKey: true })
    expect(state.shortcutNotice.value?.key).toBe('shortcuts.not_in_cell')
    expect(viMessages['shortcuts.not_in_cell']).toContain('Enter')
    expect(viMessages['shortcuts.not_in_cell']).toContain('⇧Enter')
    expect(putConfigMock).toHaveBeenCalledOnce()
  })

  it('R8: gán Enter cho lệnh có cờ không báo not_in_cell; trùng phím vẫn báo xung đột', async () => {
    const { state } = await fresh()
    assign(state, 'editor.next_unconfirmed', { code: 'Enter' })
    expect(state.shortcutNotice.value?.key).toBe('shortcuts.conflict')

    assign(state, 'editor.confirm_segment', { code: 'Enter', metaKey: true })
    expect(state.shortcutNotice.value).toBeNull()

    assign(state, 'editor.next_unconfirmed', { code: 'Enter' })
    expect(state.shortcutNotice.value).toBeNull()
    expect(putConfigMock.mock.calls.at(-1)?.slice(1, 3)).toEqual(['editor.next_unconfirmed', 'Enter'])
  })

  it('R11: F2 và ⌘X cho lệnh có cờ xoá câu báo, Alt+J cho lệnh không cờ không báo', async () => {
    const { state } = await fresh()
    assign(state, 'editor.next_segment', { code: 'KeyN', altKey: true })
    expect(state.shortcutNotice.value?.key).toBe('shortcuts.not_in_cell')
    assign(state, 'editor.next_unconfirmed', { code: 'F2' })
    expect(state.shortcutNotice.value).toBeNull()
    assign(state, 'editor.prev_segment', { code: 'KeyB', altKey: true })
    expect(state.shortcutNotice.value?.key).toBe('shortcuts.not_in_cell')
    assign(state, 'editor.prev_unconfirmed', { code: 'KeyX', metaKey: true })
    expect(state.shortcutNotice.value).toBeNull()
    assign(state, 'editor.sentence_menu.open', { code: 'KeyJ', altKey: true })
    expect(state.shortcutNotice.value).toBeNull()
  })

  it('IME keyCode 229 lúc đang bắt phím tiếp tục chờ, không gán và không báo key_unknown', async () => {
    const { state } = await fresh()
    const row = document.createElement('div')
    row.setAttribute('data-command-id', 'editor.next_unconfirmed')
    const cell = document.createElement('span')
    cell.setAttribute('data-key-cell', '')
    cell.tabIndex = 0
    row.appendChild(cell)
    document.body.appendChild(row)
    row.addEventListener('focusin', state.aimRowFrom)
    cell.focus()
    state.captureShortcut()

    expect(state.handleCaptureKey({ code: 'Enter', keyCode: 229 })).toBe(false)
    expect(state.captureIsArmed.value).toBe(true)
    expect(state.shortcutNotice.value?.key).toBe('shortcuts.capturing')
    expect(putConfigMock).not.toHaveBeenCalled()
  })
})
