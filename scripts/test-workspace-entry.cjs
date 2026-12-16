const { chromium } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const browser = await chromium.launch(process.env.CI ? {} : { channel: 'chrome' })
  try {
    const page = await browser.newPage()
    page.setDefaultTimeout(5000)
    let signedIn = false,
      callback
    await page.route('**/*', (route) => {
      const path = new URL(route.request().url()).pathname
      if (path === '/auth/options')
        return route.fulfill({
          json: { hosted: true, password: true, providers: ['google', 'github'], signedIn },
        })
      if (path === '/api/auth/sign-in/social') {
        callback = route.request().postDataJSON()
        return route.fulfill({ json: { url: callback.callbackURL } })
      }
      if (path === '/api/auth/sign-in/email' || path === '/api/auth/sign-up/email')
        return route.fulfill({ json: {} })
      if (path === '/pricing') return route.fulfill({ path: 'website/pricing.html' })
      if (['/workspace', '/learn', '/dashboard'].includes(path))
        return route.fulfill({ contentType: 'text/html', body: 'destination' })
      if (path === '/' || ['/access.js', '/landing.js', '/landing.css', '/base.css'].includes(path))
        return route.fulfill({ path: 'website' + (path === '/' ? '/index.html' : path) })
      return route.abort()
    })
    const origin = 'https://test.local'
    for (const provider of ['google', 'github', 'email', 'register']) {
      await page.goto(origin + '/?signin=1')
      if (provider === 'email' || provider === 'register') {
        await page.locator('#email').click()
        if (provider === 'register') await page.locator('#switch').click()
        await page.locator('#signin [name=name]').fill('local@example.test')
        await page.locator('#signin [name=password]').fill('local-test-only')
        await page.locator('#signin [type=submit]').click()
      } else {
        await page.locator('[data-provider=' + provider + ']').click()
        assert.equal(callback.provider, provider)
      }
      await page.waitForURL(origin + '/dashboard')
    }
    signedIn = true
    for (const path of ['/', '/pricing']) {
      await page.goto(origin + path)
      await page.locator('header').getByText('Dashboard', { exact: true }).click()
      await page.waitForURL(origin + '/dashboard')
    }
    await page.goto(origin + '/?signin=1')
    await page.waitForURL(origin + '/dashboard')
    for (const next of ['/learn?id=lesson', '/dashboard', '/workspace', '//example.org']) {
      await page.goto(origin + '/?signin=1&next=' + encodeURIComponent(next))
      await page.waitForURL(origin + (next.startsWith('//') ? '/dashboard' : next))
    }
    console.log('Hosted sign-in, registration, returning-user dashboard links and explicit destinations passed.')
  } finally {
    await browser.close()
  }
})()
