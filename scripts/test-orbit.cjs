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
    const file = path === '/' ? '/index.html' : path.includes('.') ? path : path + '.html'
    return route.fulfill({ path: 'website/public' + file })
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
  const hero = page.locator('#guides video')
  const movie = page.locator('#films video')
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
    assert(!requests.has('/films/guides/wisp.mp4'))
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
  assert(!requests.has('/films/guides/kip.mp4'))
  for (const name of ['kip', 'luma', 'byte', 'puff', 'sol', 'wisp']) {
    const guide = page.locator('[data-guide="' + name + '"]')
    await guide.click()
    assert.equal(await guide.getAttribute('aria-pressed'), 'true')
    assert.equal(
      await hero.getAttribute(mode === 'reduced' ? 'data-src' : 'src'),
      '/films/guides/' + name + '.mp4',
    )
    assert.equal(await hero.getAttribute('poster'), '/films/guides/' + name + '.jpg')
    if (mode === 'reduced') {
      assert(!requests.has('/films/guides/' + name + '.mp4'))
      assert(await hero.evaluate((v) => v.paused))
    } else assert(await playing(hero), name + ' should move')
  }
  await page.keyboard.press('ArrowLeft')
  assert.equal(await page.locator('[data-guide][aria-pressed=true]').getAttribute('data-guide'), 'sol')
  for (const start of [3, 6, 0]) {
    await page.locator('[data-cue="' + start + '"]').click()
    await page.waitForFunction((offset) => {
      const v = document.querySelector('#guides video')
      return !v.paused && v.readyState >= 2 && v.currentTime >= offset && v.currentTime < offset + 2
    }, start)
    assert(await playing(hero))
  }
  if (mode === 'reduced') {
    await page.waitForFunction(() => document.querySelector('#guides video').paused)
    assert(await hero.evaluate((v) => Math.abs(v.currentTime - 3) < 0.4))
  }
  const toggle = page.locator('.nav-toggle')
  if (width <= 920) await toggle.click()
  const learn = page.locator('.nav-set button').first()
  if (width > 920) await learn.hover()
  else await learn.click()
  await page.locator('#menu-Learn').waitFor()
  await page.keyboard.press('Escape')
  assert.equal(await learn.getAttribute('aria-expanded'), 'false')
  await page.keyboard.press('ArrowDown')
  assert.equal(await page.evaluate(() => document.activeElement.getAttribute('href')), '/study-desk')
  await page.keyboard.press('Escape')
  if (width <= 920) await page.keyboard.press('Escape')
  await page.evaluate(() => (location.hash = 'quantum'))
  await page.locator('#quantum[open]').waitFor()
  await page.locator('#films .stage').evaluate((el) => el.scrollIntoView({ block: 'start' }))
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
  await page.locator('#demo').evaluate((el) => el.scrollIntoView({ block: 'center' }))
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
  await page.locator('.hero a[href="/sample-lesson"]').click()
  await page.waitForURL('**/sample-lesson')
  await page.locator('#count').fill('20')
  await page.locator('.result button').click()
  await page.locator('#continue').waitFor()
  if (width <= 920) await toggle.click()
  await page.locator('header a[href="/companions"]').click()
  await page.waitForURL('**/companions')
  await page.locator('[data-guide="luma"]').click()
  await page.locator('.character').click()
  assert(await playing(hero))
  assert.equal(await hero.getAttribute('src'), '/films/guides/luma.mp4')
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
