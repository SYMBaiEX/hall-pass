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
