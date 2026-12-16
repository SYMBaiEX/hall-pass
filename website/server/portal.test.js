import test from 'node:test'
import assert from 'node:assert/strict'
import { randomBytes, randomUUID } from 'node:crypto'
import { readFile, readdir } from 'node:fs/promises'
process.env.BETTER_AUTH_SECRET = randomBytes(48).toString('hex')
const { default: portal } = await import('../api/portal.js')
const { db, origin } = await import('./accounts.js')
async function request(path, body, cookie = '') {
  const headers = { cookie, origin, 'content-type': 'application/json', 'x-real-ip': '127.0.0.1' }
  return portal.fetch(
    new Request(origin + path, { headers, method: body ? 'POST' : 'GET', body: JSON.stringify(body) }),
  )
}

test('Mac download links point directly to the Apple silicon release', async () => {
  const dmg = 'https://github.com/SYMBaiEX/hall-pass/releases/latest/download/Hall-Pass-macOS-arm64.dmg'
  for (const path of [
    'public/index.html',
    'public/pricing.html',
    'public/blog/offline.html',
    '.study/desktop.html',
    '.study/index.html',
    '.study/certificates.html',
  ]) {
    const page = await readFile(path, 'utf8')
    assert(page.includes(`href="${dmg}"`), `Missing direct download on ${path}`)
  }
  const guide = await readFile('.study/desktop.html', 'utf8')
  assert.match(guide, /Notarized by Apple/)
  assert.match(guide, /Move Hall Pass to Applications/)
  assert.match(guide, /Eject the disk/)
  assert.match(guide, /Check for Updates/)
  assert((await readdir('.study/media')).includes('installer.png'))
})

test('guest pages have no study data and direct links require sign-in', async () => {
  const guest = await readdir('public')
  for (const file of ['data', 'profile.html', 'settings.html', 'account.js']) assert(!guest.includes(file))
  assert.equal((await request('/api/profile', { displayName: 'Test' })).status, 401)
  assert.match(await readFile('public/pricing.html', 'utf8'), /Request access/)
  for (const path of [
    '/learn?id=example',
    '/curriculum',
    '/dashboard',
    '/workspace',
    '/desktop',
    '/certificates',
    '/profile',
    '/settings',
  ]) {
    const page = await request(path)
    assert.equal(page.status, 303)
    assert.equal(page.headers.get('location'), '/?signin=1&next=' + encodeURIComponent(path))
  }
  for (const path of [
    '/data/catalog.json',
    '/data/lessons/example.json',
    '/data/assets/cs.json',
    '/learn.js',
    '/execution.js',
    '/workspace.js',
    '/account.js',
    '/media/code.png',
  ]) {
    const res = await request(path)
    assert.equal(res.status, 401)
    assert.match(res.headers.get('cache-control'), /no-store/)
  }
})

test(
  'access requests, registration, lessons, sign out and return',
  { skip: !process.env.HALL_PASS_TEST_DATABASE_URL },
  async (t) => {
    assert.equal(process.env.DATABASE_URL, process.env.HALL_PASS_TEST_DATABASE_URL)
    const email = randomUUID() + '@example.test',
      password = randomUUID()
    t.after(() => db.end())
    const registration = { email, password, name: 'Test' }
    for (let i = 0; i < 2; i++) {
      assert.equal((await request('/api/request-access', { email, interest: 'cloud' })).status, 200)
    }
    assert.equal((await db.query('select * from access_requests where email=$1', [email])).rowCount, 1)
    for (const operation of ['sign-up', 'sign-in']) {
      const res = await request('/api/auth/' + operation + '/email', registration)
      assert.equal(res.status, 200)
      const cookie = res.headers
        .getSetCookie()
        .map((v) => v.split(';')[0])
        .join('; ')
      const get = (path) => request(path, undefined, cookie)
      assert.match(await (await get('/dashboard')).text(), /data-hosted data-actor=/)
      assert.match(await (await get('/workspace')).text(), /data-hosted data-actor=/)
      for (const module of ['/execution.js', '/workspace.js'])
        assert.equal((await get(module)).status, 200)
      assert.equal((await get('/curriculum')).status, 200)
      const [path] = await (await get('/data/catalog.json')).json()
      const lesson = path.courses[0].chapters[0].lessons[0]
      assert.equal((await get('/learn?id=' + lesson.id)).status, 200)
      assert.equal((await (await get('/data/lessons/' + lesson.id + '.json')).json()).id, lesson.id)
      const { name: actor } = await (await request('/api/me', {}, cookie)).json()
      const displayName = 'Taylor "Lee" & André'
      const account = async (path) => {
        const response = await get(path)
        assert.equal(response.status, 200)
        assert.match(response.headers.get('cache-control'), /no-store/)
        return JSON.parse(decodeURIComponent((await response.text()).match(/data-profile="([^"]+)"/)[1]))
      }
      if (operation === 'sign-up') {
        assert.equal((await account('/settings')).name, 'Test')
        const update = (data) => request('/api/profile', { actor, displayName, ...data }, cookie)
        assert.equal((await update({ actor: 'changed' })).status, 409)
        for (const invalid of ['  ', 12, 'A'.repeat(65), 'A\nB']) {
          assert.equal((await update({ displayName: invalid })).status, 400)
        }
        assert.equal((await update({ email: 'unrelated@example.test' })).status, 200)
        assert.equal((await account('/profile')).name, displayName)
        assert.equal((await account('/profile')).email, email)
        assert.equal((await request('/api/auth/sign-out', {}, cookie)).status, 200)
      } else {
        assert.equal((await account('/dashboard')).name, displayName)
        const remove = '/api/auth/delete-user'
        const body = { actor, confirmation: 'DELETE' }
        assert.equal((await request(remove, body)).status, 401)
        assert.equal((await request(remove, { ...body, actor: 'changed' }, cookie)).status, 409)
        assert.equal((await request(remove, { actor }, cookie)).status, 409)
        assert.equal((await request(remove, body, cookie)).status, 200)
        assert.equal((await db.query('select id from "user" where email=$1', [email])).rowCount, 0)
      }
      assert.equal((await get('/data/catalog.json')).status, 401)
    }
  },
)
