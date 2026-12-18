import test from 'node:test'
import assert from 'node:assert/strict'
import { billingTarget } from './targets.js'

const actor = 'a'.repeat(64)
const origin = 'http://127.0.0.1:7402'
process.env.HP_ORIGIN = origin
const { default: portal } = await import('../api/portal.js')
const config = { HP_STRIPE_KEY: 'rk_test_fixture', HP_STRIPE_PRICE: 'price_cloud',
  HP_STRIPE_PORTAL: 'bpc_cloud', HP_ORIGIN: origin }
const end = Math.floor(Date.now() / 1000) + 600
const price = { id: 'price_cloud', active: true, unit_amount: 1199, currency: 'usd',
  recurring: { interval: 'month', interval_count: 1, usage_type: 'licensed' } }

test('incomplete billing configuration and crossed environments cannot enable checkout', () => {
  assert.equal(billingTarget({}), null)
  assert.throws(() => billingTarget({ HP_STRIPE_PRICE: 'price_cloud' }))
  assert.throws(() => billingTarget({ ...config, VERCEL_ENV: 'production', HP_ORIGIN: 'https://hallpasslabs.com' }))
  assert.throws(() => billingTarget({ ...config, HP_STRIPE_KEY: 'rk_live_fixture' }))
  assert.equal(billingTarget(config).live, false)
})

function fixture(t) {
  const original = process.env
  process.env = { ...config, HP_DB_TOKEN: 'synthetic', HP_DB_URL: 'https://fake.invalid' }
  t.after(() => { process.env = original })
  const f = { profile: null, version: 0, sessions: [], subs: [], price, open: false, calls: [], deleted: false }
  const send = (path, payload, token = actor) => portal.fetch(new Request(origin + path, {
    method: payload ? 'POST' : 'GET', body: JSON.stringify(payload),
    headers: { origin, 'content-type': 'application/json', ...(token ? { authorization: 'Bearer ' + token } : {}) },
  }))
  f.send = send
  f.checkout = (payload = { actor }) => send('/api/billing/checkout', payload)
  f.status = () => send('/api/billing/status', {}).then(r => r.json())
  f.remove = () => send('/api/auth/delete-user', { actor, confirmation: 'DELETE' })
  f.sync = () => send('/api/sync', { actor, cursor: 0, ops: [] })
  f.sub = (status, until = end) => {
    f.open = false
    f.subs = [{ customer: 'cus_A', livemode: false, status, trial_end: until,
      items: { data: [{ current_period_end: end, price }] } }]
  }
  t.mock.method(globalThis, 'fetch', async (url, options) => {
    const { origin, pathname, searchParams } = new URL(url)
    if (origin === 'https://fake.invalid') {
      const [, key, version, encoded] = JSON.parse(options.body)
      if (pathname.endsWith('/hp_get') && !JSON.parse(options.body)[0].startsWith('session:')) return Response.json('null')
      if (pathname.endsWith('/hp_get')) return Response.json(JSON.stringify([1, {
        actor, name: 'Learner', provider: 'github', v: 1, createdAt: 1, expiresAt: Date.now() + 60000, email: 'learner@example.test',
      }]))
      if (pathname.endsWith('/hp_actor_get')) return Response.json(JSON.stringify(
        key === 'profile:' + actor && f.profile ? [f.version, f.profile] : null))
      if (pathname.endsWith('/hp_actor_cas')) {
        assert.equal(key, 'profile:' + actor)
        if (version !== f.version) return new Response('cas version mismatch', {status: 409})
        f.version++
        f.profile = JSON.parse(encoded)
      }
      if (pathname.endsWith('/hp_delete_account')) f.deleted = true
      return new Response('')
    }
    assert.equal(origin, 'https://api.stripe.com')
    const body = Object.fromEntries(options.body || [])
    f.calls.push({ pathname, body, key: options.headers['Idempotency-Key'] })
    const ok = data => Response.json({ livemode: false, ...data })
    const session = { id: 'cs_test_A', customer: 'cus_A', status: f.open ? 'open' : 'complete',
      subscription: f.open ? null : 'sub_A', url: 'https://checkout.stripe.com/c/pay/example' }
    switch (pathname) {
      case '/v1/prices/price_cloud': return ok(f.price)
      case '/v1/billing_portal/configurations/bpc_cloud': return ok({
        id: 'bpc_cloud', active: true, features: { invoice_history: { enabled: true },
          subscription_cancel: { enabled: true, mode: 'immediately' }, payment_method_update: { enabled: true } },
      })
      case '/v1/customers': return ok({ id: 'cus_A' })
      case '/v1/checkout/sessions':
        if (!options.body) return ok({ object: 'list', data: f.open ? [session] : [] })
        f.sessions.push(body)
        f.open = true
        return ok({ ...session, status: 'open' })
      case '/v1/checkout/sessions/cs_test_A': return ok(session)
      case '/v1/checkout/sessions/cs_test_A/expire': f.open = false; return ok({status:'expired'})
      case '/v1/subscriptions':
        assert.equal(searchParams.get('customer'), 'cus_A')
        assert.equal(searchParams.get('price'), 'price_cloud')
        return f.unavailable ? new Response('', {status:503}) : ok({ object:'list', data:f.subs })
      case '/v1/billing_portal/sessions': return ok({url:'https://billing.stripe.com/p/session/example'})
      default: throw Error('Unexpected test request')
    }
  })
  return f
}

test('signup and account management remain open, hosted study requires an entitlement', async t => {
  const f = fixture(t)
  assert.equal((await f.send('/api/billing/checkout', {actor}, null)).status, 401)
  assert.equal((await f.checkout({actor:'b'.repeat(64)})).status, 409)
  assert.equal((await f.status()).status, 'new')
  for (const page of ['/dashboard?success=1', '/learn', '/workspace', '/lab', '/certificates']) {
    const response = await f.send(page)
    assert.equal(response.status, 303)
    assert.equal(response.headers.get('location'), '/billing')
  }
  for (const page of ['/settings', '/profile']) assert.equal((await f.send(page)).status, 200)
  assert.equal((await f.sync()).status, 402)
  assert.equal((await f.send('/data/catalog.json')).status, 402)
  assert.equal((await f.send('/api/run', {})).status, 402)
  assert.equal(f.calls.length, 0)
})

test('checkout is bound to the actor, deduplicated and retained across profile changes', async t => {
  const f = fixture(t)
  const attempts = await Promise.all([f.checkout({actor, customer:'cus_other', price:'price_other'}), f.checkout()])
  assert.ok(attempts.some(r => r.status === 200))
  assert.equal((await f.checkout()).status, 200)
  assert.equal(f.sessions.length, 1)
  const body = f.sessions[0]
  assert.equal(body.customer, 'cus_A')
  assert.equal(body['branding_settings[display_name]'], 'Hall Pass Labs')
  assert.equal(body['branding_settings[icon][url]'], 'https://hallpasslabs.com/media/TouchIcon.png')
  assert.equal(body['line_items[0][price]'], price.id)
  assert.equal(body['subscription_data[trial_period_days]'], '7')
  assert.equal(body.payment_method_collection, 'always')
  assert.equal(body.success_url, origin + '/billing?success=1')
  assert.ok(f.calls.find(call => call.body.mode === 'subscription').key)
  await f.send('/api/profile', {actor, displayName:'Learner', billing:{customer:'cus_other'}})
  assert.equal(f.profile.name, 'Learner')
  assert.equal(f.profile.billing.customer, 'cus_A')
  assert.equal((await f.sync()).status, 402)
  f.sub('trialing')
  assert.equal((await f.status()).access, true)
  assert.equal((await f.send('/dashboard')).status, 200)
  assert.equal((await f.checkout()).status, 409)
  assert.equal((await f.remove()).status, 402)
  assert.equal(f.deleted, false)
  assert.equal((await f.send('/api/billing/portal', {actor})).status, 200)
  assert.equal(f.calls.at(-1).body.configuration, 'bpc_cloud')
  f.sub('active')
  assert.equal((await f.status()).status, 'active')
  assert.equal((await f.sync()).status, 200)
  f.sub('past_due')
  assert.equal((await f.status()).access, false)
  assert.equal((await f.sync()).status, 402)
  assert.equal((await f.checkout()).status, 409)
  f.sub('trialing', 1)
  assert.equal((await f.status()).access, false)
  f.sub('canceled')
  assert.equal((await f.status()).trialDays, 0)
  assert.equal((await f.checkout()).status, 200)
  assert.equal(f.sessions[1]['subscription_data[trial_period_days]'], undefined)
  assert.equal((await f.remove()).status, 200)
  assert.equal(f.open, false)
  assert.equal(f.deleted, true)
})

test('mismatched price and Stripe outages fail closed', async t => {
  const f = fixture(t)
  f.price = { ...price, unit_amount: 1200 }
  assert.equal((await f.checkout()).status, 503)
  assert.equal(f.sessions.length, 0)
  f.price = price
  await f.checkout()
  f.unavailable = true
  assert.equal((await f.sync()).status, 503)
  assert.equal((await f.remove()).status, 503)
  assert.equal(f.deleted, false)
})
