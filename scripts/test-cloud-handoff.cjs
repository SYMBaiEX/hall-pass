// macOS only. Uses a temporary browser, the loopback test IdP and an empty
// development Keychain slot. No credentials are transferred between clients.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const { promisify } = require('node:util')
const execFile = promisify(require('node:child_process').execFile)
const origin = 'http://127.0.0.1:' + (process.env.HP_TEST_ALT_PORT === '1' ? 17402 : 7402)

;(async () => {
  assert.equal(process.platform, 'darwin')
  const provider = await fetch('http://127.0.0.1:7411/.well-known/openid-configuration')
  assert.equal((await provider.json()).issuer, 'http://127.0.0.1:7411')
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  try {
    const context = await browser.newContext()
    const page = await context.newPage()
    await page.goto(origin + '/api/auth/login?next=/curriculum')
    await page.locator('[data-install="org.hallpass.general"]').click()
    await page.goto(origin + '/dashboard')
    await page.waitForFunction(() => typeof window.hpSyncNow === 'function')
    const me = await context.request.post(origin + '/api/me', { data: {}, headers: { origin } })
    const identity = await me.json()
    assert.equal(identity.email, 'local-test-user@hallpasslabs.test')
    assert.equal(identity.provider, 'oidc')
    const sync = () => page.evaluate(() => window.hpSyncNow())
    assert(await sync())
    const goal = () => page.evaluate(() =>
      JSON.parse(localStorage.getItem(window.hpKey('hallpass.desk.v1')) || '{}').plan?.goal)
    const change = value => page.evaluate(value => {
      const key = window.hpKey('hallpass.desk.v1')
      const state = JSON.parse(localStorage.getItem(key) || '{}')
      state.plan = { ...state.plan, goal: value }
      localStorage.setItem(key, JSON.stringify(state))
    }, value)
    await change(5)
    assert(await sync())
    await context.setOffline(true)
    await change(3)
    assert.equal(await sync(), false)
    assert.equal(await goal(), 3)
    // Revoke through a separate API request while this page is disconnected.
    const revoke = await context.request.post(origin + '/api/auth/sign-out', {
      data:{actor:identity.actor}, headers:{origin},
    })
    assert(revoke.ok())
    await context.setOffline(false)
    assert.equal(await sync(), false)
    assert.equal(await goal(), 3)
    const resume = page.locator('#hp-resume [data-resume]')
    await resume.waitFor()
    const target = new URL(await resume.getAttribute('href'), origin)
    assert.equal(target.searchParams.get('resume'), identity.actor)
    assert.equal(target.searchParams.get('method'), 'oidc')
    // The local IdP always approves. Supply its documented cancellation
    // response once, then retry through the actual approval page.
    const started = await context.request.get(target.href, { maxRedirects:0 })
    const approval = new URL(started.headers().location)
    assert.equal(approval.origin, 'http://127.0.0.1:7411')
    assert.equal(approval.pathname, '/authorize')
    const cancelled = new URL(approval.searchParams.get('redirect_uri'))
    assert.equal(cancelled.href, origin + '/api/auth/callback')
    cancelled.searchParams.set('state', approval.searchParams.get('state'))
    cancelled.searchParams.set('error', 'access_denied')
    const login = await context.newPage()
    await login.goto(cancelled.href)
    await login.locator('#return-notice').filter({hasText:'Sign-in cancelled'}).waitFor()
    const retry = login.locator('#oidc')
    const intent = new URL(await retry.getAttribute('href'), origin)
    assert.equal(intent.searchParams.get('resume'), identity.actor)
    assert.equal(intent.searchParams.get('method'), identity.provider)
    assert.equal(await sync(), false)
    assert.equal(await goal(), 3)
    await retry.press('Enter')
    await login.waitForURL(url => url.origin === origin && url.pathname === '/dashboard')
    await login.close()
    await page.bringToFront()
    assert(await sync())
    await execFile('cargo', ['test','--release','--locked','--offline','--test','cloud_portability',
      'browser_and_native_session','--','--ignored','--exact'], {
      env: { ...process.env, HP_ORIGIN: origin, HP_TEST_OFFLINE_HANDOFF: '1' },
      timeout: 180000,
    })
    assert(await sync())
    assert.equal(await goal(), 4)
    const logout = await context.request.post(origin + '/api/auth/sign-out', {data:{}, headers:{origin}})
    assert(logout.ok())
    console.log('Chrome offline edit, consent cancellation and reauthentication → SpacetimeDB → Mac Keychain reauthentication and SQLite replay → Chrome passed')
  } finally {
    await browser.close()
  }
})().catch(error => { console.error(error); process.exitCode = 1 })
