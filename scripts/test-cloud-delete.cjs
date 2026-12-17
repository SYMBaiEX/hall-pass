// Only for the disposable test-idp stack. Check account deletion across two sessions.
const assert = require('node:assert/strict')
const {request} = require('playwright')
const origin = 'http://127.0.0.1:' + (process.env.HP_TEST_ALT_PORT === '1' ? 17402 : 7402)
;(async () => {
  const discovery = await fetch('http://127.0.0.1:7411/.well-known/openid-configuration')
  assert.equal((await discovery.json()).issuer, 'http://127.0.0.1:7411')
  async function login() {
    const client = await request.newContext({baseURL: origin})
    const start = await client.get('/api/auth/login?next=/dashboard', {maxRedirects: 0})
    const target = new URL(start.headers().location)
    assert.equal(target.origin, 'http://127.0.0.1:7411')
    assert((await client.get(target.href)).ok())
    const post = (path, data = {}) => client.post('/api/' + path, {headers: {origin}, data})
    const me = await (await post('me')).json()
    assert.equal(me.email, 'local-test-user@hallpasslabs.test')
    return {post, actor: me.actor, client}
  }
  const first = await login(), second = await login()
  const actor = first.actor
  assert.equal(actor, second.actor)
  const sync = {actor, cursor: 0, ops: []}
  assert((await first.post('sync', {...sync, ops:[{
    id:crypto.randomUUID(), kind:'pref', key:'large', value:true, at:Date.now(),
  }]})).ok())
  assert((await (await second.post('sync',sync)).json()).changes.length > 0)
  assert((await first.post('auth/delete-user', {actor,confirmation:'DELETE'})).ok())
  for (const {post,client} of [first,second]) {
    assert.equal((await post('me')).status(), 401)
    assert.equal((await post('sync',sync)).status(), 401)
    await client.dispose()
  }
  const fresh = await login()
  assert.notEqual(fresh.actor, actor)
  assert.equal((await fresh.post('sync',sync)).status(),409)
  assert.deepEqual((await (await fresh.post('sync',{...sync, actor:fresh.actor})).json()).changes,[])
  assert.equal((await (await fresh.post('assess/status')).json()).verified,false)
  await fresh.post('auth/sign-out')
  await fresh.client.dispose()
  console.log('Disposable user deletion, second-session revocation and clean re-entry passed')
})().catch(error => { console.error(error); process.exitCode = 1 })
