window.PublicSite.register('/orbit/film.js', (signal) => {
  const trigger = document.querySelector('.watch-film')
  const dialog = document.getElementById('launch-film')
  const video = dialog.querySelector('video')
  const error = dialog.querySelector('.film-error')
  const transcript = dialog.querySelector('#film-transcript')
  const toggle = dialog.querySelector('[aria-controls="film-transcript"]')
  function showTranscript(open) {
    transcript.hidden = !open
    toggle.setAttribute('aria-expanded', String(open))
    if (open) transcript.scrollIntoView({ block: 'nearest' })
  }

  // Leave the direct MP4 link intact for browsers without dialogs or JavaScript.
  trigger.onclick = (event) => {
    if (!dialog.showModal || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return
    event.preventDefault()
    openFilm(true)
  }

  function openFilm(play) {
    if (dialog.open) return
    error.hidden = true
    video.hidden = false
    video.poster = '/films/learn-with-wisp.jpg'
    video.src = trigger.href
    dialog.showModal()
    document.dispatchEvent(new Event('film-visibility'))
    dialog.scrollTop = 0
    // Shared links open on the poster. Only a deliberate play action starts sound.
    if (play) video.play().catch(() => {})
  }
  video.onerror = () => {
    if (!dialog.open) return
    video.hidden = true
    error.hidden = false
    showTranscript(true)
  }
  toggle.onclick = () => showTranscript(transcript.hidden)
  dialog.querySelector('.film-bar button').onclick = () => dialog.close()
  dialog.querySelector('a[href="#demo"]').onclick = () => dialog.close()
  dialog.onclick = (event) => {
    if (event.target !== dialog) return
    const bounds = dialog.getBoundingClientRect()
    if (event.clientX < bounds.left || event.clientX > bounds.right ||
        event.clientY < bounds.top || event.clientY > bounds.bottom) dialog.close()
  }

  function release() {
    if (dialog.open) dialog.close()
    if (!video.hasAttribute('src')) return
    video.pause()
    video.removeAttribute('src')
    video.load()
    showTranscript(false)
    document.dispatchEvent(new Event('film-visibility'))
  }
  dialog.onclose = () => {
    if (dialog.open || signal.aborted) return
    if (location.hash === '#watch') {
      history.replaceState(history.state, '', location.pathname + location.search)
      trigger.focus({ preventScroll: true })
    }
    release()
  }

  function followLink() {
    if (location.hash === '#watch' && dialog.showModal) openFilm(false)
    else if (dialog.open) dialog.close()
  }
  signal.addEventListener('abort', release, { once: true })
  window.addEventListener('hashchange', followLink, { signal })
  followLink()
})
