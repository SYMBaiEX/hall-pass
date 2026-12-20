const OFFLINE_VERSION = '2026.12.18-cloud.1'
const SHARED_CACHE = 'hallpass-offline-shared-' + OFFLINE_VERSION
const META_CACHE = 'hallpass-offline-meta-' + OFFLINE_VERSION
const ACTOR_PREFIX = 'hallpass-offline-actor-' + OFFLINE_VERSION + '-'
const STATE_PATH = '/__hallpass-offline-state'
const SHARED_META_PATH = '/__hallpass-offline-shared-meta'
const ACTOR_META_PATH = '/__hallpass-offline-actor-meta'
const ACTOR_PATTERN = /^(?:local|[a-f0-9]{64})$/
const PROTECTED_PAGES = new Set(['/workspace', '/dashboard', '/learn', '/curriculum'])
const ACCOUNT_PAGES = new Set([...PROTECTED_PAGES, '/settings', '/profile', '/certificates', '/desktop', '/lab'])
const PAGE_RESOURCES = ['/dashboard', '/learn', '/curriculum']
const STATIC_RESOURCES = [
  '/manifest.webmanifest',
  '/offline.html',
  '/base.css',
  '/catalog.css',
  '/learn.css',
  '/focus.css',
  '/shell.js',
  '/cloud.js',
  '/identity.js',
  '/offline.js',
  '/workspace.js',
  '/orbit/guide-speech.js',
  '/orbit/workspace-guide.js',
  '/orbit/guide-worker.js',
  '/orbit/guide.wasm',
  '/execution.js',
  '/catalog.js',
  '/learn.js',
  '/focus.js',
  '/gpui/hall.js',
  '/gpui/hall_bg.wasm',
  '/gpui/math.js',
  '/runtime/pyodide.js',
  '/runtime/pyodide.asm.js',
  '/runtime/pyodide.asm.wasm',
  '/runtime/python_stdlib.zip',
  '/runtime/pyodide-lock.json',
  '/runtime/sql-wasm.js',
  '/runtime/sql-wasm.wasm',
  '/runtime/typescript.js',
  '/runtime/lib.es5.d.ts',
  '/runtime/check-ts.js',
  '/media/AppIcon.svg',
  '/media/HallPass.svg',
  '/media/TouchIcon.png',
  '/media/Alegreya.ttf',
  '/media/Geist-Regular.ttf',
  '/media/Geist-Medium.ttf',
  '/media/Geist-SemiBold.ttf',
  '/media/Geist-Bold.ttf',
  '/media/GeistMono-Regular.ttf',
]
const STATIC_SET = new Set(STATIC_RESOURCES)
const GPUI_QUERY = '' // Stamped by scripts/revision-dashboard.mjs on every site build.
// Reader CSS revision: unstamped
// Catalog revision: unstamped
const GPUI_FILES = new Set(['/shell.js', '/workspace.js', '/learn.js', '/gpui/hall.js', '/gpui/hall_bg.wasm', '/gpui/math.js',
  '/orbit/workspace-guide.js', '/orbit/guide-worker.js', '/orbit/guide.wasm', '/orbit/guide-speech.js'])

function bundled(path) {
  return GPUI_FILES.has(path) ? path + GPUI_QUERY : path
}
const MAX_LESSONS = 2000
const MAX_MATERIALS = 4000
let activeDownload = null
let sessionEpoch = 0

function absolute(path) {
  return new URL(path, self.location.origin).href
}

function validActor(actor) {
  return typeof actor === 'string' && ACTOR_PATTERN.test(actor)
}

function actorCache(actor, alternate = false) {
  return ACTOR_PREFIX + (alternate ? 'next-' : '') + actor
}

async function deleteActor(actor) {
  const deleted = await Promise.all([false, true].map(slot => caches.delete(actorCache(actor, slot))))
  return deleted.some(Boolean)
}

function jsonResponse(value) {
  return new Response(JSON.stringify(value), {
    headers: { 'Content-Type': 'application/json', 'Cache-Control': 'no-store' },
  })
}

function authPath(path) {
  return path.startsWith('/api/') || path.startsWith('/auth/')
}

function authFailure(response) {
  return response.redirected || [401, 403, 407, 419, 440].includes(response.status)
}

function cacheableResponse(response) {
  return !!(
    response &&
    response.ok &&
    !response.redirected &&
    !response.headers.get('set-cookie')
  )
}

function pageKey(input) {
  const url = new URL(input, self.location.origin)
  // Both routes serve the same GPUI document. Never duplicate an actor's cached shell.
  return absolute(url.pathname === '/workspace' ? '/dashboard' : url.pathname)
}

function assetKey(input) {
  const url = new URL(input, self.location.origin)
  url.hash = ''
  return url.href
}

async function readJson(cache, path) {
  const response = await cache.match(absolute(path))
  if (!response) return null
  try {
    return await response.json()
  } catch {
    return null
  }
}

async function writeJson(cache, path, value) {
  await cache.put(absolute(path), jsonResponse(value))
}

async function readState() {
  const cache = await caches.open(META_CACHE)
  const state = await readJson(cache, STATE_PATH)
  return {
    actors: Array.isArray(state?.actors) ? state.actors.filter(validActor) : [],
    current: validActor(state?.current) ? state.current : null,
    alternate: state?.alternate === true,
    updatedAt: typeof state?.updatedAt === 'number' ? state.updatedAt : 0,
  }
}

async function writeState(state) {
  const cache = await caches.open(META_CACHE)
  await writeJson(cache, STATE_PATH, { ...state, updatedAt: Date.now() })
}

async function rememberActor(actor, alternate) {
  if (!validActor(actor)) return
  const state = await readState()
  if (state.current === actor && alternate === undefined) return
  for (const stale of state.actors.filter((entry) => entry !== actor)) await deleteActor(stale)
  state.actors = [actor]
  state.current = actor
  state.alternate = alternate === true
  await writeState(state)
}

async function currentActor() {
  return (await readState()).current
}

async function sharedReady() {
  if (!(await caches.has(SHARED_CACHE))) return false
  const cache = await caches.open(SHARED_CACHE)
  const meta = await readJson(cache, SHARED_META_PATH)
  return meta?.version === OFFLINE_VERSION && meta.complete === true
}

async function readyCache(actor) {
  if (!validActor(actor)) return null
  const state = await readState()
  const name = actorCache(actor, state.alternate)
  if (state.current !== actor || !(await caches.has(name))) return null
  const cache = await caches.open(name)
  const meta = await readJson(cache, ACTOR_META_PATH)
  return meta?.version === OFFLINE_VERSION && meta.actor === actor && meta.complete === true ? cache : null
}

async function fetchStored(cache, path, expectedActor) {
  const url = new URL(path, self.location.origin)
  if (url.origin !== self.location.origin || authPath(url.pathname)) throw Error('Unsafe offline resource')
  const request = new Request(url, { credentials: 'same-origin', cache: 'no-store' })
  const response = await fetch(request)
  if (!cacheableResponse(response)) {
    const error = new Error(
      authFailure(response)
        ? 'Sign in again before downloading offline study.'
        : 'Offline download failed with status ' + response.status + '.',
    )
    error.auth = authFailure(response)
    throw error
  }
  if (expectedActor && await documentActor(response) !== expectedActor) {
    throw Object.assign(Error('The signed-in account changed. Reload before downloading.'), {auth: true})
  }
  await cache.put(assetKey(request.url), response.clone())
  return response
}

async function mapLimit(items, limit, each, progress) {
  let index = 0
  let done = 0
  async function run() {
    while (index < items.length) {
      const item = items[index++]
      await each(item)
      done++
      if (progress && (done === items.length || done % 10 === 0)) progress(done, items.length)
    }
  }
  await Promise.all(Array.from({ length: Math.min(limit, items.length) }, run))
}

function validateCatalog(catalog) {
  if (!Array.isArray(catalog) || !catalog.length) throw Error('Offline catalog is unavailable.')
  const lessons = []
  const ids = new Set()
  for (const path of catalog) {
    if (!/^[a-z0-9-]+$/.test(path?.slug || '') || !Array.isArray(path.courses)) throw Error('Offline catalog is invalid.')
    for (const course of path.courses) {
      if (!Array.isArray(course?.chapters)) throw Error('Offline catalog is invalid.')
      for (const chapter of course.chapters) {
        if (!Array.isArray(chapter?.lessons)) throw Error('Offline catalog is invalid.')
        for (const lesson of chapter.lessons) {
          if (
            !/^[a-z0-9-]+$/.test(lesson?.id || '') ||
            typeof lesson.exerciseId !== 'string' ||
            typeof lesson.revision !== 'string' ||
            ids.has(lesson.id)
          )
            throw Error('Offline catalog is invalid.')
          ids.add(lesson.id)
          lessons.push({ id: lesson.id, slug: path.slug, moduleId: path.id })
        }
      }
    }
  }
  if (!lessons.length || lessons.length > MAX_LESSONS) throw Error('Offline catalog size is unsupported.')
  return lessons
}

async function sha256Hex(bytes) {
  if (!globalThis.crypto?.subtle) return ''
  const digest = await crypto.subtle.digest('SHA-256', bytes)
  return [...new Uint8Array(digest)].map((byte) => byte.toString(16).padStart(2, '0')).join('')
}

async function downloadShared(report) {
  if (await sharedReady()) return STATIC_RESOURCES.length
  const cache = await caches.open(SHARED_CACHE)
  await writeJson(cache, SHARED_META_PATH, { version: OFFLINE_VERSION, complete: false, createdAt: Date.now() })
  let count = 0
  await mapLimit(
    STATIC_RESOURCES,
    4,
    async (path) => {
      await fetchStored(cache, bundled(path))
      count++
    },
    (done, total) => report('assets', done, total),
  )
  await writeJson(cache, SHARED_META_PATH, {
    version: OFFLINE_VERSION,
    complete: true,
    resources: count,
    createdAt: Date.now(),
  })
  return count
}

async function downloadActor(actor, name, ids, report, checkSession) {
  await caches.delete(name)
  const cache = await caches.open(name)
  let count = 0
  for (const page of PAGE_RESOURCES) {
    checkSession()
    await fetchStored(cache, page, actor)
    count++
    report('app', count, PAGE_RESOURCES.length + 1)
  }
  const catalogResponse = await fetchStored(cache, '/data/catalog.json')
  count++
  report('app', count, PAGE_RESOURCES.length + 1)
  const catalogBytes = await catalogResponse.clone().arrayBuffer()
  const catalogHash = await sha256Hex(catalogBytes)
  const catalog = JSON.parse(new TextDecoder().decode(catalogBytes))
  // The full index is needed to validate progress from other devices. Fetch
  // lesson bodies and materials only for explicitly installed path IDs.
  const selected = catalog.filter(path => ids.has(path.id))
  if (selected.length !== ids.size || new Set(selected.map(p => p.id)).size !== ids.size)
    throw Error('An installed path is missing. Reload the Marketplace before downloading.')
  const lessons = validateCatalog(selected)
  const contents = new Map(selected.map(({id}) => [id, {id, lessons: [], materials: []}]))
  const materials = new Set()
  await mapLimit(
    lessons,
    6,
    async ({ id, slug, moduleId }) => {
      const response = await fetchStored(cache, '/data/lessons/' + encodeURIComponent(id) + '.json')
      count++
      const lesson = await response.clone().json()
      if (lesson?.id !== id) throw Error('Offline lesson data is invalid.')
      const path = contents.get(moduleId)
      path.lessons.push(id)
      for (const material of Array.isArray(lesson.assets) ? lesson.assets : []) {
        if (!/^[a-z0-9-]+$/.test(material)) throw Error('Offline lesson material is invalid.')
        const name = slug + '-' + material
        if (!materials.has(name)) path.materials.push(name)
        materials.add(name)
      }
      if (materials.size > MAX_MATERIALS) throw Error('Offline lesson materials are unsupported.')
    },
    (done, total) => report('lessons', done, total),
  )
  await mapLimit(
    [...materials],
    5,
    async (id) => {
      await fetchStored(cache, '/data/assets/' + encodeURIComponent(id) + '.json')
      count++
    },
    (done, total) => report('materials', done, total),
  )
  checkSession()
  const resources = count
  await writeJson(cache, ACTOR_META_PATH, {
    version: OFFLINE_VERSION,
    actor,
    complete: true,
    createdAt: Date.now(),
    catalogHash,
    paths: [...contents.values()],
    lessons: lessons.length,
    materials: materials.size,
    resources,
  })
  return { resources, catalogHash, lessons: lessons.length, materials: materials.size }
}

async function download(actor, paths, report) {
  if (!validActor(actor)) throw Error('This account cannot use offline study.')
  if (!Array.isArray(paths) || !paths.length || paths.length > 2000 ||
      paths.some(id => typeof id !== 'string' || !id)) throw Error('Select a valid learning path.')
  const epoch = sessionEpoch
  const checkSession = () => {
    if (epoch !== sessionEpoch) throw Error('Offline setup was cancelled.')
  }
  // Keep the existing library readable while downloading the next selection.
  // Commit by switching one metadata record only after every resource verifies.
  const state = await readState()
  const alternate = !!(await readyCache(actor)) && !state.alternate
  const target = actorCache(actor, alternate)
  try {
    const shared = await downloadShared(report)
    checkSession()
    const result = await downloadActor(actor, target, new Set(paths), report, checkSession)
    checkSession()
    await rememberActor(actor, alternate)
    checkSession()
    await caches.delete(actorCache(actor, !alternate)).catch(() => {})
    return { ...result, resources: result.resources + shared }
  } catch (error) {
    await caches.delete(target)
    if (error.auth) await clearOfflineCaches(actor)
    throw error
  }
}

async function removePath(actor, id) {
  if (activeDownload) throw Error('A download is in progress.')
  const cache = await readyCache(actor)
  if (!cache) return
  const meta = await readJson(cache, ACTOR_META_PATH)
  const path = meta.paths.find(p => p.id === id)
  if (!path) return
  const files = [...path.lessons.map(key => '/data/lessons/' + key + '.json'),
    ...path.materials.map(key => '/data/assets/' + key + '.json')]
  await mapLimit(files, 8, file => cache.delete(absolute(file)))
  meta.paths = meta.paths.filter(p => p.id !== id)
  meta.resources -= files.length
  meta.lessons -= path.lessons.length
  meta.materials -= path.materials.length
  await writeJson(cache, ACTOR_META_PATH, meta)
}

async function clearOfflineCaches(owner) {
  if (owner !== undefined && !validActor(owner)) throw Error('Missing offline profile')
  const state = await readState()
  if (owner && state.current && owner !== state.current) return deleteActor(owner)
  sessionEpoch++
  const target = owner || state.current
  const removed = target ? await deleteActor(target) : false
  const actors = state.actors.filter(entry => entry !== target)
  if (!actors.length) await caches.delete(SHARED_CACHE)
  await writeState({ actors, current: null })
  return removed
}

async function documentActor(response) {
  if (!response.headers.get('content-type')?.includes('text/html')) return null
  try {
    const text = await response.clone().text()
    const match = text.match(/data-actor="((?:local)|(?:[a-f0-9]{64}))"/)
    if (!match) return null
    return match[1]
  } catch {
    return null
  }
}

async function cachedPage(actor, key) {
  const cache = await readyCache(actor)
  if (!cache) return null
  const page = await cache.match(key)
  if (!page || await documentActor(page) !== actor || await currentActor() !== actor) return null
  return page
}

async function offlineResponse() {
  const cache = await caches.open(SHARED_CACHE)
  return (
    (await cache.match(absolute('/offline.html'))) ||
    new Response(
      '<!doctype html><meta charset="utf-8"><title>Offline · Hall Pass</title><h1>Hall Pass is offline</h1><p>Reconnect and reload to continue.</p>',
      { headers: { 'Content-Type': 'text/html; charset=utf-8' } },
    )
  )
}

async function handlePage(event, url) {
  const key = pageKey(url)
  const epoch = sessionEpoch
  const before = await currentActor(event.clientId)
  try {
    const response = await fetch(event.request)
    if (ACCOUNT_PAGES.has(url.pathname) && authFailure(response)) {
      try {
        await clearOfflineCaches(before || undefined)
      } catch {}
    }
    if (ACCOUNT_PAGES.has(url.pathname) && cacheableResponse(response)) {
      const actor = await documentActor(response)
      if (!actor || sessionEpoch !== epoch) return response
      if (before && before !== actor) sessionEpoch++
      await rememberActor(actor)
      if (PROTECTED_PAGES.has(url.pathname)) {
        const cache = await readyCache(actor)
        if (cache) await cache.put(key, response.clone())
      }
    }
    return response
  } catch {
    const cached = sessionEpoch === epoch && PROTECTED_PAGES.has(url.pathname) ? await cachedPage(before, key) : null
    return cached || offlineResponse()
  }
}

async function networkData(event, key, cache, actor) {
  try {
    const response = await fetch(event.request)
    if (authFailure(response) && actor) {
      try {
        await clearOfflineCaches(actor)
      } catch {}
    }
    if (cacheableResponse(response) && await cache.match(key)) await cache.put(key, response.clone())
    return response
  } catch {
    return (await cache.match(key)) || Response.error()
  }
}

async function handleData(event, url) {
  const actor = await currentActor(event.clientId)
  const cache = await readyCache(actor)
  if (!cache) {
    try {
      return await fetch(event.request)
    } catch {
      return Response.error()
    }
  }
  return networkData(event, assetKey(url), cache, actor)
}

async function handleStatic(event, url) {
  if (!(await sharedReady())) {
    try {
      return await fetch(event.request)
    } catch {
      return Response.error()
    }
  }
  const cache = await caches.open(SHARED_CACHE)
  // CSS is independently deployable. Keep the stable key readable by previous
  // workers and refresh the bytes without invalidating the GPUI bundle.
  if (url.pathname === '/learn.css') {
    const key = absolute('/learn.css')
    try {
      const response = await fetch(new Request(key, { cache: 'no-store', redirect: 'error' }))
      if (cacheableResponse(response)) {
        await cache.put(key, response.clone()).catch(() => {})
        return response
      }
    } catch {}
    return (await cache.match(key)) || Response.error()
  }
  // A new HTML document can arrive before its worker activates. Request the
  // exact revision immediately. Never revalidate a pinned pair file by file.
  if (GPUI_QUERY && GPUI_FILES.has(url.pathname)) {
    const current = absolute(bundled(url.pathname))
    const key = /^\?gpui=[a-f0-9]{16}$/.test(url.search) ? url.href : current
    const cached = await cache.match(key)
    if (cached) return cached
    try {
      const options = { cache: 'no-store', redirect: 'error' }
      if (url.pathname === '/gpui/hall.js') {
        const wasm = absolute('/gpui/hall_bg.wasm' + new URL(key).search)
        await cache.addAll([new Request(key, options), new Request(wasm, options)])
        return (await cache.match(key)) || Response.error()
      }
      const response = await fetch(new Request(key, options))
      if (cacheableResponse(response)) await cache.put(key, response.clone()).catch(() => {})
      return response
    } catch {
      // Only entry scripts can fall back to a different revision. The entry
      // itself then requests that revision's matching JS and Wasm together.
      if (url.pathname.startsWith('/gpui/')) return Response.error()
      return (await cache.match(current)) || Response.error()
    }
  }
  const key = assetKey(url)
  const cached = await cache.match(key)
  if (cached) {
    event.waitUntil(
      fetch(event.request)
        .then(async (response) => {
          if (cacheableResponse(response)) await cache.put(key, response.clone())
        })
        .catch(() => {}),
    )
    return cached
  }
  try {
    const response = await fetch(event.request)
    if (cacheableResponse(response)) await cache.put(key, response.clone())
    return response
  } catch {
    return Response.error()
  }
}

async function watchLogout(event) {
  const owner = await currentActor()
  const response = await fetch(event.request)
  if (response.ok || response.status === 401) {
    try {
      await clearOfflineCaches(owner || undefined)
    } catch {}
  }
  return response
}

function reply(event, value) {
  if (event.ports?.length) event.ports[0].postMessage(value)
  else event.source?.postMessage(value)
}

self.addEventListener('install', (event) => {
  event.waitUntil(
    (async () => {
      const cache = await caches.open(SHARED_CACHE)
      const response = await fetch(new Request(absolute('/offline.html'), { cache: 'no-store' }))
      if (cacheableResponse(response)) await cache.put(absolute('/offline.html'), response)
      // Upgrade the reward snapshot producer and all of its consumers together.
      // Cache.addAll is atomic, so an interrupted upgrade keeps the previous
      // bundle usable without clearing anyone's downloaded paths.
      if (await sharedReady()) {
        const bundle = ['/identity.js', '/learn.css', '/catalog.js', '/catalog.css']
        for (const path of GPUI_FILES) {
          const key = bundled(path)
          if (!GPUI_QUERY || !(await cache.match(absolute(key)))) bundle.push(key)
        }
        await cache.addAll(bundle.map(path => new Request(absolute(path), {
          credentials: 'same-origin', cache: 'no-store', redirect: 'error',
        })))
      }
      await self.skipWaiting()
    })(),
  )
})

self.addEventListener('activate', (event) => {
  event.waitUntil(
    (async () => {
      const keep = new Set([SHARED_CACHE, META_CACHE])
      for (const key of await caches.keys()) {
        if (!key.startsWith('hallpass-offline-')) continue
        if (!keep.has(key) && !key.startsWith(ACTOR_PREFIX)) await caches.delete(key)
      }
      // Keep the actor caches intact. Only retire old GPUI entries once all
      // files in this worker's revision have been installed successfully.
      if (GPUI_QUERY && await sharedReady()) {
        const cache = await caches.open(SHARED_CACHE)
        for (const request of await cache.keys()) {
          const url = new URL(request.url)
          if (GPUI_FILES.has(url.pathname) && request.url !== absolute(bundled(url.pathname))) await cache.delete(request)
        }
      }
      await self.clients.claim()
    })(),
  )
})

self.addEventListener('message', (event) => {
  const data = event.data || {}
  if (data.type === 'hp-offline-enable') {
    event.waitUntil(
      (async () => {
        let operation = null
        try {
          if (data.version !== OFFLINE_VERSION) throw Error('Offline worker mismatch. Reload and retry.')
          const report = (phase, done, total) => {
            try {
              event.source?.postMessage({ type: 'hp-offline-progress', actor: data.actor, phase, done, total })
            } catch {}
          }
          if (activeDownload) throw Error('An offline download is already running.')
          operation = download(data.actor, data.paths, report)
          activeDownload = operation
          const result = await operation
          reply(event, { type: 'hp-offline-ready', actor: data.actor, version: OFFLINE_VERSION, ...result })
        } catch (error) {
          reply(event, {
            type: 'hp-offline-error',
            actor: data.actor,
            message: String(error?.message || error || 'Offline download failed.'),
            auth: error?.auth === true,
          })
        } finally {
          if (operation && activeDownload === operation) activeDownload = null
        }
      })(),
    )
  }
  if (data.type === 'hp-offline-remove-path' && data.version === OFFLINE_VERSION && validActor(data.actor)) {
    event.waitUntil(
      removePath(data.actor, data.id)
        .then(() => reply(event, { type: 'hp-offline-path-removed', actor: data.actor }))
        .catch(() => reply(event, { type: 'hp-offline-error', message: 'Retry removal after downloads finish.' })),
    )
  }
  if (data.type === 'hp-offline-clear') {
    event.waitUntil(
      clearOfflineCaches(data.actor)
        .then(removed => reply(event, { type: 'hp-offline-cleared', actor: data.actor, removed }))
        .catch(() => reply(event, { type: 'hp-offline-error', message: 'Could not remove downloads.' })),
    )
  }
})

self.addEventListener('fetch', (event) => {
  const request = event.request
  const url = new URL(request.url)
  if (url.origin !== self.location.origin || request.headers.has('authorization')) return
  if (
    request.method === 'POST' &&
    (url.pathname === '/api/auth/sign-out' || url.pathname === '/api/auth/delete-user')
  ) {
    event.respondWith(watchLogout(event))
    return
  }
  if (request.method !== 'GET' || authPath(url.pathname)) return
  if (request.mode === 'navigate' || ACCOUNT_PAGES.has(url.pathname)) {
    event.respondWith(handlePage(event, url))
    return
  }
  if (url.pathname.startsWith('/data/')) {
    event.respondWith(handleData(event, url))
    return
  }
  if (STATIC_SET.has(url.pathname)) event.respondWith(handleStatic(event, url))
})
