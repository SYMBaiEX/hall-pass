;(() => {
  const header = document.querySelector('.topbar')
  const toggle = header.querySelector('.nav-toggle')
  const mobile = matchMedia('(max-width: 920px)')
  // Enlarged text can wrap the wordmark onto two lines above the sticky directory.
  new ResizeObserver(() => {
    document.documentElement.style.setProperty('--public-header-height', header.offsetHeight + 'px')
  }).observe(header)
  let current, timer, hoverOnly
  function expand(button, hovering = false) {
    clearTimeout(timer)
    if (current) {
      current.setAttribute('aria-expanded', 'false')
      current.nextElementSibling.hidden = true
    }
    current = button
    hoverOnly = hovering
    if (button) {
      button.setAttribute('aria-expanded', 'true')
      button.nextElementSibling.hidden = false
    }
  }
  function dismiss() {
    expand(null)
    toggle.setAttribute('aria-expanded', 'false')
  }
  toggle.onclick = () => {
    if (toggle.getAttribute('aria-expanded') === 'true') dismiss()
    else toggle.setAttribute('aria-expanded', 'true')
  }
  for (const group of header.querySelectorAll('.nav-set')) {
    const button = group.querySelector('button')
    group.onpointerenter = (e) => {
      if (!mobile.matches && e.pointerType === 'mouse' && !header.querySelector('.drop:focus-within'))
        expand(button, true)
    }
    group.onpointerleave = () => {
      if (!mobile.matches && current === button && !group.querySelector('.drop:focus-within'))
        timer = setTimeout(() => expand(null), 120)
    }
    button.onclick = () => expand(current === button && !hoverOnly ? null : button)
    button.onkeydown = (e) => {
      if (e.key !== 'ArrowDown') return
      e.preventDefault()
      expand(button)
      group.querySelector('a').focus()
    }
  }
  header.addEventListener('click', (e) => {
    if (e.target.closest('a')) dismiss()
  })
  document.addEventListener('pointerdown', (e) => {
    if (!header.contains(e.target)) dismiss()
  })
  document.addEventListener('focusin', (e) => {
    if (!header.contains(e.target)) dismiss()
    else if (current && !current.parentElement.contains(e.target)) expand(null)
  })
  document.addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return
    if (current) {
      current.focus()
      expand(null)
    } else if (toggle.getAttribute('aria-expanded') === 'true') {
      dismiss()
      toggle.focus()
    }
  })
  mobile.onchange = dismiss
  document.addEventListener('page-leave', dismiss)
  document.querySelector('.to-top').onclick = () => {
    document.querySelector('.topbar .mast').focus({ preventScroll: true })
    scrollTo({ top: 0, behavior: document.body.classList.contains('still') ? 'instant' : 'smooth' })
  }
})()

// Keep the launch link usable when an extension blocks the external image.
window.PublicSite.onPage((signal) => {
  const badge = document.querySelector('.product-hunt img')
  if (!badge) return
  const fallback = () => badge.replaceWith('Find us on Product Hunt ↗')
  if (badge.complete && !badge.naturalWidth) fallback()
  else badge.addEventListener('error', fallback, { once: true, signal })
})

// Reading tools are shared by long-form public pages and never run inside the lesson app.
window.PublicSite.onPage((signal) => {
  const line = document.querySelector('.reading-line')
  const cover = document.querySelector('.page-intro')
  const article = document.querySelector('.journal article, .info .privacy')
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  if (article) {
    const index = document.createElement('nav')
    index.className = 'chapter-index'
    index.setAttribute('aria-label', 'On this page')
    for (const section of article.querySelectorAll('h2')) {
      section.id ||= section.textContent.toLowerCase().replace(/[^a-z0-9]+/g, '-')
      const link = document.createElement('a')
      link.href = '#' + section.id
      link.textContent = section.textContent
      index.append(link)
    }
    if (index.childElementCount > 1) article.querySelector('h1 + p')?.after(index)
    if (article.matches('.privacy')) article.prepend(index)
    for (const image of article.querySelectorAll('img[src^="/showcase"]')) {
      const link = document.createElement('a')
      link.href = image.src
      link.title = 'Open full-size screenshot'
      image.replaceWith(link)
      link.append(image)
    }
  }
  let scheduled = false
  function read() {
    scheduled = false
    if (!line || reduced.matches) return
    const end = Math.max(1, document.documentElement.scrollHeight - innerHeight)
    line.style.setProperty('--read', Math.min(1, Math.max(0, scrollY / end)))
    if (cover) cover.style.setProperty('--drift', Math.min(18, scrollY * 0.06) + 'px')
  }
  function queue() {
    if (!scheduled) {
      scheduled = requestAnimationFrame(read)
    }
  }
  window.addEventListener('scroll', queue, { passive: true, signal })
  window.addEventListener('resize', queue, { signal })
  signal.addEventListener('abort', () => cancelAnimationFrame(scheduled))
  read()
})
