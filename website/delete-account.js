;(async () => {
  const notice = document.querySelector('#notice')
  const form = document.querySelector('#remove')
  const confirm = document.querySelector('#confirm')
  const submit = form.querySelector('button')
  const login = document.querySelector('#login')
  const send = (url, data = {}) =>
    fetch(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(data),
    })
  function signIn() {
    form.hidden = true
    notice.textContent = 'Sign in again to confirm your identity.'
    login.hidden = false
  }
  try {
    const res = await send('/api/me')
    if (res.status === 401) return signIn()
    if (!res.ok) throw Error()
    const account = await res.json()
    if (!account.hosted) {
      notice.textContent = 'Use hallpasslabs.com to manage your hosted account.'
      return
    }
    notice.textContent = 'Signed in as ' + account.email
    form.hidden = false
    confirm.oninput = () => {
      submit.disabled = confirm.value !== 'DELETE'
    }
    form.onsubmit = async (event) => {
      event.preventDefault()
      if (submit.disabled || confirm.value !== 'DELETE') return
      submit.disabled = true
      confirm.disabled = true
      try {
        const result = await send('/api/auth/delete-user', {
          actor: account.name,
          confirmation: confirm.value,
        })
        if ([400, 401, 409].includes(result.status)) {
          if (result.status === 400) await send('/api/auth/sign-out')
          return signIn()
        }
        if (!result.ok || !(await result.json()).success) throw Error()
        form.hidden = true
        notice.textContent = 'Your Hall Pass account has been deleted.'
        try {
          for (const key of Object.keys(localStorage)) {
            if (
              key.startsWith('hallpass.') &&
              (key.endsWith('.' + account.name) || key.endsWith('.' + account.name + '.corrupt-backup'))
            )
              localStorage.removeItem(key)
          }
        } catch {
          notice.textContent += ' Clear site data in your browser to remove local practice.'
        }
        if ('BroadcastChannel' in window) new BroadcastChannel('hallpass.session').postMessage('logout')
      } catch {
        notice.textContent = 'We couldn’t confirm deletion. Reload the page to check your account.'
      }
    }
  } catch {
    notice.textContent = 'We couldn’t check your account. Reload this page to try again.'
  }
})()
