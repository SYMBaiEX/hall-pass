window.PublicSite.register('/delete-account.js', async (signal) => {
  const notice = document.querySelector('#notice')
  const form = document.querySelector('#remove')
  const confirm = document.querySelector('#confirm')
  const submit = form.querySelector('button')
  const login = document.querySelector('#login')
  const device = document.querySelector('[data-device-data]')
  const send = (url, data = {}) =>
    fetch(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(data),
    })
  function signIn() {
    form.hidden = true
    device.hidden = true
    notice.textContent = 'Sign in to Hall Pass to confirm your identity.'
    login.hidden = false
  }
  try {
    login.href = '/api/auth/login?next=%2Fdelete-account'
    const { bindDeviceData, clearDeviceData } = await import('/device-data.js')
    const { providerLabel, resumeURL, forgetAccount } = await import('/identity.js')
    if (signal?.aborted) return
    const params = new URLSearchParams(location.search)
    const expected = params.get('resume')
    if (expected !== null && !/^[a-f0-9]{64}$/.test(expected)) throw Error()
    const res = await send('/api/me', expected ? { actor: expected } : {})
    if (signal?.aborted) return
    if (res.status === 401 || res.status === 409) {
      signIn()
      if (expected) {
        const provider = params.get('method')
        notice.textContent = 'Confirm your original profile before deletion · ' + providerLabel(provider) + ' · ' + expected.slice(0, 8)
        login.href = resumeURL(expected, provider, '/delete-account')
      }
      return
    }
    if (!res.ok) throw Error()
    const account = await res.json()
    if (!account.hosted) {
      notice.textContent = 'Use hallpasslabs.com to manage your hosted account.'
      return
    }
    if (signal?.aborted) return
    const actor = account.actor
    if (!/^[a-f0-9]{64}$/.test(actor) || (expected && actor !== expected)) throw Error()
    const method = providerLabel(account.provider)
    const label = method + ' · ' + actor.slice(0, 8)
    notice.textContent = 'Signed in as ' + (account.email || account.displayName || 'your Hall Pass account') +
      ' · ' + label + '. Only this profile will be deleted.'
    bindDeviceData(device, actor, signal)
    form.hidden = false
    confirm.oninput = () => {
      submit.disabled = confirm.value !== 'DELETE'
    }
    form.onsubmit = async (event) => {
      event.preventDefault()
      if (submit.disabled || confirm.value !== 'DELETE') return
      submit.disabled = true
      confirm.disabled = true
      const erase = document.querySelector('#erase-local')
      erase.disabled = true
      try {
        const result = await send('/api/auth/delete-user', {
          actor,
          confirmation: confirm.value,
        })
        if (result.status === 402) {
          signIn()
          notice.textContent = 'Cancel your Cloud subscription in Stripe before deleting this profile. Then return here.'
          login.textContent = 'Manage Cloud plan'
          login.href = '/billing'
          return
        }
        if (result.status === 400) {
          notice.textContent = 'We couldn’t process the request. Reload this page and check your confirmation.'
          return
        }
        if ([401, 409].includes(result.status)) {
          signIn()
          notice.textContent = 'Your sign-in changed. Return to ' + label + ' before confirming deletion.'
          login.href = resumeURL(actor, account.provider, '/delete-account')
          return
        }
        const data = await result.json().catch(() => ({}))
        if (!result.ok || data.success === false) throw Error()
        forgetAccount(actor)
        form.hidden = true
        device.hidden = true
        notice.textContent = 'Your Hall Pass account has been deleted.'
        try {
          if ('BroadcastChannel' in window) {
            const channel = new BroadcastChannel('hallpass.session')
            channel.postMessage({type:'logout', actor})
            channel.close()
          }
          if (erase.checked) await clearDeviceData(actor)
          const { clearOffline } = await import('/offline.js')
          if (!await clearOffline(actor)) throw Error()
          notice.textContent += erase.checked ? ' Local work removed.' : ' Local work kept on this device.'
        } catch {
          notice.textContent += ' Local removal may be incomplete. Close other tabs and check browser storage.'
        }
      } catch {
        notice.textContent = 'We couldn’t confirm deletion. Reload the page to check your account.'
      } finally {
        erase.disabled = confirm.disabled = submit.disabled = false
      }
    }
  } catch {
    notice.textContent = 'We couldn’t check your account. Reload this page to try again.'
  }
})
