import test from 'node:test'
import assert from 'node:assert/strict'
import { randomUUID, createHash, randomBytes } from 'node:crypto'
import { get, cas, update } from './db.js'

test('only the migration build accepts v1 and upgrades every study row exactly once', {
  skip: process.env.HP_TEST_DB !== '1' || !process.env.HP_DB_NAME?.startsWith('hall-pass-test-'),
}, async t => {
  const {HP_DB_NAME:name, HP_DB_URL:base, HP_DB_TOKEN:token} = process.env
  assert.equal(base, 'http://127.0.0.1:3700')
  assert.match(name, /^hall-pass-test-[a-z0-9-]+$/)
  const migrate = count => fetch(base + '/v1/database/' + name + '/call/migrate_study_records?confirmed=true', {
    method:'POST', headers:{authorization:'Bearer ' + token, 'content-type':'application/json'},
    body:JSON.stringify([count]),
  })
  const keys = [randomBytes(32), randomBytes(32)].map(id => 'sync:' + id.toString('hex'))
  const prior = {v:1, cursor:8, events:[{seq:8, id:randomUUID(), kind:'draft', key:'lesson',
    value:{text:'  hello ☾', base:''}, at:1}], seen:[]}
  t.after(async () => {
    for (const key of keys) {
      const row = await get(key)
      if (row) await cas(key, row.version, null)
    }
  })
  if (process.env.HP_TEST_MIGRATION !== '1') {
    await assert.rejects(() => cas(keys[0], 0, prior), error => error.body?.includes('invalid study schema'))
    assert.equal(await get(keys[0]), null)
    return
  }
  for (const key of keys) assert(await cas(key, 0, prior))
  assert.equal((await migrate(1)).ok, false)
  assert.equal((await get(keys[0])).version, 1)
  for (let attempt = 0; attempt < 2; attempt++) {
    const response = await migrate(2)
    assert(response.ok, await response.text())
  }
  for (const key of keys) assert.deepEqual(await get(key), {version:2, value:{...prior,v:2,resolved:[]}})
})

test('rotating a portal grant preserves state and retires the previous delegate', {
  skip: process.env.HP_TEST_DB !== '1' || process.env.HP_TEST_ROTATION !== '1',
}, async () => {
  const {HP_DB_URL:base, HP_DB_NAME:name, HP_DB_TOKEN:owner, HP_TEST_PUBLISHER:publisher} = process.env
  assert.equal(base, 'http://127.0.0.1:3700')
  assert.match(name, /^hall-pass-test-check-[0-9]+-[0-9]+$/)
  assert.match(publisher, /^[a-f0-9]{64}$/)
  const identity = async () => {
    const response = await fetch(base + '/v1/identity', {method:'POST', redirect:'error'})
    assert(response.ok)
    return response.json()
  }
  const grant = async id => {
    const response = await fetch(base + '/v1/database/' + name + '/call/set_portal?confirmed=true', {
      method:'POST', redirect:'error',
      headers:{authorization:'Bearer ' + owner, 'content-type':'application/json'},
      // Identity is a product wrapping an unsigned 256-bit integer.
      body:JSON.stringify([['0x' + id]]),
    })
    assert(response.ok, 'grant failed with HTTP ' + response.status)
  }
  const first = await identity()
  const next = await identity()
  const key = 'sync:' + randomBytes(32).toString('hex')
  const study = {v:2, cursor:0, events:[], seen:[], resolved:[]}
  try {
    await grant(first.identity)
    process.env.HP_DB_TOKEN = first.token
    assert(await cas(key, 0, study))
    await grant(next.identity)
    await assert.rejects(() => get(key), /not authorized/)
    await assert.rejects(() => cas(key, 1, study), error => error.body?.includes('gateway owner only'))
    process.env.HP_DB_TOKEN = next.token
    assert.deepEqual(await get(key), {version:1, value:study})
    assert(await cas(key, 1, study))
  } finally {
    process.env.HP_DB_TOKEN = owner
    await grant(publisher)
    const row = await get(key)
    if (row) await cas(key, row.version, null)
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

test('email reset fences in-flight writes in the reducer and preserves the same learner', {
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
  const saved = await withSession(original, () => sync(actor, {actor, cursor:0, ops:[
    {id:randomUUID(), kind:'pref', key:'goal', value:5, at:Date.now()},
  ]}))
  assert.equal(saved.acked.length, 1)
  const before = await get('sync:' + actor)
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
  assert.deepEqual(await get('sync:' + actor), before)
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
  assert.equal(await get('profile:' + actor), null)
})

test('same-mailbox profiles remain isolated across expiry, switching and offline replay', {
  skip: process.env.HP_TEST_DB !== '1' || !process.env.HP_DB_NAME?.startsWith('hall-pass-test-') ||
    process.env.HP_DB_URL !== 'http://127.0.0.1:3700',
}, async t => {
  const {authRoute, authenticatedKey, session} = await import('./auth.js')
  const {default:portal} = await import('../api/portal.js')
  const origin = 'http://127.0.0.1:7402'
  const env = process.env
  t.after(() => { process.env = env })
  process.env = {...env, HP_AUTH_MODE:'direct', HP_ORIGIN:origin,
    HALL_PASS_GITHUB_CLIENT_ID:'local', HALL_PASS_GITHUB_CLIENT_SECRET:'local'}
  const id = randomUUID(), email = id + '@example.invalid', password = randomUUID()
  const mail = {key:randomUUID(), async send(message) { this.code = message.code }}
  const githubId = randomBytes(6).readUIntBE(0,6)
  const deps = {mail, fetch:async url => {
    if (url.endsWith('/access_token')) return Response.json({access_token:'local'})
    if (url.endsWith('/emails')) return Response.json([{email, primary:true, verified:true}])
    return Response.json({id:githubId, login:'test-reader'})
  }}
  const request = (path, data, cookie = '') => new Request(origin + path, {
    method: data ? 'POST' : 'GET', body: data && JSON.stringify(data),
    headers: {cookie, origin, 'content-type':'application/json', 'x-vercel-forwarded-for':id},
  })
  const auth = (path, data, cookie) => authRoute(request('/api/auth/' + path, data, cookie), deps)
  const cookie = res => res.headers.get('set-cookie').split(';')[0]
  const api = (user, path, data) => portal.fetch(request('/api/' + path, data, user))
  const emailLogin = 'login?provider=email'
  assert.equal((await auth(emailLogin, {email,password,register:true})).status, 202)
  const original = cookie(await auth(emailLogin, {email,password,code:mail.code,action:'register'}))
  const {actor,provider} = await session(request('/', null, original))
  assert.equal(provider, 'email')
  // Plan updates are independent of registration, credentials and study records.
  const preference = 'access-request:' + createHash('sha256').update('email:' + email).digest('hex')
  t.after(async () => {
    const row = await get(preference)
    if (row) await cas(preference, row.version, null)
  })
  assert.equal(await get(preference), null)
  const records = () => Promise.all(['profile:', 'password:', 'sync:'].map(prefix => get(prefix + actor)))
  const beforeUpdates = await records()
  assert.equal((await api(original, 'request-access', {email,interest:'invalid'})).status, 400)
  assert.equal((await api(original, 'request-access', {email,interest:'cloud'})).status, 200)
  assert.equal((await get(preference)).value.interest, 'cloud')
  assert.deepEqual(await records(), beforeUpdates)
  assert.equal((await session(request('/', null, original))).actor, actor)
  const { read } = await import('./read.js')
  const [course] = JSON.parse(await read('/data/catalog.json'))
  const [lesson] = course.courses[0].chapters[0].lessons
  const value = {text:'offline work', exerciseId:lesson.exerciseId, revision:lesson.revision, base:''}
  const pending = {actor, cursor:0, ops:[{id:randomUUID(),kind:'draft',key:lesson.id,value,at:Date.now()}]}
  const sessionKey = authenticatedKey(request('/', null, original))
  const row = await get(sessionKey)
  assert(await cas(sessionKey, row.version, {...row.value, expiresAt:Date.now() - 1}))
  assert.equal((await api(original, 'sync', pending)).status, 401)

  const start = await auth('login?provider=github')
  const state = new URL(start.headers.get('location')).searchParams.get('state')
  const other = cookie(await auth('callback/github?code=fixture&state=' + state, null, cookie(start)))
  const account = await (await api(other, 'me', {})).json()
  assert.equal(account.provider, 'github')
  assert.equal(account.email, email)
  assert.notEqual(account.actor, actor)
  assert.equal((await api(other, 'sync', pending)).status, 409)
  assert.equal((await api(other, 'auth/sign-out', {actor})).status, 409)
  assert.equal(await get('sync:' + account.actor), null)
  assert.equal(await get('sync:' + actor), null)

  const fresh = cookie(await auth(emailLogin + '&resume=' + actor + '&method=email', {email,password,register:false}))
  const verifier = randomBytes(48).toString('base64url')
  const params = new URLSearchParams({resume:actor, method:'email', port:'4891',
    state:randomUUID(), challenge:createHash('sha256').update(verifier).digest('base64url')})
  const handoff = await auth(emailLogin + '&' + params, {email,password,register:false})
  const callback = new URL((await handoff.json()).location)
  assert.equal(callback.searchParams.get('state'), params.get('state'))
  const mac = await (await auth('exchange', {code:callback.searchParams.get('code'),verifier})).json()
  assert.equal(mac.actor, actor)
  assert.equal(mac.provider, provider)
  const nativeSync = async () => {
    const upload = request('/api/sync', pending)
    upload.headers.set('authorization', 'Bearer ' + mac.token)
    return (await portal.fetch(upload)).json()
  }
  const committed = await nativeSync()
  assert.deepEqual(committed.draftResults, [{id:pending.ops[0].id,headId:pending.ops[0].id,conflictId:''}])
  assert.deepEqual(committed.resolvedConflictIds, [])
  assert.equal(committed.provider, provider)
  assert.deepEqual(committed.acked, [pending.ops[0].id])
  assert.equal((await nativeSync()).cursor, committed.cursor)
  const replay = await (await api(fresh, 'sync', {actor, cursor:0, ops:[]})).json()
  assert.equal(replay.provider, provider)
  assert.equal(replay.cursor, committed.cursor)
  assert.equal(replay.changes.length, 1)
  assert.equal(replay.changes[0].kind, 'draft')
  assert.equal(replay.changes[0].value.text, value.text)
  assert.equal(await get('sync:' + account.actor), null)
  const pendingGrant = new URL((await (await auth(emailLogin + '&' + params, {email,password,register:false})).json()).location)
  const grantCode = pendingGrant.searchParams.get('code')
  const grantKey = 'auth:code:' + createHash('sha256').update(grantCode).digest('hex')
  const macRequest = new Request(origin, {headers:{authorization:'Bearer ' + mac.token}})
  const macKey = authenticatedKey(macRequest)
  const macRecord = (await get(macKey)).value
  assert(await get(grantKey))
  for (const [user,owner] of [[other,account.actor],[fresh,actor]]) {
    assert.equal((await api(user, 'auth/delete-user', {actor:owner, confirmation:'DELETE'})).status, 200)
  }

  for (const key of [macKey,grantKey,'sync:' + actor,'password:' + actor,'profile:' + actor,'assessment:' + actor])
    assert.equal(await get(key), null)
  assert.equal((await auth('exchange', {code:grantCode, verifier})).status, 401)
  assert.equal(await session(macRequest), null)
  const {withSession} = await import('./db.js')
  await assert.rejects(withSession(macKey, () => cas('sync:' + actor, 0, pending)),
    error => error.body?.includes('inactive session'))
  // A grant racing deletion must fail even when its write arrives afterwards.
  await assert.rejects(cas(macKey, 0, macRecord), error => error.body?.includes('inactive session'))

  // Re-register twice with the same email and login method. Returning through
  // the old native resume URL or retrying the old web queue cannot repopulate it.
  let deleted = actor
  for (let pass = 1; pass <= 2; pass++) {
    assert.equal((await auth(emailLogin, {email,password,register:true})).status, 202)
    const again = cookie(await auth(emailLogin, {email,password,code:mail.code,action:'register'}))
    const current = await (await api(again, 'me', {})).json()
    assert.notEqual(current.actor, actor)
    assert.notEqual(current.actor, deleted)
    assert.equal(current.provider, 'email')
    assert.equal((await auth(emailLogin + '&resume=' + deleted + '&method=email', {email,password,register:false})).status, 409)
    assert.equal((await auth(emailLogin + '&resume=' + current.actor + '&method=email', {email,password,register:false})).status, 200)
    assert.equal((await api(again, 'sync', pending)).status, 409)
    assert.equal((await api(fresh, 'sync', pending)).status, 401)
    assert.equal(await get('sync:' + current.actor), null)
    assert.equal((await api(again, 'sync', {...pending,actor:current.actor})).status, 200)
    assert.equal((await api(again, 'auth/delete-user', {actor:current.actor, confirmation:'DELETE'})).status, 200)
    assert.equal(await get('sync:' + current.actor), null)
    assert.equal(await get('password:' + current.actor), null)
    assert.deepEqual(await get('deleted:' + actor), {version:pass + 1, value:{}})
    assert.equal(await get('deleted:' + current.actor), null)
    deleted = current.actor
  }
  const next = await auth('login?provider=github')
  const nextState = new URL(next.headers.get('location')).searchParams.get('state')
  const github = cookie(await auth('callback/github?code=fixture&state=' + nextState, null, cookie(next)))
  const renewed = await (await api(github, 'me', {})).json()
  assert.equal(renewed.provider, 'github')
  assert.notEqual(renewed.actor, account.actor)
  assert.equal((await api(github, 'sync', {...pending,actor:account.actor})).status, 409)
  assert.equal((await api(github, 'auth/delete-user', {actor:renewed.actor, confirmation:'DELETE'})).status, 200)
})

test('retention removes expired transient rows and only the challenge of a verified password', {
  skip: process.env.HP_TEST_DB !== '1' || !process.env.HP_DB_NAME?.startsWith('hall-pass-test-') ||
    process.env.HP_DB_URL !== 'http://127.0.0.1:3700',
}, async () => {
  const expired = Date.now() - 60000
  const actor = randomBytes(32).toString('hex')
  const grant = {actor, provider:'google', createdAt:expired - 1, expiresAt:expired}
  for (const [prefix,value] of [
    ['session:',grant], ['auth:code:',{identity:grant,expiresAt:expired}],
    ['auth:state:',{expiresAt:expired}], ['access-limit:',{expiresAt:expired}],
    ['login-limit:',{until:expired}], ['mail-limit:reset:',{until:expired}], ['code-limit:',{until:expired}],
    ['password:',{challenge:{expiresAt:expired}}], ['access-request:',{at:expired - 90*86400000}],
  ]) {
    const key = prefix + actor
    assert(await cas(key, 0, value))
    assert.equal(await get(key), null, prefix)
  }
  const key = 'password:' + actor
  const credential = {hash:randomUUID(),credentialId:randomUUID(),verifiedAt:expired}
  assert(await cas(key, 0, {...credential, challenge:{expiresAt:expired}}))
  assert.deepEqual(await get(key), {version:2, value:credential})
  const active = {...credential, challenge:{expiresAt:Date.now() + 60000}}
  assert(await cas(key, 2, active))
  assert.deepEqual(await get(key), {version:3, value:active})
  assert(await cas(key, 3, null))
})

// Opt in with a second, independently published disposable database. The
// restore fixture deliberately excludes credentials, sessions and real data.
test('isolated restore reconciles later deletion, catches up a newer cursor and retries an unsent draft', {
  skip: process.env.HP_TEST_DB !== '1' || !process.env.HP_TEST_RESTORE_DATABASE,
}, async t => {
  const { mkdtemp, readFile, rm, writeFile } = await import('node:fs/promises')
  const { tmpdir } = await import('node:os')
  const { join } = await import('node:path')
  const { withSession, deleteAccountData } = await import('./db.js')
  const { sync } = await import('./sync.js')
  const { read } = await import('./read.js')
  const source = process.env.HP_DB_NAME
  const target = process.env.HP_TEST_RESTORE_DATABASE
  assert.equal(process.env.HP_DB_URL, 'http://127.0.0.1:3700')
  assert.match(source, /^hall-pass-test-[a-z0-9-]+$/)
  assert.match(target, /^hall-pass-test-restore-[a-z0-9-]+$/)
  assert.notEqual(source, target)
  const folder = await mkdtemp(join(tmpdir(), 'hp-test-restore-'))
  t.after(async () => {
    process.env.HP_DB_NAME = source
    await rm(folder, {force:true, recursive:true})
  })
  const save = (name, data) => writeFile(join(folder, name), JSON.stringify(data), {mode:0o600})
  const load = async name => JSON.parse(await readFile(join(folder, name), 'utf8'))
  const [one, two] = [randomBytes(32).toString('hex'), randomBytes(32).toString('hex')]
  const [course] = JSON.parse(await read('/data/catalog.json'))
  const [lesson] = course.courses[0].chapters[0].lessons
  const draft = (text, base = '') => ({
    id:randomUUID(), kind:'draft', key:lesson.id, at:Date.now(),
    value:{text, base, exerciseId:lesson.exerciseId, revision:lesson.revision},
  })
  const open = async actor => {
    const key = 'session:' + randomUUID()
    assert(await cas(key, 0, {actor, provider:'oidc', createdAt:Date.now(), expiresAt:Date.now() + 60000}))
    return {
      run:(cursor, ops) => withSession(key, () => sync(actor, {actor, cursor, ops})),
      remove:() => withSession(key, deleteAccountData),
    }
  }

  const first = await open(one), second = await open(two)
  const initial = draft('before backup')
  await first.run(0, [initial])
  await second.run(0, [draft('removed after backup')])
  const snapshot = await Promise.all([one, two].map(async actor => ({
    actor, value:(await get('sync:' + actor)).value,
  })))
  await save('snapshot', snapshot)
  const confirmed = draft('acknowledged after backup', initial.id)
  const client = await first.run(1, [confirmed])
  assert.equal(client.cursor, 2)
  assert.deepEqual(client.acked, [confirmed.id])
  const unsent = draft('unsent edit ✓', confirmed.id)
  await save('client', {cursor:client.cursor, ops:[unsent]})
  await second.remove()
  await save('journal', {deletion:await get('deleted:' + two), commits:[confirmed]})

  const start = performance.now()
  process.env.HP_DB_NAME = target
  assert.equal(await get('sync:' + one), null)
  const journal = await load('journal')
  assert.deepEqual(journal.deletion, {version:1, value:{}})
  assert(await cas('deleted:' + two, 0, journal.deletion.value))
  const restored = await load('snapshot')
  assert.deepEqual(restored, snapshot)
  for (const {actor, value} of restored) {
    if (await get('deleted:' + actor)) continue
    assert(await cas('sync:' + actor, 0, value))
  }
  assert.equal(await get('sync:' + two), null)
  await assert.rejects(open(two), error => error.body?.includes('inactive session'))

  const recovery = await open(one)
  const queued = await load('client')
  const before = await get('sync:' + one)
  // A device ahead of the backup must stop. Never rewind its cursor.
  await assert.rejects(recovery.run(queued.cursor, queued.ops), error => error.status === 409)
  assert.deepEqual(await get('sync:' + one), before)
  assert.deepEqual(await load('client'), queued)
  const caughtUp = await recovery.run(before.value.cursor, journal.commits)
  assert.equal(caughtUp.cursor, queued.cursor)
  assert.deepEqual(caughtUp.changes, [confirmed])
  const replay = await recovery.run(queued.cursor, queued.ops)
  assert.deepEqual(replay.acked, [unsent.id])
  assert.deepEqual(replay.rejected, [])
  const final = await get('sync:' + one)
  assert.deepEqual(await recovery.run(queued.cursor, queued.ops), replay)
  assert.deepEqual(await get('sync:' + one), final)
  const fresh = await open(one)
  const check = await fresh.run(0, [])
  assert.equal(check.cursor, 3)
  assert.deepEqual(check.changes, [unsent])
  assert.equal(await get('sync:' + two), null)
  t.diagnostic('Isolated logical restore through final integrity checks took ' +
    Math.ceil(performance.now() - start) + ' ms for two synthetic actors, one deletion and one replay.')
  await recovery.remove()
  process.env.HP_DB_NAME = source
  await first.remove()
})
