window.HallPass.register('/records.js', async signal => {
  const { marketplace, showPaths, practice, studyPlan } = window.HallPass
  const $ = id => document.getElementById(id)
  const select = $('path')
  const passed = $('passed')
  const progress = document.querySelector('#path-progress progress')
  const next = $('next-lesson')
  const action = $('path-action')
  const print = $('print-paper')
  const recipient = $('recipient')
  const date = $('completion-date')
  const sampleName = recipient.textContent
  const sampleDate = date.textContent
  const formatDay = new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'long', year: 'numeric' })

  // Move the original print artwork so the document has just one set of SVG IDs.
  const viewer = $('paper-viewer')
  const frame = document.querySelector('.paper-frame')
  const paper = frame.querySelector('.paper')
  const scroll = viewer.querySelector('.paper-scroll')
  const zoom = $('zoom-paper')
  function setZoom(active) {
    scroll.classList.toggle('zoomed', active)
    zoom.textContent = active ? 'Fit page' : 'Zoom in'
    scroll.scrollLeft = (scroll.scrollWidth - scroll.clientWidth) / 2
    scroll.scrollTop = (scroll.scrollHeight - scroll.clientHeight) / 2
  }
  zoom.onclick = () => setZoom(!scroll.classList.contains('zoomed'))
  $('expand-paper').onclick = () => {
    scroll.append(paper)
    viewer.showModal()
    setZoom(false)
  }
  viewer.onclose = () => frame.append(paper)
  viewer.onclick = event => { if (event.target === viewer) viewer.close() }
  addEventListener('beforeprint', () => {
    if (viewer.open) {
      viewer.close()
      frame.append(paper)
    }
  }, { signal })

  function fitRecipient() {
    if (signal.aborted) return
    const available = 920
    recipient.removeAttribute('textLength')
    recipient.removeAttribute('lengthAdjust')
    recipient.style.fontSize = ''
    const width = recipient.getComputedTextLength()
    if (width <= available) return
    recipient.style.fontSize = available / width * Number(recipient.getAttribute('font-size')) + 'px'
    // Keep the engraved margins exact even when a renderer rounds glyph advances.
    recipient.setAttribute('lengthAdjust', 'spacingAndGlyphs')
    recipient.setAttribute('textLength', available)
  }

  let paths
  try {
    paths = await marketplace(signal)
  } catch {
    if (!signal.aborted) passed.textContent = 'Couldn’t load your progress. Reload the page to try again.'
    return
  }
  if (signal.aborted) return
  const installed = window.hpLibrary.installed(paths)
  const eligible = paths.filter(path => path.certificate)
  if (!eligible.length) {
    passed.textContent = 'No paths currently offer certificates.'
    return
  }
  const lessons = path => path.courses.flatMap(course => course.chapters.flatMap(chapter => chapter.lessons))
  const plan = studyPlan().path
  const last = practice().last
  const initial = eligible.find(path => path.slug === plan) ||
    eligible.find(path => lessons(path).some(lesson => lesson.id === last)) ||
    eligible.find(path => installed.includes(path)) || eligible[0]
  select.replaceChildren(...eligible.map(path => new Option(path.title, path.slug)))
  select.value = initial.slug
  select.disabled = false
  document.fonts.ready.then(fitRecipient)

  function refresh() {
    const path = eligible[select.selectedIndex]
    showPaths(installed, path.slug)
    $('subject').textContent = path.title
    const code = path.id.startsWith('org.hallpass.') ? 'HP · ' + path.slug.toUpperCase() : path.id
    $('path-code').textContent = code + ' · v' + path.version
    const state = practice()
    const access = window.hpAccess([path], state)
    const rows = lessons(path)
    const done = rows.filter(row => access.get(row.id).done).length
    const first = rows.find(row => !access.get(row.id).done && !access.get(row.id).required)
    // Use each exercise's first pass. A repeat must not move the completion date.
    const completed = done === rows.length ? Math.max(...rows.map(row => {
      if (!row.revision || state.versions?.[row.id] !== row.revision) return NaN
      const status = state.statuses?.[row.id]
      const stamp = status?.firstAt || status?.at
      return typeof stamp === 'string' ? Date.parse(stamp) : NaN
    })) : NaN
    const name = window.HallPass.profile?.displayName?.trim()
    const hasName = name && !name.includes('@')
    const earned = Boolean(hasName && Number.isFinite(completed))
    recipient.textContent = earned ? name : sampleName
    fitRecipient()
    date.textContent = earned ? formatDay.format(completed) : sampleDate
    $('paper-label').textContent = $('viewer-title').textContent = earned ? 'Your certificate' : 'Sample certificate'
    $('cert-title').textContent = (earned ? 'Certificate' : 'Sample certificate') + ' of completion for ' + path.title
    print.hidden = !earned
    action.className = earned ? 'btn' : 'btn-primary'
    passed.textContent = done + ' of ' + rows.length + ' exercises passed'
    progress.max = rows.length
    progress.value = done
    progress.hidden = next.hidden = action.hidden = false
    if (first) {
      next.textContent = 'Up next · ' + first.title
      action.href = '/learn?id=' + encodeURIComponent(first.id)
      action.textContent = done ? 'Continue path' : 'Start path'
      if (!installed.includes(path)) {
        action.href = '/curriculum?path=' + encodeURIComponent(path.slug)
        action.textContent = 'View in Marketplace'
      }
    } else {
      if (earned) next.textContent = 'Completed on ' + date.textContent
      else if (!hasName) next.textContent = 'Set a display name in Settings to print your certificate.'
      else next.textContent = 'Preview only. Sync your progress to check for missing exercise dates.'
      action.href = '/curriculum?path=' + encodeURIComponent(path.slug)
      action.textContent = 'Review path'
    }
  }
  print.onclick = () => {
    refresh()
    if (!print.hidden) window.print()
  }
  select.onchange = refresh
  addEventListener('hp-cloud-change', refresh, { signal })
  refresh()
})
