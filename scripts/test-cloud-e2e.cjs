// Exercise the real local cloud server started with its explicit loopback test IDP.
// No real account or secret is used; the only identity is the synthetic account below.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const crypto = require('node:crypto')
const http = require('node:http')
const catalog = require('../website/.study/data/catalog.json')

const ORIGIN = process.env.HP_ORIGIN || 'http://127.0.0.1:7402'
const IDP_HOST = '127.0.0.1:7411'
const TESTER = { name: 'Hall Pass Local Test User', email: 'local-test-user@hallpasslabs.test' }
const steps = []

const lessonPaths = catalog.map((path) => ({
  id: path.id,
  lessons: path.courses.flatMap((course) => course.chapters.flatMap((chapter) => chapter.lessons)),
}))

function op(kind, key, value) {
  return { id: crypto.randomUUID(), kind, key, value, at: Date.now() }
}
function passOp(lesson) {
  return op('pass', lesson.id, { exerciseId: lesson.exerciseId, revision: lesson.revision })
}
function draftOp(lesson, text, base) {
  return op('draft', lesson.id, {
    text,
    exerciseId: lesson.exerciseId,
    revision: lesson.revision,
    base,
  })
}
function assertSync(reply) {
  assert.equal(typeof reply.cursor, 'number', 'sync cursor')
  assert(Array.isArray(reply.changes), 'sync changes')
  assert(Array.isArray(reply.acked), 'sync acked')
  assert(Array.isArray(reply.rejected), 'sync rejected')
  assert.equal(typeof reply.more, 'boolean', 'sync more')
}
function passedLessons(changes) {
  const passed = new Set()
  for (const change of changes) if (change.kind === 'pass') passed.add(change.key)
  return passed
}
function firstOpen(passed) {
  for (const path of lessonPaths) {
    const index = path.lessons.findIndex((lesson) => !passed.has(lesson.id))
    const lockedIndex = path.lessons.findIndex((lesson, position) => position > index && !passed.has(lesson.id))
    if (index >= 0 && lockedIndex > index) {
      return { lesson: path.lessons[index], locked: path.lessons[lockedIndex], path: path.id }
    }
  }
  throw new Error('No unfinished lesson pair remains in the catalog')
}
function randomUrlsafe(bytes = 32) {
  return crypto.randomBytes(bytes).toString('base64url')
}
async function step(name, fn) {
  await fn()
  steps.push(name)
  console.log(`ok ${steps.length} - ${name}`)
}
async function postJson(path, body, token) {
  const response = await fetch(ORIGIN + path, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      ...(token ? { Authorization: 'Bearer ' + token } : {}),
    },
    body: JSON.stringify(body),
  })
  const text = await response.text()
  let json = null
  try {
    json = JSON.parse(text)
  } catch {}
  return { status: response.status, json, text, headers: response.headers }
}
async function browserPost(page, path, body) {
  return page.evaluate(
    async ({ path, body }) => {
      const response = await fetch(path, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body),
      })
      const text = await response.text()
      let json = null
      try {
        json = JSON.parse(text)
      } catch {}
      return { status: response.status, json, text, cacheControl: response.headers.get('cache-control') }
    },
    { path, body },
  )
}
async function browserGet(page, path) {
  return page.evaluate(async (path) => {
    const response = await fetch(path)
    const text = await response.text()
    let json = null
    try {
      json = JSON.parse(text)
    } catch {}
    return { status: response.status, json, text, cacheControl: response.headers.get('cache-control') }
  }, path)
}
async function syncBrowser(page, actor, cursor, ops) {
  const result = await browserPost(page, '/api/sync', { actor, cursor, ops })
  assert.equal(result.status, 200, 'browser /api/sync status: ' + result.text)
  assert.match(result.cacheControl || '', /no-store/, 'browser /api/sync Cache-Control')
  assertSync(result.json)
  return result.json
}
async function syncDesktop(token, actor, cursor, ops) {
  const result = await postJson('/api/sync', { actor, cursor, ops }, token)
  assert.equal(result.status, 200, 'desktop /api/sync status: ' + result.text)
  assert.match(result.headers.get('cache-control') || '', /no-store/, 'desktop /api/sync Cache-Control')
  assertSync(result.json)
  return result.json
}
async function pullAll(send, actor) {
  let cursor = 0
  const changes = []
  for (let page = 0; page < 100; page++) {
    const reply = await send(actor, cursor, [])
    changes.push(...reply.changes)
    if (!reply.more) return { cursor: reply.cursor, changes }
    assert(reply.cursor > cursor, 'sync pagination cursor must advance while more=true')
    cursor = reply.cursor
  }
  throw new Error('sync pagination did not terminate')
}
async function launchBrowser() {
  if (process.env.CI) return chromium.launch({})
  try {
    return await chromium.launch({ channel: 'chrome' })
  } catch {
    return chromium.launch({})
  }
}
async function completeFakeIdp(page, done) {
  const deadline = Date.now() + 15000
  let interactionError = ''
  while (Date.now() < deadline) {
    if (done()) return
    let host = ''
    try {
      host = new URL(page.url()).host
    } catch {}
    if (host === IDP_HOST) {
      try {
        const email = page.locator('input[type=email],input[name=email]').first()
        if ((await email.count()) && !(await email.inputValue())) await email.fill(TESTER.email)
        const name = page.locator('input[name=name],input[name=displayName],input[autocomplete=name]').first()
        if ((await name.count()) && !(await name.inputValue())) await name.fill(TESTER.name)
        const action = page
          .getByRole('button', { name: /sign in|log in|continue|authorize|allow|use .*account/i })
          .first()
        if (await action.count()) await action.click({ timeout: 800 })
        else {
          const submit = page.locator('button[type=submit],input[type=submit]').first()
          if (await submit.count()) await submit.click({ timeout: 800 })
        }
      } catch (error) {
        interactionError = error.message
      }
    }
    await page.waitForTimeout(150)
  }
  throw new Error(
    `Timed out in fake IDP flow at ${page.url()}${interactionError ? '; last interaction: ' + interactionError : ''}`,
  )
}
function captureLoopback() {
  return new Promise((resolve, reject) => {
    let captured = null
    const server = http.createServer((req, res) => {
      const url = new URL(req.url, 'http://127.0.0.1')
      if (url.pathname !== '/callback') {
        res.writeHead(404)
        res.end('not found')
        return
      }
      captured = {
        code: url.searchParams.get('code'),
        state: url.searchParams.get('state'),
        error: url.searchParams.get('error'),
      }
      res.writeHead(200, { 'Content-Type': 'text/html' })
      res.end('<!doctype html><title>Hall Pass sign-in complete</title><p>Return to Hall Pass.</p>')
    })
    server.once('error', reject)
    server.listen(0, '127.0.0.1', () => {
      resolve({
        server,
        port: server.address().port,
        captured: () => captured,
        close: () => new Promise((done) => server.close(done)),
      })
    })
  })
}

;(async () => {
  let browser
  let loopback
  try {
    await step('local portal and explicit fake IDP are reachable', async () => {
      const response = await fetch(ORIGIN + '/auth/options')
      assert.equal(response.status, 200, 'GET /auth/options')
      const options = await response.json()
      assert.equal(options.hosted, true)
      assert.equal(options.spacetime, true)
      assert.equal(options.signedIn, false)
      const discovery = await fetch('http://' + IDP_HOST + '/.well-known/openid-configuration')
      assert.equal(discovery.status, 200, 'fake IDP discovery')
      const metadata = await discovery.json()
      assert.equal(metadata.issuer, 'http://' + IDP_HOST)
      assert.equal(metadata.code_challenge_methods_supported.includes('S256'), true)
    })

    await step('unauthenticated API access is closed', async () => {
      for (const [path, body] of [
        ['/api/me', {}],
        ['/api/sync', { actor: '0'.repeat(64), cursor: 0, ops: [] }],
      ]) {
        const result = await postJson(path, body)
        assert([401, 403].includes(result.status), path + ' without authentication returned ' + result.status)
      }
    })

    browser = await launchBrowser()
    const browserContext = await browser.newContext({ viewport: { width: 1280, height: 800 } })
    const page = await browserContext.newPage()
    page.setDefaultTimeout(8000)
    let actor

    await step('browser authorization-code login opens an empty library in the Marketplace', async () => {
      await page.goto(ORIGIN + '/api/auth/login?next=/dashboard', { waitUntil: 'domcontentloaded' })
      await completeFakeIdp(page, () => {
        try {
          const url = new URL(page.url())
          return url.origin === ORIGIN && !url.pathname.startsWith('/api/auth')
        } catch {
          return false
        }
      })
      await page.waitForSelector('body[data-actor]', { timeout: 8000 })
      await page.waitForSelector('[data-install="org.hallpass.general"]')
      assert.equal(new URL(page.url()).pathname, '/curriculum')
      actor = await page.evaluate(() => document.body.dataset.actor)
      assert.match(actor, /^[0-9a-f]{64}$/)
      const encoded = await page.evaluate(() => document.body.dataset.profile)
      assert(encoded, 'dashboard is missing data-profile')
      const profile = JSON.parse(decodeURIComponent(encoded))
      assert.equal(profile.email, TESTER.email)
    })

    await step('browser session cookie is HttpOnly and /api/me describes the same actor', async () => {
      const cookies = await browserContext.cookies(ORIGIN)
      assert(cookies.some((cookie) => cookie.httpOnly), 'expected an HttpOnly session cookie')
      const me = await browserPost(page, '/api/me', {})
      assert.equal(me.status, 200, me.text)
      assert.equal(me.json.actor, actor)
      assert.equal('name' in me.json, false)
      assert.equal(me.json.actor, actor)
      assert.equal(me.json.hosted, true)
      assert.equal(me.json.email, TESTER.email)
      assert.equal(typeof me.json.displayName, 'string')
      assert(me.json.expiresAt > Date.now(), 'session expiry is in the future')
      assert.match(me.cacheControl || '', /no-store/)
      const options = await browserGet(page, '/auth/options')
      assert.equal(options.status, 200)
      assert.equal(options.json.signedIn, true)
    })

    const browserSend = (who, cursor, ops) => syncBrowser(page, who, cursor, ops)
    let initial
    let current
    let browserDraft
    let browserPass
    let forged
    let lockedPass

    await step('browser cookie sync rejects forged verified credit and a locked pass', async () => {
      initial = await pullAll(browserSend, actor)
      current = firstOpen(passedLessons(initial.changes))
      forged = op('verified', current.lesson.id, {
        exerciseId: current.lesson.exerciseId,
        revision: current.lesson.revision,
      })
      lockedPass = passOp(current.locked)
      const reply = await syncBrowser(page, actor, initial.cursor, [forged, lockedPass])
      assert(!reply.acked.includes(forged.id), 'forged verified op must not be acknowledged')
      assert(!reply.acked.includes(lockedPass.id), 'locked pass must not be acknowledged')
      const rejected = new Map(reply.rejected.map((item) => [item.id, item.reason]))
      assert(rejected.has(forged.id), 'forged verified op has a rejection reason')
      assert(rejected.has(lockedPass.id), 'locked pass has a rejection reason')
      assert.equal(typeof rejected.get(forged.id), 'string')
      assert.equal(typeof rejected.get(lockedPass.id), 'string')
    })

    await step('browser cookie sync accepts a draft and the first unlocked practice pass', async () => {
      const head = initial.changes.findLast(change => change.kind === 'draft' && change.key === current.lesson.id)
      browserDraft = draftOp(current.lesson, 'browser cloud e2e draft ' + crypto.randomUUID(), head?.id || '')
      browserPass = passOp(current.lesson)
      const reply = await syncBrowser(page, actor, initial.cursor, [browserDraft, browserPass])
      assert(reply.draftResults.some(entry => entry.headId === browserDraft.id))
      assert(reply.acked.includes(browserDraft.id), 'browser draft was not acknowledged')
      assert(reply.acked.includes(browserPass.id), 'browser pass was not acknowledged')
      assert(!reply.rejected.some((item) => item.id === browserDraft.id || item.id === browserPass.id))
    })

    let token
    await step('desktop loopback PKCE login returns a bearer token for the same actor', async () => {
      loopback = await captureLoopback()
      const verifier = randomUrlsafe(32)
      const challenge = crypto.createHash('sha256').update(verifier).digest('base64url')
      const state = randomUrlsafe(24)
      const desktopContext = await browser.newContext()
      const desktopPage = await desktopContext.newPage()
      const login =
        ORIGIN +
        '/api/auth/login?port=' +
        loopback.port +
        '&state=' +
        encodeURIComponent(state) +
        '&challenge=' +
        encodeURIComponent(challenge)
      await desktopPage.goto(login, { waitUntil: 'domcontentloaded' })
      await completeFakeIdp(desktopPage, () => !!loopback.captured())
      const callback = loopback.captured()
      assert(callback, 'desktop loopback callback was not captured')
      assert.equal(callback.error, null)
      assert.equal(callback.state, state)
      assert(callback.code && callback.code.length >= 16, 'desktop authorization code missing')
      const exchange = await postJson('/api/auth/exchange', { code: callback.code, verifier })
      assert.equal(exchange.status, 200, exchange.text)
      assert.equal(typeof exchange.json.token, 'string')
      assert(exchange.json.token.length >= 24, 'bearer token is too short')
      assert.equal(exchange.json.actor, actor)
      assert.equal(exchange.json.name, TESTER.name)
      assert.equal(exchange.json.email, TESTER.email)
      assert.equal(typeof exchange.json.expiresAt, 'number')
      assert(exchange.json.expiresAt > Date.now(), 'desktop token expiry is in the future')
      token = exchange.json.token
      const me = await postJson('/api/me', {}, token)
      assert.equal(me.status, 200, me.text)
      assert.equal(me.json.actor, actor)
      await desktopContext.close()
    })

    let desktopPref
    let desktopPass
    await step('desktop bearer client pulls browser changes and writes its own sync operations', async () => {
      const desktopSend = (who, cursor, ops) => syncDesktop(token, who, cursor, ops)
      const pulled = await pullAll(desktopSend, actor)
      assert(pulled.changes.some((change) => change.id === browserDraft.id), 'desktop did not pull browser draft')
      assert(pulled.changes.some((change) => change.id === browserPass.id), 'desktop did not pull browser pass')
      const next = firstOpen(passedLessons(pulled.changes))
      const currentGoal = pulled.changes.findLast(change => change.kind === 'pref' && change.key === 'goal')
      desktopPref = op('pref', 'goal', currentGoal?.value === 4 ? 6 : 4)
      desktopPass = passOp(next.lesson)
      const reply = await syncDesktop(token, actor, pulled.cursor, [desktopPref, desktopPass])
      assert(reply.acked.includes(desktopPref.id), 'desktop preference was not acknowledged')
      assert(reply.acked.includes(desktopPass.id), 'desktop pass was not acknowledged')
    })

    await step('reverse sync returns desktop changes to the browser client without rejected writes', async () => {
      const reverse = await pullAll(browserSend, actor)
      assert(reverse.changes.some((change) => change.id === desktopPref.id), 'browser did not pull desktop preference')
      assert(reverse.changes.some((change) => change.id === desktopPass.id), 'browser did not pull desktop pass')
      assert(!reverse.changes.some((change) => change.id === forged.id), 'forged verified op was stored')
      assert(!reverse.changes.some((change) => change.id === lockedPass.id), 'locked pass op was stored')
    })

    await step('browser logout revokes the cookie and protected access is closed', async () => {
      const out = await browserPost(page, '/api/auth/sign-out', {})
      assert.equal(out.status, 200, out.text)
      const me = await browserPost(page, '/api/me', {})
      assert([401, 403].includes(me.status), 'signed-out /api/me returned ' + me.status)
      const options = await browserGet(page, '/auth/options')
      assert.equal(options.status, 200)
      assert.equal(options.json.signedIn, false)
      const response = await page.goto(ORIGIN + '/dashboard', { waitUntil: 'domcontentloaded' })
      const finalPath = new URL(page.url()).pathname
      const hasActor = await page.evaluate(() => document.body?.hasAttribute('data-actor'))
      assert(
        [401, 403].includes(response.status()) || finalPath !== '/dashboard' || !hasActor,
        'signed-out browser can still access dashboard',
      )
    })

    await step('desktop logout revokes bearer access', async () => {
      const out = await postJson('/api/auth/sign-out', {}, token)
      assert.equal(out.status, 200, out.text)
      const me = await postJson('/api/me', {}, token)
      assert([401, 403].includes(me.status), 'revoked bearer /api/me returned ' + me.status)
      const sync = await postJson('/api/sync', { actor, cursor: 0, ops: [] }, token)
      assert([401, 403].includes(sync.status), 'revoked bearer token can still sync')
    })

    console.log('Cloud end-to-end checks passed: ' + steps.join('; '))
    console.log('Gaps observed: none')
  } catch (error) {
    console.error('Cloud end-to-end failed after ' + steps.length + ' checks')
    if (steps.length) console.error('Completed checks: ' + steps.join('; '))
    console.error(error)
    process.exitCode = 1
  } finally {
    if (loopback) await loopback.close().catch(() => {})
    if (browser) await browser.close().catch(() => {})
  }
})()
