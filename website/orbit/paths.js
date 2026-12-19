window.PublicSite.register('/orbit/paths.js', (signal) => {
  const form = document.querySelector('.path-search')
  const field = form.querySelector('input')
  const status = form.querySelector('[role=status]')
  const paths = [...document.querySelectorAll('.path-plate')]
  const empty = document.querySelector('.empty-paths')
  function filter() {
    const search = hpPathQuery(field.value)
    const exact = paths.find(path => search.exact(path.dataset.slug, path.querySelector('strong').textContent))
    let count = 0
    for (const path of paths) {
      const subject = path.dataset.slug + ' ' + path.querySelector('strong').textContent
      const courses = [...path.querySelectorAll('li')]
      const title = item => item.querySelector('span').textContent + ' ' + item.querySelector('small').textContent
      // Prefer a specific course even when the description also mentions it.
      const direct = path === exact || search.matches(subject)
      let matches = direct ? courses : courses.filter(item => search.matches(subject + ' ' + title(item)))
      if (!matches.length) {
        const directory = subject + ' ' + path.dataset.search
        matches = courses.filter(item => search.matches(directory + ' ' + title(item)))
      }
      for (const item of courses) item.hidden = !matches.includes(item)
      path.hidden = !matches.length
      if (matches.length) count++
      path.open = false
    }
    // Keep visual order and keyboard navigation together. Clearing restores catalog order.
    const ordered = exact ? [exact, ...paths.filter(path => path !== exact)] : paths
    const grid = paths[0]?.parentElement
    if (grid && grid.firstElementChild !== ordered[0]) grid.append(...ordered)
    if (exact) exact.open = true
    else if (count === 1 && search.query) paths.find((p) => !p.hidden).open = true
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
  form.hidden = false
  field.oninput = filter
  window.addEventListener('hashchange', reveal, { signal })
  reveal()
})
