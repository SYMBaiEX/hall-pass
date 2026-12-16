const storage = window.hpKey('hallpass.practice.v1')
const answer = document.querySelector('dialog')
window.hpEnterAnswer = (question) =>
  new Promise((resolve) => {
    answer.querySelector('label').textContent = question
    const input = answer.querySelector('input')
    input.value = ''
    answer.returnValue = ''
    answer.onclose = () => resolve(answer.returnValue === 'check' ? input.value : null)
    answer.showModal()
    input.focus()
  })
window.hpOpenLesson = async (id) => {
  const response = await fetch('/data/lessons/' + encodeURIComponent(id) + '.json')
  if (response.status === 401) location.replace('/?signin=1&next=/workspace')
  if (!response.ok) throw Error('Lesson unavailable')
  return response.text()
}
function summary(state) {
  return JSON.stringify({
    last: state.last,
    completed: state.completed,
    versions: state.versions,
    large: localStorage.getItem(window.hpKey('hallpass.reading.large')) === '1',
  })
}
window.hpRecord = (id, revision) => {
  const state = JSON.parse(localStorage.getItem(storage)) || {}
  state.completed ??= []
  state.statuses ??= {}
  state.versions ??= {}
  state.missed ??= {}
  window.hpMarkPractice(state, id, 'checked', revision)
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
  const [{ default: init, start }, response] = await Promise.all([
    import('/gpui/hall.js'),
    fetch('/data/catalog.json'),
  ])
  if (!response.ok) throw Error('Catalog unavailable')
  const catalog = await response.text()
  await init()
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
