const languages = [
  ['python', 'Python'],
  ['javascript', 'JavaScript'],
  ['typescript', 'TypeScript'],
  ['rust', 'Rust'],
  ['go', 'Go'],
  ['cpp', 'C++'],
  ['c', 'C'],
]

const starters = Object.freeze({
  python: 'def main():\n    print("Hello from Python")\n\nif __name__ == "__main__":\n    main()\n',
  javascript: "console.log('Hello from JavaScript')\n",
  typescript: "const message: string = 'Hello from TypeScript'\nconsole.log(message)\n",
  rust: 'fn main() {\n    println!("Hello from Rust");\n}\n',
  go: 'package main\n\nimport "fmt"\n\nfunc main() {\n\tfmt.Println("Hello from Go")\n}\n',
  cpp: '#include <iostream>\n\nint main() {\n    std::cout << "Hello from C++\\n";\n    return 0;\n}\n',
  c: '#include <stdio.h>\n\nint main(void) {\n    puts("Hello from C");\n    return 0;\n}\n',
})

const maxSourceBytes = 64 * 1024
const encoder = new TextEncoder()
let main = document.getElementById('main')
let generation = 0
const state = {
  authenticated: false,
  offline: !navigator.onLine,
  active: null,
  assessment: null,
  assessmentAvailable: true,
  prior: null,
  verified: false,
  sessionExpired: false,
  statusChecking: false,
  statusKnown: false,
}
let els = {}
let resetArmed = false

function problem(kind, message) {
  const error = Error(message)
  error.kind = kind
  return error
}

function clip(value, limit = 100000) {
  if (value.length <= limit) return value
  return value.slice(0, limit) + '\n… Output truncated in this browser view.'
}

async function post(path, body, signal) {
  if (!navigator.onLine)
    throw problem('offline', 'You are offline. Run and assessment requests need a connection.')
  const controller = new AbortController()
  const forward = () => controller.abort()
  signal?.addEventListener('abort', forward, { once: true })
  const timer = setTimeout(() => controller.abort(), 45000)
  try {
    let response
    try {
      response = await fetch(path, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        credentials: 'same-origin',
        cache: 'no-store',
        body: JSON.stringify(body ?? {}),
        signal: controller.signal,
      })
    } catch {
      if (signal?.aborted) throw problem('cancelled', 'Request cancelled.')
      if (controller.signal.aborted)
        throw problem('timeout', 'The lab service did not answer in time. Try again.')
      throw problem(
        'network',
        navigator.onLine
          ? 'Could not reach the lab service. Check the service and try again.'
          : 'You are offline. Run and assessment requests need a connection.',
      )
    }
    if (response.status === 401 || response.status === 403)
      throw problem('auth', 'Your session expired. Sign in again to use the cloud lab.')
    if (!response.ok) {
      let message = 'The lab service returned HTTP ' + response.status + '. Try again.'
      try {
        const errorBody = await response.json()
        if (typeof errorBody?.error === 'string' && errorBody.error.length <= 300) message = errorBody.error
      } catch {}
      const failure = problem('http', message)
      failure.status = response.status
      throw failure
    }
    let data
    try {
      data = await response.json()
    } catch {
      throw problem('bad-response', 'The lab service returned an unreadable response.')
    }
    if (!data || typeof data !== 'object' || Array.isArray(data))
      throw problem('bad-response', 'The lab service returned an unexpected response.')
    return data
  } finally {
    clearTimeout(timer)
    signal?.removeEventListener('abort', forward)
  }
}

function build() {
  main.innerHTML = `
    <div class="lab-head">
      <div class="lab-title">
        <h1>Cloud lab</h1>
        <p>Run small programs through the isolated runner, then choose a server-issued assessment when you are ready. Runs are for feedback; only the assessment service can grant verified credit.</p>
      </div>
      <div class="lab-connection" role="status">
        <span class="connection-dot" aria-hidden="true"></span>
        <span id="connection-text">Checking session…</span>
      </div>
    </div>
    <div class="lab-banner warning" id="offline-banner" hidden>You are offline. Run and assessment requests need a connection.</div>
    <div class="lab-banner error" id="lab-banner" hidden role="alert"></div>
    <div class="lab-banner error" id="auth-banner" hidden>
      <span>Your session expired. Sign in again to use the cloud lab.</span>
      <a class="btn" href="/?signin=1&amp;next=%2Flab">Sign in</a>
    </div>
    <div class="lab-grid">
      <section class="editor-panel" aria-labelledby="editor-title">
        <div class="editor-bar">
          <div>
            <h2 id="editor-title">Sandbox editor</h2>
            <p id="editor-note">Runs execute on the isolated service and do not grant credit.</p>
          </div>
          <label class="language-label" for="language">
            <span>Language</span>
            <select class="picker" id="language" disabled>
              ${languages.map(([id, label]) => `<option value="${id}">${label}</option>`).join('')}
            </select>
          </label>
        </div>
        <div class="editor-frame">
          <pre id="line-numbers" aria-hidden="true">1</pre>
          <textarea id="source" aria-label="Source code" aria-describedby="editor-note byte-count" autocomplete="off" autocapitalize="off" autocorrect="off" spellcheck="false" wrap="off" disabled></textarea>
        </div>
        <div class="editor-footer">
          <span id="byte-count">0 B / 64 KiB</span>
          <div class="editor-actions">
            <button class="btn" id="reset" type="button" disabled>Reset starter</button>
            <button class="btn" id="cancel" type="button" hidden>Cancel request</button>
            <button class="btn btn-primary" id="run" type="button" title="Run code (Ctrl or Command+Enter)" disabled>Run code</button>
          </div>
        </div>
      </section>
      <div class="lab-side">
        <section class="lab-card assessment" aria-labelledby="assessment-title">
          <div class="card-head">
            <div>
              <h2 id="assessment-title">Verified assessment</h2>
              <p>Hidden tests run on the server.</p>
            </div>
            <span class="verified-badge" id="verified-badge" hidden>Server-verified</span>
          </div>
          <p class="assessment-status" id="assessment-status" role="status">Checking assessment status…</p>
          <div class="assessment-prompt" id="prompt" hidden></div>
          <div class="assessment-actions">
            <button class="btn btn-primary" id="start" type="button" disabled>Start assessment</button>
            <button class="btn" id="retry-status" type="button" hidden>Retry status</button>
            <button class="btn btn-primary" id="submit" type="button" hidden>Submit for verification</button>
            <button class="btn" id="leave" type="button" hidden>Return to sandbox</button>
          </div>
          <div class="feedback" id="feedback" aria-live="polite"></div>
        </section>
        <section class="lab-card output-card" aria-labelledby="output-title">
          <div class="card-head">
            <div>
              <h2 id="output-title">Run output</h2>
              <p>Output from the most recent isolated run.</p>
            </div>
            <button class="btn small" id="clear" type="button" disabled>Clear</button>
          </div>
          <div class="exit-line">Exit code <output id="exit-code">—</output></div>
          <h3>Standard output</h3>
          <pre class="terminal empty" id="stdout">No output yet.</pre>
          <h3>Standard error</h3>
          <pre class="terminal empty" id="stderr">No errors reported.</pre>
        </section>
      </div>
    </div>`
  const id = (name) => document.getElementById(name)
  els = {
    authBanner: id('auth-banner'),
    assessmentStatus: id('assessment-status'),
    banner: id('lab-banner'),
    byteCount: id('byte-count'),
    cancel: id('cancel'),
    clear: id('clear'),
    connection: id('connection-text'),
    editorNote: id('editor-note'),
    editorTitle: id('editor-title'),
    exitCode: id('exit-code'),
    feedback: id('feedback'),
    language: id('language'),
    leave: id('leave'),
    lineNumbers: id('line-numbers'),
    offlineBanner: id('offline-banner'),
    prompt: id('prompt'),
    reset: id('reset'),
    retryStatus: id('retry-status'),
    run: id('run'),
    source: id('source'),
    start: id('start'),
    stderr: id('stderr'),
    stdout: id('stdout'),
    submit: id('submit'),
    verifiedBadge: id('verified-badge'),
  }
  els.source.value = starters.python
  els.language.addEventListener('change', changeLanguage)
  els.source.addEventListener('input', updateEditor)
  els.source.addEventListener('scroll', syncLines)
  els.source.addEventListener('keydown', editorKeys)
  els.run.addEventListener('click', runSource)
  els.clear.addEventListener('click', clearOutput)
  els.reset.addEventListener('click', resetSource)
  els.cancel.addEventListener('click', () => state.active?.controller.abort())
  els.start.addEventListener('click', startAssessment)
  els.retryStatus.addEventListener('click', () => refreshStatus().catch((error) => {
    if (error?.kind === 'auth') showAuthExpired()
  }))
  els.submit.addEventListener('click', submitAssessment)
  els.leave.addEventListener('click', leaveAssessment)
  updateEditor()
}

function editorKeys(event) {
  if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
    event.preventDefault()
    if (!els.run.disabled) runSource()
  }
}

function syncLines() {
  els.lineNumbers.scrollTop = els.source.scrollTop
}

function byteCount() {
  return encoder.encode(els.source.value).length
}

function updateEditor() {
  resetArmed = false
  els.reset.textContent = 'Reset starter'
  const lines = els.source.value.split('\n').length
  let numbers = ''
  for (let i = 1; i <= lines; i++) numbers += (i === 1 ? '' : '\n') + i
  els.lineNumbers.textContent = numbers
  const bytes = byteCount()
  const over = bytes > maxSourceBytes
  els.byteCount.textContent = formatBytes(bytes) + ' / 64 KiB' + (over ? ' — over limit' : '')
  els.byteCount.classList.toggle('over-limit', over)
  syncLines()
  refreshControls()
}

function formatBytes(bytes) {
  if (bytes < 1024) return bytes + ' B'
  return (bytes / 1024).toFixed(bytes < 10240 ? 1 : 0) + ' KiB'
}

function sourceWithinLimit() {
  return byteCount() <= maxSourceBytes
}

function refreshControls() {
  const ready = state.authenticated && !state.offline
  const busy = !!state.active
  els.language.disabled = !state.authenticated || !!state.assessment
  els.source.disabled = !state.authenticated
  els.run.disabled = !ready || busy || !sourceWithinLimit()
  els.reset.disabled = !state.authenticated || busy
  els.clear.disabled = false
  els.cancel.hidden = !busy
  const openAssessment = state.assessment && !state.assessment.used
  els.start.disabled =
    !ready || busy || !!openAssessment || state.verified || !state.assessmentAvailable || !state.statusKnown
  els.retryStatus.disabled = !ready || busy || state.statusChecking
  els.submit.disabled = !ready || busy || !openAssessment || !sourceWithinLimit()
  els.leave.disabled = busy
  updateAssessmentCopy()
}

function updateAssessmentCopy() {
  const active = !!state.assessment
  els.editorTitle.textContent = active ? 'Assessment solution' : 'Sandbox editor'
  els.editorNote.textContent = active
    ? state.assessment.used
      ? 'This submitted source remains for review. Start a new assessment or return to the sandbox.'
      : 'Submit sends the exact source in this editor to hidden server tests.'
    : 'Runs execute on the isolated service and do not grant credit.'
  const used = !!state.assessment?.used
  els.verifiedBadge.hidden = !state.verified
  els.start.hidden = (active && !used) || state.verified || !state.assessmentAvailable
  els.start.textContent = used ? 'Start new assessment' : 'Start assessment'
  els.retryStatus.hidden = state.assessmentAvailable
  els.submit.hidden = !active || used || state.verified
  els.leave.hidden = !active
  if (!state.statusKnown) {
    els.assessmentStatus.textContent = 'Checking assessment status…'
  } else if (!state.assessmentAvailable) {
    els.assessmentStatus.textContent = 'Assessment service unavailable. Sandbox runs may still work.'
  } else if (state.verified) {
    els.assessmentStatus.textContent = 'The server reports verified credit for this account.'
  } else if (used) {
    els.assessmentStatus.textContent = 'This assessment attempt is finished. Start a new assessment to try again, or return to the sandbox.'
  } else if (active) {
    els.assessmentStatus.textContent = 'Assessment open. Submit only when you are ready; the server decides the result.'
  } else {
    els.assessmentStatus.textContent = 'Start one server-issued assessment. Hidden tests decide whether credit is verified.'
  }
}

function changeLanguage() {
  const previous = starters[els.source.dataset.language || 'python']
  const next = els.language.value
  if (!Object.hasOwn(starters, next)) {
    els.language.value = 'python'
    return
  }
  if (!els.source.value || els.source.value === previous) els.source.value = starters[next]
  els.source.dataset.language = next
  updateEditor()
}

function resetSource() {
  const starter = state.assessment?.starter ?? starters[els.language.value]
  if (els.source.value && els.source.value !== starter && !resetArmed) {
    resetArmed = true
    els.reset.textContent = 'Confirm reset'
    setTimeout(() => {
      if (resetArmed) {
        resetArmed = false
        els.reset.textContent = 'Reset starter'
      }
    }, 3000)
    return
  }
  els.source.value = starter
  resetArmed = false
  updateEditor()
}

function setBanner(message) {
  els.banner.hidden = !message
  els.banner.textContent = message || ''
}

function clearOutput() {
  els.exitCode.textContent = '—'
  els.stdout.textContent = 'No output yet.'
  els.stderr.textContent = 'No errors reported.'
  els.stdout.classList.add('empty')
  els.stderr.classList.add('empty')
  els.stderr.classList.remove('has-errors')
}

async function action(kind, work) {
  if (state.active) return
  const mounted = generation
  const controller = new AbortController()
  state.active = { kind, controller }
  refreshControls()
  try {
    await work(controller.signal)
  } catch (error) {
    if (mounted === generation) handleActionError(error)
  } finally {
    if (mounted === generation) {
      state.active = null
      refreshControls()
    }
  }
}

function handleActionError(error) {
  const kind = state.active?.kind
  if (error?.kind === 'cancelled') {
    const message = 'Request cancelled. No result was recorded by this page.'
    if (kind === 'run') showRunError(message)
    if (kind === 'start') els.feedback.textContent = 'Assessment start cancelled.'
    if (kind === 'submit') els.feedback.textContent = 'Submission cancelled. Treat the attempt as unverified.'
    setBanner(message)
    return
  }
  if (error?.kind === 'auth') {
    if (kind === 'run') showRunError(error.message)
    if (kind === 'start') els.feedback.textContent = 'Assessment was not started.'
    if (kind === 'submit') els.feedback.textContent = 'Submission failed. Treat the attempt as unverified.'
    showAuthExpired()
    return
  }
  const message = error?.message || 'The lab request failed. Try again.'
  if (kind === 'run') showRunError(message)
  if (kind === 'start') els.feedback.textContent = 'Assessment was not started. ' + message
  if (kind === 'submit')
    els.feedback.textContent = 'Submission failed. Treat the attempt as unverified. ' + message
  setBanner(message)
}

function showRunError(message) {
  els.exitCode.textContent = '—'
  els.stdout.textContent = '(empty)'
  els.stderr.textContent = message
  els.stdout.classList.add('empty')
  els.stderr.classList.remove('empty')
  els.stderr.classList.add('has-errors')
}

async function runSource() {
  if (!sourceWithinLimit()) {
    setBanner('Source is over the 64 KiB editor limit. Shorten it before running.')
    return
  }
  setBanner('')
  els.exitCode.textContent = '…'
  els.stdout.textContent = 'Running…'
  els.stderr.textContent = ''
  els.stdout.classList.remove('empty')
  els.stderr.classList.add('empty')
  els.stderr.classList.remove('has-errors')
  const request = { language: els.language.value, source: els.source.value }
  await action('run', async (signal) => {
    const data = await post('/api/run', request, signal)
    if (
      typeof data.stdout !== 'string' ||
      typeof data.stderr !== 'string' ||
      typeof data.exitCode !== 'number' ||
      !Number.isInteger(data.exitCode)
    )
      throw problem('bad-response', 'The runner returned an unexpected response.')
    els.exitCode.textContent = String(data.exitCode)
    els.stdout.textContent = data.stdout ? clip(data.stdout) : '(empty)'
    els.stderr.textContent = data.stderr ? clip(data.stderr) : '(empty)'
    els.stdout.classList.toggle('empty', !data.stdout)
    els.stderr.classList.toggle('empty', !data.stderr)
    els.stderr.classList.toggle('has-errors', !!data.stderr || data.exitCode !== 0)
  })
}

async function readStatus(signal) {
  const data = await post('/api/assess/status', {}, signal)
  if (typeof data.verified !== 'boolean')
    throw problem('bad-response', 'The assessment service returned an unexpected status.')
  return data.verified
}

async function refreshStatus(signal) {
  if (state.statusChecking) return
  const mounted = generation
  state.statusChecking = true
  refreshControls()
  try {
    const verified = await readStatus(signal)
    if (mounted !== generation) return
    state.verified = verified
    state.assessmentAvailable = true
  } catch (error) {
    if (mounted !== generation) return
    if (error?.kind === 'auth' || error?.kind === 'cancelled') throw error
    state.assessmentAvailable = false
  } finally {
    if (mounted === generation) {
      state.statusChecking = false
      state.statusKnown = true
      refreshControls()
    }
  }
}

async function startAssessment() {
  setBanner('')
  els.feedback.textContent = 'Requesting an assessment…'
  await action('start', async (signal) => {
    const data = await post('/api/assess/start', {}, signal)
    if (
      typeof data.id !== 'string' ||
      !data.id ||
      data.id.length > 256 ||
      typeof data.prompt !== 'string' ||
      data.prompt.length > 20000 ||
      typeof data.language !== 'string' ||
      !Object.hasOwn(starters, data.language) ||
      typeof data.starter !== 'string' ||
      encoder.encode(data.starter).length > maxSourceBytes
    )
      throw problem('bad-response', 'The assessment service returned an unexpected assessment.')
    if (!state.assessment) state.prior = { language: els.language.value, source: els.source.value }
    state.assessment = {
      id: data.id,
      prompt: data.prompt,
      language: data.language,
      starter: data.starter,
      used: false,
    }
    els.language.value = data.language
    els.source.value = data.starter
    els.prompt.textContent = data.prompt
    els.prompt.hidden = false
    els.feedback.textContent = 'Assessment loaded. Hidden server tests will decide the submission.'
    state.assessmentAvailable = true
    updateEditor()
  })
}

async function submitAssessment() {
  if (!state.assessment) return
  if (!sourceWithinLimit()) {
    setBanner('Source is over the 64 KiB editor limit. Shorten it before submitting.')
    return
  }
  setBanner('')
  els.feedback.textContent = 'Submitting to hidden server tests…'
  els.feedback.className = 'feedback'
  const request = { id: state.assessment.id, source: els.source.value }
  await action('submit', async (signal) => {
    const data = await post('/api/assess/submit', request, signal)
    if (typeof data.passed !== 'boolean' || typeof data.feedback !== 'string')
      throw problem('bad-response', 'The assessment service returned an unexpected result.')
    state.assessment.used = true
    refreshControls()
    els.feedback.textContent =
      clip(data.feedback, 20000) || (data.passed ? 'The server reported a pass.' : 'The server reported no pass.')
    els.feedback.classList.toggle('passed', data.passed)
    els.feedback.classList.toggle('failed', !data.passed)
    if (!data.passed) return
    try {
      state.verified = await readStatus(signal)
    } catch (error) {
      if (error?.kind === 'auth') throw error
      state.verified = false
      els.feedback.textContent +=
        '\nVerification status could not be confirmed. Treat this attempt as unverified until the server reports credit.'
      return
    }
    if (!state.verified)
      els.feedback.textContent +=
        '\nThe submission passed, but the server did not report verified credit on re-check. Treat this attempt as unverified.'
    refreshControls()
  })
}

function leaveAssessment() {
  if (!state.assessment) return
  state.assessment = null
  els.prompt.hidden = true
  els.prompt.textContent = ''
  els.feedback.textContent = ''
  els.feedback.className = 'feedback'
  if (state.prior) {
    els.language.value = state.prior.language
    els.source.value = state.prior.source
    state.prior = null
  }
  els.source.dataset.language = els.language.value
  updateEditor()
}

function updateConnection() {
  els.offlineBanner.hidden = !state.offline
  document.querySelector('.connection-dot')?.classList.toggle('offline', state.offline)
  if (state.offline) els.connection.textContent = 'Offline'
  else if (state.authenticated) els.connection.textContent = 'Ready'
  else if (state.sessionExpired) els.connection.textContent = 'Sign-in required'
  else els.connection.textContent = 'Checking session…'
  refreshControls()
}

function showAuthExpired() {
  state.authenticated = false
  state.sessionExpired = true
  els.authBanner.hidden = false
  els.connection.textContent = 'Sign-in required'
  setBanner('')
  refreshControls()
}

function fatal(title, message, signin = false) {
  main.innerHTML = `
    <section class="lab-error" aria-labelledby="lab-error-title">
      <h1 id="lab-error-title"></h1>
      <p id="lab-error-message"></p>
      <div class="load-actions">
        ${signin ? '<a class="btn btn-primary" href="/?signin=1&amp;next=%2Flab">Sign in</a>' : '<button class="btn" id="lab-retry" type="button">Retry</button>'}
        <a class="btn" href="/workspace">Return to workspace</a>
      </div>
    </section>`
  document.getElementById('lab-error-title').textContent = title
  document.getElementById('lab-error-message').textContent = message
  document.getElementById('lab-retry')?.addEventListener('click', () => location.reload())
}

async function boot(signal) {
  const mounted = generation
  build()
  updateConnection()
  const actor = document.body.dataset.actor
  if (!document.body.hasAttribute('data-hosted') || !actor) {
    fatal('Sign in required', 'The cloud lab is available only to signed-in Hall Pass accounts.', true)
    return
  }
  try {
    const me = await post('/api/me', {}, signal)
    if (signal?.aborted || mounted !== generation) return
    const responseActor = typeof me.actor === 'string' ? me.actor : me.name
    if (responseActor !== actor || me.hosted !== true)
      throw problem('auth', 'The signed-in account changed. Sign in again to use the cloud lab.')
    state.authenticated = true
    els.language.value = 'python'
    els.source.dataset.language = 'python'
    updateConnection()
    updateEditor()
    await refreshStatus(signal)
  } catch (error) {
    if (signal?.aborted || mounted !== generation || error?.kind === 'cancelled') return
    if (error?.kind === 'auth') fatal('Session expired', error.message, true)
    else if (error?.kind === 'offline')
      fatal('You are offline', 'The cloud lab needs a connection to verify your session. Reconnect and retry.')
    else fatal('Cloud lab unavailable', error?.message || 'The cloud lab could not start. Try again.')
  }
}

function onlineHandler() {
  state.offline = false
  updateConnection()
  if (state.authenticated)
    refreshStatus().catch((error) => {
      if (error?.kind === 'auth') showAuthExpired()
    })
}

function offlineHandler() {
  state.offline = true
  updateConnection()
}

function resetState() {
  Object.assign(state, {
    authenticated: false,
    offline: !navigator.onLine,
    active: null,
    assessment: null,
    assessmentAvailable: true,
    prior: null,
    verified: false,
    sessionExpired: false,
    statusChecking: false,
    statusKnown: false,
  })
}

function mountLab(signal) {
  generation += 1
  state.active?.controller.abort()
  resetState()
  resetArmed = false
  main = document.getElementById('main')
  if (!main || signal?.aborted) return
  removeEventListener('online', onlineHandler)
  removeEventListener('offline', offlineHandler)
  addEventListener('online', onlineHandler)
  addEventListener('offline', offlineHandler)
  signal?.addEventListener(
    'abort',
    () => {
      generation += 1
      state.active?.controller.abort()
      removeEventListener('online', onlineHandler)
      removeEventListener('offline', offlineHandler)
    },
    { once: true },
  )
  if (!signal?.aborted) boot(signal)
}

if (window.HallPass?.register) window.HallPass.register('/lab.js', mountLab)
else mountLab()
