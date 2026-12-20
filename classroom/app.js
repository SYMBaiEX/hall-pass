(function attachClassroom(global) {
'use strict'

const TOKEN_KEY = 'hallpass.classroom.session.token'
const DRAFT_PREFIX = 'hallpass.classroom.v1.draft.'
const OUTBOX_PREFIX = 'hallpass.classroom.v1.outbox.'
const WORK_LIMIT = 32000
const FEEDBACK_LIMIT = 4000
const REQUEST_TIMEOUT = 12000
const RETRY_DELAY = 15000
const UNSAVED_WARNING = 'Copy your response before you reload or leave. This browser could not save your latest changes.'
const PAUSED_WARNING = 'Retries paused. Reopen your current role link in the same browser profile. Your waiting response is still saved here.'
const SAMPLE_LESSON = 'ge01-arithmetic-with-meaning'
const SAMPLE_CRITERION = 'Show the pump calculation and the refill in one equation.'

const ACTOR_NAMES = {
  teacher: 'Teacher',
  alex: 'Alex',
  sam: 'Sam',
  guest: 'Guest'
}

const state = {
  token: '',
  actor: '',
  classroomId: '',
  assignments: [],
  lessons: [],
  selectedAssignmentId: '',
  selectedLessonId: '',
  feedbackDrafts: {},
  unsavedDrafts: new Map(),
  preview: null,
  editorKey: '',
  editorBase: '',
  activeOutboxKey: '',
  restoreConfirmKey: '',
  discardConfirmKey: '',
  refreshFailed: false,
  roleExpired: false,
  loading: false,
  flushing: false,
  retryTimer: 0
}

let els = {}

function keyPart(value) {
  return value ? String(value) : 'first'
}

function draftKey(classroomId, actor, assignmentId, previous) {
  return `${DRAFT_PREFIX}${classroomId}.${actor}.${assignmentId}.${keyPart(previous)}`
}

function outboxKey(classroomId, actor, assignmentId, previous, attemptId) {
  return `${OUTBOX_PREFIX}${classroomId}.${actor}.${assignmentId}.${keyPart(previous)}.${attemptId}`
}

function isUuid(value) {
  return typeof value === 'string' && /^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(value)
}

function uuid() {
  if (global.crypto && typeof global.crypto.randomUUID === 'function') {
    return global.crypto.randomUUID()
  }
  const bytes = new Uint8Array(16)
  if (global.crypto && typeof global.crypto.getRandomValues === 'function') {
    global.crypto.getRandomValues(bytes)
  } else {
    for (let index = 0; index < bytes.length; index += 1) bytes[index] = Math.floor(Math.random() * 256)
  }
  bytes[6] = (bytes[6] & 0x0f) | 0x40
  bytes[8] = (bytes[8] & 0x3f) | 0x80
  const hex = Array.from(bytes, byte => byte.toString(16).padStart(2, '0')).join('')
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`
}

function latestAttempt(assignment) {
  const attempts = Array.isArray(assignment && assignment.attempts) ? assignment.attempts : []
  return attempts.length ? attempts[attempts.length - 1] : null
}

function chainState(assignment) {
  const latest = latestAttempt(assignment)
  const starter = assignment && assignment.lesson && typeof assignment.lesson.starter === 'string'
    ? assignment.lesson.starter
    : ''
  if (!latest) {
    return {
      phase: 'first',
      previous: '',
      base: starter,
      latest: null,
      canSubmit: true,
      label: 'Not started'
    }
  }
  if (!latest.feedback) {
    return {
      phase: 'waiting-review',
      previous: '',
      base: latest.work,
      latest,
      canSubmit: false,
      label: 'Received by teacher'
    }
  }
  return {
    phase: 'revision',
    previous: latest.id,
    base: latest.work,
    latest,
    canSubmit: true,
    label: 'Feedback ready'
  }
}

function lessonMatches(lesson, query) {
  const needle = String(query || '').trim().toLowerCase()
  if (!needle) return true
  return [lesson.title, lesson.course, lesson.id]
    .filter(value => typeof value === 'string')
    .some(value => value.toLowerCase().includes(needle))
}

function validateWork(work, starter) {
  if (typeof work !== 'string' || !work.trim()) return 'Enter your work before reviewing the hand-in.'
  if (work.length > WORK_LIMIT) return `Work is limited to ${WORK_LIMIT.toLocaleString()} characters.`
  if (work === starter) return 'Change the starter before handing in your work.'
  return ''
}

function validateFeedback(feedback) {
  if (typeof feedback !== 'string' || !feedback.trim()) return 'Write feedback before returning this version.'
  if (feedback.length > FEEDBACK_LIMIT) return `Feedback is limited to ${FEEDBACK_LIMIT.toLocaleString()} characters.`
  return ''
}

function asIsoUtc(localDatetime) {
  if (!localDatetime) return ''
  const date = new Date(localDatetime)
  if (Number.isNaN(date.getTime())) return ''
  return date.toISOString()
}

function shortDigest(value) {
  return value ? String(value).slice(0, 10) : 'unknown'
}

function actorName(actor) {
  return ACTOR_NAMES[actor] || actor || 'Unknown actor'
}

function formatDateTime(value) {
  if (!value) return ''
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return 'time unavailable'
  return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(date)
}

function dueDescription(assignment) {
  if (!assignment.due) return 'No due date'
  const formatted = formatDateTime(assignment.due)
  const late = Date.parse(assignment.due) < Date.now()
  return late ? `Due ${formatted} · late work still accepted for review` : `Due ${formatted}`
}

function cacheElements() {
  const document = global.document
  const ids = [
    'loadingPanel', 'accessPanel', 'accessDetail', 'appShell', 'actorLabel', 'classroomLabel',
    'refreshButton', 'connectionStatus', 'errorBanner', 'teacherView', 'learnerView',
    'courseSelect', 'sampleButton', 'taskPreview', 'previewTask', 'previewReading',
    'classDeadline', 'assignmentNav', 'nextReview', 'reviewColumn',
    'assignForm', 'lessonSearch', 'lessonSelect', 'lessonSelection', 'criterionInput', 'dueInput',
    'createAssignmentButton', 'assignError', 'teacherSummary', 'teacherAssignments',
    'learnerSummary', 'assignmentList', 'workspaceEmpty', 'workspaceContent', 'workspaceHeading',
    'workspaceMeta', 'criterionText', 'lessonTask', 'lessonBody', 'outboxPanel', 'outboxHeading', 'outboxMessage', 'writer',
    'outboxWork', 'retryOutboxButton', 'restoreOutboxButton', 'writerHelp', 'workState',
    'answerInput', 'draftStatus', 'characterCount', 'workError', 'discardConfirm',
    'confirmDiscardButton', 'cancelDiscardButton', 'previewButton', 'discardDraftButton',
    'previewPanel', 'previewAssignment', 'previewRevision', 'previewCriterion', 'previewWork',
    'previewError', 'sendButton', 'editButton', 'historyList', 'liveStatus', 'liveAlert'
  ]
  els = {}
  for (const id of ids) els[id] = document.getElementById(id)
  els.syncPanel = document.querySelector('.sync-panel')
}

function bindEvents() {
  els.refreshButton.addEventListener('click', onManualRefresh)
  els.assignForm.addEventListener('submit', createAssignment)
  const wide = global.matchMedia('(min-width: 921px)')
  function placePreview() {
    if (wide.matches) els.reviewColumn.prepend(els.taskPreview)
    else els.criterionInput.parentElement.before(els.taskPreview)
  }
  wide.addEventListener('change', placePreview)
  placePreview()
  els.sampleButton.addEventListener('click', chooseSample)
  els.courseSelect.addEventListener('change', renderLessonOptions)
  els.nextReview.addEventListener('click', () => {
    els.teacherAssignments.querySelector('[data-feedback-input]')?.focus()
  })
  els.dueInput.addEventListener('change', () => {
    els.classDeadline.querySelector('.optional').textContent = els.dueInput.value
      ? formatDateTime(asIsoUtc(els.dueInput.value))
      : 'optional'
  })
  els.lessonSearch.addEventListener('input', renderLessonOptions)
  els.lessonSelect.addEventListener('change', updateLessonSelection)
  els.assignmentList.addEventListener('click', onAssignmentListClick)
  els.answerInput.addEventListener('input', onDraftInput)
  els.previewButton.addEventListener('click', showPreview)
  els.editButton.addEventListener('click', () => {
    hidePreview()
    els.answerInput.focus()
  })
  els.sendButton.addEventListener('click', sendPreview)
  els.discardDraftButton.addEventListener('click', showDiscardConfirm)
  els.confirmDiscardButton.addEventListener('click', discardDraft)
  els.cancelDiscardButton.addEventListener('click', hideDiscardConfirm)
  els.retryOutboxButton.addEventListener('click', retryActiveOutbox)
  els.restoreOutboxButton.addEventListener('click', restoreActiveOutbox)
  els.teacherAssignments.addEventListener('submit', onTeacherReviewSubmit)
  els.teacherAssignments.addEventListener('input', onTeacherFeedbackInput)
  global.addEventListener('offline', updateConnectionFromOutbox)
  global.addEventListener('online', () => flushOutbox())
}

function captureToken() {
  let token = ''
  let fragment = ''
  try {
    fragment = global.location.hash.slice(1)
  } catch {
    fragment = ''
  }
  if (fragment && fragment !== 'main') {
    token = fragment
    try {
      global.sessionStorage.setItem(TOKEN_KEY, token)
    } catch {
      announceDeferred('Browser session storage is unavailable. The role link lasts only until this tab reloads.')
    }
    try {
      global.history.replaceState(null, global.document.title, global.location.pathname + global.location.search)
    } catch {
      // The token remains usable even when browser history cannot be rewritten.
    }
    return token
  }
  try {
    return global.sessionStorage.getItem(TOKEN_KEY) || ''
  } catch {
    return ''
  }
}

function boot() {
  cacheElements()
  bindEvents()
  state.token = captureToken()
  if (!state.token) {
    showAccess('No role token is stored in this tab session.')
    return
  }
  refreshState({ initial: true }).then(ok => {
    if (ok) flushOutbox()
  })
}

function showAccess(detail) {
  els.loadingPanel.hidden = true
  els.appShell.hidden = true
  els.accessPanel.hidden = false
  if (detail) {
    els.accessDetail.textContent = detail
    els.accessDetail.hidden = false
  }
}

async function api(path, options = {}) {
  const controller = new AbortController()
  const timer = global.setTimeout(() => controller.abort(), REQUEST_TIMEOUT)
  const init = {
    method: options.method || 'GET',
    headers: { Authorization: `Bearer ${state.token}` },
    cache: 'no-store',
    signal: controller.signal
  }
  if (options.body) {
    init.headers['Content-Type'] = 'application/json'
    init.body = JSON.stringify(options.body)
  }
  let response
  let payload
  try {
    response = await global.fetch(path, init)
    // A connection can fail after headers arrive. Keep the timeout running
    // through the body and never treat an unreadable success as a receipt.
    payload = await response.json().catch(() => null)
  } catch (error) {
    const message = error && error.name === 'AbortError'
      ? 'The local classroom server did not answer in time. Check the connection and try again.'
      : 'Could not reach the local classroom server. Check that the demo process is still running.'
    const failure = new Error(message)
    failure.status = 0
    throw failure
  } finally {
    global.clearTimeout(timer)
  }

  if (!response.ok) {
    const failure = new Error(payload?.error || 'The classroom action failed.')
    failure.status = response.status
    throw failure
  }
  if (!payload) {
    const failure = new Error('The reply was incomplete. Refresh to check what arrived.')
    failure.status = 0
    throw failure
  }
  return payload
}

async function refreshState(options = {}) {
  if (state.loading) return false
  state.loading = true
  els.refreshButton.disabled = true
  if (!options.quiet) setConnection('Checking local classroom…', 'waiting')
  try {
    const data = await api('/api/state')
    if (!data || typeof data.actor !== 'string' || typeof data.classroomId !== 'string') {
      throw new Error('The classroom response was incomplete.')
    }
    state.refreshFailed = false
    state.actor = data.actor
    state.classroomId = data.classroomId
    state.assignments = Array.isArray(data.assignments) ? data.assignments : []
    state.lessons = Array.isArray(data.lessons) ? data.lessons : []
    // A refresh may be the first time a lost receipt reaches this tab.
    for (const record of readOutboxRecords()) {
      const assignment = state.assignments.find(item => item.id === record.assignmentId)
      if (assignment?.attempts.some(attempt => matchesReceipt(record, attempt))) {
        removeOutboxRecord(record)
        clearMatchingDraft(record)
      }
    }
    chooseAssignment()
    els.loadingPanel.hidden = true
    els.accessPanel.hidden = true
    els.appShell.hidden = false
    clearGlobalError()
    renderAll()
    updateConnectionFromOutbox()
    if (options.manual) announce('Classroom refreshed.')
    return true
  } catch (error) {
    if (error.status === 401 || error.status === 403) {
      state.roleExpired = true
      scheduleOutboxRetry()
    }
    if (options.initial || state.roleExpired) {
      showAccess(error.message)
    } else {
      state.refreshFailed = true
      updateConnectionFromOutbox()
      showGlobalError(error.message)
    }
    return false
  } finally {
    state.loading = false
    els.refreshButton.disabled = state.flushing || state.roleExpired
  }
}

async function onManualRefresh() {
  if (state.loading || state.flushing || state.roleExpired) return
  clearGlobalError()
  announce('Refreshing classroom…')
  await flushOutbox()
  if (!state.roleExpired) await refreshState({ manual: true })
}

function renderAll() {
  els.actorLabel.textContent = actorName(state.actor)
  els.classroomLabel.textContent = 'Demo class'
  const teacher = state.actor === 'teacher'
  global.document.querySelector('.page-heading h1').textContent = teacher ? 'Classroom rehearsal' : 'My work'
  els.teacherView.hidden = !teacher
  els.learnerView.hidden = teacher
  if (teacher) {
    const course = els.courseSelect.value
    const courses = [...new Set(state.lessons.map(lesson => lesson.course))].sort()
    els.courseSelect.replaceChildren(new Option('All courses', ''))
    for (const name of courses) els.courseSelect.add(new Option(name, name))
    if (courses.includes(course)) els.courseSelect.value = course
    els.sampleButton.hidden = !state.lessons.some(lesson => lesson.id === SAMPLE_LESSON)
    renderLessonOptions()
    renderTeacherAssignments()
  } else {
    renderAssignmentList()
    renderLearnerWorkspace()
  }
}

function chooseAssignment() {
  if (state.assignments.some(assignment => assignment.id === state.selectedAssignmentId)) return
  const actionable = state.assignments.find(assignment => chainState(assignment).phase === 'revision')
    || state.assignments.find(assignment => chainState(assignment).phase === 'first')
    || state.assignments[0]
  state.selectedAssignmentId = actionable ? actionable.id : ''
}

function selectedAssignment() {
  return state.assignments.find(assignment => assignment.id === state.selectedAssignmentId) || null
}

function setConnection(text, mode) {
  els.connectionStatus.textContent = text
  if (!els.syncPanel) return
  els.syncPanel.classList.toggle('waiting', mode === 'waiting')
  els.syncPanel.classList.toggle('error', mode === 'error')
  els.syncPanel.classList.toggle('offline', mode === 'offline')
}

function updateConnectionFromOutbox() {
  const records = readOutboxRecords()
  const waiting = records.filter(record => record.state !== 'blocked').length
  const blocked = records.filter(record => record.state === 'blocked').length
  if (state.roleExpired) setConnection('Role link expired', 'error')
  else if (blocked) setConnection('A hand-in needs attention', 'error')
  else if (waiting) setConnection('Waiting for a receipt', 'waiting')
  else if (state.refreshFailed) setConnection('Refresh failed', 'error')
  else if (global.navigator.onLine === false) setConnection('Browser offline', 'offline')
  else setConnection('Connected locally', '')
}

function announce(message) {
  if (!els.liveStatus) return
  els.liveStatus.textContent = ''
  global.setTimeout(() => {
    els.liveStatus.textContent = message
  }, 20)
}

function announceDeferred(message) {
  global.setTimeout(() => announce(message), 0)
}

function alertLive(message) {
  if (!els.liveAlert) return
  els.liveAlert.textContent = ''
  global.setTimeout(() => {
    els.liveAlert.textContent = message
  }, 20)
}

function showGlobalError(message) {
  els.errorBanner.textContent = message
  els.errorBanner.hidden = false
  alertLive(message)
}

function clearGlobalError() {
  els.errorBanner.textContent = ''
  els.errorBanner.hidden = true
}

function showInlineError(element, message) {
  element.textContent = message
  element.hidden = false
  alertLive(message)
}

function clearInlineError(element) {
  element.textContent = ''
  element.hidden = true
}

function el(tag, className, text) {
  const node = global.document.createElement(tag)
  if (className) node.className = className
  if (text !== undefined) node.textContent = text
  return node
}

function setChip(node, text, tone) {
  node.className = `state-chip${tone ? ` ${tone}` : ''}`
  node.textContent = text
}

function emptyState(title, body, compact) {
  const box = el('div', compact ? 'empty-state compact' : 'empty-state')
  const heading = el('h3', '', title)
  const copy = el('p', '', body)
  box.append(heading, copy)
  return box
}

// Only lesson prose uses formatting. Treat all other text, including anything
// inside code spans and fences, literally.
function appendInline(node, text) {
  let cursor = 0
  for (const match of text.matchAll(/`([^`\n]+)`|\*\*([^*\n]+)\*\*/g)) {
    const [, code, strong] = match
    node.append(text.slice(cursor, match.index), el(code ? 'code' : 'strong', '', code || strong))
    cursor = match.index + match[0].length
  }
  node.append(text.slice(cursor))
}

function lessonBlock(content, label) {
  const pre = el('pre')
  pre.append(content)
  // Opening a brief, changing text size or rotating a phone can change
  // whether this block needs a keyboard stop for horizontal scrolling.
  const observer = new ResizeObserver(() => {
    if (pre.scrollWidth > pre.clientWidth) {
      pre.tabIndex = 0
      pre.setAttribute('role', 'group')
      pre.setAttribute('aria-label', label + ', scroll horizontally')
    } else {
      pre.removeAttribute('tabindex')
      pre.removeAttribute('role')
      pre.removeAttribute('aria-label')
    }
  })
  observer.observe(pre)
  return pre
}

function renderLessonText(container, text, emptyMessage) {
  container.replaceChildren()
  container.classList.add('lesson-text')
  const source = typeof text === 'string' ? text.trim().replace(/\r\n/g, '\n') : ''
  if (!source) {
    container.appendChild(el('p', '', emptyMessage || 'No text is pinned to this assignment.'))
    return
  }
  // Split off whole fences first so blank lines and indentation survive.
  const blocks = source.split(/^```[\w-]*[ \t]*\n([\s\S]*?)\n```[ \t]*$/gm)
  for (const [index, block] of blocks.entries()) {
    if (index % 2) {
      container.append(lessonBlock(el('code', '', block), 'Lesson example'))
      continue
    }
    for (const part of block.trim().split(/\n{2,}/)) {
      if (!part) continue
      const heading = /^## (.+)$/.exec(part)
      const node = el(heading ? 'h5' : 'p')
      appendInline(node, heading ? heading[1] : part)
      container.append(node)
    }
  }
}

// The bundled example ends with a self-grading format instruction. Keep the
// exact practice task in the reading while showing the teacher's format here.
function classroomQuestion(lesson) {
  return lesson.id === SAMPLE_LESSON && typeof lesson.task === 'string'
    ? lesson.task.replace(/ Enter the number only, in litres\.$/, '')
    : lesson.task
}

function renderReading(container, lesson, includeStarter) {
  const task = el('div')
  renderLessonText(task, lesson.task)
  const reading = el('div')
  // The last paragraph in this example explains the desktop grader. The
  // classroom has its own hand-in flow. Keep the pinned lesson intact.
  const body = lesson.id === SAMPLE_LESSON && typeof lesson.body === 'string'
    ? lesson.body.replace(/\n## Try your first check\n\n[^\n]*\*\*Run\*\*[^\n]*\*\*Submit\*\*[^\n]*$/, '')
    : lesson.body
  renderLessonText(reading, body)
  container.replaceChildren(el('h4', '', 'Original practice task'), task, el('h4', '', 'Reading'), reading)
  if (includeStarter && lesson.starter) {
    container.append(el('h4', '', 'Starter text'), lessonBlock(lesson.starter, 'Starter text'))
  }
}

function chooseSample() {
  els.lessonSearch.value = ''
  els.courseSelect.value = ''
  state.selectedLessonId = SAMPLE_LESSON
  if (!els.criterionInput.value.trim()) els.criterionInput.value = SAMPLE_CRITERION
  renderLessonOptions()
  els.lessonSelect.focus()
}

function renderLessonOptions() {
  if (state.actor !== 'teacher') return
  const course = els.courseSelect.value
  const matches = state.lessons.filter(lesson =>
    (!course || lesson.course === course) && lessonMatches(lesson, els.lessonSearch.value))
  const prompt = matches.length ? 'Choose a lesson' : 'No matches'
  const options = matches.map(lesson => new Option(lesson.title, lesson.id))
  els.lessonSelect.replaceChildren(new Option(prompt, ''), ...options)
  if (matches.some(lesson => lesson.id === state.selectedLessonId)) {
    els.lessonSelect.value = state.selectedLessonId
  }
  updateLessonSelection()
}

async function updateLessonSelection() {
  const lesson = state.lessons.find(item => item.id === els.lessonSelect.value)
  if (state.selectedLessonId === SAMPLE_LESSON && lesson?.id !== SAMPLE_LESSON &&
      els.criterionInput.value === SAMPLE_CRITERION) els.criterionInput.value = ''
  state.selectedLessonId = lesson?.id || ''
  els.taskPreview.hidden = true
  els.previewTask.replaceChildren()
  els.createAssignmentButton.disabled = Boolean(lesson)
  els.taskPreview.querySelector('details').open = false
  els.lessonSelect.removeAttribute('aria-invalid')
  clearInlineError(els.assignError)
  if (!lesson) {
    const count = els.lessonSelect.options.length - 1
    if (!state.lessons.length) {
      els.lessonSelection.textContent = 'No lessons installed. Run python3 -B scripts/marketplace.py setup in the project folder, then restart the demo.'
      return
    }
    els.lessonSelection.textContent = count
      ? `${count} matching lesson${count === 1 ? '' : 's'}. Choose one to preview it.`
      : 'Try another title or select All courses.'
    return
  }
  els.lessonSelection.textContent = 'Opening preview…'
  try {
    const preview = await api('/api/preview', { method: 'POST', body: { lessonId: lesson.id } })
    if (state.selectedLessonId !== lesson.id) return
    renderLessonText(els.previewTask, classroomQuestion(preview), 'No task text available.')
    renderReading(els.previewReading, preview, true)
    els.lessonSelection.textContent = `${lesson.course} · ${lesson.title}`
    els.taskPreview.hidden = false
    els.createAssignmentButton.disabled = false
    setConnection('Connected locally', '')
  } catch (error) {
    if (state.selectedLessonId !== lesson.id) return
    setConnection('Preview unavailable', 'error')
    els.lessonSelection.textContent = 'Preview unavailable. Choose Refresh to try again.'
    showInlineError(els.assignError, error.message)
  }
}

async function createAssignment(event) {
  event.preventDefault()
  clearInlineError(els.assignError)
  els.lessonSelect.removeAttribute('aria-invalid')
  els.criterionInput.removeAttribute('aria-invalid')
  els.dueInput.removeAttribute('aria-invalid')

  const lessonId = els.lessonSelect.value
  const criterion = els.criterionInput.value.trim()
  let due = ''
  if (!lessonId) {
    els.lessonSelect.setAttribute('aria-invalid', 'true')
    showInlineError(els.assignError, 'Choose a lesson from the matching results.')
    els.lessonSelect.focus()
    return
  }
  if (els.taskPreview.hidden) {
    els.lessonSelect.focus()
    announce(els.lessonSelection.textContent)
    return
  }
  if (!criterion) {
    els.criterionInput.setAttribute('aria-invalid', 'true')
    showInlineError(els.assignError, 'Tell learners what to include in their response.')
    els.criterionInput.focus()
    return
  }
  if (els.dueInput.value) {
    due = asIsoUtc(els.dueInput.value)
    if (!due) {
      els.classDeadline.open = true
      els.dueInput.setAttribute('aria-invalid', 'true')
      showInlineError(els.assignError, 'Choose a valid due date or leave the date empty.')
      els.dueInput.focus()
      return
    }
  }

  const controls = [...els.assignForm.elements, els.sampleButton, els.refreshButton]
  for (const control of controls) control.disabled = true
  try {
    const assignment = await api('/api/assignments', {
      method: 'POST',
      body: { lessonId, criterion, due }
    })
    state.assignments = [assignment, ...state.assignments.filter(item => item.id !== assignment.id)]
    els.assignForm.reset()
    els.classDeadline.open = false
    els.classDeadline.querySelector('.optional').textContent = 'optional'
    state.selectedLessonId = ''
    renderLessonOptions()
    renderTeacherAssignments()
    els.teacherAssignments.querySelector('h3').focus()
    announce(`Assignment created: ${assignment.lesson.title}.`)
  } catch (error) {
    showInlineError(els.assignError, error.message)
  } finally {
    for (const control of controls) control.disabled = false
  }
}

function renderTeacherAssignments() {
  const assignments = state.assignments
  const attempts = assignments.flatMap(assignment => assignment.attempts || [])
  const waiting = attempts.filter(attempt => !attempt.feedback).length
  els.teacherSummary.textContent = assignments.length
    ? `${assignments.length} assignment${assignments.length===1?"":"s"} · ${attempts.length} received · ${waiting} waiting for review`
    : 'Assign a lesson to Alex and Sam, then open a learner tab to try it.'
  els.nextReview.hidden = !waiting
  els.teacherAssignments.replaceChildren()
  if (!assignments.length) {
    els.teacherAssignments.appendChild(emptyState(
      'How the rehearsal works',
      'Open the private Alex link from your terminal. Preview and send an answer there. Back here, choose Refresh to review it and ask for a revision.',
      true
    ))
    return
  }
  for (const assignment of assignments) {
    els.teacherAssignments.appendChild(renderTeacherAssignmentCard(assignment))
  }
}

function rosterPanel(assignment) {
  const panel = document.createElement('details')
  panel.className = 'lesson-details'
  const summary = document.createElement('summary')
  summary.textContent = 'Class progress and private dates'
  panel.append(summary)
  for (const [name, due] of Object.entries(assignment.deadlines)) {
    const attempts = assignment.attempts.filter(item => item.student === name)
    const latest = attempts.at(-1)
    const label = name[0].toUpperCase()+name.slice(1)
    const next = !latest ? 'Waiting for work' : latest.feedback ? 'Feedback returned' : 'Ready for review'
    const form = document.createElement('form')
    form.className = 'deadline-form'
    const title = document.createElement('strong')
    function updateTitle(override) {
      const deadline = Date.parse(override || assignment.due)
      const late = latest && Date.parse(latest.received) > deadline
      title.textContent = label+' · '+next+(late?' · Received late':'')
    }
    updateTitle(due)
    const field = document.createElement('label')
    field.textContent = 'Private due date for '+label
    const date = document.createElement('input')
    date.type = 'datetime-local'
    if (due) {
      const instant = new Date(due)
      date.value = new Date(+instant-instant.getTimezoneOffset()*60000).toISOString().slice(0,16)
    }
    field.append(date)
    const button = document.createElement('button')
    button.className = 'button secondary'
    button.textContent = 'Save date'
    const status = document.createElement('p')
    status.className = 'help'
    status.setAttribute('role','status')
    status.textContent = 'Leave blank to use the class deadline.'
    form.append(title, field, button, status)
    form.onsubmit = async event => {
      event.preventDefault()
      button.disabled = date.disabled = true
      try {
        const value = date.value ? new Date(date.value).toISOString() : ''
        await api('/api/deadlines', {method:'POST', body:{assignmentId:assignment.id, student:name, due:value}})
        assignment.deadlines[name] = value
        updateTitle(value)
        status.textContent = date.value ? 'Private date saved for '+label+'.' : 'Class deadline restored for '+label+'.'
      } catch (error) {
        status.textContent = error.message
      } finally {
        button.disabled = date.disabled = false
      }
    }
    panel.append(form)
  }
  return panel
}

function renderTeacherAssignmentCard(assignment) {
  const card = el('article', 'assignment-card')
  const header = el('header', 'assignment-card-header')
  const titleBox = el('div', 'assignment-card-title')
  const heading = el('h3', '', assignment.lesson.title)
  heading.tabIndex = -1
  titleBox.append(heading)
  const chip = el('span', 'state-chip')
  const attempts = Array.isArray(assignment.attempts) ? assignment.attempts : []
  const waiting = attempts.filter(attempt => !attempt.feedback).length
  if (!attempts.length) setChip(chip, 'No work received', '')
  else if (waiting) setChip(chip, `${waiting} waiting for review`, 'waiting')
  else setChip(chip, 'All received work returned', 'ready')
  header.append(titleBox, chip)

  const detailsGrid = el('dl', 'detail-grid')
  const criterionTerm = el('dt', '', 'What to include')
  const criterionValue = el('dd', '', assignment.criterion)
  const criterionCell = el('div')
  criterionCell.append(criterionTerm, criterionValue)
  const dueTerm = el('dt', '', 'Deadline')
  const dueValue = el('dd', '', dueDescription(assignment))
  const dueCell = el('div')
  dueCell.append(dueTerm, dueValue)
  detailsGrid.append(criterionCell, dueCell)

  const details = el('details', 'assignment-details')
  const summary = el('summary', '', 'Read the assigned lesson')
  const copy = el('div', 'lesson-copy')
  renderReading(copy, assignment.lesson, true)
  details.append(summary, copy)

  const list = el('div', 'attempt-list')
  if (!attempts.length) {
    list.appendChild(emptyState(
      'No work received yet',
      'Open Alex’s tab and choose Refresh. After sending an answer, refresh this page to review it.',
      true
    ))
  } else {
    const versions = versionNumbers(attempts)
    for (const attempt of attempts) {
      list.appendChild(renderTeacherAttempt(assignment, attempt, versions.get(attempt.id) || 1))
    }
  }

  card.append(header, detailsGrid, rosterPanel(assignment), details, list)
  return card
}

function versionNumbers(attempts) {
  const counts = new Map()
  const versions = new Map()
  for (const attempt of attempts) {
    const next = (counts.get(attempt.student) || 0) + 1
    counts.set(attempt.student, next)
    versions.set(attempt.id, next)
  }
  return versions
}

function workSample(assignment, attempt) {
  const work = el('pre', 'work-sample', attempt.work)
  const previous = assignment.attempts.find(item => item.id === attempt.previous)
  if (!previous) return work
  const wrapper = el('div', 'revision-pair')
  const compare = el('details', 'compare-previous')
  compare.append(el('summary', '', 'Compare with previous version'),
    el('pre', 'work-sample', previous.work), el('p', 'help', previous.feedback))
  const current = el('div', 'current-version')
  current.append(el('strong', '', 'Revised work'), work)
  wrapper.append(compare, current)
  return wrapper
}

function renderTeacherAttempt(assignment, attempt, version) {
  const card = el('article', 'attempt-card')
  const header = el('header', 'attempt-header')
  const titleBox = el('div', 'attempt-title')
  const learner = el('strong', 'student-name', actorName(attempt.student))
  const versionText = el('span', 'version-label', `Version ${version}${attempt.previous ? ' · revision' : ' · first hand-in'}`)
  titleBox.append(learner, versionText)
  const chip = el('span', 'state-chip')
  setChip(chip, attempt.feedback ? 'Returned for revision' : 'Waiting for review', attempt.feedback ? 'returned' : 'waiting')
  header.append(titleBox, chip)

  const receipt = el('p', 'receipt-line', `Received ${formatDateTime(attempt.received)} · Receipt ${shortDigest(attempt.id)}`)
  card.append(header, receipt, workSample(assignment, attempt))

  if (attempt.feedback) {
    const feedback = el('div', 'feedback-box')
    feedback.id = `returned-${attempt.id}`
    feedback.tabIndex = -1
    feedback.append(
      el('strong', '', 'Feedback returned'),
      el('p', '', attempt.feedback)
    )
    card.appendChild(feedback)
    return card
  }

  const form = el('form', 'review-form')
  form.dataset.assignmentId = assignment.id
  form.dataset.attemptId = attempt.id
  const inputId = `feedback-${attempt.id}`
  const label = el('label', '', `Feedback for ${actorName(attempt.student)}`)
  label.setAttribute('for', inputId)
  const textarea = el('textarea')
  textarea.id = inputId
  textarea.maxLength = FEEDBACK_LIMIT
  textarea.rows = 4
  textarea.required = true
  textarea.dataset.feedbackInput = attempt.id
  textarea.value = state.feedbackDrafts[attempt.id] || ''
  textarea.setAttribute('aria-describedby', `feedback-help-${attempt.id}`)
  const help = el('p', 'help', 'Return one concrete next step. Do not enter a grade, score or award.')
  help.id = `feedback-help-${attempt.id}`
  const count = el('span', 'help', `${textarea.value.length} of ${FEEDBACK_LIMIT.toLocaleString()} characters`)
  count.dataset.feedbackCount = attempt.id
  const error = el('p', 'form-error')
  error.dataset.reviewError = attempt.id
  error.hidden = true
  error.setAttribute('role', 'alert')
  const actions = el('div', 'form-actions')
  const submit = el('button', 'button primary', 'Return feedback')
  submit.type = 'submit'
  actions.appendChild(submit)
  form.append(label, textarea, help, count, error, actions)
  card.appendChild(form)
  return card
}

function onTeacherFeedbackInput(event) {
  const textarea = event.target.closest('[data-feedback-input]')
  if (!textarea) return
  const attemptId = textarea.dataset.feedbackInput
  state.feedbackDrafts[attemptId] = textarea.value
  const count = els.teacherAssignments.querySelector(`[data-feedback-count="${attemptId}"]`)
  if (count) count.textContent = `${textarea.value.length} of ${FEEDBACK_LIMIT.toLocaleString()} characters`
}

function onTeacherReviewSubmit(event) {
  const form = event.target.closest('.review-form')
  if (!form) return
  event.preventDefault()
  reviewAttempt(form)
}

async function reviewAttempt(form) {
  const assignmentId = form.dataset.assignmentId
  const attemptId = form.dataset.attemptId
  const textarea = form.querySelector('textarea')
  const errorBox = form.querySelector('[data-review-error]')
  const button = form.querySelector('button[type="submit"]')
  const feedback = textarea.value
  const problem = validateFeedback(feedback)
  clearInlineError(errorBox)
  textarea.removeAttribute('aria-invalid')
  if (problem) {
    textarea.setAttribute('aria-invalid', 'true')
    showInlineError(errorBox, problem)
    textarea.focus()
    return
  }
  button.disabled = true
  try {
    const updated = await api('/api/reviews', {
      method: 'POST',
      body: { assignmentId, attemptId, feedback }
    })
    const assignment = state.assignments.find(item => item.id === assignmentId)
    if (assignment) {
      assignment.attempts = assignment.attempts.map(attempt => attempt.id === attemptId ? updated : attempt)
    }
    delete state.feedbackDrafts[attemptId]
    renderTeacherAssignments()
    global.document.getElementById(`returned-${attemptId}`)?.focus()
    announce(`Feedback returned for ${actorName(updated.student)}.`)
  } catch (error) {
    showInlineError(errorBox, error.message)
  } finally {
    button.disabled = false
  }
}

function onAssignmentListClick(event) {
  const button = event.target.closest('[data-select-assignment]')
  if (!button) return
  state.selectedAssignmentId = button.dataset.selectAssignment
  state.editorKey = ''
  state.restoreConfirmKey = ''
  hideDiscardConfirm()
  hidePreview()
  renderAssignmentList()
  renderLearnerWorkspace()
  els.workspaceHeading.focus()
}

function currentLearnerContext() {
  const assignment = selectedAssignment()
  if (!assignment) return null
  const chain = chainState(assignment)
  const outbox = findOutboxForAssignment(assignment.id)
  return {
    assignment,
    chain,
    outbox,
    key: draftKey(state.classroomId, state.actor, assignment.id, chain.previous)
  }
}

function statusForLearner(assignment) {
  const chain = chainState(assignment)
  const outbox = findOutboxForAssignment(assignment.id)
  if (outbox) {
    if (outbox.state === 'blocked') return { text: 'Needs attention', tone: 'error' }
    if (state.roleExpired) return { text: 'Retries paused', tone: 'error' }
    return { text: 'Waiting for a receipt', tone: 'waiting' }
  }
  if (chain.phase === 'waiting-review') return { text: 'Received by teacher', tone: 'ready' }
  const draft = readDraft(draftKey(state.classroomId, state.actor, assignment.id, chain.previous))
  if (draft?.unsaved) return { text: 'Unsaved', tone: 'error' }
  if (draft && draft.work !== chain.base) return { text: 'Saved here', tone: 'waiting' }
  return chain.phase === 'first'
    ? { text: 'Not started', tone: '' }
    : { text: 'Feedback ready', tone: 'returned' }
}

function renderAssignmentList() {
  els.assignmentNav.hidden = state.assignments.length < 2
  els.assignmentList.replaceChildren()
  if (els.assignmentNav.hidden) return
  els.learnerSummary.textContent = `${state.assignments.length} assignments`
  const counts = new Map()
  for (const { lesson } of state.assignments) counts.set(lesson.id, (counts.get(lesson.id) || 0) + 1)
  for (const assignment of state.assignments) {
    const status = statusForLearner(assignment)
    const button = el('button', 'assignment-choice')
    button.type = 'button'
    button.dataset.selectAssignment = assignment.id
    button.setAttribute('aria-current', assignment.id === state.selectedAssignmentId ? 'true' : 'false')
    const title = el('span', 'assignment-choice-title', assignment.lesson.title)
    const meta = el('span', 'assignment-choice-meta', dueDescription(assignment))
    const chip = el('span', 'state-chip')
    setChip(chip, status.text, status.tone)
    button.append(title)
    if (counts.get(assignment.lesson.id) > 1) {
      button.append(el('span', 'help', assignment.criterion))
    }
    button.append(meta, chip)
    els.assignmentList.appendChild(button)
  }
}

function renderLearnerWorkspace() {
  const context = currentLearnerContext()
  if (!context) {
    els.workspaceEmpty.hidden = false
    els.workspaceContent.hidden = true
    return
  }
  const { assignment, chain, outbox } = context
  els.workspaceEmpty.hidden = true
  els.workspaceContent.hidden = false
  els.workspaceHeading.textContent = assignment.lesson.title
  els.workspaceMeta.textContent = `${dueDescription(assignment)}`
  els.criterionText.textContent = assignment.criterion
  renderLessonText(els.lessonTask, classroomQuestion(assignment.lesson), 'No task text is pinned to this assignment.')
  renderReading(els.lessonBody, assignment.lesson, false)
  renderOutboxPanel(context)
  els.writer.hidden = Boolean(outbox)
  if (!outbox) renderWriter(context)
  renderHistory(assignment)
}

function renderOutboxPanel(context) {
  const { outbox } = context
  if (!outbox) {
    els.outboxPanel.hidden = true
    els.outboxWork.textContent = ''
    state.activeOutboxKey = ''
    return
  }
  state.activeOutboxKey = outbox.key
  els.outboxPanel.hidden = false
  const sending = outbox.state === 'sending'
  const blocked = outbox.state === 'blocked'
  els.outboxHeading.textContent = blocked ? 'Hand-in needs attention' : 'Waiting for a receipt'
  if (blocked) {
    els.outboxMessage.textContent = `The server declined this hand-in. ${outbox.lastError} Restore it to a draft or refresh before retrying.`
  } else if (state.roleExpired) {
    els.outboxHeading.textContent = 'Role link expired'
    els.outboxMessage.textContent = PAUSED_WARNING
  } else if (sending) {
    els.outboxMessage.textContent = 'Saved in this browser. Sending your response…'
  } else {
    els.outboxMessage.textContent = 'Saved in this browser. Your teacher may already have this response. Keep this tab open and we’ll retry the same copy automatically.'
  }
  els.outboxWork.textContent = outbox.work
  els.retryOutboxButton.disabled = state.flushing || state.roleExpired
  els.restoreOutboxButton.disabled = state.flushing
  els.restoreOutboxButton.textContent = state.restoreConfirmKey === outbox.key
    ? 'Overwrite draft and restore'
    : 'Restore to draft'
}

function renderWriter(context) {
  const { assignment, chain, key } = context
  const canEdit = chain.canSubmit
  const storedDraft = canEdit ? readDraft(key) : null
  const editing = state.editorKey === key && global.document.activeElement === els.answerInput
  const value = canEdit && editing ? els.answerInput.value : storedDraft?.work ?? chain.base

  if (state.editorKey !== key) {
    state.editorKey = key
    state.editorBase = chain.base
  }
  els.answerInput.value = value
  els.answerInput.disabled = !canEdit
  els.answerInput.placeholder = chain.canSubmit ? 'Write your response' : 'Revision opens after feedback'
  els.answerInput.removeAttribute('aria-invalid')

  if (chain.phase === 'first') {
    els.writerHelp.textContent = 'This draft stays in your browser until you send it.'
  } else if (chain.phase === 'revision') {
    els.writerHelp.replaceChildren(el('strong', '', 'Feedback from your teacher'), el('span', '', chain.latest.feedback))
  } else {
    els.writerHelp.textContent = 'The latest version is with the teacher. Revision opens after feedback is returned.'
  }

  clearInlineError(els.workError)
  if (storedDraft?.unsaved) {
    els.draftStatus.textContent = 'Latest changes not saved.'
    els.workError.textContent = UNSAVED_WARNING
    els.workError.hidden = false
  } else if (!chain.canSubmit) {
    els.draftStatus.textContent = 'The received work is read-only while the teacher reviews it.'
  } else if (storedDraft && storedDraft.work !== chain.base) {
    els.draftStatus.textContent = `Saved here at ${formatDateTime(storedDraft.savedAt)}.`
  } else {
    els.draftStatus.textContent = 'Drafts are saved on this device.'
  }
  els.characterCount.textContent = `${els.answerInput.value.length.toLocaleString()} of ${WORK_LIMIT.toLocaleString()} characters`

  const status = statusForLearner(assignment)
  setChip(els.workState, status.text, status.tone)
  els.previewButton.disabled = !canEdit
  els.discardDraftButton.disabled = !canEdit || !storedDraft
  if (!canEdit || !storedDraft || state.discardConfirmKey !== key) hideDiscardConfirm()
}

function renderHistory(assignment) {
  els.historyList.replaceChildren()
  const attempts = Array.isArray(assignment.attempts) ? assignment.attempts : []
  if (!attempts.length) {
    els.historyList.appendChild(emptyState(
      'No receipt yet',
      'Your response will appear here when the classroom confirms delivery.',
      true
    ))
    return
  }
  attempts.forEach((attempt, index) => {
    const item = el('article', 'history-item')
    const header = el('header', 'history-item-header')
    const titleBox = el('div', 'history-item-title')
    titleBox.append(
      el('strong', '', `Version ${index + 1}`),
      el('span', 'revision-note', attempt.previous ? `Revision linked to receipt ${shortDigest(attempt.previous)}` : 'First hand-in')
    )
    const chip = el('span', 'state-chip')
    setChip(chip, attempt.feedback ? 'Returned for revision' : 'Received by teacher', attempt.feedback ? 'returned' : 'ready')
    header.append(titleBox, chip)
    const receipt = el('p', 'receipt-line', `Received ${formatDateTime(attempt.received)} · Receipt ${shortDigest(attempt.id)}`)
    receipt.id = `receipt-${attempt.id}`
    receipt.tabIndex = -1
    item.append(header, receipt, workSample(assignment, attempt))
    if (attempt.feedback) {
      const feedback = el('div', 'feedback-box')
      feedback.append(
        el('strong', '', 'Feedback returned'),
        el('p', '', attempt.feedback)
      )
      item.appendChild(feedback)
    }
    els.historyList.appendChild(item)
  })
}

function onDraftInput() {
  const context = currentLearnerContext()
  if (!context || !context.chain.canSubmit || context.outbox) return
  const work = els.answerInput.value
  state.editorKey = context.key
  state.editorBase = context.chain.base
  clearInlineError(els.workError)
  els.answerInput.removeAttribute('aria-invalid')
  if (work === context.chain.base) {
    clearDraft(context.key)
    els.draftStatus.textContent = 'Back to the starting text.'
  } else {
    try {
      writeDraft(context.key, work)
      els.draftStatus.textContent = `Saved here at ${formatDateTime(new Date().toISOString())}.`
    } catch {
      state.unsavedDrafts.set(context.key, work)
      els.draftStatus.textContent = 'Latest changes not saved.'
      showInlineError(els.workError, UNSAVED_WARNING)
    }
  }
  const status = statusForLearner(context.assignment)
  setChip(els.workState, status.text, status.tone)
  els.discardDraftButton.disabled = !readDraft(context.key)
  els.characterCount.textContent = `${work.length.toLocaleString()} of ${WORK_LIMIT.toLocaleString()} characters`
  if (!els.previewPanel.hidden) {
    hidePreview()
    announce('Preview closed because the work changed. Review the hand-in again before sending.')
  }
  renderAssignmentList()
}

function showDiscardConfirm() {
  const context = currentLearnerContext()
  if (!context) return
  state.discardConfirmKey = context.key
  els.discardConfirm.hidden = false
  els.confirmDiscardButton.focus()
}

function hideDiscardConfirm() {
  state.discardConfirmKey = ''
  if (els.discardConfirm) els.discardConfirm.hidden = true
}

function discardDraft() {
  const context = currentLearnerContext()
  if (!context || !context.chain.canSubmit) return
  clearDraft(context.key)
  state.editorKey = ''
  hideDiscardConfirm()
  renderAssignmentList()
  renderLearnerWorkspace()
  els.answerInput.focus()
  announce('Local draft discarded. Received work was not changed.')
}

function showPreview() {
  const context = currentLearnerContext()
  clearInlineError(els.workError)
  if (!context || !context.chain.canSubmit || context.outbox) return
  const work = els.answerInput.value
  const problem = validateWork(work, context.assignment.lesson.starter || '')
  if (problem) {
    els.answerInput.setAttribute('aria-invalid', 'true')
    showInlineError(els.workError, problem)
    els.answerInput.focus()
    return
  }
  try {
    writeDraft(context.key, work)
  } catch {
    showInlineError(els.workError, 'Browser storage is unavailable, so this hand-in cannot be protected before sending.')
    els.answerInput.focus()
    return
  }
  renderWriter(context)
  renderAssignmentList()
  state.preview = {
    assignmentId: context.assignment.id,
    previous: context.chain.previous,
    work
  }
  els.previewAssignment.textContent = context.assignment.lesson.title
  els.previewRevision.textContent = context.chain.previous
    ? `Revision linked to receipt ${shortDigest(context.chain.previous)}`
    : 'First hand-in'
  els.previewCriterion.textContent = context.assignment.criterion
  els.previewWork.textContent = work
  clearInlineError(els.previewError)
  els.previewPanel.hidden = false
  els.previewPanel.tabIndex = -1
  els.previewPanel.focus()
  announce('Preview ready. Check the exact text before sending.')
}

function hidePreview() {
  state.preview = null
  if (els.previewPanel) els.previewPanel.hidden = true
}

async function sendPreview() {
  if (!state.preview) return
  clearInlineError(els.previewError)
  const context = currentLearnerContext()
  if (!context || context.assignment.id !== state.preview.assignmentId || context.chain.previous !== state.preview.previous) {
    showInlineError(els.previewError, 'The assignment state changed. Refresh and review the hand-in again.')
    return
  }
  if (state.roleExpired) {
    showInlineError(els.previewError, 'Reopen your current role link before sending. Your draft is saved in this browser.')
    return
  }
  els.sendButton.disabled = true
  try {
    createOutboxRecord(state.preview)
  } catch {
    els.sendButton.disabled = false
    showInlineError(els.previewError, 'Allow browser storage so you can retry safely if your connection drops.')
    return
  }
  state.editorKey = ''
  hidePreview()
  renderAssignmentList()
  renderLearnerWorkspace()
  els.outboxPanel.focus()
  announce('Saved here. Waiting for a receipt.')
  await flushOutbox()
  els.sendButton.disabled = false
}

function readDraft(key) {
  // A background retry may rerender another assignment while storage is full.
  // Keep the newest edit for this tab, scoped like the persistent draft.
  if (state.unsavedDrafts.has(key)) return { work: state.unsavedDrafts.get(key), unsaved: true }
  try {
    const raw = global.localStorage.getItem(key)
    if (!raw) return null
    const parsed = JSON.parse(raw)
    if (parsed && parsed.version === 1 && typeof parsed.work === 'string') {
      return { work: parsed.work, savedAt: typeof parsed.savedAt === 'string' ? parsed.savedAt : '' }
    }
  } catch {
    return null
  }
  return null
}

function writeDraft(key, work) {
  global.localStorage.setItem(key, JSON.stringify({
    version: 1,
    work,
    savedAt: new Date().toISOString()
  }))
  state.unsavedDrafts.delete(key)
}

function clearDraft(key) {
  state.unsavedDrafts.delete(key)
  try {
    global.localStorage.removeItem(key)
  } catch {
    // Storage cleanup is best-effort; the next write reports any real failure.
  }
}

function createOutboxRecord(payload) {
  const attemptId = uuid()
  const record = {
    version: 1,
    classroomId: state.classroomId,
    actor: state.actor,
    assignmentId: payload.assignmentId,
    previous: payload.previous,
    attemptId,
    work: payload.work,
    queuedAt: new Date().toISOString(),
    tries: 0,
    state: 'queued',
    lastError: ''
  }
  record.key = outboxKey(record.classroomId, record.actor, record.assignmentId, record.previous, record.attemptId)
  global.localStorage.setItem(record.key, JSON.stringify(record))
  return record
}

function validateOutboxRecord(key, parsed) {
  if (!parsed || parsed.version !== 1) return null
  const strings = ['classroomId', 'actor', 'assignmentId', 'attemptId', 'work', 'queuedAt', 'state']
  if (!strings.every(field => typeof parsed[field] === 'string')) return null
  if (typeof parsed.previous !== 'string') return null
  if (!isUuid(parsed.assignmentId) || !isUuid(parsed.attemptId)) return null
  if (parsed.previous && !isUuid(parsed.previous)) return null
  if (!parsed.work.trim() || parsed.work.length > WORK_LIMIT) return null
  const expected = outboxKey(parsed.classroomId, parsed.actor, parsed.assignmentId, parsed.previous, parsed.attemptId)
  if (key !== expected) return null
  return { ...parsed, key }
}

function readOutboxRecords() {
  if (!state.classroomId || !state.actor) return []
  const prefix = `${OUTBOX_PREFIX}${state.classroomId}.${state.actor}.`
  const records = []
  try {
    for (let index = 0; index < global.localStorage.length; index += 1) {
      const key = global.localStorage.key(index)
      if (!key || !key.startsWith(prefix)) continue
      try {
        const record = validateOutboxRecord(key, JSON.parse(global.localStorage.getItem(key)))
        if (record) records.push(record)
      } catch {
        // Malformed local entries are ignored rather than shown as classroom work.
      }
    }
  } catch {
    return []
  }
  records.sort((left, right) => left.queuedAt.localeCompare(right.queuedAt))
  return records
}

function writeOutboxRecord(record) {
  global.localStorage.setItem(record.key, JSON.stringify(record))
}

function removeOutboxRecord(record) {
  try {
    global.localStorage.removeItem(record.key)
  } catch {
    // A later successful retry can still remove the entry.
  }
}

function findOutboxForAssignment(assignmentId) {
  const records = readOutboxRecords().filter(record => record.assignmentId === assignmentId)
  return records.find(record => record.state !== 'blocked') || records[0] || null
}

function isTransientError(error) {
  return error.status === 0 || error.status === 408 || error.status === 429 || error.status >= 500
}

function matchesReceipt(record, attempt) {
  return attempt?.id === record.attemptId && attempt.student === record.actor &&
    attempt.previous === record.previous && attempt.work === record.work &&
    typeof attempt.received === 'string' && Number.isFinite(Date.parse(attempt.received))
}

async function flushOutbox() {
  if (state.flushing || state.roleExpired || !state.classroomId || !state.actor) return
  if (state.loading) {
    scheduleOutboxRetry()
    return
  }
  const records = readOutboxRecords().filter(record => record.state !== 'blocked')
  if (!records.length) {
    updateConnectionFromOutbox()
    return
  }
  const focused = els.outboxPanel.contains(global.document.activeElement) && activeOutbox()
  state.flushing = true
  els.refreshButton.disabled = true
  try {
    setConnection('Sending waiting hand-in…', 'waiting')
    for (const record of records) {
      if (state.roleExpired) break
      try {
        await sendOutboxRecord(record)
      } catch (error) {
        showGlobalError(error.message || 'Could not save your response here.')
      }
    }
  } finally {
    state.flushing = false
    els.refreshButton.disabled = state.roleExpired
    updateConnectionFromOutbox()
    scheduleOutboxRetry()
    if (state.actor !== 'teacher') {
      renderAssignmentList()
      renderLearnerWorkspace()
      if (focused && state.selectedAssignmentId === focused.assignmentId &&
          global.document.activeElement === global.document.body) {
        if (!els.outboxPanel.hidden) els.outboxPanel.focus()
        else global.document.getElementById(`receipt-${focused.attemptId}`)?.focus()
      }
    }
  }
}

async function sendOutboxRecord(record) {
  const current = {
    ...record,
    state: 'sending',
    tries: (record.tries || 0) + 1,
    lastError: ''
  }
  writeOutboxRecord(current)
  if (state.actor !== 'teacher') {
    renderAssignmentList()
    renderLearnerWorkspace()
  }
  try {
    const attempt = await api('/api/attempts', {
      method: 'POST',
      body: {
        assignmentId: current.assignmentId,
        attemptId: current.attemptId,
        work: current.work,
        previous: current.previous
      }
    })
    if (!matchesReceipt(current, attempt)) {
      const failure = new Error('The reply did not confirm this hand-in.')
      failure.status = 0
      throw failure
    }
    // Keep the receipt even if the subsequent refresh loses its connection.
    const assignment = state.assignments.find(item => item.id === current.assignmentId)
    if (assignment && !assignment.attempts.some(item => item.id === attempt.id)) {
      assignment.attempts.push(attempt)
    }
    removeOutboxRecord(current)
    clearMatchingDraft(current)
    announce('Receipt confirmed by the teacher’s local classroom.')
    await refreshState({ quiet: true })
    return true
  } catch (error) {
    current.lastError = error.message
    if (error.status === 401 || error.status === 403) {
      // The saved copy belongs to the role, but only this tab's link expired.
      state.roleExpired = true
      current.state = 'queued'
      showGlobalError(PAUSED_WARNING)
    } else if (isTransientError(error)) {
      current.state = 'queued'
      setConnection('Will retry sending', 'waiting')
    } else {
      current.state = 'blocked'
      showGlobalError(`The hand-in needs attention: ${error.message}`)
    }
    writeOutboxRecord(current)
    if (state.actor !== 'teacher') {
      renderAssignmentList()
      renderLearnerWorkspace()
    }
    return false
  }
}

function clearMatchingDraft(record) {
  const key = draftKey(record.classroomId, record.actor, record.assignmentId, record.previous)
  const draft = readDraft(key)
  if (draft && draft.work === record.work) clearDraft(key)
}

function scheduleOutboxRetry() {
  if (state.retryTimer) global.clearTimeout(state.retryTimer)
  if (state.roleExpired) return
  const waiting = readOutboxRecords().some(record => record.state === 'queued' || record.state === 'sending')
  if (!waiting) return
  state.retryTimer = global.setTimeout(() => flushOutbox(), RETRY_DELAY)
}

function activeOutbox() {
  if (!state.activeOutboxKey) return null
  return readOutboxRecords().find(record => record.key === state.activeOutboxKey) || null
}

function retryActiveOutbox() {
  if (state.roleExpired || state.flushing) return
  const record = activeOutbox()
  if (!record) return
  try {
    writeOutboxRecord({ ...record, state: 'queued', lastError: '' })
  } catch {
    showGlobalError('Browser storage is unavailable, so the retry state could not be saved.')
    return
  }
  els.outboxPanel.focus()
  flushOutbox()
}

function restoreActiveOutbox() {
  if (state.flushing) return
  const record = activeOutbox()
  if (!record) return
  const key = draftKey(record.classroomId, record.actor, record.assignmentId, record.previous)
  const existing = readDraft(key)
  if (existing && existing.work !== record.work && state.restoreConfirmKey !== record.key) {
    state.restoreConfirmKey = record.key
    renderOutboxPanel({ outbox: record })
    els.outboxMessage.textContent = 'A different local draft already exists for this revision. Choose overwrite only if you have copied anything you still need.'
    els.restoreOutboxButton.focus()
    return
  }
  try {
    writeDraft(key, record.work)
  } catch {
    showGlobalError('Browser storage is unavailable, so the outbox copy could not be restored as a draft.')
    return
  }
  removeOutboxRecord(record)
  state.restoreConfirmKey = ''
  state.editorKey = ''
  updateConnectionFromOutbox()
  renderAssignmentList()
  renderLearnerWorkspace()
  els.answerInput.focus()
  els.draftStatus.textContent = 'Retries stopped. Refresh before sending again to see if your teacher already received this response.'
  announce(els.draftStatus.textContent)
}

const exported = {
  actorName,
  asIsoUtc,
  chainState,
  draftKey,
  dueDescription,
  isTransientError,
  isUuid,
  latestAttempt,
  lessonMatches,
  outboxKey,
  shortDigest,
  uuid,
  validateFeedback,
  validateWork,
  versionNumbers
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = exported
}

if (typeof global.document !== 'undefined') {
  global.document.addEventListener('DOMContentLoaded', boot)
}

})(typeof window !== 'undefined' ? window : globalThis)
