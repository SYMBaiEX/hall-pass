import { randomUUID } from 'node:crypto'
import { get, update, unchanged } from './db.js'
import { billingTarget } from './targets.js'
import resolvedPortal from './stripe-portal.json' with { type: 'json' }

function runtimeTarget() {
  const config = billingTarget()
  if (config?.portal !== 'auto') return config
  if (resolvedPortal.price !== config.price || !/^bpc_[a-zA-Z0-9]+$/.test(resolvedPortal.id))
    throw Error('Build the dedicated customer portal before starting billing')
  return { ...config, portal: resolvedPortal.id }
}

const trialDays = 7
const day = 86400
const now = () => Math.floor(Date.now() / 1000)
const grants = new Map()
const conflict = () => Response.json({ ok: false }, { status: 409 })

export async function stripe(config, path, body, idempotency) {
  const headers = { authorization: 'Bearer ' + config.key, 'Stripe-Version': '2025-09-30.clover' }
  if (idempotency) headers['Idempotency-Key'] = 'hp-' + idempotency
  const response = await fetch('https://api.stripe.com/v1/' + path, {
    method: body ? 'POST' : 'GET', headers, body: body && new URLSearchParams(body),
    redirect: 'error', signal: AbortSignal.timeout(6000),
  })
  if (!response.ok) {
    const error = (await response.json().catch(() => null))?.error
    const code = /^[a-z_]+$/.test(error?.code || '') ? error.code : 'unknown'
    throw Error('Stripe ' + path.split(/[/?]/)[0] + ' HTTP ' + response.status + ' (' + code + ')')
  }
  const value = await response.json()
  if (!value || (value.object !== 'list' && value.livemode !== config.live))
    throw Error('Invalid Stripe response')
  return value
}

function destination(url, host) {
  if (new URL(url).origin !== 'https://' + host) throw Error('Unexpected billing destination')
  return Response.json({ url })
}

export function verifyCloudPrice(config, price) {
  const recurring = price.recurring
  if (!price.active || price.id !== config.price || price.unit_amount !== 1199 || price.currency !== 'usd' ||
      recurring?.interval !== 'month' || recurring.interval_count !== 1 || recurring.usage_type !== 'licensed' ||
      recurring.trial_period_days || price.transform_quantity)
    throw Error('Stripe offer does not match Hall Pass Cloud')
}

export async function verifyOffer(config) {
  const [price, portal] = await Promise.all([
    stripe(config, 'prices/' + config.price),
    stripe(config, 'billing_portal/configurations/' + config.portal),
  ])
  verifyCloudPrice(config, price)
  const features = portal.features
  if (!portal.active || portal.id !== config.portal ||
      !features?.subscription_cancel?.enabled || features.subscription_cancel.mode !== 'immediately' ||
      !features.payment_method_update?.enabled || !features.invoice_history?.enabled ||
      features.subscription_update?.enabled)
    throw Error('Stripe offer does not match Hall Pass Cloud')
}

// Both live sign-in and disaster recovery classify the current Stripe record.
export function subscriptionState(config, customer, sub) {
  const item = sub.items.data.find(line => line.price.id === config.price)
  if (!item || sub.customer !== customer || sub.livemode !== config.live) throw Error('Unexpected subscription')
  if (['canceled', 'incomplete_expired'].includes(sub.status)) return null
  const until = Math.min(item.current_period_end, sub.cancel_at ?? Infinity,
    sub.status === 'trialing' ? sub.trial_end : Infinity)
  const access = ['trialing', 'active'].includes(sub.status) && !sub.pause_collection &&
    Number.isSafeInteger(until) && until > now()
  return { status: access ? sub.status : 'attention', access, until, trialDays: 0 }
}

// The authenticated profile stores only the binding. Stripe is authoritative,
// including after a return from Checkout, a renewal failure or cancellation.
async function plan(config, customer) {
  if (!customer) return { status: 'new', access: false, trialDays }
  if (!/^cus_[a-zA-Z0-9]+$/.test(customer)) throw Error('Invalid billing profile')
  const list = await stripe(config, 'subscriptions?' + new URLSearchParams({
    customer, price: config.price, status: 'all', limit: '100',
  }))
  if (list.has_more || !Array.isArray(list.data)) throw Error('Incomplete subscription list')
  let result = { status: list.data.length ? 'ended' : 'new', access: false, trialDays: list.data.length ? 0 : trialDays }
  for (const sub of list.data) {
    const state = subscriptionState(config, customer, sub)
    if (!state) continue
    result = state
    if (state.access) break
  }
  return result
}

export async function hasCloud(actor) {
  const config = runtimeTarget()
  if (!config) return true
  const customer = (await get('profile:' + actor))?.value?.billing?.customer
  if (!customer) return false
  const key = [actor, config.price, customer].join('/')
  if (grants.get(key) > now()) return true
  const state = await plan(config, customer)
  if (state.access) {
    if (grants.size >= 2048) grants.delete(grants.keys().next().value)
    grants.set(key, Math.min(now() + 30, state.until))
  }
  return state.access
}

// Serialize checkout and deletion across tabs and server instances. Retry a
// lost Stripe response under the same idempotency key after a lease expires.
async function exclusive(actor, fn) {
  const key = 'profile:' + actor
  const token = randomUUID()
  const profile = await update(key, p => p?.billing?.lock?.until > now() ? unchanged : {
    ...p, billing: { ...p?.billing, lock: { token, until: now() + 90 } },
  })
  if (profile.billing.lock.token !== token) return conflict()
  const billing = profile.billing
  async function save(changes) {
    const next = await update(key, p => {
      if (p?.billing?.lock?.token !== token || p.billing.lock.until <= now()) throw Error('Billing lease expired')
      return { ...p, billing: { ...p.billing, ...changes } }
    })
    Object.assign(billing, next.billing)
  }
  let deleted = false
  try {
    return await fn(billing, save, () => { deleted = true })
  } finally {
    if (!deleted) await save({ lock: null })
  }
}

async function checkout(config, current, billing, save) {
  await verifyOffer(config)
  if (!billing.customer) {
    if (!billing.binding) await save({ binding: randomUUID() })
    const customer = await stripe(config, 'customers', current.email ? { email: current.email } : {}, billing.binding)
    if (!/^cus_[a-zA-Z0-9]+$/.test(customer.id)) throw Error('Expected Stripe customer')
    await save({ customer: customer.id })
  }
  const customer = billing.customer
  let completed = false
  if (billing.session) {
    const previous = await stripe(config, 'checkout/sessions/' + billing.session)
    if (previous.customer !== customer) throw Error('Unexpected checkout customer')
    if (previous.status === 'open') {
      const state = await plan(config, customer)
      return state.access || state.status === 'attention' ? conflict() : destination(previous.url, 'checkout.stripe.com')
    }
    completed = previous.status === 'complete'
    if (!completed && previous.status !== 'expired') return conflict()
    if (completed && !previous.subscription) return conflict()
  }
  const state = await plan(config, customer)
  if (state.access || state.status === 'attention' || (completed && state.status === 'new'))
    return conflict()
  if (!billing.attempt) await save({ attempt: randomUUID() })
  const session = await startSubscription(config, customer, state.trialDays, billing.attempt)
  await save({ session: session.id, attempt: null })
  return session.status === 'open' ? destination(session.url, 'checkout.stripe.com') : conflict()
}

export async function startSubscription(config, customer, days, attempt) {
  const back = config.origin + '/billing'
  const session = await stripe(config, 'checkout/sessions', {
    customer, mode: 'subscription', payment_method_collection: 'always',
    // This merchant also serves other products. Brand only our Checkout.
    'branding_settings[display_name]': 'Hall Pass Labs',
    'branding_settings[button_color]': '#191919',
    'branding_settings[icon][type]': 'url',
    'branding_settings[icon][url]': 'https://hallpasslabs.com/media/TouchIcon.png',
    'line_items[0][price]': config.price, 'line_items[0][quantity]': '1',
    ...(days ? { 'subscription_data[trial_period_days]': String(days) } : {}),
    success_url: back + '?success=1', cancel_url: back,
  }, attempt)
  if (session.customer !== customer || !/^cs_[a-zA-Z0-9_]+$/.test(session.id)) throw Error('Unexpected session')
  return session
}

export async function billingRoute(action, current, body) {
  const config = runtimeTarget()
  if (action !== 'status' && (!config || body?.actor !== current.actor)) return conflict()
  if (action === 'checkout') return exclusive(current.actor, (billing, save) => checkout(config, current, billing, save))
  const customer = (await get('profile:' + current.actor))?.value?.billing?.customer
  const identity = { actor: current.actor, email: current.email, provider: current.provider }
  if (!config) return Response.json({ ...identity, status: 'open', access: true })
  const state = await plan(config, customer)
  grants.delete([current.actor, config.price, customer].join('/'))
  if (action === 'status') return Response.json({
    ...identity, ...state, manage: !!customer && state.status !== 'new',
    firstCharge: state.trialDays ? now() + trialDays * day : null,
  })
  if (!customer) return conflict()
  const portal = await stripe(config, 'billing_portal/sessions', {
    customer, configuration: config.portal, return_url: config.origin + '/billing',
  })
  return destination(portal.url, 'billing.stripe.com')
}

export async function withBillingDeletion(actor, remove) {
  const config = runtimeTarget()
  if (!config) {
    // A rollback must never strand a paying customer without a profile.
    if ((await get('profile:' + actor))?.value?.billing?.customer)
      return Response.json({ ok: false }, { status: 503 })
    return remove()
  }
  return exclusive(actor, async (billing, save, deleted) => {
    if (billing.customer) {
      const open = await stripe(config, 'checkout/sessions?customer=' + billing.customer + '&status=open&limit=1')
      if (!Array.isArray(open.data)) throw Error('Expected checkout list')
      if (open.data.length) await stripe(config, 'checkout/sessions/' + open.data[0].id + '/expire', {})
      const state = await plan(config, billing.customer)
      if (open.has_more || state.access || state.status === 'attention')
        return Response.json({ ok: false }, { status: 402 })
    }
    await save({})
    const result = await remove()
    deleted()
    return result
  })
}
