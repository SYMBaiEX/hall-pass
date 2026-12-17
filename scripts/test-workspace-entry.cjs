const { chromium } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const browser = await chromium.launch(process.env.CI ? {} : { channel: 'chrome' })
  try {
    const page = await browser.newPage()
    page.setDefaultTimeout(5000)
    let signedIn = false
    await page.route('**/*', (route) => {
      const path = new URL(route.request().url()).pathname
      if (path === '/auth/options')
        return route.fulfill({
          json: { hosted: true, spacetime: true, signedIn },
        })
      if (path === '/api/auth/login') {
        const next = new URL(route.request().url()).searchParams.get('next')
        return route.fulfill({ contentType: 'text/html', body: '<script>location.replace(' + JSON.stringify(next) + ')</script>' })
      }
      if (path === '/pricing') return route.fulfill({ path: 'website/pricing.html' })
      if (['/workspace', '/lab', '/learn', '/dashboard'].includes(path))
        return route.fulfill({ contentType: 'text/html', body: 'destination' })
      if (path === '/' || ['/access.js', '/landing.js', '/landing.css', '/base.css'].includes(path))
        return route.fulfill({ path: 'website' + (path === '/' ? '/index.html' : path) })
      return route.abort()
    })
    const origin = 'https://test.local'
    for (const next of ['/learn?id=lesson', '/dashboard', '/workspace', '/lab', '//example.org']) {
      await page.goto(origin + '/?signin=1&next=' + encodeURIComponent(next))
      await page.waitForURL(origin + (next.startsWith('//') ? '/dashboard' : next))
    }
    await page.goto(origin + '/')
    await page.locator('header [data-signin]').click()
    await page.locator('#hosted-login').click()
    await page.waitForURL(origin + '/dashboard')
    signedIn = true
    for (const path of ['/', '/pricing']) {
      await page.goto(origin + path)
      await page.locator('header').getByText('Dashboard', { exact: true }).click()
      await page.waitForURL(origin + '/dashboard')
    }
    await page.goto(origin + '/?signin=1')
    await page.waitForURL(origin + '/dashboard')
    for (const next of ['/learn?id=lesson', '/dashboard', '/workspace', '/lab', '//example.org']) {
      await page.goto(origin + '/?signin=1&next=' + encodeURIComponent(next))
      await page.waitForURL(origin + (next.startsWith('//') ? '/dashboard' : next))
    }
    console.log('SpacetimeAuth sign-in, returning-user dashboard links and explicit destinations passed.')
  } finally {
    await browser.close()
  }
})()
