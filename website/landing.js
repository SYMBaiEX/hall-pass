;(() => {
  const $ = (selector) => document.querySelector(selector)
  const dialog = $('dialog')
  const params = new URLSearchParams(location.search)
  const destination = (value) =>
    /^\/(lab|learn|curriculum|certificates|desktop|dashboard|workspace|profile|settings|delete-account)(\.html)?(\?[^#]*)?$/.test(
      value,
    )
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
  const shots = {
    code: ['Python editor', 'Run your solution on your Mac and compare the output with the expected result.'],
    home: [
      'Mac dashboard',
      'Resume a lesson, check your streak and see how close you are to your weekly goal.',
    ],
    'guide-recommendation': [
      'Guide on Mac',
      'Ask Wisp what to study next. Open the lesson directly from the conversation.',
    ],
    market: [
      'Course marketplace',
      'Install a community course, or create a module to share with another learner.',
    ],
    awards: ['Achievements', 'See the medals you’ve earned and what it takes to reach your next milestone.'],
    'web-gpui': [
      'Web dashboard',
      'Sign in with the same account and method you use on your Mac to pick up in your browser.',
    ],
  }
  const films = {
    companions: [
      'Choose your guide',
      'Wisp, Kip and Luma float above Byte, Puff and Sol. Each guide can fold into an orb and change colors.',
    ],
    'guide-emotions': [
      'Six ways to move',
      'Watch Kip wave, Luma flap her wings and Sol spin as the guides react.',
    ],
    'guide-chat': [
      'A practice quiz with Wisp',
      'Start at 2 and double it three times. Wisp gives a hint, then checks the answer, 16.',
    ],
  }
  const preview = $('#practice .screenshot')
  const movie = $('#guides video')
  function switcher(selector, data, change) {
    const group = $(selector)
    const buttons = [...group.querySelectorAll('button')]
    const pane = group.nextElementSibling
    for (const [index, button] of buttons.entries()) {
      button.onclick = () => {
        if (button.getAttribute('aria-pressed') === 'true') return
        const key = button.dataset.shot || button.dataset.film
        for (const other of buttons) other.setAttribute('aria-pressed', String(button === other))
        const [title, description] = data[key]
        pane.querySelector('.caption strong').textContent = title
        pane.querySelector('.caption p').textContent = description
        change(key, title)
      }
      button.onkeydown = (event) => {
        const next = { ArrowLeft: index - 1, ArrowRight: index + 1, Home: 0, End: buttons.length - 1 }[
          event.key
        ]
        if (next === undefined) return
        event.preventDefault()
        const target = buttons[(next + buttons.length) % buttons.length]
        target.focus()
        target.click()
      }
    }
  }
  switcher('#tour', shots, (key, title) => {
    const image = preview.querySelector('img')
    image.alt = 'Hall Pass · ' + title
    image.src = preview.href = '/showcase/' + key + '.png'
    if (!document.body.classList.contains('still'))
      image.animate(
        [
          { opacity: 0.35, translate: '0 8px' },
          { opacity: 1, translate: '0 0' },
        ],
        { duration: 260 },
      )
  })
  switcher('#guides .tabs', films, (key, title) => {
    movie.setAttribute('aria-label', title)
    movie.poster = '/films/' + key + '.jpg'
    movie.src = '/films/' + key + '.mp4'
    if (!document.body.classList.contains('still')) movie.play().catch(() => {})
  })
  function showSubject() {
    const subject = document.getElementById(location.hash.slice(1))
    if (!subject?.matches('.subjects details')) return
    subject.open = true
    subject.scrollIntoView({ block: 'center' })
  }
  window.addEventListener('hashchange', showSubject)
  showSubject()
  $('.hero a[href="#demo"]').onclick = () => requestAnimationFrame(() => count.focus({ preventScroll: true }))

  const form = $('#signin'),
    submit = form.querySelector('[type=submit]')
  const hostedPanel = $('#hosted')
  const hostedButton = $('#hosted-login')
  let cloud = false
  const returnTo = () => (cloud && next === '/' ? '/dashboard' : next)
  const hostedLogin = () => '/api/auth/login?next=' + encodeURIComponent(returnTo())
  const providers = [...document.querySelectorAll('[data-provider]')]
  function passwordForm(create) {
    if (cloud) return
    $('#methods').hidden = true
    form.hidden = false
    $('#error').textContent = ''
    $('#heading').textContent = create ? 'Create a pilot account' : 'Sign in to the local pilot'
    submit.value = create ? 'register' : 'login'
    submit.textContent = create ? 'Create account' : 'Sign in'
    $('#switch').textContent = create ? 'Already have a pilot account? Sign in' : 'Create an account'
    form.elements.password.autocomplete = create ? 'new-password' : 'current-password'
    form.elements.name.focus()
  }
  function choose() {
    $('#error').textContent = ''
    form.hidden = true
    hostedPanel.hidden = true
    $('#methods').hidden = true
    $('#heading').textContent = 'Sign in to Hall Pass'
    form.reset()
  }
  function chooseHosted() {
    $('#error').textContent = ''
    form.hidden = true
    $('#methods').hidden = true
    hostedPanel.hidden = false
    hostedButton.disabled = false
    hostedButton.textContent = 'Continue to secure sign-in'
    $('#heading').textContent = 'Sign in to Hall Pass Cloud'
  }
  async function show() {
    if (location.hostname === 'hallpasslabs.com' || location.hostname === 'www.hallpasslabs.com') {
      location.assign('/sign-in?next=' + encodeURIComponent(next === '/' ? '/dashboard' : next))
      return
    }
    choose()
    if (!dialog.open) dialog.showModal()
    $('#availability').textContent = 'Checking sign-in options…'
    try {
      const res = await fetch('/auth/options', { cache: 'no-store' })
      if (!res.ok) throw Error()
      const options = await res.json()
      if (!dialog.open) return
      cloud = !!options.spacetime
      if (options.signedIn) {
        location.replace(returnTo())
        return
      }
      if (options.direct) {
        location.assign('/sign-in?next=' + encodeURIComponent(returnTo()))
        return
      }
      if (cloud) {
        chooseHosted()
        $('#availability').textContent = ''
        if (params.get('signin') === '1') {
          hostedButton.disabled = true
          hostedButton.textContent = 'Opening secure sign-in…'
          location.assign(hostedLogin())
          return
        }
        hostedButton.focus()
        return
      }
      if (options.hosted) {
        $('#methods').hidden = true
        $('#availability').textContent = ''
        $('#error').textContent = 'Hosted sign-in is being updated. Please try again soon.'
        return
      }
      $('#methods').hidden = false
      const enabled = Array.isArray(options.providers) ? options.providers : []
      for (const button of providers) {
        button.disabled = !enabled.includes(button.dataset.provider)
        button.onclick = () => {
          try {
            sessionStorage.setItem('hp.next', next)
          } catch {}
          location.assign('/auth/' + button.dataset.provider + '/start')
        }
      }
      $('#email').disabled = options.password !== true
      $('#availability').textContent = providers.some((b) => b.disabled)
        ? 'Local classroom pilot · Dimmed sign-in options aren’t connected.'
        : 'Local classroom pilot · Use fictional test accounts only.'
    } catch {
      $('#availability').textContent = 'Sign-in is unavailable here. Close this window to try the demo.'
      for (const b of [...providers, $('#email')]) b.disabled = true
    }
  }
  hostedButton.onclick = () => {
    if (hostedButton.disabled) return
    hostedButton.disabled = true
    hostedButton.textContent = 'Opening secure sign-in…'
    location.assign(hostedLogin())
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
    cloud = false
    hostedButton.disabled = false
    hostedButton.textContent = 'Continue to secure sign-in'
    if (params.has('signin') || location.hash === '#account') history.replaceState(null, '', '/')
  }
  document.querySelectorAll('[data-signin]').forEach((b) => (b.onclick = show))
  $('#email').onclick = () => passwordForm(false)
  $('#switch').onclick = () => passwordForm(submit.value === 'login')
  $('#back').onclick = () => {
    choose()
    $('#methods').hidden = false
    $('#email').focus()
  }
  form.onsubmit = async (event) => {
    event.preventDefault()
    if (cloud) return
    const operation = submit.value
    const body = { name: form.elements.name.value.trim(), password: form.elements.password.value }
    $('#error').textContent = ''
    for (const b of form.querySelectorAll('button')) b.disabled = true
    submit.textContent = operation === 'login' ? 'Signing in…' : 'Creating account…'
    try {
      const result = await fetch('/api/' + operation, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body),
      })
      if (!result.ok) {
        $('#error').textContent =
          operation === 'login'
            ? 'Check your pilot email or alias and password, then try again.'
            : 'Try a different pilot email or lowercase alias (3–32 letters, digits or hyphens) and a test password of 12–128 bytes.'
        return
      }
      location.replace(returnTo())
    } catch {
      $('#error').textContent = 'Couldn’t reach the local pilot. Check your connection and try again.'
    } finally {
      for (const b of form.querySelectorAll('button')) b.disabled = false
      submit.textContent = operation === 'login' ? 'Sign in' : 'Create account'
    }
  }
  if (params.has('signin') || location.hash === '#account') {
    const opened = show()
    if (params.get('signin') === 'error')
      opened.then(
        () => {
          if (dialog.open) $('#error').textContent = 'Sign-in didn’t finish. Try again.'
        },
        () => {},
      )
  }
})()
