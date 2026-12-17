import test from 'node:test'
import assert from 'node:assert/strict'
import { createHash, randomBytes } from 'node:crypto'
import { SignJWT, exportJWK, generateKeyPair } from 'jose'
import { authRoute, revoke, session } from './auth.js'

const issuer = 'http://127.0.0.1:7411'
const clientId = 'hall-pass-test-client'
const origin = 'http://127.0.0.1:7402'

process.env.HP_AUTH_ISSUER = issuer
process.env.HP_AUTH_CLIENT_ID = clientId
process.env.HP_ORIGIN = origin

function memoryDb() {
  const rows = new Map()
  const clone = (value) => (value === null ? null : JSON.parse(JSON.stringify(value)))
  return {
    rows,
    async get(key) {
      const row = rows.get(key)
      return row ? { version: row.version, value: clone(row.value) } : null
    },
    async cas(key, expectedVersion, value) {
      const row = rows.get(key)
      const current = row ? row.version : 0
      if (current !== expectedVersion) return false
      if (value === null) rows.delete(key)
      else rows.set(key, { version: current + 1, value: clone(value) })
      return true
    },
    async update(key, fn) {
      for (let attempt = 0; attempt < 64; attempt++) {
        const current = await this.get(key)
        const next = await fn(current ? current.value : null)
        if (await this.cas(key, current ? current.version : 0, next)) return next
      }
      throw Error('update did not converge')
    },
  }
}

async function fakeOidc() {
  const { publicKey, privateKey } = await generateKeyPair('ES256', { extractable: true })
  const jwk = await exportJWK(publicKey)
  Object.assign(jwk, { kid: 'test-key', use: 'sig', alg: 'ES256' })
  const fixture = {
    nonce: '',
    tokenForm: null,
    tokenCount: 0,
    userinfoCount: 0,
    fetch: async (url, init = {}) => {
      const target = String(url)
      if (target === issuer + '/.well-known/openid-configuration')
        return Response.json({
          issuer,
          authorization_endpoint: issuer + '/authorize',
          token_endpoint: issuer + '/token',
          userinfo_endpoint: issuer + '/userinfo',
          jwks_uri: issuer + '/jwks',
          code_challenge_methods_supported: ['S256'],
        })
      if (target === issuer + '/jwks') return Response.json({ keys: [jwk] })
      if (target === issuer + '/userinfo') {
        fixture.userinfoCount++
        assert.equal(init.headers?.authorization, 'Bearer access-token')
        return Response.json({ sub: 'user-123', name: 'Test Learner', email: 'learner@example.test' })
      }
      if (target === issuer + '/token') {
        fixture.tokenCount++
        fixture.tokenForm = new URLSearchParams(init.body)
        const idToken = await new SignJWT({
          nonce: fixture.nonce,
          name: 'Test Learner',
          email: 'learner@example.test',
          email_verified: true,
        })
          .setProtectedHeader({ alg: 'ES256', kid: 'test-key' })
          .setIssuer(issuer)
          .setAudience(clientId)
          .setSubject('user-123')
          .setIssuedAt()
          .setExpirationTime('10m')
          .sign(privateKey)
        return Response.json({ access_token: 'access-token', id_token: idToken, token_type: 'Bearer', expires_in: 3600 })
      }
      return new Response('not found', { status: 404 })
    },
  }
  return fixture
}

function depsFor(db, oidc) {
  return { db, fetch: oidc.fetch, cache: false }
}

function get(path, headers = {}) {
  return new Request(origin + path, { method: 'GET', headers })
}

function post(path, body, headers = {}) {
  return new Request(origin + path, {
    method: 'POST',
    headers: { 'content-type': 'application/json', origin, ...headers },
    body: body === undefined ? '' : JSON.stringify(body),
  })
}

function postDesktop(path, body) {
  return new Request(origin + path, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  })
}

function pkce(verifier) {
  return createHash('sha256').update(verifier).digest('base64url')
}

test('login validates redirects and desktop parameters before opening the provider flow', async () => {
  const db = memoryDb()
  const oidc = await fakeOidc()
  const deps = depsFor(db, oidc)
  const state = 'desktop-state-0123456789'
  const challenge = 'a'.repeat(43)

  for (const path of [
    '/api/auth/login?next=https%3A%2F%2Fevil.example',
    '/api/auth/login?next=%2F%2Fevil.example',
    '/api/auth/login?next=%2Fdashboard%5Cevil',
    '/api/auth/login?port=12345',
    '/api/auth/login?port=abc&state=' + state + '&challenge=' + challenge,
    '/api/auth/login?port=0&state=' + state + '&challenge=' + challenge,
    '/api/auth/login?port=65536&state=' + state + '&challenge=' + challenge,
    '/api/auth/login?port=12345&state=short&challenge=' + challenge,
    '/api/auth/login?port=12345&state=' + state + '&challenge=' + 'a'.repeat(42),
    '/api/auth/login?port=12345&state=' + state + '&challenge=' + 'a!'.padEnd(43, 'b'),
  ]) {
    const response = await authRoute(get(path), deps)
    assert.equal(response.status, 400, path)
  }

  const valid = await authRoute(get('/api/auth/login?next=/dashboard'), deps)
  assert.equal(valid.status, 303)
  const target = new URL(valid.headers.get('location'))
  assert.equal(target.origin, issuer)
  assert.equal(target.pathname, '/authorize')
  assert.equal(target.searchParams.get('prompt'), 'login')
  assert.equal(target.searchParams.get('response_type'), 'code')
  assert.equal(target.searchParams.get('client_id'), clientId)
  assert.equal(target.searchParams.get('redirect_uri'), origin + '/api/auth/callback')
  assert.equal(target.searchParams.get('code_challenge_method'), 'S256')
  assert.match(target.searchParams.get('state'), /^[A-Za-z0-9_-]{32,}$/)
  assert.match(target.searchParams.get('nonce'), /^[A-Za-z0-9_-]{32,}$/)

  const desktopPath = '/api/auth/login?port=12345&state=' + state + '&challenge=' + challenge
  assert.equal((await authRoute(get(desktopPath), deps)).status, 303)
  assert.equal((await authRoute(get(desktopPath), deps)).status, 409)
  assert.equal((await authRoute(get('/api/auth/callback?state=unknown-state-0123456789&code=unknown'), deps)).status, 400)
})

test('browser authorization code flow uses server PKCE, verifies nonce and sets an HttpOnly session cookie', async () => {
  const db = memoryDb()
  const oidc = await fakeOidc()
  const deps = depsFor(db, oidc)

  const login = await authRoute(get('/api/auth/login?next=/dashboard'), deps)
  assert.equal(login.status, 303)
  const flowCookie = login.headers.getSetCookie().find((value) => value.startsWith('hp_auth_flow='))
  assert.match(flowCookie, /^hp_auth_flow=[A-Za-z0-9_-]+/)
  assert.match(flowCookie, /HttpOnly/)
  const authorization = new URL(login.headers.get('location'))
  const state = authorization.searchParams.get('state')
  const challenge = authorization.searchParams.get('code_challenge')
  oidc.nonce = authorization.searchParams.get('nonce')

  const callback = await authRoute(
    get('/api/auth/callback?state=' + state + '&code=browser-code', { cookie: flowCookie.split(';')[0] }),
    deps,
  )
  assert.equal(callback.status, 303)
  assert.equal(callback.headers.get('location'), '/dashboard')
  assert.equal(oidc.tokenCount, 1)
  assert.equal(oidc.tokenForm.get('grant_type'), 'authorization_code')
  assert.equal(oidc.tokenForm.get('code'), 'browser-code')
  assert.equal(oidc.tokenForm.get('redirect_uri'), origin + '/api/auth/callback')
  const verifier = oidc.tokenForm.get('code_verifier')
  assert.ok(verifier)
  assert.equal(pkce(verifier), challenge)

  const cookie = callback.headers.getSetCookie().find((value) => value.startsWith('hp_session='))
  assert.match(cookie, /^hp_session=[A-Za-z0-9_-]+/)
  assert.match(cookie, /HttpOnly/)
  assert.match(cookie, /SameSite=Lax/)
  assert.doesNotMatch(cookie, /Secure/)

  const current = await session(get('/api/me', { cookie: cookie.split(';')[0] }), deps)
  assert.ok(current)
  assert.match(current.actor, /^[a-f0-9]{64}$/)
  assert.equal(current.name, 'Test Learner')
  assert.equal(current.email, 'learner@example.test')
  assert.ok(Number.isSafeInteger(current.createdAt))
  assert.ok(current.expiresAt > Date.now())

  const unbound = await authRoute(get('/api/auth/login?next=/dashboard'), deps)
  const unboundState = new URL(unbound.headers.get('location')).searchParams.get('state')
  assert.equal((await authRoute(get('/api/auth/callback?state=' + unboundState + '&code=browser-code'), deps)).status, 400)

  const badNonceLogin = await authRoute(get('/api/auth/login?next=/dashboard'), deps)
  const badNonceCookie = badNonceLogin.headers
    .getSetCookie()
    .find((value) => value.startsWith('hp_auth_flow='))
  const badNonceState = new URL(badNonceLogin.headers.get('location')).searchParams.get('state')
  oidc.nonce = 'wrong-nonce'
  const badNonce = await authRoute(
    get('/api/auth/callback?state=' + badNonceState + '&code=browser-code', { cookie: badNonceCookie.split(';')[0] }),
    deps,
  )
  assert.equal(badNonce.status, 401)
})

async function desktopLogin(db, oidc, suffix = '') {
  const verifier = randomBytes(32).toString('base64url')
  const state = randomBytes(24).toString('base64url')
  const challenge = pkce(verifier)
  const deps = depsFor(db, oidc)
  const login = await authRoute(
    get('/api/auth/login?port=43123&state=' + state + '&challenge=' + challenge + suffix),
    deps,
  )
  assert.equal(login.status, 303)
  const authorization = new URL(login.headers.get('location'))
  assert.equal(authorization.searchParams.get('state'), state)
  assert.equal(authorization.searchParams.get('code_challenge'), challenge)
  oidc.nonce = authorization.searchParams.get('nonce')
  const code = 'desktop-code-' + randomBytes(6).toString('hex')
  const callback = await authRoute(get('/api/auth/callback?state=' + state + '&code=' + code), deps)
  assert.equal(callback.status, 303)
  const loopback = new URL(callback.headers.get('location'))
  assert.equal(loopback.protocol, 'http:')
  assert.equal(loopback.hostname, '127.0.0.1')
  assert.equal(loopback.port, '43123')
  assert.equal(loopback.pathname, '/callback')
  assert.equal(loopback.searchParams.get('code'), code)
  assert.equal(loopback.searchParams.get('state'), state)
  return { deps, verifier, code }
}

test('desktop callback is restricted to loopback and exchange returns a revocable bearer session', async () => {
  const db = memoryDb()
  const oidc = await fakeOidc()
  const { deps, verifier, code } = await desktopLogin(db, oidc)

  const wrong = postDesktop('/api/auth/exchange', { code, verifier: randomBytes(32).toString('base64url') })
  const rejected = await authRoute(wrong, deps)
  assert.equal(rejected.status, 401)

  const again = await desktopLogin(db, oidc)
  const exchange = postDesktop('/api/auth/exchange', { code: again.code, verifier: again.verifier })
  const response = await authRoute(exchange, deps)
  assert.equal(response.status, 200)
  const body = await response.json()
  assert.equal('provider' in body, false, 'released Mac clients require the original exchange shape')
  assert.match(body.token, /^[A-Za-z0-9_-]{32,128}$/)
  assert.match(body.actor, /^[a-f0-9]{64}$/)
  assert.equal(body.name, 'Test Learner')
  assert.equal(body.email, 'learner@example.test')
  assert.ok(body.expiresAt > Date.now())

  const bearer = { authorization: 'Bearer ' + body.token }
  const current = await session(get('/api/me', bearer), deps)
  assert.equal(current.actor, body.actor)
  assert.equal(current.email, body.email)

  const reused = postDesktop('/api/auth/exchange', { code: again.code, verifier: again.verifier })
  assert.equal((await authRoute(reused, deps)).status, 401)
})

test('profile names override session names, tombstones gate old sessions, and revocation works', async () => {
  const db = memoryDb()
  const oidc = await fakeOidc()
  const { deps, verifier, code } = await desktopLogin(db, oidc)
  const exchange = postDesktop('/api/auth/exchange', { code, verifier })
  const issued = await (await authRoute(exchange, deps)).json()
  const bearer = { authorization: 'Bearer ' + issued.token }

  assert.equal(await db.cas('profile:' + issued.actor, 0, { name: 'Preferred Name' }), true)
  assert.equal((await session(get('/api/me', bearer), deps)).name, 'Preferred Name')

  assert.equal(await revoke(get('/api/me', bearer), deps), true)
  assert.equal(await session(get('/api/me', bearer), deps), null)
  const signOut = await authRoute(post('/api/auth/sign-out', {}, bearer), deps)
  assert.equal(signOut.status, 200)
  assert.match(signOut.headers.get('set-cookie'), /hp_session=;/)
  assert.match(signOut.headers.get('set-cookie'), /Max-Age=0/)

  const second = await desktopLogin(db, oidc)
  const secondExchange = postDesktop('/api/auth/exchange', { code: second.code, verifier: second.verifier })
  const replacement = await (await authRoute(secondExchange, deps)).json()
  const replacementBearer = { authorization: 'Bearer ' + replacement.token }
  const current = await session(get('/api/me', replacementBearer), deps)
  assert.ok(current)
  assert.equal(await db.cas('deleted:' + replacement.actor, 0, { at: current.createdAt }), true)
  assert.equal(await session(get('/api/me', replacementBearer), deps), null)
})

test('write endpoints reject wrong origins, media types, malformed JSON and invalid verifier shapes', async () => {
  const db = memoryDb()
  const oidc = await fakeOidc()
  const deps = depsFor(db, oidc)

  assert.equal(await authRoute(get('/api/not-auth'), deps), null)
  assert.equal((await authRoute(get('/api/auth/exchange'), deps)).status, 405)

  const crossOrigin = await authRoute(
    post('/api/auth/exchange', { code: 'code', verifier: randomBytes(32).toString('base64url') }, { origin: 'https://evil.example' }),
    deps,
  )
  assert.equal(crossOrigin.status, 403)

  const form = new Request(origin + '/api/auth/exchange', {
    method: 'POST',
    headers: { 'content-type': 'application/x-www-form-urlencoded', origin },
    body: 'code=x',
  })
  assert.equal((await authRoute(form, deps)).status, 415)

  const malformed = new Request(origin + '/api/auth/exchange', {
    method: 'POST',
    headers: { 'content-type': 'application/json', origin },
    body: '{',
  })
  assert.equal((await authRoute(malformed, deps)).status, 400)

  for (const verifier of ['short', 'not base64 url characters!', 'a'.repeat(129)]) {
    const invalid = await authRoute(post('/api/auth/exchange', { code: 'code', verifier }), deps)
    assert.equal(invalid.status, 400)
  }
})

test('issuer configuration fails closed except for the approved local HTTP issuer', async () => {
  const db = memoryDb()
  const oidc = await fakeOidc()
  const deps = depsFor(db, oidc)
  const before = process.env.HP_AUTH_ISSUER
  try {
    for (const value of [
      '',
      'http://localhost:7411',
      'http://127.0.0.1:9999',
      'http://127.0.0.1:7411/path',
      'http://127.0.0.1:7411/',
      'http://evil.example',
      'not-a-url',
    ]) {
      process.env.HP_AUTH_ISSUER = value
      assert.equal((await authRoute(get('/api/auth/login'), deps)).status, 503, value)
    }
  } finally {
    process.env.HP_AUTH_ISSUER = before
  }
})

test('authorization body limits stop reading oversized streams without a content-length', async () => {
  const deps = depsFor(memoryDb(), await fakeOidc())
  let cancelled = false
  const req = new Request(origin + '/api/auth/exchange', {
    method: 'POST',
    headers: { origin, 'content-type': 'application/json' },
    duplex: 'half',
    body: new ReadableStream({
      pull(controller) { controller.enqueue(new Uint8Array(4096)) },
      cancel() { cancelled = true },
    }),
  })
  assert.equal((await authRoute(req, deps)).status, 413)
  assert.equal(cancelled, true)
})

test('OIDC resume verifies the original subject for browser and Mac before session creation', async () => {
  const db = memoryDb()
  const oidc = await fakeOidc()
  const deps = depsFor(db, oidc)
  const other = 'f'.repeat(64)
  const actor = createHash('sha256').update(issuer + ':user-123').digest('hex')
  async function finish(resume, outcome) {
    const start = await authRoute(get('/api/auth/login?resume=' + resume + '&method=oidc&next=/profile'), deps)
    const auth = new URL(start.headers.get('location'))
    oidc.nonce = auth.searchParams.get('nonce')
    const cookie = start.headers.get('set-cookie').split(';')[0]
    return authRoute(get('/api/auth/callback?' + outcome + '&state=' + auth.searchParams.get('state'), {cookie}), deps)
  }
  const cancelled = await finish(actor, 'error=access_denied')
  const retry = new URL(cancelled.headers.get('location'), origin)
  assert.equal(retry.searchParams.get('resume'), actor)
  assert.equal(retry.searchParams.get('method'), 'oidc')
  assert.equal(retry.searchParams.get('next'), '/profile')
  const mismatch = await finish(other, 'code=other')
  assert.match(mismatch.headers.get('location'), /error=account/)
  const {code,verifier} = await desktopLogin(db, oidc, '&resume=' + other)
  const wrong = await authRoute(postDesktop('/api/auth/exchange', {code,verifier}), deps)
  assert.equal(wrong.status, 409)
  assert(![...db.rows.keys()].some(key => key.startsWith('session:')))
  const success = await finish(actor, 'code=correct')
  assert.equal(success.headers.get('location'), '/profile')
  const cookie = success.headers.get('set-cookie').split(';')[0]
  const account = await session(get('/api/me', {cookie}), deps)
  assert.equal(account.provider, 'oidc')
  assert.equal(account.actor, actor)
})
