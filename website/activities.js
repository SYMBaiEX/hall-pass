;(() => {
  const $ = (selector) => document.querySelector(selector)
  if ($('#console')) {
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
  const movie = $('#films video')
  function switcher(selector, data, change) {
    const group = $(selector)
    if (!group) return
    const buttons = [...group.querySelectorAll('button')]
    const pane = group.closest('.stage').querySelector('.pane')
    for (const button of buttons) {
      button.onclick = () => {
        if (button.getAttribute('aria-pressed') === 'true') return
        const key = button.dataset.shot || button.dataset.film
        for (const other of buttons) other.setAttribute('aria-pressed', String(button === other))
        const [title, description] = data[key]
        pane.querySelector('.caption strong').textContent = title
        pane.querySelector('.caption p').textContent = description
        change(key, title)
      }
    }
  }
  for (const group of document.querySelectorAll('.roster, .tabs')) {
    const buttons = [...group.querySelectorAll('button')]
    group.onkeydown = (event) => {
      const index = buttons.indexOf(event.target)
      const next = { ArrowLeft: index - 1, ArrowRight: index + 1, Home: 0, End: buttons.length - 1 }[
        event.key
      ]
      if (next === undefined || index === -1) return
      event.preventDefault()
      const target = buttons[(next + buttons.length) % buttons.length]
      target.focus()
      target.click()
    }
  }
  switcher('#tour', shots, (key, title) => {
    const image = preview.querySelector('img')
    image.alt = 'Hall Pass · ' + title
    image.src = preview.href = '/showcase/' + key + '.png'
    if (!document.body.classList.contains('still') && !matchMedia('(prefers-reduced-motion: reduce)').matches)
      image.animate(
        [
          { opacity: 0.35, translate: '0 8px' },
          { opacity: 1, translate: '0 0' },
        ],
        { duration: 260 },
      )
  })
  switcher('#films .tabs', films, (key, title) => {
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
})()
