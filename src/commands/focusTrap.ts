/** Tab order inside an `aria-modal` overlay: every overlay shares this one loop. */

export function tabStopsWithin(root: HTMLElement): HTMLElement[] {
  return Array.from(
    root.querySelectorAll<HTMLElement>(
      'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), summary:not([aria-disabled="true"]), ' +
        'textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
    ),
  )
}

export function buttonStopsWithin(root: HTMLElement): HTMLElement[] {
  return Array.from(root.querySelectorAll<HTMLElement>('button:not([disabled])'))
}

/** Moves focus to the next stop inside `root`, wrapping at both ends. Focus on something that is
 * not a stop goes to the first one, or the last one with Shift. */
export function trapTab(
  event: KeyboardEvent,
  root: HTMLElement | null,
  stopsWithin: (root: HTMLElement) => HTMLElement[] = tabStopsWithin,
): void {
  if (root === null) return
  event.preventDefault()
  const stops = stopsWithin(root)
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
