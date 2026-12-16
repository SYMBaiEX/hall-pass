const { chromium } = require('playwright')
const fs = require('node:fs/promises')
const assert = require('node:assert/strict')
;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 850 } })
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    page.on('console', (m) => console.log(m.text().slice(0, 280)))
    await page.route('**/*', async (route) => {
      const path = new URL(route.request().url()).pathname
      if (path === '/workspace')
        return route.fulfill({
          contentType: 'text/html',
          body: (await fs.readFile('website/workspace.html', 'utf8')).replace(
            '<body>',
            '<body data-actor="local" data-hosted>',
          ),
        })
      if (path.startsWith('/data/')) return route.fulfill({ path: 'website/.study' + path })
      if (path === '/learn') return route.fulfill({ body: 'lesson' })
      return route.fulfill({ path: 'website' + path })
    })
    await page.goto('https://test.local/workspace')
    await page.locator('canvas').waitFor()
    await page.waitForTimeout(1300)
    await page.mouse.click(130, 320)
    await page.waitForTimeout(600)
    await page.mouse.wheel(0, 2400)
    await page.waitForTimeout(650)
    await page.mouse.click(330, 719)
    await page.locator('#answer').fill('900', { timeout: 3000 })
    await page.getByText('Check answer').click()
    await page.mouse.wheel(0, 1800)
    await page.waitForTimeout(500)
    await page.mouse.click(330, 719)
    await page.waitForFunction(
      () =>
        JSON.parse(localStorage.getItem('hallpass.practice.v1.local'))?.completed.includes(
          'ge01-arithmetic-with-meaning',
        ),
      null,
      { timeout: 3000 },
    )
    await page.mouse.click(73, 33)
    await page.setViewportSize({ width: 390, height: 844 })
    await page.waitForTimeout(600)
    await page.screenshot({ path: '.build/workspace.png' })
    assert.deepEqual(errors, [])
    console.log(
      'GPUI opened a lesson, checked an answer, recorded progress and returned to the mobile course list.',
    )
    assert.equal(await page.locator('canvas').count(), 1)
  } finally {
    await browser.close()
  }
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})
