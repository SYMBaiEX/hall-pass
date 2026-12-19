// Run after sh website/sync.sh. Use HP_BROWSER=chrome for installed Google Chrome.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const origin = 'https://test.local'

async function check(browser, width) {
  const mobile = width < 500
  const page = await browser.newPage({
    viewport: { width, height: 740 },
    isMobile: mobile,
    reducedMotion: 'reduce',
  })
  const press = key => page.keyboard.press(key)
  const focused = async selector => assert.equal(
    await page.evaluate(s => document.activeElement.matches(s), selector), true, width + ' focus ' + selector,
  )
  page.setDefaultTimeout(5000)
  await page.route('**/*', route => {
    const url = new URL(route.request().url())
    if (url.origin !== origin) return route.abort()
    if (url.pathname === '/auth/options') return route.fulfill({ json: { signedIn: false } })
    const file = 'website/public' + url.pathname + (url.pathname.includes('.') ? '' : '.html')
    if (!fs.existsSync(file)) return route.fulfill({ status: 404, body: '' })
    return route.fulfill({ path: file })
  })
  await page.goto(origin + '/sample-lesson')
  await page.evaluate(() => document.fonts.ready)
  await press('Tab')
  await focused('.hp-skip')
  await press('Enter')
  await focused('main h1')
  await press('Tab')
  await focused('#console [type=reset]')
  for (const field of ['count', 'turn']) {
    const input = page.locator('#' + field)
    for (const limit of ['min', 'max']) {
      const bound = Number(await input.getAttribute(limit))
      await input.fill(String(bound + (limit === 'min' ? 1 : -1)))
      await press(limit === 'min' ? 'Shift+Tab' : 'Tab')
      await focused('button[aria-controls="' + field + '"]')
      await press('Enter')
      assert.equal(await input.inputValue(), String(bound))
      await focused('#' + field)
    }
  }
  await page.locator('#console [type=reset]').press('Enter')
  await page.locator('#turn').fill('15')
  await page.locator('#draw').press('Enter')
  await page.locator('#continue').waitFor()
  assert.match(await page.locator('#feedback').innerText(), /360°/)
  assert.equal(await page.locator('.drawing-curves [stroke-dasharray]').count(), 0)
  if (mobile) {
    // Chrome applies mobile text scaling independently of viewport width.
    await page.addStyleTag({content: 'html { -webkit-text-size-adjust: 200% }'})
    await page.locator('#turn').evaluate(el => el.scrollIntoView({block: 'center'}))
    await page.waitForFunction(() => {
      const box = selector => document.querySelector(selector).getBoundingClientRect()
      return box('.directory').top >= box('.topbar').bottom
    })
    assert(await page.evaluate(() => {
      const box = selector => document.querySelector(selector).getBoundingClientRect()
      const code = document.querySelector('.drawing-code')
      return parseFloat(getComputedStyle(code).fontSize) >= 24 &&
        box('.mast').right < box('.signin-link').left &&
        code.scrollWidth <= code.clientWidth &&
        document.documentElement.scrollWidth <= innerWidth
    }), width + ' enlarged text')
    await page.locator('.nav-toggle').press('Enter')
  }
  await page.locator('.nav-set button').first().press('ArrowDown')
  await focused('.drop a')
  await press('Escape')
  await focused('.nav-set button')
  if (mobile) {
    await press('Escape')
    await focused('.nav-toggle')
  }
  const footer = page.locator('.site-end')
  const stops = footer.locator('a, button')
  assert(await footer.evaluate(el =>
    [...el.querySelectorAll('.foot-deck, .foot-grid, .foot-line, nav, a, button')].every(item =>
      item.scrollWidth <= item.clientWidth && item.getBoundingClientRect().right <= innerWidth
    )
  ), width + ' footer overflow')
  await stops.first().focus()
  const total = await stops.count()
  for (let i = 0; i < total; i++) {
    if (i) await press('Tab')
    assert(await stops.nth(i).evaluate(el => {
      const rect = el.getBoundingClientRect()
      const header = document.querySelector('.topbar').getBoundingClientRect()
      return el === document.activeElement && rect.left >= 6 && rect.right <= innerWidth - 6 &&
        rect.top >= header.bottom + 6 && rect.bottom <= innerHeight - 6
    }), width + ' footer Tab stop ' + i)
  }
  await footer.locator('.to-top').press('Enter')
  await focused('.topbar .mast')
  await page.close()
  console.log('Public sample and keyboard navigation passed at ' + width)
}

;(async () => {
  const browser = await chromium.launch({channel: process.env.HP_BROWSER})
  try {
    for (const width of [320, 390, 1366]) await check(browser, width)
  } finally {
    await browser.close()
  }
})()
