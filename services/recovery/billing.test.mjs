import assert from 'node:assert/strict'
import test from 'node:test'
import { reconcileBilling } from './billing.mjs'

const price = { id: 'price_fixture', active: true, currency: 'usd', unit_amount: 1199, livemode: false,
  recurring: { interval: 'month', interval_count: 1, usage_type: 'licensed' } }
const config = { live: false, key: 'synthetic', price: price.id }
const end = Math.floor(Date.now() / 1000) + 3600

function archive(...billing) {
  return Object.fromEntries(billing.map((b,i) =>
    ['profile:' + i.toString(16).padStart(64,'0'), [1, JSON.stringify({ billing: b })]]))
}

function subscription(ref, status, overrides = {}) {
  return { id: 'sub_' + ref, customer: 'cus_' + ref, status, livemode: false, trial_end: end,
    items: { data: [{ price, current_period_end: end }], has_more: false }, ...overrides }
}

function stripe(t, ...pages) {
  const state = { price, cursors: [], calls: [], customer: {}, checkout: {} }
  let offset = 0
  t.mock.method(globalThis, 'fetch', async (url, options) => {
    const { origin, pathname, searchParams } = new URL(url)
    assert.equal(origin, 'https://api.stripe.com')
    assert.equal(options.method, 'GET')
    assert.equal(options.redirect, 'error')
    assert.equal(options.body, undefined)
    state.calls.push(pathname)
    if (pathname === '/v1/prices/price_fixture') return Response.json(state.price)
    if (pathname === '/v1/subscriptions') {
      assert.equal(searchParams.get('price'), price.id)
      assert.equal(searchParams.get('status'), 'all')
      assert.equal(searchParams.get('customer'), null)
      const cursor = searchParams.get('starting_after')
      state.cursors.push(cursor)
      if (!cursor) offset = 0
      const data = pages[offset++]
      return Response.json({ object: 'list', data, has_more: offset < pages.length })
    }
    const id = pathname.split('/').at(-1)
    if (pathname.startsWith('/v1/customers/')) return Response.json({
      id, livemode: false, email: 'private@example.test', ...state.customer,
    })
    if (pathname.startsWith('/v1/checkout/sessions/')) {
      assert.equal(searchParams.get('expand[]'), 'line_items')
      return Response.json({
        id, customer: 'cus_A', livemode: false, mode: 'subscription', status: 'complete', subscription: 'sub_A',
        line_items: { has_more: false, data: [{ price }] }, ...state.checkout,
      })
    }
    throw Error('Unexpected request')
  })
  return state
}

const pending = { binding: '23434587-ec47-4282-9a63-e6b980cf6225' }
const checkout = { customer: 'cus_A', session: 'cs_test_A' }

test('recovery reads all pages, recomputes access and reports no private identifiers', async t => {
  const fake = stripe(t,
    [subscription('deleted', 'canceled'), subscription('A', 'active')],
    [subscription('B', 'trialing'), subscription('C', 'past_due'), subscription('D', 'trialing', { trial_end: 1 })],
    [subscription('E', 'active', { pause_collection: {} }), subscription('F','active',{ cancel_at: 1 })])
  const rows = archive(pending, checkout, ...['B','C','D','E','F','G'].map(id => ({ customer: 'cus_' + id })))
  const result = await reconcileBilling(rows, config)
  assert.deepEqual(fake.cursors, [null, 'sub_A', 'sub_D'])
  assert.deepEqual(result, {
    verified: true, customers: 7, checkouts: 1, active: 1, trialing: 1, attention: 4, ended: 1,
  })
})

test('the reverse scan catches a later signup even when no profile is in the archive', async t => {
  stripe(t, [subscription('old', 'incomplete_expired')], [subscription('new', 'trialing')])
  await assert.rejects(reconcileBilling({}, config), /orphan-subscription/)
})

test('ambiguous or missing profile bindings stop before Stripe', async t => {
  const fake = stripe(t, [])
  await assert.rejects(reconcileBilling(archive(checkout, { customer: 'cus_A' }), config), /duplicate-customer/)
  await assert.rejects(reconcileBilling(archive(pending, pending), config), /duplicate-billing-reference/)
  await assert.rejects(reconcileBilling(archive({ session: checkout.session }), config), /missing-customer/)
  assert.equal(fake.calls.length, 0)
})

test('checkout and customer references are checked independently', async t => {
  const fake = stripe(t, [subscription('A','active')])
  const rows = archive(checkout)
  fake.checkout = { customer: 'cus_wrong' }
  await assert.rejects(reconcileBilling(rows, config), /checkout-owner/)
  fake.checkout = { subscription: 'sub_wrong' }
  await assert.rejects(reconcileBilling(rows, config), /checkout-subscription/)
  fake.checkout = { line_items: { has_more: false, data: [{ price: { id: 'price_other' } }] } }
  await assert.rejects(reconcileBilling(rows, config), /checkout-price/)
  fake.checkout = { status: 'open', subscription: null }
  await assert.rejects(reconcileBilling(rows, config), /conflicting-open-checkout/)
  fake.customer = { deleted: true }
  await assert.rejects(reconcileBilling(rows, config), /customer-reference/)
})

test('multiple current subscriptions for a single customer block cutover', async t => {
  stripe(t, [subscription('A','active'), subscription('B','past_due',{ customer:'cus_A' })])
  await assert.rejects(reconcileBilling(archive(checkout), config), /multiple-current-subscriptions/)
})

test('truncated, repeated or mismatched Stripe results fail closed', async t => {
  const rows = archive(checkout)
  for (const [name, pages, reason] of [
    ['overlap', [[subscription('A','active')], [subscription('A','active')]], /subscription-page-overlap/],
    ['empty', [[], []], /incomplete-list/],
    ['mode', [[subscription('A','active',{ livemode: true })]], /Unexpected subscription/],
    ['wrong item', [[subscription('A','active',{ items: {data: []} })]], /Unexpected subscription/],
    ['over 100 for one customer', [Array.from({length: 100}, (_,i) =>
      subscription(i, 'canceled', {customer:'cus_A'})), [subscription('A','active')]], /customer-history-overflow/],
  ]) await t.test(name, async subtest => {
    stripe(subtest, ...pages)
    await assert.rejects(reconcileBilling(rows, config), reason)
  })
})

test('a different price or unavailable billing system never passes by default', async t => {
  const fake = stripe(t, [])
  fake.price = { ...price, unit_amount: 999 }
  await assert.rejects(reconcileBilling({}, config), /Stripe offer/)
  t.mock.method(globalThis, 'fetch', async () => new Response('private', {status: 503}))
  await assert.rejects(reconcileBilling({}, config), { message: 'stripe-read-prices' })
})
