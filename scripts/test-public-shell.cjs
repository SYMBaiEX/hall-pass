// Run after sh website/sync.sh. Auth responses and accounts here are fixtures only.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const origin = 'https://test.local'

async function check(browser, width, reduced = false) {
  const page = await browser.newPage({
    viewport: { width, height: 850 },
    reducedMotion: reduced ? 'reduce' : 'no-preference',
  })
  const errors = [],
    workers = []
  let calls = 0, signedIn = false
  const updates = []
  let filmRequests = 0
  page.on('request', (request) => {
    if (request.url() === origin + '/films/learn-with-wisp.mp4') filmRequests++
  })
  page.setDefaultTimeout(7000)
  page.on('pageerror', (e) => errors.push(e.message))
  page.on('worker', (worker) => workers.push(worker))
  await page.route('**/*', (route) => {
    const url = new URL(route.request().url())
    const path = url.pathname
    if (url.origin !== origin) return route.abort()
    if (path === '/auth/options')
      return route.fulfill({ json: { hosted: true, direct: true, signedIn } })
    if (path === '/api/request-access') {
      updates.push(route.request().postDataJSON())
      return route.fulfill({ json: { ok: true } })
    }
    if (path === '/api/auth/login') {
      calls++
      return route.fulfill({ status: 401, json: {} })
    }
    if (path.startsWith('/api/')) return route.fulfill({ status: 401, json: {} })
    const file = 'website/public' + (path === '/' ? '/index' : path) + (path.includes('.') ? '' : '.html')
    if (!fs.existsSync(file)) {
      errors.push(path)
      return route.fulfill({ status: 404, body: '' })
    }
    return route.fulfill({ path: file })
  })
  // The public header survives route changes. A page stylesheet must not
  // replace the neutral chrome or the type used for the Hall Pass wordmark.
  async function verifyHeader(path) {
    const styles = await page.locator('.topbar').evaluate(header => {
      const style = selector => getComputedStyle(header.querySelector(selector))
      const bar = style('.nav-inner')
      const mast = style('.mast')
      const button = style('.nav-try')
      return {
        type: mast.fontFamily.split(',')[0],
        weight: mast.fontWeight,
        height: bar.height,
        radius: bar.borderRadius,
        surface: bar.backgroundImage,
        action: button.backgroundImage,
        ink: button.color,
      }
    })
    assert.equal(styles.type, 'Geist', path)
    assert.equal(styles.weight, '600', path)
    const small = page.viewportSize().width <= 920
    assert.equal(styles.height, small ? '56px' : '62px', path)
    assert.equal(styles.radius, small ? '19px' : '22px', path)
    assert.match(styles.surface, /linear-gradient.*38, 38, 38.*16, 16, 16/, path)
    assert.match(styles.action, /linear-gradient.*255, 255, 255.*221, 221, 221/, path)
    assert.equal(styles.ink, 'rgb(16, 16, 16)', path)
  }
  await page.goto(origin + '/')
  await verifyHeader('/')
  // Outside requests are blocked here, as they can be by a content blocker.
  const launch = page.getByRole('link', { name: 'Find us on Product Hunt ↗' })
  await launch.waitFor()
  const destination = new URL(await launch.getAttribute('href'))
  assert.equal(destination.origin + destination.pathname, 'https://www.producthunt.com/products/hall-pass')
  assert.equal(await launch.getAttribute('target'), '_blank')
  if (width === 1440) {
    await page.setViewportSize({ width: 820, height: 1180 })
    await page.evaluate(() => document.fonts.ready)
    await verifyHeader('tablet')
    const link = await page.locator('.intro .study-options').boundingBox()
    const controls = await page.locator('.hero .console').boundingBox()
    assert(link.y + link.height < controls.y, 'The companion controls must leave the study links clear')
    await page.setViewportSize({ width, height: 850 })
  }
  const canvas = page.locator('canvas[data-actor]')
  await page.locator('[data-guide=byte]').click()
  if (!reduced) await page.locator('canvas[data-actor=byte]').waitFor()
  await page.evaluate(() => {
    window.previousMain = document.querySelector('main')
    window.initialGuide = document.querySelector('#guides')
    window.initialRig = document.querySelector('canvas[data-actor]')
  })
  async function verify(path) {
    await page.waitForURL(origin + path)
    // History updates the URL before the new document and styles have arrived.
    await page.waitForFunction(() => document.querySelector('main') !== window.previousMain)
    await page.evaluate(() => { window.previousMain = document.querySelector('main') })
    assert.equal(await page.locator('main').getAttribute('tabindex'), '-1', path)
    assert(
      await page.evaluate(
        () =>
          window.initialGuide === document.querySelector('#guides') &&
          window.initialRig === document.querySelector('canvas[data-actor]'),
      ),
      path,
    )
    assert.equal(workers.length, reduced ? 0 : 1, path)
    assert.equal(await page.locator('main').count(), 1)
    await verifyHeader(path)
    const url = new URL(path, origin)
    const current = url.pathname.startsWith('/blog/') ? '/blog' : url.pathname
    const headerLink = page.locator('.nav-set .drop a[href="' + current + '"]')
    if (await headerLink.count()) {
      const section = await headerLink.evaluate((a) => a.closest('.nav-set').querySelector('button').textContent)
      assert.equal(await page.locator('#site-directory').getAttribute('aria-label'), section, path)
      const active = current === url.pathname ? 'page' : 'location'
      assert.equal(await headerLink.getAttribute('aria-current'), active, path)
      const selected = page.locator('#site-directory [aria-current]')
      assert.equal(await selected.getAttribute('href'), current, path)
      assert.equal(await selected.getAttribute('aria-current'), active, path)
      const toggle = page.locator('.directory > button')
      if (await toggle.isVisible()) {
        await toggle.click()
        await selected.waitFor()
        await page.keyboard.press('Escape')
        assert.equal(await toggle.getAttribute('aria-expanded'), 'false')
      } else await selected.waitFor()
    } else assert.equal(await page.locator('.directory').count(), 0, path)
    assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth), path)
  }
  async function visit(path) {
    const a = page.locator('a[href="' + path + '"]').first()
    await a.evaluate((el) => el.click())
    await verify(path)
  }
  const menu = page.locator('.nav-toggle')
  if (await menu.isVisible()) await menu.click()
  const learn = page.locator('.nav-set button').first()
  await learn.press('ArrowDown')
  assert.equal(await learn.getAttribute('aria-expanded'), 'true')
  assert(
    await page
      .locator('.drop a')
      .first()
      .evaluate((a) => document.activeElement === a),
  )
  await page.keyboard.press('Escape')
  assert(await learn.evaluate((el) => document.activeElement === el))
  await learn.press('Enter')
  await page.locator('header a[href="/paths"]').click()
  await verify('/paths')
  const search = page.locator('.path-search input')
  const cards = page.locator('.path-plate:visible')
  const order = () => cards.evaluateAll(nodes => nodes.map(node => node.id))
  const original = await order()
  for (const [term, id] of [[' AI ', 'ai'], ['CS', 'computing'], ['coding', 'full-stack'], ['Artificial   Intelligence', 'ai']]) {
    await search.fill(term)
    assert.equal((await order())[0], id)
    assert(await page.locator('#' + id).evaluate(el => el.open))
    await page.keyboard.press('Tab')
    assert(await page.locator('#' + id + ' summary').evaluate(el => el === document.activeElement))
  }
  await search.fill('AI')
  assert.deepEqual(await order(), ['ai','agents','vibe'])
  assert.equal(await page.locator('#ai li:visible').count(), 9)
  assert.equal(await page.locator('#ai').getByRole('link', {name:'Study free on desktop', exact:true}).getAttribute('href'), '/install?path=ai')
  assert.equal(await page.locator('#ai').getByRole('link', {name:'View in Hall Pass Cloud', exact:true}).getAttribute('href'), '/curriculum?path=ai')
  await search.fill('AI storm')
  assert.deepEqual(await order(), ['ai'])
  assert.deepEqual(await page.locator('#ai li:visible span').allTextContents(), ['Build a Storm Alert'])
  await page.keyboard.press('Tab')
  assert(await page.locator('#ai summary').evaluate(el => el === document.activeElement))
  await search.fill('frontier retriever')
  assert.deepEqual(await order(), ['ai'])
  assert.deepEqual(await page.locator('#ai li:visible span').allTextContents(), ['Build a Local Retriever'])
  await search.fill('AI MCP')
  assert.deepEqual(await order(), ['agents'])
  await search.fill('AI observatory')
  assert.deepEqual(await order(), ['agents'])
  await search.fill('poetry')
  assert.deepEqual(await order(), ['general'])
  await search.fill('')
  assert.deepEqual(await order(), original)
  await page.locator('.escort').click()
  await page.locator('.guide-options button').filter({ hasText: 'Luma' }).click()
  if (!reduced) await page.locator('.escort canvas[data-actor=luma]').waitFor()
  await visit('/teachers')
  await page.locator('#compare-drafts').click()
  await page.locator('#alex-revision').waitFor()
  const tank = page.getByRole('link', {name:'Open the water tank exercise in General Education'})
  assert.equal(await tank.getAttribute('href'), '/learn?id=ge01-arithmetic-with-meaning')
  const requirements = await tank.evaluate(el => el.parentElement.innerText)
  assert.match(requirements, /sign in.*install/is)
  assert.match(requirements, /written work.*units.*answer box.*just the number/is)
  assert(!errors.some(path => path.startsWith('/data/')))
  const prompt = page.locator('#different-tank')
  const reveal = page.locator('summary', {hasText:'Show the worked example'})
  const equation = page.getByText('60 − (4 × 6) + 8 = 44 L')
  assert(await equation.isHidden())
  await tank.focus()
  await page.keyboard.press('Tab')
  assert(await reveal.evaluate(el => el === document.activeElement))
  async function captureTank(state) {
    await prompt.evaluate(el => window.scrollBy({top:el.getBoundingClientRect().top - 144, behavior:'instant'}))
    assert(await prompt.evaluate(el => {
      const box = el.getBoundingClientRect()
      return el.contains(document.elementFromPoint(box.left + 10, box.top + 10))
    }), 'Tank heading is visible below the sticky navigation')
    if (state === 'answer') assert(await equation.evaluate(el => el.getBoundingClientRect().bottom <= innerHeight))
    if (process.env.HP_TRANSFER_SHOTS)
      await page.screenshot({path:process.env.HP_TRANSFER_SHOTS + '/' + width + '-' + state + '.png'})
  }
  await captureTank('question')
  await page.keyboard.press('Enter')
  await equation.waitFor()
  assert(await equation.evaluate(el => el.parentElement.scrollWidth <= el.parentElement.clientWidth))
  assert(await reveal.evaluate(el => el === document.activeElement))
  await captureTank('answer')
  await page.keyboard.press('Space')
  assert(await equation.isHidden())
  assert.equal(page.url(),origin+'/teachers')
  const sharedLesson = '/sample-lesson?circles=24&angle=14#demo'
  async function checkFlower(circles, angle, feedback) {
    assert.equal(await page.locator('#count').inputValue(), String(circles))
    assert.equal(await page.locator('#turn').inputValue(), String(angle))
    assert.equal(await page.locator('.drawing-curves path').count(), circles)
    assert.equal(await page.locator('.drawing-curves path').nth(1).getAttribute('transform'), `rotate(-${angle})`)
    assert.equal(await page.locator('#feedback').textContent(), feedback)
  }
  await visit('/connect-mcp')
  await page.getByRole('button', { name: 'Server URL' }).press('ArrowRight')
  const command = page.locator('#codex pre')
  await command.waitFor()
  assert(await command.evaluate((pre) => pre.scrollWidth <= pre.clientWidth), 'Codex command fits the panel')
  await page.keyboard.press('Tab')
  assert.equal(await page.evaluate(() => document.activeElement.getAttribute('href')), sharedLesson)
  await page.keyboard.press('Enter')
  await page.waitForURL(origin + sharedLesson)
  assert.equal(await page.evaluate(() => document.activeElement.id), 'demo')
  await page.keyboard.press('Tab')
  assert(await page.locator('#console [type="reset"]').evaluate((button) => document.activeElement === button))
  await verify(sharedLesson)
  await checkFlower(24, 14, '24 turns of 14° leave a 24° gap.')
  await page.locator('#console [type="reset"]').click()
  await page.waitForFunction(() => document.querySelector('#demo figcaption span').textContent === '288°')
  await checkFlower(24, 12, '24 turns of 12° leave a 72° gap.')
  await page.goBack()
  await verify('/connect-mcp#codex')
  await page.goBack()
  await verify('/teachers')
  await visit('/sample-lesson')
  await page.locator('#turn').fill('15')
  await page.locator('#draw').click()
  await page.locator('#continue').waitFor()
  await page.goBack()
  await verify('/teachers')
  await page.goForward()
  await verify('/sample-lesson')
  await visit('/companions')
  assert.equal(await page.locator('main h1 span').textContent(), await page.locator('.quiz-host strong').textContent())
  await page.locator('.quiz-hint').click()
  await page.locator('.quiz-options').getByRole('button', { name: '16' }).click()
  assert.equal(await page.locator('.quiz-options .correct').textContent(), '16')
  assert(await page.locator('.quiz-next').isVisible())
  await page.goBack()
  await verify('/sample-lesson')
  await page.goForward()
  await verify('/companions')
  await visit('/sign-in')
  await page.locator('#mode').click()
  assert.equal(await page.locator('h1').innerText(), 'Create account')
  await page.locator('#reveal').click()
  assert.equal(await page.locator('#password').getAttribute('type'), 'text')
  await page.locator('#mode').click()
  assert.equal(await page.locator('#password').getAttribute('type'), 'password')
  await page.locator('#email-form input[name=email]').fill('test@example.test')
  await page.locator('#password').fill('fixture-only-123')
  await page.locator('#email-form [type=submit]').click()
  await page.getByText('Check your email and password and try again.').waitFor()
  assert.equal(calls, 1)
  for (const path of [
    '/study-desk',
    '/study-guide',
    '/sync',
    '/install',
    '/create-course',
    '/releases',
    '/faq',
    '/help',
    '/terms',
    '/privacy',
    '/delete-account',
    '/desktop',
    '/pricing',
    '/blog',
    '/blog/signals',
    '/blog',
    '/blog/offline',
    '/blog',
    '/blog/field-notes',
    '/companions',
    '/',
  ]) {
    await visit(path)
    if (path === '/install') {
      const chooser = page.getByRole('group', { name: 'Operating system' })
      const browserStudy = page.locator('main').getByRole('link', { name: 'Use Hall Pass in your browser' })
      const sample = page.locator('main').getByRole('link', { name: 'try a free lesson', exact: true })
      const release = 'https://github.com/SYMBaiEX/hall-pass/releases/'
      const platforms = [
        ['Mac', 'silicon', release + 'latest/download/Hall-Pass-macOS-arm64.dmg'],
        ['Windows', 'windows', release + 'download/v0.1.31/Hall-Pass-0.1.31-windows-x86_64.zip'],
        ['Linux', 'linux', release + 'download/v0.1.31/Hall-Pass-0.1.31-linux-x86_64.tar.gz'],
        ['Intel Mac', 'intel', null],
      ]
      const first = chooser.getByRole('button', {name:'Mac', exact:true})
      await first.waitFor()
      await first.press('Enter')
      for (const [index, [label, id, download]] of platforms.entries()) {
        if (index) await page.keyboard.press('ArrowRight')
        const choice = chooser.getByRole('button', {name:label, exact:true})
        const panel = page.locator('#' + id)
        await panel.waitFor()
        assert.equal(await choice.getAttribute('aria-pressed'), 'true')
        assert(await choice.evaluate(el => el === document.activeElement))
        assert(await browserStudy.isVisible())
        assert(await sample.isVisible())
        assert.equal(await browserStudy.getAttribute('href'), '/learn')
        assert.equal(await sample.getAttribute('href'), '/sample-lesson')
        if (download) assert.equal(await panel.locator('.actions .btn-primary').first().getAttribute('href'), download)
        if (id === 'windows' || id === 'linux') {
          assert.equal(await panel.getByRole('link', {name:'SHA-256 checksum'}).getAttribute('href'), download + '.sha256')
          assert.equal(await panel.getByRole('link', {name:'Release notes'}).getAttribute('href'), release + 'tag/v0.1.31')
        }
        assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth), label)
      }
    }
    if (path === '/desktop') {
      await page.locator('[data-image=code]').press('ArrowRight')
      await page.locator('[data-image=home][aria-pressed=true]').waitFor()
      assert.match(await page.locator('.mac-screen').getAttribute('href'), /\/home\.webp$/)
    }
  }
  assert.equal(await page.locator('[data-guide][aria-pressed=true]').getAttribute('data-guide'), 'luma')
  assert.equal(await page.locator('.hero [data-study]').getAttribute('href'), '/sign-in')
  // The film must also work when the home route is restored in the persistent shell.
  const watch = page.locator('.watch-film')
  const player = page.locator('#launch-film video')
  assert.equal(filmRequests, 0)
  await watch.press('Enter')
  await page.waitForFunction(() => document.querySelector('#launch-film video').currentTime > 0.1)
  await player.evaluate((video) => {
    video.pause()
    video.textTracks[0].mode = 'showing'
  })
  await page.waitForFunction(() => document.querySelector('#launch-film video').textTracks[0].cues?.length > 0)
  await page.locator('[aria-controls="film-transcript"]').click()
  assert.match(await page.locator('#film-transcript').innerText(), /What would you love to learn/)
  await page.keyboard.press('Escape')
  await page.waitForFunction(() => !document.querySelector('#launch-film video').hasAttribute('src'))
  assert(await watch.evaluate((link) => document.activeElement === link))
  await watch.click()
  await page.locator('#launch-film a[href="#demo"]').click()
  await page.waitForURL(origin + '/#demo')
  assert.equal(await page.evaluate(() => document.activeElement.id), 'demo')
  await page.locator('footer [data-request]').click()
  const dialog = page.getByRole('dialog', { name: 'Get plan updates' })
  await dialog.waitFor()
  assert.equal(await dialog.locator('select').inputValue(), 'cloud')
  await page.keyboard.press('Escape')
  const sample = page.locator('.intro .btn-primary')
  assert.equal(await sample.getAttribute('href'), '/sample-lesson')
  assert.equal(await page.locator('.intro a[href="/teachers"]').innerText(), 'For teachers')
  await sample.press('Enter')
  await verify('/sample-lesson')
  await page.locator('#turn').fill('14')
  await checkFlower(24, 14, '24 turns of 14° leave a 24° gap.')
  await page.locator('[aria-controls="drawing-hint"]').press('Enter')
  assert(await page.locator('#drawing-hint').isVisible())
  await page.locator('#turn').press('ArrowUp')
  await page.locator('#draw').press('Enter')
  await checkFlower(24, 15, '24 × 15° = 360°. One complete turn!')
  await page.locator('#continue').press('Enter')
  await page.waitForURL(origin + '/sample-lesson#another-flower')
  await page.waitForFunction(() => document.querySelector('#another-flower').getBoundingClientRect().top < innerHeight)
  await page.locator('a[href="/sample-lesson?circles=45&angle=7#demo"]').press('Enter')
  await page.waitForURL(origin + '/sample-lesson?circles=45&angle=7#demo')
  await page.waitForFunction(() => document.querySelector('#count').value === '45')
  await checkFlower(45, 7, '45 turns of 7° leave a 45° gap.')
  await visit('/')
  await page.locator('.hero [data-study]').click()
  await verify('/sign-in')
  await page.getByRole('button', { name: 'Create an email account' }).click()
  assert(await page.getByRole('button', { name: 'Create email account' }).isVisible())
  await visit('/pricing')
  assert.equal(await page.locator('.hero [data-study]').getAttribute('href'), '/sign-in')
  const filter = page.getByRole('checkbox', { name: 'Differences only' })
  const features = page.locator('#features tbody tr:visible')
  const rows = await features.allInnerTexts()
  assert(rows.some(row => /\d+ lessons across \d+ paths/.test(row)))
  await filter.check()
  const differences = await features.allInnerTexts()
  assert(differences.length < rows.length)
  assert(differences.some(row => row.includes('$11.99 USD')))
  for (const row of differences) {
    const [, mac, cloud] = row.split('\t')
    assert.notEqual(mac, cloud)
  }
  await filter.uncheck()
  assert.deepEqual(await features.allInnerTexts(), rows)
  await page.getByRole('button', { name: 'First trial' }).press('ArrowRight')
  await page.locator('#restart').waitFor()
  assert(await page.locator('#first-trial').isHidden())
  assert.match(await page.locator('#restart').innerText(), /confirmation/)
  await page.getByRole('button', { name: 'Returning' }).press('Home')
  await page.locator('#first-trial').waitFor()
  assert.match(await page.locator('#first-trial').innerText(), /After 7 days/)
  await page.locator('footer [data-request=cloud]').click()
  await dialog.locator('select').selectOption('student')
  const email = 'reader@example.test'
  await dialog.getByLabel('Email', { exact: true }).fill(email)
  await dialog.getByRole('button', { name: 'Get plan updates' }).click()
  await page.getByRole('heading', { name: 'You’re on the list' }).waitFor()
  assert.deepEqual(updates, [{ email, interest: 'student' }])
  await page.keyboard.press('Escape')
  signedIn = true
  await page.reload()
  await page.locator('.hero [data-study][href="/dashboard"]').waitFor()
  await page.locator('a[href="/"]').first().click()
  await page.waitForURL(origin + '/')
  await page.locator('.launch [data-study][href="/dashboard"]').waitFor()
  assert.equal(await page.locator('#continue').getAttribute('href'), '/dashboard')
  assert.deepEqual(await page.locator('main [data-study]:visible').allTextContents(), ['Dashboard', 'Dashboard'])
  signedIn = false
  await page.reload()
  await page.locator('[data-guide=luma][aria-pressed=true]').waitFor()
  if (!reduced) await canvas.waitFor()
  await page.goto(origin + '/sign-in?port=4444&state=abcdef0123456789&challenge=sample&next=%2Flearn')
  for (const provider of ['google', 'github']) {
    const href = new URL(await page.locator('#' + provider).getAttribute('href'), origin)
    assert.deepEqual(Object.fromEntries(href.searchParams), {
      provider,
      port: '4444',
      state: 'abcdef0123456789',
      challenge: 'sample',
      next: '/learn',
    })
  }
  await page.locator('[data-guide=luma][aria-pressed=true]').waitFor({ state: 'attached' })
  await page.goto(origin + '/?ref=producthunt#watch')
  await page.locator('#launch-film[open]').waitFor()
  assert(await player.evaluate((v) => v.paused && !!v.poster && v.preload === 'none'))
  await page.keyboard.press('Escape')
  await page.waitForURL(origin + '/?ref=producthunt')
  await page.evaluate(() => { location.hash = 'watch' })
  await page.locator('#launch-film[open]').waitFor()
  await page.locator('#launch-film a[href="#demo"]').click()
  await page.waitForURL(origin + '/?ref=producthunt#demo')
  await page.goto(origin + '/sample-lesson?circles=45&angle=8#demo')
  await checkFlower(45, 8, '45 × 8° = 360°. One complete turn!')
  if (reduced) {
    for (const query of [
      'circles=45',
      'angle=8',
      'circles=73&angle=8',
      'circles=45&angle=0',
      'circles=45&angle=8.5',
      'circles=45&angle=8&angle=9',
      'circles=4&circles=5&angle=72',
    ]) {
      await page.goto(origin + '/sample-lesson?' + query + '#demo')
      await checkFlower(24, 12, '24 turns of 12° leave a 72° gap.')
    }
  }
  assert.deepEqual(errors, [])
  console.log(
    'Public navigation, guide continuity, refresh and sign-in checks passed',
    width,
    reduced ? 'reduced' : 'live',
  )
  await page.close()
}
async function checkPlatformDefaults(browser) {
  const cases = [
    ['Windows', {platform:'Windows', mobile:false}, 'Win32', 'Windows NT 10.0', 'windows'],
    ['Linux', {platform:'Linux', mobile:false}, 'Linux x86_64', 'X11; Linux x86_64', 'linux'],
    ['Legacy Windows', undefined, 'Win32', 'Windows NT 10.0', 'windows'],
    ['Legacy Linux', undefined, 'Linux x86_64', 'X11; Linux x86_64', 'linux'],
    ['Android', {platform:'Android', mobile:true}, 'Linux armv8l', 'Android; Mobile', 'silicon'],
    ['Linux mobile hint', {platform:'Linux', mobile:true}, 'Linux x86_64', 'Linux x86_64', 'silicon'],
    ['Legacy Android', undefined, 'Linux x86_64', 'Linux; Android', 'silicon'],
    ['ChromeOS', undefined, 'Linux x86_64', 'X11; CrOS x86_64', 'silicon'],
    ['Mac', {platform:'macOS', mobile:false}, 'MacIntel', 'Macintosh', 'silicon'],
    ['Unknown', undefined, '', 'Unknown', 'silicon'],
  ]
  async function local(page) {
    await page.route('**/*', route => {
      const url = new URL(route.request().url())
      if (url.origin !== origin) return route.abort()
      if (url.pathname === '/auth/options') return route.fulfill({json:{signedIn:false}})
      const file = 'website/public' + url.pathname + (url.pathname.includes('.') ? '' : '.html')
      return fs.existsSync(file) ? route.fulfill({path:file}) : route.fulfill({status:404,body:''})
    })
  }
  async function selected(page, id) {
    const buttons = page.getByRole('group', {name:'Operating system'}).locator('button')
    await buttons.first().waitFor()
    assert.equal(await page.locator('[data-desktop-platform] button[aria-pressed=true]').getAttribute('aria-controls'), id)
    assert(await page.locator('#' + id).isVisible())
  }
  for (const [name, hints, platform, agent, expected] of cases) {
    const page = await browser.newPage({viewport:{width:390,height:844},reducedMotion:'reduce'})
    await page.addInitScript(({hints, platform, agent}) => {
      Object.defineProperty(navigator, 'userAgentData', {value:hints, configurable:true})
      Object.defineProperty(navigator, 'platform', {value:platform, configurable:true})
      Object.defineProperty(navigator, 'userAgent', {value:agent, configurable:true})
    }, {hints, platform, agent})
    await local(page)
    await page.goto(origin + '/install')
    await selected(page, expected)
    assert.equal(new URL(page.url()).hash, '', name)
    if (name === 'Windows' || name === 'Linux') {
      // Skip to content is an unrelated fragment, but the detected platform
      // must still be used when that URL is opened or refreshed.
      await page.locator('.hp-skip').press('Enter')
      await page.waitForURL(origin + '/install#page-title')
      await selected(page, expected)
      await page.reload()
      await selected(page, expected)
      await page.goto(origin + '/pricing')
      await page.goto(origin + '/install#page-title')
      await selected(page, expected)

      // In-page navigation must preserve an explicitly chosen platform,
      // and Back must restore its platform fragment.
      const other = expected === 'windows' ? 'linux' : 'windows'
      await page.locator('[data-desktop-platform] button[aria-controls=' + other + ']').press('Enter')
      await selected(page, other)
      await page.locator('.hp-skip').press('Enter')
      await page.waitForURL(origin + '/install#page-title')
      await selected(page, other)
      await page.goBack()
      await page.waitForURL(origin + '/install#' + other)
      await selected(page, other)

      for (const [hash, id] of [['windows','windows'],['linux','linux'],['silicon','silicon'],['intel','intel'],['updates','silicon']]) {
        await page.goto(origin + '/install#' + hash)
        await selected(page,id)
        assert.equal(new URL(page.url()).hash, '#' + hash)
      }
      await page.goto(origin + '/pricing')
      await page.locator('.passes .pass').first().getByRole('link',{name:'Choose your desktop download'}).click()
      await page.waitForURL(origin + '/install')
      await selected(page, expected)
      await page.locator('[data-desktop-platform] button[aria-controls=windows]').press('Home')
      await selected(page,'silicon')
      await page.goBack()
      await page.waitForURL(origin + '/pricing')
      await page.goForward()
      await page.waitForURL(origin + '/install#silicon')
      await selected(page,'silicon')
      await page.goto(origin + '/releases')
      await page.locator('[data-switch] [aria-pressed=true]').waitFor()
      assert.equal(await page.locator('[data-switch] [aria-pressed=true]').getAttribute('aria-controls'),'v0.1.31')
    }
    await page.close()
  }
  const unscripted = await browser.newPage({javaScriptEnabled:false})
  await local(unscripted)
  await unscripted.goto(origin + '/install')
  for(const id of ['silicon','windows','linux','intel']) assert(await unscripted.locator('#'+id).isVisible())
  await unscripted.close()
  console.log('Installation platform defaults, explicit anchors, keyboard/Back and unscripted access passed')
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  try {
    await checkPlatformDefaults(browser)
    await check(browser, 1440)
    await check(browser, 390)
    await check(browser, 320, true)
  } finally {
    await browser.close()
  }
})()
