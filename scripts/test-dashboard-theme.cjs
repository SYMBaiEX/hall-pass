// After sh website/sync.sh, run node scripts/test-public-shell.cjs for the
// anonymous journey, then node scripts/test-dashboard-theme.cjs for WebGPU.
// HP_SHOTS optionally retains each frame alongside the reader-access shots.
const { test } = require('node:test')
const assert = require('node:assert/strict')
const { existsSync, readFileSync } = require('node:fs')
const { chromium } = require('playwright')

async function dashboard(browser) {
  const page = await browser.newPage({
    viewport: { width: 1400, height: 880 }, reducedMotion: 'reduce', serviceWorkers: 'block',
  })
  const origin = 'https://study.test'
  const actor = 'e'.repeat(64)
  const html = readFileSync('website/.study/workspace.html', 'utf8')
    .replace('<body>', `<body data-hosted data-actor="${actor}" data-provider="email">`)
  await page.route('**/*', route => {
    const url = new URL(route.request().url())
    if (url.origin !== origin) return route.abort()
    if (url.pathname === '/dashboard') return route.fulfill({ contentType: 'text/html', body: html })
    if (url.pathname.startsWith('/api/')) return route.fulfill({ status: 503, json: {} })
    for (const root of ['website/public', 'website/.study']) {
      const path = root + url.pathname
      if (existsSync(path)) return route.fulfill({ path })
    }
    return route.fulfill({ status: 404 })
  })
  await page.addInitScript(actor => {
    localStorage.setItem('hallpass.library.v1.' + actor, JSON.stringify(['org.hallpass.general']))
  }, actor)
  await page.goto(origin + '/dashboard')
  return page
}

// Keep accents, illustrations and text in the frame. Score each panel separately
// so an unchanged backdrop cannot hide a lesson or progress card in the wrong theme.
async function checkPanels(page, name, scheme) {
  await page.waitForURL(/#Dashboard\//)
  await page.locator('canvas:not(#workspace-guide)').waitFor()
  await page.locator('#workspace-loading').waitFor({ state: 'detached' })
  const frame = await page.screenshot({ path: process.env.HP_SHOTS && process.env.HP_SHOTS + '/' + name + '.png' })
  const scores = await page.evaluate(async ({ data, scheme }) => {
    const image = new Image()
    image.src = 'data:image/png;base64,' + data
    await image.decode()
    const ctx = new OffscreenCanvas(image.width, image.height).getContext('2d')
    ctx.drawImage(image, 0, 0)
    function sample(x, y, w, h) {
      const pixels = ctx.getImageData(x, y, w, h).data
      let matches = 0
      for (let i = 0; i < pixels.length; i += 4) {
        const r = pixels[i], g = pixels[i + 1], b = pixels[i + 2]
        const graphite = r >= 4 && r < 75 && Math.abs(r - g) <= 3 && Math.abs(r - b) <= 3
        const evergreen = g - r > 10 && b - r > 6
        if (scheme === 'grove' ? evergreen : graphite) matches++
      }
      return matches / (w * h)
    }
    return {
      sidebar: sample(15, 576, 177, 126),
      lesson: sample(280, 450, 720, 80),
      progress: sample(1072, 171, 275, 372),
      chapters: sample(980, 642, 235, 41),
      currentChapter: sample(280, 701, 329, 55),
    }
  }, { data: frame.toString('base64'), scheme })
  for (const [panel, score] of Object.entries(scores)) {
    assert(score > 0.8, `${name} ${panel}: ${Math.round(score * 100)}% matched ${scheme}`)
  }
}

test('changing themes repaints dashboard panels immediately and after reload', async t => {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  t.after(() => browser.close())
  const page = await dashboard(browser)
  await checkPanels(page, 'initial-default', 'default')
  for (const [scheme, x, y] of [['grove', 398, 568], ['default', 343, 455]]) {
    await page.mouse.click(1152, 32) // Settings
    await page.waitForURL(/#Settings\//)
    // GPUI publishes the route before the Settings hit targets are painted.
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    await page.mouse.click(x, y)
    await page.waitForFunction(expected => {
      const key = window.hpKey('hallpass.workspace.appearance')
      return JSON.parse(localStorage.getItem(key))?.scheme === expected
    }, scheme)
    await page.mouse.click(97, 132) // Home
    await checkPanels(page, 'selected-' + scheme, scheme)
    await page.reload()
    await checkPanels(page, 'reloaded-' + scheme, scheme)
  }
})
