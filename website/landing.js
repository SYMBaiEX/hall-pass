;(() => {
  const $ = (selector) => document.querySelector(selector)
  const dialog = $('dialog')
  const params = new URLSearchParams(location.search)
  const destination = (value) =>
    /^\/(learn|curriculum|certificates|desktop|dashboard|profile|settings|delete-account)(\.html)?(\?[^#]*)?$/.test(value)
      ? value
      : '/'
  const next = destination(params.get('next'))
  if (params.has('resume')) {
    let target = '/'
    try {
      target = destination(sessionStorage.getItem('hp.next'))
      sessionStorage.removeItem('hp.next')
    } catch {}
    location.replace(target)
    return
  }

  // The demo has one integer input. It never evaluates user code or fetches a lesson.
  const count = $('#count')
  count.onfocus = () => count.select()
  count.oninput = () => {
    $('#continue').hidden = true
    $('#feedback').textContent = 'Run the code to check your change.'
    $('#seconds').value = 'Ready'
    $('#meter').style.width = '0'
  }
  $('#console').onsubmit = (event) => {
    event.preventDefault()
    if (!/^(0|[1-9]\d{0,2})$/.test(count.value)) {
      $('#feedback').textContent = 'Enter a whole number from 0 to 999 without leading zeros.'
      count.focus()
      return
    }
    const total = Number(count.value) * 3
    $('#seconds').value = total + ' seconds'
    $('#meter').style.width = Math.min(100, (total / 60) * 100) + '%'
    $('#feedback').textContent =
      total === 60
        ? 'Signal received! 20 signals × 3 seconds gives you exactly one minute.'
        : total < 60
          ? 'You’re ' + (60 - total) + ' seconds short. Try sending more signals.'
          : 'You’re ' + (total - 60) + ' seconds over. Try sending fewer signals.'
    $('#continue').hidden = total !== 60
  }
  $('.hero a').onclick = () => requestAnimationFrame(() => count.focus({ preventScroll: true }))

  const form = $('#signin'),
    submit = form.querySelector('[type=submit]')
  let hosted = false
  const returnTo = () => (hosted && next === '/' ? '/dashboard' : next)
  const providers = [...document.querySelectorAll('[data-provider]')]
  function passwordForm(create) {
    $('#methods').hidden = true
    form.hidden = false
    $('#error').textContent = ''
    $('#heading').textContent = create ? 'Create your account' : 'Sign in to Hall Pass'
    submit.value = create ? 'register' : 'login'
    submit.textContent = create ? 'Create account' : 'Sign in'
    $('#switch').textContent = create ? 'Already have an account? Sign in' : 'Create an account'
    form.elements.password.autocomplete = create ? 'new-password' : 'current-password'
    form.elements.name.focus()
  }
  function choose() {
    $('#error').textContent = ''
    form.hidden = true
    $('#methods').hidden = false
    $('#heading').textContent = 'Sign in to Hall Pass'
    form.reset()
  }
  async function show() {
    choose()
    dialog.showModal()
    $('#availability').textContent = 'Checking sign-in options…'
    try {
      const res = await fetch('/auth/options', { cache: 'no-store' })
      if (!res.ok) throw Error()
      const options = await res.json()
      hosted = !!options.hosted
      if (hosted) {
        form.elements.name.type = 'email'
        form.elements.name.placeholder = 'you@example.com'
        form.elements.name.parentNode.firstChild.textContent = 'Email'
        form.querySelector('p').textContent =
          'Use your email address and a unique password of at least 12 characters.'
      }
      for (const button of providers) {
        button.disabled = !options.providers.includes(button.dataset.provider)
        // Meta reviewers and app testers can use the dedicated link before publication.
        const testingFacebook = button.dataset.provider === 'facebook' && options.facebookTesting
        button.hidden =
          hosted && (button.disabled || (testingFacebook && params.get('signin') !== 'facebook'))
        button.onclick = async () => {
          if (hosted) {
            button.disabled = true
            try {
              const result = await fetch('/api/auth/sign-in/social', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({
                  provider: button.dataset.provider,
                  callbackURL: returnTo(),
                  errorCallbackURL: '/?signin=error',
                  disableRedirect: true,
                }),
              })
              const data = await result.json()
              if (!result.ok || !data.url) throw Error()
              location.assign(data.url)
            } catch {
              $('#error').textContent = 'Couldn’t start sign-in. Try again or use email.'
            } finally {
              button.disabled = false
            }
            return
          }
          try {
            sessionStorage.setItem('hp.next', next)
          } catch {}
          location.assign('/auth/' + button.dataset.provider + '/start')
        }
      }
      $('#email').disabled = !options.password
      $('#availability').textContent =
        !hosted && providers.some((b) => b.disabled)
          ? 'Local pilot · Dimmed sign-in options aren’t connected.'
          : ''
    } catch {
      $('#availability').textContent = 'Sign-in is unavailable here. Close this window to try the demo.'
      for (const b of [...providers, $('#email')]) b.disabled = true
    }
  }
  $('.close').onclick = () => dialog.close()
  dialog.onclick = (event) => {
    const rect = dialog.getBoundingClientRect()
    if (
      event.target === dialog &&
      (event.clientX < rect.left ||
        event.clientX > rect.right ||
        event.clientY < rect.top ||
        event.clientY > rect.bottom)
    )
      dialog.close()
  }
  dialog.onclose = () => {
    form.reset()
    if (params.has('signin') || location.hash === '#account') history.replaceState(null, '', '/')
  }
  document.querySelectorAll('[data-signin]').forEach((b) => (b.onclick = show))
  $('#email').onclick = () => passwordForm(false)
  $('#switch').onclick = () => passwordForm(submit.value === 'login')
  $('#back').onclick = () => {
    choose()
    $('#email').focus()
  }
  form.onsubmit = async (event) => {
    event.preventDefault()
    const operation = submit.value
    const body = { name: form.elements.name.value.trim(), password: form.elements.password.value }
    $('#error').textContent = ''
    for (const b of form.querySelectorAll('button')) b.disabled = true
    submit.textContent = operation === 'login' ? 'Signing in…' : 'Creating account…'
    try {
      const endpoint = hosted
        ? '/api/auth/' + (operation === 'login' ? 'sign-in' : 'sign-up') + '/email'
        : '/api/' + operation
      if (hosted) {
        body.email = body.name
        body.name = 'Learner'
      }
      const result = await fetch(endpoint, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body),
      })
      if (!result.ok) {
        $('#error').textContent = hosted
          ? result.status === 429
            ? 'Too many attempts. Please wait a minute and try again.'
            : operation === 'login'
              ? 'Check your email and password or try the provider you used to sign up.'
              : 'Couldn’t create an account. Check your details or sign in with your existing account.'
          : operation === 'login'
            ? 'Check your email or alias and password, then try again.'
            : 'Try a different email or lowercase alias (3–32 letters, digits or hyphens) and a password of 12–128 bytes.'
        return
      }
      location.replace(returnTo())
    } catch {
      $('#error').textContent = 'Couldn’t reach Hall Pass. Check your connection and try again.'
    } finally {
      for (const b of form.querySelectorAll('button')) b.disabled = false
      submit.textContent = operation === 'login' ? 'Sign in' : 'Create account'
    }
  }
  if (params.has('signin') || location.hash === '#account') {
    show()
    if (params.get('signin') === 'error')
      $('#error').textContent =
        params.get('error') === 'account_not_linked'
          ? 'This email already has an account. Use your original sign-in method.'
          : 'Sign-in didn’t finish. Try again or use email.'
  }
})()
