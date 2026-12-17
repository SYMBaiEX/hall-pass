import test from 'node:test'
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { authRoute, session } from './auth.js'

const origin = 'https://hallpasslabs.com'
process.env.HP_AUTH_MODE = 'direct'
process.env.HP_ORIGIN = origin
process.env.HALL_PASS_GITHUB_CLIENT_ID = 'fixture'
process.env.HALL_PASS_GITHUB_CLIENT_SECRET = 'fixture'
function fixture() {
  const records = new Map()
  const db = {
    get: key => records.get(key),
    cas(key, version, value) {
      if ((records.get(key)?.version || 0) !== version) return false
      if (value === null) records.delete(key)
      else records.set(key, { version: version + 1, value })
      return true
    },
    update(key, fn) {
      const next = fn(records.get(key)?.value)
      this.cas(key, records.get(key)?.version || 0, next)
      return next
    },
  }
  async function provider(url) {
    if (url.endsWith('/access_token')) return Response.json({ access_token: 'fixture' })
    if (url.endsWith('/emails')) return Response.json([{ email: 'student@example.org', verified: true, primary: true }])
    return Response.json({ id: 52, login: 'student' })
  }
  const call = (path, data, cookie = '') => authRoute(new Request(origin + '/api/auth/' + path, {
    method: data ? 'POST' : 'GET', headers: { origin, cookie, 'content-type': 'application/json' },
    body: data && JSON.stringify(data),
  }), { db, fetch: provider })
  return { call, db }
}
test('direct provider binds the callback to the browser and consumes it once', async () => {
  const {call, db} = fixture()
  assert.match((await call('login')).headers.get('location'), /^\/sign-in/)
  const start = await call('login?provider=github&next=/learn')
  const url = new URL(start.headers.get('location'))
  assert.equal(url.hostname, 'github.com')
  assert.equal(url.searchParams.get('redirect_uri'), origin + '/api/auth/callback/github')
  const path = 'callback/github?code=sample&state=' + url.searchParams.get('state')
  const cookie = start.headers.get('set-cookie').split(';')[0]
  assert.match((await call(path)).headers.get('location'), /expired/)
  const result = await call(path, null, cookie)
  assert.equal(result.headers.get('location'), '/learn')
  const browser = new Request(origin, {headers: {cookie:result.headers.get('set-cookie').split(';')[0]}})
  assert.equal((await session(browser, {db})).name, 'student')
  assert.match((await call(path, null, cookie)).headers.get('location'), /expired/)
})
test('email browser and one-use Mac PKCE handoff share a profile', async () => {
  const { call, db } = fixture()
  const data = { email: 'student@example.org', password: 'a disposable test phrase', register: true }
  const start = await call('login?provider=email', data)
  assert.equal(start.status, 200)
  const browser = new Request(origin, {headers: {cookie:start.headers.get('set-cookie').split(';')[0]}})
  const profile = await session(browser, {db})
  data.register = false
  assert.equal((await call('login?provider=email', {...data, password:'a different phrase'})).status, 401)
  const verifier = 'x'.repeat(48)
  const challenge = createHash('sha256').update(verifier).digest('base64url')
  const native = await call('login?provider=email&port=4444&state=abcdef0123456789&challenge='+challenge,data)
  const url = new URL((await native.json()).location)
  assert.equal(url.origin,'http://127.0.0.1:4444')
  const code = url.searchParams.get('code')
  assert.equal((await (await call('exchange',{code,verifier})).json()).actor, profile.actor)
  assert.equal((await call('exchange',{code,verifier})).status,401)
})
