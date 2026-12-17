try {
  sessionStorage.removeItem(window.hpKey('hallpass.classic'))
} catch {}
const storage = window.hpKey('hallpass.practice.v1')
function queueCloudSync() {
  try {
    if (typeof window.hpLocalChange === 'function') window.hpLocalChange()
    else window.hpSyncNow?.()?.catch?.(() => {})
  } catch {}
}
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
  queueCloudSync()
}
let paths
function requireAccess(id, state, revision) {
  const entry = window.hpAccess(paths, state).get(id)
  if (!entry || (revision && entry.revision !== revision)) throw Error('Reopen this lesson from the path.')
  if (entry.required) throw Error('Complete ' + entry.required.title + ' first.')
}
window.hpOpenLesson = async (id, slug) => {
  requireAccess(id, JSON.parse(localStorage.getItem(storage)))
  const response = await (window.hpFetchStudy || fetch)('/data/lessons/' + encodeURIComponent(id) + '.json')
  if (!response.ok) throw Error('Lesson unavailable')
  const lesson = await response.json()
  if (lesson.assets?.length) {
    try {
      const assets = await Promise.all(
        lesson.assets.map(async (key) => {
          const res = await fetch('/data/assets/' + encodeURIComponent(slug + '-' + key) + '.json')
          if (!res.ok) throw Error()
          return res.json()
        }),
      )
      lesson.materials = assets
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
const key = (name) => window.hpKey('hallpass.workspace.' + name)
function read(name, fallback = null) {
  try {
    return localStorage.getItem(name) ?? fallback
  } catch {
    return fallback
  }
}
function saved(name) {
  try {
    return JSON.parse(read(name)) || {}
  } catch {
    return {}
  }
}
window.hpPreference = (name, value) => {
  try {
    if (name === 'goal') {
      const deskKey = window.hpKey('hallpass.desk.v1')
      const desk = saved(deskKey)
      desk.plan = { ...desk.plan, goal: Number(value) }
      localStorage.setItem(deskKey, JSON.stringify(desk))
    } else if (name === 'large') {
      localStorage.setItem(window.hpKey('hallpass.reading.large'), value)
    } else localStorage.setItem(key(name), value)
    if (name === 'goal' || name === 'large') queueCloudSync()
    return true
  } catch {
    return false
  }
}
// History entries contain navigation only. Refresh from actor-scoped storage
// on Back/Forward so grade changes cannot be undone by restoring an old entry.
window.hpHistory = (page, slug, course, id) => {
  if (read(key('path')) !== slug) window.hpPreference('path', slug)
  document.title = (id ? 'Lesson' : page) + ' · Hall Pass'
  const hash = '#' + [encodeURIComponent(page), slug, course, id].join('/')
  if (location.hash !== hash) history.pushState({ title: document.title }, '', hash)
  if (cloudRefreshWaiting) queueMicrotask(refreshWorkspace)
}
let listenCallback
let cloudRefreshWaiting = false
function lessonOpen(value = route()) {
  return Boolean(value.split('/')[3])
}
function refreshWorkspace() {
  const current = route()
  if (!listenCallback || lessonOpen(current)) {
    cloudRefreshWaiting = true
    return
  }
  cloudRefreshWaiting = false
  listenCallback(current, summary(saved(storage)))
}
addEventListener('hp-cloud-provider', () => refreshWorkspace())
addEventListener('hp-identity-ready', () => refreshWorkspace())
addEventListener('hp-cloud-change', () => {
  cloudRefreshWaiting = true
  refreshWorkspace()
})
window.hpListen = (callback) => {
  listenCallback = callback
  window.hpWatchStudyDay(refreshWorkspace)
  addEventListener('popstate', (event) => {
    document.title = event.state?.title || 'Workspace · Hall Pass'
    callback(route(), summary(saved(storage)))
  })
  if (cloudRefreshWaiting) queueMicrotask(refreshWorkspace)
}
function route() {
  try {
    return decodeURIComponent(location.hash.slice(1))
  } catch {
    return ''
  }
}
function rewardSnapshot(state, today, access = window.hpAccess(paths, state)) {
  return {
    dailyStars: window.hpDailyStars(state, today, access),
    rewards: window.hpRewardFacts(paths, state, today, access),
  }
}
function summary(state, today = new Date(), before) {
  const date = (offset) => {
    const d = new Date(today.getFullYear(), today.getMonth(), today.getDate() + offset)
    return [
      d.getFullYear(),
      String(d.getMonth() + 1).padStart(2, '0'),
      String(d.getDate()).padStart(2, '0'),
    ].join('-')
  }
  const days = new Set(Array.isArray(state.practiceDays) ? state.practiceDays : [])
  for (const entry of Object.values(state.statuses || {})) {
    if (!entry?.at) continue
    const d = new Date(entry.at)
    days.add(
      [d.getFullYear(), String(d.getMonth() + 1).padStart(2, '0'), String(d.getDate()).padStart(2, '0')].join(
        '-',
      ),
    )
  }
  const access = window.hpAccess(paths, state)
  const monday = -((today.getDay() + 6) % 7)
  const week = Array.from({ length: 7 }, (_, i) => days.has(date(monday + i)))
  let streak = 0
  const start = days.has(date(0)) ? 0 : -1
  while (days.has(date(start - streak))) streak++
  const plan = saved(window.hpKey('hallpass.desk.v1')).plan
  let name
  try {
    name = JSON.parse(decodeURIComponent(document.body.dataset.profile)).name
  } catch {}
  return JSON.stringify({
    last: state.last,
    completed: state.completed,
    versions: state.versions,
    large: read(window.hpKey('hallpass.reading.large')) === '1',
    goal: plan?.goal,
    week,
    ...rewardSnapshot(state, today, access),
    before,
    reduceMotion: matchMedia('(prefers-reduced-motion: reduce)').matches,
    streak,
    name,
    providerLabel: window.hpIdentityLabel?.() || 'Original sign-in method',
    route: route(),
    collapsed: read(key('collapsed')) === '1',
    crew: saved(key('crew')),
    scheme: read(key('scheme')),
    path: read(key('path')),
  })
}
window.hpRecord = (id, revision, status) => {
  const state = JSON.parse(localStorage.getItem(storage)) || {}
  requireAccess(id, state, revision)
  state.completed ??= []
  state.statuses ??= {}
  state.versions ??= {}
  state.missed ??= {}
  // A sync may have landed while the open lesson was deferring redraws.
  const today = new Date()
  const before = rewardSnapshot(state, today)
  window.hpMarkPractice(state, id, status, revision, today)
  localStorage.setItem(storage, JSON.stringify(state))
  queueCloudSync()
  return summary(state, today, before)
}
const loading = document.getElementById('workspace-loading')
function fallback() {
  loading.querySelector('p').textContent = 'The graphics workspace could not start in this browser.'
  document.body.append(loading)
}
let timeout = setTimeout(fallback, 30000)
window.addEventListener('error', fallback)
window.addEventListener('unhandledrejection', fallback)
try {
  // Let the browser stream and compile the module while the catalog loads.
  if (!navigator.gpu) {
    if (location.pathname === '/dashboard') location.replace('/dashboard?classic=1')
    throw Error('WebGPU unavailable')
  }
  const [start, catalog] = await Promise.all([
    import('/gpui/hall.js').then(async ({ default: init, start }) => {
      await init()
      return start
    }),
    (window.hpFetchStudy || fetch)('/data/catalog.json', {
      waiting(paused) {
        clearTimeout(timeout)
        loading.querySelector('p').textContent = paused
          ? 'Sign in again to open your study desk.'
          : 'Preparing your study desk…'
        if (!paused) timeout = setTimeout(fallback, 30000)
      },
    }).then((response) => {
      if (!response.ok) throw Error('Catalog unavailable')
      return response.text()
    }),
  ])
  const current = saved(storage)
  paths = JSON.parse(catalog)
  if (!location.hash) {
    const selected = read(key('path'))
    const slug =
      paths.find((path) => path.slug === selected)?.slug ||
      paths.find((path) =>
        path.courses.some((course) =>
          course.chapters.some((ch) => ch.lessons.some((l) => l.id === current.last)),
        ),
      )?.slug ||
      paths[0].slug
    document.title = 'Dashboard · Hall Pass'
    history.replaceState({ title: document.title }, '', '#Dashboard/' + slug + '/0/')
  }
  start(catalog, summary(current))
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
