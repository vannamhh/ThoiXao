export const PROOFREAD_ERROR_CLASS = 'proofread-error'
export const PROOFREAD_MEANING_CLASS = 'proofread-meaning'
export const CONVENTION_MARK_CLASS = 'convention-mark'
export const PROOFREAD_SPAN_SELECTOR = `.${PROOFREAD_ERROR_CLASS}, .${PROOFREAD_MEANING_CLASS}, .${CONVENTION_MARK_CLASS}`

export type OffsetSpan = { readonly start: number; readonly end: number }
export type ProofreadMark = OffsetSpan & { readonly meaning: boolean; readonly convention?: boolean; readonly title?: string }

/** Maps UTF-16 offsets of `cell.textContent` onto a Range, across any number of text nodes. */
export function rangeForOffsets(cell: Element, start: number, end: number): Range | null {
  if (!(start >= 0 && end > start)) return null
  const doc = cell.ownerDocument
  const walker = doc.createTreeWalker(cell, NodeFilter.SHOW_TEXT)
  const range = doc.createRange()
  let consumed = 0
  let startSet = false
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    const length = node.textContent?.length ?? 0
    if (!startSet && start < consumed + length) {
      range.setStart(node, start - consumed)
      startSet = true
    }
    if (startSet && end <= consumed + length) {
      range.setEnd(node, end - consumed)
      return range
    }
    consumed += length
  }
  return null
}

function offsetOf(cell: Element, node: Node, offset: number): number {
  const range = cell.ownerDocument.createRange()
  range.setStart(cell, 0)
  range.setEnd(node, offset)
  return range.toString().length
}

function pointAt(cell: Element, offset: number): { node: Node; offset: number } {
  const walker = cell.ownerDocument.createTreeWalker(cell, NodeFilter.SHOW_TEXT)
  let consumed = 0
  let last: Node | null = null
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    const length = node.textContent?.length ?? 0
    if (offset <= consumed + length) return { node, offset: offset - consumed }
    consumed += length
    last = node
  }
  return last === null ? { node: cell, offset: 0 } : { node: last, offset: last.textContent?.length ?? 0 }
}

function keepingSelection(cell: Element, change: () => void): void {
  const selection = cell.ownerDocument.defaultView?.getSelection() ?? null
  const anchor = selection?.anchorNode ?? null
  const focus = selection?.focusNode ?? null
  if (selection === null || anchor === null || focus === null || !cell.contains(anchor) || !cell.contains(focus)) {
    change()
    return
  }
  const anchorOffset = offsetOf(cell, anchor, selection.anchorOffset)
  const focusOffset = offsetOf(cell, focus, selection.focusOffset)
  change()
  const a = pointAt(cell, anchorOffset)
  const f = pointAt(cell, focusOffset)
  selection.setBaseAndExtent(a.node, a.offset, f.node, f.offset)
}

/**
 * Removes every proofread span of one cell. `mergeText` also joins the pieces into one text node; leave it off
 * from an input event, because WebKit inserts into the text node it already holds and a merge detaches it.
 */
export function unwrapProofread(cell: Element, mergeText = false): void {
  const spans = cell.querySelectorAll(PROOFREAD_SPAN_SELECTOR)
  if (spans.length === 0) return
  keepingSelection(cell, () => {
    for (const span of spans) span.replaceWith(...span.childNodes)
    if (mergeText) cell.normalize()
  })
}

function drawableMarks(marks: readonly ProofreadMark[], textLength: number): ProofreadMark[] {
  const drawable: ProofreadMark[] = []
  let drawnTo = 0
  for (const mark of [...marks].sort((x, y) => x.start - y.start || y.end - x.end)) {
    if (mark.start < drawnTo || mark.end <= mark.start || mark.end > textLength) continue
    drawable.push(mark)
    drawnTo = mark.end
  }
  return drawable
}

function markClass(mark: ProofreadMark): string {
  if (mark.convention === true) return CONVENTION_MARK_CLASS
  return mark.meaning ? PROOFREAD_MEANING_CLASS : PROOFREAD_ERROR_CLASS
}

function alreadyDrawn(spans: readonly HTMLElement[], marks: readonly ProofreadMark[]): boolean {
  return (
    spans.length === marks.length &&
    marks.every((mark, i) => {
      const span = spans[i]
      return (
        span.className === markClass(mark) &&
        (mark.convention === true ? span.dataset.conventionStart : span.dataset.proofreadStart) === String(mark.start) &&
        span.textContent.length === mark.end - mark.start &&
        span.title === (mark.title ?? '')
      )
    })
  )
}

/**
 * Wraps each mark in an inline span so a real `text-decoration` can take `text-underline-offset`.
 * Overlapping marks are dropped (first by start wins); nothing is drawn once the cell text differs from `scannedText`.
 */
export function wrapProofread(cell: Element, scannedText: string, marks: readonly ProofreadMark[]): void {
  if (cell.textContent !== scannedText || marks.length === 0) return
  const drawable = drawableMarks(marks, scannedText.length)
  keepingSelection(cell, () => {
    for (const mark of drawable) {
      const range = rangeForOffsets(cell, mark.start, mark.end)
      if (range === null) continue
      const span = cell.ownerDocument.createElement('span')
      span.className = markClass(mark)
      if (mark.title !== undefined) span.title = mark.title
      if (mark.convention === true) span.dataset.conventionStart = String(mark.start)
      else span.dataset.proofreadStart = String(mark.start)
      span.appendChild(range.extractContents())
      range.insertNode(span)
    }
  })
}

export function unwrapAllProofread(host: Element): void {
  const cells = new Set<Element>()
  for (const span of host.querySelectorAll(PROOFREAD_SPAN_SELECTOR)) {
    const cell = span.closest('[data-segment-id]')
    if (cell !== null) cells.add(cell)
  }
  for (const cell of cells) unwrapProofread(cell, true)
}

export type ScanEntry<K> = {
  readonly scannedText: string
  readonly findings: readonly { readonly start: number; readonly end: number; readonly kind: K }[]
}

export type ConventionScanEntry = {
  readonly scannedText: string
  readonly spans: readonly { readonly start: number; readonly end: number; readonly title: string }[]
}

function overlaps(a: OffsetSpan, b: OffsetSpan): boolean {
  return a.start < b.end && b.start < a.end
}

/**
 * Makes every cell of `host` show exactly its marks; a cell that already does is left alone, so a
 * repaint costs layout only where something changed.
 * A convention mark that overlaps a Proofreader finding of the same cell is not drawn; it returns once the finding is gone.
 */
export function repaintProofreadHost<K>(
  host: Element,
  results: Iterable<readonly [number, ScanEntry<K>]>,
  isMeaning: (kind: K) => boolean,
  convention: Iterable<readonly [number, ConventionScanEntry]> = [],
): void {
  const drawn = new Map<Element, HTMLElement[]>()
  for (const span of host.querySelectorAll<HTMLElement>(PROOFREAD_SPAN_SELECTOR)) {
    const cell = span.closest('[data-segment-id]')
    if (cell === null) continue
    const spans = drawn.get(cell)
    if (spans === undefined) drawn.set(cell, [span])
    else spans.push(span)
  }

  const proofread = new Map<number, ScanEntry<K>>(results)
  const conventional = new Map<number, ConventionScanEntry>(convention)
  const wanted = new Set<string>([...proofread.keys(), ...conventional.keys()].map(String))
  const cells = new Map<string, Element>()
  if (wanted.size > 0) {
    for (const cell of host.querySelectorAll<HTMLElement>('[data-col="tgt"][data-segment-id]')) {
      const id = cell.dataset.segmentId ?? ''
      if (wanted.has(id)) cells.set(id, cell)
    }
  }

  for (const [key, cell] of cells) {
    const id = Number(key)
    const text = cell.textContent
    const found = proofread.get(id)
    const marks: ProofreadMark[] = []
    if (found !== undefined && found.scannedText === text) {
      for (const f of found.findings) marks.push({ start: f.start, end: f.end, meaning: isMeaning(f.kind) })
    }
    const own = conventional.get(id)
    if (own !== undefined && own.scannedText === text) {
      const over = [...marks]
      for (const span of own.spans) {
        if (over.some((m) => overlaps(m, span))) continue
        marks.push({ start: span.start, end: span.end, meaning: false, convention: true, title: span.title })
      }
    }
    const spans = drawn.get(cell) ?? []
    drawn.delete(cell)
    if (alreadyDrawn(spans, drawableMarks(marks, text.length))) continue
    unwrapProofread(cell, true)
    wrapProofread(cell, text, marks)
  }
  for (const cell of drawn.keys()) unwrapProofread(cell, true)
}
