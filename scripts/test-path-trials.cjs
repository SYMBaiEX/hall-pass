// Run after website/sync.sh. The anonymous fixture serves local generated assets only.
const {test} = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const {chromium} = require('playwright')

const origin = 'https://test.local'

// Capture the value offered to the clipboard inside the disposable page. This
// verifies the share payload without changing the operating system clipboard.
async function shareFixture(page) {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: {
        writeText: async text => {
          if (window.denyQuestionCopy) throw new Error('Clipboard denied in fixture')
          window.copiedQuestion = text
        },
      },
    })
  })
}

async function journey(browser, width) {
  const page = await browser.newPage({
    viewport: {width, height: 850},
    reducedMotion: 'reduce',
    serviceWorkers: 'block',
  })
  page.setDefaultTimeout(6000)
  const errors = [], requests = []
  page.on('pageerror', error => errors.push(error.message))
  await shareFixture(page)
  await page.route('**/*', route => {
    const url = new URL(route.request().url())
    if (url.origin !== origin) return route.abort()
    if (url.pathname === '/auth/options') {
      return route.fulfill({json:{hosted:true, direct:true, signedIn:false}})
    }
    if (url.pathname.startsWith('/api/') || url.pathname.startsWith('/data/lessons/')) {
      requests.push(url.pathname)
      return route.fulfill({status:401, json:{}})
    }
    const path = 'website/public' + (url.pathname === '/' ? '/index' : url.pathname)
      + (url.pathname.includes('.') ? '' : '.html')
    if (!fs.existsSync(path)) return route.fulfill({status:404, body:''})
    return route.fulfill({path})
  })

  try {
    await page.goto(origin + '/paths#try-ai')
    const trial = page.locator('#try-subject')
    const button = name => trial.getByRole('button', {name, exact:true})
    const press = name => button(name).press('Enter')
    const feedback = trial.locator('.sample-feedback')
    const diagram = () => trial.locator('img.sample-art').getAttribute('src')
    const noOverflow = async () => assert(await page.evaluate(() =>
      document.documentElement.scrollWidth <= innerWidth + 1
    ), 'The trial page must fit at ' + width + 'px')
    const storage = () => page.evaluate(() => ({
      local: Object.fromEntries(Object.entries(localStorage)),
      session: Object.fromEntries(Object.entries(sessionStorage)),
    }))

    await trial.getByRole('heading', {name:'A missed storm'}).waitFor()
    assert.equal(await button('AI').getAttribute('aria-pressed'), 'true')
    assert.equal(await button('One saves the report').getAttribute('aria-pressed'), 'false')
    assert.equal(await button('One adjusts its predictions').getAttribute('aria-pressed'), 'false')
    const initial = await storage()
    const firstDiagram = await diagram()
    await noOverflow()

    await press('One saves the report')
    assert.equal(await button('One saves the report').getAttribute('aria-pressed'), 'true')
    assert.match(await feedback.innerText(), /A log keeps evidence.*affect the next forecast/)
    const wrongDiagram = await diagram()
    assert.notEqual(wrongDiagram, firstDiagram, 'A wrong prediction should change the illustration')

    await press('One adjusts its predictions')
    assert.equal(await button('One adjusts its predictions').getAttribute('aria-pressed'), 'true')
    assert.match(await feedback.innerText(), /uses the missed storm to change how it predicts/)
    const solvedDiagram = await diagram()
    assert.notEqual(solvedDiagram, wrongDiagram, 'A corrected prediction should change the illustration')
    const target = trial.getByRole('link', {name:'Explore Artificial Intelligence', exact:true})
    await target.waitFor()
    await noOverflow()

    await press('Try a twist')
    await trial.getByText('The app predicts rain tomorrow. How can you check whether that new forecast holds up?', {exact:true}).waitFor()
    assert(await button('Compare it with tomorrow’s weather').evaluate(el => el === document.activeElement),
      'Moving to the twist should focus its first answer')
    await press('Count saved reports')
    assert.match(await feedback.innerText(), /What would tell you if it got the weather right/)
    await press('Compare it with tomorrow’s weather')
    assert.match(await feedback.innerText(), /tested a prediction against what happened/)
    assert.equal(await button('Compare it with tomorrow’s weather').getAttribute('aria-pressed'), 'true')
    const solvedTwist = await diagram()
    await noOverflow()

    await press('Back to example')
    assert.equal(await diagram(), solvedDiagram)
    assert.equal(await button('One adjusts its predictions').getAttribute('aria-pressed'), 'true')
    await press('Math')
    await trial.getByRole('heading', {name:'How much water is left?'}).waitFor()
    await press('AI')
    await trial.getByRole('heading', {name:'A missed storm'}).waitFor()
    assert.equal(await button('One adjusts its predictions').getAttribute('aria-pressed'), 'true')
    await press('Try a twist')
    assert.equal(await diagram(), solvedTwist, 'Switching subjects must preserve the twist result')
    assert.equal(await button('Compare it with tomorrow’s weather').getAttribute('aria-pressed'), 'true')
    await press('Back to example')

    await press('Copy question link')
    await page.waitForFunction(() => !!window.copiedQuestion)
    assert.equal(await page.evaluate(() => window.copiedQuestion), origin + '/paths#try-ai')
    await trial.getByText('Question link copied.', {exact:true}).waitFor()
    assert.deepEqual(await storage(), initial, 'Trying and sharing an example must leave browser storage unchanged')
    assert.deepEqual(requests, [], 'Anonymous examples must not request accounts or lesson data')

    await target.press('Enter')
    await page.waitForURL(origin + '/paths#ai')
    const related = page.locator('#ai')
    await related.waitFor()
    await page.waitForFunction(() => {
      const path = document.querySelector('#ai')
      const rect = path.getBoundingClientRect()
      return path.open && rect.bottom > 0 && rect.top < innerHeight
    })
    assert.match(await related.innerText(), /Artificial Intelligence/)
    const cloud = related.getByRole('link', {name:'View in Hall Pass Cloud', exact:true})
    const desktop = related.getByRole('link', {name:'Study free on desktop', exact:true})
    assert.equal(await cloud.getAttribute('href'), '/curriculum?path=ai')
    assert.equal(await desktop.getAttribute('href'), '/install?path=ai')
    await noOverflow()

    await page.evaluate(() => { window.pathHeader = document.querySelector('.topbar') })
    await desktop.press('Enter')
    const installer = origin + '/install?path=ai'
    await page.waitForURL(url => url.pathname === '/install' && url.searchParams.get('path') === 'ai')
    const handoff = page.locator('#path-handoff')
    async function verifyHandoff() {
      await handoff.waitFor()
      const text = await handoff.innerText()
      assert.match(text, /Artificial Intelligence/)
      assert.match(text, /Machine Learning Foundations/)
      assert.equal(new URL(page.url()).searchParams.get('path'), 'ai')
      assert.equal(await page.locator('[data-browser-study]').getAttribute('href'), '/curriculum?path=ai')
      await noOverflow()
    }
    await verifyHandoff()
    assert(await page.evaluate(() => window.pathHeader === document.querySelector('.topbar')),
      'The public header should survive the handoff to the installer')
    for (const platform of ['windows', 'linux', 'silicon']) {
      await page.locator('[data-desktop-platform] button[aria-controls=' + platform + ']').press('Enter')
      await page.waitForURL(installer + '#' + platform)
      assert(await page.locator('#' + platform).isVisible())
      await verifyHandoff()
    }
    await page.reload()
    await verifyHandoff()
    for (const query of ['path=not-a-real-path', 'path=ai&path=general']) {
      await page.goto(origin + '/install?' + query)
      await page.locator('[data-desktop-platform] button').first().waitFor()
      assert(!await handoff.isVisible(), 'Unknown or conflicting paths should leave the ordinary installer usable')
      assert.equal(await page.locator('[data-browser-study]').getAttribute('href'), '/learn')
      assert.equal(await page.locator('[data-desktop-platform] button[aria-pressed=true]').count(), 1)
    }
    await noOverflow()

    // A fresh document at the copied URL restores only the subject, never answers.
    await page.goto(origin + '/paths#try-ai')
    await page.reload()
    await trial.getByRole('heading', {name:'A missed storm'}).waitFor()
    assert.equal(await button('One adjusts its predictions').getAttribute('aria-pressed'), 'false')
    assert.equal(await feedback.count(), 0)

    if (width === 390) {
      // Reuse this page to verify that the public teacher handoff keeps the
      // site shell alive and that browser history revisits the same attempt.
      await page.goto(origin + '/teachers')
      await page.evaluate(() => { window.teacherHeader = document.querySelector('.topbar') })
      const mathLab = page.getByRole('link', {name:'Open math lab', exact:true})
      assert.equal(await mathLab.getAttribute('href'), '/paths#lab-math')
      const example = page.getByRole('link', {name:'tank example', exact:true})
      assert.equal(await example.getAttribute('href'), '/paths#try-math')
      await example.press('Enter')
      await page.waitForURL(origin + '/paths#try-math')
      await trial.getByRole('heading', {name:'How much water is left?'}).waitFor()
      assert(await page.evaluate(() => window.teacherHeader === document.querySelector('.topbar')),
        'The teacher link should navigate within the public shell')
      await press('2 litres')
      assert.equal(await button('2 litres').getAttribute('aria-pressed'), 'true')
      await press('AI')
      await page.waitForURL(origin + '/paths#try-ai')
      await trial.getByRole('heading', {name:'A missed storm'}).waitFor()
      await page.goBack()
      await page.waitForURL(origin + '/paths#try-math')
      await trial.getByRole('heading', {name:'How much water is left?'}).waitFor()
      assert.equal(await button('2 litres').getAttribute('aria-pressed'), 'true')
      await page.goForward()
      await page.waitForURL(origin + '/paths#try-ai')
      await trial.getByRole('heading', {name:'A missed storm'}).waitFor()
      await page.evaluate(() => { window.denyQuestionCopy = true })
      await press('Copy question link')
      const fallback = trial.getByLabel('Copy this question link')
      await fallback.waitFor()
      assert.equal(await fallback.inputValue(), origin + '/paths#try-ai')
      assert(await fallback.evaluate(el => el.readOnly && el === document.activeElement
        && el.selectionStart === 0 && el.selectionEnd === el.value.length),
      'Denied clipboard access should expose and select the answer-free link')
      await trial.getByText('Select and copy the link above.', {exact:true}).waitFor()

      await page.setViewportSize({width:320, height:844})
      await page.goto(origin + '/paths')
      await page.reload()
      await trial.getByRole('heading', {name:'How much water is left?'}).waitFor()
      const lastAnswer = button('5 litres')
      assert(await lastAnswer.evaluate(el => {
        const box = el.getBoundingClientRect()
        return box.top >= 0 && box.bottom <= innerHeight
          && box.left >= 0 && box.right <= innerWidth
      }), 'All initial Math answers should be fully visible at 320 × 844 without scrolling')
      await noOverflow()
    }
    assert.deepEqual(errors, [])
  } finally {
    await page.close()
  }
}

test('public subject trials teach, preserve session answers and share only the question', async t => {
  const browser = await chromium.launch(process.env.CI ? {} : {channel:'chrome'})
  t.after(() => browser.close())
  for (const width of [390, 1440]) await journey(browser, width)
  const plain = await browser.newPage({javaScriptEnabled:false, viewport:{width:320,height:844}})
  await plain.route('**/*', route => {
    const url = new URL(route.request().url())
    if (url.origin !== origin) return route.abort()
    if (url.pathname === '/paths') return route.fulfill({path:'website/public/paths.html'})
    if (url.pathname.endsWith('.css')) return route.fulfill({path:'website/public'+url.pathname})
    return route.abort()
  })
  await plain.goto(origin + '/paths#try-math')
  const math = plain.locator('#try-math')
  await math.locator(':scope > summary').press('Enter')
  assert.match(await math.innerText(), /8 litres/)
  assert.doesNotMatch(await math.innerText(), /pump took 6 litres/)
  await math.getByText('Check your answer', {exact:true}).press('Enter')
  assert.match(await math.innerText(), /pump took 6 litres/)
  assert(await plain.locator('.trial-tools').isHidden())
  await plain.close()
})
