// Run after website/sync.sh. Use only the generated site, an empty browser
// profile and a synthetic signed-in actor. GPUI renders into a single canvas.
const { test } = require('node:test')
const assert = require('node:assert/strict')
const { readFile, mkdir } = require('node:fs/promises')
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

// Compare rendered feedback in a bounded region instead of exact image
// equality, which is sensitive to antialiasing and unrelated animation.
async function changedPixels(page, before, after, area) {
  return page.evaluate(async ({frames, area}) => {
    const pixels = async data => {
      const img = new Image()
      img.src = 'data:image/png;base64,' + data
      await img.decode()
      const ctx = new OffscreenCanvas(img.width, img.height).getContext('2d')
      ctx.drawImage(img, 0, 0)
      return ctx.getImageData(...area).data
    }
    const [first, second] = await Promise.all(frames.map(pixels))
    let count = 0
    for (let i = 0; i < first.length; i += 4) {
      if ([0, 1, 2].some(channel => Math.abs(first[i + channel] - second[i + channel]) > 20)) count++
    }
    return count
  }, {frames:[before, after].map(frame => frame.toString('base64')), area})
}

// Count colored feedback text below the answers, excluding the illustration,
// hover effect and borders. A missed wrong-answer click must fail the test.
async function checkFeedback(page, frame, narrow, correct) {
  const area = narrow ? [50, 445, 310, 145] : [295, 365, 670, 145]
  const pixels = await colorCount(page, frame, area, correct)
  assert(pixels > 100, 'Missing ' + (correct ? 'success' : 'retry') + ' feedback')
}

test('only submitted lessons count after exploring first examples on desktop and phone', async t => {
  await mkdir(output, {recursive:true})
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
    assert.deepEqual(await state(), { installed: [], practice: null })
    if (!narrow) {
      const originalLevel = await colorCount(page, right, tank)
      assert(originalLevel > level, 'Refill should raise the water')
      // The question, controls and illustration all live in one canvas.
      // Use real pointer input and compare the visible tank, rather than
      // requiring pixel-identical screenshots or inspecting internal state.
      await click(325, 562) // Try a twist
      const twistStart = await shot('twist-start')
      await click(312, 392) // 7 litres
      const twistWrong = await shot('twist-wrong')
      const wrongLevel = await colorCount(page, twistWrong, tank)
      assert(wrongLevel > originalLevel * 1.2, 'The twist prediction must raise the water')
      await checkFeedback(page, twistWrong, false, false)
      assert.deepEqual(await state(), { installed: [], practice: null })
      assert.deepEqual(lessons, [])
      await click(467, 392) // 5 litres
      const twistRight = await shot('twist-right')
      await checkFeedback(page, twistRight, false, true)
      assert.deepEqual(await state(), { installed: [], practice: null })
      assert.deepEqual(lessons, [])
      const rightLevel = await colorCount(page, twistRight, tank)
      assert(rightLevel > originalLevel * 1.1 && rightLevel < wrongLevel,
        'The corrected prediction must show five litres, between the earlier levels')
      await click(350, 562) // Back to example
      const returned = await shot('twist-return')
      const returnedLevel = await colorCount(page, returned, tank)
      assert(Math.abs(returnedLevel - originalLevel) < originalLevel * 0.2,
        'Returning to the first example must restore its original water level')
      await click(325, 562) // Reopen the twist
      const reopened = await shot('twist-reopened')
      assert(Math.abs(await colorCount(page, reopened, tank) - rightLevel) < rightLevel * 0.2,
        'The twist must retain its answer when reopened')
      assert(await colorCount(page, twistStart, tank) > 100, 'The twist must begin with a visible tank')
      await click(350, 562) // Back to the install/open path
    }
    assert.deepEqual(await state(), { installed: [], practice: null })
    assert.deepEqual(lessons, [])
    const path = narrow ? 'org.hallpass.ai' : 'org.hallpass.general'
    const [lesson, next] = narrow
      ? ['ml-first-what-makes-a-system-learn', 'ml-first-build-one-training-row']
      : ['ge01-arithmetic-with-meaning', 'ge01-units-and-conversions']
    const destination = narrow ? [109, 646] : [525, 511]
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
      const exercise = await shot('exercise')
      const practice = async () => JSON.parse((await state()).practice || '{}')
      const progress = snapshot => ({
        completed: snapshot.completed || [],
        statuses: snapshot.statuses || {},
        missed: snapshot.missed || {},
        practiceDays: snapshot.practiceDays || [],
        scheduleDates: snapshot.scheduleDates || {},
        reviews: snapshot.reviews || {},
      })
      const initialProgress = progress(await practice())
      await click(150, 337) // B · Ringing the bell with a fixed cutoff
      const wrong = await shot('exercise-wrong')
      const wrongPractice = await practice()
      assert(wrongPractice.drafts?.[lesson]?.text, 'The wrong choice remains a local draft')
      assert.deepEqual(progress(wrongPractice), initialProgress, 'A private retry must not record progress')
      const feedback = [20, 490, 350, 270]
      assert(await changedPixels(page, exercise, wrong, feedback) > 500,
        'The wrong choice must immediately render feedback below the answers')
      await click(121, 250) // A · Choosing a cutoff using last year's labeled storms
      const correct = await shot('exercise-correct')
      const correctPractice = await practice()
      assert(correctPractice.drafts?.[lesson]?.text, 'The corrected choice remains a local draft')
      assert.notEqual(correctPractice.drafts[lesson].text, wrongPractice.drafts[lesson].text)
      assert.deepEqual(progress(correctPractice), initialProgress, 'A private correct answer must not record progress')
      assert(await colorCount(page, correct, feedback, true) > 100,
        'The corrected choice must immediately render green feedback')
      assert(await changedPixels(page, wrong, correct, feedback) > 500,
        'Correcting the choice must replace its feedback')
      // Neither choice invokes Check answer. The shared submit below is
      // the only action allowed to create progress.
    } else {
      await click(791, 202)
      await page.keyboard.type('900')
      await click(774, 261)
    }
    await shot('checked')
    const checked = JSON.parse((await state()).practice)
    assert(checked.drafts[lesson].text)
    assert.deepEqual(checked.completed || [], [])
    await click(...(narrow ? [90, 467] : [914, 259])) // Submit practice
    await shot('submitted')
    const recorded = JSON.parse((await state()).practice)
    assert.deepEqual(recorded.completed, [lesson])
    assert.equal(recorded.statuses[lesson].status, 'checked')
    if (!narrow) {
      await click(773, 440) // Try a twist in the recorded lesson result
      await shot('recorded-twist')
      await click(866, 540) // 900 litres: the original result, now wrong
      await shot('recorded-twist-retry')
      assert.deepEqual(JSON.parse((await state()).practice), recorded)
      await click(768, 540) // 855 litres: correct after the extra minute
      const answered = await shot('recorded-twist-answer')
      assert(await colorCount(page, answered, [720, 565, 650, 65], true) > 100,
        'Correct follow-up should show its green explanation')
      assert.deepEqual(JSON.parse((await state()).practice), recorded,
        'The optional follow-up must not record a second submission or edit the saved answer')
    }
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
