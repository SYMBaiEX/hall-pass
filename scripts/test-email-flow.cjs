// Shared Mac/web email form. Serve only local sources and intercept every auth request.
const assert = require('node:assert/strict')
const fs = require('node:fs')
const { chromium } = require('playwright')

const { createHash, randomBytes } = require('node:crypto')
const origin = 'http://127.0.0.1:7402'
process.env.HP_ORIGIN = origin
process.env.HP_AUTH_MODE = 'direct'
const email = 'reader@example.test'
const password = 'fixture-password-1'
const replacement = 'fixture-password-2'

const login = { email, password, register: false }
const signup = { email, password, register: true }
const recover = { email, action: 'recover' }

async function check(browser, native) {
  const { authRoute, session } = await import('../website/server/auth.js')
  const { memoryStore } = await import('../website/server/auth-fixture.js')
  const db = memoryStore()
  const actor = createHash('sha256').update('password:' + email).digest('hex')
  let code, firstSession
  const mail = { key: randomBytes(32), async send(message) { code = message.code } }
  const verifier = randomBytes(48).toString('base64url')
  const challenge = createHash('sha256').update(verifier).digest('base64url')
  const page = await browser.newPage({ viewport: { width: native ? 1280 : 320, height: 800 } })
  page.setDefaultTimeout(5000)
  const next = '/learn?id=lesson'
  const params = native ? { port: '4444', state: 'abcdef0123456789', challenge, next } : { next }
  let entry = origin + '/sign-in?' + new URLSearchParams(params)
  const location = native ? 'http://127.0.0.1:4444/callback?code=fixture&state=' + params.state : next
  let destination = new URL(location, origin).href
  let endpoint = origin + '/api/auth/login?' + new URLSearchParams({ provider: 'email', ...params })
  const errors = []
  const requests = []
  let response
  page.on('pageerror', (error) => errors.push(error.message))
  await page.route('**/*', async (route) => {
    const request = route.request()
    const url = request.url()
    if (url === entry) {
      const body = fs.readFileSync('website/sign-in.html', 'utf8')
        .replace('</head>', '<link rel="stylesheet" href="/orbit/chrome.css"></head>')
      return route.fulfill({ contentType: 'text/html', body })
    }
    if (url === endpoint) {
      requests.push({ method: request.method(), body: request.postDataJSON() })
      return route.fulfill(await response)
    }
    if (url === destination) return route.fulfill({ contentType: 'text/html', body: 'Signed in' })
    const path = new URL(url).pathname
    if (['/base.css', '/site.css', '/orbit/chrome.css', '/access.js', '/sign-in.js', '/identity.js'].includes(path))
      return route.fulfill({ path: 'website' + path })
    if (path === '/auth/options') return route.fulfill({ json: { signedIn: false } })
    if (!path.startsWith('/media/') && !path.endsWith('.webp')) errors.push(url)
    return route.abort()
  })

  const form = page.locator('#email-form')
  const address = form.locator('[name=email]')
  const secret = form.locator('[name=password]')
  const otp = form.locator('[name=code]')
  const submit = form.locator('[type=submit]')
  const resend = page.locator('#resend')
  const mode = page.locator('#mode')
  const notice = form.getByRole('alert')
  // Inject transient errors. Drive the remaining
  // requests through the gateway using the actual body and URL from Chrome.
  async function post(body, status, json, control = submit) {
    const before = requests.length
    let release
    response = new Promise((resolve) => { release = resolve })
    const received = page.waitForRequest(endpoint)
    await control.click()
    const request = await received
    assert(await submit.isDisabled())
    assert(await mode.isDisabled())
    assert(await resend.isDisabled())
    assert(await address.evaluate((el) => el.readOnly))
    if (status < 400 || status === 409) {
      const send = (url, body) => authRoute(new Request(url, {
        method: 'POST', headers: {origin, 'content-type':'application/json'}, body,
      }), {db, mail})
      const result = await send(request.url(), request.postData())
      assert.equal(result.status, status)
      const actual = await result.json()
      if (json.location) {
        const target = new URL(actual.location, origin)
        let headers
        if (native) {
          assert.equal(target.origin + target.pathname, 'http://127.0.0.1:4444/callback')
          assert.equal(target.searchParams.get('state'), params.state)
          const grant = target.searchParams.get('code')
          assert(grant)
          const exchange = await send(origin + '/api/auth/exchange', JSON.stringify({code:grant, verifier}))
          assert.equal(exchange.status, 200)
          headers = {authorization: 'Bearer ' + (await exchange.json()).token}
        } else {
          assert.equal(actual.location, next)
          headers = {cookie:result.headers.get('set-cookie').split(';')[0]}
        }
        const current = new Request(origin, {headers})
        assert.equal((await session(current, {db})).actor, actor)
        firstSession ??= current
      } else assert.deepEqual(actual, json)
      if (actual.reset) assert.equal(await session(firstSession, {db}), null)
      json = actual
    }
    if (json.location) destination = new URL(json.location, origin).href
    release({ status, json })
    if (json.location) await page.waitForURL(destination)
    else {
      await page.waitForSelector('#email-form [type=submit]:enabled')
      assert.equal(page.url(), entry)
      assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth))
      const saved = await page.evaluate(() => JSON.stringify([sessionStorage, localStorage, history.state]))
      for (const value of [code, password, replacement]) assert(!saved.includes(value))
    }
    assert.deepEqual(requests.slice(before), [{ method: 'POST', body }])
  }

  await page.goto(entry)
  await mode.click()
  await address.fill(email)
  await secret.fill(password)
  await post(signup, 503, {})
  assert.match(await notice.textContent(), /unavailable/)
  await post(signup, 202, { step: 'register' })
  assert(await otp.isVisible())
  assert(await secret.isHidden())
  assert.equal(await secret.inputValue(), '')
  assert(await address.evaluate((el) => el.readOnly))
  for (const invalid of ['0123456', 'abc12345']) {
    await otp.fill(invalid)
    await submit.click()
    assert.equal(requests.length, 2)
    assert.equal(await otp.evaluate((el) => el.validity.valid), false)
  }
  await otp.fill('99999999')
  await post({ email, password, action: 'register', code: '99999999' }, 401, {})
  assert.match(await notice.textContent(), /invalid or expired/)
  assert.equal(await otp.inputValue(), '')
  await post(signup, 429, {}, resend)
  assert.match(await notice.textContent(), /Too many attempts/)
  await post(signup, 202, { step: 'register' }, resend)
  assert.match(await notice.textContent(), /latest code/)
  await otp.fill(code)
  await post({ email, password, action: 'register', code }, 200, { location })

  await page.goto(entry)
  await address.fill(email)
  await secret.fill(password)
  await page.locator('#forgot').click()
  assert(await secret.isHidden())
  assert.equal(await secret.inputValue(), '')
  await post(recover, 202, { step: 'reset' })
  assert.match(await page.locator('#description').textContent(), /If this email.*verified/)
  await otp.fill(code)
  await secret.fill(replacement)
  await mode.click()
  assert.equal(await otp.inputValue(), '')
  assert.equal(await secret.inputValue(), '')
  assert.equal(await address.inputValue(), email)
  assert(await address.isEditable())
  await page.locator('#forgot').click()
  await post(recover, 202, { step: 'reset' })
  assert.equal(await secret.getAttribute('autocomplete'), 'new-password')
  await secret.fill(replacement)
  await otp.fill(code)
  const reset = { email, password: replacement, action: 'reset', code }
  await post(reset, 400, {})
  assert.match(await notice.textContent(), /invalid or expired/)
  await post(recover, 202, { step: 'reset' }, resend)
  assert.equal(await secret.inputValue(), replacement)
  await otp.fill(code)
  const resetButton = form.getByRole('button', { name: 'Reset password', exact: true })
  await post({ ...reset, code }, 200, { reset: true }, resetButton)
  assert.match(await notice.textContent(), /Sign in with your new password/)
  assert.equal(await address.inputValue(), email)
  assert.equal(await secret.inputValue(), '')
  assert.equal(await secret.getAttribute('autocomplete'), 'current-password')
  assert.equal(await otp.inputValue(), '')
  assert(await otp.isHidden())
  await secret.fill(replacement)
  await post({ ...login, password: replacement }, 200, { location })
  const resume = actor
  if (!native) {
    await page.goto(entry)
    await page.evaluate(async actor => {
      const {rememberAccount} = await import('/identity.js')
      rememberAccount('b'.repeat(64), 'google', true)
      rememberAccount(actor, 'email')
      rememberAccount('c'.repeat(64), 'github')
    }, resume)
    await page.reload()
    await page.locator('#profile-history summary').click()
    const history = page.locator('#profile-history a')
    assert.equal(await history.count(), 3)
    for (const [method, id, label] of [
      ['google', 'b'.repeat(64), 'Google'],
      ['github', 'c'.repeat(64), 'GitHub'],
    ]) {
      const link = history.filter({ hasText: label })
      assert((await link.textContent()).includes(id.slice(0, 8)))
      assert.equal((await link.textContent()).includes('Changes on this device'), method === 'google')
      const target = new URL(await link.getAttribute('href'), origin)
      assert.equal(target.searchParams.get('method'), method)
      assert.equal(target.searchParams.get('resume'), id)
      assert.equal(target.searchParams.get('next'), next)
    }
    const recent = history.filter({ hasText: 'Email and password' })
    const url = new URL(await recent.getAttribute('href'), origin)
    assert.equal(url.searchParams.get('resume'), resume)
    assert.equal(url.searchParams.get('next'), next)
    assert(!(await page.evaluate(() => JSON.stringify(localStorage))).includes(email))
  }
  entry = origin + '/sign-in?' + new URLSearchParams({...params, resume, method:'email'})
  endpoint = origin + '/api/auth/login?' + new URLSearchParams({provider:'email', ...params, resume, method:'email'})
  await page.goto(entry)
  await page.locator('.resume-method').waitFor()
  assert(await mode.isHidden())
  assert(await page.locator('#github').isHidden())
  assert.equal(await page.locator('#switch-account').isVisible(), !native)
  const wrong = {...login, email:'other@example.test'}
  await address.fill(wrong.email)
  await secret.fill(password)
  await post(wrong, 409, {ok:false,error:'account_mismatch'})
  assert.match(await notice.textContent(), /original email/)
  assert(await mode.isHidden())
  await address.fill(email)
  await secret.fill(replacement)
  await post({...login,password:replacement}, 200, {location})
  entry = origin + '/sign-in?' + new URLSearchParams({...params, resume, method:'github',error:'cancelled'})
  await page.goto(entry)
  assert(await form.isHidden())
  assert(await page.locator('#google').isHidden())
  assert.match(await page.locator('#return-notice').textContent(), /cancelled/)
  const retry = new URL(await page.locator('#github').getAttribute('href'), origin)
  assert.deepEqual(Object.fromEntries(retry.searchParams), {provider:'github',...params,resume,method:'github'})
  assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth))
  entry = origin + '/sign-in?error=expired'
  await page.goto(entry)
  assert(await form.isHidden())
  assert(await page.locator('.providers').isHidden())
  assert.match(await page.locator('#description').textContent(), /original tab or Hall Pass app/)
  assert(await page.locator('#switch-account').isVisible())
  assert.deepEqual(errors, [])
  await page.close()
  console.log('Registration and recovery passed', native ? 'Mac callback' : 'web')
}

;(async () => {
  const browser = await chromium.launch(process.env.CI ? {} : { channel: 'chrome' })
  try {
    await check(browser, false)
    await check(browser, true)
  } finally {
    await browser.close()
  }
})()
