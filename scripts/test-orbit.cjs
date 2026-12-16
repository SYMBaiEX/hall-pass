// Run after sh website/sync.sh. The homepage must work without the GPUI runtime.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')

async function checkLanding(browser, width, mode) {
  const page = await browser.newPage({
    viewport: { width, height: 850 },
    reducedMotion: mode === 'reduced' ? 'reduce' : 'no-preference',
  })
  page.setDefaultTimeout(10000)
  const errors = []
  const requests = new Set()
  page.on('pageerror', (e) => errors.push(e.message))
  await page.route('https://test.local/**', (route) => {
    const path = new URL(route.request().url()).pathname
    requests.add(path)
    if (path === '/auth/options') {
      return route.fulfill({ json: { providers: ['github', 'google'], hosted: true, password: true } })
    }
    return route.fulfill({ path: 'website/public' + (path === '/' ? '/index.html' : path) })
  })
  if (mode === 'no-webgl') {
    await page.addInitScript(() => {
      const getContext = HTMLCanvasElement.prototype.getContext
      HTMLCanvasElement.prototype.getContext = function (kind, ...args) {
        return kind === 'webgl2' ? null : getContext.call(this, kind, ...args)
      }
    })
  }
  await page.goto('https://test.local/')
  for (const mark of ['header .brand img', 'footer .brand img', 'dialog .seal']) {
    await page.locator(mark).evaluate((image) => image.decode())
  }
  assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth))
  if (mode === 'live') {
    await page.locator('#sky canvas').waitFor()
    // This patch is entirely on the planet, away from animated UI elements.
    const frame = () => page.screenshot({ clip: { x: 1080, y: 390, width: 145, height: 110 } })
    const moving = await frame()
    await page.waitForTimeout(350)
    assert(!moving.equals(await frame()), 'Earth should rotate')
    await page.locator('#motion').click()
    const paused = await frame()
    await page.waitForTimeout(350)
    assert(paused.equals(await frame()), 'Pause should freeze the current frame')
    await page.locator('#motion').click()
  } else {
    assert(requests.has('/orbit/vertical.webp'))
    assert.equal(await page.locator('.orbit canvas').count(), 0)
    assert.equal(requests.has('/orbit/renderer.js'), mode !== 'reduced')
    assert(!requests.has('/orbit/day.webp'))
  }

  await page.locator('.hero a[href="#demo"]').click()
  if (mode === 'live') await page.locator('#lunar canvas').waitFor()
  await page.locator('#count').fill('20')
  await page.locator('.result button').click()
  await page.locator('#continue').waitFor()
  await page.locator('.launch').evaluate((el) => el.scrollIntoView())
  if (mode === 'live') await page.locator('#horizon canvas').waitFor()
  assert.equal(await page.locator('.orbit canvas').count(), mode === 'live' ? 1 : 0)
  for (const selector of ['.launch [data-request]', 'header [data-signin]']) {
    await page.locator(selector).click()
    await page.locator('dialog[open]').waitFor()
    await page.keyboard.press('Escape')
  }
  assert(![...requests].some((path) => path.startsWith('/gpui/') || path.startsWith('/data/')))
  assert.deepEqual(errors, [])
  console.log(width, mode, 'passed')
  await page.close()
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  try {
    await checkLanding(browser, 1440, 'live')
    await checkLanding(browser, 390, 'no-webgl')
    await checkLanding(browser, 320, 'reduced')
  } finally {
    await browser.close()
  }
})()
