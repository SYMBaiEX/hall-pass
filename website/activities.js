window.PublicSite.register('/activities.js', (signal) => {
  const $ = (selector) => document.querySelector(selector)
  const shots = {
    home: [
      'Your week on Mac',
      'Choose how many days you’d like to study. Each day you submit an attempt counts toward your goal.',
    ],
    'guide-recommendation': [
      'A suggestion from Wisp',
      'Ask “What should I study next?” and open the suggested lesson right in the conversation.',
    ],
    market: [
      'Course marketplace',
      'Turn a week of rainfall readings into a report with Field Notes, or start a course of your own.',
    ],
    awards: ['Achievements', 'Pick a medal to see what you’ve earned and how close you are to the next one.'],
    'web-gpui': [
      'Continue in your browser',
      'Sync with Hall Pass Cloud on Mac, then use the same account and sign-in method here.',
    ],
  }
  const films = {
    'guide-emotions': [
      'A wave from Kip',
      'Look for Luma’s wings and Sol’s spin as each companion reacts.',
    ],
    'guide-chat': [
      'A quiz with Wisp',
      'Start at 2 and double it three times. In this scripted chat, Wisp gives a hint and explains why the answer is 16.',
    ],
  }
  const preview = $('#practice .screenshot')
  const movie = $('#films video')
  function switcher(selector, data, change) {
    const group = $(selector)
    if (!group) return
    const buttons = [...group.querySelectorAll('button')]
    const pane = group.closest('.stage').querySelector('.pane')
    const heading = pane.querySelector('.caption strong')
    const caption = pane.querySelector('.caption p')
    const first = group.querySelector('[aria-pressed=true]')
    data[first.dataset.shot || first.dataset.film] = [heading.textContent, caption.textContent.trim()]
    for (const button of buttons) {
      button.onclick = () => {
        if (button.getAttribute('aria-pressed') === 'true') return
        const key = button.dataset.shot || button.dataset.film
        for (const other of buttons) other.setAttribute('aria-pressed', String(button === other))
        const [title, description] = data[key]
        heading.textContent = title
        caption.textContent = description
        change(key, title)
      }
    }
  }
  for (const group of document.querySelectorAll('.tabs')) {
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
    image.src = preview.href = '/showcase/' + key + '.' + image.src.split('.').pop()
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
})
