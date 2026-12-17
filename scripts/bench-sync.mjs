// Model the gateway's incremental read after db.get returns decoded JSON.
// No database, HTTP, identity or client rendering time is included.
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { performance } from 'node:perf_hooks'
import { testing } from '../website/server/sync.js'

const paths = JSON.parse(await readFile(new URL('../website/.study/data/catalog.json', import.meta.url)))
const lessons = paths.flatMap(p => p.courses.flatMap(c => c.chapters.flatMap(h => h.lessons)))
assert(lessons.length > 100)
console.log(process.version, process.platform, process.arch, 'median ms per unchanged read, range in brackets')
for (const count of [0, 100, lessons.length]) {
  const state = testing.blankState()
  for (const lesson of lessons.slice(0, count)) {
    const seq = ++state.cursor
    const value = { exerciseId: lesson.exerciseId, revision: lesson.revision, text: 'x'.repeat(1024), base: '' }
    state.events.push({ seq, id: seq.toString(16).padStart(32, '0'), kind: 'draft', key: lesson.id, at: 1, value })
  }
  const samples = []
  for (let round = 0; round < 8; round++) {
    const start = performance.now()
    for (let i = 0; i < 25; i++) {
      const page = testing.pageChanges(testing.normalizeState(state), state.cursor)
      assert(page.cursor === count && !page.more && page.changes.length === 0)
    }
    if (round) samples.push((performance.now() - start) / 25)
  }
  samples.sort((a, b) => a - b)
  console.log(count, 'drafts', Buffer.byteLength(JSON.stringify(state)), 'bytes',
    samples[3].toFixed(4), '[' + samples[0].toFixed(4) + ', ' + samples[6].toFixed(4) + ']')
}
