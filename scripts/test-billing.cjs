// Run after sh website/sync.sh. All HTTP traffic stays inside the fixture.
const assert = require('node:assert/strict')
const { chromium } = require('playwright')
const path = require('node:path')
const { test } = require('node:test')

test('Cloud plan handles sign-in, hosted preview, Checkout return and portal on narrow screens', async t => {
  const browser = await chromium.launch(process.env.CI ? {} : { channel: 'chrome' })
  t.after(() => browser.close())
  const page = await browser.newPage({ viewport: { width: 360, height: 760 } })
  page.setDefaultTimeout(4000)
  const errors = []
  page.on('pageerror', error => errors.push(error.message))
  const profile = { actor: 'a'.repeat(64), email: 'learner@example.test', provider: 'github' }
  let state = null
  const redirects = []
  await page.route('**/*', route => {
    const request = route.request()
    const { pathname, hostname } = new URL(request.url())
    if (hostname !== 'hall.test') return route.fulfill({ contentType: 'text/html', body: 'Stripe fixture' })
    if (pathname === '/api/billing/status') return route.fulfill(state
      ? { json: { ...profile, ...state } } : { status: 401, json: { ok: false } })
    if (pathname.startsWith('/api/billing/')) {
      redirects.push({ pathname, payload: request.postDataJSON() })
      return route.fulfill({ json: { url: pathname.endsWith('portal')
        ? 'https://billing.stripe.com/p/session/example' : 'https://checkout.stripe.com/c/pay/example' } })
    }
    return route.fulfill({ path: path.join(__dirname, '../website/public', pathname === '/billing' ? 'billing.html' : pathname) })
  })
  const plan = 'https://hall.test/billing'
  const visible = id => page.locator('#' + id).waitFor({ state: 'visible' })
  await page.goto(plan)
  await visible('login')
  assert.equal(await page.locator('#login').getAttribute('href'), '/sign-in?next=%2Fbilling')
  state = { status: 'open', access: true }
  await page.reload()
  await visible('study')
  assert.equal(await page.locator('#checkout').isVisible(), false)
  state = { status: 'new', firstCharge: 1814400000 }
  await page.goto(plan + '?success=1')
  await visible('refresh')
  assert.equal(await page.locator('#study').isVisible(), false)
  await page.goto(plan)
  await visible('checkout')
  assert.match(await page.locator('#account').innerText(), /GitHub/)
  assert.match(await page.locator('#summary').innerText(), /7 days free, then \$11\.99 USD/)
  assert.match(await page.locator('#details').innerText(), /first charge/)
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true)
  await page.click('#checkout')
  await page.waitForURL('https://checkout.stripe.com/**')
  state = { status: 'trialing', access: true, manage: true, until: 1814400000 }
  await page.goto(plan + '?success=1')
  await visible('study')
  assert.equal(page.url(), plan)
  assert.match(await page.locator('#details').innerText(), /\$11\.99 USD monthly/)
  state = { status: 'ended', access: false, manage: true }
  await page.reload()
  await visible('checkout')
  assert.match(await page.locator('#summary').innerText(), /Restart for \$11\.99/)
  assert.equal(await page.locator('#study').isVisible(), false)
  state = { status: 'attention', access: false, manage: true }
  await page.reload()
  await visible('portal')
  assert.equal(await page.locator('#checkout').isVisible(), false)
  await page.click('#portal')
  await page.waitForURL('https://billing.stripe.com/**')
  assert.deepEqual(redirects, ['checkout','portal'].map(action => ({
    pathname: '/api/billing/' + action, payload: { actor: profile.actor },
  })))
  assert.deepEqual(errors, [])
})
