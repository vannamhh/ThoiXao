/** Enter on a word in the Mod+K lookup list shows that word in the Lookup panel, in a real WKWebView. */
import { ensureFullLayoutTier } from '../support/layoutTier.mjs'
import { realClick } from '../support/pointer.mjs'
import { openWorkspaceWithWork } from '../support/workspace.mjs'

const ITEM = (id) => `[data-tools-item="${id}"]`

async function hideLookup() {
  await realClick(await $('.tools-trigger'))
  await $(ITEM('layout.toggle_lookup')).waitForDisplayed({ timeout: 10_000 })
  await realClick(await $(ITEM('layout.toggle_lookup')))
  await $('.lookup-body').waitForExist({ reverse: true, timeout: 10_000 })
}

async function enterOnWord(word) {
  await browser.keys(['Meta', 'k'])
  const input = await $('.pal-panel input')
  await input.waitForDisplayed({ timeout: 10_000 })
  await realClick(await $('[data-palette-lookup-button]'))
  await $('[data-palette-mode="lookup"]').waitForDisplayed({ timeout: 10_000 })
  await browser.execute((text) => {
    const box = document.querySelector('.pal-panel input')
    box.value = text
    box.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, word)
  await $('[data-palette-kind="lookup"]').waitForDisplayed({ timeout: 20_000 })
  await browser.keys(['Enter'])
  await $('.pal-panel').waitForExist({ reverse: true, timeout: 10_000 })
}

async function expectLookupShows(word) {
  let seen = null
  await browser
    .waitUntil(
      async () => {
        seen = await browser.execute(() => {
          const head = document.querySelector('.lookup-headword')
          const box = head?.getBoundingClientRect()
          const onTop = box === undefined ? null : document.elementFromPoint(box.x + 2, box.y + box.height / 2)
          return {
            text: head?.textContent.trim() ?? null,
            visible: head !== null && (onTop === head || head.contains(onTop)),
            workspace: document.querySelector('.dv-groupview') !== null,
          }
        })
        return seen.text === word && seen.visible
      },
      { timeout: 15_000, interval: 200 },
    )
    .catch(() => undefined)
  expect(seen).toEqual({ text: word, visible: true, workspace: true })
}

describe('Mod+K · Enter ở chế độ tra từ mở panel Tra cứu', () => {
  before(async () => {
    await openWorkspaceWithWork(`e2e palette enter ${Date.now()}`)
    await ensureFullLayoutTier()
  })

  it('panel Tra cứu đang ẩn thì hiện lại với đúng đầu mục', async () => {
    await hideLookup()
    await enterOnWord('小提琴')
    await expectLookupShows('小提琴')
  })

  it('đang ở Library, panel Tra cứu ẩn: sang Workspace và hiện đúng đầu mục', async () => {
    await hideLookup()
    await browser.keys(['Meta', '1'])
    await $('.dv-groupview').waitForExist({ reverse: true, timeout: 10_000 })
    await enterOnWord('你好')
    await expectLookupShows('你好')
  })
})
