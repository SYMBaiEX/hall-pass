// Build time only. Never mutate an account's default portal or other products.
import { writeFile } from 'node:fs/promises'
import { randomUUID } from 'node:crypto'
import { stripe, startSubscription, verifyOffer } from './billing.js'

async function dedicatedPortal(config) {
  const tag = 'hall-pass-cloud-v1'
  const route = 'billing_portal/configurations'
  const list = await stripe(config, route + '?active=true&limit=100')
  const matches = list.data.filter(item => item.metadata?.hall_pass === tag)
  if (list.has_more || matches.length > 1) throw Error('Specify the Hall Pass portal ID explicitly')
  if (matches.length) return matches[0].id
  const portal = await stripe(config, route, {
    'metadata[hall_pass]': tag,
    'business_profile[headline]': 'Manage your Hall Pass Cloud subscription',
    'business_profile[privacy_policy_url]': 'https://hallpasslabs.com/privacy',
    'business_profile[terms_of_service_url]': 'https://hallpasslabs.com/terms',
    'features[customer_update][enabled]': 'false',
    'features[subscription_cancel][enabled]': 'true',
    'features[subscription_cancel][mode]': 'immediately',
    'features[subscription_cancel][proration_behavior]': 'none',
    'features[invoice_history][enabled]': 'true',
    'features[payment_method_update][enabled]': 'true',
    'features[subscription_update][enabled]': 'false',
  }, tag)
  return portal.id
}

export async function prepareBilling(target) {
  const portal = target.portal === 'auto' ? await dedicatedPortal(target) : target.portal
  const config = { ...target, portal }
  await verifyOffer(config)
  if (target.portal === 'auto') {
    await writeFile(new URL('./stripe-portal.json', import.meta.url), JSON.stringify({ id: portal, price: config.price }))
  }
  console.log('Verified Hall Pass Cloud price and portal', portal)
  if (process.env.HP_STRIPE_SANDBOX_CHECK !== '1') return
  if (config.live) throw Error('Sandbox test requires test mode')
  const customer = await stripe(config, 'customers', { description: 'Hall Pass sandbox integration test' }, 'sandbox-integration')
  const list = await stripe(config, 'subscriptions?customer=' + customer.id + '&price=' + config.price + '&status=all')
  if (list.data.length) throw Error('Expected an unused sandbox customer')
  const session = await startSubscription(config, customer.id, 7, randomUUID())
  try {
    const checkout = await stripe(config, 'checkout/sessions/' + session.id)
    if (checkout.amount_total !== 0 || checkout.status !== 'open' || checkout.mode !== 'subscription' ||
        checkout.payment_method_collection !== 'always' || checkout.customer !== customer.id)
      throw Error('Unexpected trial checkout')
    const visit = await stripe(config, 'billing_portal/sessions', {
      customer: customer.id, configuration: portal, return_url: config.origin + '/billing',
    })
    if (new URL(visit.url).hostname !== 'billing.stripe.com') throw Error('Invalid portal URL')
  } finally {
    await stripe(config, 'checkout/sessions/' + session.id + '/expire', {})
  }
  console.log('Verified sandbox customer, subscription lookup, trial Checkout, portal session and checkout expiration')
}
