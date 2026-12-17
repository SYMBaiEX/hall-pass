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
      return route.fulfill({ json: { spacetime: true, hosted: true, signedIn: false } })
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
  for (const mark of ['header .mast img', 'footer .brand img', 'dialog .seal']) {
    await page.locator(mark).evaluate((image) => image.decode())
  }
  assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth))
  if (mode === 'live') {
    await page.locator('#sky canvas').waitFor()
    // This patch is entirely on the planet, away from animated UI elements.
    const frame = () => page.screenshot({ clip: { x: 460, y: 695, width: 145, height: 110 } })
    const moving = await frame()
    await page.waitForTimeout(350)
    assert(!moving.equals(await frame()), 'Earth should rotate')
    await page.locator('#motion').click()
    const paused = await frame()
    await page.waitForTimeout(350)
    assert(paused.equals(await frame()), 'Pause should freeze the current frame')
    await page.locator('#motion').click()
  } else {
    assert(requests.has('/orbit/sunrise.webp'))
    assert.equal(await page.locator('.orbit canvas').count(), 0)
    assert.equal(requests.has('/orbit/renderer.js'), mode !== 'reduced')
    assert(!requests.has('/orbit/day.webp'))
  }

  assert.equal(await page.locator('.subjects details').count(), 8)
  for (const shot of ['code', 'guide-recommendation', 'web-gpui']) {
    const tab = page.locator(`[data-shot="${shot}"]`)
    await tab.click()
    assert.equal(await tab.getAttribute('aria-pressed'), 'true')
    const preview = page.locator('#practice .screenshot img')
    assert.equal(await preview.getAttribute('src'), '/showcase/' + shot + '.png')
    await preview.evaluate((img) => img.decode())
  }
  await page.locator('.hero a[href="#demo"]').click()
  if (mode === 'live') await page.locator('#lunar canvas').waitFor()
  await page.locator('#count').fill('20')
  await page.locator('.result button').click()
  await page.locator('#continue').waitFor()
  await page.locator('.install-help summary').click()
  await page.locator('.install-demo img').evaluate(image => image.decode())
  const play = page.locator('.install-play')
  await play.click()
  if (mode === 'reduced') {
    assert.equal(await page.locator('.install-target').evaluate(el => getComputedStyle(el).opacity), '1')
    assert.equal(await page.locator('.install-copy').evaluate(el => el.getAnimations().length), 0)
  } else {
    await play.click()
    assert.equal(await page.locator('.install-copy').evaluate(el => el.getAnimations().length), 1)
  }
  assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth))
  await page.locator('.install-help summary').click()
  await page.locator('.launch').evaluate((el) => el.scrollIntoView())
  if (mode === 'live') await page.locator('#horizon canvas').waitFor()
  assert.equal(await page.locator('.orbit canvas').count(), mode === 'live' ? 1 : 0)
  assert.equal(await page.locator('header .signin-link').getAttribute('href'), '/sign-in')
  for (const selector of ['.launch [data-request]', '.hero [data-request]']) {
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
