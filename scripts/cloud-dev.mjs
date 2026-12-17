#!/usr/bin/env node
import http from 'node:http'
import { createHash, randomBytes, timingSafeEqual } from 'node:crypto'
import { createReadStream } from 'node:fs'
import { createRequire } from 'node:module'
import { realpath, stat } from 'node:fs/promises'
import path from 'node:path'
import { Readable } from 'node:stream'
import { fileURLToPath, pathToFileURL } from 'node:url'

// Keep the synthetic handoff independent of a running development account.
const portalPort = process.argv.includes('--test-idp') && process.env.HP_TEST_ALT_PORT === '1' ? 17402 : 7402
export const LOCAL_ORIGIN = 'http://127.0.0.1:' + portalPort
export const IDP_CLIENT_ID = 'hall-pass-local'
export const TEST_ACCOUNT = Object.freeze({
  sub: 'hall-pass-local-test-user',
  name: 'Hall Pass Local Test User',
  email: 'local-test-user@hallpasslabs.test',
})

const publicRoot = fileURLToPath(new URL('../website/public/', import.meta.url))
const portalFile = fileURLToPath(new URL('../website/api/portal.js', import.meta.url))

const mimeTypes = new Map([
  ['.css', 'text/css; charset=utf-8'],
  ['.frag', 'text/plain; charset=utf-8'],
  ['.html', 'text/html; charset=utf-8'],
  ['.js', 'text/javascript; charset=utf-8'],
  ['.json', 'application/json; charset=utf-8'],
  ['.mjs', 'text/javascript; charset=utf-8'],
  ['.gif', 'image/gif'],
  ['.ico', 'image/x-icon'],
  ['.jpeg', 'image/jpeg'],
  ['.jpg', 'image/jpeg'],
  ['.map', 'application/json; charset=utf-8'],
  ['.mp4', 'video/mp4'],
  ['.png', 'image/png'],
  ['.svg', 'image/svg+xml'],
  ['.ts', 'text/typescript; charset=utf-8'],
  ['.ttf', 'font/ttf'],
  ['.txt', 'text/plain; charset=utf-8'],
  ['.wasm', 'application/wasm'],
  ['.webm', 'video/webm'],
  ['.webmanifest', 'application/manifest+json'],
  ['.webp', 'image/webp'],
  ['.woff2', 'font/woff2'],
  ['.xml', 'application/xml; charset=utf-8'],
  ['.zip', 'application/zip'],
])

function addSecurityHeaders(res) {
  if (!res.hasHeader('X-Content-Type-Options')) res.setHeader('X-Content-Type-Options', 'nosniff')
  if (!res.hasHeader('X-Frame-Options')) res.setHeader('X-Frame-Options', 'DENY')
  if (!res.hasHeader('Referrer-Policy')) res.setHeader('Referrer-Policy', 'strict-origin-when-cross-origin')
  if (!res.hasHeader('Cross-Origin-Opener-Policy')) res.setHeader('Cross-Origin-Opener-Policy', 'same-origin')
  if (!res.hasHeader('Cross-Origin-Resource-Policy')) res.setHeader('Cross-Origin-Resource-Policy', 'same-origin')
  if (!res.hasHeader('Permissions-Policy')) res.setHeader('Permissions-Policy', 'camera=(), microphone=(), geolocation=()')
}

function loopbackHost(host, port) {
  if (!host) return false
  try {
    const url = new URL('http://' + host)
    return !url.username && !url.password && ['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname) && Number(url.port || 80) === port
  } catch {
    return false
  }
}

function sendText(res, status, text) {
  addSecurityHeaders(res)
  res.writeHead(status, {
    'Content-Type': 'text/plain; charset=utf-8',
    'Cache-Control': 'no-store',
    'Content-Length': Buffer.byteLength(text),
  })
  res.end(text)
}

function sendJson(res, status, value, headers = {}) {
  const body = JSON.stringify(value)
  addSecurityHeaders(res)
  res.writeHead(status, {
    ...headers,
    'Content-Type': 'application/json; charset=utf-8',
    'Cache-Control': 'no-store',
    'Content-Length': Buffer.byteLength(body),
  })
  res.end(body)
}

function cleanPathname(pathname) {
  let decoded
  try {
    decoded = decodeURIComponent(pathname)
  } catch {
    return null
  }
  if (!decoded.startsWith('/') || decoded.includes('\0') || decoded.includes('\\')) return null
  if (decoded.split('/').some((part) => part.startsWith('.'))) return null
  const normalized = path.posix.normalize(decoded)
  if (!normalized.startsWith('/')) return null
  return normalized
}

export async function resolvePublicFile(pathname, root = publicRoot) {
  const clean = cleanPathname(pathname)
  if (!clean) return null
  const rootReal = await realpath(root)
  const trimmed = clean.length > 1 && clean.endsWith('/') ? clean.slice(0, -1) : clean
  const candidates =
    trimmed === '/'
      ? ['/index.html']
      : path.posix.extname(trimmed)
        ? [trimmed]
        : [trimmed, trimmed + '.html', trimmed + '/index.html']
  for (const candidate of new Set(candidates)) {
    const fullPath = path.resolve(rootReal, '.' + candidate)
    if (!fullPath.startsWith(rootReal + path.sep)) continue
    let realFile
    try {
      realFile = await realpath(fullPath)
    } catch {
      continue
    }
    if (!realFile.startsWith(rootReal + path.sep)) continue
    const info = await stat(realFile).catch(() => null)
    if (info?.isFile()) return { file: realFile, info, type: mimeTypes.get(path.extname(realFile).toLowerCase()) || 'application/octet-stream' }
  }
  return null
}

async function servePublic(req, res, pathname) {
  const found = await resolvePublicFile(pathname)
  if (!found) return false
  addSecurityHeaders(res)
  res.writeHead(200, {
    'Content-Type': found.type,
    'Content-Length': found.info.size,
    'Cache-Control': 'no-cache',
  })
  if (req.method === 'HEAD') {
    res.end()
    return true
  }
  const stream = createReadStream(found.file)
  stream.on('error', () => res.destroy())
  stream.pipe(res)
  return true
}

function copyRequestHeaders(req) {
  const headers = new Headers()
  const skip = new Set([
    'connection',
    'host',
    'keep-alive',
    'proxy-authenticate',
    'proxy-authorization',
    'te',
    'trailer',
    'transfer-encoding',
    'upgrade',
  ])
  for (const [name, value] of Object.entries(req.headers)) {
    if (skip.has(name) || value === undefined) continue
    headers.set(name, Array.isArray(value) ? value.join(', ') : value)
  }
  return headers
}

let portalPromise
async function loadPortal() {
  process.env.HP_ORIGIN = LOCAL_ORIGIN
  if (!portalPromise) {
    portalPromise = import(pathToFileURL(portalFile).href)
      .then((module) => {
        if (typeof module.default?.fetch === 'function') return module.default.fetch.bind(module.default)
        if (typeof module.fetch === 'function') return module.fetch.bind(module)
        if (typeof module.default === 'function') return module.default
        throw new Error('website/api/portal.js does not export a fetch handler')
      })
      .catch((error) => {
        portalPromise = null
        throw error
      })
  }
  return portalPromise
}

async function forwardToPortal(req, res) {
  if (!req.url?.startsWith('/')) {
    sendText(res, 400, 'Bad request\n')
    return
  }
  let handler
  try {
    handler = await loadPortal()
  } catch (error) {
    console.error('Portal unavailable:', error.message)
    sendText(res, 503, 'Portal unavailable\n')
    return
  }

  const init = { method: req.method, headers: copyRequestHeaders(req) }
  if (req.method !== 'GET' && req.method !== 'HEAD') {
    init.body = Readable.toWeb(req)
    init.duplex = 'half'
  }

  let response
  try {
    response = await handler(new Request(LOCAL_ORIGIN + req.url, init))
  } catch (error) {
    console.error('Portal request failed:', error.message)
    if (!res.headersSent) sendText(res, 502, 'Portal request failed\n')
    else res.destroy()
    return
  }

  const cookies = typeof response.headers.getSetCookie === 'function' ? response.headers.getSetCookie() : []
  for (const [name, value] of response.headers) {
    if (name.toLowerCase() === 'set-cookie') continue
    res.setHeader(name, value)
  }
  if (cookies.length) res.setHeader('Set-Cookie', cookies)
  addSecurityHeaders(res)
  res.writeHead(response.status)
  if (req.method === 'HEAD' || !response.body || response.status === 204 || response.status === 304) {
    res.end()
    return
  }
  const body = Readable.fromWeb(response.body)
  body.on('error', () => res.destroy())
  body.pipe(res)
}

export function createDevServer() {
  const server = http.createServer(async (req, res) => {
    try {
      if (!req.url?.startsWith('/')) {
        sendText(res, 400, 'Bad request\n')
        return
      }
      const address = server.address()
      const expectedPort = typeof address === 'object' && address ? address.port : 7402
      if (!loopbackHost(req.headers.host, expectedPort)) {
        sendText(res, 403, 'Forbidden\n')
        return
      }
      const url = new URL(req.url, LOCAL_ORIGIN)
      if ((req.method === 'GET' || req.method === 'HEAD') && (await servePublic(req, res, url.pathname))) return
      await forwardToPortal(req, res)
    } catch (error) {
      console.error('Local dev server request failed:', error.message)
      if (!res.headersSent) sendText(res, 500, 'Internal server error\n')
      else res.destroy()
    }
  })
  return server
}

async function readLimitedBody(req, limit = 16384) {
  const chunks = []
  let size = 0
  for await (const chunk of req) {
    size += chunk.length
    if (size > limit) throw new Error('request too large')
    chunks.push(chunk)
  }
  return Buffer.concat(chunks)
}

function sameValue(a, b) {
  const left = Buffer.from(String(a))
  const right = Buffer.from(String(b))
  return left.length === right.length && timingSafeEqual(left, right)
}

function sweepExpired(entries) {
  const now = Date.now()
  for (const [key, entry] of entries) if (entry.expiresAt < now) entries.delete(key)
}

function loopbackRedirect(value) {
  let url
  try {
    url = new URL(value)
  } catch {
    return false
  }
  const loopback = url.hostname === '127.0.0.1' || url.hostname === 'localhost' || url.hostname === '[::1]'
  if (!loopback || url.protocol !== 'http:' || url.username || url.password || url.hash || url.search) return false
  if (url.port === String(portalPort) && url.pathname === '/api/auth/callback') return true
  return url.pathname === '/callback' && Number(url.port) > 0 && Number(url.port) < 65536
}

function oidcError(res, error, description) {
  sendJson(res, 400, { error, error_description: description })
}

export async function createTestIdp(port = 7411) {
  const issuer = `http://127.0.0.1:${port}`
  const websiteRequire = createRequire(new URL('../website/package.json', import.meta.url))
  const jose = await import(pathToFileURL(websiteRequire.resolve('jose')).href)
  const { publicKey, privateKey } = await jose.generateKeyPair('RS256')
  const kid = randomBytes(12).toString('base64url')
  const jwk = { ...(await jose.exportJWK(publicKey)), kid, alg: 'RS256', use: 'sig' }
  const codes = new Map()
  const accessTokens = new Map()

  const userClaims = () => ({
    sub: TEST_ACCOUNT.sub,
    name: TEST_ACCOUNT.name,
    email: TEST_ACCOUNT.email,
    email_verified: true,
  })

  const server = http.createServer(async (req, res) => {
    try {
      if (!loopbackHost(req.headers.host, port)) return sendJson(res, 403, { error: 'forbidden' })
      const url = new URL(req.url || '/', issuer)
      const pathname = url.pathname
      if (pathname === '/.well-known/openid-configuration') {
        if (req.method !== 'GET' && req.method !== 'HEAD') return sendJson(res, 405, { error: 'method_not_allowed' })
        return sendJson(res, 200, {
          issuer,
          authorization_endpoint: issuer + '/authorize',
          token_endpoint: issuer + '/token',
          userinfo_endpoint: issuer + '/userinfo',
          jwks_uri: issuer + '/jwks',
          scopes_supported: ['openid', 'profile', 'email'],
          response_types_supported: ['code'],
          grant_types_supported: ['authorization_code'],
          subject_types_supported: ['public'],
          id_token_signing_alg_values_supported: ['RS256'],
          token_endpoint_auth_methods_supported: ['none'],
          code_challenge_methods_supported: ['S256'],
          claims_supported: ['sub', 'name', 'email', 'email_verified', 'nonce'],
        })
      }
      if (pathname === '/jwks') {
        if (req.method !== 'GET' && req.method !== 'HEAD') return sendJson(res, 405, { error: 'method_not_allowed' })
        return sendJson(res, 200, { keys: [jwk] })
      }
      if (pathname === '/authorize') {
        if (req.method !== 'GET') return sendJson(res, 405, { error: 'method_not_allowed' })
        const clientId = url.searchParams.get('client_id') || ''
        const redirectUri = url.searchParams.get('redirect_uri') || ''
        const challenge = url.searchParams.get('code_challenge') || ''
        if (url.searchParams.get('response_type') !== 'code') return sendJson(res, 400, { error: 'unsupported_response_type' })
        if (clientId !== IDP_CLIENT_ID) return sendJson(res, 400, { error: 'unauthorized_client' })
        if (!loopbackRedirect(redirectUri)) return sendJson(res, 400, { error: 'invalid_redirect_uri' })
        const scopes = (url.searchParams.get('scope') || '').split(/\s+/).filter(Boolean)
        if (!scopes.includes('openid') || scopes.some((scope) => !['openid', 'profile', 'email'].includes(scope)))
          return sendJson(res, 400, { error: 'invalid_scope' })
        if (url.searchParams.get('code_challenge_method') !== 'S256' || !/^[A-Za-z0-9_-]{43}$/.test(challenge))
          return sendJson(res, 400, { error: 'invalid_pkce' })
        const state = url.searchParams.get('state')
        const nonce = url.searchParams.get('nonce')
        if ((state && state.length > 1024) || (nonce && nonce.length > 1024)) return sendJson(res, 400, { error: 'invalid_request' })
        sweepExpired(codes)
        const code = randomBytes(32).toString('base64url')
        codes.set(code, {
          clientId,
          redirectUri,
          challenge,
          nonce,
          scope: url.searchParams.get('scope') || 'openid',
          expiresAt: Date.now() + 5 * 60 * 1000,
        })
        const target = new URL(redirectUri)
        target.searchParams.set('code', code)
        if (state !== null) target.searchParams.set('state', state)
        addSecurityHeaders(res)
        res.writeHead(302, { Location: target.toString(), 'Cache-Control': 'no-store' })
        return res.end()
      }
      if (pathname === '/token') {
        if (req.method !== 'POST') return sendJson(res, 405, { error: 'method_not_allowed' })
        const contentType = req.headers['content-type']?.split(';', 1)[0].trim().toLowerCase()
        if (contentType !== 'application/x-www-form-urlencoded')
          return oidcError(res, 'invalid_request', 'token requests must use form encoding')
        let form
        try {
          form = new URLSearchParams((await readLimitedBody(req)).toString('utf8'))
        } catch {
          return sendJson(res, 413, { error: 'request_too_large' })
        }
        if (form.get('grant_type') !== 'authorization_code') return oidcError(res, 'unsupported_grant_type', 'unsupported grant type')
        sweepExpired(codes)
        const code = form.get('code') || ''
        const grant = codes.get(code)
        if (grant) codes.delete(code)
        if (!grant || grant.expiresAt < Date.now()) return oidcError(res, 'invalid_grant', 'unknown or expired authorization code')
        if (form.get('client_id') !== grant.clientId) return oidcError(res, 'invalid_client', 'client mismatch')
        if (form.get('redirect_uri') !== grant.redirectUri) return oidcError(res, 'invalid_grant', 'redirect URI mismatch')
        const verifier = form.get('code_verifier') || ''
        if (!/^[A-Za-z0-9._~-]{43,128}$/.test(verifier)) return oidcError(res, 'invalid_grant', 'invalid PKCE verifier')
        const actual = createHash('sha256').update(verifier).digest('base64url')
        if (!sameValue(actual, grant.challenge)) return oidcError(res, 'invalid_grant', 'PKCE verification failed')
        const accessToken = randomBytes(32).toString('base64url')
        accessTokens.set(accessToken, { expiresAt: Date.now() + 60 * 60 * 1000 })
        const claims = userClaims()
        if (grant.nonce) claims.nonce = grant.nonce
        const idToken = await new jose.SignJWT(claims)
          .setProtectedHeader({ alg: 'RS256', kid })
          .setIssuer(issuer)
          .setSubject(TEST_ACCOUNT.sub)
          .setAudience(grant.clientId)
          .setIssuedAt()
          .setExpirationTime(Math.floor(Date.now() / 1000) + 3600)
          .sign(privateKey)
        return sendJson(res, 200, {
          access_token: accessToken,
          token_type: 'Bearer',
          expires_in: 3600,
          scope: grant.scope,
          id_token: idToken,
        })
      }
      if (pathname === '/userinfo') {
        if (req.method !== 'GET' && req.method !== 'POST') return sendJson(res, 405, { error: 'method_not_allowed' })
        const match = /^Bearer ([A-Za-z0-9_-]{20,200})$/.exec(req.headers.authorization || '')
        sweepExpired(accessTokens)
        const token = match && accessTokens.get(match[1])
        if (!token || token.expiresAt < Date.now()) {
          addSecurityHeaders(res)
          res.writeHead(401, { 'WWW-Authenticate': 'Bearer error="invalid_token"', 'Cache-Control': 'no-store' })
          return res.end()
        }
        return sendJson(res, 200, userClaims())
      }
      sendJson(res, 404, { error: 'not_found' })
    } catch (error) {
      console.error('Test IdP request failed:', error.message)
      if (!res.headersSent) sendJson(res, 500, { error: 'server_error' })
      else res.destroy()
    }
  })
  return { server, issuer, account: TEST_ACCOUNT, clientId: IDP_CLIENT_ID }
}

function listen(server, port) {
  return new Promise((resolve, reject) => {
    server.once('error', reject)
    server.listen(port, '127.0.0.1', resolve)
  })
}

function usage() {
  return 'Usage: node scripts/cloud-dev.mjs [--test-idp]\n'
}

async function main() {
  if (Number(process.versions.node.split('.')[0]) < 22) throw new Error('Node.js 22 or newer is required')
  const args = process.argv.slice(2)
  let testIdp = false
  for (const arg of args) {
    if (arg === '--test-idp') testIdp = true
    else if (arg === '--help' || arg === '-h') {
      process.stdout.write(usage())
      return
    } else throw new Error(`Unknown argument: ${arg}\n${usage()}`)
  }

  process.env.HP_ORIGIN = LOCAL_ORIGIN
  const servers = []
  let idp = null
  if (testIdp) {
    idp = await createTestIdp(7411)
    process.env.HP_AUTH_ISSUER = idp.issuer
    process.env.HP_AUTH_CLIENT_ID = idp.clientId
    await listen(idp.server, 7411)
    servers.push(idp.server)
  }

  const server = createDevServer()
  try {
    await listen(server, portalPort)
  } catch (error) {
    if (idp) await new Promise((resolve) => idp.server.close(resolve))
    throw error
  }
  servers.unshift(server)
  console.log(`Hall Pass local dev server: ${LOCAL_ORIGIN}`)
  if (idp) {
    console.log(`Throwaway test IdP: ${idp.issuer}`)
    console.log(`Synthetic account: ${TEST_ACCOUNT.name} <${TEST_ACCOUNT.email}>`)
  }

  const shutdown = () => {
    for (const item of servers) {
      item.close()
      item.closeIdleConnections?.()
    }
  }
  process.once('SIGINT', shutdown)
  process.once('SIGTERM', shutdown)
}

const invoked = process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)
if (invoked) {
  main().catch((error) => {
    console.error(error.message)
    process.exitCode = 1
  })
}
