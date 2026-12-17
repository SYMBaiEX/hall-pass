import test from 'node:test'
import assert from 'node:assert/strict'
import { testing } from './sync.js'

const {
  CONFLICTS_TOTAL,
  MAX_OPS,
  PAGE_OPS,
  applyBatch,
  completedLessons,
  indexCatalog,
  pageChanges,
  validateBody,
  validateCredit,
  validateOperation,
} = testing

const actor = 'a'.repeat(64)
const hex = (n) => n.toString(16).padStart(16, '0')

function catalog(lessons = 2) {
  return indexCatalog([
    {
      id: 'path',
      courses: [
        {
          chapters: [
            {
              lessons: Array.from({ length: lessons }, (_, index) => {
                const n = String(index + 1).padStart(2, '0')
                return { id: 'l' + n, exerciseId: 'e' + n, revision: 'r' + n }
              }),
            },
          ],
        },
      ],
    },
  ])
}

function pass(id, lesson = 'l01', exerciseId = 'e01', revision = 'r01') {
  return { id, kind: 'pass', key: lesson, value: { exerciseId, revision }, at: 1000 }
}

function draft(id, text, base = '', lesson = 'l01') {
  return { id, kind: 'draft', key: lesson, value: { text, exerciseId: 'e01', revision: 'r01', base }, at: 1000 }
}

function ids(result) {
  return result.state.events.map((event) => event.id)
}

test('operation validation enforces exact catalog exercise data and server-only credit', () => {
  const index = catalog()
  assert.equal(validateOperation(pass(hex(1)), index), null)
  assert.equal(validateOperation(pass(hex(1), 'l01', 'wrong'), index), 'exercise or revision mismatch')
  assert.equal(validateOperation(pass(hex(1), 'missing'), index), 'unknown lesson')
  assert.equal(
    validateOperation({ ...pass(hex(1)), value: { exerciseId: 'e01', revision: 'r01', email: 'a@b.c' } }, index),
    'invalid pass',
  )
  assert.equal(
    validateOperation({ ...pass(hex(1)), kind: 'verified' }, index),
    'verified operations are server-only',
  )
  assert.equal(validateOperation({ ...pass(hex(1)), kind: 'conflict' }, index), 'conflict operations are server-only')
  assert.equal(validateOperation({ ...pass(hex(1)), actor }, index), 'malformed operation')
  const withoutBase = draft(hex(2), 'text')
  delete withoutBase.value.base
  assert.equal(validateOperation(withoutBase, index), 'invalid draft')
  assert.equal(validateOperation(draft(hex(3), 'x'.repeat(96 * 1024)), index), 'value exceeds 96KiB')
  assert.equal(
    validateOperation({ ...pass(hex(4)), at: Number.MAX_SAFE_INTEGER }, index),
    'operation time must be epoch milliseconds',
  )
})

test('verified credit validation accepts grader credit keys without exposing client writes', () => {
  assert.doesNotThrow(() => validateCredit(actor, 'python-assessment', { assessment: 'python-core', passedAt: 1 }))
  assert.throws(() => validateCredit(actor, 'bad key', {}), /invalid credit key/)
  assert.throws(() => validateCredit('local', 'python-assessment', {}), /invalid actor/)
  assert.throws(() => validateCredit(actor, 'python-assessment', { big: 'x'.repeat(96 * 1024) }), /96KiB/)
})

test('batch validation is per actor and bounded', () => {
  const body = { actor, cursor: 0, ops: [] }
  assert.doesNotThrow(() => validateBody(actor, body))
  assert.throws(() => validateBody(actor, { ...body, actor: 'b'.repeat(64) }), /actor mismatch/)
  assert.throws(() => validateBody(actor, { ...body, cursor: -1 }), /invalid cursor/)
  assert.throws(() => validateBody(actor, { ...body, ops: Array(MAX_OPS + 1).fill(null) }), /too many operations/)
  assert.throws(
    () => validateBody(actor, { ...body, ops: [{ id: hex(1), kind: 'pref', key: 'large', value: 'x'.repeat(256 * 1024), at: 1 }] }),
    /256KiB/,
  )
})

test('passes dedupe exactly and enforce first unfinished lesson progression', () => {
  const index = catalog(3)
  const first = pass(hex(1))
  const second = pass(hex(2), 'l02', 'e02', 'r02')
  const skipped = applyBatch(null, [second], index)
  assert.deepEqual(skipped.acked, [])
  assert.deepEqual(skipped.rejected, [{ id: second.id, reason: 'lesson locked' }])

  const batch = applyBatch(null, [first, first, second], index)
  assert.deepEqual(batch.acked, [first.id, second.id])
  assert.deepEqual(batch.rejected, [])
  assert.deepEqual(ids(batch).sort(), [first.id, second.id].sort())
  assert.deepEqual([...completedLessons(index, new Map(batch.state.events.filter((e) => e.kind === 'pass').map((e) => [e.key, e]))),], ['l01', 'l02'])

  const retry = applyBatch(batch.state, [first], index)
  assert.deepEqual(retry.acked, [first.id])
  assert.equal(retry.state.events.filter((event) => event.id === first.id).length, 1)
  const revised = indexCatalog([
    { courses: [{ chapters: [{ lessons: [{ id: 'l01', exerciseId: 'e01', revision: 'new' }] }] }] },
  ])
  assert.deepEqual(applyBatch(batch.state, [first], revised).acked, [first.id])
})

test('progression unlocks a lesson when it is first unfinished in any containing path', () => {
  const shared = { id: 'shared', exerciseId: 'es', revision: 'rs' }
  const first = { id: 'first', exerciseId: 'ef', revision: 'rf' }
  const index = indexCatalog([
    { courses: [{ chapters: [{ lessons: [first, shared] }] }] },
    { courses: [{ chapters: [{ lessons: [shared] }] }] },
  ])
  const op = pass(hex(1), 'shared', 'es', 'rs')
  const result = applyBatch(null, [op], index)
  assert.deepEqual(result.acked, [op.id])
  assert.deepEqual(result.rejected, [])
})

test('same operation id with a different payload fails closed', () => {
  const index = catalog()
  const original = pass(hex(1))
  const changed = { ...original, at: 1001 }
  assert.throws(() => applyBatch(null, [original, changed], index), /duplicate operation id/)
  assert.throws(
    () => validateBody(actor, { actor, cursor: 0, ops: [original, changed] }),
    /duplicate operation id/,
  )
})

test('draft updates use base and conflicting drafts preserve both versions', () => {
  const index = catalog()
  const base = draft(hex(10), 'server draft')
  let result = applyBatch(null, [base], index, () => hex(90))
  assert.deepEqual(result.acked, [base.id])
  assert.equal(result.state.events[0].kind, 'draft')

  const stale = draft(hex(11), 'other device draft')
  result = applyBatch(result.state, [stale], index, () => hex(90))
  assert.deepEqual(result.acked, [stale.id])
  assert.deepEqual(result.rejected, [])
  const canonical = result.state.events.find((event) => event.kind === 'draft')
  const conflict = result.state.events.find((event) => event.kind === 'conflict')
  assert.equal(canonical.id, base.id)
  assert.equal(canonical.value.text, 'server draft')
  assert.equal(conflict.id, hex(90))
  assert.equal(conflict.value.text, 'other device draft')
  assert.equal(conflict.value.origin, stale.id)
  assert.equal(conflict.value.conflictWith, base.id)

  const retry = applyBatch(result.state, [stale], index, () => hex(91))
  assert.deepEqual(retry.acked, [stale.id])
  assert.equal(retry.state.events.filter((event) => event.kind === 'conflict').length, 1)
})

test('correct draft base replaces the canonical draft without unbounded history', () => {
  const index = catalog()
  let state = null
  let head = ''
  for (let n = 0; n < 12; n++) {
    const op = draft(hex(20 + n), 'draft ' + n, head)
    const result = applyBatch(state, [op], index)
    state = result.state
    head = state.events.find((event) => event.kind === 'draft')?.id || head
  }
  assert.equal(state.events.filter((event) => event.kind === 'draft').length, 1)
  assert.equal(state.events[0].value.text, 'draft 11')
  assert.ok(state.events.length <= 1)
})

test('conflict retention is capped while the canonical draft survives', () => {
  const index = catalog()
  let result = applyBatch(null, [draft(hex(40), 'canonical')], index, () => hex(90))
  for (let n = 0; n < CONFLICTS_TOTAL + 8; n++)
    result = applyBatch(result.state, [draft(hex(100 + n), 'conflict ' + n)], index, () => hex(200 + n))
  const conflicts = result.state.events.filter((event) => event.kind === 'conflict')
  assert.equal(conflicts.length, testing.CONFLICTS_PER_KEY)
  assert.equal(result.state.events.find((event) => event.kind === 'draft').value.text, 'canonical')
  assert.ok(conflicts.some((event) => event.value.text === 'conflict ' + (CONFLICTS_TOTAL + 7)))
})

test('preferences validate and collapse duplicate writes', () => {
  const index = catalog()
  const goal = { id: hex(1), kind: 'pref', key: 'goal', value: 5, at: 1 }
  const result = applyBatch(null, [goal, goal], index)
  assert.deepEqual(result.acked, [goal.id])
  assert.equal(result.state.events.length, 1)
  assert.equal(validateOperation({ ...goal, value: 8 }, index), 'invalid goal preference')
  assert.equal(validateOperation({ ...goal, key: 'large', value: true }, index), null)
  assert.equal(validateOperation({ ...goal, key: 'theme', value: 'dark' }, index), 'unknown preference')
})

test('operation paging bounds pages, resumes without duplicates, and rejects future cursors', () => {
  const index = catalog(PAGE_OPS + 4)
  let state = null
  for (let n = 1; n <= PAGE_OPS + 4; n++) {
    const lesson = 'l' + String(n).padStart(2, '0')
    const op = pass(hex(n), lesson, 'e' + String(n).padStart(2, '0'), 'r' + String(n).padStart(2, '0'))
    const result = applyBatch(state, [op], index)
    assert.deepEqual(result.rejected, [])
    state = result.state
  }
  const first = pageChanges(state, 0)
  assert.equal(first.changes.length, PAGE_OPS)
  assert.equal(first.more, true)
  const second = pageChanges(state, first.cursor)
  assert.equal(second.changes.length, 4)
  assert.equal(second.more, false)
  assert.equal(second.cursor, state.cursor)
  assert.equal(new Set([...first.changes, ...second.changes].map((op) => op.id)).size, PAGE_OPS + 4)
  assert.throws(() => pageChanges(state, state.cursor + 100), /ahead of the server/)
})

test('write cursors are checked before applying changes, including after a CAS retry', () => {
  const index = catalog()
  const pref = { id: hex(1), kind: 'pref', key: 'large', value: true, at: 1000 }
  const apply = (state, ops, cursor) => applyBatch(state, ops, index, undefined, cursor)
  assert.throws(() => apply(null, [pref], 1), { status: 409 })
  const first = apply(null, [pref], 0)
  const next = { ...pref, id: hex(2), value: false, at: 999 }
  const stale = apply(first.state, [next], 0)
  assert.deepEqual(stale.rejected, [{ id: next.id, reason: 'stale preference' }])
  assert.equal(stale.changed, false)
  const second = apply(first.state, [next], 1)
  assert.equal(second.state.cursor, 2)
  const retry = apply(second.state, [pref], 0)
  assert.deepEqual(retry.acked, [pref.id])
  assert.equal(retry.changed, false)
  assert.deepEqual(retry.state, second.state)
  assert.deepEqual(pageChanges(retry.state, 0).changes, [next])
  assert.deepEqual(apply(null, [pref, next], 0).acked, [pref.id, next.id])
})

test('retained conflicts deduplicate lost replies even after the recent ID window expires', () => {
  const index = catalog()
  const stale = draft(hex(2), 'offline edit')
  const { state } = applyBatch(null, [draft(hex(1), 'canonical'), stale], index)
  state.seen = []
  const retry = applyBatch(state, [stale], index)
  assert.deepEqual(retry.acked, [stale.id])
  assert.equal(retry.changed, false)
  assert.deepEqual(retry.state, state)
})

test('reviews require existing current practice and never add credit or move the first pass', () => {
  const index = catalog(4)
  const noon = Math.floor(Date.now() / 86400000) * 86400000 + 43200000
  const review = (id, at = noon) => ({ ...pass(hex(id)), kind: 'review', at })
  assert.equal(applyBatch(null, [review(2)], index).rejected.length, 1)
  const first = pass(hex(1))
  const before = applyBatch(null, [first], index)
  const valid = review(2)
  const after = applyBatch(before.state, [
    valid, review(3), review(4, noon + 1), review(5, noon + 86400000 * 3),
    { ...review(6), value: { ...valid.value, revision: 'old' } },
    { ...review(7), value: { ...valid.value, xp: 100 } },
    review(8, noon - 86400000 * 400),
  ], index)
  assert.equal(after.rejected.length, 4)
  const changes = pageChanges(after.state, 1).changes
  assert.deepEqual(changes.map(op => op.kind), ['review', 'recall'])
  assert.deepEqual(changes[0], valid)
  assert.deepEqual(ids(after), [first.id, valid.id, changes[1].id])
  assert.equal(applyBatch(after.state, [valid], index).changed, false)
  assert.equal(pageChanges(after.state, 0).changes[0].at, first.at)
})

test('only three different review lessons are retained per day', () => {
  const index = catalog(4)
  const noon = Math.floor(Date.now() / 86400000) * 86400000 + 43200000
  const lessons = ['01', '02', '03', '04'].map((n, i) => pass(hex(i+1), 'l'+n, 'e'+n, 'r'+n))
  const reviews = lessons.map((p, i) => ({ ...p, at: noon, kind: 'review', id: hex(i+11) }))
  const {state} = applyBatch(null, [...lessons, ...reviews], index)
  assert.equal(state.events.filter(e => e.kind === 'review').length, 3)
  const markers = state.events.filter(e => e.kind === 'recall')
  assert.deepEqual(markers.map(e => e.key), lessons.map(e => e.key))
  assert(markers.every(e => e.at === 0))
  const sameDay = applyBatch(null, [...lessons.map(l => ({ ...l, at: noon - 1 })), ...reviews], index)
  assert(!sameDay.state.events.some(e => e.kind === 'recall'))
  const forged = { ...reviews[3], kind: 'recall', at: 0, id: hex(25) }
  assert.match(applyBatch(state, [forged], index).rejected[0].reason, /server-only/)
  assert.equal(applyBatch(state, [{ ...reviews[3], id: hex(26) }], index).state.cursor, state.cursor)
})

test('a fresh device skips expired reviews and still advances its cursor', () => {
  const index = catalog()
  const day = 86400000
  const noon = Math.floor(Date.now() / day) * day + day / 2
  const first = { ...pass(hex(1)), at: noon - 400 * day }
  const review = { ...pass(hex(2)), kind: 'review', at: noon - 365 * day }
  const { state } = applyBatch(null, [first, review], index)
  const [dated, marker] = pageChanges(state, 1).changes
  assert.deepEqual(dated, review)
  assert.equal(marker.kind, 'recall')
  state.events[1].at -= day
  assert.deepEqual(pageChanges(state, 0), { changes: [first, marker], cursor: 3, more: false })
  assert.deepEqual(testing.compactState(state).events.map(event => event.id), [first.id, marker.id])
})

test('draft receipts survive paging, compaction and a lost response', () => {
  const index = catalog()
  const base = draft(hex(10), 'server')
  const copies = Array.from({ length:6 }, (_,i) => draft(hex(11+i), String(i).repeat(36000)))
  const batch = [base, ...copies]
  const result = applyBatch(null, batch, index)
  assert.equal(pageChanges(result.state, 0).more, false)
  assert.equal(result.draftResults.length, batch.length)
  assert.equal(result.state.events.length, 1 + testing.CONFLICTS_PER_KEY)
  for (const [i, receipt] of result.draftResults.entries()) {
    assert.equal(receipt.id, batch[i].id)
    assert.equal(receipt.headId, base.id)
    assert.equal(Boolean(receipt.conflictId), i > 0)
  }
  assert.deepEqual(applyBatch(result.state, batch, index).draftResults, result.draftResults)
  const latest = draft(hex(20), 'x'.repeat(80000), base.id)
  const next = applyBatch(result.state, [latest], index)
  const page = pageChanges(next.state, 0)
  assert.equal(page.more, true)
  assert.equal(pageChanges(next.state, page.cursor).changes.at(-1).id, latest.id)
  assert.equal(next.state.events.filter(e => e.kind === 'conflict').length, 4)
})

test('explicit resolution requires a matching head, survives ordinary edits and propagates on replay', () => {
  const index = catalog()
  const base = draft(hex(10), 'server')
  const stale = draft(hex(11), 'device')
  const initial = applyBatch(null, [base,stale], index)
  const [,{ conflictId }] = initial.draftResults
  const resolve = draft(hex(12), 'device', base.id)
  resolve.value.resolves = [conflictId]
  assert.equal(validateOperation(resolve, index), null)
  assert.equal(validateOperation({...resolve,value:{...resolve.value,resolves:[1]}}, index), 'invalid draft')
  const edit = draft(hex(13), 'later edit', base.id)
  const raced = applyBatch(initial.state, [edit, resolve], index)
  assert.deepEqual(raced.state.resolved, [])
  assert.ok(raced.draftResults[1].conflictId)
  const choice = draft(hex(14), 'device', edit.id)
  choice.value.resolves = [conflictId, raced.draftResults[1].conflictId]
  const result = applyBatch(raced.state, [choice], index)
  assert.deepEqual(result.state.resolved, choice.value.resolves)
  assert.equal(result.state.events.length, 1)
  assert.deepEqual(result.draftResults, [{id:choice.id,headId:choice.id,conflictId:''}])
  const next = applyBatch(result.state, [draft(hex(15), 'updated', choice.id)], index)
  assert.deepEqual(next.state.resolved, choice.value.resolves)
  assert.deepEqual(applyBatch(next.state, [choice], index).state, next.state)
})
