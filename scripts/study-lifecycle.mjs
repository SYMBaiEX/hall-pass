// Shared by the loopback database tests and the isolated Maincloud rehearsal.
// All fixtures use random actors and synthetic mail. No real accounts are read.
import assert from 'node:assert/strict'
import { randomBytes, randomUUID, createHash } from 'node:crypto'
import { get, cas, withSession, deleteAccountData } from '../website/server/db.js'
import { sync } from '../website/server/sync.js'
import { read } from '../website/server/read.js'

function checkDatabase() {
  const {HP_DB_URL:url, HP_DB_NAME:name, HP_TEST_RESTORE_DATABASE:target} = process.env
  if (url === 'http://127.0.0.1:3700') {
    assert.match(name, /^hall-pass-test-[a-z0-9-]+$/)
    return
  }
  assert.equal(url, 'https://maincloud.spacetimedb.com')
  assert.match(name, /^hall-pass-test-drill-[a-f0-9]{24}$/)
  assert.equal(target, name.replace('-drill-', '-restore-'))
}

// Unscoped access here is restricted to the local publisher. Hosted callers
// provide a publisher count query over the newly created synthetic database.
async function localAbsent(actor) {
  assert.equal(process.env.HP_DB_URL, 'http://127.0.0.1:3700')
  for (const prefix of ['profile:', 'sync:', 'assessment:']) assert.equal(await get(prefix + actor), null)
}

async function open(actor) {
  const key = 'session:' + randomUUID()
  assert(await cas(key, 0, {actor, provider:'oidc', createdAt:Date.now(), expiresAt:Date.now() + 60000}))
  return {
    actor,
    read:name => withSession(key, () => get(name)),
    write:(name, version, value) => withSession(key, () => cas(name, version, value)),
    run:(cursor, ops) => withSession(key, () => sync(actor, {actor, cursor, ops})),
    remove:() => withSession(key, deleteAccountData),
  }
}

// Exercise the same grant transition against a loopback publisher and Maincloud CLI.
export async function rotatePortal(grant) {
  checkDatabase()
  const identity = async () => {
    const response = await fetch(process.env.HP_DB_URL + '/v1/identity', {
      method:'POST', redirect:'error', signal:AbortSignal.timeout(8000), headers:{accept:'application/json'},
    })
    assert(response.ok, 'Temporary portal identity unavailable')
    const delegate = await response.json()
    assert.match(delegate.identity, /^[a-f0-9]{64}$/)
    assert(typeof delegate.token === 'string' && delegate.token.length > 0)
    return delegate
  }
  const first = await identity()
  const next = await identity()
  await grant(first.identity)
  process.env.HP_DB_TOKEN = first.token
  const a = await open(randomBytes(32).toString('hex'))
  const b = await open(randomBytes(32).toString('hex'))
  const study = {v:2, cursor:0, events:[], seen:[], resolved:[]}
  const needsSession = error => error.body?.includes('session required')
  for (const [prefix, value] of [['sync:',study], ['profile:',{name:'Reader'}], ['assessment:',{status:'started'}]]) {
    const key = prefix + a.actor
    await assert.rejects(get(key), /not authorized/)
    await assert.rejects(cas(key, 0, value), needsSession)
    assert(await a.write(key, 0, value))
    await assert.rejects(get(key), /not authorized/)
    await assert.rejects(cas(key, 1, null), needsSession)
    await assert.rejects(b.read(key), /actor mismatch/)
    await assert.rejects(b.write(key, 1, value), error => error.body?.includes('actor mismatch'))
    assert.deepEqual(await a.read(key), {version:1, value})
  }
  await assert.rejects(cas('deleted:' + a.actor, 0, {}), needsSession)
  const key = 'sync:' + a.actor
  await grant(next.identity)
  await assert.rejects(a.read(key), /inactive session/)
  await assert.rejects(a.write(key, 1, study), error => error.body?.includes('gateway owner only'))
  process.env.HP_DB_TOKEN = next.token
  assert.deepEqual(await a.read(key), {version:1, value:study})
  assert(await a.write(key, 1, study))
  await a.remove()
  await assert.rejects(a.read(key), /inactive session/)
  await assert.rejects(cas('deleted:' + a.actor, 1, null), needsSession)
  await b.remove()
  return next.identity
}

export async function accountLifecycle(t, absent = localAbsent) {
  checkDatabase()
  const origin = 'http://127.0.0.1:7402'
  const env = process.env
  t.after(() => { process.env = env })
  process.env = {...env, HP_AUTH_MODE:'direct', HP_ORIGIN:origin,
    HALL_PASS_GITHUB_CLIENT_ID:'local', HALL_PASS_GITHUB_CLIENT_SECRET:'local'}
  const {authRoute, authenticatedKey, session} = await import('../website/server/auth.js')
  const {default:portal} = await import('../website/api/portal.js')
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
  const scoped = (user, key) => withSession(authenticatedKey(request('/', null, user)), () => get(key))
  const records = () => Promise.all([
    scoped(original, 'profile:' + actor), get('password:' + actor), scoped(original, 'sync:' + actor),
  ])
  const beforeUpdates = await records()
  assert.equal((await api(original, 'request-access', {email,interest:'invalid'})).status, 400)
  assert.equal((await api(original, 'request-access', {email,interest:'cloud'})).status, 200)
  assert.equal((await get(preference)).value.interest, 'cloud')
  assert.deepEqual(await records(), beforeUpdates)
  assert.equal((await session(request('/', null, original))).actor, actor)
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
  assert.equal(await scoped(other, 'sync:' + account.actor), null)
  await assert.rejects(scoped(original, 'sync:' + actor), /inactive session/)

  const fresh = cookie(await auth(emailLogin + '&resume=' + actor + '&method=email', {email,password,register:false}))
  assert.equal(await scoped(fresh, 'sync:' + actor), null)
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
  assert.equal(await scoped(other, 'sync:' + account.actor), null)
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

  await absent(actor)
  await absent(account.actor)
  for (const key of [macKey,grantKey,'password:' + actor])
    assert.equal(await get(key), null)
  assert.equal((await auth('exchange', {code:grantCode, verifier})).status, 401)
  assert.equal(await session(macRequest), null)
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
    assert.equal(await scoped(again, 'sync:' + current.actor), null)
    assert.equal((await api(again, 'sync', {...pending,actor:current.actor})).status, 200)
    assert.equal((await api(again, 'auth/delete-user', {actor:current.actor, confirmation:'DELETE'})).status, 200)
    await absent(current.actor)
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
}

export async function transientRetention() {
  checkDatabase()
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
}

export async function restoreStudy(t, absent = localAbsent) {
  checkDatabase()
  const { mkdtemp, readFile, rm, writeFile } = await import('node:fs/promises')
  const { tmpdir } = await import('node:os')
  const { join } = await import('node:path')
  const source = process.env.HP_DB_NAME
  const target = process.env.HP_TEST_RESTORE_DATABASE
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
  const first = await open(one), second = await open(two)
  const initial = draft('before backup')
  await first.run(0, [initial])
  await second.run(0, [draft('removed after backup')])
  const snapshot = await Promise.all([first, second].map(async user => ({
    actor:user.actor, value:(await user.read('sync:' + user.actor)).value,
  })))
  await save('snapshot', snapshot)
  const confirmed = draft('acknowledged after backup', initial.id)
  const client = await first.run(1, [confirmed])
  assert.equal(client.cursor, 2)
  assert.deepEqual(client.acked, [confirmed.id])
  const unsent = draft('unsent edit ✓', confirmed.id)
  await save('client', {cursor:client.cursor, ops:[unsent]})
  await second.remove()
  // Read the committed delta from the source, independently of the offline client's queue.
  // This fixture has exactly one non-compacted post-snapshot event, not a full event log.
  const delta = await first.run(snapshot[0].value.cursor, [])
  assert.equal(delta.more, false)
  assert.equal(delta.cursor, client.cursor)
  assert.deepEqual(delta.changes, [confirmed])
  await save('journal', {deletion:await get('deleted:' + two), commits:delta.changes})

  const start = performance.now()
  process.env.HP_DB_NAME = target
  const recovery = await open(one)
  assert.equal(await recovery.read('sync:' + one), null)
  const journal = await load('journal')
  assert.deepEqual(journal.deletion, {version:1, value:{}})
  // Replay the single recorded deletion through the public account lifecycle,
  // so the protected deletion marker is written only by hp_delete_account.
  const removed = await open(two)
  await removed.remove()
  assert.deepEqual(await get('deleted:' + two), journal.deletion)
  const restored = await load('snapshot')
  assert.deepEqual(restored, snapshot)
  for (const {actor, value} of restored) {
    if (await get('deleted:' + actor)) continue
    assert.equal(actor, recovery.actor)
    assert(await recovery.write('sync:' + actor, 0, value))
  }
  await absent(two)
  await assert.rejects(open(two), error => error.body?.includes('inactive session'))
  await assert.rejects(second.run(0, [draft('removed offline copy')]), /inactive session/)
  await absent(two)

  const queued = await load('client')
  const before = await recovery.read('sync:' + one)
  // A device ahead of the backup must stop. Never rewind its cursor.
  await assert.rejects(recovery.run(queued.cursor, queued.ops), error => error.status === 409)
  assert.deepEqual(await recovery.read('sync:' + one), before)
  assert.deepEqual(await load('client'), queued)
  const caughtUp = await recovery.run(before.value.cursor, journal.commits)
  assert.equal(caughtUp.cursor, queued.cursor)
  assert.deepEqual(caughtUp.changes, [confirmed])
  const replay = await recovery.run(queued.cursor, queued.ops)
  assert.deepEqual(replay.acked, [unsent.id])
  assert.deepEqual(replay.rejected, [])
  const final = await recovery.read('sync:' + one)
  assert.deepEqual(await recovery.run(queued.cursor, queued.ops), replay)
  assert.deepEqual(await recovery.read('sync:' + one), final)
  const fresh = await open(one)
  const check = await fresh.run(0, [])
  assert.equal(check.cursor, 3)
  assert.deepEqual(check.changes, [unsent])
  await absent(two)
  t.diagnostic('Isolated logical restore through final integrity checks took ' +
    Math.ceil(performance.now() - start) + ' ms for two synthetic actors, one deletion and one replay.')
  await recovery.remove()
  process.env.HP_DB_NAME = source
  await first.remove()
}
