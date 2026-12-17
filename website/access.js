;(() => {
  fetch('/auth/options', { cache: 'no-store' })
    .then((res) => res.json())
    .then((options) => {
      if (!options.signedIn) return
      if (new URLSearchParams(location.search).get('signin') === '1') {
        const next = new URLSearchParams(location.search).get('next')
        location.replace(
          /^\/(lab|learn|curriculum|certificates|desktop|dashboard|workspace|profile|settings|delete-account)(\.html)?(\?[^#]*)?$/.test(
            next,
          )
            ? next
            : '/dashboard',
        )
        return
      }
      function showDashboard() {
        for (const link of document.querySelectorAll('a[data-study], a.signin-link')) {
          link.textContent = 'Dashboard'
          link.href = '/dashboard'
        }
      }
      if (window.PublicSite) window.PublicSite.onPage(showDashboard)
      else showDashboard()
    })
    .catch(() => {})
  const dialog = document.createElement('dialog')
  dialog.setAttribute('aria-labelledby', 'request-heading')
  dialog.innerHTML = `<button class="close" aria-label="Close"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m6 6 12 12M18 6 6 18"/></svg></button>
 <h2 id="request-heading">Get plan updates</h2>
 <form id="access">
 <p>We’ll email you about the plan you choose. This is optional and won’t create an account, change your study progress or start billing.</p>
 <label>Email<input required type="email" name="email" maxlength="254" autocomplete="email" placeholder="you@example.com"/></label>
 <label>I’m interested in<select class="picker" name="interest"><option value="general">Hall Pass in general</option><option value="student">Student plan</option><option value="self-host">Self-hosting</option><option value="cloud">Hall Pass Cloud</option></select></label>
 <button class="btn-primary">Get plan updates</button></form>
 <p role="status"></p>
 <a href="/privacy">Privacy</a>`
  document.body.append(dialog)
  const form = dialog.querySelector('form'),
    status = dialog.querySelector('[role=status]'),
    submit = form.querySelector('button')
  dialog.querySelector('.close').onclick = () => dialog.close()
  document.addEventListener('click', (event) => {
    const b = event.target.closest('[data-request]')
    if (!b) return
    form.elements.interest.value = b.dataset.request || 'general'
    form.hidden = false
    status.textContent = ''
    dialog.querySelector('h2').textContent = 'Get plan updates'
    dialog.showModal()
    form.elements.email.focus()
  })
  form.onsubmit = async (event) => {
    event.preventDefault()
    status.textContent = 'Saving your preference…'
    submit.disabled = true
    try {
      const res = await fetch('/api/request-access', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(Object.fromEntries(new FormData(form))),
      })
      if (res.status === 429) {
        status.textContent = 'Too many requests. Please try again in 10 minutes.'
        return
      }
      if (res.status === 400) {
        status.textContent = 'Please check your email address and try again.'
        return
      }
      const data = await res.json()
      if (!res.ok || !data.ok) throw Error()
      form.reset()
      form.hidden = true
      dialog.querySelector('h2').textContent = data.pilot ? 'Local test saved' : 'You’re on the list'
      status.textContent = data.pilot
        ? 'This test stays on this computer. Visit hallpasslabs.com for plan updates.'
        : 'Thanks for your interest. We’ll contact you by email when we have an update.'
      dialog.querySelector('.close').focus()
    } catch {
      status.textContent = 'We couldn’t save your preference. Check your connection and try again.'
    } finally {
      submit.disabled = false
    }
  }
})()
