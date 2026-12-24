/**
 * A Glossary mark on a later sentence covers exactly the term. Marks arrive as offsets into the
 * whole Chapter, so a drift in the per-sentence split never shows on the first sentence.
 *
 *     npm run test:e2e -- --spec e2e/specs/glossary-mark-offset.e2e.mjs
 */
import { waitForGridRows } from '../support/gridWait.mjs'
import { openWorkspaceWithWork } from '../support/workspace.mjs'

const CONFIRMED = '药老'
const PENDING = '萧炎'
// 𠮷 is outside the BMP: a count in UTF-16 units shifts every mark after it.
const TEXT = `𠮷野家开门了。${PENDING}登场。今天${PENDING}又见到${CONFIRMED}了。`

async function invoke(command, args) {
  return browser.execute(
    async (c, a) => window.__TAURI_INTERNALS__.invoke(c, a),
    command,
    args,
  )
}

/** Marked text of each source cell, in sentence order. */
async function markedText() {
  return browser.execute(() =>
    [...document.querySelectorAll('[data-col="src"][data-segment-id]')].map((cell) => ({
      confirmed: [...cell.querySelectorAll('.glossary-confirmed')].map((el) => el.textContent),
      pending: [...cell.querySelectorAll('.glossary-pending')].map((el) => el.textContent),
    })),
  )
}

describe('Glossary marks past the first sentence', () => {
  it('cover exactly the term on the second and the third sentence', async () => {
    await browser.waitUntil(async () => browser.execute(() => window.__TAURI_INTERNALS__ !== undefined), {
      timeout: 30_000,
      interval: 250,
    })
    for (const [sourceTerm, translation] of [
      [CONFIRMED, 'Dược Lão'],
      [PENDING, null],
    ]) {
      await invoke('glossary_add_term', { tier: 'global', sourceTerm, translation, note: '', category: 'person' })
    }

    await openWorkspaceWithWork('Glossary mark offset', TEXT)
    await waitForGridRows(3)

    let last = []
    try {
      await browser.waitUntil(
        async () => {
          last = await markedText()
          return last.some((cell) => cell.confirmed.length + cell.pending.length > 0)
        },
        { timeout: 15_000, interval: 250 },
      )
    } catch {
      throw new Error(`no Glossary mark appeared in the source column; last read: ${JSON.stringify(last)}`)
    }

    await expect(last).toEqual([
      { confirmed: [], pending: [] },
      { confirmed: [], pending: [PENDING] },
      { confirmed: [CONFIRMED], pending: [PENDING] },
    ])
  })
})
