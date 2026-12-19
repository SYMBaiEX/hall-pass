// After sh website/sync.sh. Exercise the hosted shell against an isolated account fixture.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const fs = require('node:fs/promises')
const path = require('node:path')
const profile = { displayName: 'Taylor Lee', email: 'taylor.lee@example.test', createdAt: '2026-12-01T12:30:00Z' }
const actor = 'a'.repeat(64)
const other = 'b'.repeat(64)
const provider = 'github'

async function checkCertificate(page, name) {
  const print = page.locator('#print-paper')
  const selector = page.locator('#path')
  await selector.selectOption('web')
  assert.equal(await print.isVisible(), false)
  const previous = await page.evaluate(async () => {
    const key = window.hpKey('hallpass.practice.v1')
    const before = localStorage.getItem(key)
    const path = (await window.HallPass.catalog()).find(p => p.slug === 'web')
    const rows = path.courses.flatMap(course => course.chapters.flatMap(ch => ch.lessons))
    const state = { completed: [], versions: {}, statuses: {} }
    for (const { id, revision } of rows) {
      state.completed.push(id)
      state.versions[id] = revision
      state.statuses[id] = { status: 'practiced', at: new Date(2026, 11, 2, 12).toISOString() }
    }
    // Reviewing an earlier lesson after graduation must not change the award date.
    state.statuses[rows[0].id].firstAt = state.statuses[rows[0].id].at
    state.statuses[rows[0].id].at = new Date(2026, 11, 10, 12).toISOString()
    state.statuses[rows.at(-1).id].at = new Date(2026, 11, 5, 12).toISOString()
    localStorage.setItem(key, JSON.stringify(state))
    window.dispatchEvent(new Event('hp-cloud-change'))
    return before
  })
  await print.waitFor()
  assert.equal(await page.textContent('#recipient'), name)
  assert.equal(await page.textContent('#completion-date'), '5 December 2026')
  await page.click('#expand-paper')
  await page.locator('#paper-viewer #recipient').waitFor()
  await page.keyboard.press('Escape')
  await page.locator('.paper-frame #recipient').waitFor()
  await page.emulateMedia({ media: 'print' })
  assert(await page.locator('#recipient').isVisible())
  assert(!(await page.locator('#hp-nav').isVisible()))
  assert(!(await selector.isVisible()))
  if (process.env.HP_SHOTS) await page.pdf({ path: path.join(process.env.HP_SHOTS, 'certificate.pdf'), preferCSSPageSize: true })
  await page.emulateMedia({ media: 'screen' })
  await selector.selectOption('cs')
  assert.equal(await page.textContent('#recipient'), 'Sample Learner')
  assert(!(await print.isVisible()))
  await page.evaluate(() => {
    const key = window.hpKey('hallpass.practice.v1')
    const state = JSON.parse(localStorage.getItem(key))
    state.versions[state.completed[0]] = 'outdated'
    localStorage.setItem(key, JSON.stringify(state))
  })
  await selector.selectOption('web')
  assert(!(await print.isVisible()))
  await page.evaluate(before => {
    const key = window.hpKey('hallpass.practice.v1')
    if (before === null) localStorage.removeItem(key)
    else localStorage.setItem(key, before)
    window.dispatchEvent(new Event('hp-cloud-change'))
  }, previous)
}

;(async () => {
  const browser = await chromium.launch(process.env.CI ? {} : { channel: 'chrome' })
  try {
    const context = await browser.newContext({ viewport: { width: 1220, height: 780 }, reducedMotion: 'reduce' })
    context.setDefaultTimeout(4500)
    const page = await context.newPage()
    await page.addInitScript(actor => {
      if (window !== window.top || location.origin !== 'https://test.local') return
      localStorage.setItem('hallpass.library.v1.' + actor, JSON.stringify(['org.hallpass.general','org.hallpass.web']))
    }, actor)
    const errors = []
    context.on('weberror', e => errors.push(e.error().message))
    let signedOut = false
    let current = actor
    let catalogLoads = 0
    const remotePrefs = []
    const fromMac = async (goal, large) => {
      const at = Date.now()
      for (const [key, value] of Object.entries({ goal, large })) {
        remotePrefs.push({ id: 'mac-' + key + '-' + at, kind: 'pref', key, value, at })
      }
      assert.equal(await page.evaluate(() => window.hpSyncNow()), true)
      assert.deepEqual(await page.evaluate(() => [
        window.HallPass.studyPlan().goal, localStorage.getItem(window.hpKey('hallpass.reading.large')),
      ]), [goal, large ? '1' : '0'])
    }
    await context.route('**/*', async (route) => {
      const req = route.request()
      const url = new URL(req.url())
      if (url.host !== 'test.local') return route.abort()
      const file = url.pathname
      if (file === '/data/catalog.json') catalogLoads++
      if (file === '/') return route.fulfill({ body: 'Signed out' })
      if (['/api/me', '/api/auth/sign-out', '/api/sync', '/api/profile'].includes(file)) {
        const expected = req.postDataJSON().actor
        if (file === '/api/auth/sign-out' || file === '/api/profile') assert.equal(expected, actor)
        if (current !== expected) return route.fulfill({ status: current ? 409 : 401, json: {} })
      }
      if (file === '/api/me') return route.fulfill({ json: { actor:current, provider, hosted: true, ...profile } })
      if (file === '/api/auth/sign-out') {
        signedOut = true
        return route.fulfill({ json: { success: true } })
      }
      if (file === '/api/sync') {
        const { cursor, ops } = req.postDataJSON()
        const changes = remotePrefs.splice(0)
        return route.fulfill({ json: { cursor: cursor + changes.length, provider, acked: ops.map(op => op.id), rejected: [], changes, draftResults: [], resolvedConflictIds: [], more: false } })
      }
      if (file === '/api/profile') {
        profile.displayName = req.postDataJSON().displayName
        return route.fulfill({ json: { displayName: profile.displayName } })
      }
      if (path.extname(file)) return route.fulfill({ path: 'website/.study' + file })
      const html = await fs.readFile(
        'website/.study' + (file === '/dashboard' ? '/workspace' : file) + '.html',
        'utf8',
      )
      const data = encodeURIComponent(JSON.stringify(profile))
      return route.fulfill({
        contentType: 'text/html',
        body: html.replace('<body>', `<body data-hosted data-actor="${current}" data-provider="${provider}" data-profile="${data}">`),
      })
    })
    const go = (route) => page.goto('https://test.local' + route)
    const shot = async (name) => {
      await page.evaluate(() => document.fonts.ready)
      assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), name)
      if (process.env.HP_SHOTS) await page.screenshot({ path: process.env.HP_SHOTS + '/' + name + '.png' })
    }
    const card = page.locator('#hp-user')
    const menu = page.locator('#hp-account-links')
    const profileLink = menu.getByRole('link', { name: 'Profile', exact: true })
    await go('/curriculum')
    await page.locator('#rail a:first-child').waitFor()
    assert.equal(await page.locator('#hp-nav a[href="/dashboard"]').count(), 1)
    await page.locator('.hp-brand img').evaluate((image) => image.decode())
    assert.equal(await page.locator('#hp-nav a[href="/workspace"]').count(), 0)
    let sidebar = await page.locator('#hp-nav').elementHandle()
    const sameShell = async () => assert(await sidebar.evaluate(node => node === document.querySelector('#hp-nav')))
    const visit = async (name, ready) => {
      await page.locator('#hp-nav a[href="/' + name + '"]').click()
      await page.locator(ready).waitFor()
      await sameShell()
    }
    assert.equal(await card.locator('strong').textContent(), profile.displayName)
    await card.press('ArrowDown')
    assert(await profileLink.evaluate((el) => el === document.activeElement))
    await page.keyboard.press('Escape')
    assert(!(await menu.isVisible()))
    await card.click()
    await page.getByText('GitHub · aaaaaaaa', {exact:true}).filter({visible:true}).first().waitFor()
    const switchURL = new URL(await page.locator('[data-switch-account]').first().getAttribute('href'), page.url())
    assert.equal(switchURL.searchParams.get('method'), provider)
    assert(!switchURL.searchParams.has('resume'))
    assert.deepEqual(await page.evaluate(async () => (await import('/identity.js')).recentAccounts()), [{actor, provider}])
    await shot('account-menu')
    await page.locator('h1').click()
    assert(!(await menu.isVisible()))
    await card.click()
    await menu.getByRole('link', { name: 'Settings', exact: true }).click()
    await page.locator('#photo').waitFor({state:'attached'})
    await sameShell()
    assert.equal(await page.inputValue('#weekly-goal'), '3')
    assert.deepEqual(await page.locator('#weekly-goal option').evaluateAll(options => options.map(o => o.value)),
      ['1', '2', '3', '4', '5', '6', '7'])
    assert(await page.getByText('Save changes').isDisabled())
    await page.locator('#photo').setInputFiles('Art/AppIcon.png')
    await page.getByText('Photo saved in this browser.').waitFor()
    await card.locator('img').waitFor()
    await page.reload()
    await card.locator('img').waitFor()
    await page.locator('#reset-photo').click()
    assert.equal(await card.locator('img').count(), 0)
    await page.locator('#display-name').fill('Taylor Rose')
    await page.selectOption('#weekly-goal', '4')
    await page.selectOption('#focus-length', '20')
    await page.selectOption('#text-size', '1')
    current = null
    // The OIDC gateway redirects expired page loads to /?signin=1.
    await page.evaluate(() => {
      const request = window.fetch
      window.fetch = async (url, init) => {
        if (String(url) !== location.origin + '/profile') return request(url, init)
        window.fetch = request
        return { status: 200, ok: true, redirected: true, url: location.origin + '/?signin=1&next=%2Fprofile' }
      }
    })
    await page.getByText('View profile').click()
    const resume = page.locator('#hp-resume a')
    await resume.waitFor()
    assert.equal(page.url(), 'https://test.local/settings')
    assert.equal(await page.locator('#display-name').inputValue(), 'Taylor Rose')
    await page.getByText('Save changes').click()
    await page.getByText('Sign in to this profile, then save your changes here.').waitFor()
    const login = new URL(await resume.getAttribute('href'), page.url())
    assert.equal(login.searchParams.get('resume'), actor)
    assert.equal(login.searchParams.get('method'), provider)
    assert.equal(login.searchParams.get('next'), '/settings')
    assert.equal(await resume.getAttribute('target'), '_blank')
    await shot('account-reauth')
    current = other
    assert.equal(await page.evaluate(() => window.hpSyncNow()), false)
    assert.equal(await page.evaluate(() => window.hpSignOut()), false)
    assert(!signedOut)
    assert.equal(await page.locator('#display-name').inputValue(), 'Taylor Rose')
    // Opening account deletion from a stale tab must not target the new cookie.
    const deletion = await context.newPage()
    await deletion.route('**/*', async route => {
      const file = new URL(route.request().url()).pathname
      if (file === '/auth/options') return route.fulfill({json: {hosted:true, direct:true}})
      if (file === '/api/auth/delete-user') {
        assert.deepEqual(route.request().postDataJSON(), {actor, confirmation:'DELETE'})
        return route.fulfill({status: current === actor ? 400 : 409, json:{}})
      }
      if (file.startsWith('/api/')) return route.fallback()
      return route.fulfill({ path: 'website/public' + (file === '/delete-account' ? file + '.html' : file) })
    })
    await deletion.goto(await page.locator('[data-delete-account]').evaluate(el => el.href))
    await deletion.locator('#login').waitFor()
    assert(!(await deletion.locator('#remove').isVisible()))
    const reconfirm = new URL(await deletion.locator('#login').getAttribute('href'), deletion.url())
    assert.equal(reconfirm.searchParams.get('resume'), actor)
    assert.equal(reconfirm.searchParams.get('method'), provider)
    current = actor
    await deletion.reload()
    await deletion.locator('#confirm').fill('DELETE')
    assert.match(await deletion.locator('#notice').textContent(), /GitHub · aaaaaaaa/)
    await deletion.locator('#remove button').click()
    await deletion.getByText(/couldn’t process the request/).waitFor()
    assert(!(await deletion.locator('#login').isVisible()))
    assert(!signedOut)
    await deletion.reload()
    await deletion.locator('#confirm').fill('DELETE')
    current = other
    await deletion.locator('#remove button').click()
    await deletion.locator('#login').waitFor()
    assert.equal(await deletion.locator('#login').getAttribute('href'), reconfirm.pathname + reconfirm.search)
    await deletion.close()
    current = actor
    assert.equal(await page.evaluate(() => window.hpSyncNow()), true)
    await resume.waitFor({ state: 'hidden' })
    await page.getByText('Save changes').click()
    await page.getByText('Changes saved').waitFor()
    assert.equal(await card.locator('strong').textContent(), 'Taylor Rose')
    await shot('account-settings')
    assert.equal(await page.evaluate(() => window.hpSyncNow()), true)
    const values = () => page.locator('#preferences select').evaluateAll(fields => fields.map(f => f.value))
    await fromMac(0, false)
    assert.deepEqual(await values(), ['3', '20', '0'])
    assert(await page.getByText('Save changes').isDisabled())
    await page.selectOption('#focus-length', '30')
    await fromMac(3, false)
    assert.deepEqual(await values(), ['3', '30', '0'])
    await page.selectOption('#weekly-goal', '5')
    await fromMac(4, true)
    assert.deepEqual(await values(), ['5', '30', '1'])
    // Revert the goal edit, then simulate another tab writing ahead of its
    // change notification. Saving just the timer must not republish old values.
    await page.selectOption('#weekly-goal', '4')
    await page.evaluate(() => {
      const key = window.hpKey('hallpass.desk.v1')
      const desk = JSON.parse(localStorage.getItem(key))
      desk.plan.goal = 3
      localStorage.setItem(key, JSON.stringify(desk))
      localStorage.setItem(window.hpKey('hallpass.reading.large'), '0')
    })
    await page.getByText('Save changes').click()
    await page.getByText('Changes saved').waitFor()
    assert.deepEqual(await values(), ['3', '30', '0'])
    await page.selectOption('#focus-length', '20')
    await page.getByText('Save changes').click()
    await page.getByText('Changes saved').waitFor()
    assert.equal(await page.evaluate(() => window.hpSyncNow()), true)
    await fromMac(4, true)
    assert.deepEqual(await values(), ['4', '20', '1'])
    assert(await page.getByText('Save changes').isDisabled())
    sidebar = await page.locator('#hp-nav').elementHandle()
    await page.getByText('View profile').click()
    await page.getByText('4 days', { exact: true }).waitFor()
    await page.getByText('Choose a lesson to start practicing.').waitFor()
    await sameShell()
    await shot('account-profile')
    await fromMac(0, false)
    assert.equal(await page.textContent('#goal-link'), '3 days')
    assert.match(await page.textContent('#profile-week'), /of 3 study days/)
    await fromMac(1, false)
    assert.equal(await page.textContent('#goal-link'), '1 day')
    assert.match(await page.textContent('#profile-week'), /of 1 study day\b/)
    await fromMac(3, false)
    assert.equal(await page.textContent('#goal-link'), '3 days')
    assert.match(await page.textContent('#profile-week'), /of 3 study days/)
    await fromMac(4, true)
    const previousLoads = catalogLoads
    await visit('curriculum', '#rail a:first-child')
    await visit('learn', '#focus-tools .focus-toggle')
    await visit('certificates', '#path')
    await checkCertificate(page, profile.displayName)
    // The Mac guide is a public document. Check history with two authenticated pages.
    assert.equal(await page.locator('#hp-nav a[href="/desktop"]').count(), 1)
    await visit('curriculum', '#rail a:first-child')
    await page.goBack()
    await page.locator('#path').waitFor()
    await sameShell()
    await page.goForward()
    await page.locator('#rail a:first-child').waitFor()
    await sameShell()
    assert.equal(catalogLoads, previousLoads)

    await go('/profile')
    await page.getByText('of 4 study days', { exact: false }).waitFor()
    await page.locator('#hp-nav a[href="/learn"]').click()
    await page.locator('.study.reading-large').waitFor()
    assert.equal(await page.locator('#focus-minutes').inputValue(), '1200')
    profile.displayName = 'LongDisplayName'.repeat(4)
    for (const [width, height] of [
      [390, 844],
      [320, 568],
      [740, 320],
    ]) {
      await page.setViewportSize({ width, height })
      await go('/settings')
      await shot('account-settings-' + width)
      await page.click('#hp-toggle')
      await card.click()
      await shot('account-mobile-' + width)
      assert(await menu.evaluate((el) => el.getBoundingClientRect().top >= 0))
      assert(await card.evaluate((el) => el.getBoundingClientRect().bottom < innerHeight))
      await page.keyboard.press('Escape')
      assert(!(await menu.isVisible()) && (await card.isVisible()))
      await card.click()
      await profileLink.click()
      await page.locator('#recent').waitFor()
      await shot('account-profile-' + width)
    }
    const sibling = await context.newPage()
    await sibling.goto('https://test.local/settings')
    await sibling.locator('#display-name').waitFor()
    current = other
    const separate = await context.newPage()
    await separate.goto('https://test.local/settings')
    await separate.locator('#display-name').fill('Private unsaved name')
    current = actor
    await page.bringToFront()
    await page.click('#hp-toggle')
    await card.click()
    await menu.getByRole('button', { name: 'Sign out', exact: true }).click()
    await page.waitForURL('https://test.local/')
    await sibling.waitForURL('https://test.local/', {timeout:4500})
    assert.equal(separate.url(), 'https://test.local/settings')
    assert.equal(await separate.locator('#display-name').inputValue(), 'Private unsaved name')
    assert(signedOut)
    assert.deepEqual(errors, [])
    console.log('Account settings, responsive navigation, OIDC expiry, actor-bound retry and scoped sign-out passed')
  } finally {
    await browser.close()
  }
})().catch((error) => {
  console.error(error)
  process.exitCode = 1
})
