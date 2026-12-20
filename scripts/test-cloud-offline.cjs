const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs/promises')
const vm = require('node:vm')
const os = require('node:os')
const path = require('node:path')
const { execFileSync } = require('node:child_process')
const { createHash, webcrypto } = require('node:crypto')

const ORIGIN = 'https://hallpass.test'
const ACTOR = 'a'.repeat(64)
const OTHER_ACTOR = 'b'.repeat(64)

async function source(file) {
  return fs.readFile(file, 'utf8')
}

function listed(worker, name) {
  const block = worker.match(new RegExp('const ' + name + ' = \\[([\\s\\S]*?)\\n\\]'))
  assert(block, name + ' list missing')
  return [...block[1].matchAll(/'([^']+)'/g)].map((match) => match[1])
}

class MemoryCache {
  constructor(fetchImpl) {
    this.fetch = fetchImpl
    this.entries = new Map()
  }
  key(input) {
    return typeof input === 'string' ? input : input.url
  }
  async put(input, response) {
    this.entries.set(this.key(input), response.clone())
  }
  async keys() {
    return [...this.entries.keys()].map(key => new Request(key))
  }
  async addAll(requests) {
    const responses = await Promise.all(requests.map(this.fetch))
    if (responses.some(response => !response.ok)) throw TypeError('cache addAll failed')
    await Promise.all(requests.map((request, index) => this.put(request, responses[index])))
  }
  async match(input) {
    return this.entries.get(this.key(input))?.clone()
  }
  async delete(input) {
    return this.entries.delete(this.key(input))
  }
}

function memoryCaches(fetchImpl) {
  const stores = new Map()
  return {
    stores,
    async open(name) {
      if (!stores.has(name)) stores.set(name, new MemoryCache(fetchImpl))
      return stores.get(name)
    },
    async delete(name) {
      return stores.delete(name)
    },
    async has(name) {
      return stores.has(name)
    },
    async keys() {
      return [...stores.keys()]
    },
  }
}

function catalogFixture() {
  return [
    {
      id: 'org.hallpass.general',
      slug: 'general',
      title: 'General',
      courses: [
        {
          id: 'course',
          title: 'Course',
          chapters: [
            {
              id: 'chapter',
              title: 'Chapter',
              lessons: [
                {
                  id: 'one-lesson',
                  title: 'One lesson',
                  kind: 'answer',
                  xp: 1,
                  exerciseId: 'exercise-one',
                  revision: 'revision-one',
                },
              ],
            },
          ],
        },
      ],
    },
  ]
}

function contentType(path) {
  if (path.endsWith('.html') || path.startsWith('/settings') || path.startsWith('/workspace') || path.startsWith('/dashboard') || path.startsWith('/learn') || path.startsWith('/curriculum')) return 'text/html'
  if (path.endsWith('.json') || path.endsWith('.webmanifest')) return 'application/json'
  if (path.endsWith('.js')) return 'text/javascript'
  if (path.endsWith('.css')) return 'text/css'
  if (path.endsWith('.wasm')) return 'application/wasm'
  return 'application/octet-stream'
}

function loadWorker(fetchImpl) {
  const listeners = {}
  const caches = memoryCaches(fetchImpl)
  const self = {
    location: { origin: ORIGIN },
    addEventListener(type, listener) {
      listeners[type] ??= []
      listeners[type].push(listener)
    },
    skipWaiting: async () => {},
    clients: { claim: async () => {} },
  }
  const context = vm.createContext({
    self,
    caches,
    fetch: fetchImpl,
    Request,
    Response,
    Headers,
    URL,
    TextDecoder,
    crypto: webcrypto,
    console,
  })
  return { listeners, caches, context }
}

async function evaluate(worker, file = 'website/offline-worker.js') {
  const code = await source(file)
  vm.runInContext(code, worker.context, { filename: file })
}

async function evaluateRevision(worker, revision, css) {
  const code = await source('website/offline-worker.js')
  vm.runInContext(code
    .replace("const GPUI_QUERY = ''", "const GPUI_QUERY = '" + revision + "'")
    .replace('// Reader CSS revision: unstamped', '// Reader CSS revision: ' + css), worker.context)
}

function lifecycle(worker, type) {
  let operation
  worker.listeners[type][0]({ waitUntil(promise) { operation = promise } })
  return operation
}

function port() {
  return {
    messages: [],
    postMessage(message) {
      this.messages.push(message)
    },
  }
}

async function message(worker, data, clientId = 'client-one') {
  const output = port()
  const progress = []
  let pending
  const event = {
    data,
    ports: [output],
    source: { id: clientId, postMessage: (value) => progress.push(value) },
    waitUntil(promise) {
      pending = promise
    },
  }
  for (const listener of worker.listeners.message || []) listener(event)
  assert(pending, 'message handler did not start work')
  await pending
  return { message: output.messages.at(-1), progress }
}

async function fireFetch(worker, input, clientId = 'client-one') {
  const request = typeof input === 'string' ? new Request(input) : input
  let answer
  const pending = []
  const event = {
    request,
    clientId,
    respondWith(promise) {
      answer = promise
    },
    waitUntil(promise) {
      pending.push(promise)
    },
  }
  for (const listener of worker.listeners.fetch || []) listener(event)
  if (!answer) return null
  const response = await answer
  await Promise.allSettled(pending)
  return response
}

function mockNetwork() {
  const network = {
    online: true,
    actor: ACTOR,
    authFailures: new Set(),
    requests: [],
  }
  const fetchImpl = async (input) => {
    const raw = typeof input === 'string' ? input : input.url
    const url = new URL(raw, ORIGIN)
    const path = url.pathname + url.search
    network.requests.push(path)
    if (!network.online) throw TypeError('offline')
    if (network.authFailures.has(url.pathname)) {
      return new Response('authentication required', { status: 401, headers: { 'Content-Type': 'text/plain' } })
    }
    let body = 'asset:' + url.pathname
    if (url.pathname === '/learn.css' && network.readerCSS) body = network.readerCSS
    else if (url.pathname === '/catalog.js' && network.catalogJS) body = network.catalogJS
    else if (url.pathname === '/catalog.css' && network.catalogCSS) body = network.catalogCSS
    else if (url.pathname === '/offline.html') body = '<!doctype html><title>Offline</title>You’re offline'
    else if (url.pathname === '/manifest.webmanifest') body = await source('website/manifest.webmanifest')
    else if (['/workspace', '/dashboard', '/learn', '/curriculum', '/settings'].includes(url.pathname))
      body = `<!doctype html><html><head></head><body data-hosted data-actor="${network.actor}" data-profile="%7B%7D"><main id="main">${url.pathname}</main></body></html>`
    else if (url.pathname === '/data/catalog.json') body = JSON.stringify(network.catalog || catalogFixture())
    else if (url.pathname === '/data/lessons/fieldnotes-start.json') {
      if (network.interrupt) throw TypeError('connection lost')
      body = JSON.stringify({ id: 'fieldnotes-start', assets: [] })
    }
    else if (url.pathname === '/data/lessons/one-lesson.json')
      body = JSON.stringify({ id: 'one-lesson', revision: 'revision-one', assets: ['material', 'recording'], recordings: [{ id: 'recording', kind: 'wav', caption: 'Recording' }], exercise: { id: 'exercise-one', kind: 'answer' } })
    else if (url.pathname === '/data/assets/general-material.json')
      body = JSON.stringify({ id: 'material', kind: 'text', caption: 'Material', data: 'Reference' })
    else if (url.pathname === '/data/assets/general-recording.json')
      body = JSON.stringify({ id: 'recording', kind: 'wav', caption: 'Recording', data: 'UklGRg==' })
    return new Response(body, { status: 200, headers: { 'Content-Type': contentType(url.pathname) } })
  }
  return { network, fetchImpl }
}

test('PWA manifest is valid and install-oriented', async () => {
  const manifest = JSON.parse(await source('website/manifest.webmanifest'))
  assert.equal(manifest.name, 'Hall Pass')
  assert.equal(manifest.short_name, 'Hall Pass')
  assert.equal(manifest.start_url, '/dashboard')
  assert.equal(manifest.shortcuts[0].url, manifest.start_url)
  assert.equal(manifest.scope, '/')
  assert.equal(manifest.display, 'standalone')
  assert.match(manifest.theme_color, /^#[0-9a-f]{6}$/i)
  assert.match(manifest.background_color, /^#[0-9a-f]{6}$/i)
  assert(manifest.icons.some((icon) => icon.src === '/media/AppIcon.svg' && icon.sizes === 'any'))
  assert(manifest.icons.some((icon) => icon.src === '/media/TouchIcon.png' && icon.sizes === '180x180'))
})

test('offline module exports the frozen interface and versions match', async () => {
  const module = await import('../website/offline.js')
  assert.equal(typeof module.enableOffline, 'function')
  assert.equal(typeof module.clearOffline, 'function')
  const worker = await source('website/offline-worker.js')
  const client = await source('website/offline.js')
  const workerVersion = worker.match(/const OFFLINE_VERSION = '([^']+)'/)[1]
  const clientVersion = client.match(/const OFFLINE_VERSION = '([^']+)'/)[1]
  assert.equal(workerVersion, clientVersion)
  assert.equal(module.offlineVersion, workerVersion)
  assert.match(workerVersion, /^\d{4}\.\d{2}\.\d{2}-cloud\.\d+$/)
})

test('download manifest covers GPUI, protected data and runtime without auth endpoints', async () => {
  const worker = await source('website/offline-worker.js')
  const resources = listed(worker, 'STATIC_RESOURCES')
  for (const required of [
    '/shell.js',
    '/cloud.js',
    '/offline.js',
    '/workspace.js',
    '/identity.js',
    '/execution.js',
    '/gpui/hall.js',
    '/gpui/hall_bg.wasm',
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
    '/media/HallPass.svg',
    '/media/Geist-Regular.ttf',
    '/media/GeistMono-Regular.ttf',
  ])
    assert(resources.includes(required), required)
  assert(!resources.some((path) => path.startsWith('/api/') || path.startsWith('/auth/')))
  assert(worker.includes("'/data/catalog.json'"))
  assert(worker.includes("'/data/lessons/'"))
  assert(worker.includes("'/data/assets/'"))
  assert(worker.includes("path.startsWith('/api/')"))
  assert(worker.includes("path.startsWith('/auth/')"))
  assert(worker.includes("request.headers.has('authorization')"))
})

test('first visit after a GPUI deploy updates the dashboard and Guide together and preserves offline study across an interrupted install', async () => {
  const { network, fetchImpl } = mockNetwork()
  const old = loadWorker(fetchImpl)
  await evaluate(old)
  const enabled = await message(old, { type: 'hp-offline-enable', paths: ['org.hallpass.general'], actor: ACTOR, version: '2026.12.18-cloud.1' })
  assert.equal(enabled.message.type, 'hp-offline-ready')
  const cache = await old.caches.open('hallpass-offline-shared-2026.12.18-cloud.1')
  const files = ['/shell.js', '/workspace.js', '/learn.js', '/gpui/hall.js', '/gpui/hall_bg.wasm',
    '/orbit/workspace-guide.js', '/orbit/guide-worker.js', '/orbit/guide.wasm', '/orbit/guide-speech.js']
  for (const file of files) await cache.put(ORIGIN + file, new Response('previous'))

  // The online HTML references new URLs while the old worker is still active.
  const revision = '?gpui=1234567890abcdef'
  const css = '?gpui=fedcba9876543210'
  const pinned = file => file + revision
  for (const file of files.filter(file => file !== '/learn.js')) {
    const response = await fireFetch(old, ORIGIN + pinned(file))
    assert.equal(await response.text(), 'asset:' + file)
  }

  const next = loadWorker(fetchImpl)
  next.context.caches = old.caches
  await evaluateRevision(next, revision, css)
  network.requests.length = 0
  network.authFailures.add('/learn.js')
  await assert.rejects(lifecycle(next, 'install'))
  for (const file of files) assert.equal(await (await cache.match(ORIGIN + file)).text(), 'previous')
  network.authFailures.clear()
  await lifecycle(next, 'install')
  await lifecycle(next, 'activate')
  assert(!network.requests.some(path => path.includes('hall_bg.wasm')), 'already cached Wasm was downloaded twice')
  const future = '?gpui=abcdef9876543210'
  network.authFailures.add('/gpui/hall_bg.wasm')
  assert.equal((await fireFetch(next, ORIGIN + '/gpui/hall.js' + future)).type, 'error')
  assert.equal(await cache.match(ORIGIN + '/gpui/hall.js' + future), undefined)
  network.authFailures.clear()
  network.online = false
  assert.equal(await (await fireFetch(next, ORIGIN + '/learn.css' + future)).text(), 'asset:/learn.css')
  assert.equal(await (await fireFetch(next, ORIGIN + '/learn.js' + future)).text(), 'asset:/learn.js')
  for (const file of files) {
    assert.equal(await cache.match(ORIGIN + file), undefined)
    assert.equal(await (await fireFetch(next, ORIGIN + pinned(file))).text(), 'asset:' + file)
    assert.equal(await (await fireFetch(next, ORIGIN + file)).text(), 'asset:' + file)
  }
  assert.equal((await fireFetch(next, ORIGIN + '/learn?lesson=one-lesson')).status, 200)
  const lesson = await fireFetch(next, ORIGIN + '/data/lessons/one-lesson.json')
  assert.equal((await lesson.json()).id, 'one-lesson')
})

test('CSS-only deployment changes the worker stamp and keeps the old worker stylesheet URL', async () => {
  const fixture = await fs.mkdtemp(path.join(os.tmpdir(), 'hall-pass-css-'))
  try {
    const stamp = path.resolve('website/scripts/revision-dashboard.mjs')
    const files = {
      '.study/shell.js': '',
      '.study/catalog.js': 'original preview',
      '.study/catalog.css': '.preview {}',
      '.study/learn.js': "import('/gpui/math.js'); import('/gpui/hall.js'); await init()",
      '.study/workspace.js': "import('/gpui/math.js'); import('/gpui/hall.js'); await init()",
      '.study/learn.html': '<link rel="stylesheet" href="/learn.css"><script src="/learn.js"></script>',
      '.study/workspace.html': '<script src="/workspace.js"></script><script src="/orbit/guide-speech.js"></script><script src="/orbit/workspace-guide.js"></script>',
      'public/gpui/hall.js': '',
      'public/gpui/hall_bg.wasm': '',
      'public/gpui/math.js': '',
      'public/orbit/guide-speech.js': '',
      'public/orbit/workspace-guide.js': "'/orbit/guide-worker.js'",
      'public/orbit/guide-worker.js': "'/orbit/guide.wasm'",
      'public/orbit/guide.wasm': '',
      'public/offline-worker.js': await source('website/offline-worker.js'),
    }
    async function build(css, catalog = {}) {
      for (const [name, contents] of Object.entries({ ...files, '.study/learn.css': css, ...catalog })) {
        const dest = path.join(fixture, name)
        await fs.mkdir(path.dirname(dest), { recursive: true })
        await fs.writeFile(dest, contents)
      }
      execFileSync(process.execPath, [stamp], { cwd: fixture })
      return {
        html: await source(path.join(fixture, '.study/learn.html')),
        worker: await source(path.join(fixture, 'public/offline-worker.js')),
      }
    }
    const old = await build('.study { padding: 12px }')
    const next = await build('.study { padding: 20px }')
    assert.equal(old.html, next.html)
    assert(next.html.includes('href="/learn.css"'))
    assert.notEqual(old.worker, next.worker)
    assert.equal(old.worker.replace(/Reader CSS revision: [a-f0-9]{16}/, ''),
      next.worker.replace(/Reader CSS revision: [a-f0-9]{16}/, ''))
    for (const [name, contents] of [['.study/catalog.js', 'new shared sampler preview'], ['.study/catalog.css', '.preview { color: red }']]) {
      const updated = await build('.study { padding: 20px }', { [name]: contents })
      assert.equal(next.html, updated.html)
      assert.notEqual(next.worker, updated.worker)
      assert.equal(next.worker.replace(/Catalog revision: [a-f0-9]{16}/, ''),
        updated.worker.replace(/Catalog revision: [a-f0-9]{16}/, ''))
    }
  } finally {
    await fs.rm(fixture, { recursive: true, force: true })
  }
})

test('a CSS-only update retains the stable stylesheet through failure and retries without downloading Wasm', async () => {
  const { network, fetchImpl } = mockNetwork()
  const revision = '?gpui=1234567890abcdef'
  const cssRevision = text => createHash('sha256').update(text).digest('hex').slice(0, 16)
  const css = ORIGIN + '/learn.css'
  const current = await source('website/learn.css')
  const previous = '.study { padding: 12px }'
  const old = loadWorker(fetchImpl)
  await evaluateRevision(old, revision, cssRevision(previous))
  network.readerCSS = previous
  const enabled = await message(old, { type: 'hp-offline-enable', paths: ['org.hallpass.general'], actor: ACTOR, version: '2026.12.18-cloud.1' })
  assert.equal(enabled.message.type, 'hp-offline-ready')
  const cache = await old.caches.open('hallpass-offline-shared-2026.12.18-cloud.1')
  assert.equal(await (await cache.match(css)).text(), previous)

  const next = loadWorker(fetchImpl)
  next.context.caches = old.caches
  await evaluateRevision(next, revision, cssRevision(current))
  network.requests.length = 0
  network.readerCSS = current
  network.authFailures.add('/learn.css')
  await assert.rejects(lifecycle(next, 'install'))
  assert.equal(await (await cache.match(css)).text(), previous)
  assert.equal(await (await fireFetch(next, css + '?gpui=1234567890abcdef')).text(), previous)

  network.online = false
  assert.equal(await (await fireFetch(old, css)).text(), previous)
  assert.equal(await (await fireFetch(next, css)).text(), previous)

  network.online = true
  network.authFailures.clear()
  await lifecycle(next, 'install')
  await lifecycle(next, 'activate')
  assert.equal(await (await cache.match(css)).text(), current)
  assert(!network.requests.some(path => path.includes('.wasm')))
  network.online = false
  for (const url of [css, css + '?gpui=1234567890abcdef']) {
    const response = await fireFetch(next, url)
    assert.equal(response.status, 200)
    assert.equal(await response.text(), current)
  }
  assert.equal((await fireFetch(next, ORIGIN + '/learn')).status, 200)
  assert.equal((await fireFetch(next, ORIGIN + '/gpui/hall_bg.wasm' + revision)).status, 200)
})

test('catalog-only upgrade atomically refreshes preview assets without downloading Wasm', async () => {
  const { network, fetchImpl } = mockNetwork()
  const revision = '?gpui=1234567890abcdef'
  const old = loadWorker(fetchImpl)
  await evaluateRevision(old, revision, 'reader-css')
  network.catalogJS = 'old generated preview'
  network.catalogCSS = '.preview { padding: 10px }'
  const enabled = await message(old, { type: 'hp-offline-enable', paths: ['org.hallpass.general'], actor: ACTOR, version: '2026.12.18-cloud.1' })
  assert.equal(enabled.message.type, 'hp-offline-ready')
  const cache = await old.caches.open('hallpass-offline-shared-2026.12.18-cloud.1')
  const js = ORIGIN + '/catalog.js'
  const css = ORIGIN + '/catalog.css'

  const next = loadWorker(fetchImpl)
  next.context.caches = old.caches
  await evaluateRevision(next, revision, 'reader-css')
  network.catalogJS = 'new generated shared sampler preview'
  network.catalogCSS = '.preview { padding: 20px }'
  network.requests.length = 0
  network.authFailures.add('/catalog.css')
  await assert.rejects(lifecycle(next, 'install'))
  assert.equal(await (await cache.match(js)).text(), 'old generated preview')
  assert.equal(await (await cache.match(css)).text(), '.preview { padding: 10px }')
  network.authFailures.clear()
  await lifecycle(next, 'install')
  await lifecycle(next, 'activate')
  assert(!network.requests.some(path => path.includes('.wasm')))
  network.online = false
  assert.equal(await (await fireFetch(next, js)).text(), network.catalogJS)
  assert.equal(await (await fireFetch(next, css)).text(), network.catalogCSS)
  assert.equal((await fireFetch(next, ORIGIN + '/gpui/hall_bg.wasm' + revision)).status, 200)
})

test('an old worker finishing its first download during installation keeps the successor usable offline', async () => {
  const { network, fetchImpl } = mockNetwork()
  const revision = '?gpui=1234567890abcdef'
  const css = ORIGIN + '/learn.css'
  const old = loadWorker(fetchImpl)
  await evaluateRevision(old, revision, 'old')
  const next = loadWorker(fetchImpl)
  next.context.caches = old.caches
  await evaluateRevision(next, revision, 'next')
  await lifecycle(next, 'install')
  const enabled = await message(old, { type: 'hp-offline-enable', paths: ['org.hallpass.general'], actor: ACTOR, version: '2026.12.18-cloud.1' })
  assert.equal(enabled.message.type, 'hp-offline-ready')
  network.online = false
  await lifecycle(next, 'activate')
  assert.equal(await (await fireFetch(next, css)).text(), 'asset:/learn.css')
  assert.equal((await fireFetch(next, ORIGIN + '/learn')).status, 200)
  assert.equal((await (await fireFetch(next, ORIGIN + '/data/lessons/one-lesson.json')).json()).id, 'one-lesson')
})

test('worker downloads an actor-isolated offline app and serves it without a network', async () => {
  const { network, fetchImpl } = mockNetwork()
  const worker = loadWorker(fetchImpl)
  await evaluate(worker)
  const enabled = await message(worker, { type: 'hp-offline-enable', paths: ['org.hallpass.general'], actor: ACTOR, version: '2026.12.18-cloud.1' })
  assert.equal(enabled.message.type, 'hp-offline-ready')
  assert.equal(enabled.message.lessons, 1)
  assert.equal(enabled.message.materials, 2)
  assert(enabled.progress.some((entry) => entry.phase === 'assets'))
  assert(enabled.progress.some((entry) => entry.phase === 'lessons'))

  const shared = await worker.caches.open('hallpass-offline-shared-2026.12.18-cloud.1')
  const bundle = ['/identity.js', '/shell.js', '/learn.js',
    '/workspace.js', '/gpui/hall.js', '/gpui/hall_bg.wasm',
    '/orbit/workspace-guide.js', '/orbit/guide-worker.js', '/orbit/guide.wasm', '/orbit/guide-speech.js']
  for (const file of bundle) await shared.put(ORIGIN + file, new Response('previous'))
  const install = () => {
    let upgrade
    worker.listeners.install[0]({waitUntil(promise) { upgrade = promise }})
    return upgrade
  }
  network.authFailures.add('/gpui/hall_bg.wasm')
  await assert.rejects(install())
  for (const file of bundle) assert.equal(await (await shared.match(ORIGIN + file)).text(), 'previous')
  network.authFailures.clear()
  await install()
  network.online = false
  for (const file of bundle) assert.equal(await (await fireFetch(worker, ORIGIN + file)).text(), 'asset:' + file)
  const page = await fireFetch(worker, ORIGIN + '/workspace')
  assert.equal(page.status, 200)
  const html = await page.text()
  assert.match(html, new RegExp('data-actor="' + ACTOR + '"'))
  const dashboard = await fireFetch(worker, ORIGIN + '/dashboard?path=general')
  assert.equal(dashboard.status, 200)
  assert.equal(await dashboard.text(), html)
  assert.equal(network.requests.filter(file => file === '/dashboard').length, 1)
  const catalog = await fireFetch(worker, ORIGIN + '/data/catalog.json')
  assert.equal(catalog.status, 200)
  assert.equal((await catalog.json())[0].slug, 'general')
  const recording = await fireFetch(worker, ORIGIN + '/data/assets/general-recording.json')
  assert.equal(recording.status, 200)
  assert.deepEqual(await recording.json(), { id: 'recording', kind: 'wav', caption: 'Recording', data: 'UklGRg==' })
  const runtime = await fireFetch(worker, ORIGIN + '/runtime/pyodide.js')
  assert.equal(runtime.status, 200)
  assert.match(await runtime.text(), /asset:\/runtime\/pyodide\.js/)

  network.online = true
  network.authFailures.add('/data/catalog.json')
  const denied = await fireFetch(worker, ORIGIN + '/data/catalog.json')
  assert.equal(denied.status, 401)
  assert.equal(await denied.text(), 'authentication required')
  assert.equal(worker.caches.stores.has('hallpass-offline-actor-2026.12.18-cloud.1-' + ACTOR), false)

  network.authFailures.clear()
  const cleared = await message(worker, { type: 'hp-offline-clear', actor: ACTOR })
  assert.equal(cleared.message.type, 'hp-offline-cleared')
  assert.equal(worker.caches.stores.has('hallpass-offline-actor-2026.12.18-cloud.1-' + ACTOR), false)
  assert.equal(worker.caches.stores.has('hallpass-offline-shared-2026.12.18-cloud.1'), false)
  network.online = false
  const fallback = await fireFetch(worker, ORIGIN + '/workspace')
  const fallbackText = await fallback.text()
  assert.match(fallbackText, /offline/i)
  assert.doesNotMatch(fallbackText, new RegExp('data-actor="' + ACTOR + '"'))
})

test('recording authentication failures invalidate the offline recording cache', async () => {
  const { network, fetchImpl } = mockNetwork()
  const worker = loadWorker(fetchImpl)
  await evaluate(worker)
  await message(worker, { type: 'hp-offline-enable', paths: ['org.hallpass.general'], actor: ACTOR, version: '2026.12.18-cloud.1' })
  const recording = ORIGIN + '/data/assets/general-recording.json'
  network.authFailures.add('/data/assets/general-recording.json')
  assert.equal((await fireFetch(worker, recording)).status, 401)
  network.online = false
  assert.equal((await fireFetch(worker, recording)).status, 0)
})

test('a different signed-in actor cannot use another actor cache', async () => {
  const { network, fetchImpl } = mockNetwork()
  const worker = loadWorker(fetchImpl)
  await evaluate(worker)
  const enabled = await message(worker, { type: 'hp-offline-enable', paths: ['org.hallpass.general'], actor: ACTOR, version: '2026.12.18-cloud.1' })
  assert.equal(enabled.message.type, 'hp-offline-ready')
  const firstCache = 'hallpass-offline-actor-2026.12.18-cloud.1-' + ACTOR
  assert(worker.caches.stores.has(firstCache))

  network.actor = OTHER_ACTOR
  const online = await fireFetch(worker, ORIGIN + '/workspace', 'client-two')
  assert.equal(online.status, 200)
  network.online = false
  const offline = await fireFetch(worker, ORIGIN + '/workspace', 'client-two')
  const body = await offline.text()
  assert.doesNotMatch(body, new RegExp('data-actor="' + ACTOR + '"'))
  assert.match(body, /offline/i)
  assert.equal(worker.caches.stores.has(firstCache), false)
  assert.equal((await fireFetch(worker, ORIGIN + '/data/assets/general-recording.json', 'client-two')).status, 0)
})

test('successful sign-out response purges the offline account cache', async () => {
  const { fetchImpl } = mockNetwork()
  const worker = loadWorker(fetchImpl)
  await evaluate(worker)
  await message(worker, { type: 'hp-offline-enable', paths: ['org.hallpass.general'], actor: ACTOR, version: '2026.12.18-cloud.1' })
  const cache = 'hallpass-offline-actor-2026.12.18-cloud.1-' + ACTOR
  assert(worker.caches.stores.has(cache))
  const response = await fireFetch(worker, new Request(ORIGIN + '/api/auth/sign-out', { method: 'POST' }))
  assert.equal(response.status, 200)
  assert.equal(worker.caches.stores.has(cache), false)
})

test('auth and session GET requests bypass the offline worker', async () => {
  const { fetchImpl } = mockNetwork()
  const worker = loadWorker(fetchImpl)
  await evaluate(worker)
  for (const path of ['/api/me', '/api/sync', '/auth/options', '/api/auth/callback']) {
    assert.equal(await fireFetch(worker, ORIGIN + path), null, path)
  }
})

test('offline fallback page is standalone and explains the trust boundary', async () => {
  const page = await source('website/offline.html')
  assert.match(page, /You’re offline/)
  assert.match(page, /trusted device/)
  assert.match(page, /remove downloads.*queued edits stay/)
  assert.doesNotMatch(page, /<script\s+src=/)
  assert.doesNotMatch(page, /localStorage|indexedDB|password|token/i)
})

test('offline downloads require explicit installs, retain the full index and remove only the selected path', async () => {
  const {network, fetchImpl} = mockNetwork()
  const another = catalogFixture()[0]
  another.id = 'edu.fieldnotes'
  another.slug = 'fieldnotes'
  another.courses[0].chapters[0].lessons[0].id = 'fieldnotes-start'
  network.catalog = [...catalogFixture(), another]
  const worker = loadWorker(fetchImpl)
  await evaluate(worker)
  const req = {type:'hp-offline-enable', actor:ACTOR, version:'2026.12.18-cloud.1'}
  for (const paths of [undefined, [], ['missing']]) {
    const {message: result} = await message(worker,{...req,paths})
    assert.equal(result.type,'hp-offline-error')
  }
  const {message: stored} = await message(worker,{...req,paths:['org.hallpass.general']})
  assert.equal(stored.lessons,1)
  assert(!network.requests.some(path => path.includes('/fieldnotes-start')))
  network.interrupt = true
  const both = {...req, paths:['org.hallpass.general', 'edu.fieldnotes']}
  assert.equal((await message(worker,both)).message.type, 'hp-offline-error')
  network.online = false
  const fetchData = path => fireFetch(worker, ORIGIN + '/data/' + path + '.json')
  assert.equal((await (await fetchData('catalog')).json()).length,2)
  assert.equal((await fetchData('lessons/one-lesson')).status,200)
  assert.equal((await fetchData('lessons/fieldnotes-start')).status,0)
  network.online = true
  network.interrupt = false
  assert.equal((await message(worker,both)).message.lessons,2)
  assert.equal((await worker.caches.keys()).filter(name => name.includes('-actor-')).length,1)
  network.online = false
  const {message: removed} = await message(worker,{...req,type:'hp-offline-remove-path',id:'org.hallpass.general'})
  assert.equal(removed.type,'hp-offline-path-removed')
  assert.equal((await fetchData('lessons/one-lesson')).status,0)
  assert.equal((await fetchData('assets/general-material')).status,0)
  assert.equal((await fetchData('assets/general-recording')).status,0)
  assert.equal((await fetchData('lessons/fieldnotes-start')).status,200)
  assert.equal((await fetchData('catalog')).status,200)
  await message(worker,{...req,type:'hp-offline-clear'})
  assert.equal((await worker.caches.keys()).some(name => name.includes('-actor-')),false)
})

test('a stale tab cannot download pages belonging to another account', async () => {
  const { network, fetchImpl } = mockNetwork()
  network.actor = OTHER_ACTOR
  const worker = loadWorker(fetchImpl)
  await evaluate(worker)
  const result = await message(worker, { type: 'hp-offline-enable', paths: ['org.hallpass.general'], actor: ACTOR, version: '2026.12.18-cloud.1' })
  assert.equal(result.message.type, 'hp-offline-error')
  assert.equal((await worker.caches.keys()).some(name => name.includes('-actor-')), false)
  network.online = false
  const page = await fireFetch(worker, ORIGIN + '/workspace')
  assert.doesNotMatch(await page.text(), /data-actor=/)
})

test('logout during asset download prevents late private cache creation', async () => {
  const { fetchImpl } = mockNetwork()
  let release, started
  const gate = new Promise(resolve => { release = resolve })
  const ready = new Promise(resolve => { started = resolve })
  const worker = loadWorker(async request => {
    if (new URL(request.url).pathname === '/shell.js') {
      started()
      await gate
    }
    return fetchImpl(request)
  })
  await evaluate(worker)
  const download = message(worker, { type: 'hp-offline-enable', paths: ['org.hallpass.general'], actor: ACTOR, version: '2026.12.18-cloud.1' })
  await ready
  await fireFetch(worker, new Request(ORIGIN + '/api/auth/sign-out', { method: 'POST' }))
  release()
  assert.equal((await download).message.type, 'hp-offline-error')
  assert.equal((await worker.caches.keys()).some(name => name.includes('-actor-')), false)
})

test('switching accounts via settings also invalidates offline study', async () => {
  const { network, fetchImpl } = mockNetwork()
  const worker = loadWorker(fetchImpl)
  await evaluate(worker)
  const result = await message(worker, { type: 'hp-offline-enable', paths: ['org.hallpass.general'], actor: ACTOR, version: '2026.12.18-cloud.1' })
  assert.equal(result.message.type, 'hp-offline-ready')
  network.actor = OTHER_ACTOR
  await fireFetch(worker, ORIGIN + '/settings')
  network.online = false
  for (const path of ['/workspace', '/settings']) {
    const page = await fireFetch(worker, ORIGIN + path)
    assert.doesNotMatch(await page.text(), /data-actor=/)
  }
})
