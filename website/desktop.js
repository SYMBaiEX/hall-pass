window.PublicSite.register('/desktop.js', (signal) => {
  const preview = document.querySelector('.mac-preview')
  const link = preview.querySelector('.mac-screen')
  const image = link.querySelector('img')
  const controls = preview.querySelector('.segments')
  const buttons = [...controls.querySelectorAll('button')]
  const feedback = preview.querySelector('.preview-feedback')
  const extension = image.src.split('.').pop()
  const motion = matchMedia('(prefers-reduced-motion: reduce)')
  let pending
  controls.hidden = false

  // Keep the old view readable while the next one loads, including on slow connections.
  async function show(button) {
    pending = button
    feedback.textContent = ''
    link.setAttribute('aria-busy', 'true')
    const next = new Image()
    next.src = '/showcase/' + button.dataset.image + '.' + extension
    try {
      await next.decode()
      if (signal.aborted || pending !== button) return
      image.alt = button.dataset.alt
      link.href = image.src = next.src
      buttons.forEach(b => b.setAttribute('aria-pressed', b === button))
      if (!motion.matches && !document.body.classList.contains('still')) {
        image.animate([{ opacity: .5, transform: 'translateY(4px)' }, { opacity: 1, transform: 'none' }],
          { duration: 230, easing: 'ease-out' })
      }
    } catch {
      if (!signal.aborted && pending === button) feedback.textContent = 'This preview didn’t load. Select it to try again.'
    } finally {
      if (pending === button) link.removeAttribute('aria-busy')
    }
  }
  for (const button of buttons) {
    button.onclick = () => show(button)
    button.onkeydown = event => {
      if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return
      event.preventDefault()
      const offset = event.key === 'ArrowLeft' ? -1 : 1
      const next = buttons[(buttons.indexOf(button) + buttons.length + offset) % buttons.length]
      next.focus()
      show(next)
    }
  }

  const code = document.querySelector('.snippet code')
  const copy = document.querySelector('.snippet button')
  const status = document.querySelector('.snippet [role=status]')
  copy.hidden = false
  let timer
  signal.addEventListener('abort', () => clearTimeout(timer), { once: true })
  copy.onclick = async () => {
    clearTimeout(timer)
    try {
      await navigator.clipboard.writeText(code.textContent)
      if (signal.aborted) return
      copy.textContent = 'Copied'
      status.textContent = 'Folder path copied.'
    } catch {
      if (signal.aborted) return
      window.getSelection().selectAllChildren(code)
      status.textContent = 'Path selected. Use Copy or press ⌘ C.'
    }
    timer = setTimeout(() => {
      copy.textContent = 'Copy'
      status.textContent = ''
    }, 3000)
  }
})
