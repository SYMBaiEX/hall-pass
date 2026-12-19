import test from 'node:test'
import assert from 'node:assert/strict'
import { readFile, readdir } from 'node:fs/promises'
const origin = process.env.HP_ORIGIN = 'http://127.0.0.1:7402'
const { default: portal } = await import('../api/portal.js')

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
    'public/desktop.html',
    'public/pricing.html',
    'public/blog/offline.html',
    '.study/desktop.html',
    '.study/certificates.html',
  ]) {
    const page = await readFile(path, 'utf8')
    assert(page.includes(`href="${dmg}"`), `Missing direct download on ${path}`)
  }
  const guide = await readFile('.study/desktop.html', 'utf8')
  assert.match(guide, /Notarized by Apple/)
  assert(guide.includes('href="/install"'))
  const install = await readFile('public/install.html', 'utf8')
  assert.match(install, /Move Hall Pass to Applications/)
  assert.match(install, /click Eject/)
  assert.match(install, /Check for Updates/)
  assert((await readdir('.study/media')).includes('installer.png'))
})

test('guest pages have no study data and direct links require sign-in', async () => {
  const guest = await readdir('public')
  for (const file of ['data', 'profile.html', 'settings.html', 'account.js']) assert(!guest.includes(file))
  assert.equal((await request('/api/profile', { displayName: 'Test' })).status, 401)
  for (const path of ['index', 'pricing', 'faq', 'sign-in']) {
    const page = await readFile('public/' + path + '.html', 'utf8')
    assert.doesNotMatch(page, /request access|early access/i)
    assert.match(page, /Get plan updates/)
    if (path === 'pricing' && process.env.HP_STRIPE_KEY) {
      assert.match(page, /href="\/billing">View Cloud plan/)
      assert.doesNotMatch(page, /Cloud is open during preview/)
    } else if (path === 'index' || path === 'pricing') assert.match(page, /href="\/sign-in" data-study>Start studying/)
  }
  for (const path of [
    '/lab',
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

test('account, sync and execution operations require an authenticated session', async () => {
  for (const path of ['/api/me', '/api/sync','/api/assess/start','/api/assess/submit','/api/assess/status','/api/run','/api/auth/delete-user']) {
    assert.equal((await request(path, {})).status, 401, path)
  }
  for (const path of ['/api/auth/sign-up/email','/api/auth/sign-in/email','/api/auth/sign-in/social']) {
    assert.equal((await request(path, {})).status, 404, path)
  }
  assert.equal((await portal.fetch(new Request(origin+'/api/sync', {method:'POST',headers:{origin:'https://example.org','content-type':'application/json'},body:'{}'}))).status,403)
})

test('private archive returns exact generated files and rejects other keys', async () => {
  const { read } = await import('./read.js')
  const { default: index } = await import('./content.js')
  assert.equal(await read('/../server/accounts.js'), null)
  assert.equal(await read('constructor'), null)
  assert.ok(index['/data/catalog.json'] && index['/workspace.html'])
  assert.deepEqual(Object.keys(index).filter(key => /^\/(?:index|dashboard|home)\.(?:css|js|html)$/.test(key)), [])
  for (const key of Object.keys(index)) {
    assert.deepEqual(await read(key), await readFile('.study' + key), key)
  }
  const paths = JSON.parse(await read('/data/catalog.json'))
  for (const path of paths) for (const course of path.courses) for (const chapter of course.chapters) {
    for (const {id} of chapter.lessons) {
      const lesson = JSON.parse(await read('/data/lessons/'+id+'.json'))
      for (const asset of lesson.assets || []) assert.ok(index['/data/assets/'+path.slug+'-'+asset+'.json'])
    }
  }
})

test('concurrent account writes and deletion bind to the authenticated session', async (t) => {
  const { createHash } = await import('node:crypto')
  const actors = ['a'.repeat(64), 'b'.repeat(64)]
  const key = token => 'session:' + createHash('sha256').update(token).digest('hex')
  let revoked = false
  const sessions = new Map(actors.map(actor => [key(actor), actor]))
  const calls = []
  const original = process.env
  t.after(() => { process.env = original })
  process.env = { HP_DB_TOKEN: 'synthetic', HP_DB_URL: 'https://fake.invalid' }
  t.mock.method(globalThis, 'fetch', async (url, options) => {
    assert.equal(new URL(url).origin, 'https://fake.invalid')
    if (new URL(url).pathname.endsWith('/call/hp_actor_get')) {
      if (revoked) return Response.json('inactive session')
      const [sessionKey, recordKey] = JSON.parse(options.body)
      assert.equal(recordKey.split(':')[1], sessions.get(sessionKey))
      const row = recordKey.startsWith('profile:') ? [1, {name:'Preferred Name'}] : null
      return Response.json(JSON.stringify(row))
    }
    if (new URL(url).pathname.endsWith('/call/hp_get')) {
      const actor = sessions.get(JSON.parse(options.body)[0])
      const value = { v: 1, actor, provider: actor === actors[0] ? 'github' : 'google', name: 'Learner', email: 'user@example.test', createdAt: 1, expiresAt: Date.now() + 12000 }
      return Response.json(JSON.stringify(actor ? [1, value] : null))
    }
    calls.push([new URL(url).pathname.split('/').pop(), ...JSON.parse(options.body)])
    return new Response('')
  })
  const send = (actor, path, data) => portal.fetch(new Request(origin + path, {
    method: 'POST',
    headers: { authorization: 'Bearer ' + actor, 'content-type': 'application/json' },
    body: JSON.stringify(data),
  }))
  const me = await send(actors[0], '/api/me', {actor:actors[0]})
  const profile = await me.json()
  assert.equal(profile.provider, 'github')
  assert.equal(profile.displayName, 'Preferred Name')
  assert.equal((await (await send(actors[1], '/api/me', {})).json()).provider, 'google')
  assert.equal((await send(actors[0], '/api/me', {actor:actors[1]})).status, 409)
  const batch = {actor:actors[0], cursor:0, ops:[]}
  const result = await (await send(actors[0], '/api/sync', batch)).json()
  assert.equal(result.provider, 'github')
  assert.deepEqual(Object.keys(result).sort(),
    ['acked','changes','cursor','draftResults','more','provider','rejected','resolvedConflictIds'])
  process.env.HP_PAUSE_STUDY_WRITES = '1'
  const write = {...batch, ops:[{id:'a'.repeat(16), kind:'pref', key:'goal', value:4, at:1}]}
  for (const path of ['/api/sync','/api/assess/start','/api/assess/submit','/api/run']) {
    const paused = await send(actors[0], path, write)
    assert.equal(paused.status, 503)
    assert.equal(paused.headers.get('Retry-After'), '60')
  }
  assert.equal((await send(actors[0], '/api/sync', batch)).status, 200)
  assert.equal((await send(actors[0], '/api/sync', {...write, actor:actors[1]})).status, 409)
  assert.deepEqual(calls, [])
  delete process.env.HP_PAUSE_STUDY_WRITES
  assert.equal((await send(actors[0], '/api/sync', write)).status, 200)
  assert.equal(calls.pop()[0], 'hp_actor_cas')
  const page = await portal.fetch(new Request(origin + '/profile', {headers:{authorization:'Bearer ' + actors[0]}}))
  assert.match(await page.text(), /data-provider="github"/)
  for (const path of ['/dashboard', '/dashboard?path=general', '/workspace']) {
    const response = await portal.fetch(new Request(origin + path, {headers:{authorization:'Bearer ' + actors[0]}}))
    assert.equal(response.status, 200, path)
    const html = await response.text()
    assert.match(html, /id="workspace-loading"/)
    const revision = html.match(/src="\/workspace\.js(\?gpui=[a-f0-9]{16})"/)?.[1]
    assert(revision)
    assert(html.includes('src="/shell.js' + revision + '"'))
    const loader = await readFile('.study/workspace.js', 'utf8')
    for (const file of ['hall.js', 'hall_bg.wasm']) assert(loader.includes('/gpui/' + file + revision))
    assert.match(html, /href="\/curriculum"/)
    assert(html.includes('data-actor="' + actors[0] + '"'))
  }
  assert.equal((await send(actors[0], '/api/auth/delete-user', {actor:actors[0], confirmation:''})).status, 400)
  assert.equal((await send(actors[0], '/api/auth/delete-user', {actor:actors[1], confirmation:'DELETE'})).status, 409)
  assert.equal((await send(actors[0], '/api/profile', { actor: actors[1], displayName: 'Other' })).status, 409)
  assert.equal((await send(actors[0], '/api/sync', { actor: actors[0], cursor: 1, ops: [
    { id: 'a'.repeat(16), kind: 'pref', key: 'goal', value: 4, at: 1 },
  ] })).status, 409)
  assert.deepEqual(calls, [])
  await Promise.all(actors.map(async actor => {
    assert.equal((await send(actor, '/api/profile', { actor, displayName: 'Learner' })).status, 200)
  }))
  assert.equal(calls.length, 2)
  for (const [name, sessionKey, recordKey] of calls) {
    assert.equal(name, 'hp_actor_cas')
    assert.equal(recordKey, 'profile:' + sessions.get(sessionKey))
  }
  assert.equal((await send(actors[0], '/api/auth/delete-user', { actor: actors[0], confirmation: 'DELETE' })).status, 200)
  assert.equal(calls.length, 3)
  assert.deepEqual(calls[2], ['hp_delete_account', key(actors[0])])
  // Revocation between the portal session check and the protected read.
  revoked = true
  assert.equal((await send(actors[0], '/api/me', {})).status, 401)
  assert.equal((await send(actors[0], '/api/sync', write)).status, 401)
  assert.equal(calls.length, 3)
})
