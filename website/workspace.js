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
window.hpSaveDraft = (id, exerciseId, revision, text, started) => {
  const state = JSON.parse(localStorage.getItem(storage)) || {}
  state.drafts ??= {}
  const draft = { text, exerciseId, revision, started, savedAt: new Date().toISOString() }
  const field = activeLesson?.id === id && activeLesson.revision === revision ? activeLesson : null
  // The GPUI field is intentionally retained while a lesson is open. Its text
  // can lag storage after a sync or an edit in another tab.
  const saved = state.drafts[id]
  const matches = other => saved?.text === other?.text && saved?.revision === other?.revision &&
    saved?.exerciseId === other?.exerciseId
  if (field && window.document.body.dataset.actor && !matches(field.saved) && !matches(draft)) {
    // Keep private copies separate from practice data rewritten by older tabs.
    const storageKey = window.hpKey('hallpass.workspace.open-drafts')
    const copies = JSON.parse(localStorage.getItem(storageKey)) || {}
    field.copyId ??= 'open-' + window.crypto.randomUUID()
    const firstEdit = !copies[field.copyId]
    copies[field.copyId] = { key: id, alternate: draft }
    localStorage.setItem(storageKey, JSON.stringify(copies))
    if (firstEdit) window.hpDraftRecovery?.refresh?.()
  } else {
    state.drafts[id] = draft
    localStorage.setItem(storage, JSON.stringify(state))
  }
  if (field) field.saved = draft
  queueCloudSync()
}
let paths, marketplace
let mathBundle, mathTypesetter
window.hpTypesetFormula = source => {
  if (!mathTypesetter) throw Error('Formula rendering unavailable')
  return mathTypesetter(source)
}
async function prepareMath(lesson) {
  const exercise = lesson.exercise || {}
  const fields = [lesson.body, exercise.task, exercise.hint, exercise.feedback, exercise.solution,
    ...(lesson.materials || []).map(item => item.data)]
  if (!fields.some(text => typeof text === 'string' && /\$\$[\s\S]+?\$\$|\$[^\n$]+?\$|(?:^|\n)\s*(?:`{3,}|~{3,})(?:math|tex|latex)\s/m.test(text))) return
  try {
    mathBundle ||= import('/gpui/math.js').then(() => { mathTypesetter = globalThis.typeset })
    await mathBundle
  } catch {
    mathBundle = undefined
  }
}
window.hpChangeInstall = async (id, add) => {
  const path = marketplace.find(p => p.id === id)
  if (!path) throw Error('Unknown path')
  await window.hpLibrary.changeInstall(path, add)
}
function requireAccess(id, state, revision) {
  const entry = window.hpAccess(paths, state).get(id)
  if (!entry || (revision && entry.revision !== revision)) throw Error('Reopen this lesson from the path.')
  if (entry.required) throw Error('Complete ' + entry.required.title + ' first.')
}
window.hpRetryLater = (id, revision) => {
  const state = JSON.parse(localStorage.getItem(storage)) || {}
  requireAccess(id, state, revision)
  const order = window.hpRememberRetry(state, id, revision)
  localStorage.setItem(storage, JSON.stringify(state))
  return order
}
// Never send a private task to an online speech service.
let narration
function localVoice() {
  return window.speechSynthesis?.getVoices().find(v => v.localService && /^en([-_]|$)/i.test(v.lang))
}
let taskVoice = localVoice()
window.speechSynthesis?.addEventListener?.('voiceschanged', () => { taskVoice = localVoice() })
window.hpCanRead = () => !!taskVoice
window.hpStopTask = () => {
  if (!narration) return
  const current = narration
  narration = null
  current.resolve()
  window.speechSynthesis.cancel()
}
window.hpReadTask = task => new Promise((resolve, reject) => {
  window.hpStopTask()
  const voice = localVoice()
  if (!voice) return reject(Error('No local voice'))
  const utterance = new SpeechSynthesisUtterance(task)
  utterance.voice = voice
  utterance.lang = voice.lang
  const current = { resolve, utterance }
  narration = current
  utterance.onend = utterance.onerror = event => {
    if (narration !== current) return
    narration = null
    if (event.type === 'error') reject(Error('Local speech unavailable'))
    else resolve()
  }
  window.speechSynthesis.speak(utterance)
})
for (const event of ['hashchange', 'popstate', 'pagehide']) addEventListener(event, window.hpStopTask)

// Recording bodies are fetched only on request. The active lesson descriptor
// comes from the same entitled, revision-checked lesson as the reader.
let activeLesson, recording, lessonRequest = 0
function closeRecording() {
  const previous = recording
  recording = null
  if (!previous) return
  previous.controller.abort()
  const player = previous.dialog.querySelector('audio,video')
  if (player) {
    player.pause()
    player.removeAttribute('src')
    player.load()
  }
  previous.dialog.close()
  previous.dialog.remove()
  if (previous.url) URL.revokeObjectURL(previous.url)
}
addEventListener('pagehide', closeRecording)
addEventListener('popstate', closeRecording)
addEventListener('hashchange', closeRecording)
window.hpOpenRecording = async (id, revision, assetId) => {
  closeRecording()
  const lesson = activeLesson
  const target = readerTarget()
  const asset = lesson?.recordings.get(assetId)
  if (!asset || lesson.id !== id || lesson.revision !== revision ||
      target.lesson !== id || target.slug !== lesson.slug) return
  const dialog = document.createElement('dialog')
  dialog.style.cssText = 'color:#eee;background:#171717;border:1px solid #555;border-radius:12px;padding:20px;width:min(540px,calc(100vw - 64px));'
  dialog.setAttribute('aria-label', 'Lesson recording')
  const heading = document.createElement('h2')
  heading.textContent = asset.kind === 'mp4' ? 'Lesson video' : 'Lesson audio'
  const caption = document.createElement('p')
  caption.textContent = asset.caption
  const status = document.createElement('p')
  status.textContent = 'Loading recording…'
  status.setAttribute('role', 'status')
  const close = document.createElement('button')
  close.type = 'button'
  close.textContent = 'Close'
  close.addEventListener('click', closeRecording)
  dialog.addEventListener('cancel', (event) => {
    event.preventDefault()
    closeRecording()
  })
  const controller = new AbortController()
  const current = { dialog, controller }
  recording = current
  dialog.append(heading, caption, status, close)
  document.body.append(dialog)
  dialog.showModal()
  close.focus()
  try {
    requireAccess(id, saved(storage), revision)
    const response = await fetch(
      '/data/assets/' + encodeURIComponent(lesson.slug + '-' + assetId) + '.json',
      { signal: controller.signal }
    )
    if (recording !== current) return
    if (response.status === 401) {
      closeRecording()
      window.hpRequireSignIn?.()
      return
    }
    if (!response.ok) throw Error()
    const payload = await response.json()
    if (recording !== current) return
    requireAccess(id, saved(storage), revision)
    if (readerTarget().lesson !== id || activeLesson !== lesson ||
        payload.id !== asset.id || payload.kind !== asset.kind || typeof payload.data !== 'string') throw Error()
    const bytes = Uint8Array.from(atob(payload.data), character => character.charCodeAt(0))
    current.url = URL.createObjectURL(new Blob([bytes], {
      type: asset.kind === 'mp4' ? 'video/mp4' : 'audio/wav',
    }))
    const player = document.createElement(asset.kind === 'mp4' ? 'video' : 'audio')
    player.setAttribute('aria-label', 'Lesson recording')
    player.controls = true
    player.preload = 'metadata'
    player.style.cssText = 'display:block;width:100%;max-height:45vh;margin:12px 0;'
    player.src = current.url
    const download = document.createElement('a')
    download.href = current.url
    download.download = asset.id + '.' + asset.kind
    download.textContent = 'Save a copy'
    status.textContent = 'Ready. Use the player controls to start playback.'
    player.addEventListener('error', () => {
      status.textContent = 'This browser could not play the recording. You can save a copy.'
    })
    dialog.insertBefore(player, close)
    dialog.insertBefore(download, close)
  } catch {
    if (recording === current) status.textContent = 'Recording unavailable. Close this player and reopen the lesson to retry.'
  }
}
// The browser only rasterizes the active lesson's native Mermaid outlines.
window.hpLessonDiagram = (source, modern) => {
  const svg = activeLesson?.diagrams.get(source)?.[modern ? 1 : 0]
  if (!svg) throw Error('Use the text diagram')
  return svg
}
window.hpOpenLesson = async (id, slug) => {
  window.hpStopTask()
  closeRecording()
  activeLesson = undefined
  const request = ++lessonRequest
  requireAccess(id, saved(storage))
  if (!paths.some(path => path.slug === slug && path.courses.some(course =>
    course.chapters.some(chapter => chapter.lessons.some(lesson => lesson.id === id)))))
    throw Error('Reopen this lesson from the path.')
  const response = await (window.hpFetchStudy || fetch)('/data/lessons/' + encodeURIComponent(id) + '.json')
  if (!response.ok) throw Error('Lesson unavailable')
  const lesson = await response.json()
  if (lesson.id !== id) throw Error('Lesson unavailable')
  requireAccess(id, saved(storage), lesson.revision)
  const recordings = new Map()
  if (lesson.assets?.length) {
    try {
      const metadata = new Map((lesson.recordings || []).map(asset => [asset.id, asset]))
      const assets = await Promise.all(
        lesson.assets.map(async (key) => {
          const recording = metadata.get(key)
          if (recording && ['wav', 'mp4'].includes(recording.kind)) return recording
          const res = await (window.hpFetchStudy || fetch)('/data/assets/' + encodeURIComponent(slug + '-' + key) + '.json')
          if (!res.ok) throw Error()
          return res.json()
        }),
      )
      lesson.materials = assets
        .filter((item) => lesson.assets.includes(item.id))
        .map(({ id, kind, caption, data }) => {
          if (kind === 'wav' || kind === 'mp4') {
            recordings.set(id, { id, kind, caption })
            return { id, kind, caption }
          }
          return { id, kind, caption, data }
        })
    } catch {
      lesson.materials = [{ caption: 'Lesson materials unavailable', data: 'Reopen this lesson to retry.' }]
    }
  }
  const diagrams = new Map(Object.entries(lesson.diagrams || {}))
  delete lesson.diagrams
  if (request === lessonRequest) activeLesson = { id, slug, revision: lesson.revision, recordings, diagrams }
  try {
    const draft = JSON.parse(localStorage.getItem(storage))?.drafts?.[id]
    if (draft?.revision === lesson.revision && draft.exerciseId === lesson.exercise.id)
      lesson.draft = draft.text
    if (request === lessonRequest) activeLesson.saved = draft
  } catch {}
  lesson.bookmarked = read(key('bookmark.' + id)) === '1'
  lesson.notes = read(key('notes.' + id), '')
  lesson.retryLater = JSON.parse(localStorage.getItem(storage))?.missed?.[id] === lesson.revision
  await prepareMath(lesson)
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
window.hpReadPreference = name => read(key(name), '')
window.hpPreference = (name, value) => {
  try {
    if (name === 'goal') {
      const deskKey = window.hpKey('hallpass.desk.v1')
      const desk = saved(deskKey)
      desk.plan = { ...desk.plan, goal: window.hpStudyGoal(value) }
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
  if (page !== 'Practice' && slug && read(key('path')) !== slug) window.hpPreference('path', slug)
  document.title = (id ? 'Lesson' : page) + ' · Hall Pass'
  const hash = '#' + [encodeURIComponent(page), slug, course, id].join('/')
  if (location.hash !== hash) {
    window.hpStopTask()
    closeRecording()
    history.pushState({ title: document.title }, '', hash)
  }
  standardRoute()
  if (cloudRefreshWaiting) queueMicrotask(refreshWorkspace)
}
// Use a public guide choice as the starting point only. An existing learner's
// guide and custom colors take precedence on shared devices.
function currentCrew() {
  const crew = saved(key('crew'))
  if (crew.selected) return crew
  const selected = read('hallpass.guide')
  return selected ? { selected } : {}
}

let listenCallback
let cloudRefreshWaiting = false
// A lesson keeps the page it opened from in the first route segment.
function readerTarget(value = route()) {
  const [page, slug, course, id, extra] = value.split('/')
  const valid = /^[a-z0-9-]+$/
  if (!slug || !valid.test(slug)) return {}
  const lesson = page && /^\d+$/.test(course) && Number.isSafeInteger(Number(course)) &&
    id && valid.test(id) && extra === undefined ? id : null
  return { slug, lesson }
}
// A change in another tab must not close a lesson or invalidate the indices
// used by an open draft. Re-index when the learner returns to the workspace.
let libraryChanged = false
function updateWorkspace(current) {
  const rebuild = libraryChanged
  if (rebuild) {
    paths = window.hpLibrary.installed(marketplace)
    libraryChanged = false
  }
  listenCallback(current, summary(saved(storage)), rebuild ? JSON.stringify(paths) : '')
}
addEventListener('hp-library-change', () => {
  libraryChanged = true
  queueMicrotask(refreshWorkspace)
})
function refreshWorkspace() {
  const current = route()
  if (!listenCallback || readerTarget(current).lesson) {
    cloudRefreshWaiting = true
    return
  }
  cloudRefreshWaiting = false
  updateWorkspace(current)
}
addEventListener('hp-cloud-provider', () => refreshWorkspace())
addEventListener('hp-identity-ready', () => refreshWorkspace())
addEventListener('hp-cloud-change', () => {
  cloudRefreshWaiting = true
  refreshWorkspace()
})
window.hpListen = (callback, repaint, finder) => {
  addEventListener('keydown', event => {
    if (event.key.toLowerCase() !== 'k' || !(event.metaKey || event.ctrlKey) ||
        event.shiftKey || event.altKey || event.isComposing || readerTarget().lesson ||
        event.target.closest?.('[data-cloud-ui]')) return
    event.preventDefault()
    if (!event.repeat) finder()
  }, { capture: true })
  window.hpRefreshGuide = repaint
  listenCallback = callback
  window.hpWatchStudyDay(refreshWorkspace)
  addEventListener('popstate', (event) => {
    document.title = event.state?.title || 'Workspace · Hall Pass'
    standardRoute()
    updateWorkspace(route())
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
// Supply compact practice facts only for currently installed, openable lessons.
// Draft text and private notes remain in local storage until a lesson is opened.
function practiceQueue(state, now, access) {
  const day = (when) => {
    if (!when) return null
    const date = new Date(when)
    if (!Number.isFinite(date.getTime())) return null
    return [date.getFullYear(), String(date.getMonth() + 1).padStart(2, '0'), String(date.getDate()).padStart(2, '0')].join('-')
  }
  const today = day(now)
  const reviewDays = new Map()
  for (const [date, reviews] of Object.entries(state.reviews || {})) {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(date) || date > today ||
        !Number.isFinite(Date.parse(date))) continue
    for (const [id, revision] of Object.entries(reviews || {})) {
      const lesson = access.get(id)
      if (!lesson?.done || lesson.required || lesson.revision !== revision) continue
      if (!reviewDays.has(id)) reviewDays.set(id, [])
      reviewDays.get(id).push(date)
    }
  }
  const queue = Object.create(null)
  const missedOrder = new Map(Object.keys(state.missed || {}).map((id, i) => [id, i]))
  for (const path of paths) for (const course of path.courses) for (const chapter of course.chapters) for (const lesson of chapter.lessons) {
    const id = lesson.id
    const entry = access.get(id)
    if (!entry || entry.required) continue
    const draft = state.drafts?.[id]
    const started = !entry.done && draft?.revision === lesson.revision &&
      draft.exerciseId === lesson.exerciseId && typeof draft.text === 'string' && draft.text.trim() !== '' && draft.started !== false
    const missed = state.missed?.[id] === lesson.revision
    const retry = state.retryOrder?.[id]
    const missOrder = missed && retry?.revision === lesson.revision && Number.isSafeInteger(retry.order)
      ? retry.order : (missed ? (missedOrder.get(id) ?? 0) + 1 : undefined)
    const saved = read(key('bookmark.' + id)) === '1'
    const submission = entry.done ? state.statuses?.[id] : undefined
    const latest = submission?.at ? day(submission.at) : null
    const latestAt = latest ? Date.parse(submission.at) : undefined
    // Scheduling evidence is independent of the capped reward ledger.
    const schedule = state.scheduleDates?.[id]
    const persistedDates = schedule?.revision === lesson.revision && Array.isArray(schedule.dates)
      ? schedule.dates : []
    const dates = [...new Set([day(submission?.firstAt), latest, ...persistedDates, ...(reviewDays.get(id) || [])]
      .filter(date => typeof date === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(date) && date <= today))].sort()
    if (started || saved || missed || latest || dates.length) {
      queue[id] = { started, saved, missed, missOrder, latest, latestAt, dates }
    }
  }
  return { queue, queueToday: today }
}
function summary(state, today = new Date(), before) {
  const access = window.hpAccess(paths, state)
  const plan = saved(window.hpKey('hallpass.desk.v1')).plan
  let name
  try {
    name = JSON.parse(decodeURIComponent(document.body.dataset.profile)).displayName
  } catch {}
  return JSON.stringify({
    last: state.last,
    completed: state.completed,
    versions: state.versions,
    ...practiceQueue(state, today, access),
    large: read(window.hpKey('hallpass.reading.large')) === '1',
    goal: window.hpStudyGoal(plan?.goal),
    ...window.hpStudyWeek(state, today),
    activity: window.hpStudyActivity(state, today),
    ...window.hpRewardSnapshot(marketplace, state, today, access),
    before,
    reduceMotion: matchMedia('(prefers-reduced-motion: reduce)').matches,
    name,
    certificates: marketplace.filter(path => path.certificate && Number.isFinite(
      window.hpCertificateDate(path.courses.flatMap(c => c.chapters.flatMap(ch => ch.lessons)),
        state, window.hpAccess([path], state), name)
    )).length,
    providerLabel: window.hpIdentityLabel?.() || 'Original sign-in method',
    route: route(),
    inPlan: read(key('inPlan')) === '1',
    collapsed: read(key('collapsed')) === '1',
    crew: currentCrew(),
    appearance: read(key('appearance')) ? saved(key('appearance')) : {scheme: read(key('scheme')) || 'default'},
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
  const access = window.hpAccess(paths, state)
  const before = window.hpRewardSnapshot(marketplace, state, today, access)
  before.firstToday = !window.hpPassedOn(state, id, today, access)
  window.hpMarkPractice(state, id, status, revision, today)
  localStorage.setItem(storage, JSON.stringify(state))
  queueCloudSync()
  return summary(state, today, before)
}
const loading = document.getElementById('workspace-loading')
const standard = loading.querySelector('a')
const status = loading.querySelector('[role="status"]')
const retry = loading.querySelector('button')
function standardRoute() {
  const { slug, lesson } = readerTarget()
  // The reader independently checks the catalog, prerequisites and draft revision.
  standard.href = route().startsWith('Marketplace/') ? '/curriculum?marketplace=1' : lesson ? '/learn?id=' + encodeURIComponent(lesson)
    : slug ? '/curriculum?path=' + encodeURIComponent(slug) : '/curriculum'
  standard.textContent = lesson ? 'Continue this lesson in the standard reader' : 'Browse lessons in the standard reader'
}
standardRoute()
retry.onclick = () => location.reload()
function fallback() {
  clearTimeout(timeout)
  standardRoute()
  status.textContent = 'The graphics workspace couldn’t start. Your saved work is available in the standard reader.'
  retry.hidden = false
}
function ready() {
  clearTimeout(timeout)
  window.removeEventListener('error', fallback)
  window.removeEventListener('unhandledrejection', fallback)
  // Keep the native reader reachable by keyboard after the canvas mounts.
  const hadFocus = loading.contains(document.activeElement)
  standard.id = 'standard-reader'
  document.body.prepend(standard)
  loading.remove()
  if (hadFocus) standard.focus()
}
let timeout = setTimeout(fallback, 30000)
window.addEventListener('error', fallback)
window.addEventListener('unhandledrejection', fallback)
async function launch() {
  const { slug, lesson } = readerTarget()
  const browse = '/curriculum?marketplace=1'
  const selectPath = () => {
    clearTimeout(timeout)
    const destination = lesson ? '/learn?id=' + encodeURIComponent(lesson)
      : slug ? '/curriculum?path=' + encodeURIComponent(slug) : browse
    location.replace(destination)
  }
  if (!navigator.gpu) {
    if (!window.hpLibrary.installedIds().size) return selectPath()
    return location.replace(standard.href)
  }
  const [start, catalog] = await Promise.all([
    import('/gpui/hall.js').then(async ({ default: init, start }) => {
      await init()
      return start
    }),
    (window.hpFetchStudy || fetch)('/data/catalog.json', {
      waiting(paused) {
        clearTimeout(timeout)
        status.textContent = paused
          ? 'Sign in again to open your study desk.'
          : 'Preparing your study desk…'
        if (!paused) timeout = setTimeout(fallback, 30000)
      },
    }).then((response) => {
      if (!response.ok) throw Error('Catalog unavailable')
      return response.json()
    }),
  ])
  const current = saved(storage)
  marketplace = catalog
  paths = window.hpLibrary.installed(catalog)
  if (lesson && !paths.some(p => p.slug === slug)) return selectPath()
  if (!paths.length && !location.hash) {
    document.title = 'Marketplace · Hall Pass'
    history.replaceState({ title: document.title }, '', '#Marketplace//0/')
    standardRoute()
  } else if (!location.hash) {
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
  // Include listing metadata for discovery, never exercises from uninstalled paths.
  const listings = marketplace.map(({ courses, ...path }) => ({ ...path, courses: [] }))
  start(JSON.stringify(paths), summary(current), JSON.stringify(listings))
  if (document.querySelector('canvas:not(#workspace-guide)')) ready()
  else {
    const observer = new MutationObserver(() => {
      if (document.querySelector('canvas:not(#workspace-guide)')) {
        observer.disconnect()
        ready()
      }
    })
    observer.observe(document.body, { childList: true, subtree: true })
  }
}
try {
  await launch()
} catch {
  fallback()
}
