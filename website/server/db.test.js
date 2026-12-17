import test from 'node:test'
import assert from 'node:assert/strict'
import { randomUUID } from 'node:crypto'
import { get, cas, update } from './db.js'

test('spacetime database CAS records', { skip: process.env.HP_TEST_DB !== '1' }, async (t) => {
  assert.ok(process.env.HP_DB_TOKEN, 'HP_TEST_DB=1 requires HP_DB_TOKEN')
  const key = `test:${randomUUID()}`
  t.after(async () => {
    const current = await get(key).catch(() => null)
    if (current) await cas(key, current.version, null).catch(() => {})
  })

  await assert.rejects(() => get('bad/key'), TypeError)
  await assert.rejects(() => cas(key, -1, {}), TypeError)
  await assert.rejects(() => cas(key, 0, undefined), TypeError)

  assert.equal(await get(key), null)
  assert.equal(await cas(key, 0, { count: 0, nested: ['ok'] }), true)
  assert.deepEqual(await get(key), { version: 1, value: { count: 0, nested: ['ok'] } })
  assert.equal(await cas(key, 0, { count: -1 }), false)
  assert.equal(await cas(key, 2, { count: -1 }), false)
  assert.deepEqual((await get(key)).value, { count: 0, nested: ['ok'] })

  assert.equal(await cas(key, 1, { count: 1 }), true)
  assert.deepEqual(await get(key), { version: 2, value: { count: 1 } })

  const beforeThrow = await get(key)
  await assert.rejects(
    update(key, () => {
      throw Error('stop before write')
    }),
    /stop before write/,
  )
  assert.deepEqual(await get(key), beforeThrow)

  const writers = 12
  await Promise.all(
    Array.from({ length: writers }, () =>
      update(key, (previous) => ({ count: previous.count + 1 })),
    ),
  )
  assert.deepEqual(await get(key), { version: 2 + writers, value: { count: 1 + writers } })

  const base = (process.env.HP_DB_URL || 'http://127.0.0.1:3700').replace(/\/+$/, '')
  const database = encodeURIComponent(process.env.HP_DB_NAME || 'hall-pass-local')
  const beforeAnonymous = await get(key)
  const anonymous = await fetch(`${base}/v1/database/${database}/call/hp_cas`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify([
      key,
      beforeAnonymous.version,
      JSON.stringify(beforeAnonymous.value),
      false,
    ]),
  })
  assert.equal(anonymous.ok, false)
  const anonymousRead = await fetch(`${base}/v1/database/${database}/sql`, {
    method: 'POST',
    headers: { 'content-type': 'text/plain' },
    body: `SELECT version, value FROM cas_record WHERE record_key = '${key}'`,
  })
  if (anonymousRead.ok) {
    const results = await anonymousRead.json()
    assert.deepEqual(results[0]?.rows ?? [], [])
  }

  const current = await get(key)
  const outcomes = await Promise.all(Array.from({ length: 6 }, () => cas(key, current.version, null)))
  assert.equal(outcomes.filter(Boolean).length, 1)
  assert.equal(await get(key), null)
  assert.equal(await cas(key, 0, null), false)
})

test('two devices converge on one pass and one review per day in SpacetimeDB',
  { skip: process.env.HP_TEST_DB !== '1' }, async (t) => {
    const { randomBytes } = await import('node:crypto')
    const { sync } = await import('./sync.js')
    const { withSession } = await import('./db.js')
    const { read } = await import('./read.js')
    const [path] = JSON.parse(await read('/data/catalog.json'))
    const [lesson] = path.courses[0].chapters[0].lessons
    const actor = randomBytes(32).toString('hex')
    const sessions = [0, 1].map(() => 'session:' + randomUUID())
    t.after(async () => {
      for (const key of [...sessions, 'sync:' + actor]) {
        const row = await get(key)
        if (row) await cas(key, row.version, null)
      }
    })
    for (const key of sessions) assert(await cas(key, 0, { actor, createdAt: Date.now() }))
    const run = (device, cursor, ops) =>
      withSession(sessions[device], () => sync(actor, { actor, cursor, ops }))
    const noon = Math.floor(Date.now() / 86400000) * 86400000 + 43200000
    const event = (kind, at) => ({
      id: randomUUID(), kind, at, key: lesson.id,
      value: { exerciseId: lesson.exerciseId, revision: lesson.revision },
    })
    const initial = event('pass', noon - 2 * 86400000)
    assert.deepEqual((await run(0, 0, [initial])).acked, [initial.id])
    const yesterday = event('review', noon - 86400000)
    const today = event('review', noon)
    const replies = await Promise.all([run(0, 1, [yesterday, today]), run(1, 1, [event('review', noon)])])
    for (const result of replies) assert.deepEqual(result.rejected, [])
    const saved = await get('sync:' + actor)
    await run(1, 1, [yesterday, today])
    assert.equal((await get('sync:' + actor)).version, saved.version, 'replay does not write again')
    const fresh = await run(1, 0, [])
    assert.equal(fresh.cursor, 4)
    assert.deepEqual(fresh.changes.filter(op => op.kind === 'pass'), [initial])
    assert.deepEqual(fresh.changes.filter(op => op.kind === 'review').map(op => op.at).sort(), [yesterday.at, noon])
    assert.deepEqual((await run(0, fresh.cursor, [])).changes, [])

    // A fourth review can advance Recall, but cannot mint a fourth daily star.
    const extra = path.courses.flatMap(c => c.chapters.flatMap(h => h.lessons)).slice(1, 4)
    const batch = kind => extra.map(l => ({
      ...event(kind, kind === 'pass' ? noon - 86400000 : noon),
      key: l.id, value: { exerciseId: l.exerciseId, revision: l.revision },
    }))
    const ops = [...batch('pass'), ...batch('review')]
    const quests = await run(0, fresh.cursor, ops)
    const version = (await get('sync:' + actor)).version
    assert.deepEqual((await run(0, fresh.cursor, ops)).changes, quests.changes)
    assert.equal((await get('sync:' + actor)).version, version)
    assert.deepEqual(quests.rejected, [])
    const remote = await run(1, fresh.cursor, [])
    assert.deepEqual(remote.changes, quests.changes)
    assert.equal(remote.changes.filter(op => op.kind === 'review').length, 2)
    const markers = remote.changes.filter(op => op.kind === 'recall')
    assert.deepEqual(markers.map(op => op.key), extra.map(l => l.id))
    assert(markers.every(op => op.at === 0))
    const other = randomBytes(32).toString('hex')
    const empty = await sync(other, { actor: other, cursor: 0, ops: [] })
    assert.deepEqual(empty.changes, [])
    assert.equal(empty.cursor, 0)
    await assert.rejects(sync(actor, { actor: other, cursor: 0, ops: [] }))
    const forged = ['quest', 'rank', 'medal', 'recall'].map(kind => event(kind, noon))
    const denied = await run(1, remote.cursor, forged)
    assert.equal(denied.rejected.length, forged.length)
    assert.equal(denied.cursor, remote.cursor)
    assert.deepEqual(denied.changes, [])
  })
