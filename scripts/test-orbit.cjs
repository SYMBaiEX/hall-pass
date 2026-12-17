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
  const hero = page.locator('.bubble video')
  const movie = page.locator('#guides video')
  const playing = (locator) =>
    locator.evaluate(async (video) => {
      const start = video.currentTime
      for (let i = 0; i < 80; i++) {
        if (video.error) throw new Error(video.error.message)
        if (video.currentTime > start + 0.1 && video.videoWidth > 0) return true
        await new Promise((resolve) => setTimeout(resolve, 80))
      }
      return false
    })
  assert(!requests.has('/films/companions.mp4'), 'defer videos until visible')
  if (mode === 'reduced') {
    assert(!requests.has('/films/wisp-motion.mp4'))
    assert(await hero.evaluate((v) => v.paused))
  } else {
    assert(await playing(hero), 'Wisp should move')
    await page.locator('#motion').click()
    const position = await hero.evaluate((v) => v.currentTime)
    await page.waitForTimeout(250)
    assert.equal(await hero.evaluate((v) => v.currentTime), position)
    await page.locator('#motion').click()
    assert(await playing(hero), 'Wisp should resume')
  }
  const toggle = page.locator('.nav-toggle')
  if (width <= 920) await toggle.click()
  const product = page.locator('.nav-set button').first()
  if (width > 920) await product.hover()
  else await product.click()
  await page.locator('#menu-Product').waitFor()
  await page.keyboard.press('Escape')
  assert.equal(await product.getAttribute('aria-expanded'), 'false')
  await page.keyboard.press('ArrowDown')
  assert.equal(await page.evaluate(() => document.activeElement.getAttribute('href')), '/#practice')
  await page.keyboard.press('Escape')
  if (width <= 920) await page.keyboard.press('Escape')
  await page.locator('.subjects-index a[href="#quantum"]').click()
  await page.locator('#quantum[open]').waitFor()
  await page.locator('#guides .stage').evaluate((el) => el.scrollIntoView({ block: 'start' }))
  for (const key of ['companions', 'guide-emotions', 'guide-chat']) {
    const tab = page.locator('[data-film="' + key + '"]')
    await tab.click()
    assert.equal(await movie.getAttribute('src'), '/films/' + key + '.mp4')
    if (mode === 'reduced') {
      assert(await movie.evaluate((v) => v.paused))
      await movie.evaluate((v) => v.play())
    }
    assert(await playing(movie), key + ' should play')
  }
  assert(await hero.evaluate((v) => v.paused))
  assert.equal(await page.locator('.subjects details').count(), 8)
  for (const shot of ['home', 'code', 'market', 'awards', 'guide-recommendation', 'web-gpui']) {
    const tab = page.locator(`[data-shot="${shot}"]`)
    await tab.click()
    assert.equal(await tab.getAttribute('aria-pressed'), 'true')
    const preview = page.locator('#practice .screenshot img')
    assert.equal(await preview.getAttribute('src'), '/showcase/' + shot + '.png')
    await preview.evaluate((img) => img.decode())
  }
  assert(await movie.evaluate((v) => v.paused))
  await page.keyboard.press('ArrowRight')
  assert.equal(await page.locator('#tour [aria-pressed=true]').getAttribute('data-shot'), 'code')
  await page.locator('.hero a[href="#demo"]').click()
  if (mode === 'live') await page.locator('#lunar canvas').waitFor()
  else {
    assert.equal(await page.locator('.orbit canvas').count(), 0)
    assert.equal(requests.has('/orbit/renderer.js'), mode !== 'reduced')
    assert(!requests.has('/orbit/day.webp'))
  }
  await page.locator('#count').fill('20')
  await page.locator('.result button').click()
  await page.locator('#continue').waitFor()
  await page.locator('.install-help summary').click()
  await page.locator('.install-demo img').evaluate((image) => image.decode())
  const play = page.locator('.install-play')
  await play.click()
  if (mode === 'reduced') {
    assert.equal(await page.locator('.install-target').evaluate((el) => getComputedStyle(el).opacity), '1')
    assert.equal(await page.locator('.install-copy').evaluate((el) => el.getAnimations().length), 0)
  } else {
    await play.click()
    assert.equal(await page.locator('.install-copy').evaluate((el) => el.getAnimations().length), 1)
  }
  assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth))
  await page.locator('.install-help summary').click()
  await page.locator('.launch').evaluate((el) => el.scrollIntoView())
  if (mode === 'live') await page.locator('#horizon canvas').waitFor()
  assert.equal(await page.locator('.orbit canvas').count(), mode === 'live' ? 1 : 0)
  assert.equal(await page.locator('header .signin-link').getAttribute('href'), '/sign-in')
  for (const selector of ['.launch [data-request]', '.hero [data-request]', 'footer [data-request]']) {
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
