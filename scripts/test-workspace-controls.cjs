const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const root = 'website/.study/data/lessons/'
const lessons = fs.readdirSync(root).map((f) => JSON.parse(fs.readFileSync(root + f)))
;(async () => {
  const browser = await chromium.launch({ channel: 'chrome' })
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 } })
    page.setDefaultTimeout(10000)
    await page.route('**/*', (route) => {
      const path = new URL(route.request().url()).pathname
      return route.fulfill({
        path:
          'website/' +
          (path === '/'
            ? 'workspace.html'
            : path.startsWith('/data')
              ? '.study' + path
              : path.startsWith('/runtime')
                ? 'public' + path
                : path),
      })
    })
    await page.goto('https://test.local/')
    await page.waitForFunction(() => window.hpPractice)
    const kinds = new Set()
    for (const lesson of lessons) {
      const { kind, solution } = lesson.exercise
      if (['pick', 'answer', 'order'].includes(kind) || kinds.has(kind)) continue
      kinds.add(kind)
      await page.evaluate((lesson) => {
        window.finished = window.hpPractice(JSON.stringify(lesson))
      }, lesson)
      const dialog = page.locator('#activity')
      await dialog.waitFor()
      const button = (name) => dialog.getByRole('button', { name, exact: true }).click()
      if (['pair', 'circuit', 'utxo', 'locks'].includes(kind)) {
        for (const token of solution.split(/[ +]/)) await button(token)
      } else if (kind === 'tlv') await button('7 · 08')
      else if (['line', 'votes', 'rate', 'pods'].includes(kind)) {
        const sliders = await dialog.locator('input[type=range]').all()
        for (const [i, value] of solution.split(',').entries()) {
          const slider = sliders[i]
          const steps = Math.round(
            (Number(value) - Number(await slider.getAttribute('min'))) /
              Number(await slider.getAttribute('step')),
          )
          await slider.press('Home')
          for (let n = 0; n < steps; n++) await slider.press('ArrowRight')
        }
      } else {
        await dialog.locator('#draft').fill(solution)
        await button('Close')
        assert.equal(await page.evaluate(() => window.finished), false)
        await page.evaluate((lesson) => {
          window.finished = window.hpPractice(JSON.stringify(lesson))
        }, lesson)
        assert.equal(await dialog.locator('#draft').inputValue(), solution)
      }
      await dialog.locator('#run').click()
      if (kind === 'portfolio') {
        assert.equal(await dialog.locator('#submit').isVisible(), false)
        for (const mark of await dialog.locator('#review input').all()) await mark.check()
      }
      await dialog.locator('#submit').waitFor()
      assert.equal(await dialog.evaluate((el) => el.scrollWidth - el.clientWidth), 0, kind)
      await dialog.locator('#submit').click()
      assert.equal(await page.evaluate(() => window.finished), true)
      console.log(kind, 'passed')
    }
    assert.equal(kinds.size, 17)
  } finally {
    await browser.close()
  }
})()
