const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const fs = require('node:fs')

const markup = fs.readFileSync('website/components/demo.html', 'utf8')
const script = fs.readFileSync('website/orbit/drawing.js', 'utf8')
const style = fs.readFileSync('website/orbit/drawing.css', 'utf8')

async function check(browser, width, reducedMotion) {
  const page = await browser.newPage({ viewport: { width, height: 820 }, reducedMotion })
  const errors = []
  page.on('pageerror', error => errors.push(error.message))
  await page.route('https://drawing.test/**', route => {
    const pathname = new URL(route.request().url()).pathname
    return route.fulfill({
      contentType: 'text/html',
      body: `<!doctype html><html><head><meta charset="utf-8"><style>${style}
      [hidden] { display: none !important; }
      #demo { display: grid; }
      </style></head><body class="${pathname === '/' ? 'home' : ''}">
      ${markup}<script>window.PublicSite = {
        register(_, init) { init(new AbortController().signal) },
        reply() {}
      };</script><script>${script}</script></body></html>`
    })
  })
  const count = page.locator('#count')
  const turn = page.locator('#turn')
  const challenge = page.locator('#drawing-challenge')
  const start = page.locator('#drawing-challenge-start')
  const course = page.locator('#drawing-course')
  const draw = page.locator('#draw')
  await page.goto('https://drawing.test/sample-lesson')
  assert(await challenge.isHidden())
  await turn.fill('15')
  await draw.press('Enter')
  assert(await challenge.isVisible())
  assert.equal(await start.textContent(), 'Try 45 circles')
  await start.press('Enter')
  assert.equal(await count.inputValue(), '45')
  assert.equal(await turn.inputValue(), '7')
  assert(await turn.evaluate(input => input === document.activeElement))
  assert.equal(await page.locator('.drawing-curves path').count(), 45)
  assert(await course.isHidden())
  await count.fill('40')
  await turn.fill('9')
  assert.match(await page.locator('#feedback').textContent(), /40 × 9° = 360°.*needs 45 circles/)
  assert.match(await page.locator('#drawing-challenge-prompt').textContent(), /back to 45/)
  assert(await course.isHidden())
  assert(await page.locator('#continue').isHidden())
  await count.fill('45')
  await turn.fill('7')
  assert.match(await page.locator('#drawing-challenge-prompt').textContent(), /Change the turn angle/)
  await turn.press('ArrowUp')
  await draw.press('Enter')
  assert.match(await page.locator('#feedback').textContent(), /45 × 8° = 360°/)
  assert(await course.isVisible())
  assert.equal(await course.getAttribute('href'), '/paths#full-stack')
  assert(await page.locator('#continue').isHidden())
  await start.press('Enter')
  assert.equal(await count.inputValue(), '24')
  assert.equal(await turn.inputValue(), '15')
  await page.locator('[type="reset"]').press('Enter')
  await page.waitForFunction(() => document.querySelector('#drawing-challenge').hidden)
  assert.equal(await turn.inputValue(), '12')

  await page.goto('https://drawing.test/sample-lesson?circles=45&angle=8')
  assert.equal(await start.textContent(), 'Try 12 circles')
  await start.press('Enter')
  assert.equal(await count.inputValue(), '12')
  assert.equal(await turn.inputValue(), '25')
  await count.fill('')
  assert.match(await page.locator('#drawing-challenge-prompt').textContent(), /back to 12/)
  await count.fill('24')
  await turn.fill('15')
  assert.match(await page.locator('#feedback').textContent(), /24 × 15° = 360°.*needs 12 circles/)
  assert(await course.isHidden())
  await count.fill('12')
  await turn.fill('31')
  assert.match(await page.locator('#feedback').textContent(), /past a full turn/)
  await turn.fill('30')
  await draw.press('Enter')
  assert(await course.isVisible())

  await page.goto('https://drawing.test/')
  await turn.fill('15')
  assert(await challenge.isHidden())
  assert(await page.locator('#guide-pattern').isVisible())
  assert.deepEqual(errors, [])
  await page.close()
}

;(async () => {
  const browser = await chromium.launch()
  try {
    await check(browser, 1280, 'no-preference')
    await check(browser, 375, 'reduce')
    console.log('Drawing challenge checks passed')
  } finally {
    await browser.close()
  }
})().catch(error => {
  console.error(error)
  process.exitCode = 1
})
