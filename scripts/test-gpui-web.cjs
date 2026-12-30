const { chromium } = require('playwright')
const fs = require('node:fs/promises')
const assert = require('node:assert/strict')
// GPUI draws into the same canvas as the rest of the screen. Sample only the
// source lines, away from the tab bar, caret, status area and exercise prompt.
async function checkSyntax(page, language) {
  const frame = await page.screenshot({ clip: { x: 690, y: 208, width: 472, height: 106 } })
  const colors = await page.evaluate(async (base64) => {
    const image = new Image()
    image.src = 'data:image/png;base64,' + base64
    await image.decode()
    const canvas = new OffscreenCanvas(image.width, image.height)
    const context = canvas.getContext('2d')
    context.drawImage(image, 0, 0)
    const { data } = context.getImageData(0, 0, image.width, image.height)
    let warm = 0,
      cool = 0
    for (let i = 0; i < data.length; i += 4) {
      const r = data[i],
        b = data[i + 2]
      if (r > 180 && r - b > 72) warm++
      if (b > 180 && b - r > 42) cool++
    }
    return { warm, cool }
  }, frame.toString('base64'))
  assert(
    colors.warm >= 10 && colors.cool >= 3,
    language + ' missing keyword or value colors ' + JSON.stringify(colors),
  )
}

;(async () => {
  const wasm = await fs.readFile('website/gpui/hall_bg.wasm')
  const module = await WebAssembly.compile(wasm)
  assert.equal(
    WebAssembly.Module.customSections(module, 'name').length,
    0,
    'Remove Wasm debug names from the web release',
  )
  console.log('Workspace Wasm bytes', wasm.length, 'gzip', require('node:zlib').gzipSync(wasm).length)
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 850 } })
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))

    let activity
    const fixtures = {}
    for (const file of await fs.readdir('website/.study/data/lessons')) {
      const { exercise } = JSON.parse(await fs.readFile('website/.study/data/lessons/' + file))
      fixtures[exercise.kind] = exercise
    }
    const samples = {
      ts: 'function duration(n: number): number { return n * 3 }',
      py: 'def duration(n):\n    return n * 3',
      sql: 'SELECT COUNT(*) FROM signals WHERE seconds = 3',
    }
    await page.route('**/*', async (route) => {
      const path = new URL(route.request().url()).pathname
      // Exercise fixtures run offline. The live shell suite uses an authenticated database.
      if (path === '/api/sync') return route.abort('internetdisconnected')
      if (path === '/workspace')
        return route.fulfill({
          contentType: 'text/html',
          body: (await fs.readFile('website/workspace.html', 'utf8')).replace(
            '<body>',
            '<body data-actor="local" data-hosted>',
          ),
        })
      if (path.startsWith('/runtime/') || path.startsWith('/media/')) return route.fulfill({ path: 'website/public' + path })
      if (activity && path.startsWith('/data/lessons/')) {
        const lesson = JSON.parse(await fs.readFile('website/.study' + path))
        return route.fulfill({
          json: {
            ...lesson,
            exercise: {
              ...fixtures[activity],
              task: 'Practice task',
              feedback: 'Well done.',
              ...(samples[activity] ? { starter: samples[activity], files: {} } : {}),
              ...(activity === 'portfolio'
                ? { starter: fixtures.portfolio.solution, options: ['First criterion'] }
                : activity === 'js'
                  ? { starter: 'let x = 0', tests: 'console.log(x)', expected: '1', files: {} }
                  : {}),
            },
          },
        })
      }
      if (path.startsWith('/data/')) return route.fulfill({ path: 'website/.study' + path })
      if (path === '/learn') return route.fulfill({ body: 'lesson' })
      return route.fulfill({ path: 'website' + path })
    })
    // The initial catalog read can be the first request to see an expired session.
    const actor = 'a'.repeat(64)
    await page.addInitScript(actor => {
      if (window !== window.top || location.origin !== 'https://test.local') return
      for (const id of ['local', actor])
        localStorage.setItem('hallpass.library.v1.' + id, JSON.stringify(['org.hallpass.general']))
    }, actor)
    let expired = true
    const startup = async route => {
      const path = new URL(route.request().url()).pathname
      if (path === '/workspace') return route.fulfill({
        contentType: 'text/html',
        body: (await fs.readFile('website/workspace.html', 'utf8')).replace(
          '<body>', `<body data-actor="${actor}" data-provider="github" data-hosted>`,
        ),
      })
      if (path === '/data/catalog.json' && expired) return route.fulfill({status:401, json:{}})
      if (path === '/api/me' || path === '/api/sync') {
        const body = route.request().postDataJSON()
        assert.equal(body.actor, actor)
        if (expired) return route.fulfill({status:401, json:{}})
        if (path === '/api/me') return route.fulfill({json:{actor, provider:'github'}})
        return route.fulfill({json:{cursor:body.cursor, acked:body.ops.map(op => op.id), rejected:[], changes:[], more:false}})
      }
      return route.fallback()
    }
    await page.route('**/*', startup)
    await page.goto('https://test.local/workspace#Dashboard/general/0/', {waitUntil:'commit'})
    await page.getByText('Sign in again to open your study desk.').waitFor({timeout:6000})
    // Startup can check /api/me or /api/sync depending on when the catalog
    // fails. Let that attempt settle before restoring the simulated session.
    await page.evaluate(async () => { await (await window.hpCloudReady).running })
    await page.locator('#hp-resume button').waitFor({state:'visible'})
    const resume = new URL(await page.locator('#hp-resume a').getAttribute('href'), page.url())
    assert.equal(resume.searchParams.get('next'), '/workspace#Dashboard/general/0/')
    assert.equal(resume.searchParams.get('resume'), actor)
    expired = false
    await page.locator('#hp-resume button').click()
    await page.locator('canvas:not(#workspace-guide)').waitFor({timeout:12000})
    await page.locator('#hp-resume').waitFor({state:'hidden'})
    console.log('Workspace startup resumed in place after catalog session expiry')
    const catalog = JSON.parse(await fs.readFile('website/.study/data/catalog.json'))
    const [one, two] = catalog[0].courses[0].chapters[0].lessons
    const [older, today, stale] = catalog.find(p => p.id === 'edu.fieldnotes').courses[0].chapters[0].lessons
    // Only General is installed. Mac credits still affect the before/after
    // receipt, without unlocking Field Notes or offering it for review.
    const receipt = await page.evaluate(({ older, today, stale, one }) => {
      const state = { completed: [], versions: {}, statuses: {}, missed: {} }
      const yesterday = new Date()
      yesterday.setDate(yesterday.getDate() - 1)
      window.hpMarkPractice(state, older.id, 'checked', older.revision, yesterday)
      window.hpMarkPractice(state, today.id, 'checked', today.revision)
      window.hpMarkPractice(state, stale.id, 'checked', 'old')
      localStorage.setItem(window.hpKey('hallpass.practice.v1'), JSON.stringify(state))
      return JSON.parse(window.hpRecord(one.id, one.revision, 'checked'))
    }, { older, today, stale, one })
    assert.equal(receipt.before.rewards.counts[0], 2)
    assert.equal(receipt.before.rewards.xp, older.xp + today.xp)
    assert.equal(receipt.before.dailyStars, 1)
    assert.equal(receipt.rewards.counts[0], 3)
    assert.equal(receipt.rewards.xp, older.xp + today.xp + one.xp)
    assert.equal(receipt.dailyStars, 2)
    assert.equal(receipt.rewards.reviewId, null)
    await assert.rejects(page.evaluate(l => window.hpRecord(l.id, l.revision, 'checked'), older), /Reopen this lesson/)
    await page.unroute('**/*', startup)
    console.log('Wasm receipts retain valid off-device credit and restrict actions to installed paths')
    // Use the real first lesson for a dated review before switching to exercise fixtures.
    await page.evaluate(({id, revision}) => {
      const yesterday = new Date()
      yesterday.setDate(yesterday.getDate() - 1)
      localStorage.setItem('hallpass.workspace.crew.local', JSON.stringify({selected: 'kip'}))
      localStorage.setItem('hallpass.practice.v1.local', JSON.stringify({
        completed: [id], versions: {[id]: revision},
        statuses: {[id]: {status: 'checked', at: yesterday.toISOString()}}, last: id,
      }))
    }, one)
    await page.goto('https://test.local/workspace#Achievements/general/0/')
    await page.reload()
    await page.locator('canvas:not(#workspace-guide)').waitFor({timeout:12000})
    await page.waitForTimeout(1700)
    // GPUI draws one Review action under Next with Kip when Second look
    // recommends the same lesson. Its quest row only explains the shared credit.
    await page.mouse.click(668, 535)
    await page.waitForURL('**/' + one.id)
    await page.waitForTimeout(500)
    await page.mouse.click(754, 222)
    await page.keyboard.type('900')
    await page.mouse.click(700, 274)
    await page.waitForTimeout(550)
    await page.mouse.click(853, 284) // Submit practice beside Check answer
    await page.waitForFunction(() => Object.keys(JSON.parse(localStorage.getItem('hallpass.practice.v1.local')).reviews || {}).length === 1)
    await page.waitForTimeout(680)
    await page.mouse.click(1196, 754) // Study under Next with Kip, below the quest rewards
    await page.waitForURL('**/' + two.id, {timeout:5000})
    const reviewed = await page.evaluate(() => JSON.parse(localStorage.getItem('hallpass.practice.v1.local')))
    assert.deepEqual(reviewed.completed, [one.id])
    assert.equal(Object.values(reviewed.reviews)[0][one.id], one.revision)
    console.log('Second look recorded once and companion opened the next lesson')
    await page.evaluate(() => localStorage.clear())
    await page.goto('about:blank')
    await page.goto('https://test.local/workspace')
    await page.waitForTimeout(1500)
    await page.waitForTimeout(1300)
    for (activity of ['answer', 'js', 'rate', 'portfolio']) {
      await page.mouse.click(343, 356)
      await page.waitForTimeout(400)
      if (activity === 'answer' || activity === 'js') {
        if (activity === 'answer') {
          await page.mouse.click(760, 160)
          await page.keyboard.type(fixtures.answer.solution)
        } else {
          await page.mouse.click(800, 270)
          await page.keyboard.press('End')
          await page.keyboard.press('Backspace')
          await page.keyboard.type('1')
        }
        await page.waitForTimeout(300)
      }
      if (activity === 'js') await checkSyntax(page, activity)
      if (activity === 'rate') {
        for (let i = 0; i < 5; i++) {
          await page.mouse.click(919, 173)
          await page.waitForTimeout(75)
        }
      }
      await page.mouse.click(700, { answer: 220, js: 605, rate: 308, portfolio: 580 }[activity])
      await page.waitForTimeout(500)
      if (activity === 'portfolio') {
        await page.mouse.move(1220, 706)
        await page.mouse.wheel(0, 2500)
        await page.waitForTimeout(450)
        await page.mouse.click(1220, 706) // Met
        await page.waitForTimeout(250)
        await page.mouse.wheel(0, 2500)
        await page.waitForTimeout(450)
      }
      // The Results tab replaces the code editor. Other checks keep their
      // actions in place, and self-review still follows the full rubric.
      await page.mouse.click(activity === 'portfolio' ? 800 : 850, {
        answer: 220, js: 433, rate: 308, portfolio: 765,
      }[activity])
      await page.waitForTimeout(350)
      const state = await page.evaluate(() => JSON.parse(localStorage.getItem('hallpass.practice.v1.local')))
      assert.equal(await page.evaluate(value => window.hpDailyStars(value), state), 1)
      if (activity === 'answer') {
        // A pending remote completion must be the baseline for the next local save.
        const repeat = await page.evaluate(async () => {
          const state = JSON.parse(localStorage.getItem('hallpass.practice.v1.local'))
          const [, lesson] = (await (await fetch('/data/catalog.json')).json())[0].courses[0].chapters[0].lessons
          window.hpMarkPractice(state, lesson.id, 'checked', lesson.revision)
          localStorage.setItem('hallpass.practice.v1.local', JSON.stringify(state))
          dispatchEvent(new Event('hp-cloud-change'))
          return JSON.parse(window.hpRecord(lesson.id, lesson.revision, 'checked'))
        })
        assert.equal(repeat.before.firstToday, false)
        assert.deepEqual(repeat.before.rewards, repeat.rewards)
        assert.equal(repeat.before.dailyStars, repeat.dailyStars)
        assert.equal(repeat.rewards.counts[0], 2)
      }
      console.log(activity, 'completed')
      assert.equal(
        state?.statuses?.['ge01-arithmetic-with-meaning']?.status,
        activity === 'portfolio' ? 'self-reviewed' : 'checked',
      )
      assert.equal(await page.locator('dialog').count(), 0)
      await page.evaluate(() => localStorage.clear())
      await page.goBack()
      await page.waitForTimeout(300)
    }
    // The canvas has no DOM controls. Use the fixed viewport and verify the persisted edit.
    const controls = {
      pair: [670, 168],
      circuit: [670, 168],
      utxo: [683, 191],
      locks: [690, 191],
      tlv: [1030, 192],
      line: [828, 173],
      votes: [852, 173],
      pods: [890, 173],
      pick: [700, 180],
      order: [700, 212],
      mine: [666, 355],
      hash: [780, 165],
      sig: [780, 165],
      sql: [780, 270],
      py: [780, 270],
      ts: [780, 270],
    }
    const missing = []
    for (activity of Object.keys(controls)) {
      await page.mouse.click(343, 356)
      await page.waitForTimeout(450)
      await page.mouse.click(...controls[activity])
      if (['hash', 'sig', 'sql', 'py', 'ts'].includes(activity)) {
        await page.keyboard.press('End')
        await page.keyboard.type('x')
      }
      await page.waitForTimeout(300)
      if (samples[activity]) await checkSyntax(page, activity)
      const draft = await page.evaluate(
        () =>
          JSON.parse(localStorage.getItem('hallpass.practice.v1.local'))?.drafts?.[
            'ge01-arithmetic-with-meaning'
          ],
      )
      if (!draft || draft.exerciseId !== fixtures[activity]?.id) missing.push(activity)
      console.log(activity, draft?.text?.slice(0, 20))
      await page.mouse.click(65, 25)
      await page.waitForTimeout(350)
      await page.evaluate(() => localStorage.clear())
    }
    activity = 'js'
    await page.mouse.click(343, 356)
    await page.waitForTimeout(500)
    await page.setViewportSize({ width: 390, height: 844 })
    await page.waitForTimeout(500)
    const reading = await page.screenshot({clip: {x:20, y:130, width:310, height:400}})
    await page.mouse.click(145, 80) // Exercise tab in the compact shared panes
    await page.waitForTimeout(350)
    const assignment = await page.screenshot({clip: {x:20, y:130, width:310, height:400}})
    assert(!assignment.equals(reading), 'the mobile assignment pane should replace the reading')
    await page.mouse.move(220, 450)
    await page.mouse.wheel(0, 6000)
    await page.waitForTimeout(500)
    await page.screenshot({ path: '.build/workspace.png' })
    assert.equal(await page.locator('canvas:not(#workspace-guide)').count(), 1)
    assert.deepEqual(errors, [])
    assert.deepEqual(missing, [])
  } finally {
    await browser.close()
  }
})()
