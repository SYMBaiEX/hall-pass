// Run after sh website/sync.sh, with Playwright and Chrome installed.
const { chromium } = require('playwright')
const path = require('node:path')
const { existsSync } = require('node:fs')
const { readFile } = require('node:fs/promises')
const assert = require('node:assert/strict')
const catalog = require('../website/.study/data/catalog.json')

;(async () => {
  const browser = await chromium.launch(process.env.CI ? {} : { channel: 'chrome' })
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' })
    page.setDefaultTimeout(4000)
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    // Exercise the actual no-WebGPU handoff. The native browser reader and the
    // shared workspace must consume the same actor-scoped practice history.
    await page.addInitScript(ids => {
      Object.defineProperty(navigator, 'gpu', {value: undefined})
      localStorage.setItem('hallpass.library.v1.local', JSON.stringify(ids))
    }, catalog.map(p => p.id))
    const profile = encodeURIComponent(JSON.stringify({displayName:'Taylor Lee', email:'local@example.test'}))
    await page.route('**/*', async route => {
      const url = new URL(route.request().url())
      if (url.host !== 'test.local') return route.abort()
      const file = url.pathname
      if (file.startsWith('/api/')) return route.fulfill({status:503, json:{}})
      if (file === '/auth/options') return route.fulfill({ json: {} })
      if (['/dashboard','/curriculum','/learn','/profile','/certificates'].includes(file)) {
        const template = file === '/dashboard' ? '/workspace' : file
        const html = await readFile('website/.study' + template + '.html', 'utf8')
        return route.fulfill({contentType:'text/html', body:html.replace('<body>',
          `<body data-hosted data-actor="local" data-provider="email" data-profile="${profile}">`)})
      }
      const asset = file + (path.extname(file) ? '' : '.html')
      for (const root of ['website/.study','website/public']) {
        if (existsSync(root + asset)) return route.fulfill({path:root + asset})
      }
      return route.fulfill({ status:404, body:'Missing fixture' })
    })
    const go = (route) => page.goto('https://test.local/' + route)
    const width = (w) => page.setViewportSize({ width: w, height: 900 })
    const fit = async (label) => {
      await page.evaluate(() => document.fonts.ready)
      assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), label)
    }
    const nav = page.locator('#hp-nav')
    const toggle = page.locator('#hp-toggle')
    const start = page.locator('.plate .btn-primary')
    const [one, two] = catalog[0].courses[0].chapters[0].lessons
    const journey = () => page.evaluate(async () => {
      const { catalog, practice } = window.HallPass
      return window.hpJourney(await catalog(), practice())
    })
    for (const [hash, expected] of [
      ['Guide/general/0/' + one.id, 'learn?id=' + one.id],
      ['Study%20plan/general/0/' + one.id, 'learn?id=' + one.id],
      ['Guide/general/bad/' + one.id, 'curriculum?path=general'],
      ['Dashboard/general/0/bad%20id', 'curriculum?path=general'],
      ['Dashboard/bad%20path/0/' + one.id, 'curriculum'],
    ]) {
      await go('dashboard#' + hash)
      await page.waitForURL('https://test.local/' + expected)
    }
    await go('dashboard')
    await page.waitForURL('**/curriculum')
    await start.waitFor()
    const week = await page.evaluate(() => {
      const state = {practiceDays:['2026-12-13','2026-12-14','2026-12-15','2026-12-17'],
        statuses: {a:{at:'2026-12-16T12:00:00'}, b:{at:'2026-12-19T12:00:00'}}}
      return [14,16,20].map(d => window.hpStudyWeek(state, new Date(2026,11,d)))
    })
    assert.deepEqual(week, [
      {todayIndex:0, week:[true,false,false,false,false,false,false], streak:2},
      {todayIndex:2, week:[true,true,true,false,false,false,false], streak:4},
      {todayIndex:6, week:[true,true,true,true,false,true,false], streak:1},
    ])
    const removed = await page.evaluate(() => {
      const lessons = ['a','b'].map(id => ({id, revision:'v1', xp:10}))
      const paths = lessons.map(lesson => ({courses:[{chapters:[{lessons:[lesson]}]}]}))
      const state = {completed:['a','b'], versions:{a:'v1', b:'v1'}, statuses:{
        a:{firstAt:'2026-12-14T12:00:00', at:'2026-12-16T12:00:00'},
        b:{at:'2026-12-15T12:00:00'},
      }}
      const now = new Date('2026-12-14T12:00:00')
      const access = window.hpAccess(paths, state)
      const available = window.hpAccess(paths.slice(0,1), state)
      const today = new Date('2026-12-17T12:00:00')
      const facts = window.hpRewardFacts(paths, state, today, access, available)
      // The current installation can have a revised lesson while the account
      // retains a historical completion from the previous edition.
      const revised = window.hpAccess(paths, {...state, versions:{a:'v1', b:'v0'}})
      const review = window.hpRewardFacts(paths, state, today, access, revised).reviewId
      return [window.hpDailyStars(state, now), window.hpStudyWeek(state, now).streak,
        facts.xp, facts.reviewId, review, window.hpCertificateDate(lessons, state, access, 'Taylor Lee')]
    })
    assert.deepEqual(removed, [1, 1, 20, 'a', 'a', Date.parse('2026-12-15T12:00:00')])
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
    const queue = await page.evaluate(() => {
      const state = {completed:[], statuses:{}, versions:{}, missed:{}}
      const retry = id => window.hpRememberRetry(state, id, 'v1', 100)
      const orders = [retry('a'), retry('b'), retry('a')]
      const pass = (day, ids) => {
        for (const id of ids) window.hpMarkPractice(state, id, 'checked', 'v1', new Date(2026, 11, day, 12))
      }
      pass(10, 'abcd')
      pass(11, 'a')
      pass(13, 'bcda')
      pass(14, 'a')
      return {orders, retries:state.retryOrder, dates:state.scheduleDates.a.dates}
    })
    assert.deepEqual(queue, {
      orders:[100,101,102], retries:{},
      dates:['2026-12-10','2026-12-11','2026-12-13','2026-12-14'],
    })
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
    assert(await start.evaluate(el => el.getBoundingClientRect().bottom <= innerHeight))
    const left = () => page.locator('main').evaluate(el => el.getBoundingClientRect().left)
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
    await page.waitForURL('https://test.local/curriculum')
    await start.waitFor()
    const first = await journey()
    assert.equal(first.suggestion.id, one.id)
    assert.equal(first.steps[0].id, one.id)
    await start.click()
    await page.waitForURL('**/learn?id=' + one.id)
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
    const earned = await journey()
    assert.equal(earned.stars, 1)
    assert.equal(earned.guide, 'Wisp')
    assert.equal(earned.rank, 1)
    assert.equal(earned.steps[0].id, null)
    assert.match(earned.steps[0].hint, /Today already counts/)
    assert.equal(earned.steps[1].id, two.id)
    assert.equal(earned.suggestion.id, two.id)
    assert.equal(earned.medals.length, 9)
    assert.equal(earned.medals[0].earned, 1)
    await start.click()
    await page.waitForURL('**/learn?id=' + two.id)
    await go('profile')
    await page.locator('.days .studied').waitFor()
    assert.equal(await page.locator('.days .studied').count(), 1)
    await width(320)
    await fit('weekly activity at 320')
    await width(1440)
    await go('curriculum')
    await start.waitFor()
    const stars = await page.evaluate(([a,b]) => {
      const state = JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1')))
      window.hpMarkPractice(state, a.id, 'checked', a.revision)
      const repeat = window.hpDailyStars(state)
      window.hpMarkPractice(state, b.id, 'checked', b.revision)
      const second = window.hpDailyStars(state)
      const tomorrow = new Date()
      tomorrow.setDate(tomorrow.getDate() + 1)
      return [repeat, second, window.hpDailyStars(state, tomorrow)]
    }, [one, two])
    assert.deepEqual(stars, [1, 2, 0])
    assert.equal(await page.locator('.lesson-link .checked').count(), 1)
    await page.evaluate(
      ([a, b]) => {
        const key = window.hpKey('hallpass.practice.v1')
        const p = JSON.parse(localStorage.getItem(key))
        p.versions[a.id] = 'old'
        p.missed = { [a.id]: 'old', [b.id]: b.revision }
        localStorage.setItem(key, JSON.stringify(p))
      },
      [one, two],
    )
    await page.reload()
    await start.waitFor()
    assert.equal(await page.locator('.lesson-link .checked').count(), 0)
    assert.equal((await journey()).stars, 0)
    assert.equal(await start.getAttribute('href'), '/learn?id=' + one.id)
    assert.equal(await page.locator('a.lesson-link[href="/learn?id=' + two.id + '"]').count(),0)
    assert.equal(await page.locator('.lesson-row .peek[aria-label^="Locked."]').first().getAttribute('href'), '/learn?id=' + one.id)
    await page.locator('#retry').click()
    await page.locator('.results .lesson-row').waitFor()
    assert.equal(await page.locator('.results .lesson-row').count(), 1)
    assert.equal(await page.locator('.results .lesson-row a').getAttribute('href'), '/learn?id=' + one.id)
    await page.locator('#rail a[data-slug=cs]').click()
    await page.waitForURL('**/curriculum?path=cs')
    await page.locator('details.course summary').first().click()
    await page.locator('details.course[open]').waitFor()
    await width(375)
    await toggle.click()
    assert(await page.locator('main').evaluate((el) => el.inert))
    await page.keyboard.press('Escape')
    assert(await toggle.evaluate((el) => el === document.activeElement))
    assert(!(await page.locator('main').evaluate((el) => el.inert)))
    for (const route of ['dashboard', 'curriculum', 'learn', 'desktop', 'certificates']) {
      await go(route)
      if (route === 'dashboard') await page.waitForURL('**/curriculum')
      await page.locator(route === 'desktop' ? '.mac-preview' : '#hp-context a').first().waitFor({state:'attached'})
      for (const w of [320, 375, 768, 900, 901, 1024, 1280, 1440, 1920]) {
        await width(w)
        await fit(route + ' at ' + w)
      }
    }
    await page.evaluate(l => {
      localStorage.setItem(window.hpKey('hallpass.practice.v1'), JSON.stringify({
        completed: [l.id], versions: {[l.id]:l.revision}, recalled: {[l.id]:l.revision},
        statuses: {[l.id]:{ at:'2020-01-01T12:00:00', status:'checked' }},
      }))
    }, one)
    await go('learn?id=' + one.id)
    await page.locator('[name=answer]').waitFor()
    await go('dashboard')
    await start.waitFor()
    await page.reload()
    await start.waitFor()
    const prior = await journey()
    assert.equal(prior.medals[8].count, 1)
    assert.equal(prior.quests[2].count, 0)
    assert.equal(prior.steps[2].id, one.id)
    assert.equal(prior.quests[0].count, 0)
    await page.evaluate(() => {
      const p = JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1')))
      localStorage.setItem(window.hpKey('hallpass.workspace.crew'), JSON.stringify({selected:'luma'}))
      delete p.recalled
      localStorage.setItem(window.hpKey('hallpass.practice.v1'), JSON.stringify(p))
      dispatchEvent(new Event('hp-cloud-change'))
    })
    const synced = await journey()
    assert.equal(synced.medals[8].count, 0)
    assert.equal(synced.guide, 'Luma')
    assert.match(synced.suggestion.hint, /all three quests/)
    assert.equal(synced.suggestion.id, prior.steps[2].id)
    assert.equal(synced.stars, 0)
    await page.locator('details.course summary').first().click()
    await page.locator('a.lesson-link[href="/learn?id=' + synced.suggestion.id + '"]').click()
    await page.locator('[name=answer]').fill('900')
    await page.locator('[name=answer]').press('Enter')
    await page.locator('#record').click()
    assert.match(await feedback.innerText(), /Quest complete · Second look/)
    assert.match(await suggestion.innerText(), /Luma · Let’s earn another star/)
    assert.equal(await suggestion.locator('a').getAttribute('href'), '/learn?id=' + two.id + '#task')
    const reviewed = await journey()
    assert.equal(reviewed.quests[2].count, 1)
    assert.equal(reviewed.steps[2].id, null)
    // A third distinct lesson earns the full set once, even after a reload.
    await page.evaluate(lessons => {
      const state = {completed:[], statuses:{}, versions:{}, missed:{}}
      for (const lesson of lessons) window.hpMarkPractice(state, lesson.id, 'checked', lesson.revision)
      localStorage.setItem(window.hpKey('hallpass.practice.v1'), JSON.stringify(state))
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
    console.log('GPUI fallback, shared progress, quests, review, navigation and responsive checks passed')
  } finally {
    await browser.close()
  }
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})
