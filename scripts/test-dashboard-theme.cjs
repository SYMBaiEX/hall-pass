// After sh website/sync.sh, run node scripts/test-public-shell.cjs for the
// anonymous journey, then node scripts/test-dashboard-theme.cjs for WebGPU.
// HP_SHOTS optionally retains each frame alongside the reader-access shots.
const { test } = require('node:test')
const assert = require('node:assert/strict')
const { existsSync, readFileSync } = require('node:fs')
const { chromium } = require('playwright')

async function dashboard(browser, viewport = { width: 1400, height: 880 }) {
  const page = await browser.newPage({
    viewport, reducedMotion: 'reduce', serviceWorkers: 'block',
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
    // Seed once so a reload cannot silently reinstall a lost library.
    if (sessionStorage.getItem('seeded')) return
    localStorage.setItem('hallpass.library.v1.' + actor, JSON.stringify(['org.hallpass.general']))
    sessionStorage.setItem('seeded', 'yes')
  }, actor)
  page.setDefaultTimeout(12000)
  await page.goto(origin + '/dashboard')
  return page
}

// GPUI publishes a route before the corresponding canvas targets are painted.
async function painted(page) {
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
}

async function home(page) {
  await page.waitForURL(/#Dashboard\/general\/0\/$/)
  await page.locator('canvas:not(#workspace-guide)').waitFor()
  await page.locator('#workspace-loading').waitFor({ state: 'detached' })
  await painted(page)
  assert.deepEqual(await page.evaluate(() => [...window.hpLibrary.installedIds()]), ['org.hallpass.general'])
}

// Keep accents, illustrations and text in the frame. Score each panel separately
// so an unchanged backdrop cannot hide a lesson or progress card in the wrong theme.
async function checkPanels(page, name, scheme) {
  await home(page)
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
    await painted(page)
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

for (const { width, height, start, shortcuts } of [
  { width: 390, height: 844, start: [110, 392], shortcuts: [[173, 'Study plan']] },
  { width: 1400, height: 880, start: [350, 363], shortcuts: [
    [843, 'Study plan'], [943, 'Profile'], [1058, 'Achievements'], [1176, 'Practice'],
  ] },
]) {
  test(`new learner can use the study bar and open the first lesson at ${width}px`, async t => {
    const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
    t.after(() => browser.close())
    const page = await dashboard(browser, { width, height })
    await home(page)
    const shot = async name => {
      if (process.env.HP_SHOTS) await page.screenshot({ path: process.env.HP_SHOTS + '/' + width + '-' + name + '.png' })
    }
    await shot('home')
    // The study bar is painted on one canvas, 44px high at both sizes.
    for (const [x, label] of shortcuts) {
      await page.mouse.click(x, height - 22)
      await page.waitForURL(url => url.hash.startsWith('#' + encodeURIComponent(label) + '/'))
      await painted(page)
      await page.goBack()
      await home(page)
    }
    if (width === 1400) {
      await page.mouse.click(1275, 235) // Set goal
      await page.waitForURL(/#Settings\//)
      await painted(page)
      await shot('set-goal')
      await page.goBack()
      await home(page)
    }
    const lesson = 'ge01-arithmetic-with-meaning'
    const [response] = await Promise.all([
      page.waitForResponse(r => new URL(r.url()).pathname === '/data/lessons/' + lesson + '.json'),
      page.mouse.click(...start),
    ])
    assert.equal((await response.json()).id, lesson)
    await page.waitForURL('**/dashboard#Dashboard/general/0/' + lesson)
    await painted(page)
    await shot('lesson')
  })
}

test('compact Paths clears an empty search once with Enter or Space', async t => {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  t.after(() => browser.close())
  const page = await dashboard(browser, { width: 390, height: 844 })
  const shot = async name => {
    if (process.env.HP_SHOTS) await page.screenshot({ path: process.env.HP_SHOTS + '/paths-clear-' + name + '.png' })
  }
  await home(page)
  await page.mouse.click(41, 31) // Open the compact navigation drawer.
  await painted(page)
  await page.mouse.click(80, 160) // Learning paths
  await page.waitForURL(/#Paths\//)
  await painted(page)
  const route = page.url()
  // The installed path's artwork sits here. The no-match panel covers the
  // same region with its plain background. Focus rings lie elsewhere.
  const artwork = () => page.screenshot({ clip: { x: 275, y: 175, width: 80, height: 39 } })
  // All courses inherits keyboard focus after the empty state disappears.
  // Its outline must leave the transparent link's label readable.
  const linkText = () => page.screenshot({ clip: { x: 285, y: 126, width: 80, height: 18 } })
  const difference = async (before, after) => page.evaluate(async ([a, b]) => {
    const pixels = async data => {
      const image = new Image()
      image.src = 'data:image/png;base64,' + data
      await image.decode()
      const ctx = new OffscreenCanvas(image.width, image.height).getContext('2d')
      ctx.drawImage(image, 0, 0)
      return ctx.getImageData(0, 0, image.width, image.height).data
    }
    const [first, second] = await Promise.all([pixels(a), pixels(b)])
    let changed = 0
    for (let i = 0; i < first.length; i += 4) {
      if ([0, 1, 2].some(c => Math.abs(first[i + c] - second[i + c]) > 8)) changed++
    }
    return changed / (first.length / 4)
  }, [before.toString('base64'), after.toString('base64')])
  const collection = await artwork()
  const unfocused = await linkText()
  for (const key of ['Enter', 'Space']) {
    await page.mouse.click(90, 133) // Search library
    await page.keyboard.type('qqq-no-matching-lesson')
    await painted(page)
    const empty = await artwork()
    assert((await difference(collection, empty)) > 0.1, 'Search should hide the installed path')
    await page.keyboard.press('Tab') // Matching courses
    await painted(page)
    await page.keyboard.press('Tab') // Clear search
    await painted(page)
    await shot(key + '-focused')
    // A repeated keydown must neither activate the focused control nor move
    // its focus to another button. The release clears exactly once.
    for (let i = 0; i < 2; i++) {
      await page.keyboard.down(key)
      await painted(page)
      assert.equal(page.url(), route, key + ' down should stay on Paths')
      assert((await difference(empty, await artwork())) < 0.05, key + ' down should retain the empty search')
    }
    await shot(key + '-held')
    await page.keyboard.up(key)
    await painted(page)
    assert.equal(page.url(), route, key + ' up should stay on Paths')
    const cleared = await artwork()
    assert((await difference(collection, cleared)) < 0.05, key + ' up should restore the installed path')
    assert((await difference(unfocused, await linkText())) < 0.4, 'Focus must not paint over All courses')
    await shot(key + '-cleared')
  }
})

test('work in another subject leaves the fresh Home action and destination intact', async t => {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  t.after(() => browser.close())
  const page = await dashboard(browser)
  await home(page)
  // These controls are painted on the same GPUI canvas. Compare only the
  // action text, excluding the moving artwork and any activity on the right.
  const action = () => page.screenshot({ clip: { x: 327, y: 351, width: 99, height: 23 } })
  const fresh = await action()
  const previous = 'ml-first-what-makes-a-system-learn'
  await page.evaluate(previous => {
    const save = (key, value) => localStorage.setItem(window.hpKey(key), JSON.stringify(value))
    save('hallpass.library.v1', ['org.hallpass.general', 'org.hallpass.ai'])
    save('hallpass.practice.v1', { last: previous, completed: [previous] })
    localStorage.setItem(window.hpKey('hallpass.workspace.path'), 'general')
    history.replaceState(null, '', '/dashboard')
  }, previous)
  await page.reload()
  await page.waitForURL(/#Dashboard\/general\/0\/$/)
  await page.locator('#workspace-loading').waitFor({ state: 'detached' })
  await painted(page)
  assert.equal(await page.evaluate(() => window.hpLibrary.installedIds().size), 2)
  assert.ok(fresh.equals(await action()), 'Activity elsewhere should not change Start learning')
  if (process.env.HP_SHOTS) await page.screenshot({path: process.env.HP_SHOTS + '/fresh-after-switch.png'})
  await page.mouse.click(350, 363)
  await page.waitForURL('**/dashboard#Dashboard/general/0/ge01-arithmetic-with-meaning')
  assert.deepEqual(await page.evaluate(() => JSON.parse(
    localStorage.getItem(window.hpKey('hallpass.practice.v1'))).completed), [previous])
})

test('only a correct submission counts toward a persistent weekly goal, including with rewards hidden', async t => {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  t.after(() => browser.close())
  const page = await dashboard(browser)
  const lesson = 'ge01-arithmetic-with-meaning'
  const shot = async name => {
    if (process.env.HP_SHOTS) await page.screenshot({ path: process.env.HP_SHOTS + '/study-goal-' + name + '.png' })
  }
  const progress = () => page.evaluate(id => {
    const stored = key => JSON.parse(localStorage.getItem(window.hpKey(key))) || {}
    const state = stored('hallpass.practice.v1')
    const week = window.hpStudyWeek(state)
    return {
      goal: stored('hallpass.desk.v1').plan?.goal,
      rewards: stored('hallpass.workspace.appearance').rewards,
      completed: state.completed?.includes(id) || false,
      missed: Boolean(state.missed?.[id]),
      streak: week.streak,
      days: week.week.filter(Boolean).length,
      stars: window.hpDailyStars(state),
    }
  }, lesson)

  await home(page)
  await page.mouse.click(1275, 235) // Set goal
  await page.waitForURL(/#Settings\//)
  await painted(page)
  await page.mouse.click(729, 256) // 5 days
  await page.waitForFunction(() =>
    JSON.parse(localStorage.getItem(window.hpKey('hallpass.desk.v1')))?.plan?.goal === 5)
  await page.goBack()
  await home(page)
  await page.reload()
  await home(page)
  assert.equal((await progress()).goal, 5)
  await shot('five-days-reloaded')
  const action = () => page.screenshot({ clip: { x: 327, y: 351, width: 99, height: 23 } })
  const firstAction = await action()

  // Check an incorrect answer and choose Retry later. The wrong answer is
  // retained for practice, but it cannot be submitted for completion credit.
  await Promise.all([
    page.waitForResponse(r => new URL(r.url()).pathname === '/data/lessons/' + lesson + '.json'),
    page.mouse.click(350, 363),
  ])
  await page.waitForURL('**/dashboard#Dashboard/general/0/' + lesson)
  await painted(page)
  await page.mouse.click(791, 202)
  await page.keyboard.type('901')
  await page.waitForFunction(id =>
    JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1')))?.drafts?.[id]?.text === '901', lesson)
  await page.mouse.click(774, 261) // Check answer
  await painted(page)
  await shot('wrong-answer')
  await page.mouse.click(850, 501) // Retry later
  await page.waitForFunction(id => Boolean(
    JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1')))?.missed?.[id]), lesson)
  await page.goto('https://study.test/dashboard')
  await home(page)
  await page.reload()
  await home(page)
  const wrong = await progress()
  assert.equal(wrong.goal, 5)
  assert.equal(wrong.missed, true)
  assert.equal(wrong.completed, false)
  assert.equal(wrong.days, 0)
  assert.equal(wrong.streak, 0)
  assert.equal(wrong.stars, 0)
  await shot('wrong-reloaded')
  assert.ok(!firstAction.equals(await action()), 'A pending retry must replace Start learning')

  // Reopen the saved exercise, correct it, and Submit.
  await Promise.all([
    page.waitForResponse(r => new URL(r.url()).pathname === '/data/lessons/' + lesson + '.json'),
    page.mouse.click(350, 363),
  ])
  await page.waitForURL('**/dashboard#Dashboard/general/0/' + lesson)
  await painted(page)
  await page.mouse.click(791, 202) // Focus the saved answer 901.
  await painted(page)
  // Both browser keyboard conventions must replace the entire saved answer.
  await page.keyboard.press('Control+a')
  await page.keyboard.type('902')
  await page.waitForFunction(id =>
    JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1')))?.drafts?.[id]?.text === '902', lesson)
  await page.keyboard.press('Meta+a')
  await page.keyboard.type('900')
  await shot('selection')
  await page.waitForFunction(id =>
    JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1')))?.drafts?.[id]?.text === '900', lesson)
  await page.mouse.click(774, 261) // Check answer
  await painted(page)
  await shot('correct-answer')
  await page.mouse.click(914, 259) // Submit
  await page.waitForFunction(id =>
    JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1')))?.completed?.includes(id), lesson)
  await page.goto('https://study.test/dashboard')
  await home(page)
  await page.reload()
  await home(page)
  const correct = await progress()
  assert.equal(correct.goal, 5)
  assert.equal(correct.completed, true)
  assert.equal(correct.missed, false)
  assert.equal(correct.days, 1)
  assert.equal(correct.streak, 1)
  assert.equal(correct.stars, 1)
  await shot('correct-reloaded')

  // Hide the dashboard's streak and rewards. This preference must survive a
  // reload without resetting practice, and Profile must remain reachable.
  await page.mouse.click(1152, 32) // Settings
  await page.waitForURL(/#Settings\//)
  await painted(page)
  await shot('settings-tabs')
  await page.mouse.click(1048, 334) // Dashboard
  await painted(page)
  await page.mouse.click(1333, 647) // Streak and rewards
  await page.waitForFunction(() =>
    JSON.parse(localStorage.getItem(window.hpKey('hallpass.workspace.appearance')))?.rewards === false)
  await page.mouse.click(85, 134) // Home
  await home(page)
  await page.reload()
  await home(page)
  assert.deepEqual(await progress(), { ...correct, rewards: false })
  await shot('rewards-hidden-reloaded')
  await page.mouse.click(1355, 32) // Profile avatar
  await page.waitForURL(/#Profile\//)
  await painted(page)
  await shot('profile')
})
