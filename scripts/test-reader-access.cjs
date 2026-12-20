// Keyboard-only learner journeys on generated HTML. No live sign-in or outbound mail.
const {test} = require('node:test')
const assert = require('node:assert/strict')
const {readFile} = require('node:fs/promises')
const {existsSync} = require('node:fs')
const {chromium} = require('playwright')

const origin = 'https://study.test'
const actor = 'e'.repeat(64)
const lesson = 'ge01-arithmetic-with-meaning'
const profile = encodeURIComponent(JSON.stringify({displayName:'Test learner', email:'learner@example.test'}))
async function fixture(t, width = 1366, installed = ['org.hallpass.general']) {
  const browser = await chromium.launch(process.env.CI ? {} : { channel:'chrome' })
  const page = await browser.newPage({viewport:{width,height:880},reducedMotion:'reduce'})
  const failures = []
  t.after(async () => {
    await browser.close()
    assert.deepEqual(failures, [])
  })
  page.setDefaultTimeout(5000)
  await page.addInitScript(({actor, installed}) => {
    if (window !== window.top || location.origin !== 'https://study.test') return
    const library = 'hallpass.library.v1.' + actor
    if (localStorage.getItem(library) == null) localStorage.setItem(library, JSON.stringify(installed))
  }, {actor, installed})
  page.on('pageerror', error => failures.push(error.message))
  let attempts = 0
  let signouts = 0
  let resets = 0
  await page.route('**/*', async route => {
    const request = route.request()
    const url = new URL(request.url())
    if (url.origin !== origin) return route.abort()
    const path = url.pathname
    if (path === '/') return route.fulfill({body:'Signed out'})
    if (path === '/auth/options') return route.fulfill({json:{hosted:true,direct:true,signedIn:false}})
    if (path === '/api/auth/sign-out') return route.fulfill({status:signouts++ ? 200 : 503,json:{}})
    if (path === '/api/auth/login') {
      if (request.postDataJSON().action === 'recover') return route.fulfill({status:202,json:{step:'reset'}})
      return route.fulfill(resets++ ? {json:{reset:true}} : {status:400,json:{}})
    }
    if (path === '/api/sync') return route.fulfill({status:503,json:{}})
    if (path === '/data/lessons/' + lesson + '.json' && !attempts++)
      return route.fulfill({status:503, body:'Service unavailable'})
    if (['/workspace', '/dashboard', '/learn', '/curriculum'].includes(path)) {
      const template = path === '/dashboard' ? '/workspace' : path
      const html = await readFile('website/.study'+template+'.html', 'utf8')
      return route.fulfill({contentType:'text/html',body:html.replace('<body>',
        `<body data-hosted data-actor="${actor}" data-provider="email" data-profile="${profile}">`)})
    }
    const file = path + (path.includes('.') ? '' : '.html')
    for (const root of ['website/public','website/.study']) {
      if (existsSync(root + file)) return route.fulfill({path:root+file})
    }
    return route.fulfill({status:404,body:'Unknown fixture path'})
  })
  return page
}

async function reach(page, selector, limit = 50) {
  for (let i=0; i<limit; i++) {
    if (await page.evaluate(s => document.activeElement.matches(s), selector)) return
    await page.keyboard.press('Tab')
  }
  assert.fail('Tab did not reach ' + selector)
}
const focused = (page, selector) => page.locator(selector + ':focus').waitFor()

test('reader recovers a failed load and announces check, retry, submission and failed sign-out', async t => {
  const page = await fixture(t)
  await page.goto(origin + '/learn?id=' + lesson)
  await focused(page,'#retry-lesson')
  await page.keyboard.press('Enter')
  await focused(page,'#lesson-start')
  assert.match(await page.locator('.privacy-note').innerText(), /Saved drafts and progress sync when connected/)
  await reach(page, '[name=answer]')
  const answer = page.getByRole('textbox', {name:'Your answer'})
  assert.match(await answer.ariaSnapshot(), /Your answer/)
  const session = await page.context().newCDPSession(page)
  const ax = await session.send('Accessibility.getFullAXTree')
  const field = ax.nodes.find(node => node.role.value === 'textbox' && node.name.value === 'Your answer')
  assert.match(field.description.value,/1280 litres.*Follow the format/)
  const status = page.locator('#result[role=status][aria-live=polite][aria-atomic=true]')
  await page.keyboard.type('89')
  await page.keyboard.press('Enter')
  assert.match(await status.innerText(), /Try again/)
  assert.equal(await status.locator('.tank-steps').count(), 0)
  await page.keyboard.press('Enter') // unchanged wrong answer
  assert.equal(await status.locator('.recovery-note').count(), 0)
  await reach(page, '#recovery-edit')
  await page.keyboard.press('Enter')
  await focused(page, '[name=answer]')
  await page.keyboard.press('ControlOrMeta+a')
  await page.keyboard.type('900')
  await page.keyboard.press('Enter')
  assert.match(await status.innerText(), /Correct/)
  assert.equal(await status.locator('.recovery-note').innerText(), 'You revised your answer and got it right.')
  const worked = status.locator('.tank-steps')
  assert.equal(await worked.getAttribute('open'), null)
  await reach(page, '.tank-steps summary')
  await page.keyboard.press('Enter')
  const explanationProgress = worked.locator('.worked-progress[role=status]')
  const steps = worked.locator('.worked-step:visible')
  assert.equal(await explanationProgress.innerText(), 'Step 1 of 3')
  assert.match(await explanationProgress.getAttribute('aria-label'), /45 × 12 = 540/)
  assert.equal(await steps.count(), 1)
  assert.match(await steps.nth(0).innerText(), /45 × 12 = 540/)

  await reach(page, '.tank-steps .worked-next')
  await page.keyboard.press('Enter')
  await focused(page, '.tank-steps .worked-next')
  assert.equal(await explanationProgress.innerText(), 'Step 2 of 3')
  assert.match(await explanationProgress.getAttribute('aria-label'), /1280 − 540 = 740/)
  assert.equal(await steps.count(), 2)
  assert.match(await steps.nth(1).innerText(), /1280 − 540 = 740/)

  await page.keyboard.press('Space')
  await focused(page, '.tank-steps .worked-next')
  assert.equal(await explanationProgress.innerText(), 'Step 3 of 3')
  assert.match(await explanationProgress.getAttribute('aria-label'), /740 \+ 160 = 900/)
  assert.equal(await steps.count(), 3)
  assert.match(await steps.nth(2).innerText(), /740 \+ 160 = 900/)
  assert.equal(await worked.locator('.worked-next').getAttribute('aria-disabled'), 'true')
  await page.keyboard.press('Enter') // completed step cannot advance beyond the explanation
  assert.equal(await explanationProgress.innerText(), 'Step 3 of 3')
  await page.keyboard.press('Shift+Tab')
  await focused(page, '.tank-steps summary')
  await page.keyboard.press('Enter')
  assert.equal(await worked.getAttribute('open'), null)
  await page.locator('[name=answer]').focus()
  await page.keyboard.press('Enter') // unchanged successful recheck
  assert.equal(await status.locator('.recovery-note').count(), 0)
  await reach(page,'#record')
  await page.keyboard.press('Enter')
  await focused(page,'#onward a')
  assert.match(await status.innerText(), /Recorded on this device/)
  const twist = page.locator('.lesson-twist')
  assert.equal(await twist.locator('[aria-expanded]').getAttribute('aria-expanded'), 'false')
  await reach(page, '.lesson-twist > button')
  await page.keyboard.press('Enter')
  await reach(page, '.lesson-twist .twist-choices button:last-child')
  await page.keyboard.press('Space')
  const twistFeedback = twist.getByRole('status')
  assert.match(await twistFeedback.innerText(), /Try again.*extra minute/)
  await page.keyboard.press('Shift+Tab')
  await page.keyboard.press('Enter')
  assert.match(await twistFeedback.innerText(), /Correct.*855 litres/)
  await page.keyboard.press('Shift+Tab')
  await focused(page, '.lesson-twist > button')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')
  assert.match(await twistFeedback.innerText(), /Correct.*855 litres/)
  assert.match(await status.innerText(), /Recorded on this device/)
  await reach(page,'#hp-user',100)
  await page.keyboard.press('End')
  await focused(page,'#signout')
  await page.keyboard.press('Enter')
  await page.getByRole('button',{name:'Retry sign out'}).waitFor()
  await focused(page,'#signout')
  assert.match(await page.locator('#signout-error[role=alert]').innerText(), /could not be confirmed/)
  await page.keyboard.press('Enter')
  await page.waitForURL(origin + '/')
})

test('real single-choice lesson gives private feedback before explicit recording', async t => {
  const pathId = 'org.hallpass.ai'
  const id = 'ml-first-what-makes-a-system-learn'
  const data = JSON.parse(await readFile('website/.study/data/lessons/' + id + '.json', 'utf8'))
  const exercise = data.exercise
  assert.equal(exercise.kind, 'pick')
  const correct = exercise.options.indexOf(exercise.solution)
  assert.equal(correct, 0)
  const page = await fixture(t, 390, [pathId])
  await page.goto(origin + '/learn?id=' + id)
  const radios = page.getByRole('radio')
  await radios.first().waitFor()
  const snapshot = () => page.evaluate(() => {
    const state = JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1')) || '{}')
    return {completed:state.completed || [], statuses:state.statuses || {}, versions:state.versions || {},
      missed:state.missed || {}, reviews:state.reviews || {}, stars:window.hpDailyStars(state)}
  })
  const before = await snapshot()
  const record = page.locator('#record')
  assert.equal(await record.isVisible(), true)
  assert.equal(await record.isDisabled(), true)
  const controlsAt = await record.evaluate(button => button.offsetTop)
  await radios.nth(1).click()
  assert.equal(await radios.nth(1).evaluate(node => node === document.activeElement), true)
  assert.match(await page.locator('#result').innerText(), /Try again/)
  assert.equal(await page.locator('#clue').isVisible(), true)
  assert.equal(await page.locator('#recovery-edit').isVisible(), false)
  assert.equal(await record.isEnabled() && await record.isVisible(), false)
  assert.deepEqual(await snapshot(), before)
  await page.keyboard.press('ArrowUp')
  assert.equal(await radios.nth(correct).isChecked(), true)
  assert.equal(await radios.nth(correct).evaluate(node => node === document.activeElement), true)
  assert.equal(await page.locator('#clue').isVisible(), false)
  assert.match(await page.locator('#result').innerText(), /You revised your answer and got it right/)
  assert.equal(await record.isEnabled() && await record.isVisible(), true)
  assert.equal(await record.evaluate(button => button.offsetTop), controlsAt)
  assert.deepEqual(await snapshot(), before)
  await reach(page, '#record')
  await page.keyboard.press('Enter')
  await focused(page, '#onward a')
  assert.equal(await record.isVisible(), false)
  assert.match(await page.locator('#result').innerText(), /Recorded on this device/)
  const after = await snapshot()
  assert.deepEqual(after.completed, [id])
  assert.equal(after.statuses[id].status, 'checked')
  assert.equal(after.versions[id], data.revision)
  assert.equal(after.stars, 1)
  assert.deepEqual(after.missed, before.missed)
})

test('keyboard reset preserves code error, correction and sign-in focus on a narrow screen', async t => {
  const page = await fixture(t,390)
  await page.goto(origin + '/sign-in')
  await reach(page,'#forgot')
  await page.keyboard.press('Enter')
  await focused(page,'[name=email]')
  await page.keyboard.type('learner@example.test')
  await page.keyboard.press('Enter')
  await focused(page,'[name=code]')
  await page.keyboard.type('00000000')
  await page.keyboard.press('Tab')
  await focused(page,'#password')
  await page.keyboard.type('fixture text only')
  await page.keyboard.press('Enter')
  await focused(page,'[name=code][aria-invalid=true][aria-describedby=email-error]')
  assert.match(await page.getByRole('alert').innerText(), /invalid or expired/)
  await page.keyboard.type('11111111')
  assert.equal(await page.locator('[name=code]').getAttribute('aria-invalid'), null)
  await page.keyboard.press('Enter')
  await focused(page,'#password')
  assert.match(await page.getByRole('alert').innerText(), /Password reset/)
})

test('support categories expose the correct private routes without submitting a report', async t => {
  const page = await fixture(t,390)
  await page.goto(origin + '/help')
  await page.locator('.segments button').first().waitFor()
  await reach(page,'.segments button')
  for (const [index,category] of ['access','missing work','data request','security'].entries()) {
    if (index) await page.keyboard.press('ArrowRight')
    const button = page.locator('.segments button:focus')
    const id = await button.getAttribute('aria-controls')
    assert.equal(await button.getAttribute('aria-pressed'), 'true')
    const link = page.locator('#'+id+' a[href^="mailto:"]')
    assert(await link.isVisible())
    const mail = new URL(await link.getAttribute('href'))
    assert.equal(mail.pathname,'hallpass@symbaiex.com')
    assert.equal(mail.searchParams.get('subject'),'Hall Pass '+category)
  }
})

test('failed graphics initialization keeps a keyboard route into the selected path', async t => {
  const page = await fixture(t,390)
  await page.addInitScript(() => Object.defineProperty(navigator, 'gpu', {value:{}}))
  await page.route(url => url.pathname === '/gpui/hall.js', route => route.abort())
  await page.goto(origin + '/dashboard#Dashboard/general/0/')
  await page.getByRole('button',{name:'Retry workspace'}).waitFor()
  const browse = page.getByRole('link',{name:'Browse lessons in the standard reader'})
  assert.equal(await browse.getAttribute('href'), '/curriculum?path=general')
  await reach(page, '#workspace-loading a')
  await page.keyboard.press('Enter')
  await page.waitForURL(origin + '/curriculum?path=general')
  await page.getByRole('heading',{name:'General Education'}).waitFor()
})

test('a dashboard lesson survives handoff without WebGPU', async t => {
  const page = await fixture(t)
  await page.addInitScript(() => Object.defineProperty(navigator, 'gpu', {value:undefined}))
  await page.goto(origin + '/dashboard#Dashboard/general/0/' + lesson, {waitUntil:'commit'})
  await page.waitForURL(origin + '/learn?id=' + lesson)
})

test('the GPUI library opens a path, course and syllabus before fetching the first unlocked lesson', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t, 1400)
  const opened = []
  let loads = 0
  page.on('request', request => {
    const {pathname} = new URL(request.url())
    if (pathname === '/gpui/hall_bg.wasm') loads++
    if (pathname.startsWith('/data/lessons/')) opened.push(pathname)
  })
  await page.route(url => url.pathname === '/data/lessons/' + lesson + '.json',
    route => route.fulfill({path:'website/.study/data/lessons/' + lesson + '.json'}))
  await page.goto(origin + '/dashboard#Paths/general/0/')
  await page.locator('canvas:not(#workspace-guide)').waitFor({timeout:20000})
  await page.waitForTimeout(1050)
  // Single GPUI canvas at a fixed desktop viewport, including its docked sidebar.
  const visit = async (x, y, fragment) => {
    await page.mouse.click(x, y)
    await page.waitForURL(origin + '/dashboard#' + fragment)
    await page.waitForTimeout(300)
  }
  await visit(395, 260, 'Path/general/0/')
  await visit(410, 407, 'Lessons/general/0/')
  assert.deepEqual(opened, [])
  await page.mouse.click(420, 465)
  await page.waitForTimeout(240)
  assert.deepEqual(opened, [], 'a locked lesson must stay closed')
  const first = page.waitForResponse(origin + '/data/lessons/' + lesson + '.json')
  await visit(420, 413, 'Lessons/general/0/' + lesson)
  await first
  assert.deepEqual(opened, ['/data/lessons/' + lesson + '.json'])
  assert.equal(loads, 1)
})

// GPUI draws the syllabus on one canvas. The second coordinate is below
// lesson 1.2, where the disclosure inserts the named prerequisite action.
// Without the disclosure the same coordinates hit another locked lesson.
for (const [width, x, rowY, actionY] of [[1366,420,465,511], [390,145,457,518]]) {
  test(`GPUI locked row reveals the prerequisite before fetching it at ${width}px`, {
    skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
  }, async t => {
    const page = await fixture(t, width)
    const syllabus = origin + '/dashboard#Lessons/general/0/'
    const expected = '/data/lessons/' + lesson + '.json'
    const opened = []
    page.on('request', request => {
      const {pathname} = new URL(request.url())
      if (pathname.startsWith('/data/lessons/')) opened.push(pathname)
    })
    await page.route(url => url.pathname === expected,
      route => route.fulfill({path:'website/.study' + expected}))
    await page.goto(syllabus)
    await page.locator('canvas:not(#workspace-guide)').waitFor({timeout:20000})
    await page.waitForTimeout(1050)
    await page.mouse.click(x, rowY)
    await page.waitForTimeout(300)
    assert.equal(page.url(), syllabus)
    assert.deepEqual(opened, [], 'expanding a lock uses installed metadata only')

    // Open “Arithmetic as a Model of Change” first.
    await Promise.all([
      page.waitForResponse(origin + expected),
      page.waitForURL(syllabus + lesson),
      page.mouse.click(x, actionY),
    ])
    assert.deepEqual(opened, [expected], 'only the first unmet prerequisite may open')
  })
}

test('the GPUI phone course filter retains lock and prerequisite routes', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t, 390)
  const opened = []
  page.on('request', request => {
    const {pathname} = new URL(request.url())
    if (pathname.startsWith('/data/lessons/')) opened.push(pathname)
  })
  await page.route(url => url.pathname === '/data/lessons/' + lesson + '.json',
    route => route.fulfill({path:'website/.study/data/lessons/' + lesson + '.json'}))
  await page.goto(origin + '/dashboard#Courses/general/0/')
  await page.locator('canvas:not(#workspace-guide)').waitFor({timeout:20000})
  await page.waitForTimeout(1050)
  await page.mouse.click(132,124)
  await page.keyboard.type('physical and living')
  await page.waitForTimeout(450)
  await page.mouse.click(125,238)
  await page.waitForURL(origin + '/dashboard#Lessons/general/2/')
  await page.waitForTimeout(350)
  assert.deepEqual(opened, [], 'the locked syllabus uses installed metadata')
  const prerequisite = page.waitForResponse(origin + '/data/lessons/' + lesson + '.json')
  await page.mouse.click(278,232)
  await page.waitForURL(origin + '/dashboard#Lessons/general/0/' + lesson)
  await prerequisite
  assert.deepEqual(opened, ['/data/lessons/' + lesson + '.json'])
})

test('keyboard route survives graphics startup and opens the same lesson', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t)
  await page.goto(origin + '/dashboard#Lessons/general/0/' + lesson)
  await page.locator('canvas:not(#workspace-guide)').waitFor({timeout:20000})
  const skip = page.getByRole('link',{name:'Continue this lesson in the standard reader'})
  await skip.waitFor()
  assert.equal(await skip.getAttribute('href'), '/learn?id='+lesson)
  await reach(page,'#standard-reader',5)
  assert((await skip.boundingBox()).y > 0)
  await page.keyboard.press('Enter')
  await page.waitForURL(origin + '/learn?id='+lesson)
})

test('the signed-in workspace reuses a live guide and respects motion changes', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t,1400)
  await page.emulateMedia({reducedMotion:'no-preference'})
  await page.addInitScript(() => localStorage.setItem('hallpass.guide','luma'))
  await page.goto(origin + '/workspace#Dashboard/general/0/')
  const guide = page.locator('#workspace-guide[data-actor="2"]')
  await guide.waitFor({timeout:20000})
  const original = await guide.elementHandle()
  await page.goto(origin + '/workspace#Guide/general/0/')
  await page.waitForFunction(canvas => canvas.offsetWidth > 200, original)
  // Sample the actual rig, independent of CSS positioning and the GPUI scene.
  await page.waitForFunction(canvas => {
    const sample = document.createElement('canvas')
    sample.width = sample.height = 64
    const ctx = sample.getContext('2d')
    ctx.drawImage(canvas,0,0,64,64)
    if (!ctx.getImageData(0,0,64,64).data.some(n => n)) return false
    const pixels = sample.toDataURL()
    window.firstPose ??= pixels
    return pixels !== window.firstPose
  },original)
  await page.goto(origin + '/workspace#Settings/general/0/')
  await page.waitForFunction(canvas => canvas.hidden, original)
  await page.mouse.click(1240,335)
  await page.waitForFunction(canvas => canvas.offsetWidth > 90 && canvas.offsetWidth < 200, original)
  for (const [id,x] of [[1,500],[3,621],[4,687],[5,744],[0,445],[2,561]]) {
    await page.mouse.click(x,457)
    await page.waitForFunction(({canvas,id}) => canvas.isConnected && !canvas.hidden &&
      canvas.dataset.actor === String(id), {canvas:original,id})
  }
  await page.goto(origin + '/workspace#Lessons/general/0/' + lesson)
  await page.waitForFunction(canvas => canvas.offsetWidth === 38, original)
  const lessonUrl = page.url()
  await page.emulateMedia({reducedMotion:'reduce'})
  await page.locator('#workspace-guide').waitFor({state:'detached'})
  await page.emulateMedia({reducedMotion:'no-preference'})
  await guide.waitFor({timeout:10000})
  assert.equal(page.url(), lessonUrl)
  assert.equal((await guide.boundingBox()).width,38)
})

test('offline consent remains explicit after cleanup and failed eviction leaves queued edits recoverable', async t => {
  const page = await fixture(t)
  await page.route('**/api/auth/sign-out', route => route.fulfill({json:{success:true}}))
  await page.goto(origin + '/learn?id=' + lesson)
  await focused(page,'#retry-lesson')
  await page.keyboard.press('Enter')
  await focused(page,'#lesson-start')
  await page.locator('#hp-user').click()
  const enable = page.locator('[data-cloud-offline]')
  const trust = page.locator('[data-cloud-trust]')
  assert(await enable.isDisabled())
  await trust.check()
  assert(await enable.isEnabled())
  await page.evaluate(() => dispatchEvent(new Event('hp-offline-cleared')))
  assert(!await trust.isChecked())
  assert(await enable.isDisabled())
  await page.getByText(/Anyone using this browser profile/).waitFor()

  // Keep an unsent change in the real sync queue, and simulate a browser
  // reporting no deletion while the private cache is still present.
  const cache = 'hallpass-offline-actor-older-' + actor
  const queued = await page.evaluate(async name => {
    const client = await window.hpCloudReady
    localStorage.setItem(window.hpKey('hallpass.desk.v1'), JSON.stringify({plan:{goal:3}}))
    await window.hpSyncNow()
    await caches.open(name)
    caches.delete = async () => false
    return (await client.getOps()).map(op => op.id)
  }, cache)
  assert(queued.length > 0)
  await page.locator('#signout').click()
  await page.waitForURL(origin + '/sign-in?cleanup=unconfirmed')
  const notice = await page.locator('#return-notice').innerText()
  assert.match(notice, /Offline downloads may still be on this device/)
  assert.match(notice, /export queued edits/)
  const after = await page.evaluate(async ({actor,cache}) => {
    const {studyCopy} = await import('/device-data.js')
    const {clearOffline} = await import('/offline.js')
    const before = await caches.has(cache)
    const other = 'hallpass-offline-actor-older-' + 'f'.repeat(64)
    await caches.open(other)
    const cleared = await clearOffline(actor)
    const snapshot = await studyCopy(actor)
    return {
      before,cleared,removed:!await caches.has(cache),other:await caches.has(other),
      goal:JSON.parse(snapshot.practice['hallpass.desk.v1']).plan.goal,
      queued:snapshot.queue.ops.map(op => op.id),
    }
  },{actor,cache})
  assert.deepEqual(after,{before:true,cleared:true,removed:true,other:true,goal:3,queued})
})

test('the shared dashboard changes views without reloading and only fetches an unlocked warm-up on request', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t, 1400)
  const modules = []
  const opened = []
  page.on('request', request => {
    const {pathname} = new URL(request.url())
    if (pathname === '/gpui/hall_bg.wasm') modules.push(request.url())
    if (pathname.startsWith('/data/lessons/')) opened.push(pathname)
  })
  await page.route(url => url.pathname === '/data/lessons/' + lesson + '.json',
    route => route.fulfill({path:'website/.study/data/lessons/' + lesson + '.json'}))
  await page.goto(origin + '/dashboard')
  await page.locator('canvas:not(#workspace-guide)').waitFor({timeout:20000})
  await page.waitForTimeout(1050)
  // GPUI renders these controls on a single canvas at this fixed viewport.
  const panel = () => page.screenshot({clip:{x:280,y:565,width:650,height:120}})
  const click = async (x,y) => {
    await page.mouse.click(x,y)
    await page.waitForTimeout(360)
  }
  // A fresh workspace exposes all three views before any preference changes.
  const chapters = await panel()
  await click(464,518) // Path overview
  const courses = await panel()
  await click(610,518) // Rewards
  const rewards = await panel()
  assert(!chapters.equals(courses) && !courses.equals(rewards) && !rewards.equals(chapters))
  await click(1275,235) // Set goal
  await page.waitForURL(/#Settings\//)
  await click(1048,335) // Dashboard
  const appearance = () => page.evaluate(() => JSON.parse(
    localStorage.getItem(window.hpKey('hallpass.workspace.appearance'))))
  for (const expected of [false, true]) {
    await click(1332,647) // Streak and rewards
    const {scheme, texture, xp_bar, dots, rewards} = await appearance()
    assert.deepEqual([scheme, texture, xp_bar, dots, rewards], ['default', true, true, true, expected])
  }
  await click(731,256)
  await page.waitForFunction(() => JSON.parse(localStorage.getItem(window.hpKey('hallpass.desk.v1')))?.plan.goal === 5)
  await click(96,133)
  await page.waitForURL(/#Dashboard\//)
  await click(96,178)
  await page.waitForURL(/#Study%20plan\//)
  assert.deepEqual(opened, [])
  await click(455,477)
  assert.deepEqual(opened, ['/data/lessons/' + lesson + '.json'])
  assert.equal(modules.length, 1)
  assert.match(modules[0], /\?gpui=[a-f0-9]{16}$/)
})

test('Guide replies use the active voice, follow-ups, mute, and silent per-profile history', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t,1400)
  await page.emulateMedia({reducedMotion:'no-preference'})
  await page.addInitScript(actor => {
    localStorage.setItem('hallpass.workspace.crew.' + actor, JSON.stringify({selected:'luma'}))
    // Count actual calls to Web Audio and the existing guide worker. Leave the
    // audio graph disconnected from the speakers during automated playback.
    window.voiceProbe = {requests:[], starts:[], mouths:0}
    const connect = AudioNode.prototype.connect
    AudioNode.prototype.connect = function(target, ...args) {
      if (target instanceof AudioDestinationNode) return target
      return connect.call(this, target, ...args)
    }
    const start = AudioBufferSourceNode.prototype.start
    AudioBufferSourceNode.prototype.start = function(...args) {
      window.voiceProbe.starts.push([this.buffer.sampleRate, this.buffer.length])
      return start.apply(this,args)
    }
    const post = Worker.prototype.postMessage
    Worker.prototype.postMessage = function(data, ...args) {
      if (data?.voice) window.voiceProbe.requests.push([data.id, data.audible])
      if (data?.voiceMs > 0) window.voiceProbe.mouths++
      return post.call(this,data,...args)
    }
  },actor)
  await page.goto(origin + '/workspace#Guide/general/0/')
  const actorCanvas = page.locator('#workspace-guide[data-actor="2"]')
  await actorCanvas.waitFor({timeout:20000})
  const send = async text => {
    await page.mouse.click(890,729)
    await page.keyboard.type(text)
    await page.keyboard.press('Enter')
  }
  const book = () => page.evaluate(() => JSON.parse(localStorage.getItem(window.hpKey('hallpass.workspace.chat.luma'))))
  const probe = () => page.evaluate(() => window.voiceProbe)
  await send('Quiz me')
  await page.waitForFunction(() => window.voiceProbe.starts.length && window.voiceProbe.mouths > 0)
  const first = await probe()
  assert.deepEqual(first.requests, [[2,true]])
  assert.equal(first.starts[0][0],24000)
  assert(first.starts[0][1] > 1000)
  assert.match((await book()).threads[0].turns[0].reply, /doubles three times/)
  await page.mouse.click(1220,115)
  await page.waitForFunction(() => window.hpSpeech.muted)
  const prior = (await probe()).mouths
  await send('16')
  await page.waitForFunction(before => window.voiceProbe.requests.length === 2 &&
    window.voiceProbe.mouths > before, prior)
  const second = await probe()
  assert.deepEqual(second.requests, [[2,true],[2,false]])
  assert.equal(second.starts.length,1)
  const saved = await book()
  assert.equal(saved.threads[0].turns.length,2)
  assert.match(saved.threads[0].turns[1].reply, /You got it!/)
  assert.equal(await page.evaluate(() => localStorage.getItem('hallpass.workspace.chat.luma')), null)
  await page.reload()
  await actorCanvas.waitFor({timeout:20000})
  await page.waitForTimeout(750)
  assert.deepEqual((await probe()).requests, [])
  assert(await page.evaluate(() => window.hpSpeech.muted))
  assert.deepEqual(await book(),saved)
})

test('the shared Finder opens pages and lessons and sends locked hits to their syllabus', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t,1400)
  const opened = []
  page.on('request', request => {
    const {pathname} = new URL(request.url())
    if (pathname.startsWith('/data/lessons/')) opened.push(pathname)
  })
  await page.route(url => url.pathname === '/data/lessons/' + lesson + '.json',
    route => route.fulfill({path:'website/.study/data/lessons/' + lesson + '.json'}))
  await page.goto(origin + '/dashboard')
  await page.locator('canvas:not(#workspace-guide)').waitFor({timeout:20000})
  await page.waitForTimeout(1050)
  const find = async (query, fragment) => {
    if (query) await page.mouse.click(130,32)
    else await page.keyboard.press('Control+k')
    await page.waitForTimeout(240)
    if (query) await page.keyboard.type(query)
    else await page.keyboard.press('ArrowDown')
    await page.keyboard.press('Enter')
    await page.waitForURL(origin + '/dashboard#' + fragment)
    await page.waitForTimeout(300)
  }
  await find('', 'Paths/general/0/')
  await find('units are part', 'Lessons/general/0/')
  assert.deepEqual(opened, [])
  await find('arithmetic as a model', 'Lessons/general/0/' + lesson)
  assert.deepEqual(opened, ['/data/lessons/' + lesson + '.json'])
})

test('the GPUI Marketplace installs, opens and removes a path from an empty library in one workspace', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t,1400,[])
  const opened = []
  let loads = 0
  page.on('request', request => {
    const {pathname} = new URL(request.url())
    if (pathname === '/gpui/hall_bg.wasm') loads++
    if (pathname.startsWith('/data/lessons/')) opened.push(pathname)
  })
  await page.goto(origin + '/dashboard')
  await page.locator('canvas:not(#workspace-guide)').waitFor({timeout:20000})
  await page.waitForURL(origin + '/dashboard#Marketplace//0/')
  await page.waitForTimeout(1050)
  const click = async (x,y) => {
    await page.mouse.click(x,y)
    await page.waitForTimeout(300)
  }
  const installed = () => page.evaluate(() => [...window.hpLibrary.installedIds()])
  assert.deepEqual(await installed(),[])
  // Returning from a path retains the previous Marketplace scroll position.
  // Start from the top on each visit so the same wheel delta reaches General Education.
  const showListings = async () => {
    await page.mouse.move(720,721)
    await page.mouse.wheel(0,-2000)
    await page.waitForTimeout(300)
    await page.mouse.wheel(0,400)
    await page.waitForTimeout(500)
  }
  await showListings()
  await click(725,458)
  await page.waitForFunction(() => window.hpLibrary.installedIds().has('org.hallpass.general'))
  await click(723,495)
  await page.waitForURL(origin + '/dashboard#Path/general/0/')
  const draft = JSON.parse(await readFile('website/.study/data/lessons/' + lesson + '.json','utf8'))
  await page.evaluate(({id,exerciseId,revision}) => {
    window.hpSaveDraft(id,exerciseId,revision,'work in progress')
  }, {id:lesson,exerciseId:draft.exercise.id,revision:draft.revision})
  await click(98,415)
  await page.waitForURL(origin + '/dashboard#Marketplace/general/0/')
  await showListings()
  await click(625,458)
  assert.deepEqual(await installed(),['org.hallpass.general'], 'removal needs confirmation')
  await click(693,458)
  await page.waitForFunction(() => !window.hpLibrary.installedIds().size)
  await click(94,134)
  await page.waitForURL(origin + '/dashboard#Marketplace//0/')
  // Search must drop the removed path's lesson index immediately.
  await click(94,317)
  await page.waitForURL(origin + '/dashboard#Guide//0/')
  await page.keyboard.press('Meta+k')
  await page.waitForTimeout(240)
  await page.keyboard.type('arithmetic as a model')
  await page.keyboard.press('Enter')
  await page.waitForURL(origin + '/dashboard#Marketplace//0/')
  assert.equal(await page.evaluate(() => localStorage.getItem('hallpass.library.v1')),null)
  assert.equal(await page.evaluate(id => JSON.parse(localStorage.getItem(
    window.hpKey('hallpass.practice.v1'))).drafts[id].text, lesson),'work in progress')
  assert.deepEqual(opened,[])
  assert.equal(loads,1)
})

test('shared appearance panels persist per learner and the Guide switches all six companions', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t,1400)
  const click = async (x,y) => {
    await page.mouse.click(x,y)
    await page.waitForTimeout(200)
  }
  const read = key => page.evaluate(k => JSON.parse(localStorage.getItem(window.hpKey('hallpass.workspace.' + k))), key)
  const ready = async () => {
    await page.locator('canvas:not(#workspace-guide)').waitFor({timeout:20000})
    await page.waitForTimeout(1050)
  }
  await page.goto(origin + '/dashboard#Settings/general/0/')
  await ready()
  await click(398,568) // Evergreen
  await click(1320,725) // Apply its own mint accent
  const evergreen = await read('appearance')
  assert.deepEqual([evergreen.scheme, evergreen.accent], ['grove', null])
  await click(343,455) // Returning to Default must not carry over the mint accent.
  const graphite = await read('appearance')
  assert.deepEqual([graphite.scheme, graphite.accent], ['default', null])
  await click(819,568) // Iris
  assert.equal((await read('appearance')).scheme, 'iris')
  await click(343,455) // Default
  await click(810,335) // Workspace
  await click(1327,539)
  await click(1325,592)
  await click(1254,648)
  const look = await read('appearance')
  assert.deepEqual([look.scheme,look.reading,look.reverse,look.editor],['default',56,true,16])
  await click(1240,335)
  for (const [x, id] of [[502,'kip'],[630,'byte'],[693,'puff'],[750,'sol'],[443,'wisp'],[561,'luma']]) {
    await click(x,457)
    assert.equal((await read('crew')).selected,id)
  }
  await page.reload()
  await ready()
  await click(416,725) // changing just the accent must retain restored layout choices
  const updated = await read('appearance')
  assert(updated.accent)
  assert.deepEqual({...updated,accent:null},look)
  await click(1352,32)
  await page.waitForURL(/#Profile\//)
  await click(1197,114)
  await page.waitForURL(/#Achievements\//)
})

test('GPUI keeps Python experiments separate from a bookmarked retry and its private notes', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t, 1400)
  await page.route(url => url.pathname === '/data/lessons/' + lesson + '.json',
    route => route.fulfill({path:'website/.study/data/lessons/' + lesson + '.json'}))
  await page.goto(origin + '/dashboard#Lessons/general/0/' + lesson)
  await page.waitForFunction(() => typeof window.hpExecute === 'function')
  await page.evaluate(() => {
    const run = window.hpExecute
    window.hpExecute = async (exercise, source) => {
      const output = await run(exercise, source)
      window.labRun = { exercise: JSON.parse(exercise), output }
      return output
    }
  })
  const click = async (x, y) => {
    await page.mouse.click(x, y)
    await page.waitForTimeout(230)
  }
  await page.waitForTimeout(1850)
  await click(880, 198)
  await page.keyboard.type('89')
  await click(775, 262) // Check
  await click(758, 501) // Retry later
  await click(85, 125)
  await click(185, 125)
  await click(141, 190)
  await page.keyboard.type('Remember the rates')
  await click(290, 125)
  await click(900, 273)
  await page.keyboard.type('print(6 * 7)')
  await click(1250, 217)
  await page.waitForFunction(() => !!window.labRun, null, {timeout: 15000})
  const { exercise, output, bookmark, notes, lab, state } = await page.evaluate(id => {
    const read = key => localStorage.getItem(window.hpKey('hallpass.workspace.' + key))
    return {
      ...window.labRun, bookmark: read('bookmark.' + id), notes: read('notes.' + id),
      lab: read('lab.org.hallpass.general/ge01-quantitative-evidence'),
      state: JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1'))),
    }
  }, lesson)
  assert.equal(exercise.kind, 'py')
  assert.ok(!exercise.tests?.length)
  assert.match(String(output), /42/)
  assert.equal(bookmark, '1')
  assert.equal(notes, 'Remember the rates')
  assert.equal(lab, 'print(6 * 7)')
  assert.equal(state.drafts[lesson].text, '89')
  assert.equal(state.missed[lesson], state.drafts[lesson].revision)
  assert.ok(!state.completed?.[lesson])
})

test('GPUI requests recording bytes only for the current lesson revision and releases playback on navigation', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t, 1400)
  const read = async path => JSON.parse(await readFile('website/.study/data/' + path + '.json', 'utf8'))
  const data = await read('lessons/' + lesson)
  const {id, kind, caption} = await read('assets/general-ge05-intervals')
  let loads = 0
  await page.route('**/data/assets/general-ge05-intervals.json', route => {
    loads++
    return route.fallback()
  })
  await page.route(url => url.pathname === '/data/lessons/' + lesson + '.json',
    route => route.fulfill({json:{...data, assets:[id], recordings:[{id, kind, caption}]}}))
  await page.goto(origin + '/dashboard#Lessons/general/0/' + lesson)
  await page.waitForFunction(() => typeof window.hpOpenLesson === 'function')
  await page.waitForTimeout(1800)
  await page.evaluate(({id, revision, asset}) => window.hpOpenRecording(id, revision + '-old', asset),
    {id:lesson, revision:data.revision, asset:id})
  assert.equal(loads, 0)
  await page.evaluate(({id, revision, asset}) => window.hpOpenRecording(id, revision, asset),
    {id:lesson, revision:data.revision, asset:id})
  await page.waitForFunction(() => document.querySelector('dialog audio')?.readyState >= 1)
  assert.equal(loads, 1)
  assert.ok(await page.locator('dialog audio').evaluate(el => el.paused && el.controls))
  await page.goto(origin + '/dashboard#Practice/general/0/')
  await page.waitForSelector('dialog audio', {state:'detached'})
})

test('GPUI Listen uses only a local voice and cancels on reader exit', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t, 1400)
  await page.addInitScript(() => {
    window.speechCalls = []
    window.SpeechSynthesisUtterance = class { constructor(text) { this.text = text } }
    Object.defineProperty(window, 'speechSynthesis', {value: {
      getVoices: () => [{lang:'en-US',localService:false}, {lang:'en-GB',localService:true}],
      speak: utterance => window.speechCalls.push([utterance.text, utterance.voice.localService]),
      cancel: () => window.speechCalls.push('stop'),
    }})
  })
  const path = 'website/.study/data/lessons/' + lesson + '.json'
  const data = JSON.parse(await readFile(path, 'utf8'))
  await page.route(url => url.pathname === '/data/lessons/' + lesson + '.json', route => route.fulfill({json:data}))
  await page.goto(origin + '/dashboard#Lessons/general/0/' + lesson)
  await page.waitForFunction(() => !!window.hpCanRead?.())
  await page.waitForTimeout(1800)
  await page.mouse.click(405, 125)
  await page.waitForFunction(() => window.speechCalls.length === 1)
  await page.goto(origin + '/dashboard#Practice/general/0/')
  await page.waitForFunction(() => window.speechCalls.length === 2)
  assert.deepEqual(await page.evaluate(() => window.speechCalls), [[data.exercise.task, true], 'stop'])
})

test('GPUI resolves native diagram outlines only for the active lesson', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t, 1400)
  const load = async id => JSON.parse(await readFile('website/.study/data/lessons/' + id + '.json', 'utf8'))
  const {diagrams} = await load('cs14-byte-addressed-machine')
  const [source] = Object.keys(diagrams)
  const data = await load(lesson)
  data.body = '```mermaid\n' + source + '\n```'
  data.diagrams = diagrams
  await page.route(url => url.pathname === '/data/lessons/' + lesson + '.json', route => route.fulfill({json:data}))
  await page.addInitScript(() => {
    Object.defineProperty(window, 'hpLessonDiagram', {
      set(render) {
        this.renderDiagram = (...args) => {
          const svg = render(...args)
          this.diagramPaint = [args[0], svg.includes('<path'), !svg.includes('<text')]
          return svg
        }
      },
      get() { return this.renderDiagram },
    })
  })
  await page.goto(origin + '/dashboard#Lessons/general/0/' + lesson)
  await page.waitForFunction(() => !!window.diagramPaint)
  assert.deepEqual(await page.evaluate(() => window.diagramPaint), [source, true, true])
  assert.ok(await page.evaluate(() => {
    try { window.hpLessonDiagram('unrelated', false); return false } catch { return true }
  }))
})

test('returning to Curriculum selects the recent installed path and opens the next unlocked lesson', async t => {
  const page = await fixture(t, 375, ['org.hallpass.general','org.hallpass.ai'])
  const first = 'ml-first-what-makes-a-system-learn'
  const next = 'ml-first-build-one-training-row'
  const requested = []
  page.on('request', request => {
    const path = new URL(request.url()).pathname
    if (path.startsWith('/data/lessons/')) requested.push(path)
  })
  await page.addInitScript(() => Object.defineProperty(navigator, 'gpu', {value:undefined}))
  await page.goto(origin + '/curriculum')
  const action = page.locator('.plate .btn-primary')
  const save = state => page.evaluate(state => {
    localStorage.setItem(window.hpKey('hallpass.practice.v1'), JSON.stringify(state))
  }, state)
  assert.equal(await action.getAttribute('href'), '/learn?id=' + lesson)
  await save({last:first, completed:[first]})
  await page.goto(origin + '/dashboard', {waitUntil:'commit'})
  await page.waitForURL(origin + '/curriculum')
  assert.equal(await action.getAttribute('href'), '/learn?id=' + next)
  assert.equal(await page.locator('#jump').inputValue(), 'ai')
  assert.match(await action.innerText(), /Continue · Build one training row/)
  assert(await action.evaluate(link => link.getBoundingClientRect().bottom <= innerHeight))
  assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth))
  if (process.env.HP_SHOTS) await page.screenshot({path:process.env.HP_SHOTS + '/returning-reader.png'})
  assert.equal(await page.locator('#resume a').getAttribute('href'), '/learn?id=' + first)
  assert.deepEqual(requested, [])
  await reach(page, '.plate .btn-primary')
  await page.keyboard.press('Enter')
  await page.locator('#task').waitFor()
  assert.deepEqual(requested, ['/data/lessons/' + next + '.json'])

  await page.goto(origin + '/curriculum?path=general')
  assert.equal(await action.getAttribute('href'), '/learn?id=' + lesson)
  await save({last:next, completed:[first], versions:{[first]:'older'}})
  await page.goto(origin + '/curriculum')
  assert.equal(await action.getAttribute('href'), '/learn?id=' + first)
  assert.equal(await page.locator('#resume a').getAttribute('href'), '/learn?id=' + first)
  const ids = await page.evaluate(async () => (await window.HallPass.catalog())
    .find(p => p.slug === 'ai').courses.flatMap(c => c.chapters.flatMap(h => h.lessons.map(l => l.id))))
  await save({last:next, completed:ids})
  await page.reload()
  assert.match(await action.innerText(), /Review · Build one training row/)
  assert.equal(await action.getAttribute('href'), '/learn?id=' + next)
  await save({last:'removed-lesson'})
  await page.reload()
  assert.equal(await action.getAttribute('href'), '/learn?id=' + lesson)
  assert.equal(await page.locator('#resume a').count(), 0)
})

test('dashboard header, backdrop and lesson panel stay graphite on Default and green on Evergreen', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t, 1400)
  async function check(name, evergreen) {
    await page.goto(origin + '/dashboard')
    await page.waitForURL(/#Dashboard\//)
    await page.locator('canvas:not(#workspace-guide)').waitFor({timeout:20000})
    await page.locator('#workspace-loading').waitFor({state:'detached'})
    // Sample broad surfaces away from the progress track, XP and illustrations.
    // Count pixels instead of comparing entire frames with animated artwork.
    const frame = await page.screenshot({path:process.env.HP_SHOTS && process.env.HP_SHOTS + '/' + name + '.png'})
    const samples = await page.evaluate(async data => {
      const image = new Image()
      image.src = 'data:image/png;base64,' + data
      await image.decode()
      const ctx = new OffscreenCanvas(image.width, image.height).getContext('2d')
      ctx.drawImage(image, 0, 0)
      function sample(x, y, w, h) {
        const pixels = ctx.getImageData(x, y, w, h).data
        let green = 0, neutral = 0
        for (let i=0; i<pixels.length; i+=4) {
          const r = pixels[i], g = pixels[i+1], b = pixels[i+2]
          if (g-r > 10 && b-r > 6) green++
          if (r >= 4 && r < 75 && Math.abs(r-g) <= 3 && Math.abs(r-b) <= 3) neutral++
        }
        return {green:green/(w*h), neutral:neutral/(w*h)}
      }
      return {header:sample(485,8,500,45), backdrop:sample(822,78,150,65), panel:sample(480,350,210,40)}
    }, frame.toString('base64'))
    for (const [area, sample] of Object.entries(samples)) {
      assert((evergreen ? sample.green : sample.neutral) > .85, name+' '+area+' '+JSON.stringify(sample))
    }
  }
  await check('default', false)
  await page.evaluate(() => localStorage.setItem(window.hpKey('hallpass.workspace.scheme'), 'grove'))
  await check('legacy-evergreen', true)
  // A saved Default with an old mint accent still has neutral surfaces.
  const save = settings => page.evaluate(settings => {
    localStorage.setItem(window.hpKey('hallpass.workspace.appearance'), JSON.stringify(settings))
  }, settings)
  await save({scheme:'default', accent:0xa1e4c8, texture:false, rewards:false})
  await check('returning-default', false)
  await save({scheme:'grove'})
  await check('evergreen', true)
  await save({scheme:'default'})
  await check('restored-default', false)
})

test('Curriculum finds a GPUI draft without last and respects the reader during late sync', async t => {
  const page = await fixture(t, 390, ['org.hallpass.general','org.hallpass.ai'])
  await page.goto(origin + '/curriculum')
  const action = page.locator('.plate .btn-primary')
  assert.equal(await action.getAttribute('href'), '/learn?id=' + lesson)
  const [general, ai] = await page.evaluate(async () => (await window.HallPass.catalog())
    .map(path => path.courses[0].chapters[0].lessons.slice(0,2)))
  const draft = (item, day) => ({
    exerciseId:item.exerciseId, revision:item.revision, started:true, text:'Private scratch work',
    savedAt:new Date(Date.UTC(2026, 11, day)).toISOString(),
  })
  const save = state => page.evaluate(state => {
    localStorage.setItem(window.hpKey('hallpass.practice.v1'), JSON.stringify(state))
    window.dispatchEvent(new CustomEvent('hp-cloud-change', {detail:{keys:Object.keys(state.drafts)}}))
  }, state)
  const drafts = {[ai[0].id]:draft(ai[0],2), [lesson]:draft(general[0],1)}
  await save({drafts})
  assert.equal(await action.getAttribute('href'), '/learn?id=' + ai[0].id)
  await page.reload()
  assert.equal(await page.locator('#resume a').getAttribute('href'), '/learn?id=' + ai[0].id)
  assert.equal(await page.getByText('Private scratch work').count(), 0)
  for (const invalid of [{started:false}, {revision:'old'}, {exerciseId:'old'}, {text:'  '}, {savedAt:'invalid'}]) {
    await save({drafts:{...drafts, [ai[0].id]:{...drafts[ai[0].id], ...invalid}, [ai[1].id]:draft(ai[1],3)}})
    assert.equal(await action.getAttribute('href'), '/learn?id=' + lesson)
  }

  await page.goto(origin + '/curriculum?path=ai')
  assert.equal(await action.getAttribute('href'), '/learn?id=' + ai[0].id)
  await action.focus()
  await save({drafts, last:lesson, completed:[ai[0].id]})
  assert(await action.evaluate(el => el === document.activeElement))
  await page.keyboard.press('Tab')
  await focused(page, '.plate summary')
  const search = page.getByRole('searchbox')
  await search.focus()
  await page.locator('.plate a[href="/learn?id='+ai[1].id+'"]').waitFor()
  assert(await search.evaluate(el => el === document.activeElement))
  await search.fill(ai[0].title)
  const preview = page.getByRole('button',{name:'Preview '+ai[0].title})
  await preview.click()
  await page.locator('#preview[open]').waitFor()
  await save({drafts, last:lesson})
  await page.keyboard.press('Escape')
  assert(await preview.evaluate(el => el === document.activeElement))
  assert.equal(await search.inputValue(), ai[0].title)
  await search.fill('')
  assert.equal(await action.getAttribute('href'), '/learn?id=' + ai[0].id)
})

test('Curriculum restores a valid draft in the selected second subject, preserving the first subject', async t => {
  const page = await fixture(t, 390, ['org.hallpass.general','org.hallpass.ai'])
  await page.goto(origin + '/curriculum')
  const action = page.locator('.plate .btn-primary')
  const resume = page.locator('#resume a')
  const [general, ai] = await page.evaluate(async () => (await window.HallPass.catalog())
    .map(path => path.courses[0].chapters[0].lessons.slice(0,2)))
  const state = {last:general[0].id, completed:[general[0].id], versions:{[general[0].id]:general[0].revision}}
  const draft = {exerciseId:ai[0].exerciseId, revision:ai[0].revision, started:true,
    text:'Private scratch work', savedAt:new Date().toISOString()}
  const save = (state, selected = 'ai') => page.evaluate(({state, selected}) => {
    localStorage.setItem(window.hpKey('hallpass.practice.v1'), JSON.stringify(state))
    localStorage.setItem(window.hpKey('hallpass.workspace.path'), selected)
  }, {state, selected})
  const selected = page.locator('#jump')

  // The selected AI path is still pristine until a current draft is saved.
  await save(state)
  await page.goto(origin + '/curriculum?path=ai')
  assert.equal(await action.innerText(), 'Start path →')
  assert.equal(await action.getAttribute('href'), '/learn?id=' + ai[0].id)
  await save({...state, drafts:{[ai[0].id]:draft}})
  await page.goto(origin + '/curriculum')
  assert.equal(await selected.inputValue(), 'ai')
  assert.match(await action.innerText(), /Continue · What makes a system learn/)
  assert.equal(await resume.getAttribute('href'), '/learn?id=' + ai[0].id)
  assert.match(await page.locator('#resume').innerText(), /Saved draft/i)
  await page.reload()
  assert.equal(await resume.getAttribute('href'), '/learn?id=' + ai[0].id)
  assert.equal(await page.getByText('Private scratch work').count(), 0)
  await reach(page, '.plate .btn-primary')
  await page.keyboard.press('Enter')
  await page.locator('#task').waitFor()
  assert.match(page.url(), new RegExp(ai[0].id + '$'))

  await page.goto(origin + '/curriculum?path=general')
  assert.equal(await selected.inputValue(), 'general')
  assert.equal(await action.getAttribute('href'), '/learn?id=' + general[1].id)
  assert.match(await action.innerText(), /Continue · Units Are Part of the Number/i)

  // Opening a different subject in the reader wins over the previous GPUI selection.
  // The fixture rejects the first load of General, which must not change resume.
  await page.goto(origin + '/learn?id=' + general[0].id)
  await page.locator('#retry-lesson').waitFor()
  const chosen = () => page.evaluate(() => localStorage.getItem(window.hpKey('hallpass.workspace.path')))
  assert.equal(await chosen(), 'ai')
  await page.locator('#retry-lesson').click()
  await page.locator('#lesson-start').waitFor()
  assert.equal(await chosen(), 'general')
  await page.goto(origin + '/curriculum')
  assert.equal(await selected.inputValue(), 'general')
  assert.equal(await resume.getAttribute('href'), '/learn?id=' + general[0].id)
  assert.equal(await page.evaluate(id => JSON.parse(localStorage.getItem(
    window.hpKey('hallpass.practice.v1'))).drafts[id]?.text, ai[0].id), draft.text)

  // Do not resume a stale or locked draft, or override an actual same-subject visit.
  await save({...state, drafts:{[ai[0].id]:{...draft, revision:'older'}, [ai[1].id]:{
    ...draft, exerciseId:ai[1].exerciseId, revision:ai[1].revision,
  }}})
  await page.goto(origin + '/curriculum')
  assert.equal(await selected.inputValue(), 'general')
  assert.equal(await resume.getAttribute('href'), '/learn?id=' + general[0].id)
  await save({...state, drafts:{[ai[0].id]:draft}}, 'general')
  await page.reload()
  assert.equal(await resume.getAttribute('href'), '/learn?id=' + general[0].id)
})

test('confirmed reader cleanup removes only this profile’s private editor copies and refreshes recovery', async t => {
  const page = await fixture(t)
  const copies = 'hallpass.workspace.open-drafts.'
  const mine = copies + actor
  const other = copies + 'f'.repeat(64)
  const backup = 'hallpass.practice.v1.' + actor + '.corrupt-backup'
  await page.goto(origin + '/learn?id=' + lesson)
  await page.locator('#retry-lesson').click()
  await page.locator('#lesson-start').waitFor()
  await page.evaluate(async ({ mine, other, backup, lesson }) => {
    await window.hpCloudReady
    localStorage.setItem(mine, JSON.stringify({ 'open-test': { key: lesson, alternate: { text: 'private edit' } } }))
    localStorage.setItem(other, 'another profile')
    localStorage.setItem(backup, 'old practice')
    await window.hpDraftRecovery.refresh()
  }, { mine, other, backup, lesson })
  const button = page.locator('[data-draft-recovery]').first()
  assert.match(await button.textContent(), /\(1\)/)
  // Click as soon as the other tab exposes recovery, before the rest of
  // startup finishes. An IndexedDB request can still be reading queued edits.
  await page.addInitScript(() => {
    if (window.name !== 'review') return
    const observer = new MutationObserver(() => {
      const open = document.querySelector('[data-draft-recovery]:not([hidden])')
      if (!open) return
      observer.disconnect()
      open.click()
    })
    observer.observe(document, {subtree:true, childList:true, attributes:true, attributeFilter:['hidden']})
  })
  await page.evaluate(() => {
    const frame = document.createElement('iframe')
    frame.name = 'review'
    frame.src = location.href
    document.body.append(frame)
  })
  await page.waitForFunction(() => window.frames.review?.hpDraftRecovery)
  const review = page.frame({name:'review'})
  await review.locator('#hp-draft-recovery').waitFor()
  await page.locator('.draft-box summary').click()
  const clear = page.locator('#clear-practice')
  await clear.click()
  assert.match(await page.locator('#draft-status').innerText(), /private draft copies/)
  assert.match(await page.locator('#draft-status').innerText(), /Queued changes/)
  assert.equal(await page.evaluate(async () => (await hpDraftRecovery.list()).length), 1)
  await clear.click()
  await page.waitForFunction(() => document.querySelector('[data-draft-recovery]').hidden)
  await review.locator('#hp-draft-recovery').waitFor({state:'detached'})
  await review.waitForFunction(() => document.querySelector('[data-draft-recovery]').hidden)
  assert.deepEqual(await page.evaluate(async ({mine, other, backup}) => ({
    mine: localStorage.getItem(mine), other: localStorage.getItem(other),
    backup: localStorage.getItem(backup), entries: await hpDraftRecovery.list(),
  }), {mine, other, backup}), {mine:null, other:'another profile', backup:null, entries:[]})
  await page.reload()
  assert.deepEqual(await page.evaluate(async () => {
    await window.hpCloudReady
    return hpDraftRecovery.list()
  }), [])
})
