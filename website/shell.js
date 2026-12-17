;(() => {
  const hosted = document.body.hasAttribute('data-hosted')
  const labEnabled = hosted && document.body.hasAttribute('data-cloud-lab')
  const actor = document.body.dataset.actor
  window.hpKey = key => actor ? key + '.' + actor : key
  const cloudStates = new Set(['offline', 'syncing', 'synced', 'error', 'signin'])
  let cloudDetail = { state: hosted && actor ? 'syncing' : 'offline', pending: 0 }
  const pendingText = () => cloudDetail.pending === 1 ? '1 change pending' : cloudDetail.pending + ' changes pending'
  function cloudStateText() {
    if (cloudDetail.state === 'syncing') return 'Syncing…'
    if (cloudDetail.state === 'synced') return cloudDetail.pending ? pendingText() : 'Synced'
    if (cloudDetail.state === 'offline') return cloudDetail.pending ? 'Offline · ' + pendingText() : 'Offline'
    if (cloudDetail.state === 'signin') return 'Sign in to sync'
    return 'Sync unavailable'
  }
  function cloudDetailText() {
    if (cloudDetail.state === 'syncing') return 'Updating progress, drafts and study preferences.'
    if (cloudDetail.state === 'synced') return cloudDetail.pending ? 'Some changes are still waiting to upload.' : 'Progress, drafts and study preferences are up to date.'
    if (cloudDetail.state === 'offline') return 'Changes are saved in this browser and will upload when the connection returns.'
    if (cloudDetail.state === 'signin') return 'Sign in again to continue cloud sync. Local work stays in this browser.'
    return 'Cloud sync is unavailable. Local work still stays in this browser.'
  }
  let downloadsReady = false
  async function checkOfflineDownloads() {
    try {
      const { offlineReady } = await import('/offline.js')
      if (await offlineReady()) {
        downloadsReady = true
        paintCloudUI()
      }
    } catch {}
  }
  function paintCloudUI() {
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
      } else if (!button.dataset.busy) {
        button.disabled = !trust?.checked
        if (!button.dataset.failed) button.textContent = 'Enable offline downloads'
      }
    }
  }
  window.addEventListener('hp-cloud-status', event => {
    const detail = event.detail || {}
    if (!cloudStates.has(detail.state)) return
    cloudDetail = {
      state: detail.state,
      pending: Number.isFinite(detail.pending) ? Math.max(0, Math.floor(detail.pending)) : 0,
    }
    paintCloudUI()
  })
  const cloudControls = `
    <div class="hp-cloud-line"><span class="hp-cloud-dot" data-cloud-dot aria-hidden="true"></span><strong data-cloud-state>Syncing…</strong></div>
    <p data-cloud-detail></p>
    <label class="hp-cloud-trusted"><input type="checkbox" data-cloud-trust> <span>This is a trusted private device</span></label>
    <div class="hp-cloud-actions">
      <button type="button" data-cloud-offline disabled>Enable offline downloads</button>
      ${labEnabled ? '<a href="/lab">Open cloud lab</a>' : ''}
    </div>
    <p class="hp-cloud-note" data-cloud-note>Offline lessons are stored in this browser. Use this only on a device protected by its own sign-in and encryption.</p>`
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
          const { enableOffline } = await import('/offline.js')
          if (typeof enableOffline !== 'function') throw Error('Offline module unavailable')
          const result = await enableOffline(detail => {
            if (detail?.total) {
              const phase = typeof detail.phase === 'string' ? detail.phase + ' ' : ''
              button.textContent = 'Downloading ' + phase + Math.min(detail.done || 0, detail.total) + ' of ' + detail.total + '…'
            }
          })
          downloadsReady = true
          delete button.dataset.failed
          delete button.dataset.busy
          button.textContent = 'Offline downloads on'
          if (note) {
            note.textContent = Number.isInteger(result?.lessons)
              ? 'Offline downloads are ready: ' + result.lessons + ' lessons in this browser. Signing out removes them.'
              : 'Offline lessons are ready in this browser. Signing out removes them.'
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
  async function clearOfflineStorage() {
    downloadsReady = false
    const jobs = []
    if ('serviceWorker' in navigator) {
      jobs.push(
        navigator.serviceWorker
          .getRegistrations()
          .then(registrations => Promise.all(registrations.filter(registration => registration.active?.scriptURL === location.origin + '/offline-worker.js').map(registration => registration.unregister())))
          .catch(() => {}),
      )
    }
    if ('caches' in window) {
      jobs.push(
        caches
          .keys()
          .then(names => Promise.all(names.filter(name => name.startsWith('hallpass-offline-')).map(name => caches.delete(name))))
          .catch(() => {}),
      )
    }
    await Promise.all(jobs)
  }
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
      try {
        window.hpSyncNow?.()?.catch?.(() => {})
      } catch {}
    }, 650)
  }
  if (hosted && actor) {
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
      window.hpSession.onmessage = () => location.replace('/')
    }
    window.addEventListener('pageshow', event => {
      if (event.persisted) location.reload()
    })
    document.addEventListener('visibilitychange', async () => {
      if (document.hidden) return
      try {
        const r = await fetch('/api/me', {method:'POST',headers:{'Content-Type':'application/json'},body:'{}'})
        if (r.status === 401 || (r.ok && (await r.json()).name !== actor)) location.replace('/')
      } catch {}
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
  window.hpDailyStars = (state, date = new Date(), access) => {
    const today = practiceDate(date)
    const reviews = state.reviews?.[today] || {}
    const lessons = new Set()
    for (const id of Array.isArray(state.completed) ? state.completed : []) {
      if (access && !access.get(id)?.done) continue
      const at = state.statuses?.[id]?.at
      if ((at && practiceDate(new Date(at)) === today) ||
          (typeof reviews[id] === 'string' && reviews[id] === state.versions?.[id])) lessons.add(id)
      if (lessons.size === 3) break
    }
    return lessons.size
  }
  window.hpStarSummary = count => {
    return count === 3 ? 'All 3 stars earned today!' : 'Daily stars · ' + count + ' of 3'
  }
  window.hpMarkPractice = (state, id, status, revision) => {
    const repeat = state.completed.includes(id) && state.versions[id] === revision
    const previous = state.statuses[id]
    if (typeof revision === 'string') state.versions[id] = revision
    delete state.missed[id]
    state.last = id
    const now=new Date()
    const day = practiceDate(now)
    const firstAt = repeat && (previous?.firstAt || previous?.at)
    state.statuses[id] = {status, at:now.toISOString(), ...(firstAt ? {firstAt} : {})}
    state.practiceDays = [...new Set([...(state.practiceDays || []), day])].sort().slice(-366)
    if (repeat && revision && (!previous?.at || practiceDate(new Date(previous.at)) !== day)) {
      if (!state.reviews || typeof state.reviews !== 'object' || Array.isArray(state.reviews)) state.reviews = {}
      const reviews = state.reviews[day] = { ...state.reviews[day] }
      if (Object.keys(reviews).length < 3) reviews[id] = revision
      for (const old of Object.keys(state.reviews).sort().slice(0,-366)) delete state.reviews[old]
    }
    if (!state.completed.includes(id)) state.completed.push(id)
  }
  window.hpSignOut = async () => {
    try {
      const response = await fetch('/api/auth/sign-out', {method:'POST',headers:{'Content-Type':'application/json'},body:'{}'})
      if (!response.ok && response.status !== 401) return false
      await Promise.race([
        clearOfflineStorage().catch(() => {}),
        new Promise(resolve => setTimeout(resolve, 1200)),
      ])
      window.hpSession?.postMessage('logout')
      location.replace('/')
      return true
    } catch { return false }
  }
  if (document.getElementById('workspace-loading')) return
  let classic = hosted && location.pathname === '/dashboard'
  try {
    const classicKey = window.hpKey('hallpass.classic')
    if (classic) sessionStorage.setItem(classicKey, '1')
    else classic = sessionStorage.getItem(classicKey) === '1'
  } catch {}
  const repo = 'https://github.com/SYMBaiEX/hall-pass'
  const path = location.pathname.replace(/\.html$/, '').replace(/\/(index)?$/, '') || '/'
  const header = document.querySelector('#site-header')
  const footer = document.querySelector('#site-footer')
  const desk = document.body.hasAttribute('data-desk')
  const pilot = desk || document.body.hasAttribute('data-pilot')
  const mobile = matchMedia('(max-width: 900px)')
  const glyphs = {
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
    arrow: 'M4 12h16m-7-7 7 7-7 7',
    chapters: 'm2 7 10-5 10 5-10 5zM2 12l10 5 10-5M2 17l10 5 10-5',
    check: 'm4 12 5 5L20 6',
    play: 'M6 4v16l13-8z',
    week: 'M3 5h18v16H3zM7 3v4m10-4v4M3 10h18m-13 5 3 3 5-5',
    target: 'M21 12a9 9 0 1 1-9-9m5 9a5 5 0 1 1-5-5m0 5 9-9m-4 0v4h4',
    next: 'm9 5 7 7-7 7',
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
    for (const el of document.querySelectorAll('[data-user-name]')) el.textContent = profile.name
    for (const el of document.querySelectorAll('[data-user-email]')) el.textContent = profile.email
    const initials = profile.name.trim().split(/\s+/u).slice(0, 2).map(word => Array.from(word)[0]).join('')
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
          hosted ? '<a class="btn" href="/workspace">Open app</a>' : desk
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
      const items = [...dropup.querySelectorAll('a,button,input')].filter(item => !item.disabled)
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
      logout.disabled = true
      if (!await window.hpSignOut()) {
        logout.querySelector('span').textContent = 'Retry sign out'
        logout.disabled = false
      }
    }
  }
  if (footer)
    footer.innerHTML = `<div class="wrap">© 2026 Hall Pass Labs
    <a href="${repo}/blob/main/docs/GALLERY.md">Gallery</a>
    <a href="${repo}/blob/main/registry/CONTRIBUTING.md">Contribute</a>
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
    const count = miniature ? 1 : 25
    for (let i = 0; i < count; i++) {
      const path = document.createElementNS(svg.namespaceURI, 'path')
      let d = ''
      const k = [3, 4, 5, 7, 6, 2, 8, 9][index]
      const turn = i * 0.024 + index * 0.2
      for (let t = 0; t <= 360; t++) {
        const a = (t * Math.PI) / 180
        const r = 68 + 25 * Math.cos(a * k) - i * 1.5
        d +=
          (t ? 'L' : 'M') + (r * Math.cos(a + turn)).toFixed(1) + ' ' + (r * Math.sin(a + turn)).toFixed(1)
      }
      path.setAttribute('d', d + 'Z')
      path.setAttribute('stroke-width', miniature ? 12 : 0.65)
      path.setAttribute('opacity', miniature ? 1 : 0.97 - i * 0.03)
      svg.append(path)
    }
    return svg
  }
  // Keep the catalog in this signed-in document only. Catalog search adds
  // records to its own copy, so never hand it the shared objects.
  let index
  async function catalog(signal) {
    if (!index) {
      const response = await fetch('/data/catalog.json', { signal })
      if (!response.ok) throw Error('Catalog unavailable')
      const data = await response.json()
      signal.throwIfAborted()
      index = data
    }
    return index
  }
  function showPaths(paths, active) {
    if (context.querySelector('a[data-path]')) {
      for (const link of context.querySelectorAll('a[data-path]')) {
        if (link.dataset.path === active) link.setAttribute('aria-current', 'true')
        else link.removeAttribute('aria-current')
      }
      return
    }
    context.innerHTML = '<div class="hp-group">Learning paths</div>'
    paths.forEach(({ slug, title }, i) => {
      const a = document.createElement('a')
      a.dataset.path = slug
      a.href = '/curriculum?path=' + encodeURIComponent(slug)
      a.append(plate(i, true), title)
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

  const routes = new Set(['/dashboard', '/curriculum', '/learn', '/certificates', '/profile', '/settings'])
  let pending
  let current = location.href
  async function navigate(url, back = false) {
    if (hosted && url.pathname === '/dashboard' && !url.searchParams.has('classic')) {
      if (classic) url.searchParams.set('classic','1')
      else return location.assign(url)
    }
    if (!hosted || !actor || !routes.has(url.pathname)) return location.assign(url)
    pending?.abort()
    const request = pending = new AbortController()
    const { signal } = request
    const styles = []
    signal.addEventListener('abort', () => styles.forEach(style => style.remove()))
    try {
      const response = await fetch(url, { signal })
      if (!response.ok || response.redirected) throw Error('Use server navigation')
      const next = new DOMParser().parseFromString(await response.text(), 'text/html')
      if (signal.aborted) return
      const main = next.querySelector('main#main')
      if (!main || next.body.dataset.actor !== actor) throw Error('Session changed')
      const scripts = Array.from(next.querySelectorAll('script[src]'), s => s.getAttribute('src'))
        .filter(src => src !== '/shell.js')
      const ready = scripts.map(src => {
        if (!/^\/[a-z]+\.js$/.test(src)) throw Error('Unexpected script')
        if (!controllers.has(src)) return import(src)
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
      for (const src of scripts) controllers.get(src)?.(page.signal)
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
  window.HallPass = { register, navigate, catalog, icon, plate, practice, showPaths, studyPlan, profile, paintProfile, photoKey }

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
