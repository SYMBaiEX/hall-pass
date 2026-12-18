import test from 'node:test'
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { authRoute, session } from './auth.js'
import { delivery } from './email.js'
import { legacyPassword, memoryStore } from './auth-fixture.js'

const origin = 'https://hallpasslabs.com'
process.env.HP_AUTH_MODE = 'direct'
process.env.HP_ORIGIN = origin
process.env.HALL_PASS_GITHUB_CLIENT_ID = 'fixture'
process.env.HALL_PASS_GITHUB_CLIENT_SECRET = 'fixture'
const email = 'student@example.org'
const password = 'a disposable test phrase'
const register = { email, password, register: true }
const login = { ...register, register: false }
const recover = { email, action: 'recover' }
const emailPath = 'login?provider=email'
const actor = createHash('sha256').update('password:' + email).digest('hex')
const key = 'password:' + actor
const browserRequest = response => new Request(origin, {headers: {cookie: response.headers.get('set-cookie').split(';')[0]}})
const deliveryKey = 'test-email-key'.repeat(4)

function fixture(waitUntil) {
  const mail = []
  const db = memoryStore()
  const sender = { key: deliveryKey, send: async message => mail.push(message) }
  async function provider(url) {
    if (url.endsWith('/access_token')) return Response.json({ access_token: 'fixture' })
    if (url.endsWith('/emails')) return Response.json([{ email: 'student@example.org', verified: true, primary: true }])
    return Response.json({ id: 52, login: 'student' })
  }
  const call = (path, data, cookie = '') => authRoute(new Request(origin + '/api/auth/' + path, {
    method: data ? 'POST' : 'GET', headers: { origin, cookie, 'content-type': 'application/json' },
    body: data && JSON.stringify(data),
  }), { db, fetch: provider, mail: sender, waitUntil })
  return { call, db, mail, sender }
}
test('direct provider binds the callback to the browser and consumes it once', async () => {
  const {call, db} = fixture()
  assert.match((await call('login')).headers.get('location'), /^\/sign-in/)
  const start = await call('login?provider=github&next=/learn')
  const url = new URL(start.headers.get('location'))
  assert.equal(url.hostname, 'github.com')
  assert.equal(url.searchParams.get('redirect_uri'), origin + '/api/auth/callback/github')
  const path = 'callback/github?code=sample&state=' + url.searchParams.get('state')
  const cookie = start.headers.get('set-cookie').split(';')[0]
  assert.match((await call(path)).headers.get('location'), /expired/)
  const result = await call(path, null, cookie)
  assert.equal(result.headers.get('location'), '/learn')
  const browser = new Request(origin, {headers: {cookie:result.headers.get('set-cookie').split(';')[0]}})
  assert.equal((await session(browser, {db})).name, 'student')
  assert.match((await call(path, null, cookie)).headers.get('location'), /expired/)
})
async function verified(f) {
  const pending = await f.call(emailPath, register)
  assert.equal(pending.status, 202)
  assert.equal(pending.headers.get('set-cookie'), null)
  assert.deepEqual(await pending.json(), { step: 'register' })
  const code = f.mail.at(-1).code
  assert.match(code, /^[0-9]{8}$/)
  assert.equal(f.db.get(key).value.hash, undefined)
  assert.equal((await f.call(emailPath, login)).status, 401)
  const result = await f.call(emailPath, { ...login, action: 'register', code })
  assert.equal(result.status, 200)
  return browserRequest(result)
}

test('verified browser and one-use Mac exchange share an actor and reset revokes both', async () => {
  const f = fixture()
  const { call, db, mail } = f
  const browser = await verified(f)
  assert.equal((await session(browser, {db})).actor, actor)
  const verifier = 'x'.repeat(48)
  const challenge = createHash('sha256').update(verifier).digest('base64url')
  const path = emailPath + '&port=4444&state=abcdef0123456789&challenge=' + challenge
  async function handoff() {
    const url = new URL((await (await call(path, login)).json()).location)
    assert.equal(url.origin, 'http://127.0.0.1:4444')
    return {code: url.searchParams.get('code'), verifier}
  }
  const exchange = await handoff()
  const native = await (await call('exchange', exchange)).json()
  assert.equal(native.actor, actor)
  const mac = new Request(origin, {headers:{authorization:'Bearer ' + native.token}})
  assert.equal((await session(mac, {db})).actor, actor)
  assert.equal((await call('exchange', exchange)).status, 401)
  const pending = await handoff()
  assert.equal((await call(path, recover)).status, 202)
  assert.equal((await session(mac, {db})).actor, actor)
  const reset = {email, action:'reset', code:mail.at(-1).code, password:'another test phrase'}
  const results = await Promise.all([call(path, reset), call(path, reset)])
  assert.deepEqual(results.map(r => r.status).sort(), [200,401])
  assert.deepEqual(await results.find(r => r.ok).json(), {reset:true})
  assert.equal(await session(mac, {db}), null)
  assert.equal(await session(browser, {db}), null)
  assert.equal((await call('exchange', pending)).status, 401)
  assert.equal((await call(emailPath, login)).status, 401)
  const again = await call(emailPath, {...login, password:reset.password})
  assert.equal((await session(browserRequest(again), {db})).actor, actor)
})

test('unverified password records cannot sign in, register over existing data or reset', async () => {
  const {call, db, mail} = fixture()
  const unknown = await call(emailPath, recover)
  assert.equal(unknown.status, 202)
  db.cas(key, 0, legacyPassword(password))
  const legacy = await call(emailPath, recover)
  assert.deepEqual(await legacy.json(), await unknown.json())
  assert.equal((await call(emailPath, {...login, password:'wrong password'})).status, 401)
  assert.equal(mail.length, 0)
  assert.equal((await call(emailPath, login)).status, 401)
  assert.equal((await call(emailPath, register)).status, 202)
  assert.equal((await call(emailPath, {...login, action:'verify', code:'12345678'})).status, 400)
  assert.equal(mail.length, 0)
  assert.equal(db.get(key).version, 1)
})

test('restored email accounts require a new mailbox proof before web or Mac can resume', async () => {
  const f = fixture()
  const {call, db, mail} = f
  const previous = await verified(f)
  const original = db.get(key)
  const {verifiedAt, credentialId} = original.value
  const marker = {recoveryRequired:true, verifiedAt}
  // Leave the old session in the fixture to prove the marker cannot authorize it.
  assert(db.cas(key, original.version, marker))
  assert.equal(await session(previous, {db}), null)
  assert.equal((await call(emailPath, login)).status, 401)
  assert.equal((await call(emailPath, register)).status, 202)
  assert.equal(mail.length, 1)
  assert.deepEqual(db.get(key).value, marker)

  const verifier = 'v'.repeat(48)
  const params = {method:'email', resume:actor, port:'4444', state:'recovery-state-1234',
    challenge:createHash('sha256').update(verifier).digest('base64url')}
  const path = emailPath + '&' + new URLSearchParams(params)
  const issued = await call(path, recover)
  assert.equal(issued.status, 202)
  assert.deepEqual(await issued.json(), {step:'reset'})
  assert.equal(mail.at(-1).purpose, 'reset')
  const request = {email, action:'reset', password:'fresh recovery phrase', code:mail.at(-1).code}
  assert.equal((await call(emailPath, {...request, action:'register'})).status, 401)
  const reset = await call(path, request)
  assert.equal(reset.status, 200)
  assert.equal(reset.headers.get('set-cookie'), null)
  assert.equal((await call(path, request)).status, 401)
  const fresh = db.get(key).value
  assert.equal(fresh.recoveryRequired, undefined)
  assert.equal(fresh.challenge, undefined)
  assert.equal(fresh.verifiedAt, verifiedAt)
  assert.notEqual(fresh.credentialId, credentialId)
  assert.equal(await session(previous, {db}), null)
  assert.equal((await call(emailPath, login)).status, 401)
  const signIn = {...login, password:request.password}
  const browser = browserRequest(await call(emailPath, signIn))
  assert.equal((await session(browser, {db})).actor, actor)
  const callback = new URL((await (await call(path, signIn)).json()).location)
  assert.equal(callback.searchParams.get('state'), params.state)
  const exchange = await call('exchange', {code:callback.searchParams.get('code'), verifier})
  assert.equal((await exchange.json()).actor, actor)
})

test('delivery failure, expiry and exhausted attempts retain the recovery marker', async t => {
  const {call, db, mail, sender} = fixture()
  const marker = {recoveryRequired:true, verifiedAt:Date.now()}
  db.cas(key, 0, marker)
  t.mock.method(console, 'error', () => {})
  const send = sender.send
  sender.send = async () => { throw Error('delivery failed') }
  assert.equal((await call(emailPath, recover)).status, 202)
  assert.deepEqual(db.get(key).value, marker)
  sender.send = send
  for (const change of [{expiresAt:Date.now()-1}, {attempts:5}]) {
    assert.equal((await call(emailPath, recover)).status, 202)
    Object.assign(db.get(key).value.challenge, change)
    const reset = {email, action:'reset', code:mail.at(-1).code, password}
    assert.equal((await call(emailPath, reset)).status, 401)
    assert.deepEqual(db.get(key).value, marker)
  }
})

test('hosted recovery accepts the same request for a restored or unknown address and rejects malformed markers', async () => {
  const tasks = []
  const {call, db, mail} = fixture(task => tasks.push(task))
  const marker = {recoveryRequired:true, verifiedAt:Date.now()}
  const unknown = await call(emailPath, recover)
  await tasks.pop()
  assert.equal(mail.length, 0)
  db.cas(key, 0, marker)
  const restored = await call(emailPath, recover)
  assert.equal(restored.status, unknown.status)
  assert.deepEqual(await restored.json(), await unknown.json())
  assert.equal(tasks.length, 1)
  await tasks.pop()
  assert.equal(mail.length, 1)
  for (const change of [{verifiedAt:0}, {recoveryRequired:'yes'}, {credentialId:'unexpected'}]) {
    const f = fixture()
    f.db.cas(key, 0, {...marker, ...change})
    assert.equal((await f.call(emailPath, recover)).status, 202)
    assert.equal((await f.call(emailPath, register)).status, 202)
    assert.equal(f.mail.length, 0)
    assert.equal(f.db.get(key).version, 1)
  }
})

test('only the current generation can reset a recovered account after re-registration', async () => {
  const {call, db, mail} = fixture()
  db.cas('deleted:' + actor, 0, {})
  const current = createHash('sha3-256').update('hall-pass/account:' + actor + ':1').digest('hex')
  db.cas('password:' + current, 0, {recoveryRequired:true, verifiedAt:Date.now()})
  assert.equal((await call(emailPath + '&resume=' + actor, recover)).status, 409)
  assert.equal(mail.length, 0)
  assert.equal((await call(emailPath, recover)).status, 202)
  assert.equal((await call(emailPath, {email, action:'reset', code:mail[0].code, password})).status, 200)
  const browser = browserRequest(await call(emailPath, login))
  assert.equal((await session(browser, {db})).actor, current)
  assert.equal(db.get(key), undefined)
})

test('codes expire, retries and sends are bounded', async () => {
  const {call, db, mail} = fixture()
  await call(emailPath, register)
  const confirm = {...login, action:'register', code:mail[0].code}
  db.get(key).value.challenge.expiresAt = Date.now() - 1
  assert.equal((await call(emailPath, confirm)).status, 401)
  assert.equal(db.get(key), undefined)
  await call(emailPath, register)
  await call(emailPath, register)
  assert.equal((await call(emailPath, register)).status, 429)
  assert.equal(mail.length, 3)
  const code = mail.at(-1).code
  const wrong = code === '00000000' ? '11111111' : '00000000'
  const attempts = await Promise.all(Array.from({length:5}, () => call(emailPath, {...confirm, code:wrong})))
  assert(attempts.every(response => response.status === 401))
  assert.equal(db.get(key).value.challenge.attempts, 5)
  assert.equal((await call(emailPath, {...confirm, code})).status, 401)
})

test('a successful resend replaces a live code and only the latest completes sign-up', async () => {
  const {call, db, mail} = fixture()
  await call(emailPath, register)
  const first = db.get(key).value.challenge.nonce
  await call(emailPath, register)
  assert.notEqual(db.get(key).value.challenge.nonce, first)
  const confirm = code => call(emailPath, {...login, action:'register', code})
  // Random digits can coincide, even with distinct nonces.
  if (mail[0].code !== mail[1].code) assert.equal((await confirm(mail[0].code)).status, 401)
  const signedIn = browserRequest(await confirm(mail[1].code))
  assert.equal((await session(signedIn, {db})).actor, actor)
})

test('failed delivery preserves working codes and login, and recovery can be retried', async t => {
  const f = fixture()
  const {call, db, mail, sender} = f
  const send = sender.send
  const failed = async () => { throw Error('disposable provider failure') }
  t.mock.method(console, 'error', () => {})
  await call(emailPath, register)
  sender.send = failed
  assert.equal((await call(emailPath, register)).status, 503)
  const response = await call(emailPath, {...login, action:'register', code:mail[0].code})
  const browser = browserRequest(response)
  const original = db.get(key).value
  const recoverResponse = await call(emailPath, recover)
  assert.equal(recoverResponse.status, 202)
  assert.deepEqual(await recoverResponse.json(), {step:'reset'})
  assert.deepEqual(db.get(key).value, original)
  assert.equal((await session(browser, {db})).actor, actor)
  assert.equal((await call(emailPath, login)).status, 200)
  sender.send = send
  assert.equal((await call(emailPath, recover)).status, 202)
  const reset = {email, action:'reset', password:'new disposable phrase', code:mail.at(-1).code}
  assert.equal((await call(emailPath, reset)).status, 200)
  const fresh = await call(emailPath, {...login, password:reset.password})
  assert.equal((await session(browserRequest(fresh), {db})).actor, actor)
})

test('verification survives a failed session write and offers fresh sign-in', async () => {
  const {call, db, mail} = fixture()
  await call(emailPath, register)
  const cas = db.cas
  db.cas = (key, ...args) => !key.startsWith('session:') && cas(key, ...args)
  const result = await call(emailPath, {...login, action:'register', code:mail[0].code})
  assert.equal(result.status, 503)
  assert.equal((await result.json()).error, 'sign_in_again')
  db.cas = cas
  assert.equal((await call(emailPath, login)).status, 200)
})

test('mailer requires independent configuration and posts only the intended code to the sender', async t => {
  const names = ['HP_EMAIL_API_TOKEN', 'HP_EMAIL_ACCOUNT_ID', 'HP_EMAIL_FROM', 'HP_EMAIL_CODE_KEY']
  const prior = names.map(name => process.env[name])
  t.after(() => names.forEach((name,i) => {
    if (prior[i] === undefined) delete process.env[name]
    else process.env[name] = prior[i]
  }))
  process.env.HP_EMAIL_API_TOKEN = 'fixture-api'
  process.env.HP_EMAIL_FROM = 'sender@example.invalid'
  process.env.HP_EMAIL_ACCOUNT_ID = 'a'.repeat(32)
  process.env.HP_EMAIL_CODE_KEY = 'short'
  assert.equal(delivery(), null)
  process.env.HP_EMAIL_CODE_KEY = deliveryKey
  const requests = []
  const mailer = delivery(async (url, options) => {
    requests.push({url, options})
    return Response.json({success:true, result:{delivered:[email]}})
  })
  await mailer.send({email, code:'01234567', purpose:'reset'})
  const [{url, options}] = requests
  assert.equal(url, 'https://api.cloudflare.com/client/v4/accounts/' + 'a'.repeat(32) + '/email/sending/send')
  assert.equal(options.headers.authorization, 'Bearer fixture-api')
  const body = JSON.parse(options.body)
  assert.equal(body.to, email)
  assert.equal(body.from, 'sender@example.invalid')
  assert.match(body.text, /01234567/)
  assert.match(body.subject, /Reset/)
  assert(!options.body.includes(deliveryKey))
  const send = reply => delivery(async () => reply).send({email, code:'87654321', purpose:'register'})
  await send(Response.json({success:true, result:{queued:[email]}}))
  await assert.rejects(send(new Response(null, {status:503})))
  await assert.rejects(send(Response.json({success:true, result:{suppressed_recipients:[email]}})))
  await assert.rejects(send(Response.json({success:false, result:{delivered:[email]}})))
  process.env.HP_EMAIL_ACCOUNT_ID = 'invalid'
  assert.equal(delivery(), null)
})

test('hosted recovery responds before delivery and schedules the same work for unknown accounts', async () => {
  const tasks = []
  const f = fixture(task => tasks.push(task))
  const unknown = await f.call(emailPath, recover)
  await tasks.pop()
  assert.equal(f.mail.length, 0)
  await verified(f)
  let finish
  const hold = new Promise(resolve => { finish = resolve })
  f.sender.send = () => hold
  const known = await f.call(emailPath, recover)
  assert.equal(known.status, unknown.status)
  assert.deepEqual(await known.json(), await unknown.json())
  assert.equal(tasks.length, 1)
  finish()
  await tasks.pop()
})

async function github(call, params = {}, query = 'code=fixture') {
  const start = await call('login?' + new URLSearchParams({provider:'github', ...params}))
  const state = new URL(start.headers.get('location')).searchParams.get('state')
  const cookie = start.headers.get('set-cookie').split(';')[0]
  return call('callback/github?state=' + state + '&' + query, null, cookie)
}

test('same mailbox has separate provider profiles and a resume never changes the active identity', async () => {
  const f = fixture()
  const {db, call} = f
  const original = await verified(f)
  const other = browserRequest(await github(call))
  const emailSession = await session(original, {db})
  const githubSession = await session(other, {db})
  assert.equal(emailSession.provider, 'email')
  assert.equal(githubSession.provider, 'github')
  assert.equal(githubSession.email, emailSession.email)
  assert.notEqual(githubSession.actor, actor)

  const next = '/learn?id=fractions&part=2'
  const wrong = await github(call, {next, resume:actor})
  const retry = new URL(wrong.headers.get('location'), origin)
  assert.equal(retry.pathname, '/sign-in')
  assert.equal(retry.searchParams.get('error'), 'account')
  assert.equal(retry.searchParams.get('resume'), actor)
  assert.equal(retry.searchParams.get('next'), next)
  assert(!wrong.headers.get('set-cookie')?.includes('hp_session='))
  const mismatch = await call(emailPath + '&resume=' + githubSession.actor, login)
  assert.equal(mismatch.status, 409)
  assert.equal((await mismatch.json()).error, 'account_mismatch')
  const fresh = await call(emailPath + '&method=email&resume=' + actor, login)
  assert.equal((await session(browserRequest(fresh), {db})).actor, actor)
  const cookie = other.headers.get('cookie')
  assert.equal((await call('sign-out', {actor}, cookie)).status, 409)
  assert.equal((await session(other, {db})).actor, githubSession.actor)
  assert.equal((await call('sign-out', {actor:githubSession.actor}, cookie)).status, 200)
  assert.equal(await session(other, {db}), null)
})

test('Mac resume retains the callback after cancelled consent and rejects another GitHub profile', async () => {
  const {call} = fixture()
  const verifier = 'x'.repeat(48)
  const params = {
    resume:createHash('sha256').update('github:52').digest('hex'), method:'github',
    port:'4343', state:'mac-retry-state-1234', challenge:createHash('sha256').update(verifier).digest('base64url'),
  }
  for (const query of ['error=temporarily_unavailable', 'missing=code']) {
    const failed = await github(call, params, query)
    assert.match(failed.headers.get('location'), /^\/sign-in\?error=provider/)
  }
  const unavailable = await call('login?resume=' + params.resume + '&method=oidc')
  assert.match(unavailable.headers.get('location'), /error=unavailable/)
  const cancel = await github(call, params, 'error=access_denied')
  const retry = new URL(cancel.headers.get('location'), origin)
  assert.equal(retry.searchParams.get('error'), 'cancelled')
  for (const [name, value] of Object.entries(params)) assert.equal(retry.searchParams.get(name), value)
  const wrong = await github(call, {...params, resume:'c'.repeat(64)})
  assert.match(wrong.headers.get('location'), /^\/sign-in\?error=account/)
  const success = await github(call, params)
  const callback = new URL(success.headers.get('location'))
  assert.equal(callback.origin, 'http://127.0.0.1:4343')
  const grant = await call('exchange', {code:callback.searchParams.get('code'), verifier})
  const identity = await grant.json()
  assert.equal(identity.provider, 'github')
  assert.equal(identity.actor, params.resume)
})

test('invalid resume targets and re-registration fail before issuing any codes', async () => {
  const {call, mail} = fixture()
  assert.equal((await call(emailPath + '&resume=bad', login)).status, 400)
  assert.equal((await call(emailPath + '&resume=' + actor, register)).status, 409)
  assert.equal((await call(emailPath + '&resume=' + actor + '&method=github', login)).status, 409)
  assert.equal(mail.length, 0)
})

test('Google resume keeps the provider subject when the mailbox matches another profile', async t => {
  const { SignJWT, exportJWK, generateKeyPair } = await import('jose')
  const { privateKey, publicKey } = await generateKeyPair('RS256')
  const jwk = await exportJWK(publicKey)
  const db = memoryStore()
  const previous = process.env
  t.after(() => { process.env = previous })
  process.env = {...previous, HALL_PASS_GOOGLE_CLIENT_ID:'test-client', HALL_PASS_GOOGLE_CLIENT_SECRET:'fixture'}
  t.mock.method(globalThis, 'fetch', async url => {
    assert.equal(String(url), 'https://www.googleapis.com/oauth2/v3/certs')
    return Response.json({keys:[{...jwk, kid:'test-key'}]})
  })
  const expected = createHash('sha256').update('google:reader').digest('hex')
  for (const subject of ['another-reader', 'reader']) {
    const start = await authRoute(new Request(origin + '/api/auth/login?provider=google&method=google&resume=' + expected), {db})
    const params = new URL(start.headers.get('location')).searchParams
    assert.equal(params.get('prompt'), 'select_account')
    const token = await new SignJWT({email, email_verified:true, nonce:params.get('nonce'), name:'Reader'})
      .setProtectedHeader({alg:'RS256', kid:'test-key'}).setIssuer('https://accounts.google.com')
      .setAudience('test-client').setSubject(subject).setIssuedAt().setExpirationTime('1m').sign(privateKey)
    const result = await authRoute(new Request(origin + '/api/auth/callback/google?code=test&state=' + params.get('state'),
      {headers:browserRequest(start).headers}), {db, fetch:async () => Response.json({id_token:token})})
    if (subject !== 'reader') {
      assert.match(result.headers.get('location'), /error=account/)
      assert(!result.headers.get('set-cookie')?.includes('hp_session='))
      continue
    }
    const current = await session(browserRequest(result), {db})
    assert.equal(current.actor, expected)
    assert.notEqual(current.actor, actor)
    assert.equal(current.provider, 'google')
  }
})
