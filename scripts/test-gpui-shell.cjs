// Only run against a local disposable instance with the loopback test IdP.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const origin = 'http://127.0.0.1:' + (process.env.HP_TEST_ALT_PORT === '1' ? 17402 : 7402)
  const provider = await fetch('http://127.0.0.1:7411/.well-known/openid-configuration')
  assert.equal((await provider.json()).issuer,'http://127.0.0.1:7411')
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  const page = await browser.newPage({ viewport: { width: 1400, height: 880 } })
  page.setDefaultTimeout(10000)
  const errors = [],
    lessons = []
  let loads = 0
  page.on('pageerror', (e) => errors.push(e.message))
  page.on('request', req => {
    const url = new URL(req.url())
    if (url.pathname.startsWith('/data/lessons/')) lessons.push(url.pathname)
    if (url.pathname === '/gpui/hall_bg.wasm') loads++
  })
  const click = async (x, y) => {
    await page.mouse.click(x, y)
    await page.waitForTimeout(260)
  }
  const expectPage = async (name) =>
    page.waitForURL((url) => url.hash.startsWith('#' + encodeURIComponent(name) + '/'))
  try {
    await page.goto(origin + '/api/auth/login?next=/dashboard')
    await page.waitForURL('**/dashboard#Marketplace//0/')
    await page.locator('canvas:not(#workspace-guide)').waitFor()
    await page.waitForTimeout(1400)
    await click(395, 410) // 3 litres
    await click(515, 496) // Install General Education
    await page.waitForFunction(() => window.hpLibrary.installedIds().has('org.hallpass.general'))
    await click(97, 132)
    await expectPage('Dashboard')
    await page.locator('canvas:not(#workspace-guide)').waitFor()
    await page.waitForTimeout(1400)
    await click(100, 180)
    await expectPage('Study plan')
    await click(85, 226)
    await expectPage('Paths')
    await click(100, 315)
    await expectPage('Guide')
    await click(1299, 32)
    await expectPage('Settings')
    const pref = (name) => page.evaluate((name) => localStorage.getItem(window.hpKey(name)), name)
    await click(731, 256)
    assert(JSON.parse(await pref('hallpass.desk.v1')).plan.goal > 0)
    await click(697, 335) // Guide tab
    for (const [name, x] of Object.entries({
      kip: 500,
      byte: 630,
      puff: 695,
      sol: 750,
      wisp: 445,
      luma: 561,
    })) {
      await click(x, 457)
      assert.equal(JSON.parse(await pref('hallpass.workspace.crew')).selected, name)
    }
    await click(560, 505)
    assert(JSON.parse(await pref('hallpass.workspace.crew')).luma)
    await click(100, 315)
    await expectPage('Guide')
    await page.goBack()
    await expectPage('Settings')
    assert.equal(await page.title(), 'Settings · Hall Pass')
    await page.goForward()
    await expectPage('Guide')
    await page.evaluate(() => {
      location.hash = 'Lessons/general/0/ge01-units-and-conversions'
    })
    await page.waitForTimeout(300)
    assert.deepEqual(lessons, [], 'locked lessons stay closed')
    await click(100, 133)
    await expectPage('Dashboard')
    await click(352, 362)
    await page.waitForURL(/ge01-arithmetic-with-meaning/)
    await page.waitForTimeout(300)
    assert.deepEqual(lessons, ['/data/lessons/ge01-arithmetic-with-meaning.json'])
    assert.equal(loads, 1)
    await page.goBack()
    await page.setViewportSize({ width: 390, height: 840 })
    await page.waitForTimeout(400)
    await click(29, 28)
    await click(84, 251)
    await expectPage('Guide')
    assert.deepEqual(errors, [])
    await page.addInitScript(() => Object.defineProperty(navigator, 'gpu', { value: undefined }))
    await page.goto(origin + '/dashboard').catch((e) => {
      if (!e.message.includes('interrupted')) throw e
    })
    await page.waitForURL('**/curriculum')
    await page.locator('.plate a.btn-primary').waitFor()
    assert.equal(loads, 1)
    const id = 'ge01-arithmetic-with-meaning'
    await page.evaluate(async id => {
      const lesson = await (await fetch('/data/lessons/' + id + '.json')).json()
      const key = window.hpKey('hallpass.practice.v1')
      const state = JSON.parse(localStorage.getItem(key) || '{}')
      state.drafts ??= {}
      state.drafts[id] = {exerciseId:lesson.exercise.id, revision:lesson.revision, text:'37'}
      localStorage.setItem(key, JSON.stringify(state))
    }, id)
    await page.goto(origin + '/dashboard#Lessons/general/0/' + id).catch(error => {
      if (!error.message.includes('interrupted')) throw error
    })
    await page.waitForURL('**/learn?id=' + id)
    await page.getByRole('button',{name:'Restore saved draft'}).press('Enter')
    assert.equal(await page.locator('[name=answer]').first().inputValue(), '37')
    console.log(
      'Authenticated GPUI navigation, history, guide preferences, lesson locks, mobile menu and HTML fallback passed',
    )
  } catch (e) {
    console.error(page.url().split('#').pop(), errors)
    await page.screenshot({ path: '.build/gpui-shell-error.png' })
    throw e
  } finally {
    await browser.close()
  }
})()
