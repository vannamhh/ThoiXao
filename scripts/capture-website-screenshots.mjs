/**
 * Re-captures the five website screenshots in `website/assets/screenshots/` from the REAL
 * debug app, through the existing WebdriverIO setup (`e2e/wdio.conf.mjs`).
 *
 *     node scripts/capture-website-screenshots.mjs
 *
 * Not a gate: it is outside the three gate lists and its exit code only says whether the
 * capture ran. The capture spec (`e2e/capture/website-screenshots.spec.mjs`) lives
 * outside `e2e/specs/` on purpose, so `npm run test:e2e` never picks it up.
 *
 * Builds the app, then runs wdio on its own WebDriver port (4459) so a running
 * `npm run test:e2e` or `tauri dev` is not disturbed. wdio.conf.mjs gives the app a temp
 * `$APPDATA` and a temp Library root; the spec refuses to write anything unless the Work
 * lands inside them.
 */
import { spawnSync } from 'node:child_process'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const REPO_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const PORT = '4459'
const SPEC = join(REPO_ROOT, 'e2e', 'capture', 'website-screenshots.spec.mjs')
const NPX = process.platform === 'win32' ? 'npx.cmd' : 'npx'
const CARGO = process.platform === 'win32' ? 'cargo.exe' : 'cargo'

/**
 * @param {string} command
 * @param {string[]} args
 * @param {Record<string, string>} [env]
 */
function run(command, args, env) {
  const result = spawnSync(command, args, {
    cwd: REPO_ROOT,
    stdio: 'inherit',
    env: { ...process.env, ...env },
    shell: process.platform === 'win32',
  })
  if (result.error !== undefined) {
    console.error(`[capture] could not start ${command}: ${result.error.message}`)
    process.exit(2)
  }
  if (result.status !== 0) {
    console.error(`[capture] ${command} ${args[0]} exited with ${result.status}`)
    process.exit(result.status ?? 1)
  }
}

run(CARGO, ['build', '--locked', '--features', 'wdio', '--manifest-path', 'src-tauri/Cargo.toml'], {
  // The Vite port of e2e/wdio.conf.mjs (`DEV_PORT`).
  TAURI_CONFIG: JSON.stringify({ build: { devUrl: 'http://localhost:1421' } }),
})
run(NPX, ['wdio', 'run', 'e2e/wdio.conf.mjs', '--spec', SPEC], {
  TAURI_WEBDRIVER_PORT: PORT,
  THOIXAO_CAPTURE_OUT: join(REPO_ROOT, 'website', 'assets', 'screenshots'),
  THOIXAO_CAPTURE_CONTENT: join(REPO_ROOT, 'website', 'assets', 'screenshots', 'sample-content.json'),
})
console.log('[capture] done: website/assets/screenshots/*.png rewritten')
