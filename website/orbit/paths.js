window.PublicSite.register('/orbit/paths.js', (signal) => {
  const search = document.querySelector('.path-search')
  const field = search.querySelector('input')
  const status = search.querySelector('[role=status]')
  const paths = [...document.querySelectorAll('.path-plate')]
  const empty = document.querySelector('.empty-paths')
  function filter() {
    const query = field.value.toLowerCase().trim()
    let count = 0
    for (const path of paths) {
      const whole = path.querySelector('strong').textContent.toLowerCase().includes(query)
      let matches = 0
      for (const item of path.querySelectorAll('li')) {
        item.hidden = !whole && !item.textContent.toLowerCase().includes(query)
        if (!item.hidden) matches++
      }
      path.hidden = !matches
      if (matches) count++
      path.open = false
    }
    if (count === 1 && query) paths.find((p) => !p.hidden).open = true
    status.textContent = count + (count === 1 ? ' path' : ' paths')
    empty.hidden = count !== 0
  }
  function reveal() {
    const path = paths.find((p) => '#' + p.id === location.hash)
    if (!path) return
    field.value = ''
    filter()
    path.open = true
    path.scrollIntoView({ block: 'center' })
  }
  for (const path of paths) {
    path.onpointermove = (e) => {
      if (
        e.pointerType !== 'mouse' ||
        document.body.classList.contains('still') ||
        matchMedia('(prefers-reduced-motion:reduce)').matches
      )
        return
      const rect = path.getBoundingClientRect()
      const x = e.clientX - rect.left
      path.style.setProperty('--x', x + 'px')
      path.style.setProperty('--y', e.clientY - rect.top + 'px')
      path.style.setProperty('--tilt', (x / rect.width - 0.5) * 45 + 'deg')
    }
    path.onpointerleave = () => path.removeAttribute('style')
    path.ontoggle = () => {
      if (
        path.open &&
        !matchMedia('(prefers-reduced-motion: reduce)').matches &&
        !document.body.classList.contains('still')
      ) {
        path.querySelector('.course-map').animate(
          [
            { opacity: 0.2, transform: 'translateY(-8px)' },
            { opacity: 1, transform: 'none' },
          ],
          { duration: 260 },
        )
      }
    }
  }
  search.hidden = false
  field.oninput = filter
  window.addEventListener('hashchange', reveal, { signal })
  reveal()
})
