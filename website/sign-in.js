function mountSignIn(signal) {
  const params = new URLSearchParams(location.search)
  const form = document.querySelector('#email-form')
  const submit = form.querySelector('[type=submit]')
  const password = form.elements.password
  const reveal = document.querySelector('#reveal')
  function visibility(show) {
    password.type = show ? 'text' : 'password'
    reveal.setAttribute('aria-label', show ? 'Hide password' : 'Show password')
  }
  reveal.hidden = false
  reveal.onclick = () => visibility(password.type === 'password')
  const mode = document.querySelector('#mode')
  const notice = document.querySelector('[role=alert]')
  const native = params.has('port')
  if (native)
    document.querySelector('#description').textContent =
      'Continue to Hall Pass for Mac. You’ll return to the app after signing in.'
  if (params.has('error')) notice.textContent = 'Sign-in didn’t finish. Please try again.'
  function path(provider) {
    const values = new URLSearchParams({ provider })
    for (const name of ['port', 'state', 'challenge', 'next'])
      if (params.has(name)) values.set(name, params.get(name))
    return '/api/auth/login?' + values
  }
  for (const id of ['google', 'github']) document.getElementById(id).href = path(id)
  const description = document.querySelector('#description').textContent
  let register = false
  mode.onclick = () => {
    register = !register
    form.elements.password.value = ''
    form.elements.password.autocomplete = register ? 'new-password' : 'current-password'
    document.querySelector('h1').textContent = register ? 'Create account' : 'Sign in'
    visibility(false)
    document.querySelector('#minimum').hidden = !register
    document.querySelector('#description').textContent = register
      ? 'Use your email to start studying.'
      : description
    submit.querySelector('span').textContent = register ? 'Create email account' : 'Sign in with email'
    mode.textContent = register ? 'Already registered? Sign in' : 'Create an email account'
    notice.textContent = ''
    form.elements.email.focus()
  }
  form.onsubmit = async (event) => {
    event.preventDefault()
    if (submit.disabled) return
    submit.disabled = mode.disabled = true
    notice.textContent = register ? 'Creating your account…' : 'Signing in…'
    try {
      const result = await fetch(path('email'), {
        signal,
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ ...Object.fromEntries(new FormData(form)), register }),
      })
      if (result.ok) {
        const target = new URL((await result.json()).location, location.origin)
        if (signal?.aborted) return
        if (
          target.origin === location.origin ||
          (native && target.origin === 'http://127.0.0.1:' + params.get('port'))
        ) {
          location.replace(target.href)
          return
        }
      }
      notice.textContent =
        result.status === 429
          ? 'Too many attempts. Try again in ten minutes.'
          : result.status === 401
            ? register
              ? 'Couldn’t create this account. Try signing in instead.'
              : 'Check your email and password and try again.'
            : 'Sign-in is unavailable right now. Please try again.'
    } catch {
      notice.textContent = 'Check your connection and try again.'
    } finally {
      submit.disabled = mode.disabled = false
    }
  }
}
if (window.PublicSite) window.PublicSite.register('/sign-in.js', mountSignIn)
else mountSignIn()
