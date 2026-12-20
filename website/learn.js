window.HallPass.register('/learn.js', signal => {
'use strict'
const main = document.querySelector('.study')
const synced = document.body.hasAttribute('data-hosted') && !!document.body.dataset.actor
const find = selector => main.querySelector(selector)
const storage = window.hpKey('hallpass.practice.v1')
const backupStorage = storage + '.corrupt-backup'
const first = 'ge01-arithmetic-with-meaning'
const url = id => '/learn?id=' + encodeURIComponent(id)
const escape = text => String(text).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const pad = n => String(n).padStart(2,'0')
const clone = value => JSON.parse(JSON.stringify(value))
const blank = () => ({completed:[],statuses:{},drafts:{},versions:{},missed:{},last:null,draftAuto:false})
let memoryState = blank()
let storageAvailable = true
let corruptRaw = null

function normalize(value) {
  const clean = blank()
  if (!value || typeof value !== 'object') return clean
  clean.last = typeof value.last === 'string' ? value.last : null
  if (Array.isArray(value.practiceDays)) clean.practiceDays=value.practiceDays.filter(day=>typeof day==='string').slice(-366)
  if (Number.isSafeInteger(value.bestStreak)) clean.bestStreak = value.bestStreak
  if (value.recalled && typeof value.recalled === 'object') clean.recalled = value.recalled
  if (value.reviews && typeof value.reviews === 'object') clean.reviews = value.reviews
  if (value.retryOrder && typeof value.retryOrder === 'object') clean.retryOrder = value.retryOrder
  if (Number.isSafeInteger(value.lastRetryOrder)) clean.lastRetryOrder = value.lastRetryOrder
  if (value.scheduleDates && typeof value.scheduleDates === 'object') clean.scheduleDates = value.scheduleDates
  clean.draftAuto = value.draftAuto === true
  for (const field of ['missed','versions']) {
    for (const [key, revision] of Object.entries(value[field] || {})) {
      if (typeof revision === 'string') clean[field][key] = revision
    }
  }
  if (Array.isArray(value.completed)) {
    clean.completed = [...new Set(value.completed.filter(id => typeof id === 'string'))]
  }
  if (value.statuses && typeof value.statuses === 'object') {
    for (const [id, entry] of Object.entries(value.statuses)) {
      const status = typeof entry === 'string' ? entry : entry?.status
      if (['checked','self-reviewed','practiced'].includes(status)) {
        clean.statuses[id] = {status, at:typeof entry?.at === 'string' ? entry.at : null, firstAt:entry?.firstAt || undefined}
      }
    }
  }
  if (value.drafts && typeof value.drafts === 'object') {
    for (const [id, entry] of Object.entries(value.drafts)) {
      if (entry && typeof entry.text === 'string') {
        clean.drafts[id] = {
          text:entry.text,
          savedAt:typeof entry.savedAt === 'string' ? entry.savedAt : null,
          exerciseId:typeof entry.exerciseId === 'string' ? entry.exerciseId : null,
          revision:typeof entry.revision === 'string' ? entry.revision : null,
          started:typeof entry.started === 'boolean' ? entry.started : undefined
        }
      }
    }
  }
  return clean
}
function read() {
  let raw = null
  try {
    raw = localStorage.getItem(storage)
  } catch {
    storageAvailable = false
    return clone(memoryState)
  }
  if (!raw) {
    corruptRaw = null
    if (storageAvailable) memoryState = blank()
    return clone(memoryState)
  }
  try {
    corruptRaw = null
    memoryState = normalize(JSON.parse(raw))
    storageAvailable = true
  } catch {
    memoryState = blank()
    corruptRaw = raw
    storageAvailable = true
  }
  return clone(memoryState)
}
function write(state) {
  const clean = normalize(state)
  try {
    if (corruptRaw) localStorage.setItem(backupStorage, corruptRaw)
    localStorage.setItem(storage, JSON.stringify(clean))
    memoryState = clone(clean)
    corruptRaw = null
    storageAvailable = true
    return true
  } catch {
    storageAvailable = false
    return false
  }
}
function clearPracticeStore() {
  memoryState = blank()
  corruptRaw = null
  try {
    localStorage.removeItem(window.hpKey('hallpass.reading.large'))
    localStorage.removeItem(window.hpKey('hallpass.desk.v1'))
    localStorage.removeItem(storage)
    localStorage.removeItem(backupStorage)
    localStorage.removeItem(window.hpKey('hallpass.workspace.open-drafts'))
    storageAvailable = true
    return true
  } catch {
    storageAvailable = false
    return false
  }
}
function storageText() {
  if (!storageAvailable) return 'Browser storage unavailable. Keep this page open to preserve your work.'
  if (corruptRaw) return 'Old practice data could not be read. A browser backup key is preserved.'
  return synced ? 'Saved drafts and progress sync with your profile' : 'Private practice on this device · not school credit'
}
function updateStorageNote() {
  const note = find('#storage')
  if (note) note.textContent = storageText()
}
function saveLast(id, slug) {
  const state = read()
  state.last = id
  if (write(state) && synced) {
    // An opened lesson supersedes a previous GPUI subject. Loading and
    // prerequisite failures return before this point and leave it intact.
    try {
      localStorage.setItem(window.hpKey('hallpass.workspace.path'), slug)
    } catch { /* The lesson itself was saved even if the preference failed. */ }
  }
  updateStorageNote()
}
function statusFor(state, id, revision) {
  if (state.versions[id] && state.versions[id] !== revision) return null
  return state.statuses[id]?.status || (state.completed.includes(id) ? 'practiced' : null)
}
function recordProgress(id, status, revision, paths, pathSlug, catalog) {
  const state = read()
  const previous = statusFor(state, id, revision)
  const now = new Date()
  const access = window.hpAccess(paths, state)
  const before = window.hpJourney(paths, state, access, now, pathSlug, catalog)
  // Check this lesson separately so the daily cap cannot hide a same-day repeat.
  const repeated = window.hpPassedOn(state, id, now, access)
  window.hpMarkPractice(state, id, status, revision, now)
  const saved = write(state)
  updateStorageNote()
  const after = window.hpJourney(paths, state, undefined, now, pathSlug, catalog)
  const events = window.hpMilestones(before, after)
  const stars = [window.hpStarSummary(after.stars, before.stars), ...events].map(escape).join('<br>')
  return {saved, previous, stars, guide:after.guide, suggestion:repeated ? null : after.suggestion, state}
}
async function load(path) {
  const response = await (window.hpFetchStudy || fetch)('/data/' + path + '.json', {signal})
  if (!response.ok) throw Error('Lesson data returned ' + response.status)
  const data = await response.json()
  signal.throwIfAborted()
  return data
}
const block = text => '<pre>' + escape(text) + '</pre>'
const inline = text => escape(text).replace(/`([^`]+)`/g,'<code>$1</code>').replace(/\*\*(.+?)\*\*/g,'<strong>$1</strong>')
function prose(text) {
  return String(text || '').split('```').map((part,i) => {
    if (i%2) return block(part.replace(/^\w*\n/,''))
    return part.trim().split(/\n\n+/).filter(Boolean).map(p => /^#+ /.test(p)
      ? '<h2>'+inline(p.replace(/^#+ /,''))+'</h2>'
      : '<p>'+inline(p)+'</p>').join('')
  }).join('')
}
// Read only prose text nodes. Headings, inline code, examples and fences stay literal.
async function renderLessonMath(article) {
  const formula = /\$\$([^$]+?)\$\$|\$([^$\n]*\\[a-zA-Z]+[^$\n]*)\$/g
  const parts = []
  for (const p of article.querySelectorAll(':scope > p')) {
    for (const node of p.childNodes) {
      if (node.nodeType === Node.TEXT_NODE && node.data.includes('$')) {
        const matches = [...node.data.matchAll(formula)]
        if (matches.length) parts.push({node, matches})
      }
    }
  }
  if (!parts.length) return
  try {
    await import('/gpui/math.js')
  } catch {
    return // Keep the original text if the local bundle is unavailable.
  }
  if (signal.aborted || !article.isConnected) return
  for (const {node, matches} of parts) {
    const fragment = document.createDocumentFragment()
    let start = 0
    for (const match of matches) {
      const tex = (match[1] || match[2]).trim()
      if (!tex || tex.length > 2048) continue
      let svg
      try { svg = globalThis.typeset(tex) } catch { continue }
      if (/data-mjx-error|merror/.test(svg)) continue
      const width = svg.match(/\bwidth="([\d.]+ex)"/)?.[1]
      if (!width) continue
      // Isolate generated SVG in an image. Never insert lesson content as markup.
      const image = new Image()
      image.alt = tex
      image.title = tex
      image.style.width = width
      const ink = getComputedStyle(node.parentElement).color
      image.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg.replaceAll('currentColor',ink))
      image.className = 'lesson-formula'
      fragment.append(node.data.slice(start,match.index),image)
      start = match.index + match[0].length
    }
    fragment.append(node.data.slice(start))
    node.replaceWith(fragment)
  }
}
function fold(title, body) {
  return '<details><summary>'+escape(title)+'</summary><div>'+body+'</div></details>'
}
function diagramAlternative(data, caption) {
  const lines = String(data || '').split('\n')
    .map(line => line.replace(/\s+/g,' ').trim())
    .filter(line => /[A-Za-z0-9]/.test(line))
  const readable = lines.join('\n') || caption || 'Diagram'
  return '<div class="diagram-alternative"><h3>Text version</h3><p>'+escape(readable)+'</p></div>'+fold('Diagram source',block(data))
}
function experiment() {
  const marks = Array.from({length:9},(_,i)=>'<path d="M42 '+(27+i*13)+'h'+(i%2?6:10)+'"/>').join('')
  return `<section class="tank" aria-labelledby="tank-title">
    <div class="instrument">
      <svg viewBox="0 0 145 156" aria-hidden="true">
        <defs>
          <linearGradient id="water"><stop stop-color="#70401d"/><stop offset=".48" stop-color="#ce8839"/><stop offset="1" stop-color="#6e4419"/></linearGradient>
          <linearGradient id="tube"><stop stop-color="#aaa" stop-opacity=".1"/><stop offset=".2" stop-color="#fff" stop-opacity=".19"/><stop offset=".4" stop-color="#999" stop-opacity=".06"/><stop offset="1" stop-color="#fff" stop-opacity=".12"/></linearGradient>
        </defs>
        <ellipse cx="76" cy="136" rx="56" ry="14" fill="#090909" stroke="#444"/>
        <ellipse cx="76" cy="131" rx="43" ry="10" fill="url(#water)"/>
        <rect id="level" x="33" y="27" width="86" height="104" fill="url(#water)"/>
        <ellipse id="surface" cx="76" cy="27" rx="43" ry="10" fill="#e9aa5b" stroke="#ffe1b3"/>
        <path d="M33 18v113a43 10 0 0 0 86 0V18" fill="url(#tube)" stroke="#aaa"/>
        <ellipse cx="76" cy="18" rx="43" ry="10" fill="none" stroke="#ddd"/>
        <g stroke="#fff" transform="translate(0 4)">${marks}</g>
      </svg>
      <div><h2 id="tank-title">Follow the water</h2><output id="amount" for="minutes refill">8 L</output>
        <div id="equation">8 − 2 × 0 = 8</div></div>
    </div>
    <label for="minutes">Pump out 2 litres a minute <span id="time">0 min</span></label>
    <input id="minutes" type="range" min="0" max="3" value="0" aria-valuetext="0 minutes">
    <label><input type="checkbox" id="refill"> Pour 1 litre back in once</label>
  </section>`
}
function wireTank(){
  const update = () => {
    const min = +find('#minutes').value
    const refill = find('#refill').checked
    const litres = 8 - 2 * min + Number(refill)
    find('#level').setAttribute('height',litres*13)
    find('#level').setAttribute('y',131-litres*13)
    find('#surface').setAttribute('cy',131-litres*13)
    find('#time').textContent = min+' min'
    find('#minutes').setAttribute('aria-valuetext', min+(min===1?' minute':' minutes'))
    find('#amount').textContent = litres+' L'
    find('#equation').textContent = '8 − 2 × '+min+(refill?' + 1':'')+' = '+litres
  }
  find('#minutes').oninput = find('#refill').onchange = update
}
function introContent(body) {
  const follow = body.indexOf('## Follow the water')
  const practice = body.indexOf('## Try')
  if (follow < 0 || practice < 0) return prose(body)
  return prose(body.slice(0,follow))+experiment()+prose(body.slice(follow+'## Follow the water'.length,practice))
}
function progressLabel(status) {
  return {
    checked:'✓ Checked on this device',
    'self-reviewed':'✓ Self-reviewed on this device',
    practiced:'✓ Practiced on this device'
  }[status] || ''
}
function formatDraftTime(iso) {
  const date = new Date(iso || '')
  if (Number.isNaN(date.getTime())) return 'earlier'
  try {
    return date.toLocaleString(undefined,{dateStyle:'medium',timeStyle:'short'})
  } catch {
    return date.toLocaleString()
  }
}
function canonicalNumber(text) {
  const match = String(text).trim().match(/^([+-]?)(\d+)(?:\.(\d+))?$/)
  if (!match) return null
  let integer = match[2].replace(/^0+(?=\d)/,'')
  let fraction = (match[3] || '').replace(/0+$/,'')
  let sign = match[1] === '-' ? '-' : ''
  if (integer === '0' && !fraction) sign = ''
  return sign + integer + (fraction ? '.' + fraction : '')
}
async function open() {
  const catalog = await window.HallPass.marketplace(signal)
  const paths = window.hpLibrary.installed(catalog)
  signal.throwIfAborted()
  const id = new URLSearchParams(location.search).get('id')
  const lessonsIn = paths => paths.flatMap(path=>path.courses.flatMap(course=>course.chapters.flatMap(chapter=>
    chapter.lessons.map(lesson=>({path,course,chapter,revision:lesson.revision,id:lesson.id,title:lesson.title})))))
  const list = lessonsIn(paths)
  const initialState = read()
  const current = list.find(item=>item.id===(id || initialState.last)) || (!id && list[0])
  if (!current && document.body.hasAttribute('data-hosted')) {
    const requested = id && lessonsIn(catalog).find(item => item.id === id)
    signal.throwIfAborted()
    window.HallPass.showPaths(paths)
    document.title = (requested ? requested.title : 'Choose a learning path')+' · Hall Pass'
    main.innerHTML = `<div class="load-error">
      <h1>${requested ? escape(requested.path.title) : id ? 'Lesson unavailable' : 'Choose a learning path'}</h1>
      <p>${requested ? 'Install this path in your browser to open <strong>“'+escape(requested.title)+'”</strong>. Your synced progress stays with your account.' : id ? 'This lesson is no longer listed. Explore the available paths in the Marketplace.' : 'Install a path from the Marketplace to start practicing.'}</p>
      <div class="load-actions">${requested ? '<button type="button" class="btn-primary" data-install="'+escape(requested.path.id)+'">Install path</button>' : ''}
      <a class="btn" href="/curriculum?marketplace=1">Browse Marketplace</a></div><p role="alert"></p>
    </div>`
    const install = find('[data-install]')
    if (install) install.onclick = async () => {
      install.disabled = true
      try {
        await window.hpLibrary.changeInstall(requested.path, true)
        if (signal.aborted) return
        await open()
        if (!signal.aborted) {
          const heading = find('h1')
          heading.tabIndex = -1
          heading.focus({preventScroll:true})
          heading.scrollIntoView({block:'center',behavior:'instant'})
        }
      } catch {
        if (signal.aborted) return
        install.disabled = false
        find('[role=alert]').textContent = 'Couldn’t open this lesson. Check browser storage and your connection, then try again.'
      }
    }
    return
  }
  if (!current) throw Error('Unknown lesson link')
  const {path,course,chapter} = current
  window.HallPass.showPaths(paths,path.slug)
  const {required, done} = window.hpAccess(paths,initialState).get(current.id)
  if (required) {
    document.title = 'Lesson locked · Hall Pass'
    main.innerHTML = '<div class="load-error"><h1>Lesson locked</h1><p>Finish “'+escape(required.title)+'” to continue in '+escape(path.title)+'.</p><div class="load-actions"><a class="btn btn-primary" href="'+url(required.id)+'">Continue learning</a><a class="btn" href="/curriculum?path='+encodeURIComponent(path.slug)+'">Path overview</a></div></div>'
    find('a').focus()
    return
  }
  const lessons = list.filter(entry=>entry.course===course)
  const index = lessons.indexOf(current)
  const previous = lessons[index-1], next = list[list.indexOf(current)+1]
  const onward = next?.path===path ? next : null
  const l = await load('lessons/'+encodeURIComponent(current.id))
  const e = l.exercise
  const revision = l.revision || current.revision
  const pick = e.kind==='pick', order = e.kind==='order', short = e.kind==='answer'
  const multiline = !(short || pick || order)
  const writing = e.kind==='portfolio'
  const code = ['py','js','ts','sql'].includes(e.kind)
  const courseUrl = '/curriculum?path='+encodeURIComponent(path.slug)+'&course='+encodeURIComponent(course.id)
  const status = statusFor(initialState,l.id,revision)
  const nextLink = onward ? url(onward.id) : courseUrl
  const nextLabel = !onward ? 'Course overview' : onward.course!==course ? 'Next course' : onward.chapter!==chapter ? 'Next chapter' : 'Next lesson'
  document.title = l.title+' · Hall Pass Labs'
  const intro = l.id===first
  const labels = {py:'Python',sql:'SQL',js:'JavaScript',ts:'TypeScript',portfolio:'Written response',order:'Sequence',pick:'Multiple choice',answer:'Short answer'}
  const hasDraft = !!read().drafts[l.id]
  main.innerHTML = `
    <nav class="study-nav" aria-label="Course">
      <a href="${courseUrl}">← &nbsp;${escape(path.title)}</a>
      <span>/</span><span>${escape(course.title)}</span>
      <span id="storage">${escape(storageText())}</span>
    </nav>
    <div class="study-head">
      <div class="study-count">Lesson ${pad(index+1)} of ${pad(lessons.length)} &nbsp; · &nbsp; ${escape(chapter.title)}</div>
      <h1>${escape(l.title)}</h1>
      <div class="study-track" aria-hidden="true">${lessons.map((lesson,i)=>'<i class="'+(i===index?'here':statusFor(initialState,lesson.id,lesson.revision)?'done':'')+'"></i>').join('')}</div>
      <div class="lesson-toolbar">
      <nav class="jump-links" aria-label="Lesson sections">
        <a href="#lesson-start">Start of lesson</a>
        <a href="#task" class="jump-task">Jump to task</a>
      </nav>
      <div id="focus-tools"></div>
      </div>
    </div>
    <div class="study-grid">
      <article id="lesson-start" tabindex="-1" aria-label="Lesson reading">
        ${intro ? introContent(l.body) : prose(l.body)}
        ${l.primer?fold('First principles',prose(l.primer)):''}
        ${l.example?fold('Worked example',block(l.example)):''}
        <div id="assets"></div>
        ${l.sources?.length ? fold('Further reading',l.sources.filter(s=>/^https?:\/\//.test(s.url)).map(s=>'<a href="'+escape(s.url)+'" target="_blank" rel="noopener noreferrer">'+escape(s.revision||s.url)+' ↗</a>').join('<br>')):''}
      </article>
      <div class="study-side">
        <form class="task" id="task" tabindex="-1" aria-labelledby="task-title" novalidate>
          <div class="task-top"><div><h2 id="task-title">Your task</h2><span>${labels[e.kind]||'Simulation'}</span></div><a class="return-link" href="#lesson-start">Back to lesson ↑</a></div>
          <div id="prompt">${prose(e.task)}</div>
          <div class="task-tools">
            <button type="button" id="speak-task" aria-pressed="false">Read task aloud</button>
            <span id="speech-note">Uses a local voice.</span>
          </div>
          ${short?'<small id="format-help">Follow the format in the question.</small>':''}
          ${multiline ? '<small id="self-help">'+(writing ? 'Check the structure of your draft, then review each criterion.' : code ? 'Run your code against the test cases in this browser.' : 'Enter your response in the format shown in the task.')+'</small>' : ''}
          <div id="entry"></div>
          ${e.tests?fold('Test cases',block(e.tests)+block(e.expected||'')):''}
          ${e.kind==='portfolio'?(e.options||[]).map(t=>'<label><input type="checkbox" data-criterion> '+escape(t)+'</label>').join(''):''}
          <small class="privacy-note">${synced ? 'Saved drafts and progress sync when connected. Keep sensitive information out of answers.' : 'Practice stays in this browser.'} It carries no school credit.</small>
          <div class="study-actions${pick?' pick-actions':''}">
            <button type="submit" class="btn btn-primary" id="check">${code?'Run tests':writing?'Check draft':e.task.includes('Use **Run**')?'Run':'Check answer'}</button>
            <button type="button" class="btn" id="hint" aria-expanded="false" aria-controls="clue">Show hint</button>
            ${pick?'<button type="button" id="record" class="btn btn-primary" disabled>Record practice</button>':''}
          </div>
          <small class="keyboard-note">${short?'Press Enter to check.':multiline?'Use Ctrl or ⌘ + Enter to check.':''}</small>
          <div role="status" aria-live="polite" aria-atomic="true" id="result"></div>
          <div class="feedback-actions" id="feedback-actions" hidden>
            ${pick?'':'<button type="button" id="record" class="btn btn-primary" hidden disabled>Record practice</button>'}
            <button type="button" id="recovery-edit" class="btn" hidden>Edit answer</button>
            <button type="button" id="retry-later" class="btn" hidden>Retry later</button>
          </div>
          <div id="clue" hidden>${prose(e.hint || 'No extra hint is available for this task.')}</div>
          <details class="draft-box" ${hasDraft?'open':''}>
            <summary>Drafts and device privacy</summary>
            <div class="draft-copy">
              <p id="draft-copy">Anyone using this browser can read saved drafts. Delete yours before leaving a shared device.</p>
            </div>
            <label class="draft-auto"><input type="checkbox" id="draft-auto"> Save edits as a draft${synced ? ' and sync when connected' : ' on this device'}</label>
            <div class="draft-actions">
              <button type="button" class="btn" id="save-draft">Save draft now</button>
              <button type="button" class="btn" id="restore-draft" hidden>Restore saved draft</button>
              <button type="button" class="btn btn-danger" id="delete-draft" hidden>Delete draft</button>
            </div>
            <button type="button" id="clear-practice">Clear browser practice and drafts</button>
            <p id="draft-status" role="status"></p>
          </details>
        </form>
        <div class="lesson-step">
          <a href="${previous?url(previous.id):courseUrl}">← ${previous?'Previous':'Course'}</a>
          <span id="mark">${revision && initialState.missed[l.id]===revision?'Saved for retry':escape(progressLabel(status))}</span>
          <span id="onward">${onward && !done ? 'Complete to unlock' : '<a href="'+nextLink+'">'+nextLabel+' →</a>'}</span>
        </div>
      </div>
    </div>`
  renderLessonMath(find('#lesson-start'))
  saveLast(l.id, path.slug)
  if (intro) wireTank()
  if (l.assets?.length) Promise.all(l.assets.map(id=>load('assets/'+path.slug+'-'+encodeURIComponent(id)))).then(assets=>{
    find('#assets').innerHTML = assets.filter(a=>l.assets.includes(a.id)).map(a=>
      fold(a.caption || 'Lesson material',a.kind==='text'?prose(a.data):a.kind==='diagram'?diagramAlternative(a.data,a.caption):'<a href="/desktop">Explore this recording on desktop</a>')).join('')
  }).catch(()=>{find('#assets').textContent='Lesson materials unavailable. The task still works; try refreshing for the extra material.'})

  const form = find('form'), entry=find('#entry'), result=find('#result'), record=find('#record')
  const feedbackActions=find('#feedback-actions'), retry=find('#retry-later'), recoveryEdit=find('#recovery-edit')
  const saveDraftButton=find('#save-draft'), restoreDraftButton=find('#restore-draft'), deleteDraftButton=find('#delete-draft')
  const draftAuto=find('#draft-auto'), draftStatus=find('#draft-status'), draftCopy=find('#draft-copy'), clearPractice=find('#clear-practice')
  const sequence=[]
  const originalRaw = order || pick || short ? '' : (e.starter || '')
  const existingDraft = validDraft()
  let savedDraft = null
  let evaluation = null
  let missedResponse = null
  let pending = null
  const criteria = [...form.querySelectorAll('[data-criterion]')]
  const reviewed = () => criteria.length===e.options.length && criteria.every(box=>box.checked)
  for (const box of criteria) box.onchange=()=>{if (evaluation==='reviewed') record.disabled=!reviewed()}

  let caret = null
  let replaceArmed = null
  let restoreArmed = false
  let deleteArmed = false
  let clearArmed = false

  function currentRaw() {
    if (order) return sequence.join('~')
    if (pick) return entry.querySelector('input[name=answer]:checked')?.value || ''
    return entry.querySelector('[name=answer]')?.value || ''
  }
  function responseForCheck() {
    if (order) return sequence.map(i=>e.options[i]).join('~')
    if (pick) {
      const value = currentRaw()
      return value === '' ? '' : e.options[+value]
    }
    return currentRaw().trim()
  }
  function isDirty() {
    return currentRaw() !== originalRaw
  }
  function unchangedStarter(raw) {
    const starter = e.starter || ''
    if (!starter.trim()) return !raw.trim()
    return raw === starter || raw.trim() === starter.trim()
  }
  let recordedText = null
  function hasUnsavedWork() {
    return isDirty() && currentRaw() !== savedDraft && currentRaw() !== recordedText
  }
  function noteCaret() {
    const field = entry.querySelector('textarea,input[name=answer]:not([type=radio])')
    if (field && document.activeElement === field) caret = {start:field.selectionStart,end:field.selectionEnd}
  }
  function focusAnswer(restoreCaret=true) {
    let target = null
    if (order) target = entry.querySelector('button')
    else if (pick) target = entry.querySelector('input[name=answer]:checked') || entry.querySelector('input[name=answer]')
    else target = entry.querySelector('[name=answer]')
    if (!target) return
    target.focus()
    if (restoreCaret && caret && (target.tagName === 'TEXTAREA' || target.tagName === 'INPUT') && target.type !== 'radio') {
      try { target.setSelectionRange(caret.start,caret.end) } catch {}
    }
  }
  function hideFeedback() {
    if (pending) {
      pending.abort()
      pending = null
    }
    evaluation = null
    find('.lesson-twist')?.remove()
    result.replaceChildren()
    delete result.dataset.outcome
    if (pick) delete entry.dataset.outcome
    feedbackActions.hidden = true
    record.hidden = !pick
    record.disabled = true
    retry.hidden = true
    recoveryEdit.hidden = true
  }
  function showFeedback(html, actions={}, reveal=true) {
    const missedAlready = revision && read().missed[l.id] === revision
    retry.hidden = !actions.hint || !storageAvailable || !revision || !!missedAlready
    retry.disabled = !!missedAlready
    retry.textContent = missedAlready ? 'Saved for retry' : 'Retry later'
    result.innerHTML = html
    result.dataset.outcome = actions.record ? 'checked' : 'retry'
    if (pick) entry.dataset.outcome = result.dataset.outcome
    record.hidden = !pick && !actions.record
    recoveryEdit.hidden = !actions.edit
    feedbackActions.hidden = !((!pick && actions.record) || actions.hint || actions.edit)
    if (!reveal) return
    // Checking with Enter can leave the response below the viewport. Keep
    // keyboard focus in the answer, and show the explanation and actions.
    const last = pick && feedbackActions.hidden ? result : feedbackActions
    const bottom = last.getBoundingClientRect().bottom
    if (bottom > window.innerHeight) {
      const tall = bottom - result.getBoundingClientRect().top > window.innerHeight - 110
      const target = tall ? result : last
      target.scrollIntoView({block:tall?'start':'nearest',behavior:'instant'})
    }
  }
  retry.onclick = () => {
    if (!revision) return
    const state = read()
    window.hpRememberRetry(state, l.id, revision)
    const saved = write(state)
    retry.hidden = saved
    retry.textContent = saved ? 'Saved for retry' : 'Retry later'
    result.innerHTML = saved
      ? '<strong>Added to <a href="/curriculum?retry=1">Retry missed</a></strong><p>Record a correct check to clear it. The retry reminder stays on this device.</p>'
      : '<strong class="bad">Could not save this retry</strong><p>You can keep working here.</p>'
    if (saved) {
      find('#mark').textContent='Saved for retry'
      recoveryEdit.focus({preventScroll:true})
    }
  }
  function draftEntry() {
    return read().drafts[l.id]
  }
  function validDraft() {
    const draft = draftEntry()
    return draft?.exerciseId === e.id && draft.revision === revision ? draft : null
  }
  function resetDraftArms() {
    restoreArmed = deleteArmed = clearArmed = false
    replaceArmed = null
    saveDraftButton.textContent = 'Save draft now'
    restoreDraftButton.textContent = 'Restore saved draft'
    deleteDraftButton.textContent = 'Delete draft'
    clearPractice.textContent = 'Clear browser practice and drafts'
  }
  function updateDraftUI(message) {
    const state = read()
    const anyDraft = draftEntry()
    const draft = validDraft()
    const canStore = storageAvailable
    draftAuto.checked = state.draftAuto === true && (!anyDraft || draft?.text === savedDraft)
    draftAuto.disabled = !canStore || (!!anyDraft && draft?.text !== savedDraft)
    saveDraftButton.disabled = !canStore || !isDirty()
    restoreDraftButton.hidden = !draft
    deleteDraftButton.hidden = !anyDraft
    clearPractice.disabled = !canStore
    if (!canStore) draftCopy.textContent = 'Browser storage is unavailable, so a draft cannot be kept after this page. You can still finish the task here.'
    else if (draft) draftCopy.textContent = 'A draft from '+formatDraftTime(draft.savedAt)+' is stored in this browser. Restore it to continue editing. Delete it before leaving a shared device.'
    else if (anyDraft) draftCopy.textContent = 'A saved draft belongs to a different exercise version. It will not be restored, but you can delete it from this browser.'
    else draftCopy.textContent = 'Anyone using this browser can read saved drafts. Delete yours before leaving a shared device.'
    if (message !== undefined) draftStatus.textContent = message
  }
  function writeDraft(text) {
    const state = read()
    state.drafts[l.id] = {text, savedAt:new Date().toISOString(), exerciseId:e.id, revision, started:!!text.trim() && text !== originalRaw}
    return write(state)
  }
  function saveDraftNow(manual=true) {
    const text = currentRaw()
    if (!isDirty()) {
      if (manual) updateDraftUI('There is no changed work to save.')
      return false
    }
    if (!writeDraft(text)) {
      updateDraftUI('Draft could not be saved because browser storage is unavailable.')
      return false
    }
    savedDraft = text
    updateDraftUI(manual ? 'Draft saved on this device. Delete it before leaving a shared device.' : 'Draft saved on this device.')
    return true
  }
  function removeDraft(message, disableAuto=true) {
    const state = read()
    delete state.drafts[l.id]
    if (disableAuto) state.draftAuto = false
    if (!write(state)) {
      updateDraftUI('Draft could not be deleted because browser storage is unavailable.')
      return false
    }
    savedDraft = null
    if (disableAuto) draftAuto.checked = false
    updateDraftUI(message)
    return true
  }
  function applyRaw(text) {
    if (order) {
      sequence.splice(0,sequence.length,...text.split('~').filter(part=>part!=='').map(Number).filter((n,pos,arr)=>Number.isInteger(n)&&n>=0&&n<e.options.length&&arr.indexOf(n)===pos))
      drawOrder()
    } else if (pick) {
      entry.querySelectorAll('input[name=answer]').forEach(input=>{input.checked=input.value===text})
    } else {
      const field = entry.querySelector('[name=answer]')
      if (field) field.value = text
    }
  }
  function afterEdit(event) {
    if (writing) for (const box of criteria) box.checked=false
    hideFeedback()
    resetDraftArms()
    noteCaret()
    const state = read()
    const previous = state.drafts[l.id]
    if (draftAuto.checked && state.draftAuto && (!previous || (previous.text === savedDraft && previous.revision === revision && previous.exerciseId === e.id))) {
      if (isDirty()) saveDraftNow(false)
      else if (validDraft()) removeDraft('Draft removed because the answer returned to its starting text.',false)
    }
    updateDraftUI()
    if (pick && event?.isTrusted && event.target.matches('input[name=answer]:checked')) {
      const response = responseForCheck()
      if (response) finishCheck(response, response===e.solution, false)
    }
  }
  function drawOrder(){
    entry.innerHTML='<small>Select steps in order. Select a numbered step to remove it.</small>'+e.options.map((option,i)=>{
      const n=sequence.indexOf(i)
      return `<button type="button" aria-pressed="${n>=0}" class="option"><b>${n>=0?n+1:'+'}</b>${escape(option)}</button>`
    }).join('')
    entry.querySelectorAll('button').forEach((button,i)=>button.onclick=()=>{
      const n=sequence.indexOf(i)
      if(n<0) sequence.push(i)
      else sequence.splice(n,1)
      drawOrder()
      entry.querySelectorAll('button')[i].focus()
      afterEdit()
    })
  }
  if (order) drawOrder()
  else if (pick) {
    entry.setAttribute('role', 'radiogroup')
    entry.setAttribute('aria-labelledby', 'prompt')
    entry.innerHTML=e.options.map((option,i)=>`<label class="option"><input type="radio" name="answer" value="${i}" required aria-required="true"><span class="option-text">${inline(option)}</span><span class="pick-indicator" aria-hidden="true"></span></label>`).join('')
  } else if (short) entry.innerHTML='<input aria-label="Your answer" aria-describedby="prompt format-help" name="answer" placeholder="Enter your answer" required aria-required="true" autocomplete="off">'
  else entry.innerHTML='<textarea aria-label="Your work" aria-describedby="prompt self-help" name="answer" spellcheck="false" rows="7" placeholder="Write your response" required aria-required="true">'+escape(e.starter||'')+'</textarea>'
  entry.oninput = afterEdit
  entry.addEventListener('keyup',noteCaret)
  entry.addEventListener('click',noteCaret)

  function setHint(openHint) {
    const clue=find('#clue')
    clue.hidden=!openHint
    find('#hint').setAttribute('aria-expanded',String(openHint))
    find('#hint').textContent=openHint?'Hide hint':'Show hint'
  }
  find('#hint').onclick=()=>setHint(find('#clue').hidden)
  recoveryEdit.onclick=()=>focusAnswer()

  saveDraftButton.onclick=()=>{
    const previous = draftEntry()
    if (previous && previous.text !== savedDraft && previous.text !== replaceArmed) {
      replaceArmed = previous.text
      saveDraftButton.textContent = 'Replace saved draft'
      updateDraftUI('A draft already exists. Choose Replace saved draft to overwrite it.')
      return
    }
    resetDraftArms()
    saveDraftNow(true)
  }
  draftAuto.onchange=()=>{
    resetDraftArms()
    const state=read()
    state.draftAuto=draftAuto.checked
    if (!write(state)) {
      draftAuto.checked=false
      updateDraftUI('Automatic drafts are unavailable because browser storage is unavailable.')
      return
    }
    if (draftAuto.checked) {
      if (isDirty()) saveDraftNow(false)
      updateDraftUI('Automatic draft saving is on for this browser. Turn it off and delete drafts on shared devices.')
    } else {
      updateDraftUI('Automatic draft saving is off. Existing drafts remain until you delete them.')
    }
  }
  restoreDraftButton.onclick=()=>{
    const draft=validDraft()
    if (!draft) return
    if (isDirty() && currentRaw()!==draft.text && !restoreArmed) {
      restoreArmed=true
      restoreDraftButton.textContent='Replace current answer'
      updateDraftUI('Restoring will replace the answer currently in the form. Select Replace current answer again to continue.')
      return
    }
    resetDraftArms()
    applyRaw(draft.text)
    savedDraft=draft.text
    caret=null
    if (pick) missedResponse=null
    hideFeedback()
    updateDraftUI('Draft restored exactly as saved, including spaces and indentation.')
    focusAnswer(false)
  }
  deleteDraftButton.onclick=()=>{
    if (!deleteArmed) {
      deleteArmed=true
      deleteDraftButton.textContent='Confirm delete draft'
      restoreArmed=false
      updateDraftUI('Select Confirm delete draft to remove this browser’s working copy. The answer in the form stays unchanged.' + (synced ? ' This does not remove queued or cloud copies.' : ''))
      return
    }
    resetDraftArms()
    removeDraft('Draft deleted. Automatic saving is off.',true)
  }
  clearPractice.onclick=()=>{
    if (!clearArmed) {
      clearArmed=true
      clearPractice.textContent='Confirm clear for this profile'
      restoreArmed=deleteArmed=false
      updateDraftUI('This permanently clears this profile’s browser practice, saved drafts, private draft copies, study settings and local notebook. The answer in this form stays visible.' + (synced ? ' Queued changes and cloud copies remain and may return on sync.' : ''))
      return
    }
    resetDraftArms()
    if (clearPracticeStore()) {
      window.hpDraftRecovery?.refresh?.()
      savedDraft=null
      recordedText=null
      if (pick) missedResponse=null
      hideFeedback()
      const onwardStep=find('#onward')
      if (onward) onwardStep.textContent='Complete to unlock'
      else onwardStep.innerHTML='<a href="'+courseUrl+'">Course overview →</a>'
      find('#mark').after(onwardStep)
      find('#mark').textContent=''
      updateDraftUI('Browser practice and private draft copies cleared for this profile. The answer in this form stays visible.')
      updateStorageNote()
    } else {
      updateDraftUI('Practice data could not be cleared because browser storage is unavailable.')
    }
  }

  function numericUnitGuidance(response) {
    const expected = short ? canonicalNumber(e.solution) : null
    if (!expected) return ''
    const match = response.trim().match(/^([+-]?\d+(?:\.\d+)?)\s*([\p{L}%°/ ]+)$/u)
    if (!match || !match[2]) return ''
    const actual = canonicalNumber(match[1])
    if (actual !== expected) return ''
    return 'The number matches, but this task asks for the number only. Remove the extra unit or letters, then check again.'
  }
  function nextStep(guide, suggestion) {
    if (!suggestion) return ''
    const {id, hint, label} = suggestion
    const target = id && list.find(item=>item.id===id)
    const link = target ? ' <a href="'+url(id)+'#task">'+escape(label)+' “'+escape(target.title)+'” →</a>' : ''
    return '<p class="guide-next"><strong>'+escape(guide)+'</strong> · '+escape(hint)+link+'</p>'
  }
  function lessonTwist() {
    return window.hpLessonTwists?.find(item => revision && item.path === path.id &&
      item.lesson === l.id && item.exercise === e.id && item.revision === revision)
  }
  function workedExplanation(twist) {
    if (!twist || !Array.isArray(twist.steps) || !twist.steps.length) return ''
    const tank = e.id === 'ge01-tank-change-checkpoint' && e.solution === '900'
    return `<details class="tank-steps worked-explanation"><summary>See why</summary>
      <p class="worked-progress" role="status">Step 1 of ${twist.steps.length}</p>
      <ol>${twist.steps.map((step, index) => `<li class="worked-step"${index ? ' hidden' : ''}><span>${escape(step)}</span>${tank ? `<span class="worked-tank" data-tank-step="${index}" aria-hidden="true"><span></span></span>` : ''}</li>`).join('')}</ol>
      <button type="button" class="btn worked-next"${twist.steps.length < 2 ? ' hidden' : ''}>Next step</button>
    </details>`
  }
  function bindWorkedExplanation() {
    const panel = result.querySelector('.worked-explanation')
    if (!panel) return
    const steps = [...panel.querySelectorAll('.worked-step')]
    const progress = panel.querySelector('.worked-progress')
    const next = panel.querySelector('.worked-next')
    let visible = 1
    progress.setAttribute('aria-label', `${progress.textContent}. ${steps[0].textContent}`)
    next.onclick = () => {
      if (visible >= steps.length) return
      steps[visible++].hidden = false
      progress.textContent = `Step ${visible} of ${steps.length}`
      progress.setAttribute('aria-label', `${progress.textContent}. ${steps[visible - 1].textContent}`)
      if (visible === steps.length) {
        next.setAttribute('aria-disabled', 'true')
        next.textContent = 'Steps complete'
      }
    }
    panel.addEventListener('keydown', event => {
      if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') event.stopPropagation()
    })
  }
  function showLessonTwist(onwardStep) {
    onwardStep.parentElement.querySelector('.lesson-twist')?.remove()
    const twist = lessonTwist()
    if (!twist) return
    const panel = document.createElement('section')
    panel.className = 'lesson-twist'
    panel.innerHTML = `<button type="button" class="btn" aria-controls="lesson-twist-content" aria-expanded="false">Try a twist</button>
      <div id="lesson-twist-content" hidden>
        <p>Optional · no credit or points</p>
        <p id="lesson-twist-prompt"><strong>${escape(twist.prompt)}</strong></p>
        <div class="twist-choices" role="group" aria-labelledby="lesson-twist-prompt">${twist.choices.map(choice => `<button type="button" class="btn" aria-pressed="false">${escape(choice)}</button>`).join('')}</div>
        <p role="status" aria-live="polite" aria-atomic="true" class="twist-feedback"></p>
      </div>`
    const toggle = panel.querySelector('button')
    const content = panel.querySelector('#lesson-twist-content')
    const feedback = panel.querySelector('.twist-feedback')
    const choices = [...panel.querySelectorAll('.twist-choices button')]
    toggle.onclick = () => {
      content.hidden = !content.hidden
      toggle.setAttribute('aria-expanded', String(!content.hidden))
      toggle.textContent = content.hidden ? 'Try a twist' : 'Close twist'
    }
    choices.forEach((choice, index) => choice.onclick = () => {
      choices.forEach(button => button.setAttribute('aria-pressed', String(button === choice)))
      const correct = index === twist.correct
      feedback.textContent = (correct ? 'Correct. ' : 'Try again. ') + twist.replies[index]
      feedback.dataset.correct = String(correct)
    })
    panel.addEventListener('keydown', event => {
      if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') event.stopPropagation()
    })
    onwardStep.after(panel)
  }
  function markDone(kind) {
    if (window.hpAccess(paths,read()).get(l.id)?.required) {
      result.textContent='Your progress changed. Reopen the path to continue from the first unfinished lesson.'
      return
    }
    const {saved, previous, stars, guide, suggestion, state}=recordProgress(l.id, kind, revision, paths, path.slug, catalog)
    if (!saved) {
      result.dataset.outcome='retry'
      result.innerHTML='<strong>Could not save practice</strong><p>Browser storage is unavailable. Your response is still here. Allow storage or free some space, then try recording again.</p>'
      return
    }
    const progress = window.hpAccess(paths, state)
    const done = item => progress.get(item.id)?.done
    const milestone = previous ? 'Practice already recorded'
      : lessons.every(done) ? (course.project ? 'Project complete' : 'Course complete')
      : chapter.lessons.every(done) ? 'Chapter complete' : 'Lesson complete'
    const onwardStep = find('#onward')
    onwardStep.innerHTML = (onward && suggestion?.id!==onward.id ? '<span>'+escape(onward.title)+'</span>' : '')+
      '<a class="btn btn-primary" href="'+nextLink+'">'+nextLabel+' →</a>'
    feedbackActions.after(onwardStep)
    evaluation=null
    recordedText = currentRaw()
    const recording = document.activeElement === record
    record.disabled=true
    record.hidden=true
    feedbackActions.hidden=true
    find('#mark').textContent=progressLabel(kind)
    const label=kind==='checked'?'checked practice':'self-review'
    result.dataset.outcome='recorded'
    const heading = '<strong class="good">✓ '+milestone+'</strong>'
    const receipt = '<p>Recorded on this device. '+(synced ? 'Your profile keeps this practice when synced. It carries no school credit.' : 'This '+label+' counts as local practice only.')+'</p>'+
      '<p class="practice-detail">'+stars+'</p>'
    const review = prose(e.feedback)
    const tip = nextStep(guide, suggestion)
    result.innerHTML = heading + review + receipt + tip
    // Keep the milestone and Next together when the repeated explanation would push them apart.
    const header = document.getElementById('site-header').getBoundingClientRect().bottom
    if (onwardStep.getBoundingClientRect().bottom - result.getBoundingClientRect().top > innerHeight - header - 24) {
      result.innerHTML = heading + receipt + fold('Review feedback', review + tip)
      if (onward && suggestion?.id===onward.id) {
        const title = document.createElement('span')
        title.textContent = onward.title
        onwardStep.prepend(title)
      }
    }
    if (kind === 'checked') showLessonTwist(onwardStep)
    if (recording) find('#onward a').focus({preventScroll:true})
    // Centering the next link can put the completion heading behind the sticky header.
    const start = result.getBoundingClientRect().top - header - 12
    const end = onwardStep.getBoundingClientRect().bottom - window.innerHeight + 12
    if (end > 0 || start < 0) window.scrollBy({top:Math.max(end, Math.min(0, start)), behavior:'instant'})
  }
  record.onclick=()=>{
    if (writing && !reviewed()) return
    if (evaluation==='checked') markDone('checked')
    else if (evaluation==='reviewed') markDone('self-reviewed')
  }
  form.addEventListener('keydown',event=>{
    if ((event.ctrlKey||event.metaKey) && event.key==='Enter') {
      event.preventDefault()
      noteCaret()
      form.requestSubmit()
    }
  })
  form.onsubmit=async event=>{
    event.preventDefault()
    noteCaret()
    resetDraftArms()
    const raw=currentRaw()
    const response=responseForCheck()
    if (pick && evaluation==='checked' && response===e.solution) {
      result.scrollIntoView({block:'nearest',behavior:'instant'})
      return
    }
    hideFeedback()
    if (!response || (multiline && !raw.trim())) {
      showFeedback('<strong class="bad">Enter a response first</strong><p>Nothing was checked or recorded. Use Edit answer to return to the same field.</p>',{edit:true})
      return
    }
    let passed = response===e.solution
    if (multiline) {
      if ((code || writing) && unchangedStarter(raw)) {
        showFeedback('<strong>Change the starter before checking your work.</strong>',{edit:true})
        return
      }
      const run = new AbortController()
      pending = run
      const cancel = ()=>run.abort()
      signal.addEventListener('abort',cancel,{once:true})
      result.textContent = code ? 'Running tests…' : 'Checking your work…'
      try {
        let output
        if (code) {
          const {execute} = await import('/execution.js')
          run.signal.throwIfAborted()
          const actual = await execute(e,raw,run.signal)
          const trim = value => value.replace(/[\r\n]+$/, '')
          passed = trim(actual)===trim(e.expected)
          output = 'Expected\n'+e.expected+'\n\nActual\n'+(actual || '(no output)')
        } else {
          // Load the shared Rust grader only for simulations and written work.
          const {default:init,assess} = await import('/gpui/hall.js')
          await init()
          const report = JSON.parse(assess(JSON.stringify(e),raw,''))
          passed = report.pass
          output = report.output
        }
        if (run.signal.aborted || raw!==currentRaw()) return
        if (!passed) {
          missedResponse = response
          showFeedback('<strong class="bad">Try again</strong>'+block(output),{hint:true,edit:true})
          return
        }
        if (writing) {
          evaluation='reviewed'
          record.textContent='Record self-review'
          record.disabled=!reviewed()
          showFeedback('<strong>Review your draft</strong>'+prose(output)+'<p>Confirm each criterion above before recording this self-review.</p>',{record:true,edit:true})
          return
        }
      } catch (err) {
        if (!run.signal.aborted) showFeedback('<strong>Check could not finish</strong>'+block(err.message || err),{edit:true})
        return
      } finally {
        signal.removeEventListener('abort',cancel)
        if (pending===run) pending=null
      }
    }
    finishCheck(response, passed)
  }
  function finishCheck(response, passed, reveal=true) {
    if (passed) {
      if (pick) setHint(false)
      const recovered = missedResponse !== null && missedResponse !== response
      missedResponse = null
      evaluation='checked'
      record.textContent='Record practice'
      record.disabled=false
      const recovery = recovered ? '<p class="recovery-note">You revised your answer and got it right.</p>' : ''
      const explanation = workedExplanation(lessonTwist())
      showFeedback('<strong class="good">Correct</strong>'+recovery+prose(e.feedback)+explanation+'<p>Record your practice to save this result.</p>',{record:true},reveal)
      bindWorkedExplanation()
      return
    }
    evaluation=null
    const unitGuidance=numericUnitGuidance(response)
    const numericFormatError = short && canonicalNumber(e.solution) !== null && canonicalNumber(response) === null
    if (!unitGuidance && !numericFormatError) missedResponse = response
    const tankStep = intro && e.solution==='900' && (
      response==='740' ? 'You found the 740 litres left after pumping. What happens when you add 160 litres?'
      : response==='540' ? 'The pump removed 540 litres. Subtract that from the starting amount, then add the refill.' : '')
    const guidance=unitGuidance || tankStep || (intro
      ? 'Work out how much the pump removes in all 12 minutes. Then add the refill just once.'
      : order
        ? 'Check each step and its position.'
        : pick ? 'Choose another answer to try again.'
          : 'Check the format in the task or open the hint for a starting point.')
    if (pick && e.hint) setHint(true)
    showFeedback('<strong class="bad">Try again</strong><p>'+escape(guidance)+'</p>',{hint:true,edit:!pick},reveal)
  }

  const speak=find('#speak-task'), speechNote=find('#speech-note')
  let speaking=false
  const canSpeak='speechSynthesis' in window && 'SpeechSynthesisUtterance' in window
  function localVoice() {
    if (!canSpeak) return null
    try {
      const voices = speechSynthesis.getVoices().filter(voice=>voice.localService===true)
      return voices.find(voice=>/^en(-|$)/i.test(voice.lang)) || null
    } catch { return null }
  }
  function resetSpeechButton() {
    speaking=false
    speak.setAttribute('aria-pressed','false')
    speak.textContent='Read task aloud'
  }
  function updateSpeechControl() {
    if (!canSpeak) {
      speak.disabled=true
      speechNote.textContent='Speech is unavailable in this browser.'
      return
    }
    const voice=localVoice()
    speak.disabled=!voice
    speechNote.textContent=voice?'Uses a local voice.':'No local English voice available.'
  }
  speak.onclick=()=>{
    if (!canSpeak) return
    if (speaking || speechSynthesis.speaking) {
      speechSynthesis.cancel()
      resetSpeechButton()
      return
    }
    const voice=localVoice()
    if (!voice) {
      updateSpeechControl()
      return
    }
    const text=find('#prompt').innerText.replace(/\s+/g,' ').trim()
    if (!text) return
    const utterance=new SpeechSynthesisUtterance(text)
    utterance.voice=voice
    utterance.onend=resetSpeechButton
    utterance.onerror=resetSpeechButton
    speechSynthesis.cancel()
    speechSynthesis.speak(utterance)
    speaking=true
    speak.setAttribute('aria-pressed','true')
    speak.textContent='Stop reading'
  }
  if (canSpeak && speechSynthesis.addEventListener) speechSynthesis.addEventListener('voiceschanged',updateSpeechControl,{signal})
  window.addEventListener('pagehide',()=>{if(canSpeak) speechSynthesis.cancel()},{once:true,signal})
  updateSpeechControl()

  window.HallPass.unsaved = hasUnsavedWork
  signal.addEventListener('abort', () => {
    if (canSpeak) speechSynthesis.cancel()
    delete window.HallPass.unsaved
    window.onbeforeunload = null
  })
  window.onbeforeunload=event=>{
    if (!hasUnsavedWork()) return undefined
    event.preventDefault()
    event.returnValue=''
    return ''
  }
  updateDraftUI(existingDraft?'A saved draft is available. Restore it only if it is yours.':'')
}
main.addEventListener('click',event=>{
  const link=event.target.closest('a[href^="#"]')
  if (!link || !main.contains(link)) return
  const target=main.querySelector(link.getAttribute('href'))
  // Native fragment navigation may already have moved focus, followed by Tab.
  if (target) setTimeout(()=>{
    if (document.activeElement === link && location.hash === link.hash) target.focus({preventScroll:true})
  },0)
})
// History can restore scroll but leave focus on the old landmark.
// Only move that stale focus, never a control the learner has reached.
window.addEventListener('hashchange',event=>{
  if (location.href !== event.newURL) return
  const from=new URL(event.oldURL).hash
  const to=location.hash
  if (!((from==='#task' && to==='#lesson-start') || (from==='#lesson-start' && to==='#task'))) return
  if (document.activeElement === find(from)) find(to)?.focus({preventScroll:true})
},{signal})
function loadError(error) {
  if (signal.aborted) return
  main.innerHTML=`<section class="load-error">
    <h1>Lesson unavailable</h1>
    <p>The lesson or its data could not be opened. Try loading it again or choose a lesson from the curriculum.</p>
    <p class="error-detail">${escape(error?.message || 'Unknown error')}</p>
    <div class="load-actions"><button type="button" class="btn btn-primary" id="retry-lesson">Try again</button><a class="btn" href="/curriculum">Browse curriculum</a></div>
  </section>`
  find('#retry-lesson').onclick=()=>{
    main.innerHTML='<div role="status">Opening your lesson…</div>'
    open().then(() => {
      if (!signal.aborted) find('#lesson-start')?.focus()
    }).catch(loadError)
  }
  find('#retry-lesson').focus()
}
open().catch(loadError)
})
