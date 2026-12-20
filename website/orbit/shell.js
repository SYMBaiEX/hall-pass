// Retain the site frame and guide. Each public document also works on direct entry.
;(() => {
  const routes = new Set(document.currentScript.dataset.routes.split(' '))
  const mounts = new Map()
  const shared = []
  let page = new AbortController()
  let request
  window.PublicSite = {
    register(src, mount) {
      mounts.set(src, mount)
      if (document.currentScript) mount(page.signal)
    },
    reply(text, cue) {
      document.dispatchEvent(new CustomEvent('guide-reply', { detail: { text, cue } }))
    },
    onPage(mount) {
      shared.push(mount)
      mount(page.signal)
    },
  }

  const controllers = new Set([
    '/activities.js',
    '/desktop.js',
    '/delete-account.js',
    '/installer.js',
    '/sign-in.js',
    '/orbit/companions.js',
    '/orbit/paths.js',
    '/orbit/try-subject.js',
    '/orbit/drawing.js',
    '/orbit/film.js',
    '/orbit/manual.js',
    '/orbit/review.js',
  ])
  const persistent = new Set(['/base.css', '/site.css', '/orbit/font.css', '/orbit/components.css', '/orbit/chrome.css'])
  const sheets = (doc) =>
    [...doc.querySelectorAll('link[rel=stylesheet]')].filter(
      (link) => !persistent.has(link.getAttribute('href')),
    )
  const meta =
    'meta[name=description],meta[name=robots],meta[name=referrer],meta[property^="og:"],link[rel=canonical]'
  const loaded = new Map()
  function library(src) {
    if (!loaded.has(src))
      loaded.set(
        src,
        new Promise((resolve, reject) => {
          const script = document.createElement('script')
          script.onload = resolve
          script.onerror = reject
          script.src = src
          document.head.append(script)
        }),
      )
    return loaded.get(src)
  }
  async function effects() {
    if (!window.gsap) await library('/gsap.min.js')
    if (!window.ScrollTrigger) await library('/ScrollTrigger.min.js')
  }

  let current = location.pathname + location.search
  let key = 0
  const scroll = new Map()
  history.scrollRestoration = 'manual'
  history.replaceState({ ...history.state, visit: key }, '')
  let visit = key
  window.addEventListener('scroll', () => scroll.set(visit, scrollY), { passive: true })
  async function navigate(url, back = false) {
    request?.abort()
    request = new AbortController()
    const { signal } = request
    const styles = []
    const discard = () => styles.forEach((link) => link.remove())
    signal.addEventListener('abort', discard, { once: true })
    try {
      const response = await fetch(url, { signal })
      if (!response.ok || response.redirected) throw Error('Server navigation required')
      const next = new DOMParser().parseFromString(await response.text(), 'text/html')
      const main = next.querySelector('main')
      const slot = main?.querySelector('#guides')
      if (signal.aborted) return
      if (!slot || !next.querySelector('script[data-routes]')) throw Error('Different shell')
      const scripts = [...next.querySelectorAll('script[src]')]
        .map((s) => s.getAttribute('src'))
        .filter((src) => controllers.has(src))
      const ready = scripts.filter((src) => !mounts.has(src)).map((src) => import(src))
      if (url.pathname === '/') ready.push(effects())
      for (const link of sheets(next)) {
        const sheet = document.createElement('link')
        sheet.rel = 'stylesheet'
        sheet.href = link.getAttribute('href')
        sheet.media = 'not all'
        ready.push(
          new Promise((resolve, reject) => {
            sheet.onload = resolve
            sheet.onerror = reject
          }),
        )
        styles.push(sheet)
        const anchor =
          link.compareDocumentPosition(next.querySelector('link[href="/site.css"]')) &
          Node.DOCUMENT_POSITION_FOLLOWING
            ? '/site.css'
            : '/orbit/chrome.css'
        document.head.insertBefore(sheet, document.querySelector('link[href="' + anchor + '"]'))
      }
      await Promise.all(ready)
      if (signal.aborted) return
      if (!back) {
        scroll.set(visit, scrollY)
        history.pushState({ visit: ++key }, '', url)
      }
      visit = history.state?.visit ?? ++key
      current = url.pathname + url.search
      page.abort()
      document.dispatchEvent(new Event('page-leave'))
      page = new AbortController()
      document.querySelectorAll('dialog[open]').forEach((d) => d.close())
      document.querySelector('dialog[aria-labelledby="heading"]')?.remove()
      for (const style of sheets(document)) if (!styles.includes(style)) style.remove()
      for (const style of styles) style.media = 'all'
      styles.length = 0
      document.querySelectorAll(meta).forEach((el) => el.remove())
      document.head.append(...next.querySelectorAll(meta))
      document.title = next.title
      document.body.className = next.body.className
      // Match direct entry, including the parent collection on nested articles.
      const activeLinks = new Map(
        [...next.querySelectorAll('.topbar a[aria-current], .site-end a[aria-current]')].map((link) => [
          link.getAttribute('href'), link.getAttribute('aria-current'),
        ]),
      )
      for (const a of document.querySelectorAll('.topbar a, .site-end a')) {
        const value = activeLinks.get(a.getAttribute('href'))
        if (value) a.setAttribute('aria-current', value)
        else a.removeAttribute('aria-current')
      }
      document.querySelector('.hp-skip')?.remove()
      const skip = next.querySelector('.hp-skip')
      if (skip) document.body.prepend(skip)
      // Adopt the fetched content first. The existing canvas and worker never
      // enter the parser's detached document.
      document.adoptNode(main)
      const previousDirectory = document.querySelector('#site-directory')
      const directory = main.querySelector('#site-directory')
      const directoryTop = directory && previousDirectory && directory.ariaLabel === previousDirectory.ariaLabel
        ? previousDirectory.parentElement.scrollTop : 0
      slot.replaceWith(document.querySelector('#guides'))
      document.querySelector('main').replaceWith(main)
      if (directoryTop) directory.parentElement.scrollTop = directoryTop
      main.tabIndex = -1
      // pushState doesn't move keyboard focus to the fragment like a native link.
      const target = url.hash ? document.getElementById(url.hash.slice(1)) : null
      target?.focus({ preventScroll: true })
      if (document.activeElement !== target) main.focus({ preventScroll: true })
      scrollTo({ top: 0, behavior: 'instant' })
      for (const mount of shared) mount(page.signal)
      for (const src of scripts) mounts.get(src)(page.signal)
      if (back && scroll.has(visit)) scrollTo({ top: scroll.get(visit), behavior: 'instant' })
      else target?.scrollIntoView()
      if (!document.body.classList.contains('still'))
        (main.querySelector('.document') || main).animate([{ opacity: 0.5 }, { opacity: 1 }], { duration: 200 })
    } catch (error) {
      if (!signal.aborted) {
        if (back) location.reload()
        else location.assign(url.href)
      }
    } finally {
      discard()
    }
  }
  document.addEventListener('click', (e) => {
    if (e.defaultPrevented || e.button || e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return
    const link = e.target.closest('a[href]')
    if (!link || link.target || link.hasAttribute('download')) return
    const url = new URL(link.getAttribute('href'), location.href)
    if (url.origin !== location.origin || !routes.has(url.pathname) || url.hash === '#account')
      return
    const installPath = url.pathname === '/install' && url.searchParams.size === 1 && url.searchParams.has('path')
    if (url.search && url.pathname !== '/sample-lesson' && !installPath) return
    if (url.pathname + url.search === current) {
      request?.abort()
      if (url.hash) return
      e.preventDefault()
      if (location.hash) history.replaceState(history.state, '', url)
      scrollTo(0, 0)
      return
    }
    e.preventDefault()
    navigate(url)
  })
  window.addEventListener('popstate', () => {
    request?.abort()
    if (
      location.pathname === '/' &&
      (location.search || location.hash === '#account') &&
      current !== location.pathname + location.search
    ) {
      location.reload()
      return
    }
    if (location.pathname + location.search !== current) navigate(new URL(location.href), true)
    else if (!location.hash) scrollTo(0, 0)
  })
})()

window.PublicSite.onPage((signal) => {
  const rail = document.querySelector('.directory')
  if (!rail) return
  const toggle = rail.querySelector('button')
  const links = rail.querySelector('nav')
  const current = links.querySelector('[aria-current]')
  const reveal = () => {
    if (!current) return
    const scroller = toggle.offsetWidth ? links : rail
    const item = current.getBoundingClientRect(), bounds = scroller.getBoundingClientRect()
    if (item.bottom > bounds.bottom || item.top < bounds.top)
      scroller.scrollTop += item.top - bounds.top - scroller.clientHeight / 2
  }
  if (!toggle.offsetWidth) reveal()
  const close = () => toggle.setAttribute('aria-expanded', 'false')
  toggle.onclick = () => {
    if (toggle.getAttribute('aria-expanded') === 'true') return close()
    toggle.setAttribute('aria-expanded', 'true')
    reveal()
  }
  rail.addEventListener('keydown', event => {
    if (event.key === 'Escape' && toggle.offsetWidth) { close(); toggle.focus() }
  })
  links.addEventListener('click', close)
  for (const type of ['pointerdown', 'focusin']) document.addEventListener(type, event => {
    if (!rail.contains(event.target)) close()
  }, {signal})
})
