// Run after website/sync.sh. Use only the generated site, an empty browser
// profile and a synthetic signed-in actor. GPUI renders into a single canvas.
const { test } = require('node:test')
const assert = require('node:assert/strict')
const { readFile } = require('node:fs/promises')
const { chromium } = require('playwright')

const origin = 'https://study.test'
const output = process.env.HP_SHOTS || '.build/first-study'

async function colorCount(page, frame, area, correct = false) {
  return page.evaluate(async ({ data, area, correct }) => {
    const img = new Image()
    img.src = 'data:image/png;base64,' + data
    await img.decode()
    const context = new OffscreenCanvas(img.width, img.height).getContext('2d')
    context.drawImage(img, 0, 0)
    const rgba = context.getImageData(...area).data
    let count = 0
    for (let i = 0; i < rgba.length; i += 4) {
      const r = rgba[i], g = rgba[i + 1], b = rgba[i + 2]
      if (correct ? g > 150 && g - r > 35 && g - b > 40 : r > 150 && r - g > 35 && g - b > 35)
        count++
    }
    return count
  }, { data: frame.toString('base64'), area, correct })
}

// Count colored feedback text below the answers, excluding the illustration,
// hover effect and borders. A missed wrong-answer click must fail the test.
async function checkFeedback(page, frame, narrow, correct) {
  const area = narrow ? [60, correct ? 455 : 498, 295, 70] : [305, correct ? 385 : 418, 620, 30]
  const pixels = await colorCount(page, frame, area, correct)
  assert(pixels > 100, 'Missing ' + (correct ? 'success' : 'retry') + ' feedback')
}

test('only submitted lessons count after exploring first examples on desktop and phone', async t => {
  const html = await readFile('website/.study/workspace.html', 'utf8')
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  t.after(() => browser.close())
  for (const viewport of [{ width: 1400, height: 880 }, { width: 390, height: 844 }]) {
    await explore(browser, html, viewport)
  }
})

async function explore(browser, html, viewport) {
  const page = await browser.newPage({ viewport, serviceWorkers: 'block' })
  const narrow = viewport.width === 390
  page.setDefaultTimeout(12000)
  const errors = [], lessons = []
  page.on('pageerror', error => errors.push(error.message))
  await page.route('**/*', route => {
    const { origin: host, pathname } = new URL(route.request().url())
    if (host !== origin) return route.abort()
    if (pathname.startsWith('/api/')) return route.fulfill({ status: 503, json: {} })
    if (pathname === '/dashboard') return route.fulfill({
      contentType: 'text/html',
      body: html.replace('<body>', '<body data-actor="local" data-hosted>'),
    })
    if (pathname.startsWith('/data/lessons/')) lessons.push(pathname)
    const root = /^\/(gpui|orbit|runtime)\//.test(pathname) ? 'website/public' : 'website/.study'
    return route.fulfill({ path: root + pathname })
  })
  const shot = name => page.screenshot({ path: output + '/' + (narrow ? 'narrow-' : '') + name + '.png' })
  const click = async (x, y) => {
    await page.mouse.click(x, y)
    await page.waitForTimeout(350)
  }
  const state = () => page.evaluate(() => ({
    installed: [...window.hpLibrary.installedIds()],
    practice: localStorage.getItem(window.hpKey('hallpass.practice.v1')),
  }))
  try {
    await page.goto(origin + '/dashboard')
    await page.waitForURL('**/dashboard#Marketplace//0/')
    await page.locator('canvas:not(#workspace-guide)').waitFor()
    await page.waitForTimeout(1400)
    const fresh = await shot('fresh')
    assert.deepEqual(await state(), { installed: [], practice: null })
    const tank = [1060, 165, 220, 305]
    let level
    if (narrow) {
      await click(102, 151) // AI
      await shot('ai')
    } else {
      await click(437, 193)
      await shot('coding')
      await click(518, 193)
      await shot('logic')
      await click(304, 193) // Math
      // Count the amber water over the whole vessel so vertical recentering
      // of the illustration doesn't look like a change in the liquid level.
      level = await colorCount(page, fresh, tank)
      for (let minute = 1; minute <= 3; minute++) {
        await click(349, 361)
        const frame = await shot(minute === 3 ? 'pump' : 'pump-' + minute)
        const remaining = await colorCount(page, frame, tank)
        assert(remaining > 100 && remaining < level, 'Pump should lower the water each minute')
        level = remaining
      }
    }
    await click(...(narrow ? [96, 434] : [311, 391])) // save report / 2 litres
    await checkFeedback(page, await shot('wrong'), narrow, false)
    assert.deepEqual(await state(), { installed: [], practice: null })
    await click(...(narrow ? [131, 475] : [395, 391])) // change predictions / 3 litres
    const right = await shot('right')
    await checkFeedback(page, right, narrow, true)
    if (!narrow) assert(await colorCount(page, right, tank) > level, 'Refill should raise the water')
    assert.deepEqual(await state(), { installed: [], practice: null })
    assert.deepEqual(lessons, [])
    const path = narrow ? 'org.hallpass.ai' : 'org.hallpass.general'
    const [lesson, next] = narrow
      ? ['ml-first-what-makes-a-system-learn', 'ml-first-build-one-training-row']
      : ['ge01-arithmetic-with-meaning', 'ge01-units-and-conversions']
    const destination = narrow ? [107, 705] : [515, 496]
    await click(...destination)
    await shot('installed')
    assert.deepEqual(await state(), { installed: [path], practice: null })
    assert.deepEqual(lessons, [])
    await click(...destination)
    await page.waitForURL('**/' + lesson)
    await shot('open')
    assert.deepEqual(lessons, ['/data/lessons/' + lesson + '.json'])
    if (narrow) {
      await click(143, 78) // Exercise
      await shot('exercise')
      await click(121, 250) // choose a cutoff from last year's storms
      await click(87, 466)
    } else {
      await click(791, 202)
      await page.keyboard.type('900')
      await click(774, 261)
    }
    await shot('checked')
    const checked = JSON.parse((await state()).practice)
    assert(checked.drafts[lesson].text)
    assert.deepEqual(checked.completed || [], [])
    await click(...(narrow ? [219, 467] : [914, 259])) // Submit practice
    await shot('submitted')
    const recorded = JSON.parse((await state()).practice)
    assert.deepEqual(recorded.completed, [lesson])
    assert.equal(recorded.statuses[lesson].status, 'checked')
    await click(...(narrow ? [110, 565] : [1295, 329])) // Next lesson
    await page.waitForURL('**/' + next)
    await shot('next')
    assert.deepEqual(lessons, [lesson, next].map(id => '/data/lessons/' + id + '.json'))
    assert.deepEqual(JSON.parse((await state()).practice).completed, [lesson])
    assert.deepEqual(errors, [])
  } catch (error) {
    await shot('failure')
    console.error(page.url(), errors)
    throw error
  } finally {
    await page.close()
  }
}
