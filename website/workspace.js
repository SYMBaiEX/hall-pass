const storage = window.hpKey('hallpass.practice.v1')
let running
window.hpCancel = () => running?.abort()
window.hpExecute = async (exercise, source) => {
  window.hpCancel()
  const controller = new AbortController()
  running = controller
  try {
    const { execute } = await import('./execution.js')
    return await execute(JSON.parse(exercise), source, controller.signal)
  } catch (err) {
    throw String(err.message || err)
  } finally {
    if (running === controller) running = null
  }
}
window.hpSaveDraft = (id, exerciseId, revision, text) => {
  const state = JSON.parse(localStorage.getItem(storage)) || {}
  state.drafts ??= {}
  state.drafts[id] = { text, exerciseId, revision, savedAt: new Date().toISOString() }
  localStorage.setItem(storage, JSON.stringify(state))
}
window.hpOpenLesson = async (id, slug) => {
  const response = await fetch('/data/lessons/' + encodeURIComponent(id) + '.json')
  if (response.status === 401) location.replace('/?signin=1&next=/workspace')
  if (!response.ok) throw Error('Lesson unavailable')
  const lesson = await response.json()
  if (lesson.assets?.length) {
    try {
      const res = await fetch('/data/assets/' + encodeURIComponent(slug) + '.json')
      if (!res.ok) throw Error()
      lesson.materials = (await res.json())
        .filter((item) => lesson.assets.includes(item.id))
        .map(({ kind, caption, data }) => ({
          kind,
          caption,
          data: kind === 'text' || kind === 'diagram' ? data : 'Open this recording on desktop.',
        }))
    } catch {
      lesson.materials = [{ caption: 'Lesson materials unavailable', data: 'Reopen this lesson to retry.' }]
    }
  }
  try {
    const draft = JSON.parse(localStorage.getItem(storage))?.drafts?.[id]
    if (draft?.revision === lesson.revision && draft.exerciseId === lesson.exercise.id)
      lesson.draft = draft.text
  } catch {}
  return JSON.stringify(lesson)
}
function summary(state) {
  return JSON.stringify({
    last: state.last,
    completed: state.completed,
    versions: state.versions,
    large: localStorage.getItem(window.hpKey('hallpass.reading.large')) === '1',
  })
}
window.hpRecord = (id, revision, status) => {
  const state = JSON.parse(localStorage.getItem(storage)) || {}
  state.completed ??= []
  state.statuses ??= {}
  state.versions ??= {}
  state.missed ??= {}
  window.hpMarkPractice(state, id, status, revision)
  localStorage.setItem(storage, JSON.stringify(state))
  return summary(state)
}
const loading = document.getElementById('workspace-loading')
function fallback() {
  loading.querySelector('p').textContent = 'The graphics workspace could not start in this browser.'
  document.body.append(loading)
}
const timeout = setTimeout(fallback, 30000)
window.addEventListener('error', fallback)
window.addEventListener('unhandledrejection', fallback)
try {
  // Let the browser stream and compile the module while the catalog loads.
  const [start, catalog] = await Promise.all([
    import('/gpui/hall.js').then(async ({ default: init, start }) => {
      await init()
      return start
    }),
    fetch('/data/catalog.json').then((response) => {
      if (response.status === 401) location.replace('/?signin=1&next=/workspace')
      if (!response.ok) throw Error('Catalog unavailable')
      return response.text()
    }),
  ])
  let state = '{}'
  try {
    state = summary(JSON.parse(localStorage.getItem(storage)) || {})
  } catch {}
  start(catalog, state)
  const ready = new MutationObserver(() => {
    if (document.querySelector('canvas')) {
      ready.disconnect()
      clearTimeout(timeout)
      loading.remove()
    }
  })
  ready.observe(document.body, { childList: true })
  if (document.querySelector('canvas')) {
    ready.disconnect()
    clearTimeout(timeout)
    loading.remove()
  }
} catch {
  clearTimeout(timeout)
  fallback()
}
