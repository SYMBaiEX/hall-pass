window.PublicSite.register('/orbit/try-subject.js', (signal) => {
  const section = document.querySelector('#try-subject')
  if (!section || !examples.length) return

  const stage = section.querySelector('.trial-stage')
  const share = section.querySelector('.trial-share')
  const status = section.querySelector('.trial-announcement')
  const slugs = new Map(examples.flatMap((item, index) => {
    const slug = item.topic.toLowerCase()
    return [['#try-' + slug, { index, lab: false }], ['#lab-' + slug, { index, lab: true }]]
  }))
  const pathBySubject = examples.map((item) =>
    [...document.querySelectorAll('.path-plate')].find((plate) => item.path.endsWith('.' + plate.dataset.slug))
  )
  const topicHash = (i, lab = false) => (lab ? '#lab-' : '#try-') + examples[i].topic.toLowerCase()
  const fragmentForHash = () => slugs.get(location.hash)
  const view = {
    ...(fragmentForHash() || { index: 0, lab: false }),
    comparing: false,
  }

  const fallback = document.createElement('label')
  fallback.className = 'trial-share-fallback'
  fallback.hidden = true
  const fallbackLabel = document.createTextNode('')
  fallback.append(fallbackLabel)
  const field = document.createElement('input')
  field.inputMode = 'url'
  field.readOnly = true
  fallback.append(field)
  section.querySelector('.trial-tools').append(fallback)

  let shareVersion = 0
  function announce(message, notice = false) {
    status.classList.toggle('is-notice', notice)
    status.textContent = message
  }
  function linkForTopic() {
    return new URL('/paths' + topicHash(view.index, view.lab), location.origin).href
  }
  function refreshShare() {
    shareVersion++
    fallback.hidden = true
    share.textContent = view.lab ? 'Copy experiment link' : 'Copy question link'
    fallbackLabel.textContent = view.lab ? 'Copy this experiment link' : 'Copy this question link'
    field.value = linkForTopic()
  }
  function selected(i, lab = false) {
    const hash = topicHash(i, lab)
    if (location.hash !== hash) history.pushState(history.state, '', hash)
    refreshShare()
  }
  function headerBottom() {
    const elements = document.querySelectorAll('.topbar, .directory')
    return Math.max(0, ...[...elements].map((element) => {
      const rect = element.getBoundingClientRect()
      return rect.top <= 120 && rect.height < 200 ? rect.bottom : 0
    }))
  }
  function target(actions, i, view) {
    const path = pathBySubject[i]
    if (!path) return
    const title = path.querySelector('strong').textContent
    const link = document.createElement('a')
    link.className = view.comparing ? 'btn' : 'btn-primary'
    link.href = '#' + path.id
    link.textContent = 'Explore ' + title
    link.addEventListener('click', (event) => {
      if (event.button || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return
      // The directory owns filter resetting, expanding and scrolling to this hash.
      if (location.hash === '#' + path.id) window.dispatchEvent(new HashChangeEvent('hashchange'))
      requestAnimationFrame(() => {
        if (!signal.aborted) path.querySelector('summary').focus({ preventScroll: true })
      })
    })
    actions.prepend(link)
  }
  const render = createSubjectPreview({
    examples,
    describe: (i) => pathBySubject[i]?.querySelector('strong').textContent || '',
    target,
    announce,
    headerBottom,
    selected,
  })
  function mount() {
    stage.replaceChildren(render(view))
    refreshShare()
  }
  function reveal() {
    const previous = document.activeElement
    requestAnimationFrame(() => {
      if (signal.aborted || !fragmentForHash() || previous !== document.activeElement) return
      const focus = view.lab
        ? stage.querySelector('.lab-title')
        : stage.querySelector('[data-choice="topic' + view.index + '"]')
      if (view.lab && focus) focus.tabIndex = -1
      focus?.focus({ preventScroll: true })
      section.scrollIntoView({ block: 'start', behavior: 'instant' })
    })
  }
  function onHashChange() {
    const fragment = fragmentForHash()
    const destination = location.hash ? fragment : { index: 0, lab: false }
    if (!destination) return
    if (view.index !== destination.index || view.lab !== destination.lab || view.comparing) {
      Object.assign(view, destination, { comparing: false })
      mount()
      announce(examples[view.index].topic + (view.lab ? ' experiment' : ' example'))
    }
    if (fragment) reveal()
  }
  share.onclick = async () => {
    const url = linkForTopic()
    const kind = view.lab ? 'Experiment' : 'Question'
    const version = ++shareVersion
    try {
      await navigator.clipboard.writeText(url)
      if (signal.aborted || version !== shareVersion) return
      fallback.hidden = true
      announce(kind + ' link copied.', true)
    } catch {
      if (signal.aborted || version !== shareVersion) return
      field.value = url
      fallback.hidden = false
      announce('Select and copy the link above.', true)
      field.focus()
      field.select()
    }
  }
  window.addEventListener('hashchange', onHashChange, { signal })
  mount()
  section.querySelector('.trial-tools').hidden = false
  if (fragmentForHash()) reveal()
})
