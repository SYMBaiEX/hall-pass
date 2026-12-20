;(() => {
  const hosted = document.body.hasAttribute('data-hosted')
  const labEnabled = hosted && document.body.hasAttribute('data-cloud-lab')
  const actor = document.body.dataset.actor
  window.hpKey = key => actor ? key + '.' + actor : key
  // Sync needs the entire catalog to interpret changes from another device.
  // Only the reader and workspace filter it to this profile's local installs.
  const libraryKey = window.hpKey('hallpass.library.v1')
  function installedIds() {
    const ids = JSON.parse(localStorage.getItem(libraryKey) || '[]')
    if (!Array.isArray(ids) || ids.some(id => typeof id !== 'string')) throw Error('Invalid library')
    return new Set(ids)
  }
  function installed(paths) {
    if (!hosted) return paths // The classroom pilot serves its own assigned catalog.
    try {
      const ids = installedIds()
      return paths.filter(path => ids.has(path.id))
    } catch {
      return []
    }
  }
  async function changeInstall(path, add) {
    if (!hosted || !actor || !path?.id) throw Error('A signed-in profile is required')
    if (!add && 'caches' in window) {
      const { removePath } = await import('/offline.js')
      await removePath(path.id)
    }
    const ids = installedIds()
    if (add) ids.add(path.id)
    else ids.delete(path.id)
    localStorage.setItem(libraryKey, JSON.stringify([...ids]))
    window.dispatchEvent(new Event('hp-library-change'))
  }
  window.hpLibrary = { installed, installedIds, changeInstall }
  addEventListener('storage', event => {
    if (event.key === libraryKey) window.dispatchEvent(new Event('hp-library-change'))
  })
  // The GPUI count and printable certificate use the same completion rule.
  window.hpCertificateDate = (rows, state, access, name) => {
    if (!name?.trim() || name.includes('@') || !rows.length || !rows.every(row => access.get(row.id)?.done)) return NaN
    // Use each exercise's first pass. A repeat must not move the completion date.
    return Math.max(...rows.map(row => {
      if (!row.revision || state.versions?.[row.id] !== row.revision) return NaN
      const status = state.statuses?.[row.id]
      const stamp = status?.firstAt || status?.at
      return typeof stamp === 'string' ? Date.parse(stamp) : NaN
    }))
  }
  let identity
  let provider = document.body.dataset.provider || 'unknown'
  const providerLabel = () => identity?.providerLabel(provider) || 'Original sign-in method'
  window.hpIdentityLabel = () => providerLabel() + (actor ? ' · ' + actor.slice(0, 8) : '')
  const returnTo = () => location.pathname + location.search + location.hash
  function signInURL() {
    if (identity) return identity.resumeURL(actor, provider, returnTo())
    // Identity is loaded asynchronously. Preserve the return route during startup.
    const query = new URLSearchParams({ resume: actor, method: provider })
    if (returnTo().length <= 512) query.set('next', returnTo())
    return '/api/auth/login?' + query
  }
  function paintIdentity() {
    const label = window.hpIdentityLabel()
    for (const el of document.querySelectorAll('[data-signin-method]')) el.textContent = label
    for (const el of document.querySelectorAll('[data-resume]')) {
      el.href = signInURL()
      el.hidden = cloudDetail.state !== 'signin'
    }
    for (const el of document.querySelectorAll('[data-switch-account]')) {
      const query = new URLSearchParams({ next: '/dashboard' })
      if (provider !== 'unknown' && provider !== 'oidc') query.set('method', provider)
      el.href = '/api/auth/login?' + query
      el.hidden = cloudDetail.state === 'signin'
    }
    for (const el of document.querySelectorAll('[data-delete-account]')) {
      if (/^[a-f0-9]{64}$/.test(actor)) el.href = '/delete-account?' + new URLSearchParams({ resume: actor, method: provider })
    }
  }
  const cloudStates = new Set(['offline', 'syncing', 'synced', 'error', 'signin', 'reload', 'paused', 'billing'])
  let cloudDetail = { state: hosted && actor ? 'syncing' : 'offline', pending: 0 }
  const pendingText = () => cloudDetail.pending === 1 ? '1 change pending' : cloudDetail.pending + ' changes pending'
  function cloudStateText() {
    if (cloudDetail.state === 'syncing') return 'Syncing…'
    if (cloudDetail.state === 'synced') return cloudDetail.pending ? pendingText() : 'Synced'
    if (cloudDetail.state === 'offline') return cloudDetail.pending ? 'Offline · ' + pendingText() : 'Offline'
    if (cloudDetail.state === 'signin') return 'Sign in to sync'
    if (cloudDetail.state === 'billing') return 'Check Cloud plan'
    if (cloudDetail.state === 'paused') return 'Sync paused'
    if (cloudDetail.state === 'reload') return 'Reload to retry sync'
    if (cloudDetail.conflicts) return 'Drafts need review'
    return 'Sync unavailable'
  }
  function cloudDetailText() {
    if (cloudDetail.state === 'syncing') return 'Updating progress, drafts and study preferences.'
    if (cloudDetail.state === 'synced') return cloudDetail.pending ? 'Some changes are still waiting to upload.' : 'Progress, drafts and study preferences are up to date.'
    if (cloudDetail.state === 'offline') return 'Changes are saved in this browser and will upload when the connection returns.'
    if (cloudDetail.state === 'signin') return 'Sync paused. Sign in to this profile in a new tab, then return here. Local changes stay in this browser.'
    if (cloudDetail.state === 'billing') return 'Changes stay on this device. Check your plan, then reload to resume sync.'
    if (cloudDetail.state === 'paused') return 'The server asked us to wait. Changes stay in this browser. Sync will retry automatically.'
    if (cloudDetail.state === 'reload') return 'The server could not accept this sync request. Reload this tab. Your saved changes stay in this browser. If it happens again, contact support before clearing site data.'
    if (cloudDetail.conflicts) return 'Compare the saved versions and choose what to keep.'
    return 'Cloud sync is unavailable. Local work still stays in this browser.'
  }
  let downloadsReady = false
  async function checkOfflineDownloads() {
    try {
      const { offlineReady } = await import('/offline.js')
      downloadsReady = await offlineReady()
      paintCloudUI()
    } catch {}
  }
  function paintCloudUI() {
    paintIdentity()
    const prompt = document.getElementById('hp-resume')
    if (prompt) prompt.hidden = cloudDetail.state !== 'signin'
    document.getElementById('hp-user')?.setAttribute('aria-label', 'Account menu, ' + cloudStateText())
    for (const el of document.querySelectorAll('[data-cloud-state]')) el.textContent = cloudStateText()
    for (const el of document.querySelectorAll('[data-cloud-detail]')) el.textContent = cloudDetailText()
    for (const el of document.querySelectorAll('[data-cloud-dot]')) el.dataset.state = cloudDetail.state
    const enabled = downloadsReady
    for (const button of document.querySelectorAll('[data-cloud-offline]')) {
      const box = button.closest('[data-cloud-ui]')
      const trust = box?.querySelector('[data-cloud-trust]')
      if (enabled) {
        button.disabled = true
        button.textContent = 'Offline downloads on'
        if (trust) {
          trust.checked = true
          trust.disabled = true
        }
      } else if (hosted && !installedCount()) {
        button.disabled = true
        button.textContent = 'Install a path first'
        if (trust) trust.disabled = true
      } else if (!button.dataset.busy) {
        if (trust) trust.disabled = false
        button.disabled = !trust?.checked
        if (!button.dataset.failed) button.textContent = 'Enable offline downloads'
      }
    }
  }
  function installedCount() {
    try { return installedIds().size } catch { return 0 }
  }
  addEventListener('hp-library-change', () => {
    downloadsReady = false
    for (const box of document.querySelectorAll('[data-cloud-ui]')) {
      const button = box.querySelector('[data-cloud-offline]')
      if (!button || button.dataset.busy) continue
      delete button.dataset.failed
      const trust = box.querySelector('[data-cloud-trust]')
      if (trust) trust.checked = false
      const note = box.querySelector('[data-cloud-note]')
      if (note) note.textContent = offlineNote
    }
    paintCloudUI()
    if ('caches' in window && navigator.serviceWorker?.controller) checkOfflineDownloads()
  })
  window.addEventListener('hp-cloud-status', event => {
    const detail = event.detail || {}
    if (!cloudStates.has(detail.state)) return
    if (detail.pending > 0 || (detail.state === 'synced' && (cloudDetail.pending || cloudDetail.state !== 'synced'))) {
      identity?.rememberAccount(actor, provider, detail.pending > 0)
    }
    if (detail.state === 'synced') window.dispatchEvent(new Event('hp-auth-restored'))
    cloudDetail = {
      state: detail.state,
      conflicts: detail.conflicts || 0,
      pending: Number.isFinite(detail.pending) ? Math.max(0, Math.floor(detail.pending)) : 0,
    }
    paintCloudUI()
  })
  window.hpRequireSignIn = () => {
    window.dispatchEvent(new Event('hp-auth-required'))
    cloudDetail.state = 'signin'
    paintCloudUI()
  }
  // Re-run interrupted reads in place. Never replay a form submission here.
  window.hpFetchStudy = async (path, { signal, waiting } = {}) => {
    let response = await fetch(path, { signal })
    while (hosted && actor && response.status === 401) {
      signal?.throwIfAborted()
      window.hpRequireSignIn()
      waiting?.(true)
      await new Promise((resolve, reject) => {
        const abort = () => reject(signal.reason)
        const resume = () => {
          signal?.removeEventListener('abort', abort)
          resolve()
        }
        signal?.addEventListener('abort', abort, { once: true })
        addEventListener('hp-auth-restored', resume, { signal, once: true })
      })
      waiting?.(false)
      response = await fetch(path, { signal })
    }
    return response
  }
  const offlineNote = 'Only installed paths are downloaded. Removing downloads keeps your progress and drafts.'
  const cloudControls = `
    <div class="hp-profile-method"><strong data-signin-method></strong> <a data-switch-account>Switch account</a></div>
    <div class="hp-cloud-line"><span class="hp-cloud-dot" data-cloud-dot aria-hidden="true"></span><strong data-cloud-state>Syncing…</strong></div>
    <p data-cloud-detail></p>
    <div class="hp-cloud-actions"><a href="/billing" target="_blank" rel="noopener">Cloud plan ↗</a><a data-resume target="_blank" rel="noopener" hidden>Sign in again ↗</a></div>
    <div class="hp-cloud-actions"><button type="button" data-draft-recovery hidden>Review draft conflicts</button></div>
    <p class="hp-cloud-note">Anyone using this browser profile can read saved lessons and drafts. Use a private device with sign-in and encryption.</p>
    <label class="hp-cloud-trusted"><input type="checkbox" data-cloud-trust> <span>This is a trusted private device</span></label>
    <div class="hp-cloud-actions">
      <button type="button" data-cloud-offline disabled>Enable offline downloads</button>
      ${labEnabled ? '<a href="/lab">Open cloud lab</a>' : ''}
    </div>
    <p class="hp-cloud-note" data-cloud-note>${offlineNote}</p>`
  function bindCloudUI(root = document) {
    for (const ui of root.querySelectorAll('[data-cloud-ui]')) ui.hidden = false
    for (const box of root.querySelectorAll('[data-cloud-controls]')) {
      if (!box.innerHTML.trim()) box.innerHTML = cloudControls
    }
    for (const trust of root.querySelectorAll('[data-cloud-trust]')) {
      if (trust.dataset.bound) continue
      trust.dataset.bound = '1'
      trust.addEventListener('change', () => {
        const box = trust.closest('[data-cloud-ui]')
        const button = box?.querySelector('[data-cloud-offline]')
        if (button) {
          delete button.dataset.failed
          button.textContent = 'Enable offline downloads'
          button.disabled = !trust.checked
        }
      })
    }
    for (const button of root.querySelectorAll('[data-cloud-offline]')) {
      if (button.dataset.bound) continue
      button.dataset.bound = '1'
      button.addEventListener('click', async () => {
        const box = button.closest('[data-cloud-ui]')
        const note = box?.querySelector('[data-cloud-note]')
        button.dataset.busy = '1'
        button.disabled = true
        button.textContent = 'Preparing downloads…'
        try {
          const { enableOffline, offlineReady } = await import('/offline.js')
          if (typeof enableOffline !== 'function') throw Error('Offline module unavailable')
          const result = await enableOffline(detail => {
            if (detail?.total) {
              const phase = typeof detail.phase === 'string' ? detail.phase + ' ' : ''
              button.textContent = 'Downloading ' + phase + Math.min(detail.done || 0, detail.total) + ' of ' + detail.total + '…'
            }
          })
          downloadsReady = await offlineReady()
          delete button.dataset.failed
          delete button.dataset.busy
          button.textContent = 'Offline downloads on'
          if (note) {
            note.textContent = !downloadsReady ? 'Your library changed. Download again to include new paths.'
              : Number.isInteger(result?.lessons)
              ? 'Saved ' + result.lessons + ' lessons in this browser. Remove downloads in Settings.'
              : 'Offline lessons are ready in this browser. Remove downloads in Settings.'
          }
        } catch {
          delete button.dataset.busy
          button.dataset.failed = '1'
          button.disabled = false
          button.textContent = 'Retry offline setup'
          if (note) note.textContent = 'Offline downloads could not be prepared. Cloud sync and local practice are unaffected.'
        }
        paintCloudUI()
      })
    }
    for (const control of root.querySelectorAll('[data-cloud-menu]')) {
      if (control.dataset.bound) continue
      control.dataset.bound = '1'
      const panel = document.getElementById(control.getAttribute('aria-controls'))
      if (!panel) continue
      const show = open => {
        control.setAttribute('aria-expanded', String(open))
        panel.hidden = !open
      }
      control.addEventListener('click', () => show(panel.hidden))
      control.addEventListener('keydown', event => {
        if (event.key === 'Escape' && !panel.hidden) {
          event.stopPropagation()
          show(false)
          control.focus()
        }
      })
      panel.addEventListener('keydown', event => {
        if (event.key === 'Escape') {
          event.stopPropagation()
          show(false)
          control.focus()
        }
      })
      document.addEventListener('pointerdown', event => {
        if (!panel.hidden && !event.target.closest('[data-cloud-ui]')) show(false)
      })
    }
    paintCloudUI()
  }
  window.addEventListener('hp-offline-cleared', () => {
    downloadsReady = false
    for (const trust of document.querySelectorAll('[data-cloud-trust]')) {
      trust.checked = trust.disabled = false
    }
    for (const note of document.querySelectorAll('[data-cloud-note]')) {
      note.textContent = 'Downloads removed. Local drafts and queued edits stay in this browser.'
    }
    paintCloudUI()
  })
  const syncKeys = new Set([
    window.hpKey('hallpass.practice.v1'),
    window.hpKey('hallpass.desk.v1'),
    window.hpKey('hallpass.reading.large'),
  ])
  let syncTimer = 0
  function queueCloudSync() {
    if (!(hosted && actor)) return
    clearTimeout(syncTimer)
    syncTimer = setTimeout(() => {
      window.hpCloudReady?.then(cloud => cloud?.localChange()).catch(() => {})
    }, 650)
  }
  if (hosted && actor) {
    const bar = document.createElement('aside')
    bar.id = 'hp-resume'
    bar.hidden = true
    bar.innerHTML = `<span role="status">Sync paused · <strong data-signin-method></strong></span>
      <a data-resume target="_blank" rel="noopener" hidden>Sign in again ↗</a>
      <button type="button">Retry sync</button>`
    bar.querySelector('button').onclick = async () => {
      const cloud = await window.hpCloudReady
      if (cloud?.db) return window.hpSyncNow()
      // No IndexedDB or cloud client. Confirm identity before retrying reads.
      try {
        const res = await fetch('/api/me', {
          method:'POST', headers:{'Content-Type':'application/json'}, body:JSON.stringify({actor}),
        })
        if (!res.ok || (await res.json()).actor !== actor) return
        window.dispatchEvent(new Event('hp-auth-restored'))
        window.dispatchEvent(new CustomEvent('hp-cloud-status', { detail: { state: 'error' } }))
      } catch {}
    }
    document.body.append(bar)
    addEventListener('hp-cloud-provider', ({detail}) => {
      if (detail.actor !== actor || !detail.provider || detail.provider === 'unknown') return
      provider = document.body.dataset.provider = detail.provider
      identity?.rememberAccount(actor, provider)
      paintIdentity()
    })
    import('/identity.js').then(module => {
      identity = module
      const prior = identity.recentAccounts().find(item => item.actor === actor)
      if (provider === 'unknown' && prior) provider = document.body.dataset.provider = prior.provider
      identity.rememberAccount(actor, provider, cloudDetail.pending > 0 || undefined)
      paintIdentity()
      window.dispatchEvent(new Event('hp-identity-ready'))
    }).catch(() => {})
    // The SPA and graphics workspace update history without a full navigation.
    document.addEventListener('click', event => {
      const link = event.target.closest?.('[data-resume]')
      if (link) link.href = signInURL()
    })
    if ('caches' in window && navigator.serviceWorker?.controller) checkOfflineDownloads()
    window.hpLocalChange = queueCloudSync
    if (!window.hpCloudReady) {
      window.hpCloudReady = import('/cloud.js')
        .then(cloud => {
          if (typeof cloud.startCloud !== 'function') throw Error('Cloud module unavailable')
          return cloud.startCloud()
        })
        .catch(() => {
          window.dispatchEvent(new CustomEvent('hp-cloud-status', { detail: { state: 'error', pending: 0 } }))
        })
    }
    if (!window.hpCloudStorageHook && 'Storage' in window) {
      try {
        window.hpCloudStorageHook = true
        const write = Storage.prototype.setItem
        const remove = Storage.prototype.removeItem
        const watched = (target, name) => {
          try {
            if (target === window.localStorage && syncKeys.has(String(name))) queueCloudSync()
          } catch {}
        }
        Storage.prototype.setItem = function (name, value) {
          const result = write.apply(this, arguments)
          watched(this, name)
          return result
        }
        Storage.prototype.removeItem = function (name) {
          const result = remove.apply(this, arguments)
          watched(this, name)
          return result
        }
      } catch {
        window.hpCloudStorageHook = false
      }
    }
    if (document.getElementById('workspace-loading') && !document.querySelector('link[href="/base.css"]')) {
      const style = document.createElement('link')
      style.rel = 'stylesheet'
      style.href = '/base.css'
      document.head.prepend(style)
    }
    bindCloudUI()
  }
  if (actor) {
    // A sign-out in another tab also closes an open lesson here.
    if ('BroadcastChannel' in window) {
      window.hpSession = new BroadcastChannel('hallpass.session')
      window.hpSession.onmessage = ({data}) => {
        if (data?.type === 'logout' && data.actor === actor) {
          window.hpStopCloud?.()
          location.replace('/')
        }
      }
    }
    window.addEventListener('pageshow', event => {
      if (event.persisted) location.reload()
    })
  }
  // One frontier per subject. Old credits survive a gap, but cannot bridge it.
  window.hpAccess = (paths, state) => {
    const completed = new Set(Array.isArray(state?.completed) ? state.completed : [])
    const access = new Map()
    for (const path of paths) {
      let required = null
      for (const course of path.courses) for (const chapter of course.chapters) {
        for (const lesson of chapter.lessons) {
          const saved = state?.versions?.[lesson.id]
          const done = completed.has(lesson.id) && (!saved || saved === lesson.revision)
          access.set(lesson.id, {required, done, revision: lesson.revision})
          if (!done && !required) required = lesson
        }
      }
    }
    return access
  }
  function practiceDate(date) {
    const pad = n => String(n).padStart(2, '0')
    return [date.getFullYear(), pad(date.getMonth()+1), pad(date.getDate())].join('-')
  }
  // Match Profile::goal on Mac. Zero means the default until a learner chooses a goal.
  window.hpStudyGoal = value => {
    const days = Number(value)
    return Number.isInteger(days) && days > 0 ? Math.min(days, 7) : 3
  }
  // Use local calendar days on both the profile and the GPUI dashboard.
  window.hpStudyWeek = (state, today = new Date()) => {
    const days = new Set(Array.isArray(state.practiceDays) ? state.practiceDays : [])
    for (const entry of Object.values(state.statuses || {})) {
      if (entry?.at) days.add(practiceDate(new Date(entry.at)))
      if (entry?.firstAt) days.add(practiceDate(new Date(entry.firstAt)))
    }
    const date = offset => new Date(today.getFullYear(), today.getMonth(), today.getDate() + offset)
    const practiced = offset => offset <= 0 && days.has(practiceDate(date(offset)))
    const todayIndex = (today.getDay() + 6) % 7
    const week = Array.from({ length: 7 }, (_, i) => practiced(i - todayIndex))
    const start = week[todayIndex] ? 0 : -1
    let streak = 0
    while (practiced(start - streak)) streak++
    return { week, todayIndex, streak }
  }
  window.hpWatchStudyDay = (refresh, signal) => {
    let day = practiceDate(new Date())
    const check = () => {
      const current = practiceDate(new Date())
      if (day === current) return
      day = current
      refresh()
    }
    addEventListener('focus', check, {signal})
    document.addEventListener('visibilitychange', check, {signal})
    const timer = setInterval(check, 30000)
    signal?.addEventListener('abort', () => clearInterval(timer), {once:true})
  }
  window.hpPassedOn = (state, id, date, access) =>
    window.hpDailyStars({...state, completed:[id]}, date, access) > 0
  window.hpDailyStars = (state, date = new Date(), access) => {
    const today = practiceDate(date)
    const reviews = state.reviews?.[today] || {}
    const lessons = new Set()
    for (const id of Array.isArray(state.completed) ? state.completed : []) {
      if (access && !access.get(id)?.done) continue
      const status = state.statuses?.[id]
      if ([status?.at, status?.firstAt].some(at => at && practiceDate(new Date(at)) === today) ||
          (typeof reviews[id] === 'string' && reviews[id] === state.versions?.[id])) lessons.add(id)
      if (lessons.size === 3) break
    }
    return lessons.size
  }
  window.hpStarSummary = (count, previous = 0) => {
    return count === 3 && previous < 3 ? 'All 3 stars earned today!' : 'Daily stars · ' + count + ' of 3'
  }
  const validDay = day => typeof day === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(day) &&
      Number.isFinite(Date.parse(day)) && new Date(day).toISOString().slice(0,10) === day
  // A first pass and a review may appear in several ledger fields. Count each
  // dated lesson once, retaining days whose individual submissions are unknown.
  window.hpStudyActivity = (state, now = new Date()) => {
    const recorded = new Map()
    const remember = (day, id) => {
      if (!validDay(day)) return
      if (!recorded.has(day)) recorded.set(day, new Set())
      if (id) recorded.get(day).add(id)
    }
    for (const day of Array.isArray(state.practiceDays) ? state.practiceDays : []) remember(day)
    for (const [id, entry] of Object.entries(state.statuses || {})) {
      for (const stamp of [entry?.firstAt, entry?.at]) {
        if (typeof stamp === 'string' && Number.isFinite(Date.parse(stamp))) {
          remember(practiceDate(new Date(stamp)), id)
        }
      }
    }
    for (const [day, entries] of Object.entries(state.reviews || {})) {
      for (const [id, revision] of Object.entries(entries || {})) {
        if (typeof revision === 'string' && revision) remember(day, id)
      }
    }
    return Array.from({length:365}, (_, i) => {
      const date = practiceDate(new Date(now.getFullYear(), now.getMonth(), now.getDate() - 364 + i))
      const passed = recorded.get(date)?.size || 0
      return {date, submissions:Math.max(passed, Number(recorded.has(date))), passed}
    })
  }
  function bestStreak(state, sortedDays) {
    let best = Number.isSafeInteger(state.bestStreak) ? state.bestStreak : 0
    let streak = 0, previous = -Infinity
    for (const day of sortedDays) {
      if (!validDay(day)) continue
      const stamp = Date.parse(day) / 86400000
      streak = stamp === previous + 1 ? streak + 1 : 1
      best = Math.max(streak, best)
      previous = stamp
    }
    return best
  }
  // The Wasm UI gets totals and one eligible review ID. Dates stay in the ledger.
  // Validate credit against every Marketplace revision, even when only one
  // path is installed here. Recommendations must still be openable locally.
  window.hpRewardFacts = (paths, state, now = new Date(), access = window.hpAccess(paths, state), available = access) => {
    const today = practiceDate(now)
    const monday = new Date(now)
    monday.setDate(now.getDate() - (now.getDay() + 6) % 7)
    const start = practiceDate(monday)
    const days = new Set()
    const week = new Map()
    const first = new Map()
    const latest = new Map()
    const reviewed = new Set()
    let lessonsToday = 0, xpToday = 0
    let lessons = 0, xp = 0, coding = 0, chapters = 0, courses = 0, projects = 0, returning = 0
    const mark = (day, id) => {
      if (!validDay(day)) return
      const other = first.get(id)
      if (other && other !== day) reviewed.add(id)
      if (!other || day < other) first.set(id, day)
      if (day > today) return
      if (!latest.has(id) || latest.get(id) < day) latest.set(id, day)
      days.add(day)
      if (day >= start) {
        if (!week.has(day)) week.set(day, new Set())
        week.get(day).add(id)
      }
    }
    for (const day of Array.isArray(state.practiceDays) ? state.practiceDays : []) {
      if (validDay(day) && day <= today) days.add(day)
    }
    for (const path of paths) for (const course of path.courses) {
      let finished = true
      for (const chapter of course.chapters) {
        let passed = true
        for (const lesson of chapter.lessons) {
          const id = lesson.id
          if (!access.get(id)?.done) {
            passed = false
            continue
          }
          lessons++
          if (state.recalled?.[id] === lesson.revision) reviewed.add(id)
          xp += lesson.xp
          if (['py','js','ts','sql'].includes(lesson.kind)) coding++
          const entry = state.statuses?.[id]
          if (!entry?.at) continue
          const original = practiceDate(new Date(entry.firstAt || entry.at))
          if (original === today) { lessonsToday++; xpToday += lesson.xp }
          mark(original, id)
          if (entry.firstAt) mark(practiceDate(new Date(entry.at)), id)
        }
        if (passed) chapters++
        else finished = false
      }
      if (finished) {
        if (course.project) projects++
        else courses++
      }
    }
    for (const [day, entries] of Object.entries(state.reviews || {})) {
      for (const [id, revision] of Object.entries(entries || {})) {
        const lesson = access.get(id)
        if (lesson?.done && lesson.revision === revision) mark(day, id)
      }
    }
    for (const [day, ids] of week) {
      for (const id of ids) if (first.get(id) < day) returning = 1
    }
    let reviewId = null
    for (const [id, day] of latest) {
      if (day >= today || !available.get(id)?.done || available.get(id).required) continue
      const oldest = latest.get(reviewId)
      if (!oldest || day < oldest || (day === oldest && id < reviewId)) reviewId = id
    }
    const best = bestStreak(state, [...days].sort())
    const stars = [...week.values()].reduce((n, set) => n + Math.min(3, set.size), 0)
    return {
      xp, lessonsToday, xpToday, reviewId, todayCounted: days.has(today),
      counts: [lessons, best, coding, chapters, courses, projects, Math.floor(xp / 150) + 1, days.size, reviewed.size],
      week: [[...days].filter(day => day >= start).length, stars, returning],
    }
  }

  // Same eligibility and priority as Journey::plan in the desktop and Wasm views.
  function questPlan(paths, access, preferredSlug, quests, stars, counted, review) {
    const tips = window.hpRewardRules.guidance
    function frontier(path) {
      for (const course of path.courses) for (const chapter of course.chapters) {
        for (const l of chapter.lessons) {
          const status = access.get(l.id)
          if (!status.done && !status.required) return l.id
        }
      }
      return null
    }
    const preferred = paths.find(path => path.slug === preferredSlug) || paths[0]
    const lesson = (preferred && frontier(preferred)) || review || paths.map(frontier).find(Boolean) || null
    const action = (id, hint) => ({ id, hint, label: id && id === review ? 'Review' : 'Study' })
    const steps = quests.map((q, i) => {
      if (q.count === q.goal) return action(null, q.finished)
      if ((i === 0 && counted) || (i === 1 && stars >= 3)) return action(null, q.paused)
      const id = i === 2 ? review : lesson
      if (id) return action(id, q.hint)
      return action(null, i !== 2 ? tips.empty : counted ? tips.tomorrow : q.paused)
    })
    const [day, star, again] = steps.map(step => step.id)
    let suggestion
    if (again) suggestion = action(review, day && star ? tips.combine : tips.review)
    else if (day || star) suggestion = action(lesson, day && star ? tips.both : star ? tips.star : tips.day)
    else if (quests.every(q => q.count === q.goal)) suggestion = action(null, tips.complete)
    else suggestion = action(null, stars >= 3 ? tips.limit : tips.rest)
    return { steps, suggestion }
  }

  window.hpRewardSnapshot = (catalog, state, now, available) => {
    const access = window.hpAccess(catalog, state)
    const rewards = window.hpRewardFacts(catalog, state, now, access, available)
    return {
      dailyStars: window.hpDailyStars(state, now, access),
      lessonsToday: rewards.lessonsToday, xpToday: rewards.xpToday, rewards,
    }
  }

  window.hpJourney = (paths, state, access = window.hpAccess(paths, state), now = new Date(), preferredSlug = null, catalog = paths) => {
    const rules = window.hpRewardRules
    const {dailyStars: stars, rewards} = window.hpRewardSnapshot(catalog, state, now, access)
    const {counts, week, reviewId, todayCounted} = rewards
    const rank = rules.ranks.findLastIndex(item => counts[0] >= item.goal)
    const quests = rules.quests.map((q, i) => ({ ...q, count: Math.min(week[i], q.goal) }))
    const medals = rules.tracks.map((t, i) => ({
      ...t, count: counts[i], earned: t.goals.filter(goal => counts[i] >= goal).length,
    }))
    let guide = 'wisp'
    try {
      const chosen = JSON.parse(localStorage.getItem(window.hpKey('hallpass.workspace.crew')))?.selected
      if (['wisp','kip','luma','byte','puff','sol'].includes(chosen)) guide = chosen
    } catch {}
    return { guide: guide[0].toUpperCase() + guide.slice(1), rank, lessons: counts[0], stars, quests, medals,
      ...questPlan(paths, access, preferredSlug, quests, stars, todayCounted, reviewId) }
  }

  window.hpMilestones = (before, after) => {
    const rules = window.hpRewardRules
    const events = []
    if (after.rank > before.rank) events.push(after.guide + ' reached ' + rules.ranks[after.rank].name + ' rank')
    after.quests.forEach((q, i) => {
      if (q.count === q.goal && before.quests[i].count < q.goal) events.push('Quest complete · ' + q.title)
    })
    if (after.quests.every(q => q.count === q.goal) && before.quests.some(q => q.count < q.goal))
      events.push('All weekly quests complete')
    after.medals.forEach((track, i) => {
      for (let tier = before.medals[i].earned; tier < track.earned; tier++)
        events.push(track.title + ' · ' + rules.tiers[tier] + ' medal')
    })
    return events
  }
  window.hpRememberDay = (state, day) => {
    const days = [...new Set([...(Array.isArray(state.practiceDays) ? state.practiceDays : []), day])].sort()
    state.bestStreak = bestStreak(state, days)
    state.practiceDays = days.slice(-366)
  }
  window.hpRememberRetry = (state, id, revision, now = Date.now()) => {
    state.missed ??= {}
    if (!state.retryOrder || typeof state.retryOrder !== 'object' || Array.isArray(state.retryOrder)) state.retryOrder = {}
    const order = Math.max(now, (Number.isSafeInteger(state.lastRetryOrder) ? state.lastRetryOrder : 0) + 1)
    state.lastRetryOrder = order
    state.missed[id] = revision
    state.retryOrder[id] = {revision, order}
    return order
  }
  window.hpMarkPractice = (state, id, status, revision, now = new Date()) => {
    const repeat = state.completed.includes(id) && state.versions[id] === revision
    const previous = state.statuses[id]
    if (typeof revision === 'string') state.versions[id] = revision
    delete state.missed[id]
    if (state.retryOrder && typeof state.retryOrder === 'object') delete state.retryOrder[id]
    state.last = id
    const day = practiceDate(now)
    const firstAt = repeat && (previous?.firstAt || previous?.at)
    if (!state.scheduleDates || typeof state.scheduleDates !== 'object' || Array.isArray(state.scheduleDates)) state.scheduleDates = {}
    const prior = state.scheduleDates[id]
    const dates = prior?.revision === revision && Array.isArray(prior.dates) ? prior.dates : []
    const previousDays = repeat ? Object.entries(state.reviews || {})
      .filter(([, entries]) => entries?.[id] === revision).map(([date]) => date) : []
    state.scheduleDates[id] = {
      revision,
      dates: [...new Set([...dates, ...previousDays, day, ...(repeat && previous?.at ? [practiceDate(new Date(previous.at))] : [])])].sort()
    }
    state.statuses[id] = {status, at:now.toISOString(), ...(firstAt ? {firstAt} : {})}
    window.hpRememberDay(state, day)
    if (repeat && revision && (!previous?.at || practiceDate(new Date(previous.at)) !== day)) {
      if (!state.reviews || typeof state.reviews !== 'object' || Array.isArray(state.reviews)) state.reviews = {}
      const reviews = state.reviews[day] = { ...state.reviews[day] }
      // Keep at most three dated reviews plus the first overflow for each
      // distinct lesson. The portal converts overflow to undated Recall credit.
      if (Object.keys(reviews).length < 3 ||
          (state.recalled?.[id] !== revision && !Object.values(state.reviews).some(row => row?.[id] === revision))) {
        reviews[id] = revision
      }
      for (const old of Object.keys(state.reviews).sort().slice(0,-366)) delete state.reviews[old]
    }
    if (!state.completed.includes(id)) state.completed.push(id)
  }
  window.hpSignOut = async () => {
    try {
      const response = await fetch('/api/auth/sign-out', {method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({actor})})
      if (response.status === 409) window.hpRequireSignIn()
      if (!response.ok && response.status !== 401) return false
      window.hpStopCloud?.()
      window.hpSession?.postMessage({type:'logout', actor})
      // The session has ended. Failure to confirm cache eviction must not
      // leave a signed-in screen open or discard unsent work.
      const cleared = await Promise.race([
        import('/offline.js').then(module => module.clearOffline(actor)).catch(() => false),
        new Promise(resolve => setTimeout(() => resolve(false), 1200)),
      ])
      location.replace(cleared ? '/' : '/sign-in?cleanup=unconfirmed')
      return true
    } catch { return false }
  }
  if (document.getElementById('workspace-loading')) return
  const repo = 'https://github.com/SYMBaiEX/hall-pass'
  const path = location.pathname.replace(/\.html$/, '').replace(/\/(index)?$/, '') || '/'
  const header = document.querySelector('#site-header')
  const footer = document.querySelector('#site-footer')
  const desk = document.body.hasAttribute('data-desk')
  const pilot = desk || document.body.hasAttribute('data-pilot')
  const mobile = matchMedia('(max-width: 900px)')
  const glyphs = {
    market: 'M3 9 5 4h14l2 5v1a3 3 0 0 1-6 0 3 3 0 0 1-6 0 3 3 0 0 1-6 0zM5 13v7h14v-7M9 9l1-5m5 5-1-5',
    profile: 'M16 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0M4 21a8 7 0 0 1 16 0',
    settings: 'M3 7h4m4 0h10M3 17h10m4 0h4M11 7a2 2 0 1 1-4 0 2 2 0 1 1 4 0m6 10a2 2 0 1 1-4 0 2 2 0 1 1 4 0',
    pricing: 'M3 3h9l10 10-9 9L3 12zM8 8h.01',
    logout: 'M10 4H4v16h6m-1-8h12m-5-5 5 5-5 5',
    up: 'm6 15 6-6 6 6',
    sidebar: 'M5 3h14q2 0 2 2v14q0 2-2 2H5q-2 0-2-2V5q0-2 2-2M9 3v18',
    search: 'M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0m-2 5 6 6',
    dashboard: 'M3 19a10 10 0 1 1 18 0ZM7 16a6 6 0 0 1 6-8m-2 8 6-7-4 7z',
    map: 'm2 6 7-3 6 3 7-3v15l-7 3-6-3-7 3zM9 3v15m6-12v15',
    book: 'M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14',
    mac: 'M5 17V5h14v12M2 17h20l-2 3H4zM10 14h4',
    certificate: 'M12 18H3V4h18v9M6 8h12M6 12h4m10 3a3 3 0 1 1-6 0 3 3 0 0 1 6 0m-5 2v5l2-1 2 1v-5',
    privacy: 'M12 2 3 6v5q0 7 9 11 9-4 9-11V6zM8 12l3 3 5-6',
    notes: 'M5 3h15v18H5zM3 7h4m-4 5h4m-4 5h4m3-9h6m-6 4h5',
    sync: 'M3 8h18l-4-4m4 12H3l4 4',
    class: 'm2 9 10-5 10 5-10 5zM6 11v6q6 4 12 0v-6m4-2v8',
    sharing:
      'M8 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0m13-7a3 3 0 1 1-6 0 3 3 0 0 1 6 0m0 14a3 3 0 1 1-6 0 3 3 0 0 1 6 0M8 11l7-5M8 13l7 5',
    check: 'm4 12 5 5L20 6',
    play: 'M6 4v16l13-8z',
    week: 'M3 5h18v16H3zM7 3v4m10-4v4M3 10h18m-13 5 3 3 5-5',
  }
  const icon = (name) =>
    `<svg class="hp-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="${glyphs[name]}"/></svg>`
  const brand =
    '<a class="hp-brand" href="/" aria-label="Hall Pass home"><img src="/media/HallPass.svg" width="29" height="29" alt="">Hall Pass</a>'
  const github = `<a class="hp-source" href="${repo}" aria-label="Hall Pass on GitHub"><svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 .5a12 12 0 0 0-3.8 23.4c.6.1.8-.3.8-.6v-2.4c-3.3.7-4-1.4-4-1.4-.5-1.4-1.3-1.7-1.3-1.7-1.1-.8.1-.7.1-.7 1.2.1 1.8 1.2 1.8 1.2 1.1 1.9 2.8 1.4 3.5 1 .1-.8.4-1.3.8-1.6-2.7-.3-5.5-1.3-5.5-5.9 0-1.3.5-2.4 1.3-3.3-.1-.3-.6-1.5.1-3.2 0 0 1-.3 3.3 1.2a12 12 0 0 1 6 0c2.3-1.5 3.3-1.2 3.3-1.2.7 1.7.2 2.9.1 3.2.8.9 1.3 2 1.3 3.3 0 4.6-2.8 5.6-5.5 5.9.5.4.8 1.1.8 2.2v3.4c0 .3.2.7.8.6A12 12 0 0 0 12 .5Z"/></svg>GitHub</a>`
  const main = pilot
    ? [
        ['/#today', 'Today', 'dashboard'],
        ['/curriculum', 'Curriculum', 'map'],
        ['/learn', 'Practice', 'book'],
        ['/#notes', 'Notebook', 'notes'],
        ['/#sync', 'Transfer', 'sync'],
        ['/#class', 'Classroom', 'class'],
        ['/#sharing', 'Sharing', 'sharing'],
      ]
    : [
        [hosted ? '/dashboard' : '/', 'Dashboard', 'dashboard'],
        ['/curriculum', 'Curriculum', 'map'],
        ...(hosted ? [['/curriculum?marketplace=1', 'Marketplace', 'market']] : []),
        ['/learn', 'Practice', 'book'],
      ]
  const library = [
    ['/desktop', 'Mac app', 'mac'],
    ['/certificates', 'Certificates', 'certificate'],
    ...(labEnabled ? [['/lab', 'Cloud lab', 'play']] : [['/privacy', 'Privacy', 'privacy']]),
  ]
  const links = (list) =>
    list
      .map(
        ([href, title, symbol]) =>
          `<a href="${href}"${href === path ? ' aria-current="page"' : ''}>${icon(symbol)}${title}</a>`,
      )
      .join('')
  function practice() {
    try {
      return JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1'))) || {}
    } catch {
      return {}
    }
  }
  const profile = hosted ? JSON.parse(decodeURIComponent(document.body.dataset.profile)) : null
  const photoKey = window.hpKey('hallpass.avatar.v1')
  function profilePhoto() {
    try {
      const local = localStorage.getItem(photoKey)
      if (local?.startsWith('data:image/jpeg;base64,')) return local
    } catch {}
    if (!profile.image) return
    try {
      const url = new URL(profile.image)
      const hosts = /(^|\.)(googleusercontent\.com|avatars\.githubusercontent\.com|fbcdn\.net|graph\.facebook\.com|lookaside\.facebook\.com|platform-lookaside\.fbsbx\.com)$/
      if (url.protocol === 'https:' && hosts.test(url.hostname)) return url.href
    } catch {}
  }
  function paintProfile() {
    paintIdentity()
    for (const el of document.querySelectorAll('[data-user-name]')) el.textContent = profile.displayName
    for (const el of document.querySelectorAll('[data-user-email]')) el.textContent = profile.email
    const initials = profile.displayName.trim().split(/\s+/u).slice(0, 2).map(word => Array.from(word)[0]).join('')
    const source = profilePhoto()
    for (const avatar of document.querySelectorAll('.hp-avatar')) {
      avatar.textContent = initials.toUpperCase() || 'H'
      if (!source) continue
      const photo = new Image()
      photo.alt = ''
      photo.referrerPolicy = 'no-referrer'
      photo.onerror = () => photo.remove()
      photo.src = source
      avatar.append(photo)
    }
  }
  const accountCard = hosted ? `
    <div class="hp-account">
      <button type="button" id="hp-user" aria-expanded="false" aria-controls="hp-account-links" aria-label="Account menu">
        <span class="hp-avatar" aria-hidden="true"></span>
        <span class="hp-identity"><strong data-user-name></strong><small data-user-email></small></span>
        <span class="hp-cloud-dot hp-account-dot" data-cloud-dot aria-hidden="true"></span>
        ${icon('up')}
      </button>
      <div id="hp-account-links" hidden>
        ${links([['/profile', 'Profile', 'profile'], ['/settings', 'Settings', 'settings'],
          ['/pricing', 'Pricing', 'pricing'], ['/privacy', 'Privacy', 'privacy']])}
        <section class="hp-cloud-card" data-cloud-ui aria-label="Cloud sync and offline downloads">
          <div data-cloud-controls></div>
        </section>
        <hr>
        <div role="alert" id="signout-error"></div>
        <button type="button" id="signout">${icon('logout')}<span>Sign out</span></button>
      </div>
    </div>` : ''
  const study = path === '/learn'
  header.innerHTML = `<a class="hp-skip" href="#main">Skip to content</a>
    <div class="hp-row">
      <button id="hp-toggle" aria-controls="hp-nav" aria-label="Toggle sidebar">${icon('sidebar')}</button>
      <a href="/curriculum?focus=search" aria-label="Search curriculum" title="Search curriculum (Ctrl or ⌘ K)" id="hp-search">${icon('search')}</a>
      ${brand}
      <div class="hp-actions">${github}
        ${
          hosted ? '<a class="btn" href="/dashboard">Open app</a>' : desk
            ? '<button id="account" class="btn" disabled>Sign in</button>'
            : pilot
              ? '<a class="btn" href="/#account">Account</a>'
              : `<a class="btn" href="${study ? '/curriculum' : repo + '/releases/latest/download/Hall-Pass-macOS-arm64.dmg'}">${study ? 'All lessons' : 'Mac download ↓'}</a>`
        }
      </div>
    </div>
    <div class="hp-shade"></div>
    <nav id="hp-nav" aria-label="${pilot ? 'Study desk' : 'Main'}">
      <div class="hp-scroll">
        <div class="hp-group">Learn</div>${links(main)}
        <div id="hp-context"></div>
        <div class="hp-group">Library</div>${links(library)}
      </div>${accountCard}
    </nav>`
  bindCloudUI(header)
  const account = header.querySelector('.hp-account')
  const trigger = header.querySelector('#hp-user')
  const dropup = header.querySelector('#hp-account-links')
  function showAccount(open) {
    if (!dropup) return
    trigger.setAttribute('aria-expanded', String(open))
    dropup.hidden = !open
  }
  if (hosted) {
    paintProfile()
    trigger.onclick = () => {
      trigger.focus({ preventScroll: true })
      showAccount(dropup.hidden)
    }
    account.addEventListener('keydown', (event) => {
      if (event.key === 'Escape' && !dropup.hidden) {
        event.stopPropagation()
        showAccount(false)
        trigger.focus()
      }
      if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return
      event.preventDefault()
      showAccount(true)
      const items = [...dropup.querySelectorAll('a,button,input')].filter(item => !item.disabled && !item.hidden)
      const i = items.indexOf(event.target)
      const last = items.length - 1
      const next = event.key === 'Home' ? 0 : event.key === 'End' ? last :
        event.key === 'ArrowUp' ? (i <= 0 ? last : i - 1) : (i + 1) % items.length
      items[next].focus()
    })
    document.addEventListener('pointerdown', event => {
      if (!account.contains(event.target)) showAccount(false)
    })
    document.addEventListener('focusin', event => {
      if (!account.contains(event.target)) showAccount(false)
    })
    const logout = document.getElementById('signout')
    logout.onclick = async () => {
      if (logout.getAttribute('aria-disabled') === 'true') return
      const error = document.getElementById('signout-error')
      error.textContent = ''
      logout.setAttribute('aria-disabled', 'true')
      if (!await window.hpSignOut()) {
        logout.querySelector('span').textContent = 'Retry sign out'
        logout.removeAttribute('aria-disabled')
        error.textContent = 'Sign-out could not be confirmed. Check your connection and try again.'
      }
    }
  }
  if (footer)
    footer.innerHTML = `<div class="wrap">© 2026 Hall Pass Labs
    <a href="${repo}/blob/main/docs/GALLERY.md">Gallery</a>
    <a href="https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/CONTRIBUTING.md">Contribute</a>
    <a href="${repo}/blob/main/LICENSE">MIT license</a><a href="/privacy">Privacy</a></div>`
  const toggle = header.querySelector('#hp-toggle')
  const nav = header.querySelector('#hp-nav')
  const context = header.querySelector('#hp-context')
  const search = header.querySelector('#hp-search')
  let collapsed = false
  try {
    collapsed = localStorage.getItem('hallpass.sidebar') === 'closed'
  } catch {}
  function menu(open) {
    showAccount(false)
    document.body.classList.toggle('hp-open', open)
    toggle.setAttribute('aria-expanded', String(open))
    toggle.title = open ? 'Hide sidebar' : 'Show sidebar'
    nav.inert = !open
    for (const node of document.querySelectorAll('body > main, #site-footer'))
      node.inert = mobile.matches && open
  }
  function reset() {
    menu(!mobile.matches && !collapsed)
  }
  reset()
  mobile.addEventListener('change', () => {
    document.body.classList.remove('hp-animate')
    reset()
  })
  toggle.onclick = () => {
    document.body.classList.add('hp-animate')
    const open = nav.inert
    menu(open)
    if (!mobile.matches) {
      collapsed = !open
      try {
        localStorage.setItem('hallpass.sidebar', open ? 'open' : 'closed')
      } catch {}
    } else if (open) nav.querySelector('a').focus()
  }
  function dismiss() {
    if (mobile.matches && !nav.inert) {
      menu(false)
      toggle.focus()
    }
  }
  nav.addEventListener('click', (e) => {
    if (e.target.closest('a')) dismiss()
  })
  header.querySelector('.hp-shade').onclick = dismiss
  search.onclick = (e) => {
    dismiss()
    const input = document.getElementById('query')
    if (input) {
      e.preventDefault()
      input.focus()
      input.select()
    }
  }
  document.addEventListener('keydown', (e) => {
    if (document.querySelector('dialog[open]')) return
    if (e.key === 'Escape' && mobile.matches && !nav.inert) {
      e.stopImmediatePropagation()
      dismiss()
    }
    if (e.altKey && (e.ctrlKey || e.metaKey) && e.code === 'KeyS') {
      e.preventDefault()
      toggle.click()
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault()
      search.click()
    }
  })
  // Closed harmonic curves give each path its own engraved plate.
  function plate(index, miniature = false) {
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
    svg.setAttribute('viewBox', '-100 -100 200 200')
    svg.setAttribute('aria-hidden', 'true')
    const count = miniature === 'cover' ? 11 : miniature ? 1 : 25
    for (let i = 0; i < count; i++) {
      const path = document.createElementNS(svg.namespaceURI, 'path')
      let d = ''
      const k = [3, 4, 5, 7, 6, 2, 8, 9, 10][index % 9]
      const turn = i * 0.024 + index * 0.2
      for (let t = 0; t <= 360; t += miniature ? 3 : 1) {
        const a = (t * Math.PI) / 180
        const r = 68 + 25 * Math.cos(a * k) - i * 1.5
        d +=
          (t ? 'L' : 'M') + (r * Math.cos(a + turn)).toFixed(1) + ' ' + (r * Math.sin(a + turn)).toFixed(1)
      }
      path.setAttribute('d', d + 'Z')
      path.setAttribute('stroke-width', count === 1 ? 12 : count === 11 ? 1.8 : 0.65)
      path.setAttribute('opacity', count === 1 ? 1 : 0.97 - i * 0.03)
      svg.append(path)
    }
    return svg
  }
  // Keep the catalog in this signed-in document only. Catalog search adds
  // records to its own copy, so never hand it the shared objects.
  let index
  async function marketplace(signal) {
    if (!index) {
      const response = await window.hpFetchStudy('/data/catalog.json', { signal })
      if (!response.ok) throw Error('Catalog unavailable')
      const data = await response.json()
      signal?.throwIfAborted()
      index = data
    }
    return index
  }
  async function catalog(signal) {
    return installed(await marketplace(signal))
  }
  function plateFor(path, miniature = false) {
    return plate(Math.max(0, index?.findIndex(p => p.id === path.id) ?? 0), miniature)
  }
  function showPaths(paths, active) {
    context.innerHTML = paths.length ? '<div class="hp-group">Learning paths</div>' : ''
    paths.forEach(path => {
      const { slug, title } = path
      const a = document.createElement('a')
      a.dataset.path = slug
      a.href = '/curriculum?path=' + encodeURIComponent(slug)
      a.append(plateFor(path, true), title)
      if (slug === active) a.setAttribute('aria-current', 'true')
      context.append(a)
    })
  }
  // The initial HTML is also a valid standalone document. Its deferred scripts
  // mount once, then subsequent visits reuse their registered controllers.
  const controllers = new Map()
  let page = new AbortController()
  function register(name, mount) {
    controllers.set(name, mount)
    if (document.currentScript) mount(page.signal)
  }
  function preparePage() {
    if (hosted && location.pathname === '/curriculum') {
      const market = new URLSearchParams(location.search).has('marketplace')
      for (const a of nav.querySelectorAll('a[href^="/curriculum"]')) {
        if (new URL(a.href).searchParams.has('marketplace') === market) a.setAttribute('aria-current', 'page')
        else a.removeAttribute('aria-current')
      }
    }
    const rail = document.querySelector('#rail')
    if (rail) {
      context.innerHTML = '<div class="hp-group">Learning paths</div>'
      context.append(rail)
    }
    if (['/desktop', '/privacy', '/settings'].includes(location.pathname)) {
      const { signal } = page
      catalog(signal)
        .then(paths => { if (!signal.aborted) showPaths(paths) })
        .catch(() => {})
    }
  }
  preparePage()

  // The GPUI dashboard has its own document and must never enter the reader's partial navigation.
  const routes = new Set(['/curriculum', '/learn', '/certificates', '/profile', '/settings'])
  let pending
  let current = location.href
  async function navigate(url, back = false) {
    if (!hosted || !actor || !routes.has(url.pathname)) return location.assign(url)
    pending?.abort()
    const request = pending = new AbortController()
    const { signal } = request
    const styles = []
    signal.addEventListener('abort', () => styles.forEach(style => style.remove()))
    try {
      const response = await fetch(url, { signal })
      const destination = response.redirected ? new URL(response.url) : null
      if (response.status === 401 || destination?.pathname === '/sign-in' ||
          (destination?.pathname === '/' && destination.searchParams.get('signin') === '1')) {
        if (back) history.replaceState(null, '', current)
        window.hpRequireSignIn()
        return
      }
      if (!response.ok || response.redirected) throw Error('Use server navigation')
      const next = new DOMParser().parseFromString(await response.text(), 'text/html')
      if (signal.aborted) return
      const main = next.querySelector('main#main')
      if (next.body.dataset.actor && next.body.dataset.actor !== actor) {
        if (back) history.replaceState(null, '', current)
        window.hpRequireSignIn()
        return
      }
      if (!main || next.body.dataset.actor !== actor) throw Error('Session changed')
      // Controllers register once by path. The query pins the code for this
      // document, so cross a release boundary with a full navigation.
      const shell = document.querySelector('script[src^="/shell.js"]')?.getAttribute('src')
      const scripts = Array.from(next.querySelectorAll('script[src]'), node => {
        const src = node.getAttribute('src')
        const match = /^(\/[a-z]+\.js)(?:\?gpui=[a-f0-9]{16})?$/.exec(src)
        if (!match) throw Error('Unexpected script')
        return { src, path: match[1] }
      })
      if (scripts.find(script => script.path === '/shell.js')?.src !== shell) throw Error('Study update')
      const ready = scripts.map(({src, path}) => {
        if (path !== '/shell.js' && !controllers.has(path)) return import(src)
      })
      for (const link of next.querySelectorAll('link[rel="stylesheet"]')) {
        if (link.getAttribute('href') === '/base.css') continue
        const style = document.createElement('link')
        style.rel = 'stylesheet'
        style.media = 'not all'
        style.href = link.getAttribute('href')
        ready.push(new Promise((resolve, reject) => {
          style.onload = resolve
          style.onerror = reject
        }))
        styles.push(style)
        document.head.append(style)
      }
      await Promise.race([
        Promise.all(ready),
        new Promise(resolve => signal.addEventListener('abort', resolve, { once: true })),
      ])
      if (signal.aborted) return
      if (window.HallPass.unsaved?.() && !confirm('Leave this lesson and discard unsaved changes?')) {
        if (back) history.pushState(null, '', current)
        return
      }
      page.abort()
      page = new AbortController()
      if (!back) history.pushState(null, '', url)
      current = url.href
      document.title = next.title
      for (const old of document.querySelectorAll('link[rel="stylesheet"]:not([href="/base.css"])'))
        if (!styles.includes(old)) old.remove()
      for (const style of styles) style.media = 'all'
      styles.length = 0
      document.querySelectorAll('body > dialog').forEach(dialog => dialog.remove())
      document.querySelector('main').replaceWith(main)
      document.body.append(...next.querySelectorAll('body > dialog'))
      if (context.querySelector('#rail')) context.replaceChildren()
      showAccount(false)
      dismiss()
      for (const a of nav.querySelectorAll('a')) {
        if (a.pathname === url.pathname) a.setAttribute('aria-current', 'page')
        else a.removeAttribute('aria-current')
      }
      preparePage()
      main.tabIndex = -1
      main.focus({ preventScroll: true })
      for (const {path} of scripts) controllers.get(path)?.(page.signal)
      const target = document.getElementById(url.hash.slice(1))
      if (target) target.scrollIntoView()
      else scrollTo(0, 0)
    } catch {
      if (!signal.aborted) {
        if (back) location.reload()
        else location.assign(url)
      }
    } finally {
      for (const style of styles) style.remove()
    }
  }
  if (hosted && actor && routes.has(path)) {
    document.addEventListener('click', event => {
      if (event.defaultPrevented || event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return
      const a = event.target.closest('a[href]')
      if (!a || a.target || a.hasAttribute('download') || a.origin !== location.origin || !routes.has(a.pathname)) return
      if (a.pathname === location.pathname && a.search === location.search && a.hash) return
      event.preventDefault()
      showAccount(false)
      if (a.href !== location.href) navigate(new URL(a.href))
      else pending?.abort()
    })
    window.addEventListener('popstate', () => {
      const url = new URL(location.href)
      pending?.abort()
      if (url.href.split('#')[0] !== current.split('#')[0]) navigate(url, true)
    })
  }
  function studyPlan() {
    try {
      return JSON.parse(localStorage.getItem(window.hpKey('hallpass.desk.v1')))?.plan || {}
    } catch { return {} }
  }
  window.HallPass = { register, navigate, catalog, marketplace, icon, plate, plateFor, practice, showPaths, studyPlan, profile, paintProfile, photoKey }

  // A single low-contrast tile keeps the desktop's silver grain off text and controls.
  const tile = document.createElement('canvas')
  tile.width = tile.height = 160
  const ctx = tile.getContext('2d')
  if (ctx) {
    const pixels = ctx.createImageData(tile.width, tile.height)
    let seed = 97
    for (let i = 0; i < pixels.data.length; i += 4) {
      seed = (seed * 16807) % 2147483647
      pixels.data.fill(255, i, i + 3)
      pixels.data[i + 3] = seed % 7
    }
    ctx.putImageData(pixels, 0, 0)
    document.body.style.setProperty('--grain', 'url("' + tile.toDataURL() + '")')
  }
})()
