window.PublicSite.register('/orbit/try-subject.js', (signal) => {
  const section = document.querySelector('#try-subject')
  if (!section || !examples.length) return

  const stage = section.querySelector('.trial-stage')
  const share = section.querySelector('.trial-share')
  const status = section.querySelector('.trial-announcement')
  const slugs = new Map(examples.map((item, i) => ['#try-' + item.topic.toLowerCase(), i]))
  const pathBySubject = examples.map((item) =>
    [...document.querySelectorAll('.path-plate')].find((plate) => item.path.endsWith('.' + plate.dataset.slug))
  )
  const topicHash = (i) => '#try-' + examples[i].topic.toLowerCase()
  const indexForHash = () => slugs.get(location.hash)
  const view = { index: indexForHash() ?? 0, comparing: false }

  const fallback = document.createElement('label')
  fallback.className = 'trial-share-fallback'
  fallback.hidden = true
  fallback.textContent = 'Copy this question link'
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
    return new URL('/paths' + topicHash(view.index), location.origin).href
  }
  function refreshShare() {
    shareVersion++
    fallback.hidden = true
    field.value = linkForTopic()
  }
  function selected(i) {
    if (location.hash !== topicHash(i)) history.pushState(history.state, '', topicHash(i))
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
      if (signal.aborted || indexForHash() === undefined || previous !== document.activeElement) return
      stage.querySelector('[data-choice="topic' + view.index + '"]')?.focus({ preventScroll: true })
      section.scrollIntoView({ block: 'start', behavior: 'instant' })
    })
  }
  function onHashChange() {
    const fragmentIndex = indexForHash()
    const index = location.hash ? fragmentIndex : 0
    if (index === undefined) return
    if (view.index !== index || view.comparing) {
      view.index = index
      view.comparing = false
      mount()
      announce(examples[index].topic + ' example')
    }
    if (fragmentIndex !== undefined) reveal()
  }
  share.onclick = async () => {
    const url = linkForTopic()
    const version = ++shareVersion
    try {
      await navigator.clipboard.writeText(url)
      if (signal.aborted || version !== shareVersion) return
      fallback.hidden = true
      announce('Question link copied.', true)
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
  if (indexForHash() !== undefined) reveal()
})
