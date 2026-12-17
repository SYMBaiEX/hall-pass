const params = new URLSearchParams(location.search)
const form = document.querySelector('#email-form')
const submit = form.querySelector('button')
const mode = document.querySelector('#mode')
const notice = document.querySelector('[role=alert]')
const native = params.has('port')
if (native) document.querySelector('#description').textContent = 'Continue to Hall Pass for Mac. You’ll return to the app after signing in.'
if (params.has('error')) notice.textContent = 'Sign-in didn’t finish. Please try again.'
function path(provider) {
  const values = new URLSearchParams({ provider })
  for (const name of ['port', 'state', 'challenge', 'next']) if (params.has(name)) values.set(name, params.get(name))
  return '/api/auth/login?' + values
}
for (const id of ['google','github']) document.getElementById(id).href = path(id)
let register = false
mode.onclick = () => {
  register = !register
  form.elements.password.value = ''
  form.elements.password.autocomplete = register ? 'new-password' : 'current-password'
  document.querySelector('h1').textContent = register ? 'Create account' : 'Sign in'
  submit.textContent = register ? 'Create email account' : 'Sign in with email'
  mode.textContent = register ? 'Already registered? Sign in' : 'Create an email account'
  notice.textContent = ''
  form.elements.email.focus()
}
form.onsubmit = async event => {
  event.preventDefault()
  if (submit.disabled) return
  submit.disabled = mode.disabled = true
  notice.textContent = register ? 'Creating your account…' : 'Signing in…'
  try {
    const result = await fetch(path('email'), {
      method:'POST', headers:{'content-type':'application/json'},
      body: JSON.stringify({ ...Object.fromEntries(new FormData(form)), register }),
    })
    if (result.ok) {
      const target = new URL((await result.json()).location, location.origin)
      if (target.origin === location.origin || (native && target.origin === 'http://127.0.0.1:' + params.get('port'))) {
        location.replace(target.href)
        return
      }
    }
    notice.textContent = result.status === 429 ? 'Too many attempts. Try again in ten minutes.' :
      result.status === 401 ? (register ? 'Couldn’t create this account. Try signing in instead.' : 'Check your email and password and try again.') :
      'Sign-in is unavailable right now. Please try again.'
  } catch {
    notice.textContent = 'Check your connection and try again.'
  } finally {
    submit.disabled = mode.disabled = false
  }
}
