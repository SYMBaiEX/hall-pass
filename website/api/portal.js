import workspace from '../server/private.json' with { type: 'json' }
import { waitUntil } from '@vercel/functions'
import { createHash } from 'node:crypto'
import { assessment } from '../server/assessment.js'
import { authenticatedKey, authRoute, session } from '../server/auth.js'
import { InactiveSession, deleteAccountData, get, update, withSession } from '../server/db.js'
import { observe, pauseResponse, recordBatch } from '../server/operations.js'
import { billingRoute, hasCloud, withBillingDeletion } from '../server/billing.js'
import { sync } from '../server/sync.js'

// The static /desktop installation guide is public. Keep direct portal requests gated.
const pages = new Set([...workspace.pages, '/desktop'])
const writePaths = new Set([
  '/api/request-access',
  '/api/me',
  '/api/billing/status',
  '/api/billing/checkout',
  '/api/billing/portal',
  '/api/profile',
  '/api/auth/delete-user',
  '/api/sync',
  '/api/run',
  '/api/assess/start',
  '/api/assess/submit',
  '/api/assess/status',
])
const types = {
  css: 'text/css',
  js: 'text/javascript',
  png: 'image/png',
  mp4: 'video/mp4',
  ttf: 'font/ttf',
  json: 'application/json',
  html: 'text/html',
}
const failure = (status) => Response.json({ ok: false }, { status })
const origin = new URL(process.env.HP_ORIGIN || 'https://hallpasslabs.com').origin
const sha256 = (value) => createHash('sha256').update(value).digest('hex')
const actorPattern = /^[0-9a-f]{64}$/
const syncLimit = 256 * 1024
const smallLimit = 16 * 1024

function writeAllowed(req, path) {
  if (req.headers.get('content-type')?.split(';', 1)[0].trim().toLowerCase() !== 'application/json') return false
  const source = req.headers.get('origin')
  if (source) {
    try {
      return new URL(source).origin === origin
    } catch {
      return false
    }
  }
  if (/^bearer\s+\S+$/i.test(req.headers.get('authorization') || '')) return true
  return path === '/api/auth/exchange'
}

function bodyLimit(path) {
  return path === '/api/sync' || path === '/api/run' || path.startsWith('/api/assess/') ? syncLimit : smallLimit
}

async function readJson(req, limit) {
  if (!req.body) return { value: {} }
  const reader = req.body.getReader()
  const chunks = []
  let size = 0
  for (;;) {
    const { done, value } = await reader.read()
    if (done) break
    size += value.byteLength
    if (size > limit) {
      await reader.cancel().catch(() => {})
      return { status: 413 }
    }
    chunks.push(value)
  }
  if (!size) return { value: {} }
  const bytes = new Uint8Array(size)
  let offset = 0
  for (const chunk of chunks) {
    bytes.set(chunk, offset)
    offset += chunk.byteLength
  }
  try {
    return { value: JSON.parse(new TextDecoder().decode(bytes)) }
  } catch {
    return { status: 400 }
  }
}

async function currentSession(req) {
  const value = await session(req)
  if (!value || !actorPattern.test(value.actor || '')) return null
  return value
}

function validName(name) {
  return typeof name === 'string' && name.trim().length > 0 && name.length <= 64 && !/[\x00-\x1f\x7f]/.test(name)
}

async function account(current) {
  const profile = await get('profile:' + current.actor)
  const override = profile?.value?.name
  return { ...current, displayName: validName(override) ? override.trim() : current.name }
}

async function requestAccess(req) {
  const body = await readJson(req, smallLimit)
  if (body.status) return failure(body.status)
  const data = body.value
  const email = typeof data?.email === 'string' ? data.email.trim().toLowerCase() : ''
  if (
    email.length > 254 ||
    !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email) ||
    !['general', 'student', 'self-host', 'cloud'].includes(data?.interest)
  )
    return failure(400)
  const ip =
    req.headers.get('x-vercel-forwarded-for')?.split(',', 1)[0].trim() ||
    req.headers.get('x-real-ip') ||
    'local'
  const now = Date.now()
  const bucket = await update('access-limit:' + sha256('ip:' + ip), (previous) => {
    const expired = !previous || typeof previous.expiresAt !== 'number' || previous.expiresAt <= now
    const attempts = expired ? 0 : Number.isInteger(previous.attempts) && previous.attempts > 0 ? previous.attempts : 0
    return { attempts: attempts + 1, expiresAt: expired ? now + 10 * 60 * 1000 : previous.expiresAt }
  })
  if (bucket.attempts > 12) return failure(429)
  await update(
    'access-request:' + sha256('email:' + email),
    (previous) => previous || { email, interest: data.interest, at: now },
  )
  return Response.json({ ok: true })
}

async function deleteAccount(req, current) {
  const body = await readJson(req, smallLimit)
  if (body.status) return failure(body.status)
  const data = body.value
  if (data?.actor !== current.actor) return failure(409)
  if (data.confirmation !== 'DELETE') return failure(400)
  return withBillingDeletion(current.actor, async () => {
    await deleteAccountData()
    return Response.json({ success: true })
  })
}

async function updateProfile(req, current) {
  const body = await readJson(req, smallLimit)
  if (body.status) return failure(body.status)
  const data = body.value
  if (data?.actor !== current.actor) return failure(409)
  const name = typeof data.displayName === 'string' ? data.displayName.trim() : ''
  if (!validName(name)) return failure(400)
  await update('profile:' + current.actor, profile => ({ ...profile, name }))
  return Response.json({ displayName: name })
}

async function route(req) {
  const url = new URL(req.url)
  const path = url.pathname
  if (!['GET', 'HEAD', 'POST'].includes(req.method)) return failure(405)
  if (req.method === 'POST') {
    if (!writeAllowed(req, path)) return failure(403)
    const length = req.headers.get('content-length')
    if (length !== null && (!/^\d+$/.test(length) || Number(length) > bodyLimit(path))) return failure(413)
  }

  if (path.startsWith('/api/auth/')) {
    const response = await authRoute(req, { waitUntil })
    if (response) return response
  }
  if (path === '/auth/options') {
    if (req.method !== 'GET') return failure(405)
    return Response.json({ hosted: true, spacetime: true, direct: process.env.HP_AUTH_MODE === 'direct', signedIn: !!(await currentSession(req)) })
  }
  if (path === '/api/request-access' && req.method === 'POST') return requestAccess(req)

  if (writePaths.has(path) && req.method !== 'POST') return failure(405)
  const me = path === '/api/me' && req.method === 'POST'
  const profileApi = path === '/api/profile' && req.method === 'POST'
  const deleteApi = path === '/api/auth/delete-user' && req.method === 'POST'
  const syncApi = path === '/api/sync' && req.method === 'POST'
  const assessApi =
    req.method === 'POST' && (path === '/api/run' || ['/api/assess/start', '/api/assess/submit', '/api/assess/status'].includes(path))
  const page = pages.has(path)
  const asset = /^\/(data\/(catalog|(?:assets|lessons)\/[a-z0-9-]+)\.json|media\/[\w-]+\.(png|ttf|mp4)|[a-z-]+\.(css|js))$/.test(
    path,
  )
  const billing = path.startsWith('/api/billing/') && writePaths.has(path)
  if (!billing && !me && !profileApi && !deleteApi && !syncApi && !assessApi && !page && !asset) return failure(404)

  const current = await currentSession(req)
  if (!current) {
    if (!page) return failure(401)
    return new Response(null, {
      status: 303,
      headers: { Location: (process.env.HP_AUTH_MODE === 'direct' ? '/sign-in?next=' : '/?signin=1&next=') + encodeURIComponent(path + url.search) },
    })
  }

  return withSession(authenticatedKey(req), () =>
    authenticatedRoute(req, current, { url, path, me, profileApi, deleteApi, syncApi, assessApi, page }),
  )
}

async function authenticatedRoute(req, current, { url, path, me, profileApi, deleteApi, syncApi, assessApi, page }) {
  if (me) {
    const body = await readJson(req, smallLimit)
    if (body.status) return failure(body.status)
    if (body.value?.actor !== undefined && body.value.actor !== current.actor) return failure(409)
    const details = await account(current)
    return Response.json({
      actor: current.actor,
      hosted: true,
      provider: current.provider,
      email: current.email,
      displayName: details.displayName,
      expiresAt: current.expiresAt,
    })
  }
  if (profileApi) return updateProfile(req, current)
  if (deleteApi) return deleteAccount(req, current)
  if (path.startsWith('/api/billing/')) {
    const body = await readJson(req, smallLimit)
    if (body.status) return failure(body.status)
    return billingRoute(path.split('/').pop(), current, body.value)
  }
  const studyPage = page && path !== '/settings' && path !== '/profile'
  if ((studyPage || assessApi || path.startsWith('/data/')) && !await hasCloud(current.actor)) {
    if (studyPage) return new Response(null, { status: 303, headers: { Location: '/billing' } })
    return failure(402)
  }
  if (syncApi) {
    const body = await readJson(req, syncLimit)
    if (body.status) return failure(body.status)
    const data = body.value
    if (!data || typeof data !== 'object' || Array.isArray(data) || typeof data.actor !== 'string') return failure(400)
    if (data.actor !== current.actor) return failure(409)
    if (!Number.isSafeInteger(data.cursor) || data.cursor < 0 || !Array.isArray(data.ops)) return failure(400)
    if (data.ops.length > 32) return failure(413)
    if (!await hasCloud(current.actor)) return failure(402)
    const pause = pauseResponse(path, data.ops.length)
    if (pause) return pause
    try {
      const result = await sync(current.actor, data)
      recordBatch(data.ops, result)
      return Response.json({ ...result, provider: current.provider })
    } catch (error) {
      if (error?.name === 'SyncError' && Number.isInteger(error.status) && error.status >= 400 && error.status < 500)
        return failure(error.status)
      throw error
    }
  }
  if (assessApi) {
    const pause = pauseResponse(path)
    if (pause) return pause
    const response = await assessment(req, current.actor)
    return response || failure(404)
  }

  const dashboard = url.searchParams.get('classic') === '1' ? '/index' : '/workspace'
  const file = page ? (path === '/dashboard' ? dashboard : path) + '.html' : path
  const { read } = await import('../server/read.js')
  const bytes = await read(file)
  if (!bytes) return failure(404)
  let body = bytes
  if (page) {
    const labEnabled = Boolean(process.env.HP_RUNNER_TOKEN && process.env.HP_RUNNER_URL)
    const details = await account(current)
    const profile = encodeURIComponent(
      JSON.stringify({
        displayName: details.displayName,
        provider: current.provider,
        email: current.email,
        createdAt: current.createdAt,
        expiresAt: current.expiresAt,
      }),
    )
    body = bytes
      .toString()
      .replace(/<body([^>]*)>/, `<body$1 data-hosted${labEnabled ? ' data-cloud-lab' : ''} data-actor="${current.actor}" data-provider="${current.provider}" data-profile="${profile}">`)
  }
  return new Response(req.method === 'HEAD' ? null : body, { headers: { 'Content-Type': types[file.split('.').pop()] } })
}

function secure(result) {
  result.headers.set('Cache-Control', 'private, no-store')
  result.headers.set('Referrer-Policy', 'no-referrer')
  result.headers.set('Content-Security-Policy', "frame-ancestors 'none'; base-uri 'self'; object-src 'none'")
  result.headers.set('X-Frame-Options', 'DENY')
  result.headers.set('X-Robots-Tag', 'noindex')
  result.headers.set('X-Content-Type-Options', 'nosniff')
  return result
}

async function handle(request) {
  try {
    return secure(await route(request))
  } catch (error) {
    if (error instanceof InactiveSession) return secure(failure(401))
    if (error?.code === 'ENOENT') return secure(failure(404))
    console.error('Portal request failed')
    return secure(failure(503))
  }
}

export default { fetch: request => observe(request, handle) }
