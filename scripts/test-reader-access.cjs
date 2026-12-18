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
async function fixture(t, width = 1366) {
  const browser = await chromium.launch(process.env.CI ? {} : { channel:'chrome' })
  const page = await browser.newPage({viewport:{width,height:880},reducedMotion:'reduce'})
  const failures = []
  t.after(async () => {
    await browser.close()
    assert.deepEqual(failures, [])
  })
  page.setDefaultTimeout(5000)
  await page.addInitScript(actor => {
    if (window !== window.top || location.origin !== 'https://study.test') return
    localStorage.setItem('hallpass.library.v1.' + actor, JSON.stringify(['org.hallpass.general']))
  }, actor)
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
    if (path === '/workspace' || path === '/learn') {
      const html = await readFile('website/.study'+path+'.html', 'utf8')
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
  await reach(page, '#recovery-edit')
  await page.keyboard.press('Enter')
  await focused(page, '[name=answer]')
  await page.keyboard.press('ControlOrMeta+a')
  await page.keyboard.type('900')
  await page.keyboard.press('Enter')
  assert.match(await status.innerText(), /Correct/)
  await reach(page,'#record')
  await page.keyboard.press('Enter')
  await focused(page,'#onward a')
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

test('keyboard route survives graphics startup and opens the same lesson', {
  skip: process.platform !== 'darwin' && 'Requires the Mac Chrome WebGPU release environment',
}, async t => {
  const page = await fixture(t)
  await page.goto(origin + '/workspace#Lessons/general/0/' + lesson)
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
  await page.waitForFunction(canvas => canvas.offsetWidth > 90 && canvas.offsetWidth < 200, original)
  for (const [id,x] of [[1,500],[3,621],[4,687],[5,744],[0,445],[2,561]]) {
    await page.mouse.click(x,543)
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
