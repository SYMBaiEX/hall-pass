import test from 'node:test'
import assert from 'node:assert/strict'
import { randomUUID, createHash, randomBytes } from 'node:crypto'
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

test('a pre-verification password profile keeps progress when it proves mailbox ownership', {
  skip: process.env.HP_TEST_DB !== '1' || !process.env.HP_DB_NAME?.startsWith('hall-pass-test-') ||
    process.env.HP_DB_URL !== 'http://127.0.0.1:3700',
}, async t => {
  const { scryptSync } = await import('node:crypto')
  const { authRoute, authenticatedKey, session } = await import('./auth.js')
  const { withSession, deleteAccountData } = await import('./db.js')
  const { sync } = await import('./sync.js')
  const origin = 'http://127.0.0.1:7402'
  process.env.HP_AUTH_MODE = 'direct'
  process.env.HP_ORIGIN = origin
  const id = randomUUID()
  const email = id + '@example.invalid'
  const actor = createHash('sha256').update('password:' + email).digest('hex')
  const password = randomUUID(), salt = randomUUID()
  const hash = scryptSync(password, salt, 64, { N:32768, r:8, p:3, maxmem:64*1024*1024 }).toString('hex')
  const old = new Request(origin, { headers:{authorization:'Bearer ' + randomBytes(48).toString('base64url')} })
  const key = authenticatedKey(old)
  const createdAt = Date.now()
  assert(await cas('password:' + actor, 0, {salt, hash}))
  assert(await cas(key, 0, {v:1, actor, email, name:'Reader', createdAt, expiresAt:createdAt + 60000}))
  t.after(async () => {
    const row = await get(key)
    if (row) await cas(key, row.version, null)
  })
  assert.equal((await session(old)).actor, actor)
  const saved = await withSession(key, () => sync(actor, {actor, cursor:0, ops:[
    {id:randomUUID(), kind:'pref', key:'goal', value:7, at:Date.now()},
  ]}))
  assert.equal(saved.acked.length, 1)
  const mail = {key:randomUUID(), async send(message) { this.code = message.code }}
  const post = data => authRoute(new Request(origin + '/api/auth/login?provider=email', {
    method:'POST', headers:{origin, 'content-type':'application/json', 'x-vercel-forwarded-for':id},
    body:JSON.stringify({email, ...data}),
  }), {mail})
  assert.equal((await post({action:'recover'})).status, 202)
  assert.equal(mail.code, undefined)
  assert.deepEqual(await (await post({register:false, password})).json(), {step:'verify'})
  const result = await post({action:'verify', password, code:mail.code})
  assert.equal(result.status, 200)
  const fresh = new Request(origin, {headers:{cookie:result.headers.get('set-cookie').split(';')[0]}})
  assert.equal((await session(fresh)).actor, actor)
  assert.equal(await session(old), null)
  await assert.rejects(withSession(key, () => deleteAccountData()), error => error.body?.includes('inactive session'))
  const restored = await withSession(authenticatedKey(fresh), () => sync(actor, {actor, cursor:0, ops:[]}))
  assert.equal(restored.changes[0].value, 7)
  await withSession(authenticatedKey(fresh), () => deleteAccountData())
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
  const mac = await (await auth('exchange', {code:callback.searchParams.get('code'),verifier,includeProvider:true})).json()
  assert.equal(mac.actor, actor)
  assert.equal(mac.provider, provider)
  const nativeSync = async () => {
    const upload = request('/api/sync', pending)
    upload.headers.set('authorization', 'Bearer ' + mac.token)
    return (await portal.fetch(upload)).json()
  }
  const committed = await nativeSync()
  assert.equal(committed.provider, undefined)
  assert.deepEqual(committed.acked, [pending.ops[0].id])
  assert.equal((await nativeSync()).cursor, committed.cursor)
  const replay = await (await api(fresh, 'sync', {actor, cursor:0, ops:[], includeProvider:true})).json()
  assert.equal(replay.provider, provider)
  assert.equal(replay.cursor, committed.cursor)
  assert.equal(replay.changes.length, 1)
  assert.equal(replay.changes[0].kind, 'draft')
  assert.equal(replay.changes[0].value.text, value.text)
  assert.equal(await get('sync:' + account.actor), null)
  for (const [user,owner] of [[other,account.actor],[fresh,actor]]) {
    assert.equal((await api(user, 'auth/delete-user', {actor:owner, confirmation:'DELETE'})).status, 200)
  }
})
