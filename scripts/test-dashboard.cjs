// Run after sh website/sync.sh, with Playwright and Chrome installed.
const { chromium } = require('playwright')
const path = require('node:path')
const { existsSync } = require('node:fs')
const assert = require('node:assert/strict')
const catalog = require('../website/.study/data/catalog.json')

;(async () => {
  const browser = await chromium.launch(process.env.CI ? {} : { channel: 'chrome' })
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' })
    page.setDefaultTimeout(4000)
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    await page.route('**/*', (route) => {
      const url = new URL(route.request().url())
      if (url.host !== 'test.local') return route.abort()
      const file = url.pathname === '/' ? '/index.html' : url.pathname
      if (file === '/auth/options') return route.fulfill({ json: {} })
      if (path.extname(file) && !existsSync('website/.study' + file) && existsSync('website/public' + file)) {
        return route.fulfill({ path: 'website/public' + file })
      }
      return route.fulfill({ path: 'website/.study' + file + (path.extname(file) ? '' : '.html') })
    })
    const go = (route) => page.goto('https://test.local/' + route)
    const width = (w) => page.setViewportSize({ width: w, height: 900 })
    const fit = async (label) => {
      await page.evaluate(() => document.fonts.ready)
      assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), label)
    }
    const nav = page.locator('#hp-nav')
    const toggle = page.locator('#hp-toggle')
    const start = page.locator('.lesson-go a')
    const [one, two] = catalog[0].courses[0].chapters[0].lessons
    await go('')
    await start.waitFor()
    assert.equal(await start.getAttribute('href'), '/learn?id=' + one.id)
    assert(
      await page
        .locator('.outline-grid a')
        .last()
        .evaluate((el) => el.getBoundingClientRect().bottom <= innerHeight),
    )
    const left = () => page.locator('.lesson-panel').evaluate((el) => el.getBoundingClientRect().left)
    const before = await left()
    await toggle.click()
    assert((await left()) < before - 180)
    await page.reload()
    assert(await nav.evaluate((n) => n.inert))
    await page.keyboard.press('Control+k')
    await page.waitForSelector('#query:focus')
    await page.locator('#query').fill('arithmetic')
    await page.locator('.lesson-row').first().waitFor()
    await toggle.click()
    await nav.getByText('Dashboard').click()
    await start.click()
    await page.locator('[name=answer]').fill('900')
    await page.locator('[name=answer]').press('Enter')
    await page.locator('#record').click()
    await nav.getByText('Dashboard').click()
    await start.waitFor()
    assert.equal(await start.getAttribute('href'), '/learn?id=' + two.id)
    assert.equal(await page.locator('.days .studied').count(), 1)
    assert.equal(await page.locator('.daily-stars .lit').count(), 1)
    const stars = await page.evaluate(([a,b]) => {
      const state = JSON.parse(localStorage.getItem('hallpass.practice.v1'))
      window.hpMarkPractice(state, a.id, 'checked', a.revision)
      const repeat = window.hpDailyStars(state)
      window.hpMarkPractice(state, b.id, 'checked', b.revision)
      const second = window.hpDailyStars(state)
      const tomorrow = new Date()
      tomorrow.setDate(tomorrow.getDate() + 1)
      return [repeat, second, window.hpDailyStars(state, tomorrow)]
    }, [one, two])
    assert.deepEqual(stars, [1, 2, 0])
    assert.equal(await page.locator('.lesson-steps .finished').count(), 1)
    await page.evaluate(
      ([a, b]) => {
        const key = 'hallpass.practice.v1'
        const p = JSON.parse(localStorage.getItem(key))
        p.versions[a.id] = 'old'
        p.missed = { [a.id]: 'old', [b.id]: b.revision }
        localStorage.setItem(key, JSON.stringify(p))
      },
      [one, two],
    )
    await page.reload()
    await start.waitFor()
    assert.equal(await page.locator('.lesson-steps .finished').count(), 0)
    assert.equal(await page.locator('.daily-stars .lit').count(), 0)
    assert.equal(await start.getAttribute('href'), '/learn?id=' + one.id)
    assert.equal(await page.locator('.lesson-steps a[aria-disabled=true][href]').count(),0)
    await page.getByRole('button', { name: 'Review', exact: true }).click()
    assert.equal(await page.locator('.review-row').count(), 1)
    assert.equal(await page.locator('.review-row').getAttribute('href'), '/learn?id=' + one.id)
    await page.locator('#switch-path').selectOption('cs')
    await page.waitForURL('**/?path=cs')
    await page.getByRole('button', { name: 'Courses', exact: true }).click()
    await page.locator('.outline-grid a').first().click()
    await page.locator('details.course[open]').waitFor()
    await width(375)
    await toggle.click()
    assert(await page.locator('main').evaluate((el) => el.inert))
    await page.keyboard.press('Escape')
    assert(await toggle.evaluate((el) => el === document.activeElement))
    assert(!(await page.locator('main').evaluate((el) => el.inert)))
    for (const route of ['', 'curriculum', 'learn', 'desktop', 'certificates']) {
      await go(route)
      await page.locator(route === 'desktop' ? '.mac-preview' : '#hp-context a').first().waitFor()
      for (const w of [320, 375, 768, 900, 901, 1024, 1280, 1440, 1920]) {
        await width(w)
        await fit(route + ' at ' + w)
      }
    }
    assert.deepEqual(errors, [])
    console.log('Dashboard, resume, review, navigation and responsive checks passed')
  } finally {
    await browser.close()
  }
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})
