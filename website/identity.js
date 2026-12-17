// Local hints help locate a profile. Only the gateway establishes identity.
// Never store a display name, email, grant, or password with a hint.
const hintsKey = 'hallpass.signin.profiles.v1'
const actorPattern = /^[a-f0-9]{64}$/
const labels = {
  google: 'Google',
  github: 'GitHub',
  email: 'Email and password',
  oidc: 'SpacetimeAuth',
  unknown: 'Original sign-in method',
}

function method(value) {
  return typeof value === 'string' && Object.hasOwn(labels, value) ? value : 'unknown'
}

export function providerLabel(provider) {
  return labels[method(provider)]
}

export function recentAccounts() {
  try {
    const items = JSON.parse(localStorage.getItem(hintsKey))
    if (!Array.isArray(items)) return []
    return items.filter(item => typeof item?.actor === 'string' && actorPattern.test(item.actor))
      .filter((item, index) => index < 4 || item.pending === true)
      .map(({ actor, provider, pending }) => ({ actor, provider: method(provider), ...(pending === true && {pending:true}) }))
  } catch {
    return []
  }
}

export function rememberAccount(actor, provider, pending) {
  if (typeof actor !== 'string' || !actorPattern.test(actor)) return
  const items = recentAccounts()
  const previous = items.find(item => item.actor === actor)
  const known = method(provider)
  const current = { actor, provider: known === 'unknown' && previous ? previous.provider : known }
  if (pending ?? previous?.pending) current.pending = true
  if (previous === items[0] && previous?.provider === current.provider && previous.pending === current.pending) return
  try {
    localStorage.setItem(hintsKey, JSON.stringify([current, ...items.filter(item => item !== previous)].filter((item, index) => index < 4 || item.pending)))
  } catch {}
}

export function forgetAccount(actor) {
  try {
    const remaining = recentAccounts().filter(item => item.actor !== actor)
    if (remaining.length) localStorage.setItem(hintsKey, JSON.stringify(remaining))
    else localStorage.removeItem(hintsKey)
  } catch {}
}

export function resumeURL(actor, provider, next) {
  const query = new URLSearchParams()
  if (typeof actor === 'string' && actorPattern.test(actor)) query.set('resume', actor)
  if (method(provider) !== 'unknown') query.set('method', provider)
  if (typeof next === 'string' && /^\/(?![/\\])/.test(next) && next.length <= 512) query.set('next', next)
  return '/api/auth/login?' + query
}
