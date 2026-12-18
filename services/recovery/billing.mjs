// Run node services/recovery/billing.mjs with the production billing environment
// and a read-only Stripe key. Only the authenticated archive associates actors
// with customers. Never infer ownership from email or replay checkout writes.
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { stripe, subscriptionState, verifyCloudPrice } from '../../website/server/billing.js'
import { billingTarget } from '../../website/server/targets.js'
import { drillCopy } from './drill.mjs'

class BillingFailure extends Error {}

function check(condition, reason) {
  if (!condition) throw new BillingFailure(reason)
}

async function read(config, resource, suffix) {
  try {
    return await stripe(config, resource + suffix)
  } catch {
    // Report the permission to investigate without any identifier or response.
    throw new BillingFailure('stripe-read-' + resource.replace('/', '-'))
  }
}

const customerId = /^cus_[a-zA-Z0-9]+$/
const statuses = new Set(['active', 'trialing', 'paused', 'past_due', 'unpaid', 'incomplete',
  'incomplete_expired', 'canceled'])

function bindings(rows) {
  const customers = new Map()
  const references = new Set()
  for (const [key, [, data]] of Object.entries(rows)) {
    if (!key.startsWith('profile:')) continue
    const billing = JSON.parse(data).billing
    if (!billing) continue
    for (const ref of [billing.session, billing.binding, billing.attempt]) {
      if (!ref) continue
      check(!references.has(ref), 'duplicate-billing-reference')
      references.add(ref)
    }
    // A profile can be captured before the first Stripe customer is created.
    if (!billing.customer) {
      check(!billing.session && !billing.attempt, 'missing-customer')
      continue
    }
    check(customerId.test(billing.customer), 'customer-id')
    check(!customers.has(billing.customer), 'duplicate-customer')
    customers.set(billing.customer, { session: billing.session, count: 0 })
  }
  return customers
}

// Read every page even if the archive has no customers. A checkpoint may
// predate a paid signup, and a scan by known customer alone would miss it.
async function subscriptions(config, customers, result) {
  const owners = new Map()
  const params = new URLSearchParams({ price: config.price, status: 'all', limit: '100' })
  while (true) {
    const page = await read(config, 'subscriptions', '?' + params)
    check(page.object === 'list' && Array.isArray(page.data) &&
      typeof page.has_more === 'boolean' && (!page.has_more || page.data.length), 'incomplete-list')
    for (const sub of page.data) {
      check(/^sub_[a-zA-Z0-9]+$/.test(sub.id) && !owners.has(sub.id), 'subscription-page-overlap')
      check(customerId.test(sub.customer) && statuses.has(sub.status) && !sub.items?.has_more,
        'subscription-shape')
      owners.set(sub.id, sub.customer)
      const entry = customers.get(sub.customer)
      // The deployed gateway rejects truncated per-customer histories.
      if (entry) check(++entry.count <= 100, 'customer-history-overflow')
      const state = subscriptionState(config, sub.customer, sub)
      if (!state) {
        // Deletion is allowed after the subscription has ended.
        result.ended++
        continue
      }
      check(entry, 'orphan-subscription')
      check(!entry.state, 'multiple-current-subscriptions')
      entry.state = state
      result[state.status]++
    }
    if (!page.has_more) return owners
    params.set('starting_after', page.data.at(-1).id)
  }
}

export async function reconcileBilling(rows, config) {
  check(config && /^price_[a-zA-Z0-9]+$/.test(config.price), 'billing-config')
  const customers = bindings(rows)
  const result = { customers: customers.size, checkouts: 0, active: 0, trialing: 0, attention: 0, ended: 0 }
  verifyCloudPrice(config, await read(config, 'prices', '/' + config.price))
  const owners = await subscriptions(config, customers, result)
  for (const [id, { session, state }] of customers) {
    const customer = await read(config, 'customers', '/' + id)
    check(customer.id === id && !customer.deleted, 'customer-reference')
    if (!session) continue
    check(/^cs_[a-zA-Z0-9_]+$/.test(session), 'checkout-id')
    const checkout = await read(config, 'checkout/sessions', '/' + session + '?expand[]=line_items')
    check(checkout.id === session && checkout.customer === id && checkout.mode === 'subscription' &&
      ['expired', 'open', 'complete'].includes(checkout.status), 'checkout-owner')
    check(checkout.line_items?.has_more === false && checkout.line_items.data?.length === 1 &&
      checkout.line_items.data[0].price?.id === config.price, 'checkout-price')
    if (checkout.status === 'complete' || checkout.subscription)
      check(owners.get(checkout.subscription) === id, 'checkout-subscription')
    check(checkout.status !== 'open' || !state?.access, 'conflicting-open-checkout')
    result.checkouts++
  }
  return { verified: true, ...result }
}

async function latest() {
  const config = billingTarget()
  check(config?.live, 'production-billing-config')
  // The archive verifier subprocess has no need for any Stripe credentials.
  delete process.env.HP_STRIPE_KEY
  const temp = mkdtempSync(join(tmpdir(), 'hp-billing-'))
  try {
    const { rows, journal, confirm } = await drillCopy(join(temp, 'copy'))
    const result = await reconcileBilling(rows, config)
    return { ...result, ...await confirm(), journalAt: new Date(journal.at / 1000).toISOString() }
  } finally {
    rmSync(temp, { recursive: true, force: true })
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.umask(0o077)
  try {
    console.log(JSON.stringify(await latest()))
  } catch (error) {
    // Never surface Stripe responses, account IDs, private files or raw errors.
    const failedCheck = error instanceof BillingFailure ? error.message : 'archive-or-stripe-read'
    console.error(JSON.stringify({ verified: false, failedCheck }))
    process.exitCode = 1
  }
}
