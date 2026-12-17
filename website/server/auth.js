import { authorize, identify } from './providers.js'
import { credentialCurrent, emailLogin, passwordActor } from './email.js'
import { createHash, randomBytes, timingSafeEqual } from 'node:crypto'
import { createRemoteJWKSet, customFetch, jwtVerify } from 'jose'

const cookieName = 'hp_session'
const flowCookieName = 'hp_auth_flow'
const flowTtlMs = 10 * 60 * 1000
const sessionTtlMs = 7 * 24 * 60 * 60 * 1000
const discoveryTtlMs = 5 * 60 * 1000
const maxJsonBytes = 8192
const discoveryCache = new Map()

class AuthError extends Error {
  constructor(status, code) {
    super(code)
    this.status = status
    this.code = code
  }
}

const jsonHeaders = {
  'cache-control': 'no-store',
  'x-content-type-options': 'nosniff',
}

function json(status, value, headers = {}) {
  return Response.json(value, { status, headers: { ...jsonHeaders, ...headers } })
}

function failure(status, code = 'invalid') {
  return json(status, { ok: false, error: code })
}

function redirect(location, headers = {}) {
  return new Response(null, {
    status: 303,
    headers: { location, ...jsonHeaders, ...headers },
  })
}

function sha256Hex(value) {
  return createHash('sha256').update(value).digest('hex')
}

function sha256Base64Url(value) {
  return createHash('sha256').update(value).digest('base64url')
}

function randomUrlSafe(bytes = 32) {
  return randomBytes(bytes).toString('base64url')
}

function equal(a, b) {
  const left = Buffer.from(String(a))
  const right = Buffer.from(String(b))
  return left.length === right.length && timingSafeEqual(left, right)
}

function validDisplayName(name) {
  return typeof name === 'string' && name.trim().length > 0 && name.length <= 128 && !/[\x00-\x1f\x7f]/.test(name)
}

function validEmail(email) {
  return (
    typeof email === 'string' &&
    email.length <= 254 &&
    !/[\x00-\x1f\x7f]/.test(email) &&
    /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)
  )
}

function validState(state) {
  return typeof state === 'string' && state.length >= 16 && state.length <= 256 && /^[A-Za-z0-9._~-]+$/.test(state)
}

function validChallenge(challenge) {
  return typeof challenge === 'string' && /^[A-Za-z0-9_-]{43}$/.test(challenge)
}

function validVerifier(verifier) {
  return typeof verifier === 'string' && verifier.length >= 43 && verifier.length <= 128 && /^[A-Za-z0-9_-]+$/.test(verifier)
}

function validCode(code) {
  return typeof code === 'string' && code.length > 0 && code.length <= 1024 && !/[\s\x00-\x1f\x7f]/.test(code)
}

function validToken(token) {
  return typeof token === 'string' && /^[A-Za-z0-9_-]{32,128}$/.test(token)
}

function validNext(value) {
  if (typeof value !== 'string' || value.length === 0 || value.length > 512) return false
  if (!value.startsWith('/') || value.startsWith('//') || /[\x00-\x1f\x7f\\]/.test(value)) return false
  try {
    return new URL(value, 'https://hallpasslabs.com').origin === 'https://hallpasslabs.com'
  } catch {
    return false
  }
}

function parseUrl(value) {
  try {
    return new URL(value)
  } catch {
    return null
  }
}

function getConfig() {
  if (process.env.HP_AUTH_MODE === 'direct') {
    const origin = process.env.HP_ORIGIN || 'https://hallpasslabs.com'
    if (origin !== 'https://hallpasslabs.com' && !/^http:\/\/127\.0\.0\.1:\d+$/.test(origin))
      throw new AuthError(503, 'auth_unavailable')
    return { origin, direct: true }
  }
  const issuerValue = (process.env.HP_AUTH_ISSUER || '').trim()
  const clientId = (process.env.HP_AUTH_CLIENT_ID || '').trim()
  if (!issuerValue || !clientId) throw new AuthError(503, 'auth_unavailable')
  if (!/^[A-Za-z0-9._~:-]{1,200}$/.test(clientId)) throw new AuthError(503, 'auth_unavailable')

  const issuerUrl = parseUrl(issuerValue)
  if (
    !issuerUrl ||
    issuerUrl.username ||
    issuerUrl.password ||
    issuerUrl.search ||
    issuerUrl.hash ||
    !['https:', 'http:'].includes(issuerUrl.protocol)
  )
    throw new AuthError(503, 'auth_unavailable')
  const issuer = issuerValue
  const localIssuer = issuerUrl.protocol === 'http:' && issuerValue === 'http://127.0.0.1:7411'
  if (issuerUrl.protocol !== 'https:' && !localIssuer) throw new AuthError(503, 'auth_unavailable')

  const originValue = (process.env.HP_ORIGIN || 'https://hallpasslabs.com').trim()
  const originUrl = parseUrl(originValue)
  if (
    !originUrl ||
    originUrl.username ||
    originUrl.password ||
    originUrl.search ||
    originUrl.hash ||
    (originUrl.pathname !== '/' && originUrl.pathname !== '')
  )
    throw new AuthError(503, 'auth_unavailable')
  const localOrigin = originUrl.protocol === 'http:' && originUrl.hostname === '127.0.0.1'
  if (originUrl.protocol !== 'https:' && !localOrigin) throw new AuthError(503, 'auth_unavailable')

  return {
    issuer,
    clientId,
    origin: originUrl.origin,
    redirectUri: originUrl.origin + '/api/auth/callback',
    localIssuer,
  }
}

function endpointUrl(value, config) {
  if (typeof value !== 'string' || value.length > 2048) return null
  const url = parseUrl(value)
  if (!url || url.username || url.password || url.hash) return null
  if (url.protocol === 'https:') return url
  if (config.localIssuer && url.protocol === 'http:' && url.hostname === '127.0.0.1') return url
  return null
}

function fetcher(deps) {
  return deps.fetch || fetch
}

async function discover(config, deps) {
  const key = config.issuer + '\n' + config.clientId
  const cached = discoveryCache.get(key)
  if (deps.cache !== false && cached && cached.expiresAt > Date.now()) return cached.metadata

  const discoveryUrl = config.issuer.replace(/\/+$/, '') + '/.well-known/openid-configuration'
  let response
  try {
    response = await fetcher(deps)(discoveryUrl, {
      method: 'GET',
      redirect: 'manual',
      headers: { accept: 'application/json' },
      signal: AbortSignal.timeout(8000),
    })
  } catch {
    throw new AuthError(503, 'auth_unavailable')
  }
  if (response.status !== 200) throw new AuthError(503, 'auth_unavailable')
  const document = await response.json().catch(() => null)
  if (!document || typeof document !== 'object' || document.issuer !== config.issuer)
    throw new AuthError(503, 'auth_unavailable')

  const authorization = endpointUrl(document.authorization_endpoint, config)
  const token = endpointUrl(document.token_endpoint, config)
  const jwksUri = endpointUrl(document.jwks_uri, config)
  const userinfo = document.userinfo_endpoint ? endpointUrl(document.userinfo_endpoint, config) : null
  if (!authorization || !token || !jwksUri || (document.userinfo_endpoint && !userinfo))
    throw new AuthError(503, 'auth_unavailable')
  if (
    Array.isArray(document.code_challenge_methods_supported) &&
    !document.code_challenge_methods_supported.includes('S256')
  )
    throw new AuthError(503, 'auth_unavailable')

  const metadata = {
    authorizationEndpoint: authorization.href,
    tokenEndpoint: token.href,
    userinfoEndpoint: userinfo?.href || '',
    jwks: createRemoteJWKSet(jwksUri, { [customFetch]: fetcher(deps) }),
  }
  if (deps.cache !== false)
    discoveryCache.set(key, { metadata, expiresAt: Date.now() + discoveryTtlMs })
  return metadata
}

async function database(deps) {
  if (deps.db) return deps.db
  return import('./db.js')
}

function stateKey(state) {
  return 'auth:state:' + sha256Hex(state)
}

function codeKey(code) {
  return 'auth:code:' + sha256Hex(code)
}

function sessionKey(token) {
  return 'session:' + sha256Hex(token)
}

async function consume(db, key) {
  const record = await db.get(key)
  if (!record) return null
  if (!(await db.cas(key, record.version, null))) return null
  return record.value
}

function validStoredFlow(flow) {
  return (
    flow &&
    typeof flow === 'object' &&
    flow.v === 1 &&
    ['browser', 'desktop'].includes(flow.kind) &&
    validState(flow.state) &&
    validToken(flow.nonce) &&
    Number.isSafeInteger(flow.expiresAt)
  )
}

const methods = new Set(['email', 'github', 'google', 'oidc'])

// Older sessions do not identify their provider. Only password actors can be
// reconstructed from the stored address. Never guess a provider by email.
function providerOf(identity) {
  if (methods.has(identity.provider)) return identity.provider
  return identity.actor === passwordActor(identity.email) ? 'email' : 'unknown'
}

function retrySignIn(flow, error) {
  const params = new URLSearchParams({error})
  const keys = flow.kind === 'desktop' ? ['port', 'challenge', 'state'] : ['next']
  for (const key of [...keys, 'resume', 'method']) {
    if (flow[key]) params.set(key, flow[key])
  }
  return redirect('/sign-in?' + params)
}

function signInPage(url) {
  const params = new URLSearchParams()
  for (const key of ['next', 'state', 'port', 'challenge', 'resume', 'method']) {
    if (url.searchParams.has(key)) params.set(key, url.searchParams.get(key))
  }
  return redirect('/sign-in?' + params)
}

async function directLogin(req, url, deps, config, flow) {
  const provider = url.searchParams.get('provider')
  if (!provider) return signInPage(url)
  if (flow.resume && flow.method && flow.method !== provider)
    return provider === 'email' ? failure(409, 'account_mismatch') : retrySignIn(flow, 'account')
  const db = await database(deps)
  if (provider === 'email') {
    if (req.method !== 'POST' || req.headers.get('origin') !== config.origin) return failure(403)
    checkWriteRequest(req, config)
    const data = await readJson(req)
    const email = typeof data.email === 'string' && data.email.trim().toLowerCase()
    if (!validEmail(email)) return failure(400)
    if (flow.resume && (passwordActor(email) !== flow.resume || data.register === true ||
        ['create', 'register'].includes(data.action))) return failure(409, 'account_mismatch')
    const result = await emailLogin(db, req, email, data, deps.mail, deps.waitUntil)
    if (result.identity) {
      const response = await completeDirect(db, flow, result.identity, config, true).catch(() => null)
      if (response?.ok) return response
      // Verification already committed. Retrying a consumed code cannot sign in.
      return failure(503, result.identity.credentialId && data.code ? 'sign_in_again' : 'auth_unavailable')
    }
    if (result.step) return json(202, { step: result.step })
    if (result.reset) return json(200, { reset: true })
    return failure(result.status)
  }
  if (req.method !== 'GET' || !['github', 'google'].includes(provider)) return failure(400)
  // Keep the native PKCE challenge separate from the provider exchange.
  const state = randomUrlSafe(), verifier = randomUrlSafe(48), binding = randomUrlSafe()
  const location = authorize(provider, config.origin, state, flow.nonce, sha256Base64Url(verifier))
  const record = { ...flow, provider, verifier, cookieHash: sha256Hex(binding) }
  if (!await db.cas(stateKey(state), 0, record)) return failure(409)
  return redirect(location, { 'set-cookie': flowCookieFor(binding, config) })
}

async function completeDirect(db, flow, identity, config, isJson = false) {
  if (!validEmail(identity.email)) return failure(401)
  if (flow.resume && flow.resume !== identity.actor)
    return isJson ? failure(409, 'account_mismatch') : retrySignIn(flow, 'account')
  if (!validDisplayName(identity.name)) identity.name = 'Learner'
  const respond = url => isJson ? json(200, { location: url }) : redirect(url)
  if (flow.kind === 'desktop') {
    const code = randomUrlSafe(48)
    const pending = { v: 1, identity, nonce: flow.nonce, challenge: flow.challenge,
      issued: Date.now(), expiresAt: Date.now() + 60000 }
    if (!await db.cas(codeKey(code), 0, pending)) return failure(409)
    const target = new URL('http://127.0.0.1:' + flow.port + '/callback')
    target.search = new URLSearchParams({ code, state: flow.state })
    return respond(target.href)
  }
  const active = await createSession(db, identity)
  const response = respond(flow.next)
  response.headers.append('set-cookie', cookieFor(active.token, active.expiresAt, config))
  return response
}

async function directCallback(req, url, deps) {
  const config = getConfig()
  const state = url.searchParams.get('state')
  if (!validState(state)) return failure(400)
  const db = await database(deps)
  const record = await db.get(stateKey(state))
  const flow = record?.value
  const binding = cookieValue(req, flowCookieName)
  if (!validStoredFlow(flow) || !validToken(binding) ||
      !equal(flow.cookieHash, sha256Hex(binding)) || url.pathname !== '/api/auth/callback/' + flow.provider ||
      !await db.cas(stateKey(state), record.version, null)) return redirect('/sign-in?error=expired')
  if (flow.expiresAt <= Date.now()) return retrySignIn(flow, 'expired')
  const code = url.searchParams.get('code')
  if (url.searchParams.has('error') || !validCode(code))
    return retrySignIn(flow, url.searchParams.get('error') === 'access_denied' ? 'cancelled' : 'provider')
  const identity = await identify(flow, code, config.origin, deps.fetch).catch(() => null)
  if (!identity) return retrySignIn(flow, 'provider')
  const result = await completeDirect(db, flow, identity, config)
  result.headers.append('set-cookie', clearFlowCookie(config))
  return result
}

async function login(req, url, deps) {
  const config = getConfig()
  const nextValue = url.searchParams.get('next') || '/dashboard'
  if (!validNext(nextValue)) throw new AuthError(400, 'invalid_next')

  const desktopKeys = ['port', 'state', 'challenge'].filter((key) => url.searchParams.has(key))
  const desktop = desktopKeys.length > 0
  if (desktop && desktopKeys.length !== 3) throw new AuthError(400, 'invalid_desktop_flow')

  let state, challenge, flow, browserBinding = ''
  if (desktop) {
    const portText = url.searchParams.get('port') || ''
    state = url.searchParams.get('state') || ''
    challenge = url.searchParams.get('challenge') || ''
    if (!/^\d{1,5}$/.test(portText)) throw new AuthError(400, 'invalid_port')
    const port = Number(portText)
    if (!Number.isInteger(port) || port < 1 || port > 65535) throw new AuthError(400, 'invalid_port')
    if (!validState(state)) throw new AuthError(400, 'invalid_state')
    if (!validChallenge(challenge)) throw new AuthError(400, 'invalid_challenge')
    flow = {
      v: 1,
      kind: 'desktop',
      state,
      port,
      challenge,
      nonce: randomUrlSafe(32),
      expiresAt: Date.now() + flowTtlMs,
    }
  } else {
    state = randomUrlSafe(32)
    const verifier = randomUrlSafe(48)
    browserBinding = randomUrlSafe(32)
    challenge = sha256Base64Url(verifier)
    flow = {
      v: 1,
      kind: 'browser',
      state,
      verifier,
      challenge,
      nonce: randomUrlSafe(32),
      cookieHash: sha256Hex(browserBinding),
      next: nextValue,
      expiresAt: Date.now() + flowTtlMs,
    }
  }

  const resume = url.searchParams.get('resume')
  const method = url.searchParams.get('method')
  if (resume !== null) {
    if (!/^[a-f0-9]{64}$/.test(resume)) return failure(400, 'invalid_resume')
    flow.resume = resume
  }
  if (method && method !== 'unknown') {
    if (!methods.has(method)) return failure(400, 'invalid_method')
    flow.method = method
  }
  const available = config.direct ? flow.method !== 'oidc' : flow.method === 'oidc'
  if (flow.resume && flow.method && !available)
    return retrySignIn(flow, 'unavailable')
  if (config.direct) return directLogin(req, url, deps, config, flow)
  const metadata = await discover(config, deps)
  const db = await database(deps)
  if (!(await db.cas(stateKey(state), 0, flow))) throw new AuthError(409, 'state_in_use')

  const authorization = new URL(metadata.authorizationEndpoint)
  authorization.searchParams.set('response_type', 'code')
  authorization.searchParams.set('client_id', config.clientId)
  authorization.searchParams.set('redirect_uri', config.redirectUri)
  // A deliberate sign-in must let a shared-device user choose their identity,
  // even when the issuer still remembers the last Hall Pass account.
  authorization.searchParams.set('prompt', 'login')
  authorization.searchParams.set('scope', 'openid profile email')
  authorization.searchParams.set('state', state)
  authorization.searchParams.set('nonce', flow.nonce)
  authorization.searchParams.set('code_challenge', challenge)
  authorization.searchParams.set('code_challenge_method', 'S256')
  const headers = browserBinding ? { 'set-cookie': flowCookieFor(browserBinding, config) } : {}
  return redirect(authorization.href, headers)
}

async function readJson(req) {
  const length = Number(req.headers.get('content-length') || 0)
  if (length > maxJsonBytes) throw new AuthError(413, 'too_large')
  const chunks = []
  let size = 0
  for await (const chunk of req.body || []) {
    size += chunk.byteLength
    if (size > maxJsonBytes) throw new AuthError(413, 'too_large')
    chunks.push(chunk)
  }
  const text = Buffer.concat(chunks).toString('utf8')
  if (!text.trim()) return {}
  try {
    const value = JSON.parse(text)
    if (!value || typeof value !== 'object' || Array.isArray(value)) throw new Error()
    return value
  } catch {
    throw new AuthError(400, 'invalid_json')
  }
}

function checkWriteRequest(req, config) {
  const origin = req.headers.get('origin')
  if (origin && origin !== config.origin) throw new AuthError(403, 'forbidden')
  const type = req.headers.get('content-type')
  if (!type || type.split(';')[0].trim().toLowerCase() !== 'application/json')
    throw new AuthError(415, 'unsupported_media_type')
}

function validSubject(sub) {
  return typeof sub === 'string' && sub.length > 0 && sub.length <= 255 && !/[\x00-\x1f\x7f]/.test(sub)
}

async function userinfo(metadata, accessToken, sub, deps) {
  if (!metadata.userinfoEndpoint || typeof accessToken !== 'string' || !accessToken) return null
  let response
  try {
    response = await fetcher(deps)(metadata.userinfoEndpoint, {
      method: 'GET',
      redirect: 'manual',
      headers: { authorization: 'Bearer ' + accessToken, accept: 'application/json' },
      signal: AbortSignal.timeout(8000),
    })
  } catch {
    throw new AuthError(503, 'auth_unavailable')
  }
  if (response.status !== 200) throw new AuthError(503, 'auth_unavailable')
  const value = await response.json().catch(() => null)
  if (!value || typeof value !== 'object' || value.sub !== sub) throw new AuthError(401, 'invalid_identity')
  return value
}

async function verifyIdentity(tokens, metadata, nonce, config, deps) {
  if (!tokens || typeof tokens !== 'object' || typeof tokens.id_token !== 'string' || tokens.id_token.length > 65536)
    throw new AuthError(401, 'invalid_identity')
  if (tokens.token_type && String(tokens.token_type).toLowerCase() !== 'bearer')
    throw new AuthError(401, 'invalid_identity')

  let payload
  try {
    ;({ payload } = await jwtVerify(tokens.id_token, metadata.jwks, {
      issuer: config.issuer,
      audience: config.clientId,
      clockTolerance: 30,
    }))
  } catch {
    throw new AuthError(401, 'invalid_identity')
  }
  if (
    payload.nonce !== nonce ||
    !validSubject(payload.sub) ||
    !Number.isFinite(payload.exp) ||
    !Number.isFinite(payload.iat) ||
    payload.iat > Date.now() / 1000 + 30
  )
    throw new AuthError(401, 'invalid_identity')
  const audiences = Array.isArray(payload.aud) ? payload.aud : [payload.aud]
  if (audiences.length > 1 && payload.azp !== config.clientId) throw new AuthError(401, 'invalid_identity')
  if (payload.azp && payload.azp !== config.clientId) throw new AuthError(401, 'invalid_identity')

  let email = validEmail(payload.email) ? payload.email.toLowerCase() : ''
  let name = validDisplayName(payload.name) ? payload.name.trim() : ''
  if (payload.email && payload.email_verified === false) throw new AuthError(401, 'invalid_identity')
  if (!email && typeof tokens.access_token === 'string') {
    const profile = await userinfo(metadata, tokens.access_token, payload.sub, deps)
    if (profile) {
      if (!email && validEmail(profile.email) && profile.email_verified !== false) email = profile.email.toLowerCase()
      if (!name && validDisplayName(profile.name)) name = profile.name.trim()
    }
  }
  if (!email) throw new AuthError(401, 'invalid_identity')
  if (!name) name = email.split('@')[0] || 'Learner'
  return {
    actor: sha256Hex(config.issuer + ':' + payload.sub),
    provider: 'oidc',
    name,
    email,
  }
}

async function exchangeOidcCode(code, verifier, nonce, config, deps) {
  const metadata = await discover(config, deps)
  const body = new URLSearchParams({
    grant_type: 'authorization_code',
    client_id: config.clientId,
    code,
    redirect_uri: config.redirectUri,
    code_verifier: verifier,
  })
  let response
  try {
    response = await fetcher(deps)(metadata.tokenEndpoint, {
      method: 'POST',
      redirect: 'manual',
      headers: { accept: 'application/json', 'content-type': 'application/x-www-form-urlencoded' },
      body,
      signal: AbortSignal.timeout(8000),
    })
  } catch {
    throw new AuthError(503, 'auth_unavailable')
  }
  if (response.status !== 200) throw new AuthError(401, 'invalid_grant')
  const tokens = await response.json().catch(() => null)
  return verifyIdentity(tokens, metadata, nonce, config, deps)
}

async function createSession(db, identity) {
  const createdAt = Date.now()
  const expiresAt = createdAt + sessionTtlMs
  for (let attempt = 0; attempt < 3; attempt++) {
    const token = randomUrlSafe(48)
    const record = { v: 1, ...identity, createdAt, expiresAt }
    if (await db.cas(sessionKey(token), 0, record)) return { token, ...record }
  }
  throw new AuthError(503, 'auth_unavailable')
}

function cookieFor(token, expiresAt, config) {
  const parts = [
    cookieName + '=' + token,
    'Path=/',
    'HttpOnly',
    'SameSite=Lax',
    'Expires=' + new Date(expiresAt).toUTCString(),
  ]
  if (config.origin.startsWith('https:')) parts.push('Secure')
  return parts.join('; ')
}

function clearCookie(config) {
  const parts = [cookieName + '=', 'Path=/', 'HttpOnly', 'SameSite=Lax', 'Max-Age=0']
  if (config.origin.startsWith('https:')) parts.push('Secure')
  return parts.join('; ')
}

function flowCookieFor(secret, config) {
  const parts = [
    flowCookieName + '=' + secret,
    'Path=/api/auth',
    'HttpOnly',
    'SameSite=Lax',
    'Max-Age=' + Math.floor(flowTtlMs / 1000),
  ]
  if (config.origin.startsWith('https:')) parts.push('Secure')
  return parts.join('; ')
}

function clearFlowCookie(config) {
  const parts = [flowCookieName + '=', 'Path=/api/auth', 'HttpOnly', 'SameSite=Lax', 'Max-Age=0']
  if (config.origin.startsWith('https:')) parts.push('Secure')
  return parts.join('; ')
}

function cookieValue(req, name) {
  const cookie = req.headers.get('cookie')
  if (!cookie) return null
  for (const part of cookie.split(';')) {
    const index = part.indexOf('=')
    if (index < 0) continue
    if (part.slice(0, index).trim() !== name) continue
    return part.slice(index + 1).trim()
  }
  return null
}

async function callback(req, url, deps) {
  const config = getConfig()
  if (url.searchParams.has('error')) {
    const failedState = url.searchParams.get('state') || ''
    if (validState(failedState)) {
      const db = await database(deps)
      const flow = await consume(db, stateKey(failedState)).catch(() => null)
      if (validStoredFlow(flow) && flow.state === failedState &&
          (flow.kind === 'desktop' || flow.cookieHash === sha256Hex(cookieValue(req, flowCookieName) || '')))
        return retrySignIn({...flow, method:'oidc'}, url.searchParams.get('error') === 'access_denied' ? 'cancelled' : 'provider')
    }
    throw new AuthError(400, 'authorization_failed')
  }
  const state = url.searchParams.get('state') || ''
  const code = url.searchParams.get('code') || ''
  if (!validState(state) || !validCode(code)) throw new AuthError(400, 'invalid_callback')

  const db = await database(deps)
  const flow = await consume(db, stateKey(state))
  if (!validStoredFlow(flow) || flow.state !== state || flow.expiresAt <= Date.now())
    throw new AuthError(400, 'invalid_callback')

  if (flow.kind === 'desktop') {
    if (!Number.isInteger(flow.port) || flow.port < 1 || flow.port > 65535 || !validChallenge(flow.challenge))
      throw new AuthError(400, 'invalid_callback')
    const pendingCode = {
      v: 1,
      challenge: flow.challenge,
      nonce: flow.nonce,
      expiresAt: flow.expiresAt,
      resume: flow.resume,
    }
    if (!(await db.cas(codeKey(code), 0, pendingCode))) throw new AuthError(503, 'auth_unavailable')
    const target = new URL('http://127.0.0.1:' + flow.port + '/callback')
    target.searchParams.set('code', code)
    target.searchParams.set('state', flow.state)
    return redirect(target.href)
  }

  const browserBinding = cookieValue(req, flowCookieName)
  if (
    typeof flow.verifier !== 'string' ||
    !validNext(flow.next) ||
    typeof flow.cookieHash !== 'string' ||
    !validToken(browserBinding) ||
    !equal(flow.cookieHash, sha256Hex(browserBinding))
  )
    throw new AuthError(400, 'invalid_callback')
  const identity = await exchangeOidcCode(code, flow.verifier, flow.nonce, config, deps)
  if (flow.resume && identity.actor !== flow.resume)
    return retrySignIn({...flow, method:'oidc'}, 'account')
  const session = await createSession(db, identity)
  const response = redirect(flow.next)
  response.headers.append('set-cookie', cookieFor(session.token, session.expiresAt, config))
  response.headers.append('set-cookie', clearFlowCookie(config))
  return response
}

async function desktopExchange(req, deps) {
  const config = getConfig()
  checkWriteRequest(req, config)
  const data = await readJson(req)
  const code = data.code
  const verifier = data.verifier
  if (!validCode(code) || !validVerifier(verifier)) throw new AuthError(400, 'invalid_exchange')

  const db = await database(deps)
  const pending = await consume(db, codeKey(code))
  if (
    !pending ||
    pending.v !== 1 ||
    !validChallenge(pending.challenge) ||
    !validToken(pending.nonce) ||
    !Number.isSafeInteger(pending.expiresAt) ||
    pending.expiresAt <= Date.now()
  )
    throw new AuthError(401, 'invalid_grant')
  if (!equal(pending.challenge, sha256Base64Url(verifier))) throw new AuthError(401, 'invalid_grant')

  if (config.direct && (!pending.identity || !await credentialCurrent(db, pending.identity) ||
      await tombstoned(db, pending.identity.actor, pending.issued)))
    return failure(401, 'invalid_grant')
  const identity = config.direct ? pending.identity : await exchangeOidcCode(code, verifier, pending.nonce, config, deps)
  if (pending.resume && identity.actor !== pending.resume) return failure(409, 'account_mismatch')
  const session = await createSession(db, identity)
  return json(200, {
    // Released Mac clients reject extra response fields.
    ...(data.includeProvider === true ? {provider: providerOf(identity)} : {}),
    token: session.token,
    actor: session.actor,
    name: session.name,
    email: session.email,
    expiresAt: session.expiresAt,
  })
}

function tokenFrom(req) {
  const authorization = req.headers.get('authorization')
  if (authorization) {
    const match = /^Bearer ([A-Za-z0-9_-]{32,128})$/i.exec(authorization.trim())
    return match ? match[1] : null
  }
  const cookie = req.headers.get('cookie')
  if (!cookie) return null
  for (const part of cookie.split(';')) {
    const index = part.indexOf('=')
    if (index < 0) continue
    if (part.slice(0, index).trim() !== cookieName) continue
    const value = part.slice(index + 1).trim()
    return validToken(value) ? value : null
  }
  return null
}

function validSessionRecord(value) {
  return (
    value &&
    typeof value === 'object' &&
    value.v === 1 &&
    /^[a-f0-9]{64}$/.test(value.actor || '') &&
    validDisplayName(value.name) &&
    validEmail(value.email) &&
    Number.isSafeInteger(value.createdAt) &&
    Number.isSafeInteger(value.expiresAt)
  )
}

function tombstoneTime(value) {
  if (typeof value === 'number' && Number.isFinite(value)) return value
  if (typeof value === 'string') {
    const numeric = Number(value)
    if (Number.isFinite(numeric)) return numeric
    const parsed = Date.parse(value)
    if (Number.isFinite(parsed)) return parsed
  }
  if (value && typeof value === 'object') {
    for (const key of ['deletedAt', 'at', 'time', 'createdAt']) {
      const time = tombstoneTime(value[key])
      if (time !== null) return time
    }
  }
  return null
}

async function tombstoned(db, actor, createdAt) {
  const tombstone = await db.get('deleted:' + actor)
  if (!tombstone) return false
  const time = tombstoneTime(tombstone.value)
  return time === null || createdAt <= time
}

export function authenticatedKey(req) {
  const token = tokenFrom(req)
  if (!token) throw new AuthError(401, 'invalid_session')
  return sessionKey(token)
}

export async function session(req, deps = {}) {
  try {
    const token = tokenFrom(req)
    if (!token) return null
    const db = await database(deps)
    const record = await db.get(sessionKey(token))
    if (!record || !validSessionRecord(record.value)) return null
    const value = record.value
    if (value.expiresAt <= Date.now()) {
      await db.cas(sessionKey(token), record.version, null).catch(() => false)
      return null
    }
    if (await tombstoned(db, value.actor, value.createdAt) || !await credentialCurrent(db, value)) return null

    let name = value.name
    const profile = deps.skipProfile ? null : await db.get('profile:' + value.actor)
    if (profile?.value && validDisplayName(profile.value.name)) name = profile.value.name.trim()
    return {
      actor: value.actor,
      name,
      email: value.email,
      provider: providerOf(value),
      createdAt: value.createdAt,
      expiresAt: value.expiresAt,
    }
  } catch {
    return null
  }
}

async function revokeStrict(req, deps, expectedActor) {
  const token = tokenFrom(req)
  if (!token) return false
  const db = await database(deps)
  const key = sessionKey(token)
  const record = await db.get(key)
  if (!record) return false
  if (expectedActor !== undefined && expectedActor !== record.value.actor)
    throw new AuthError(409, 'account_mismatch')
  return !!(await db.cas(key, record.version, null))
}

export async function revoke(req, deps = {}) {
  try {
    return await revokeStrict(req, deps)
  } catch {
    return false
  }
}

async function signOut(req, deps) {
  const config = getConfig()
  checkWriteRequest(req, config)
  if (!req.headers.get('origin') && !/^bearer\s+\S+$/i.test(req.headers.get('authorization') || ''))
    throw new AuthError(403, 'forbidden')
  const data = await readJson(req)
  await revokeStrict(req, deps, data.actor)
  return json(200, { ok: true }, { 'set-cookie': clearCookie(config) })
}

export async function authRoute(req, deps = {}) {
  let url
  try {
    url = new URL(req.url)
  } catch {
    return failure(400)
  }
  const path = url.pathname
  if (process.env.HP_AUTH_MODE === 'direct' && req.method === 'GET' &&
      ['/api/auth/callback/google', '/api/auth/callback/github'].includes(path))
    return directCallback(req, url, deps).catch(() => redirect('/sign-in?error=provider'))
  const known = ['/api/auth/login', '/api/auth/callback', '/api/auth/exchange', '/api/auth/sign-out'].includes(path)
  if (!known) return null

  try {
    if (path === '/api/auth/login' && (req.method === 'GET' || (process.env.HP_AUTH_MODE === 'direct' && req.method === 'POST')))
      return await login(req, url, deps)
    if (path === '/api/auth/callback' && process.env.HP_AUTH_MODE === 'direct') return failure(404)
    if (path === '/api/auth/callback' && req.method === 'GET') return await callback(req, url, deps)
    if (path === '/api/auth/exchange' && req.method === 'POST') return await desktopExchange(req, deps)
    if (path === '/api/auth/sign-out' && req.method === 'POST') return await signOut(req, deps)
    return failure(405, 'method_not_allowed')
  } catch (error) {
    if (error instanceof AuthError) return failure(error.status, error.code)
    return failure(503, 'auth_unavailable')
  }
}
