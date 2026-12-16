import content from '../server/content.js'
import { createHmac } from 'node:crypto'
import { auth, db, origin, providers } from '../server/accounts.js'

const pages = new Set(['/dashboard', '/curriculum', '/learn', '/desktop', '/certificates', '/profile', '/settings'])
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
const digest = (value) => createHmac('sha256', process.env.BETTER_AUTH_SECRET).update(value).digest('hex')

async function requestAccess(req) {
  const data = await req.json().catch(() => null)
  const email = typeof data?.email === 'string' ? data.email.trim().toLowerCase() : ''
  if (
    email.length > 254 ||
    !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email) ||
    !['general', 'student', 'self-host', 'cloud'].includes(data.interest)
  )
    return failure(400)
  const bucket = digest(
    'request:' + (req.headers.get('x-vercel-forwarded-for') || req.headers.get('x-real-ip') || 'local'),
  )
  await db.query('DELETE FROM access_limits WHERE expires_at < now()')
  const { rows } = await db.query(
    `INSERT INTO access_limits VALUES ($1,1,now()+interval '10 minutes')
    ON CONFLICT (bucket) DO UPDATE SET attempts=access_limits.attempts+1 RETURNING attempts`,
    [bucket],
  )
  if (rows[0].attempts > 12) return failure(429)
  await db.query('INSERT INTO access_requests(email,interest) VALUES ($1,$2) ON CONFLICT DO NOTHING', [
    email,
    data.interest,
  ])
  return Response.json({ ok: true })
}

async function route(req) {
  const url = new URL(req.url)
  const path = url.pathname
  if (req.method === 'POST') {
    if (
      req.headers.get('origin') !== origin ||
      req.headers.get('content-type')?.split(';')[0] !== 'application/json'
    )
      return failure(403)
    if (Number(req.headers.get('content-length')) > 8192) return failure(413)
  } else if (req.method !== 'GET' && req.method !== 'HEAD') return failure(405)
  const currentSession = () => req.headers.get('cookie') && auth.api.getSession({ headers: req.headers })
  if (path === '/auth/options')
    return Response.json({
      hosted: true,
      password: true,
      providers,
      facebookTesting: process.env.HALL_PASS_FACEBOOK_PUBLISHED !== 'true',
      signedIn: !!(await currentSession()),
    })
  if (path === '/api/request-access' && req.method === 'POST') return requestAccess(req)
  if (
    (req.method === 'POST' &&
      /^\/api\/auth\/(sign-up\/email|sign-in\/(social|email)|sign-out)$/.test(path)) ||
    (req.method === 'GET' && /^\/api\/auth\/callback\/(google|github|facebook)$/.test(path))
  ) {
    return auth.handler(req)
  }

  if (path === '/api/auth/delete-user' && req.method === 'POST') {
    const session = await currentSession()
    if (!session) return failure(401)
    const data = await req.json().catch(() => null)
    if (data?.confirmation !== 'DELETE' || data.actor !== digest('user:' + session.user.id))
      return failure(409)
    // Only the current, recently authenticated session can delete its own account.
    return auth.handler(new Request(origin + path, { method: 'POST', headers: req.headers, body: '{}' }))
  }

  if (path === '/api/profile' && req.method === 'POST') {
    const session = await currentSession()
    if (!session) return failure(401)
    const data = await req.json().catch(() => null)
    if (data?.actor !== digest('user:' + session.user.id)) return failure(409)
    const name = typeof data.displayName === 'string' ? data.displayName.trim() : ''
    if (!name || name.length > 64 || /[\x00-\x1f\x7f]/.test(name)) return failure(400)
    await auth.api.updateUser({ headers: req.headers, body: { name } })
    return Response.json({ displayName: name })
  }

  const page = pages.has(path)
  const me = path === '/api/me' && req.method === 'POST'
  if (
    !me &&
    !page &&
    !/^\/(data\/(catalog|(?:assets|lessons)\/[a-z0-9-]+)\.json|media\/[\w-]+\.(png|ttf|mp4)|[a-z-]+\.(css|js))$/.test(
      path,
    )
  )
    return failure(404)
  const session = await currentSession()
  if (!session) {
    if (!page) return failure(401)
    return new Response(null, {
      status: 303,
      headers: { Location: '/?signin=1&next=' + encodeURIComponent(path + url.search) },
    })
  }
  const actor = digest('user:' + session.user.id)
  if (me) return Response.json({ name: actor, hosted: true, email: session.user.email })
  const file = page ? (path === '/dashboard' ? '/index' : path) + '.html' : path
  if (!Object.hasOwn(content, file)) return failure(404)
  const bytes = Buffer.from(content[file], 'base64')
  let body = bytes
  if (page) {
    const { name, email, image, createdAt } = session.user
    const profile = encodeURIComponent(JSON.stringify({ name, email, image, createdAt }))
    body = bytes.toString().replace('<body>', `<body data-hosted data-actor="${actor}" data-profile="${profile}">`)
  }
  return new Response(body, { headers: { 'Content-Type': types[file.split('.').pop()] } })
}

export default {
  async fetch(request) {
    try {
      const result = await route(request)
      result.headers.set('Cache-Control', 'private, no-store')
      result.headers.set('X-Robots-Tag', 'noindex')
      result.headers.set('X-Content-Type-Options', 'nosniff')
      return result
    } catch (e) {
      if (e.code === 'ENOENT') return failure(404)
      console.error('Portal request failed', e.name, e.code)
      return failure(503)
    }
  },
}
