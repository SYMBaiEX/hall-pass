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
    let activity
    const fixtures = {}
    for (const file of await fs.readdir('website/.study/data/lessons')) {
      const { exercise } = JSON.parse(await fs.readFile('website/.study/data/lessons/' + file))
      fixtures[exercise.kind] = exercise
    }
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
      if (path.startsWith('/runtime/')) return route.fulfill({ path: 'website/public' + path })
      if (activity && path.startsWith('/data/lessons/')) {
        const lesson = JSON.parse(await fs.readFile('website/.study' + path))
        return route.fulfill({ json: { ...lesson, exercise: fixtures[activity] } })
      }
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
    for (activity of ['js', 'portfolio', 'rate']) {
      await page.waitForTimeout(500)
      await page.mouse.click(130, 320)
      await page.waitForTimeout(600)
      await page.mouse.wheel(0, 6000)
      await page.waitForTimeout(650)
      await page.mouse.click(330, 719)
      await page.locator('#activity').waitFor({ timeout: 3000 })
      if (activity === 'rate') {
        await page.locator('#controls input').press('End')
        await page.locator('#run').click()
        assert.equal(await page.locator('#submit').isVisible(), false)
        for (let i = 0; i < 5; i++) await page.locator('#controls input').press('ArrowLeft')
      } else {
        await page.locator('#draft').fill(fixtures[activity].solution)
      }
      await page.locator('#run').click()
      if (activity === 'portfolio') {
        assert.equal(await page.locator('#submit').isVisible(), false)
        for (const mark of await page.locator('#review input').all()) await mark.check()
      }
      await page.locator('#submit').click({ timeout: 5000 })
      await page.mouse.move(330, 600)
      await page.mouse.wheel(0, 2400)
      await page.waitForTimeout(500)
      await page.mouse.click(330, 719)
      await page.waitForFunction(
        (status) =>
          JSON.parse(localStorage.getItem('hallpass.practice.v1.local')).statuses[
            'ge01-arithmetic-with-meaning'
          ].status === status,
        activity === 'portfolio' ? 'self-reviewed' : 'checked',
        { timeout: 3000 },
      )
      console.log('Completed', activity)
      await page.mouse.click(73, 33)
    }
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
