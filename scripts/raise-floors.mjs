#!/usr/bin/env node
/**
 * Raises every `*_FLOOR` that `judgeFloor` reports as drifted to ceil(0.85 × live).
 * Only raises, never lowers. Not a gate. Rust floors (`boundary_scan.rs`) are out of reach.
 *
 * Run:  npm run floors:raise
 */
import { execFile } from 'node:child_process'
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const SCRIPTS = dirname(fileURLToPath(import.meta.url))
const DRIFT = /sàn `(\w+_FLOOR)` = (\d+) đã trôi dưới 80% số thật .*?= (\d+)\./g

/** @param {string} path @returns {Promise<string>} */
const outputOf = (path) =>
  new Promise((resolve) => {
    execFile(process.execPath, [path], { maxBuffer: 1 << 26 }, (_err, stdout, stderr) => resolve(stdout + stderr))
  })

/**
 * A gate stops at its first drifted floor, so one gate may need several passes.
 * @param {string} path
 */
async function raiseIn(path) {
  for (;;) {
    let raised = false
    const output = await outputOf(path)
    for (const [, name, from, to] of output.matchAll(DRIFT)) {
      const source = readFileSync(path, 'utf8')
      const line = `const ${name} = ${from}\n`
      if (Number(to) <= Number(from) || !source.includes(line)) continue
      writeFileSync(path, source.replace(line, `const ${name} = ${to}\n`))
      console.log(`${path.slice(SCRIPTS.length + 1)}: ${name} ${from} → ${to}`)
      raised = true
    }
    if (!raised) return
  }
}

const gates = readdirSync(SCRIPTS)
  .filter((f) => /^check-.*\.mjs$/.test(f))
  .map((f) => join(SCRIPTS, f))
  .filter((p) => readFileSync(p, 'utf8').includes('judgeFloor('))
await Promise.all(gates.map(raiseIn))
