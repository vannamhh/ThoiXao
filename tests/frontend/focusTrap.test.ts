import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { buttonStopsWithin, trapTab } from '../../src/commands/focusTrap'

let root: HTMLElement

function byId(id: string): HTMLElement {
  const el = document.getElementById(id)
  if (el === null) throw new Error(`no #${id}`)
  return el
}

function pressTab(shiftKey = false, stops?: (root: HTMLElement) => HTMLElement[]): KeyboardEvent {
  const event = new KeyboardEvent('keydown', { key: 'Tab', shiftKey, cancelable: true })
  trapTab(event, root, stops)
  return event
}

beforeEach(() => {
  document.body.innerHTML = `
    <button id="outside">x</button>
    <div id="root" tabindex="-1">
      <button id="first">a</button>
      <button id="off" disabled>b</button>
      <ul id="list" tabindex="-1"></ul>
      <input id="middle" />
      <button id="last">c</button>
    </div>`
  root = byId('root')
})

afterEach(() => {
  document.body.innerHTML = ''
})

describe('trapTab', () => {
  it('walks the stops in order, skips disabled ones and wraps at both ends', () => {
    byId('first').focus()
    expect(pressTab().defaultPrevented).toBe(true)
    expect(document.activeElement?.id).toBe('middle')
    pressTab()
    expect(document.activeElement?.id).toBe('last')
    pressTab()
    expect(document.activeElement?.id).toBe('first')
    pressTab(true)
    expect(document.activeElement?.id).toBe('last')
  })

  it.each(['root', 'list', 'outside'])('from #%s, which is not a stop, goes to the first, or the last with Shift', (id) => {
    byId(id).focus()
    pressTab()
    expect(document.activeElement?.id).toBe('first')
    byId(id).focus()
    pressTab(true)
    expect(document.activeElement?.id).toBe('last')
  })

  it('uses the stops an overlay passes in', () => {
    byId('first').focus()
    pressTab(false, buttonStopsWithin)
    expect(document.activeElement?.id).toBe('last')
  })

  it('keeps focus on the overlay itself when it has no stop, and does nothing once it is gone', () => {
    pressTab(false, () => [])
    expect(document.activeElement?.id).toBe('root')
    const event = new KeyboardEvent('keydown', { key: 'Tab', cancelable: true })
    trapTab(event, null)
    expect(event.defaultPrevented).toBe(false)
  })
})
