// Enhance the still walkthrough on the landing page, in the SPA and in the local art board.
;(() => {
  function mount(signal) {
    // Resolve the public path from the same catalog that generated the directory.
    // Platform selection uses the fragment, leaving the path in the URL on reload.
    const handoff = document.querySelector('#path-handoff')
    const requested = new URLSearchParams(location.search).getAll('path')
    if (handoff && requested.length === 1) {
      const path = JSON.parse(handoff.dataset.starts).find(entry => entry.slug === requested[0])
      if (path) {
        handoff.querySelector('[data-path-title]').textContent = path.title
        handoff.querySelector('[data-first-course]').textContent = path.course
        document.querySelector('[data-browser-study]').href = '/curriculum?path=' + encodeURIComponent(path.slug)
        handoff.hidden = false
      }
    }
    for (const demo of document.querySelectorAll('.install-demo')) {
      if (demo.querySelector('.install-path')) continue
      const motion = matchMedia('(prefers-reduced-motion: reduce)')
      const path = document.createElement('span')
      path.className = 'install-path'
      path.setAttribute('aria-hidden', 'true')
      path.innerHTML = `<span class="install-target">✦</span><span class="install-copy">
        <svg viewBox="0 0 24 32"><path d="M2 2v25l6-6 4 9 5-2-4-9h9z" fill="black" stroke="white" stroke-width="2" stroke-linejoin="round"/></svg>
      </span>`
      demo.append(path)
      const play = document.createElement('button')
      play.type = 'button'
      play.className = 'install-play'
      function reduced() {
        return motion.matches || document.body.classList.contains('still')
      }
      function reset() {
        demo.classList.remove('playing', 'pointing')
        play.textContent = reduced() ? 'Show drop target' : '▶  Show how to drag'
      }
      reset()
      motion.addEventListener('change', reset, { signal })
      document.querySelector('#motion')?.addEventListener('click', () => queueMicrotask(reset), { signal })
      demo.closest('details')?.addEventListener('toggle', reset)
      play.onclick = () => {
        demo.classList.remove('playing')
        if (reduced()) {
          const shown = demo.classList.toggle('pointing')
          play.textContent = shown ? 'Hide drop target' : 'Show drop target'
          return
        }
        demo.classList.remove('pointing')
        // Restart immediately even if the previous pass is still in flight.
        void path.offsetWidth
        demo.classList.add('playing')
        play.textContent = '↻  Replay drag'
      }
      demo.after(play)
    }
  }
  if (window.HallPass) window.HallPass.register('/installer.js', mount)
  else if (window.PublicSite) window.PublicSite.register('/installer.js', mount)
  else mount()
})()
