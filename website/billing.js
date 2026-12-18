import { providerLabel } from '/identity.js'

const element = id => document.getElementById(id)
const actionIds = ['checkout', 'portal', 'login', 'study', 'refresh', 'settings']
const date = seconds => new Date(seconds * 1000).toLocaleDateString(undefined, { dateStyle: 'long' })
let actor
let busy = false

function show(title, details, ...actions) {
  element('summary').textContent = title
  element('details').textContent = details
  for (const id of actionIds) element(id).hidden = !actions.includes(id)
}

function display(state) {
  actor = state.actor
  element('account').hidden = false
  element('account').textContent = [state.email, providerLabel(state.provider), 'Profile ' + actor.slice(0, 8)].filter(Boolean).join(' · ')
  const manage = state.manage ? ['portal', 'settings'] : ['settings']
  const cancel = 'Cancel in Stripe to end Cloud access immediately.'
  switch (state.status) {
    case 'open':
      show('Open access', 'No payment is required. We’ll ask you to opt in before any billing starts.', 'study', 'settings')
      break
    case 'active':
      show('Subscribed · $11.99 USD / month', 'Current period ends ' + date(state.until) + '. ' + cancel, 'study', ...manage)
      break
    case 'trialing':
      show('Trial ends ' + date(state.until), 'Then $11.99 USD monthly until canceled. Cancel before the trial ends to avoid the first charge.', 'study', ...manage)
      break
    case 'attention':
      show('Check your subscription', 'Review your payment method and invoices in Stripe. Your saved work stays on this device.', ...manage, 'refresh')
      break
    case 'ended':
      show('Restart for $11.99 USD / month', 'Your first payment is due when you confirm in Stripe. Renews monthly until canceled. ' + cancel, 'checkout', ...manage)
      break
    case 'new':
      show('7 days free, then $11.99 USD / month', 'Card required. If you start now, expect your first charge on ' + date(state.firstCharge) + '. Renews monthly until canceled. Cancel in Stripe before your trial ends to avoid the first charge.', 'checkout', ...manage)
      break
    default: throw Error()
  }
}

async function request(action) {
  if (busy) return
  busy = true
  document.querySelectorAll('button').forEach(button => { button.disabled = true })
  try {
    const response = await fetch('/api/billing/' + action, {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(action === 'status' ? {} : { actor }),
    })
    if (response.status === 401) {
      element('account').hidden = true
      show('Choose your profile', 'Use the same sign-in method as on your Mac. Google, GitHub and email each open a separate profile.', 'login')
      return
    }
    if (response.status === 409) {
      element('account').hidden = true
      show('Check your current plan', 'Your profile or checkout may have changed. Refresh before continuing.', 'refresh')
      return
    }
    if (!response.ok) throw Error()
    const data = await response.json()
    if (action === 'status') {
      if (new URLSearchParams(location.search).has('success')) {
        if (!data.access) {
          show('Checking your subscription', 'Stripe hasn’t confirmed access yet. Check again in a moment before starting another checkout.', 'refresh')
          return
        }
        history.replaceState(null, '', '/billing')
      }
      display(data)
    } else {
      const url = new URL(data.url)
      if (url.origin !== (action === 'portal' ? 'https://billing.stripe.com' : 'https://checkout.stripe.com')) throw Error()
      location.assign(url.href)
    }
  } catch {
    show('Billing is unavailable', 'We couldn’t confirm your plan. Check again or contact support before trying another payment.', 'refresh')
  } finally {
    busy = false
    document.querySelectorAll('button').forEach(button => { button.disabled = false })
  }
}

for (const id of ['checkout', 'portal']) element(id).onclick = () => request(id)
element('refresh').onclick = () => request('status')
window.addEventListener('pageshow', () => request('status'))
