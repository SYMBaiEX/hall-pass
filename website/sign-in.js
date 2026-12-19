function mountSignIn(signal) {
  const params = new URLSearchParams(location.search)
  const form = document.querySelector('#email-form')
  const submit = form.querySelector('[type=submit]')
  const { email, password, code } = form.elements
  const reveal = document.querySelector('#reveal')
  const mode = document.querySelector('#mode')
  const forgot = document.querySelector('#forgot')
  const resend = document.querySelector('#resend')
  const notice = form.querySelector('[role=alert]')
  function clearInvalidCode() {
    code.removeAttribute('aria-invalid')
    code.setAttribute('aria-describedby', 'description')
  }
  code.oninput = clearInvalidCode
  const description = document.querySelector('#description')
  const native = params.has('port')
  const resume = params.get('resume')
  const method = params.get('method')
  const oidc = method === 'oidc'
  const pinned = oidc || (resume && ['email', 'github', 'google'].includes(method))
  const socialOnly = pinned && method !== 'email'
  const title = resume ? 'Welcome back' : 'Sign in'
  const history = document.querySelector('#profile-history')
  const welcome = resume
    ? 'Sign in to the original profile to sync your saved work.' +
      (native ? ' If the browser return times out, restart sign-in in the Hall Pass app.' : '')
    : native
    ? 'Sign in or create an account to return to the Hall Pass app. If this window times out, start again in the app.'
    : description.textContent

  function path(provider) {
    const values = new URLSearchParams(provider === 'oidc' ? {} : { provider })
    for (const name of ['port', 'state', 'challenge', 'next', 'resume', 'method'])
      if (params.has(name)) values.set(name, params.get(name))
    return '/api/auth/login?' + values
  }
  const providers = document.querySelector('.providers')
  const separator = document.querySelector('.or')
  for (const id of ['google', 'github', 'oidc']) {
    const link = document.getElementById(id)
    link.href = path(id)
    link.hidden = pinned ? method !== id : id === 'oidc'
  }
  providers.classList.toggle('single', !!socialOnly)
  providers.hidden = !!pinned && !socialOnly
  separator.hidden = !!pinned
  form.hidden = document.querySelector('.email-actions').hidden = !!socialOnly
  mode.hidden = !!resume
  document.querySelector('h1').textContent = title
  if (resume && !native) {
    const other = document.querySelector('#switch-account')
    other.hidden = false
    other.href = '/api/auth/login?' + new URLSearchParams({next: params.get('next') || '/dashboard'})
  }

  const reason = params.get('error')
  if ((reason === 'expired' && !resume && !native && !params.has('next')) || reason === 'unavailable') {
    // A lost flow binding cannot safely reconstruct the original destination.
    providers.hidden = separator.hidden = form.hidden = document.querySelector('.email-actions').hidden = true
    const link = document.querySelector('#switch-account')
    link.hidden = native
    link.href = '/api/auth/login'
    link.textContent = 'Start a new browser sign-in'
    document.querySelector('h1').textContent = reason === 'expired' ? 'Sign-in expired' : 'Method unavailable'
    description.textContent = reason === 'expired'
      ? 'Return to your original tab or Hall Pass app and restart sign-in there to resume your saved work.'
      : 'This server doesn’t offer your original sign-in method. Return to the original Hall Pass site to resume your saved work.'
    return
  }

  // Recent profiles are navigation hints only. The server verifies the actor
  // before opening the destination or returning a code to the app.
  import('/identity.js').then(({providerLabel, recentAccounts, resumeURL}) => {
    if (signal?.aborted) return
    if (resume && /^[a-f0-9]{64}$/.test(resume)) {
      const label = document.createElement('div')
      label.className = 'resume-method'
      label.textContent = providerLabel(method) + ' · ' + resume.slice(0, 8)
      description.before(label)
    } else if (!native && !oidc) {
      for (const item of recentAccounts()) {
        const link = document.createElement('a')
        link.href = resumeURL(item.actor, item.provider, params.get('next'))
        link.textContent = providerLabel(item.provider) + ' · ' + item.actor.slice(0, 8) + (item.pending ? ' · Changes on this device' : '')
        history.querySelector('div').append(link)
      }
      history.hidden = !history.querySelector('a')
    }
  }).catch(() => {})

  function visibility(show) {
    password.type = show ? 'text' : 'password'
    reveal.setAttribute('aria-label', show ? 'Hide password' : 'Show password')
  }
  reveal.onclick = () => visibility(password.type === 'password')
  reveal.hidden = forgot.hidden = false
  description.textContent = welcome
  if (params.get('cleanup') === 'unconfirmed') {
    const status = document.querySelector('#return-notice')
    status.hidden = false
    status.textContent = 'Offline downloads may still be on this device. Sign back in and use Settings to remove lesson downloads. Sync or export queued edits before clearing site data.'
  } else if (params.has('error')) {
    const status = document.querySelector('#return-notice')
    status.hidden = false
    const error = params.get('error')
    status.textContent = error === 'account'
      ? 'That account belongs to another profile. Try the original account. Your saved work is still on this device.'
      : error === 'cancelled'
        ? 'Sign-in cancelled. You can try again when you’re ready.'
        : error === 'expired'
          ? 'This sign-in expired. Restart sign-in in the same app or tab.'
          : 'Sign-in didn’t finish. Please try again.'
  }

  const screens = {
    login: [title, welcome, 'Sign in with email'],
    signup: ['Create account', 'Enter your email and choose a password. We’ll send a code to verify your address.', 'Create email account'],
    recover: [
      'Forgot password?',
      'Enter the email you verified with Hall Pass. If you use Google or GitHub, reset your password with that provider.',
      'Send reset code',
    ],
    reset: [
      'Reset password',
      'If this email has a verified password account, check your inbox and spam folder. Codes expire in 10 minutes. If nothing arrives, try again later.',
      'Reset password',
    ],
    register: [
      'Verify your email',
      'Check your inbox for a code. It expires in 10 minutes. Already have an account? Sign in instead.',
      'Verify and create account',
    ],
  }
  let step = 'login'
  // Keep the original request only while waiting for a code. Resends use the same credentials.
  let pending = null
  function show(next, request = null) {
    clearInvalidCode()
    step = next
    pending = request
    const login = step === 'login'
    const signup = step === 'signup'
    const reset = step === 'reset'
    const [title, instructions, action] = screens[step]
    document.querySelector('h1').textContent = title
    description.textContent = instructions
    submit.querySelector('span').textContent = action
    providers.hidden = separator.hidden = !!pinned || (!login && !signup)
    mode.hidden = !!resume && login
    history.hidden = !login || !history.querySelector('a')
    document.querySelector('#return-notice').hidden = true
    forgot.hidden = !login
    mode.textContent = login
      ? 'Create an email account'
      : signup
        ? 'Already registered? Sign in'
        : 'Back to sign in'
    resend.hidden = code.parentElement.hidden = code.disabled = !pending
    email.readOnly = !!pending
    const label = document.querySelector('label[for=password]')
    label.textContent = reset ? 'New password' : 'Password'
    label.hidden = password.parentElement.hidden = password.disabled = !login && !signup && !reset
    password.autocomplete = signup || reset ? 'new-password' : 'current-password'
    document.querySelector('#minimum').hidden = !signup && !reset
    visibility(false)
    password.value = code.value = notice.textContent = ''
    if (pending) code.focus()
    else email.focus()
  }
  mode.onclick = () => show(step === 'login' ? 'signup' : 'login')
  forgot.onclick = () => show('recover')
  resend.onclick = () => send(pending)
  form.onsubmit = (event) => {
    event.preventDefault()
    if (pending) {
      send({
        email: pending.email,
        password: pending.password ?? password.value,
        action: step,
        code: code.value,
      })
    } else if (step === 'recover') {
      send({ email: email.value, action: 'recover' })
    } else {
      send({ email: email.value, password: password.value, register: step === 'signup' })
    }
  }

  function busy(active) {
    submit.disabled = mode.disabled = resend.disabled = forgot.disabled = reveal.disabled = active
    email.readOnly = active || !!pending
    code.readOnly = password.readOnly = active
  }
  async function send(request) {
    if (submit.disabled || !request) return
    clearInvalidCode()
    const previous = document.activeElement
    busy(true)
    const resending = request === pending
    notice.textContent = request.code ? 'Checking code…' : resending ? 'Resending code…' : 'Please wait…'
    try {
      const result = await fetch(path('email'), {
        signal: AbortSignal.any?.([signal, AbortSignal.timeout(30000)].filter(Boolean)) ?? signal,
        method: 'POST',
        redirect: 'error',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(request),
      })
      const data = await result.json().catch(() => null)
      if (signal?.aborted) return
      busy(false)
      if (result.status === 202) {
        const expected = request.action === 'recover' ? 'reset' : request.register ? 'register' : null
        if (expected && !request.code && data?.step === expected) {
          if (resending) {
            code.value = ''
            code.focus()
            notice.textContent = 'Use the latest code in your inbox. If none arrives, check spam or try again later.'
          } else show(expected, request)
          return
        }
      } else if (result.status === 200 && request.action === 'reset' && data?.reset === true) {
        show('login')
        notice.textContent = 'Password reset. Sign in with your new password.'
        password.focus()
        return
      } else if (result.status === 200 && !['recover', 'reset'].includes(request.action) && data?.location) {
        const target = new URL(data.location, location.origin)
        if (
          target.origin === location.origin ||
          (native && target.origin === 'http://127.0.0.1:' + params.get('port'))
        ) {
          pending = null
          password.value = code.value = ''
          location.replace(target.href)
          return
        }
      }
      if (result.status === 503 && data?.error === 'sign_in_again') {
        show('login')
        notice.textContent = 'Your email is verified. Sign in with your password to continue.'
      } else if (result.status === 409 && data?.error === 'account_mismatch') {
        show('login')
        notice.textContent = 'Use the original email for this profile. Your saved work is unchanged.'
      } else if (result.status === 409) {
        notice.textContent = 'Another request finished first. Try the latest code or sign in again.'
      } else if (result.status === 429) {
        notice.textContent = 'Too many attempts. Please try again in 10 minutes.'
      } else if (result.status === 400 || result.status === 401) {
        if (request.code) {
          notice.textContent = 'That code is invalid or expired. Try again or request a new code.'
          code.value = ''
          code.setAttribute('aria-invalid', 'true')
          code.setAttribute('aria-describedby', 'email-error')
          code.focus()
        } else if (request.action === 'recover') {
          notice.textContent = 'Check your email address and try again.'
        } else {
          notice.textContent = request.register
            ? 'Couldn’t create this account. Try signing in instead.'
            : 'Check your email and password and try again.'
        }
      } else {
        notice.textContent = 'Sign-in is unavailable right now. Please try again.'
      }
    } catch {
      if (signal?.aborted) return
      busy(false)
      notice.textContent = 'Check your connection and try again.'
    } finally {
      // Native disabling can blur the submit button. Do not steal focus from
      // the next form step or a learner who has tabbed away while waiting.
      if (document.activeElement === document.body && previous?.isConnected && !previous.disabled)
        previous.focus()
    }
  }
}
if (window.PublicSite) window.PublicSite.register('/sign-in.js', mountSignIn)
else mountSignIn()
