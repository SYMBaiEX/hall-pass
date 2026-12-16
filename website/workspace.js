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
  const [{ default: init, start, assess }, response, { installPractice }] = await Promise.all([
    import('/gpui/hall.js'),
    fetch('/data/catalog.json'),
    import('./practice.js'),
  ])
  if (response.status === 401) location.replace('/?signin=1&next=/workspace')
  if (!response.ok) throw Error('Catalog unavailable')
  const catalog = await response.text()
  await init()
  let state = '{}'
  try {
    state = summary(JSON.parse(localStorage.getItem(storage)) || {})
  } catch {}
  installPractice(storage, assess)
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
