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
    const scenarios = require('../tests/fixtures/weekly-rewards.json')
    const actual = await page.evaluate(({passes, checkpoints}) => {
      const lessons = [...new Set(passes.map(([, id]) => id))].map(id => ({ id, revision: 'v1', xp: 10, kind: 'answer' }))
      const paths = [{ courses: [{ chapters: [{ lessons }] }] }]
      return checkpoints.map(([day]) => {
        const state = { completed: [], statuses: {}, versions: {} }
        for (const [when, id] of passes) {
          if (when > day) continue
          const at = when + 'T12:00:00'
          if (!state.completed.includes(id)) state.completed.push(id)
          state.versions[id] = 'v1'
          state.statuses[id] = { at, firstAt: state.statuses[id]?.firstAt || at }
        }
        const now = new Date(day + 'T12:00:00')
        const facts = window.hpRewardFacts(paths, state, now)
        return [day, facts.week, window.hpRewardRules.ranks.findLastIndex(r => r.goal <= facts.counts[0]),
          window.hpDailyStars(state, now), facts.counts]
      })
    }, scenarios)
    assert.deepEqual(actual, scenarios.checkpoints)
    const suggestions = await page.evaluate(() => {
      const paths = [{ courses: [{ chapters: [{ lessons: ['a','b'].map(id => ({ id, revision: 'v1', xp: 10 })) }] }] }]
      const state = { completed: ['a', 'b'], statuses: {
        a: { at: '2026-12-13T12:00:00' }, b: { at: '2026-12-15T12:00:00' },
      }, reviews: { '2026-12-19': { a: 'v1' } } }
      const pick = day => window.hpJourney(paths, state, undefined, new Date(day + 'T12:00:00')).steps[2].id
      const picks = [pick('2026-12-13'), pick('2026-12-19'), pick('2026-12-21')]
      state.versions = { a: 'old' }
      return [...picks, pick('2026-12-21')]
    })
    assert.deepEqual(suggestions, [null, null, 'b', null])
    const weekPlan = await page.evaluate(() => {
      const lessons = Array.from('abcdefg', id => ({id, revision:'v1', xp:10}))
      const paths = [{slug:'general', courses:[{chapters:[{lessons}]}]}]
      const state = {completed:[], statuses:{}, versions:{}, missed:{}}
      const date = d => new Date('2026-12-' + d + 'T12:00:00')
      const pass = (day, ids) => {
        for (const id of ids) window.hpMarkPractice(state, id, 'checked', 'v1', date(day))
      }
      const plan = day => {
        const {steps, suggestion} = window.hpJourney(paths, state, undefined, date(day))
        return [...steps.map(s => s.id), suggestion.id]
      }
      const rows = [plan(14)]
      pass(14, 'aa')
      rows.push(plan(14), plan(15))
      pass(15, 'bcd')
      rows.push(plan(15))
      pass(15, 'a')
      rows.push(plan(15))
      pass(16, 'ef')
      rows.push(plan(16), plan(21))
      return rows
    })
    assert.deepEqual(weekPlan, [
      ['a','a',null,'a'], [null,'b',null,'b'], ['b','b','a','a'],
      [null,null,'a','a'], [null,null,null,null], [null,null,null,null], ['g','g','a','a'],
    ])
    const review = await page.evaluate(() => {
      const ids = ['a','b','c','d']
      const state = { completed: [], statuses: {}, versions: {}, missed: {} }
      const paths = [{ courses: [{ chapters: [{ lessons: ids.map(id => ({ id, revision:'v1', xp:10 })) }] }] }]
      const now = new Date('2026-12-16T12:00:00')
      for (const date of [new Date('2026-12-13T12:00:00'), now]) {
        for (const id of ids) window.hpMarkPractice(state, id, 'checked', 'v1', date)
      }
      const after = window.hpRewardFacts(paths, state, now)
      const reversed = { ...state, practiceDays: ['2026-12-14','2026-02-30'],
        statuses: { a:{at:'2026-12-16T12:00:00'} }, reviews: { '2026-12-13': {a:'v1'} } }
      const late = window.hpRewardFacts(paths, reversed, now)
      return [state.reviews['2026-12-16'], window.hpDailyStars(state, now), after.counts[8],
        late.week, late.counts[7], late.counts[8]]
    })
    assert.deepEqual(review, [{a:'v1', b:'v1', c:'v1', d:'v1'}, 3, 4, [2, 1, 1], 3, 1])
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
    const rewards = page.getByRole('button', { name: 'Rewards', exact: true })
    const quest = i => page.locator('[data-quest="' + i + '"]')
    const guide = page.locator('[data-guide-next]')
    await rewards.click()
    assert.equal(await guide.locator('a').getAttribute('href'), '/learn?id=' + one.id + '#task')
    await quest(0).locator('a').click()
    await page.waitForURL('**/learn?id=' + one.id + '#task')
    const suggestion = page.locator('#result .guide-next')
    await page.locator('[name=answer]').fill('901')
    await page.locator('[name=answer]').press('Enter')
    await page.locator('#result .bad').waitFor()
    assert.equal(await suggestion.count(), 0)
    await page.locator('[name=answer]').fill('900')
    await page.locator('[name=answer]').press('Enter')
    await page.locator('#record').click()
    const feedback = page.locator('#result')
    assert.match(await feedback.innerText(), /Wisp reached Scout rank/)
    assert.match(await feedback.innerText(), /Scholar · Bronze medal/)
    assert.match(await suggestion.innerText(), /Wisp · Let’s earn another star/)
    assert((await suggestion.innerText()).includes(two.title))
    assert.equal(await suggestion.locator('a').getAttribute('href'), '/learn?id=' + two.id + '#task')
    assert.equal(await page.locator('#onward a').getAttribute('href'), '/learn?id=' + two.id)
    await page.reload()
    await page.locator('[name=answer]').fill('900')
    await page.locator('[name=answer]').press('Enter')
    await page.locator('#record').click()
    assert.doesNotMatch(await feedback.innerText(), /Scout rank|Bronze medal/)
    assert.equal(await suggestion.count(), 0)
    await nav.getByText('Dashboard').click()
    await start.waitFor()
    assert.equal(await start.getAttribute('href'), '/learn?id=' + two.id)
    assert.equal(await page.locator('.days .studied').count(), 1)
    assert.equal(await page.locator('.daily-stars .lit').count(), 1)
    await page.getByRole('button', { name: 'Rewards', exact: true }).click()
    await page.getByText('Wisp · Scout').waitFor()
    assert.equal(await quest(0).locator('a').count(), 0)
    assert.match(await quest(0).innerText(), /Today already counts/)
    assert.equal(await guide.locator('a').getAttribute('href'), '/learn?id=' + two.id + '#task')
    await quest(1).locator('a').click()
    await page.waitForURL('**/learn?id=' + two.id + '#task')
    await nav.getByText('Dashboard').click()
    await rewards.click()
    assert.equal(await page.locator('.medal-board details').count(), 9)
    await page.locator('.medal-board summary').first().click()
    await page.getByText('Bronze · 1 ✓ Earned').first().waitFor()
    await width(320)
    await fit('weekly quests at 320')
    await width(1440)
    await page.getByRole('button', { name: 'Chapters', exact: true }).click()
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
    await page.evaluate(l => {
      localStorage.setItem('hallpass.practice.v1', JSON.stringify({
        completed: [l.id], versions: {[l.id]:l.revision}, recalled: {[l.id]:l.revision},
        statuses: {[l.id]:{ at:'2020-01-01T12:00:00', status:'checked' }},
      }))
    }, one)
    await go('learn?id=' + one.id)
    await page.locator('[name=answer]').waitFor()
    await go('')
    await page.reload()
    await page.getByRole('button', { name: 'Rewards', exact: true }).click()
    await page.getByText('Recall · 1/5').waitFor()
    await page.getByText('Second look · 0/1').waitFor()
    const shortcut = page.locator('.quest-review')
    assert.equal(await shortcut.getAttribute('href'), '/learn?id=' + one.id + '#task')
    assert((await shortcut.innerText()).includes(one.title))
    await width(320)
    await fit('Second look review shortcut')
    await width(1440)
    await page.getByText('Show up · 0/3').waitFor()
    await page.evaluate(() => {
      const p = JSON.parse(localStorage.getItem('hallpass.practice.v1'))
      localStorage.setItem(window.hpKey('hallpass.workspace.crew'), JSON.stringify({selected:'luma'}))
      delete p.recalled
      localStorage.setItem('hallpass.practice.v1', JSON.stringify(p))
      dispatchEvent(new Event('hp-cloud-change'))
    })
    await page.getByText('Recall · 0/5').waitFor()
    assert.match(await guide.innerText(), /Next with Luma/)
    assert.match(await guide.innerText(), /all three quests/)
    assert.equal(await guide.locator('a').getAttribute('href'), await shortcut.getAttribute('href'))
    assert.equal(await page.locator('.daily-stars .lit').count(), 0)
    await shortcut.click()
    await page.locator('[name=answer]').fill('900')
    await page.locator('[name=answer]').press('Enter')
    await page.locator('#record').click()
    assert.match(await feedback.innerText(), /Quest complete · Second look/)
    assert.match(await suggestion.innerText(), /Luma · Let’s earn another star/)
    assert.equal(await suggestion.locator('a').getAttribute('href'), '/learn?id=' + two.id + '#task')
    await go('')
    await page.getByRole('button', { name: 'Rewards', exact: true }).click()
    await page.getByText('Second look · 1/1').waitFor()
    assert.equal(await shortcut.count(), 0)
    // A third distinct lesson earns the full set once, even after a reload.
    await page.evaluate(lessons => {
      const state = {completed:[], statuses:{}, versions:{}, missed:{}}
      for (const lesson of lessons) window.hpMarkPractice(state, lesson.id, 'checked', lesson.revision)
      localStorage.setItem('hallpass.practice.v1', JSON.stringify(state))
    }, catalog.slice(1, 3).map(path => path.courses[0].chapters[0].lessons[0]))
    for (const repeat of [false, true]) {
      await go('learn?id=' + one.id)
      await page.locator('[name=answer]').fill('900')
      await page.locator('[name=answer]').press('Enter')
      await page.locator('#record').click()
      const receipt = await feedback.innerText()
      if (repeat) {
        assert.match(receipt, /Daily stars · 3 of 3/)
        assert.doesNotMatch(receipt, /stars earned today|medal|Quest complete|rank/)
        assert.equal(await suggestion.count(), 0)
      } else {
        assert.match(receipt, /All 3 stars earned today!/)
        assert.match(await suggestion.innerText(), /Luma · You’ve earned today’s three stars/)
        assert.equal(await suggestion.locator('a').count(), 0)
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
