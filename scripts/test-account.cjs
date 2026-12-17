// After sh website/sync.sh. Exercise the hosted shell against an isolated account fixture.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const fs = require('node:fs/promises')
const path = require('node:path')
const profile = { name: 'Taylor Lee', email: 'taylor.lee@example.test', createdAt: '2026-12-01T12:30:00Z' }

;(async () => {
  const browser = await chromium.launch(process.env.CI ? {} : { channel: 'chrome' })
  try {
    const page = await browser.newPage({ viewport: { width: 1220, height: 780 }, reducedMotion: 'reduce' })
    page.setDefaultTimeout(4500)
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    let signedOut = false
    let catalogLoads = 0
    await page.route('**/*', async (route) => {
      const req = route.request()
      const url = new URL(req.url())
      if (url.host !== 'test.local') return route.abort()
      const file = url.pathname
      if (file === '/data/catalog.json') catalogLoads++
      if (file === '/') return route.fulfill({ body: 'Signed out' })
      if (file === '/api/auth/sign-out') {
        signedOut = true
        return route.fulfill({ json: { success: true } })
      }
      if (file === '/api/sync') {
        const { cursor, ops } = req.postDataJSON()
        return route.fulfill({ json: { cursor, acked: ops.map(op => op.id), rejected: [], changes: [], more: false } })
      }
      if (file === '/api/profile') {
        assert.equal(req.postDataJSON().actor, 'test-actor')
        profile.name = req.postDataJSON().displayName
        return route.fulfill({ json: { displayName: profile.name } })
      }
      if (path.extname(file)) return route.fulfill({ path: 'website/.study' + file })
      const html = await fs.readFile(
        'website/.study' + (file === '/dashboard' ? '/index' : file) + '.html',
        'utf8',
      )
      const data = encodeURIComponent(JSON.stringify(profile))
      return route.fulfill({
        contentType: 'text/html',
        body: html.replace('<body>', `<body data-hosted data-actor="test-actor" data-profile="${data}">`),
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
    await go('/dashboard')
    await page.locator('.lesson-go a').waitFor()
    await page.locator('.hp-brand img').evaluate((image) => image.decode())
    assert.equal(await page.locator('#hp-nav a[href="/workspace"]').count(), 0)
    let sidebar = await page.locator('#hp-nav').elementHandle()
    const sameShell = async () => assert(await sidebar.evaluate(node => node === document.querySelector('#hp-nav')))
    const visit = async (name, ready) => {
      await page.locator('#hp-nav a[href="/' + name + '"]').click()
      await page.locator(ready).waitFor()
      await sameShell()
    }
    assert.equal(await card.locator('strong').textContent(), profile.name)
    await card.press('ArrowDown')
    assert(await menu.getByText('Profile').evaluate((el) => el === document.activeElement))
    await page.keyboard.press('Escape')
    assert(!(await menu.isVisible()))
    await card.click()
    await shot('account-menu')
    await page.locator('h1').click()
    assert(!(await menu.isVisible()))
    await card.click()
    await menu.getByText('Settings').click()
    await page.locator('#photo').waitFor({state:'attached'})
    await sameShell()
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
    await page.getByText('Save changes').click()
    await page.getByText('Changes saved').waitFor()
    assert.equal(await card.locator('strong').textContent(), 'Taylor Rose')
    await shot('account-settings')
    sidebar = await page.locator('#hp-nav').elementHandle()
    await page.getByText('View profile').click()
    await page.getByText('4 days', { exact: true }).waitFor()
    await page.getByText('Choose a lesson to start practicing.').waitFor()
    await sameShell()
    await shot('account-profile')
    const previousLoads = catalogLoads
    await visit('curriculum', '#rail a:first-child')
    await visit('learn', '#focus-tools .focus-toggle')
    await visit('certificates', '#path')
    // The Mac guide is a public document. Check history with two authenticated pages.
    assert.equal(await page.locator('#hp-nav a[href="/desktop"]').count(), 1)
    await visit('dashboard', '.lesson-go a')
    await page.goBack()
    await page.locator('#path').waitFor()
    await sameShell()
    await page.goForward()
    await page.locator('.lesson-go a').waitFor()
    await sameShell()
    assert.equal(catalogLoads, previousLoads)

    await go('/dashboard')
    await page.getByText('of 4 study days', { exact: false }).waitFor()
    await page.locator('.lesson-go a').click()
    await page.locator('.study.reading-large').waitFor()
    assert.equal(await page.locator('#focus-minutes').inputValue(), '1200')
    profile.name = 'LongDisplayName'.repeat(4)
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
      await menu.getByText('Profile').click()
      await page.locator('#recent').waitFor()
      await shot('account-profile-' + width)
    }
    await page.click('#hp-toggle')
    await card.click()
    await menu.getByText('Sign out').click()
    await page.waitForURL('https://test.local/')
    assert(signedOut)
    assert.deepEqual(errors, [])
    console.log('Persistent navigation, catalog reuse, account menu, profile, preferences, responsive layout and sign-out passed')
  } finally {
    await browser.close()
  }
})().catch((error) => {
  console.error(error)
  process.exitCode = 1
})
