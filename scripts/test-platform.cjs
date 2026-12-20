// Run from the repository root after building website/.study and the pilot binary.
const { chromium } = require('playwright')
const { spawn, execFileSync } = require('node:child_process')
const { once } = require('node:events')
const { mkdtempSync, rmSync } = require('node:fs')
const { tmpdir } = require('node:os')
const { join } = require('node:path')
const assert = require('node:assert/strict')
const directory = mkdtempSync(join(tmpdir(), 'hp-study-'))
const bin = 'platform/target/debug/hall-pass-platform'
const env = { ...process.env, HALL_PASS_PORT: '0', HALL_PASS_DB: join(directory, 'test.db') }
// Inspect only local redirects. Test accounts never contact an external provider.
for (const key of ['GOOGLE', 'GITHUB', 'FACEBOOK']) {
  env['HALL_PASS_' + key + '_CLIENT_ID'] = 'example-id'
  env['HALL_PASS_' + key + '_CLIENT_SECRET'] = 'example-only'
}
let service, browser, base
const errors = []
const password = 'fictional-student-42'
const button = (p, name) => p.getByRole('button', { name, exact: true })
async function start() {
  service = spawn(bin, [], { env, stdio: ['ignore', 'pipe', 'inherit'] })
  const [line] = await once(service.stdout, 'data')
  base = line.toString().trim().split(' ').at(-1)
  env.HALL_PASS_PORT = new URL(base).port
}
async function stop() {
  if (!service || service.exitCode !== null || service.signalCode) return
  const exit = once(service, 'exit')
  service.kill()
  await exit
}
async function login(name, create = true, width = 1180) {
  const p = await browser.newPage({ viewport: { width, height: 800 } })
  p.setDefaultTimeout(5000)
  p.on('pageerror', (e) => errors.push(e.message))
  p.on('dialog', (d) => d.accept())
  await p.goto(base + '/#account')
  await p.locator('#email').click()
  if (create) await p.locator('#switch').click()
  await p.locator('[name=name]').fill(name)
  await p.locator('[name=password]').fill(password)
  await p.locator('#signin button[value=' + (create ? 'register' : 'login') + ']').click()
  await p.locator('#plan').waitFor()
  await open(p, 'sync')
  await p.locator('#refresh').waitFor()
  return p
}
async function open(p, hash) {
  await p.goto(base + '/#' + hash)
  await p.reload()
  await p.locator('#panel h1').waitFor()
}
async function api(p, op, body = {}) {
  return p.evaluate(
    async ({ op, body }) => {
      const r = await fetch('/api/' + op, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          expectedActor: document.querySelector('#account')?.textContent,
          ...body,
        }),
      })
      return [r.status, await r.json()]
    },
    { op, body },
  )
}
async function fit(p) {
  assert(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth), p.url())
}
async function checkEntrance(item) {
  const p = await (await browser.newContext()).newPage()
  p.setDefaultTimeout(5000)
  p.on('pageerror', (e) => errors.push(e.message))
  const calls = []
  p.on('request', (r) => calls.push(new URL(r.url()).pathname))
  await p.goto(base)
  assert.equal(await p.locator('#hp-nav').count(), 0)
  for (const width of [320, 375, 768, 1280, 1600]) {
    await p.setViewportSize({ width, height: 820 })
    await fit(p)
  }
  await p.locator('#turn').fill('12')
  await p.locator('#draw').click()
  assert.match(await p.locator('#feedback').innerText(), /72°/)
  await p.locator('#turn').fill('15')
  await p.locator('#draw').click()
  await p.locator('#continue').click()
  await p.waitForURL(base + '/sample-lesson#another-flower')
  await p.locator('#another-flower').waitFor()
  await p.locator('header .signin-link').click()
  await p.locator('#email:enabled').waitFor()
  // The shared sign-in dialog offers Google and GitHub. The local pilot
  // can also exercise a Facebook callback directly without a public button.
  assert.deepEqual(
    await p.locator('[data-provider]').evaluateAll(buttons =>
      buttons.map(button => [button.dataset.provider, button.disabled]),
    ),
    [['google', false], ['github', false]],
  )
  for (const [provider, host] of [
    ['google', 'accounts.google.com'],
    ['github', 'github.com'],
    ['facebook', 'www.facebook.com'],
  ]) {
    const start = await p.request.get(base + '/auth/' + provider + '/start', { maxRedirects: 0 })
    assert.equal(start.status(), 303)
    const external = new URL(start.headers().location)
    assert.equal(external.hostname, host)
    assert(!external.href.includes('example-only'))
    assert.equal(external.searchParams.get('redirect_uri'), base + '/auth/' + provider + '/callback')
    assert(external.searchParams.has('state'))
    const cancelled = await p.request.get(base + '/auth/' + provider + '/callback?error=access_denied', {
      maxRedirects: 0,
    })
    assert.equal(cancelled.headers().location, '/?signin=error')
  }
  await p.keyboard.press('Escape')
  assert(!calls.some((x) => x.startsWith('/data/')))
  for (const url of [
    '/data/catalog.json',
    '/data/lessons/' + item.id + '.json',
    '/data/assets/general.json',
    '/media/home.png',
    '/learn.js',
    '/study/desk.js',
  ]) {
    const response = await p.request.get(base + url)
    assert.equal(response.status(), 401, url)
    assert.match(response.headers()['cache-control'], /no-store/)
  }
  for (const url of ['/learn', '/curriculum', '/learn.html', '/curriculum.html', '/study/index.html']) {
    const response = await p.request.get(base + url, { maxRedirects: 0 })
    assert.equal(response.status(), 303, url)
    assert(response.headers().location.startsWith('/?signin=1'))
  }
  const target = '/learn?id=' + item.id
  await p.goto(base + target)
  await p.locator('#email').click()
  await p.locator('#switch').click()
  await p.locator('[name=name]').fill('Linden@example.test')
  await p.locator('[name=password]').fill(password)
  await button(p, 'Create account').click()
  await p.locator('#task').waitFor()
  assert.equal(p.url(), base + target)
  const actor = await p.locator('body').getAttribute('data-actor')
  assert.match(actor, /^student-/)
  await p.evaluate(() =>
    localStorage.setItem(window.hpKey('hallpass.desk.v1'), '{"notes":{"sample":"private"}}'),
  )
  const second = await p.context().newPage()
  second.setDefaultTimeout(5000)
  await second.goto(base + '/#account')
  await button(second, 'Sign out').click()
  await p.locator('.hero').waitFor()
  await second.close()
  assert.equal((await p.request.get(base + '/data/catalog.json')).status(), 401)
  await p.goto(base + '/?signin=1')
  await p.locator('#email').click()
  await p.locator('[name=name]').fill('linden@example.test')
  await p.locator('[name=password]').fill(password)
  await p.locator('#signin [type=submit]').click()
  await p.locator('#plan').waitFor()
  assert.equal(await p.locator('body').getAttribute('data-actor'), actor)
  await open(p, 'account')
  await button(p, 'Sign out').click()
  await p.locator('.hero').waitFor()
  await p.locator('header .signin-link').click()
  await p.locator('#email').click()
  await p.locator('#switch').click()
  await p.locator('[name=name]').fill('birch')
  await p.locator('[name=password]').fill(password)
  await button(p, 'Create account').click()
  await p.locator('#plan').waitFor()
  assert.equal(await p.evaluate(() => localStorage.getItem(window.hpKey('hallpass.desk.v1'))), null)
  await p.context().close()
  console.log(
    'Guest demo, gated pages and files, deep links, email, cross-tab logout and account separation passed',
  )
}

async function run() {
  await start()
  browser = await chromium.launch(process.env.CI ? { headless: true } : { channel: 'chrome', headless: true })
  const graph = await browser.newPage({ viewport: { width: 1280, height: 850 } })
  graph.setDefaultTimeout(5000)
  await graph.goto(require('node:url').pathToFileURL(join(process.cwd(), 'docs/roadmap.html')).href)
  const tasks = require('../docs/roadmap.json')
  assert.equal(await graph.locator('#board button').count(), tasks.length)
  assert.equal(
    await graph.locator('path.edge').count(),
    tasks.reduce((n, t) => n + t.deps.length, 0),
  )
  await graph.locator('#board [data-id=sync]').press('Enter')
  await graph.locator('#detail').waitFor()
  assert((await graph.locator('#board .anc').count()) > 0)
  await graph.keyboard.press('Escape')
  await graph.setViewportSize({ width: 375, height: 800 })
  await graph.locator('#blist').click()
  await fit(graph)
  await graph.close()
  const p = await login('cedar', true, 375)
  const l = require('../website/.study/data/catalog.json')[0]
  const item = l.courses[0].chapters[0].lessons[0]
  await checkEntrance(item)
  const file = {
    format: 'hall-pass.practice/1',
    goal: 4,
    large: true,
    medals: 3,
    lessons: [
      {
        module: l.id,
        version: l.version,
        exercise: item.exerciseId,
        lesson: item.id,
        draft: '7.25',
        note: 'private',
        resume: true,
        practiced: true,
      },
      { lesson: item.id, version: 'expired', draft: 'old' },
    ],
  }
  await p.locator('#file').setInputFiles({
    name: 'sample.json',
    mimeType: 'application/json',
    buffer: Buffer.from(JSON.stringify(file)),
  })
  await p.getByText(/1 incompatible/).waitFor()
  assert.deepEqual((await api(p, 'list'))[1], [])
  for (const kind of ['Draft', 'Progress', 'Note']) {
    const row = p.locator('#records details').filter({ hasText: kind + ' ·' })
    await row.locator('summary').click()
    await button(row, 'Use file on this device').click()
    await row.locator('summary').click()
    await button(row, 'Save to account').click()
    await row.getByText(/In sync/).waitFor()
  }
  await fit(p)
  await p.locator('summary').filter({ hasText: 'Take browser work' }).click()
  const [download] = await Promise.all([p.waitForEvent('download'), p.locator('#download').click()])
  const back = JSON.parse(require('node:fs').readFileSync(await download.path(), 'utf8'))
  assert.equal(back.lessons[0].draft, '7.25')
  assert.equal(back.lessons[0].note, 'private')
  assert.equal(back.lessons[0].practiced, undefined)
  const other = await login('cedar', false)
  const draft = other.locator('#records details').filter({ hasText: 'Draft ·' })
  await draft.locator('summary').click()
  await button(draft, 'Use account copy').click()
  await draft.getByText(/In sync/).waitFor()
  await draft.locator('summary').click()
  await draft.getByText('Open lesson').click()
  await button(other, 'Restore saved draft').click()
  assert.equal(await other.locator('[name=answer]').inputValue(), '7.25')
  await other.locator('.focus-toggle').click()
  await other.locator('.focus-start').click()
  await other.keyboard.press('Escape')
  assert(!(await other.locator('.focus-panel').isVisible()))
  await open(other, 'notes')
  await other.locator('#note').fill('Second edit')
  await other.locator('#write').click()
  await open(other, 'sync')
  const note = other.locator('#records details').filter({ hasText: 'Note ·' })
  await note.locator('summary').click()
  assert.equal(
    (
      await api(p, 'put', {
        kind: 'note',
        key: item.id,
        body: 'First edit',
        base: 1,
        token: 'parallel-12345',
      })
    )[0],
    200,
  )
  await button(note, 'Save to account').click()
  await other.getByText(/changed elsewhere/).waitFor()
  assert(
    (await other.evaluate(() => localStorage.getItem(window.hpKey('hallpass.desk.v1')))).includes(
      'Second edit',
    ),
  )
  assert.equal((await api(p, 'list'))[1].find((x) => x.kind === 'note').body, 'First edit')
  console.log('Two-browser restore and concurrent edits passed')
  const viewer = await login('viewer')
  const code = (await api(p, 'invite'))[1]
  assert.equal((await api(viewer, 'accept', { code }))[0], 200)
  assert.deepEqual((await api(viewer, 'summary'))[1].summaries, [{ learner: 'cedar', practiced: 1 }])
  assert.equal((await api(p, 'remove', { viewer: 'viewer' }))[0], 200)
  assert.deepEqual((await api(viewer, 'summary'))[1].summaries, [])
  const teacher = await login('tutor')
  execFileSync(bin, ['teacher', 'tutor'], { env })
  await open(teacher, 'class')
  await teacher.locator('[name=learner]').fill('cedar')
  await teacher.locator('[name=title]').fill('Explain the change')
  await button(teacher, 'Assign').click()
  await teacher.getByText('Explain the change').waitFor()
  assert.deepEqual((await api(viewer, 'rooms'))[1], [])
  assert.equal((await api(teacher, 'issue', { id: 1 }))[0], 400)
  for (const [text, decision] of [
    ['first', 'Request revision'],
    ['second', 'Approve'],
  ]) {
    await open(p, 'class')
    await fit(p)
    await p.locator('#rooms textarea').fill(text)
    await button(p, 'Submit to teacher').click()
    await p.getByText(/Awaiting review/).waitFor()
    await open(teacher, 'class')
    await teacher.locator('#rooms textarea').fill('Feedback on ' + text)
    await button(teacher, decision).click()
    await teacher.getByText('Feedback on ' + text, { exact: true }).waitFor()
  }
  await button(teacher, 'Issue demo record').click()
  await button(teacher, 'Revoke').waitFor()
  const record = (await api(p, 'awards'))[1][0].record
  await stop()
  await start()
  assert.deepEqual(await api(p, 'verify', { record }), [200, true])
  assert.equal((await api(viewer, 'withdraw', { record }))[0], 400)
  await button(teacher, 'Revoke').click()
  await teacher.getByText(/Revoked or invalid/).waitFor()
  assert.deepEqual(await api(p, 'verify', { record }), [200, false])
  await open(p, 'today')
  await fit(p)
  await p.locator('#edit-plan').click()
  await p.locator('#plan [name=path]').selectOption('cs')
  await button(p, 'Save plan').click()
  await p.locator('#panel a[href="/curriculum?path=cs"]').filter({ hasText: 'Computer Science' }).waitFor()
  await p.locator('#panel a[href^="/learn?id="]').click()
  await p.locator('#task').waitFor()
  await p.locator('#hp-toggle').click()
  await p.locator('#hp-nav').getByText('Notebook', { exact: true }).click()
  await p.locator('#note').waitFor()
  await fit(p)
  await open(p, 'sharing')
  await fit(p)
  await open(p, 'account')
  await button(p, 'Sign out').click()
  await p.locator('.hero').waitFor()
  assert.equal((await api(p, 'list'))[0], 401)
  assert.deepEqual(errors, [])
  console.log('Sharing, revision, restart, signature, withdrawal and logout passed')
}
run()
  .catch((e) => {
    console.error(e)
    process.exitCode = 1
  })
  .finally(async () => {
    await browser?.close()
    await stop()
    rmSync(directory, { recursive: true, force: true })
  })
