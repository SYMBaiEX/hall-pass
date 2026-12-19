// Check the actual generated JS ↔ Wasm interface without a browser or a learner account.
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const dir = process.argv[2] || fileURLToPath(new URL('../website/gpui/', import.meta.url))
const bindings = await import(pathToFileURL(resolve(dir, 'hall.js')))
const module = await WebAssembly.compile(await readFile(resolve(dir, 'hall_bg.wasm')))
bindings.initSync({ module })
assert.equal(typeof bindings.start, 'function')
const exercise = JSON.stringify({
  id: 'addition', kind: 'answer', task: '1 + 1', solution: '2', hint: '', feedback: '', xp: 1,
})
for (const [answer, pass] of [['2', true], ['3', false]]) {
  assert.equal(JSON.parse(bindings.assess(exercise, answer, '')).pass, pass)
}
console.log('Dashboard bindings and shared grader passed.')
