import test from 'node:test'
import assert from 'node:assert/strict'
import { randomUUID, createHash, randomBytes } from 'node:crypto'
import { get, cas, update } from './db.js'

test('study writes require the current schema even for the publisher', {
  skip: process.env.HP_TEST_DB !== '1' || !process.env.HP_DB_NAME?.startsWith('hall-pass-test-'),
}, async () => {
  const key = 'sync:' + randomBytes(32).toString('hex')
  for (const value of [{v:1}, {v:2}, {v:2,resolved:null}]) {
    await assert.rejects(() => cas(key, 0, value), error => error.body?.includes('invalid study schema'))
    assert.equal(await get(key), null)
  }
})

test('rotating a portal grant preserves state and retires the previous delegate', {
  skip: process.env.HP_TEST_DB !== '1' || process.env.HP_TEST_ROTATION !== '1',
}, async () => {
  const {HP_DB_URL:base, HP_DB_NAME:name, HP_DB_TOKEN:owner, HP_TEST_PUBLISHER:publisher} = process.env
  assert.equal(base, 'http://127.0.0.1:3700')
  assert.match(name, /^hall-pass-test-check-[0-9]+-[0-9]+$/)
  assert.match(publisher, /^[a-f0-9]{64}$/)
  const grant = async id => {
    const response = await fetch(base + '/v1/database/' + name + '/call/set_portal?confirmed=true', {
      method:'POST', redirect:'error',
      headers:{authorization:'Bearer ' + owner, 'content-type':'application/json'},
      // Identity is a product wrapping an unsigned 256-bit integer.
      body:JSON.stringify([['0x' + id]]),
    })
    assert(response.ok, 'grant failed with HTTP ' + response.status)
  }
  const { rotatePortal } = await import('../../scripts/study-lifecycle.mjs')
  try {
    await rotatePortal(grant)
  } finally {
    process.env.HP_DB_TOKEN = owner
    await grant(publisher)
  }
})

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
    const { sync } = await import('./sync.js')
    const { withSession } = await import('./db.js')
    const { read } = await import('./read.js')
    const [path] = JSON.parse(await read('/data/catalog.json'))
    const [lesson] = path.courses[0].chapters[0].lessons
    const actor = randomBytes(32).toString('hex')
    // Cleanup also needs a working read route. Detect stale local modules
    // before creating any test records via the write-only setup below.
    assert.equal(await get('sync:' + actor), null)
    const sessions = [0, 1].map(() => 'session:' + randomUUID())
    t.after(async () => {
      for (const key of [...sessions, 'sync:' + actor]) {
        const row = await get(key)
        if (row) await cas(key, row.version, null)
      }
    })
    for (const key of sessions) assert(await cas(key, 0, { actor, provider:'oidc', createdAt: Date.now(), expiresAt: Date.now() + 60000 }))
    const study = () => withSession(sessions[0], () => get('sync:' + actor))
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
    const saved = await study()
    await run(1, 1, [yesterday, today])
    assert.equal((await study()).version, saved.version, 'replay does not write again')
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
    const version = (await study()).version
    assert.deepEqual((await run(0, fresh.cursor, ops)).changes, quests.changes)
    assert.equal((await study()).version, version)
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

test('verified email, Cloud access and password reset preserve one learner on Mac and web', {
  skip: process.env.HP_TEST_DB !== '1' || !process.env.HP_DB_NAME?.startsWith('hall-pass-test-') ||
    process.env.HP_DB_URL !== 'http://127.0.0.1:3700',
}, async t => {
  const { authRoute, authenticatedKey, session } = await import('./auth.js')
  const { withSession, deleteAccountData } = await import('./db.js')
  const { sync } = await import('./sync.js')
  const origin = 'http://127.0.0.1:7402'
  process.env.HP_AUTH_MODE = 'direct'
  process.env.HP_ORIGIN = origin
  const mail = {key:randomUUID(), async send(message) { this.code = message.code }}
  const address = randomUUID()
  const email = address + '@example.invalid'
  const password = randomUUID()
  const endpoint = 'login?provider=email'
  const call = (data, path = endpoint) => authRoute(new Request(origin + '/api/auth/' + path, {
    method: 'POST',
    headers: {origin, 'content-type':'application/json', 'x-vercel-forwarded-for':address},
    body: JSON.stringify({email, ...data}),
  }), {mail})
  async function macLogin(password) {
    const verifier = randomBytes(48).toString('base64url')
    const challenge = createHash('sha256').update(verifier).digest('base64url')
    const state = randomUUID()
    const path = endpoint + '&' + new URLSearchParams({port:'4444', state, challenge})
    const response = await call({register:false, password}, path)
    const target = new URL((await response.json()).location)
    assert.equal(target.origin + target.pathname, 'http://127.0.0.1:4444/callback')
    assert.equal(target.searchParams.get('state'), state)
    const exchange = await call({code:target.searchParams.get('code'), verifier}, 'exchange')
    assert.equal(exchange.status, 200)
    const { token } = await exchange.json()
    return new Request(origin, {headers:{authorization:'Bearer ' + token}})
  }
  function browser(result) {
    assert.equal(result.status, 200)
    return new Request(origin, {headers:{cookie:result.headers.get('set-cookie').split(';')[0]}})
  }

  assert.equal((await call({register:true,password})).status, 202)
  const first = browser(await call({action:'register', code:mail.code, password}))
  const { actor } = await session(first)
  const mac = await macLogin(password)
  assert.equal((await session(mac)).actor, actor)
  const original = authenticatedKey(first)
  await t.test('both sessions see the same trial, hold and reactivation', async subtest => {
    const { default: gateway } = await import('../api/portal.js')
    const env = process.env
    const price = 'price_test'
    const customer = 'cus_' + randomBytes(12).toString('hex')
    process.env = { ...env, HP_STRIPE_KEY: 'rk_test_fixture', HP_STRIPE_PRICE: price, HP_STRIPE_PORTAL: 'bpc_test' }
    subtest.after(() => { process.env = env })
    // Keep the real session, profile and sync reducers. Only the Stripe
    // subscription lookup is simulated, with a fresh customer for this run.
    let status = 'trialing'
    const request = globalThis.fetch
    const until = Math.floor(Date.now() / 1000) + 600
    subtest.mock.method(globalThis, 'fetch', (input, options) => {
      const url = new URL(input)
      if (url.origin !== 'https://api.stripe.com') return request(input, options)
      assert.equal(url.pathname, '/v1/subscriptions')
      assert.equal(url.searchParams.get('customer'), customer)
      assert.equal(url.searchParams.get('price'), price)
      return Response.json({object:'list', data:[{
        status, customer, livemode:false, trial_end:until,
        items:{data:[{price:{id:price}, current_period_end:until}]},
      }]})
    })
    const post = (device, route, data = {}) => gateway.fetch(new Request(origin + '/api/' + route, {
      method:'POST', headers:{...Object.fromEntries(device.headers), origin, 'content-type':'application/json'},
      body:JSON.stringify(data),
    }))
    const plan = async device => (await post(device, 'billing/status')).json()
    const pull = device => post(device, 'sync', {actor, cursor:0, ops:[]})
    assert.equal((await plan(first)).trialDays, 7)
    assert.equal((await pull(mac)).status, 402)
    await withSession(original, () => update('profile:' + actor, p => ({...p, billing:{customer}})))
    assert.equal((await plan(mac)).status, 'trialing')
    assert.equal((await pull(first)).status, 200)
    status = 'canceled'
    assert.equal((await plan(first)).trialDays, 0)
    assert.equal((await pull(mac)).status, 402)
    status = 'active'
    assert.equal((await plan(first)).access, true)
    assert.equal((await pull(mac)).status, 200)
  })
  const saved = await withSession(original, () => sync(actor, {actor, cursor:0, ops:[
    {id:randomUUID(), kind:'pref', key:'goal', value:5, at:Date.now()},
  ]}))
  assert.equal(saved.acked.length, 1)
  const before = await withSession(original, () => get('sync:' + actor))
  assert.equal((await call({action:'recover'})).status, 202)
  const reset = {action:'reset', code:mail.code, password:randomUUID()}
  const results = await Promise.all([call(reset), call(reset)])
  assert.deepEqual(results.map(r => r.status).sort(), [200,401])
  assert.equal(await session(first), null)
  assert.equal(await session(mac), null)
  await assert.rejects(withSession(original, () => cas('profile:' + actor, 0, {name:'stale'})),
    error => error.body?.includes('inactive session'))
  await assert.rejects(withSession(authenticatedKey(mac), () => deleteAccountData()),
    error => error.body?.includes('inactive session'))
  const fresh = browser(await call({register:false, password:reset.password}))
  assert.equal((await session(fresh)).actor, actor)
  await assert.rejects(withSession(original, () => get('sync:' + actor)), /inactive session/)
  assert.deepEqual(await withSession(authenticatedKey(fresh), () => get('sync:' + actor)), before)
  const freshMac = await macLogin(reset.password)
  assert.equal((await session(freshMac)).actor, actor)
  const restored = await withSession(authenticatedKey(freshMac), () => sync(actor, {actor, cursor:0, ops:[]}))
  assert.equal(restored.changes[0].value, 5)
  await withSession(authenticatedKey(fresh), () => deleteAccountData())
  assert.equal(await get('password:' + actor), null)
  assert.equal(await session(fresh), null)
  assert.equal(await session(freshMac), null)
  for (const request of [first, mac, freshMac]) {
    const key = authenticatedKey(request)
    const prior = await get(key)
    if (prior) await cas(key, prior.version, null)
  }
})

test('unverified password records cannot authorize gateway or reducer writes', {
  skip: process.env.HP_TEST_DB !== '1' || !process.env.HP_DB_NAME?.startsWith('hall-pass-test-') ||
    process.env.HP_DB_URL !== 'http://127.0.0.1:3700',
}, async t => {
  const { legacyPassword } = await import('./auth-fixture.js')
  const { authenticatedKey, session } = await import('./auth.js')
  const { withSession } = await import('./db.js')
  const origin = 'http://127.0.0.1:7402'
  process.env.HP_AUTH_MODE = 'direct'
  process.env.HP_ORIGIN = origin
  const id = randomUUID()
  const email = id + '@example.invalid'
  const actor = createHash('sha256').update('password:' + email).digest('hex')
  const password = randomUUID()
  const old = new Request(origin, { headers:{authorization:'Bearer ' + randomBytes(48).toString('base64url')} })
  const key = authenticatedKey(old)
  const createdAt = Date.now()
  assert(await cas('password:' + actor, 0, legacyPassword(password)))
  await assert.rejects(cas(key, 0, {v:1, actor, email, createdAt, expiresAt:createdAt + 60000}),
    error => error.body?.includes('inactive session'))
  assert(await cas(key, 0, {v:1, actor, email, provider:'email', name:'Reader', createdAt, expiresAt:createdAt + 60000}))
  t.after(async () => {
    for (const name of [key, 'password:' + actor]) {
      const row = await get(name)
      if (row) await cas(name, row.version, null)
    }
  })
  assert.equal(await session(old), null)
  await assert.rejects(withSession(key, () => cas('profile:' + actor, 0, {name:'stale'})),
    error => error.body?.includes('inactive session'))
  await assert.rejects(withSession(key, () => get('profile:' + actor)), /inactive session/)
  assert.equal(await get('profile:' + actor), null)
})

const localFixtures = process.env.HP_TEST_DB === '1' &&
  process.env.HP_DB_NAME?.startsWith('hall-pass-test-') && process.env.HP_DB_URL === 'http://127.0.0.1:3700'

test('same-mailbox profiles remain isolated across expiry, switching and offline replay', {
  skip: !localFixtures,
}, async t => {
  const { accountLifecycle } = await import('../../scripts/study-lifecycle.mjs')
  await accountLifecycle(t)
})

test('retention removes expired transient rows and only the challenge of a verified password', {
  skip: !localFixtures,
}, async t => {
  const { transientRetention } = await import('../../scripts/study-lifecycle.mjs')
  await transientRetention(t)
})

test('isolated restore reconciles later deletion, catches up a newer cursor and retries an unsent draft', {
  skip: !localFixtures || !process.env.HP_TEST_RESTORE_DATABASE,
}, async t => {
  const { restoreStudy } = await import('../../scripts/study-lifecycle.mjs')
  await restoreStudy(t)
})
