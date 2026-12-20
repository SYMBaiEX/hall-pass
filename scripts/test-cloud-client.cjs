const test = require('node:test')
const assert = require('node:assert/strict')

const clone = value => value === undefined ? undefined : structuredClone(value)
const actorA = 'a'.repeat(64)
const actorB = 'b'.repeat(64)

function makeCatalog(count = 2) {
  const lessons = Array.from({ length: count }, (_, index) => ({
    id: 'lesson-' + (index + 1),
    title: 'Lesson ' + (index + 1),
    kind: 'answer',
    exerciseId: 'exercise-' + (index + 1),
    revision: 'revision-' + (index + 1),
  }))
  return [{
    id: 'path',
    slug: 'path',
    title: 'Path',
    courses: [{ id: 'course', title: 'Course', chapters: [{ id: 'chapter', title: 'Chapter', lessons }] }],
  }]
}

const catalog = makeCatalog()
const lesson1 = catalog[0].courses[0].chapters[0].lessons[0]
const lesson2 = catalog[0].courses[0].chapters[0].lessons[1]
const passValue = lesson => ({ exerciseId: lesson.exerciseId, revision: lesson.revision })

class FakeRequest {
  constructor() {
    this.result = undefined
    this.error = null
  }
}

class FakeStoreDefinition {
  constructor(keyPath) {
    this.keyPath = keyPath
    this.data = new Map()
  }
}

class FakeDatabase {
  constructor(name) {
    this.name = name
    this.stores = new Map()
    this.objectStoreNames = { contains: key => this.stores.has(key) }
  }

  createObjectStore(name, options) {
    const store = new FakeStoreDefinition(options.keyPath)
    this.stores.set(name, store)
    return store
  }

  transaction(name) {
    return new FakeTransaction(this, name)
  }

  close() {}
}

class FakeTransaction {
  constructor(database, name) {
    this.database = database
    this.name = name
    this.finished = false
  }

  objectStore(name) {
    return new FakeObjectStore(this, this.database.stores.get(name))
  }

  request(store, produce) {
    const request = new FakeRequest()
    queueMicrotask(() => {
      try {
        request.result = produce()
        queueMicrotask(() => {
          request.onsuccess?.()
          this.complete()
        })
      } catch (error) {
        request.error = error
        queueMicrotask(() => {
          request.onerror?.()
          this.fail(error)
        })
      }
    })
    return request
  }

  complete() {
    if (this.finished) return
    this.finished = true
    this.oncomplete?.()
  }

  fail(error) {
    if (this.finished) return
    this.finished = true
    this.error = error
    this.onerror?.()
  }
}

class FakeObjectStore {
  constructor(transaction, definition) {
    this.transaction = transaction
    this.definition = definition
  }

  get(key) {
    return this.transaction.request(this, () => clone(this.definition.data.get(key)))
  }

  getAll() {
    return this.transaction.request(this, () => clone([...this.definition.data.values()]))
  }

  put(value) {
    return this.transaction.request(this, () => {
      const key = value[this.definition.keyPath]
      if (key == null) throw Error('Missing object store key')
      this.definition.data.set(key, clone(value))
      return key
    })
  }

  delete(key) {
    return this.transaction.request(this, () => this.definition.data.delete(key))
  }
}

class FakeIDBFactory {
  constructor() {
    this.databases = new Map()
  }

  open(name) {
    const request = new FakeRequest()
    queueMicrotask(() => {
      let database = this.databases.get(name)
      if (!database) {
        database = new FakeDatabase(name)
        this.databases.set(name, database)
        request.result = database
        request.onupgradeneeded?.()
      } else request.result = database
      queueMicrotask(() => request.onsuccess?.())
    })
    return request
  }
}

function rows(database, store) {
  return clone([...database.stores.get(store).data.values()])
}

function record(database, store, key) {
  return clone(database.stores.get(store).data.get(key))
}

class FakeCustomEvent {
  constructor(type, init = {}) {
    this.type = type
    this.detail = init.detail
  }
}

function makeBroadcastClass() {
  const channels = new Map()
  return class FakeBroadcastChannel {
    constructor(name) {
      this.name = name
      this.closed = false
      if (!channels.has(name)) channels.set(name, new Set())
      channels.get(name).add(this)
    }

    postMessage(message) {
      for (const channel of channels.get(this.name) || []) {
        if (channel === this || channel.closed) continue
        queueMicrotask(() => channel.onmessage?.({ data: clone(message) }))
      }
    }

    close() {
      this.closed = true
      channels.get(this.name)?.delete(this)
    }
  }
}

class StorageGroup {
  constructor() {
    this.data = new Map()
    this.windows = new Set()
  }

  attach(window) {
    this.windows.add(window)
  }

  storage(owner) {
    const group = this
    return {
      get length() { return group.data.size },
      key(index) { return [...group.data.keys()][index] ?? null },
      getItem(key) {
        key = String(key)
        return group.data.has(key) ? group.data.get(key) : null
      },
      setItem(key, value) {
        key = String(key)
        group.data.set(key, String(value))
        group.notify(owner, key)
      },
      removeItem(key) {
        key = String(key)
        group.data.delete(key)
        group.notify(owner, key)
      },
    }
  }

  notify(owner, key) {
    for (const window of this.windows) {
      if (window === owner) continue
      queueMicrotask(() => window.dispatchEvent({ type: 'storage', key }))
    }
  }
}

class FakeWindow {
  constructor({ group, indexedDB, fetch, actor, BroadcastChannel }) {
    this.listeners = new Map()
    this.documentListeners = new Map()
    this.localStorage = group.storage(this)
    this.indexedDB = indexedDB
    this.fetch = fetch
    this.crypto = globalThis.crypto
    this.navigator = { onLine: true }
    this.CustomEvent = FakeCustomEvent
    this.BroadcastChannel = BroadcastChannel
    this.hpKey = key => key + '.' + actor
    this.document = {
      hidden: false,
      body: { dataset: { actor } },
      addEventListener: (type, listener) => this.addDocumentListener(type, listener),
      removeEventListener: (type, listener) => this.removeDocumentListener(type, listener),
    }
    group.attach(this)
  }

  addDocumentListener(type, listener) {
    if (!this.documentListeners.has(type)) this.documentListeners.set(type, new Set())
    this.documentListeners.get(type).add(listener)
  }

  removeDocumentListener(type, listener) {
    this.documentListeners.get(type)?.delete(listener)
  }

  addEventListener(type, listener) {
    if (!this.listeners.has(type)) this.listeners.set(type, new Set())
    this.listeners.get(type).add(listener)
  }

  removeEventListener(type, listener) {
    this.listeners.get(type)?.delete(listener)
  }

  dispatchEvent(event) {
    for (const listener of this.listeners.get(event.type) || []) listener.call(this, event)
    return true
  }
}

function makeWorld({ fetch }) {
  return {
    indexedDB: new FakeIDBFactory(),
    group: new StorageGroup(),
    BroadcastChannel: makeBroadcastClass(),
    fetch,
    window(actor) {
      return new FakeWindow({
        group: this.group,
        indexedDB: this.indexedDB,
        fetch: this.fetch,
        actor,
        BroadcastChannel: this.BroadcastChannel,
      })
    },
  }
}

function jsonResponse(value, status = 200) {
  return {
    ok: status >= 200 && status < 300,
    status,
    json: async () => clone(value),
  }
}

function makeServer({ data = catalog, onSync, onIdentity } = {}) {
  const calls = []
  let catalogCalls = 0
  const fetch = async (url, init = {}) => {
    if (url === '/data/catalog.json') {
      catalogCalls++
      return jsonResponse(data)
    }
    if (url === '/api/me') {
      const {actor} = JSON.parse(init.body)
      if (onIdentity) return onIdentity(actor)
      return jsonResponse({actor})
    }
    if (url !== '/api/sync') throw Error('Unexpected request ' + url)
    const body = JSON.parse(init.body)
    calls.push(body)
    const outcome = await onSync?.(body, calls.length) || {}
    if (outcome.status) return {
      ...jsonResponse(outcome.body || {}, outcome.status),
      headers:new Headers(outcome.headers || {}),
    }
    const rejected = outcome.rejected ?? []
    const rejectedIds = new Set(rejected.map(entry => entry.id))
    return jsonResponse({
      cursor: outcome.cursor ?? body.cursor + body.ops.length,
      provider: outcome.provider || 'email',
      resolvedConflictIds: outcome.resolvedConflictIds || [],
      draftResults: outcome.draftResults || body.ops.filter(op => op.kind === 'draft' && !rejectedIds.has(op.id)).map(op => {
        const conflict = outcome.changes?.find(change => change.kind === 'conflict' && change.value.origin === op.id)
        return { id: op.id, headId: conflict?.value.conflictWith ?? op.id, conflictId: conflict?.id || '' }
      }),
      changes: outcome.changes ?? [],
      acked: outcome.acked ?? body.ops.filter(op => !rejectedIds.has(op.id)).map(op => op.id),
      rejected,
      more: outcome.more ?? false,
    })
  }
  return { fetch, calls, catalogCalls: () => catalogCalls }
}

async function start(window) {
  const previous = globalThis.window
  globalThis.window = window
  try {
    const module = await import('../website/cloud.js')
    return await module.startCloud()
  } finally {
    if (previous === undefined) delete globalThis.window
    else globalThis.window = previous
  }
}

async function until(predicate, message = 'condition was not reached') {
  for (let attempt = 0; attempt < 100; attempt++) {
    if (predicate()) return
    await new Promise(resolve => setImmediate(resolve))
  }
  assert.fail(message)
}

function watch(window) {
  const events = { status: [], changes: [] }
  window.addEventListener('hp-cloud-status', event => events.status.push(event.detail))
  window.addEventListener('hp-cloud-change', event => events.changes.push(event.detail))
  return events
}

function seedPractice(group, actor, value) {
  group.data.set('hallpass.practice.v1.' + actor, JSON.stringify(value))
}

function readPractice(group, actor) {
  return JSON.parse(group.data.get('hallpass.practice.v1.' + actor))
}

test('initial import is durable, catalog-exact, actor-scoped and commits acknowledgements', async () => {
  let release
  const gate = new Promise(resolve => { release = resolve })
  const server = makeServer({
    onSync: async (body, count) => {
      if (count === 1) await gate
      return { cursor: 20 }
    },
  })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const events = watch(window)
  seedPractice(world.group, actorA, {
    completed: [lesson1.id, 'unknown-lesson'],
    versions: { [lesson1.id]: lesson1.revision },
    drafts: {
      [lesson1.id]: { text: 'local draft', exerciseId: lesson1.exerciseId, revision: lesson1.revision },
      bad: { text: 'wrong exercise', exerciseId: 'wrong', revision: 'wrong' },
    },
  })
  seedPractice(world.group, actorB, { completed: [lesson2.id], versions: {} })
  world.group.data.set('hallpass.practice.v1', JSON.stringify({ completed: [lesson2.id] }))
  world.group.data.set('hallpass.desk.v1.' + actorA, JSON.stringify({ plan: { goal: 5, minutes: 20 } }))
  world.group.data.set('hallpass.reading.large.' + actorA, '1')

  const client = await start(window)
  await until(() => server.calls.length === 1, 'first sync request')
  const database = world.indexedDB.databases.get('hallpass-cloud-' + actorA)
  assert(database, 'actor IndexedDB partition exists')
  assert.equal(world.indexedDB.databases.has('hallpass-cloud-' + actorB), false)
  assert.equal(rows(database, 'ops').length, 4, 'ops are durable before the network reply')
  release()
  assert.equal(await window.hpSyncNow(), true)

  assert.equal(server.calls.length, 1)
  const ops = server.calls[0].ops
  assert.deepEqual(ops.map(op => op.kind), ['pass', 'draft', 'pref', 'pref'])
  assert.deepEqual(ops[0], {
    id: ops[0].id,
    kind: 'pass',
    key: lesson1.id,
    value: passValue(lesson1),
    at: ops[0].at,
  })
  assert.equal(ops[1].key, lesson1.id)
  assert.deepEqual(ops[1].value, {
    text: 'local draft',
    exerciseId: lesson1.exerciseId,
    revision: lesson1.revision,
    base: '',
  })
  assert.deepEqual(ops.slice(2).map(op => [op.key, op.value]), [['goal', 5], ['large', true]])
  assert.equal(new Set(ops.map(op => op.id)).size, ops.length)
  assert(ops.every(op => !['unknown-lesson', 'bad', lesson2.id].includes(op.key)))
  assert.equal(rows(database, 'ops').length, 0)
  assert.equal(record(database, 'meta', 'cursor').value, 20)
  assert.equal(record(database, 'meta', 'imported').value, true)
  assert(record(database, 'snapshots', 'semantic'), 'semantic snapshot exists')
  assert.deepEqual(events.status.at(-1), { state: 'synced', pending: 0 })
  client.stop()
})

for (const stalled of ['catalog', 'sync headers', 'sync body', 'account']) {
  test('a stalled ' + stalled + ' releases the writer and retries safely', async t => {
    t.mock.timers.enable({ apis: ['setTimeout'] })
    const server = makeServer({
      onSync: (_, n) => stalled === 'account' && n === 1 ? { status: 401 } : {},
    })
    const world = makeWorld(server)
    const window = world.window(actorA)
    const events = watch(window)
    seedPractice(world.group, actorA, { completed: [lesson1.id], versions: {} })
    const endpoint = stalled === 'catalog' ? '/data/catalog.json' : stalled === 'account' ? '/api/me' : '/api/sync'
    let waiting = false
    window.fetch = async (url, init) => {
      const response = await server.fetch(url, init)
      if (url !== endpoint || waiting) return response
      const wait = () => new Promise((_, reject) => {
        init.signal.addEventListener('abort', () => reject(init.signal.reason), { once: true })
        waiting = true
      })
      return stalled === 'sync body' ? { ...response, json: wait } : wait()
    }
    const client = await start(window)
    t.after(() => client.stop())
    if (stalled === 'account') assert.equal(await window.hpSyncNow(), false)
    const current = window.hpSyncNow()
    await until(() => waiting, 'request stalled with an abort signal')
    t.mock.timers.tick(12000)
    assert.equal(await current, false)
    assert.equal(window.localStorage.getItem(client.leaseKey), null)
    assert.equal(events.status.at(-1).state, stalled === 'account' ? 'signin' : 'offline')
    assert.equal(await window.hpSyncNow(), true)
    assert.equal(server.calls.at(-1).ops.length, 1)
    assert.deepEqual(server.calls.at(-1).ops, server.calls[0].ops)
    assert.deepEqual(await client.getOps(), [])
  })
}

test('a lost sync response is retried with the same durable op ids', async () => {
  let fail = true
  const server = makeServer({
    onSync: () => {
      if (fail) {
        fail = false
        throw Error('response lost after write')
      }
      return {}
    },
  })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const events = watch(window)
  seedPractice(world.group, actorA, { completed: [lesson1.id], versions: {} })
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), false)
  assert(events.status.some(detail => detail.state === 'offline'))
  const database = world.indexedDB.databases.get('hallpass-cloud-' + actorA)
  assert.equal(rows(database, 'ops').length, 1)
  const firstIds = server.calls[0].ops.map(op => op.id)
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(server.calls.length, 2)
  assert.deepEqual(server.calls[1].ops.map(op => op.id), firstIds)
  assert.equal(rows(database, 'ops').length, 0)
  client.stop()
})

test('rejected ops are removed and are not endlessly retried', async () => {
  const server = makeServer({
    onSync: body => ({ rejected: body.ops.map(op => ({ id: op.id, reason: 'stale base' })) }),
  })
  const world = makeWorld(server)
  const window = world.window(actorA)
  seedPractice(world.group, actorA, {
    drafts: { [lesson1.id]: { text: 'conflict', exerciseId: lesson1.exerciseId, revision: lesson1.revision } },
  })
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), true)
  const database = world.indexedDB.databases.get('hallpass-cloud-' + actorA)
  assert.equal(rows(database, 'ops').length, 0)
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(server.calls.length, 2)
  assert.equal(server.calls[1].ops.length, 0)
  client.stop()
})

test('a follow-up draft edit is based on the acknowledged draft op', async () => {
  const server = makeServer()
  const world = makeWorld(server)
  const window = world.window(actorA)
  seedPractice(world.group, actorA, {
    drafts: { [lesson1.id]: { text: 'first', exerciseId: lesson1.exerciseId, revision: lesson1.revision } },
  })
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), true)
  const firstOp = server.calls[0].ops.find(op => op.kind === 'draft')
  assert.equal(firstOp.value.base, '')
  const practice = readPractice(world.group, actorA)
  practice.drafts[lesson1.id].text = 'second'
  world.group.data.set('hallpass.practice.v1.' + actorA, JSON.stringify(practice))
  assert.equal(await window.hpSyncNow(), true)
  const secondOp = server.calls[1].ops.find(op => op.kind === 'draft')
  assert(secondOp)
  assert.equal(secondOp.value.text, 'second')
  assert.equal(secondOp.value.base, firstOp.id)
  client.stop()
})

test('remote passes, drafts and preferences apply once and raise hp-cloud-change', async () => {
  const remote = [
    { id: 'remote-pass', kind: 'pass', key: lesson1.id, value: passValue(lesson1), at: 1000 },
    {
      id: 'remote-draft',
      kind: 'draft',
      key: lesson2.id,
      value: { text: 'server draft', exerciseId: lesson2.exerciseId, revision: lesson2.revision, base: '' },
      at: 1001,
    },
    { id: 'remote-goal', kind: 'pref', key: 'goal', value: 4, at: 1002 },
    { id: 'remote-large', kind: 'pref', key: 'large', value: true, at: 1003 },
  ]
  let first = true
  const server = makeServer({
    onSync: body => {
      if (!first) return { cursor: body.cursor }
      first = false
      return { cursor: 4, changes: remote }
    },
  })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const events = watch(window)
  world.group.data.set('hallpass.desk.v1.' + actorA, JSON.stringify({ plan: { minutes: 20 } }))
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), true)

  const practice = readPractice(world.group, actorA)
  assert(practice.completed.includes(lesson1.id))
  assert.equal(practice.versions[lesson1.id], lesson1.revision)
  assert.equal(practice.drafts[lesson2.id].text, 'server draft')
  assert.equal(practice.drafts[lesson2.id].exerciseId, lesson2.exerciseId)
  const desk = JSON.parse(world.group.data.get('hallpass.desk.v1.' + actorA))
  assert.deepEqual(desk.plan, { minutes: 20, goal: 4 })
  assert.equal(world.group.data.get('hallpass.reading.large.' + actorA), '1')
  assert.equal(events.changes.length, 1)
  assert.deepEqual([...events.changes[0].keys].sort(), [lesson1.id, lesson2.id, 'goal', 'large'].sort())
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(server.calls.length, 2)
  assert.equal(server.calls[1].ops.length, 0, 'applied remote state is not uploaded again')
  client.stop()
})

test('an edit made during an in-flight sync is preserved and uploaded in the follow-through batch', async () => {
  let release
  const gate = new Promise(resolve => { release = resolve })
  const server = makeServer({
    onSync: async (body, count) => {
      if (count !== 1) return { cursor: body.cursor + body.ops.length }
      await gate
      return {
        cursor: 8,
        changes: [{
          id: 'remote-draft-in-flight',
          kind: 'draft',
          key: lesson1.id,
          value: { text: 'remote', exerciseId: lesson1.exerciseId, revision: lesson1.revision, base: '' },
          at: 1000,
        }],
      }
    },
  })
  const world = makeWorld(server)
  const window = world.window(actorA)
  seedPractice(world.group, actorA, {
    drafts: { [lesson1.id]: { text: 'before sync', exerciseId: lesson1.exerciseId, revision: lesson1.revision } },
  })
  const client = await start(window)
  await until(() => server.calls.length === 1, 'in-flight sync request')
  const practice = readPractice(world.group, actorA)
  practice.drafts[lesson1.id].text = 'edited while syncing'
  world.group.data.set('hallpass.practice.v1.' + actorA, JSON.stringify(practice))
  release()
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(readPractice(world.group, actorA).drafts[lesson1.id].text, 'edited while syncing')
  assert.equal(server.calls.length, 2, 'the post-commit scan uploads the new edit without another prompt')
  const followUp = server.calls[1].ops.find(op => op.kind === 'draft')
  assert(followUp)
  assert.equal(followUp.value.text, 'edited while syncing')
  client.stop()
})

test('concurrent local draft and preference edits are never overwritten by older remote ops', async () => {
  let first = true
  const server = makeServer({
    onSync: body => {
      if (!first) return { cursor: body.cursor + body.ops.length }
      first = false
      return {
        cursor: 10,
        changes: [
          {
            id: 'remote-draft',
            kind: 'draft',
            key: lesson1.id,
            value: { text: 'remote overwrite', exerciseId: lesson1.exerciseId, revision: lesson1.revision, base: '' },
            at: 1000,
          },
          { id: 'remote-goal', kind: 'pref', key: 'goal', value: 2, at: 1001 },
        ],
        acked: body.ops.filter(op => op.kind === 'pref').map(op => op.id),
        rejected: body.ops.filter(op => op.kind === 'draft').map(op => ({ id: op.id, reason: 'stale base' })),
      }
    },
  })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const events = watch(window)
  seedPractice(world.group, actorA, {
    drafts: { [lesson1.id]: { text: 'mine', exerciseId: lesson1.exerciseId, revision: lesson1.revision } },
  })
  world.group.data.set('hallpass.desk.v1.' + actorA, JSON.stringify({ plan: { goal: 7 } }))
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(readPractice(world.group, actorA).drafts[lesson1.id].text, 'mine')
  assert.equal(JSON.parse(world.group.data.get('hallpass.desk.v1.' + actorA)).plan.goal, 7)
  assert.equal(events.changes.length, 0)

  const practice = readPractice(world.group, actorA)
  practice.drafts[lesson1.id].text = 'mine revised after seeing the conflict'
  world.group.data.set('hallpass.practice.v1.' + actorA, JSON.stringify(practice))
  assert.equal(await window.hpSyncNow(), true)
  const upload = server.calls.at(-1).ops.find(op => op.kind === 'draft')
  assert(upload, 'a later user edit is uploaded')
  assert.equal(upload.value.text, 'mine revised after seeing the conflict')
  assert.equal(upload.value.base, 'remote-draft', 'the later edit is based on the newest server draft')
  client.stop()
})

test('gateway pause defers all retries across restarts while queuing new work per account', async t => {
  let clock = Date.now()
  t.mock.method(Date, 'now', () => clock)
  const server = makeServer({onSync: (_, n) => n === 1 ? {status:503, headers:{'Retry-After':'60'}} : {}})
  const world = makeWorld(server)
  seedPractice(world.group, actorA, {completed:[lesson1.id], versions:{}})
  const first = world.window(actorA)
  const events = watch(first)
  const client = await start(first)
  t.after(() => client.stop())
  assert.equal(await first.hpSyncNow(), false)
  assert.deepEqual(events.status.at(-1), {state:'paused',pending:1})
  assert.equal(await client.meta('retryAt'), clock + 60000)
  const [original] = server.calls[0].ops
  clock += 15000
  first.dispatchEvent({type:'online'})
  assert.equal(await first.hpSyncNow(), false)
  assert.equal(server.calls.length, 1)
  client.stop()
  const fresh = world.window(actorA)
  const reopened = watch(fresh)
  const next = await start(fresh)
  t.after(() => next.stop())
  assert.equal(await fresh.hpSyncNow(), false)
  const state = readPractice(world.group, actorA)
  state.drafts = {[lesson1.id]:{text:'new edit during pause',...passValue(lesson1)}}
  world.group.data.set('hallpass.practice.v1.' + actorA, JSON.stringify(state))
  clock += 44999
  assert.equal(await fresh.hpSyncNow(), false)
  assert.deepEqual(reopened.status.at(-1), {state:'paused',pending:2})
  assert.equal(server.calls.length, 1)
  const other = world.window(actorB)
  const second = await start(other)
  t.after(() => second.stop())
  assert.equal(await other.hpSyncNow(), true)
  assert.deepEqual(server.calls[1].ops, [])
  clock++
  assert.equal(await fresh.hpSyncNow(), true)
  assert.equal(server.calls.length, 3)
  assert.deepEqual(server.calls[2].ops[0], original)
  assert.equal(server.calls[2].ops[1].value.text, 'new edit during pause')
  assert.deepEqual(await next.getOps(), [])
})

test('invalid retry headers cannot block a client indefinitely', async t => {
  for (const delay of ['0','1.5','-5','later','3601']) {
    const server = makeServer({onSync: () => ({status:429, headers:{'Retry-After':delay}})})
    const win = makeWorld(server).window(actorA)
    const events = watch(win)
    const client = await start(win)
    t.after(() => client.stop())
    assert.equal(await win.hpSyncNow(), false)
    assert.equal(events.status.at(-1).state, 'error')
    assert.equal(await client.meta('retryAt'), null)
    client.stop()
  }
})

test('a rejected request stops timed retries and a reload replays the original batch', async () => {
  let rejected = true
  const server = makeServer({ onSync: () => rejected ? {status:400, body:{}} : {} })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const events = watch(window)
  seedPractice(world.group, actorA, { completed:[lesson1.id], versions:{} })
  const client = await start(window)
  await until(() => events.status.at(-1)?.state === 'reload', 'reload prompt')
  assert.equal(events.status.at(-1).pending, 1)
  assert.equal(client.timer, null)
  window.dispatchEvent({type:'online'})
  assert.equal(await window.hpSyncNow(), false)
  assert.equal(server.calls.length, 1)
  client.stop()
  rejected = false
  const fresh = world.window(actorA)
  const reopened = watch(fresh)
  const next = await start(fresh)
  await until(() => reopened.status.at(-1)?.state === 'synced', 'replay after reload')
  assert.deepEqual(server.calls[1].ops, server.calls[0].ops)
  assert.equal(reopened.status.at(-1).pending, 0)
  next.stop()
})

test('edits during and after a 401 are queued without new identity probes until retry', async t => {
  let release
  let probes = 0
  const server = makeServer({
    onSync: (_, n) => n === 1 ? new Promise(resolve => { release = resolve }) : {},
    onIdentity: actor => {
      probes++
      return jsonResponse({actor})
    },
  })
  const world = makeWorld(server)
  const win = world.window(actorA)
  const events = watch(win)
  const client = await start(win)
  t.after(() => client.stop())
  await until(() => !!release)
  const edit = text => {
    seedPractice(world.group, actorA, {drafts:{[lesson1.id]:{text,...passValue(lesson1)}}})
    return client.localChange()
  }
  const during = edit('typed during request')
  release({status:401})
  assert.equal(await during, false)
  assert.equal(await edit('typed while signed out'), false)
  assert.equal(probes, 0)
  assert.equal(server.calls.length, 1)
  const queued = await client.getOps()
  assert.deepEqual(queued.map(op => op.value.text), ['typed during request','typed while signed out'])
  assert.deepEqual(events.status.at(-1), {state:'signin',pending:2})
  assert.equal(await win.hpSyncNow(), true)
  assert.equal(probes, 1)
  assert.deepEqual(server.calls.at(-1).ops.map(op => op.id), queued.map(op => op.id))
  assert.deepEqual(await client.getOps(), [])
})

test('a billing hold keeps the outbox intact and only resumes on explicit sync', async () => {
  let subscribed = false
  const server = makeServer({ onSync: () => subscribed ? {} : { status: 402, body: {} } })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const events = watch(window)
  seedPractice(world.group, actorA, { completed: [lesson1.id], versions: {} })
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), false)
  assert.deepEqual(events.status.at(-1), { state: 'billing', pending: 1 })
  const attempts = server.calls.length
  const batch = server.calls[0].ops
  await client.localChange()
  assert.equal(server.calls.length, attempts)
  subscribed = true
  assert.equal(await window.hpSyncNow(), true)
  assert.deepEqual(server.calls.at(-1).ops, batch)
  assert.deepEqual(events.status.at(-1), { state: 'synced', pending: 0 })
  client.stop()
})

test('401 reports signin, preserves queued ops and a manual sync can recover', async () => {
  let unauthorized = true
  const server = makeServer({
    onSync: () => unauthorized ? { status: 401, body: {} } : {},
  })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const events = watch(window)
  seedPractice(world.group, actorA, { completed: [lesson1.id], versions: {} })
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), false)
  assert.deepEqual(events.status.at(-1), { state: 'signin', pending: 1 })
  const database = world.indexedDB.databases.get('hallpass-cloud-' + actorA)
  assert.equal(rows(database, 'ops').length, 1)
  const ids = server.calls[0].ops.map(op => op.id)
  unauthorized = false
  assert.equal(await window.hpSyncNow(), true)
  assert.deepEqual(server.calls.at(-1).ops.map(op => op.id), ids)
  assert.deepEqual(events.status.at(-1), { state: 'synced', pending: 0 })
  client.stop()
})

test('multiple tabs share one actor partition without duplicating a batch', async () => {
  const server = makeServer()
  const world = makeWorld(server)
  const one = world.window(actorA)
  const two = world.window(actorA)
  seedPractice(world.group, actorA, { completed: [lesson1.id], versions: {} })
  const first = await start(one)
  const second = await start(two)
  await Promise.all([one.hpSyncNow(), two.hpSyncNow()])
  await until(() => server.calls.length > 0, 'sync request')
  await new Promise(resolve => setImmediate(resolve))
  const nonEmpty = server.calls.filter(body => body.ops.length)
  assert.equal(nonEmpty.length, 1)
  assert.equal(nonEmpty[0].ops.length, 1)
  assert.equal(world.indexedDB.databases.size, 1)
  first.stop()
  second.stop()
})

test('a more response is followed immediately by an incremental read', async () => {
  const server = makeServer({
    onSync: (body, count) => count === 1 ? { cursor: 1, more: true } : { cursor: body.cursor, more: false },
  })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(server.calls.length, 2)
  assert.equal(server.calls[0].cursor, 0)
  assert.equal(server.calls[1].cursor, 1)
  assert.equal(server.calls[1].ops.length, 0)
  client.stop()
})

test('uploads are packed at 32 ops per batch and all batches flush', async () => {
  const many = makeCatalog(40)
  const server = makeServer({ data: many })
  const world = makeWorld(server)
  const window = world.window(actorA)
  seedPractice(world.group, actorA, {
    completed: many[0].courses[0].chapters[0].lessons.map(lesson => lesson.id),
    versions: {},
  })
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(server.calls.length, 2)
  assert.equal(server.calls[0].ops.length, 32)
  assert.equal(server.calls[1].ops.length, 8)
  assert.equal(new Set(server.calls.flatMap(body => body.ops.map(op => op.id))).size, 40)
  client.stop()
})

test('oversized drafts stay local, are not sent and surface an error state', async () => {
  const server = makeServer()
  const world = makeWorld(server)
  const window = world.window(actorA)
  const events = watch(window)
  seedPractice(world.group, actorA, {
    drafts: { [lesson1.id]: { text: 'x'.repeat(97 * 1024), exerciseId: lesson1.exerciseId, revision: lesson1.revision } },
  })
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(server.calls.length, 1)
  assert.equal(server.calls[0].ops.length, 0)
  assert.equal(readPractice(world.group, actorA).drafts[lesson1.id].text.length, 97 * 1024)
  assert.deepEqual(events.status.at(-1), { state: 'error', pending: 0 })
  client.stop()
})

test('the poll timer performs later incremental reads at the saved cursor', async () => {
  const server = makeServer({ onSync: body => ({ cursor: body.cursor }) })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const realSetTimeout = globalThis.setTimeout
  const realClearTimeout = globalThis.clearTimeout
  const timers = []
  globalThis.setTimeout = (callback, delay) => {
    const timer = { callback, delay, cleared: false, unref() { return this } }
    timers.push(timer)
    return timer
  }
  globalThis.clearTimeout = timer => { if (timer) timer.cleared = true }
  let client
  try {
    client = await start(window)
    assert.equal(await window.hpSyncNow(), true)
    assert.equal(server.calls.length, 1)
    const poll = timers.find(timer => timer.delay === 15000 && !timer.cleared)
    assert(poll, '15 second incremental poll is scheduled')
    poll.callback()
    await until(() => server.calls.length === 2, 'incremental poll request')
    assert.equal(server.calls[1].cursor, 0)
    assert.equal(server.calls[1].ops.length, 0)
  } finally {
    client?.stop()
    globalThis.setTimeout = realSetTimeout
    globalThis.clearTimeout = realClearTimeout
  }
})

test('offline mode keeps durable ops local until connectivity returns', async () => {
  const server = makeServer()
  const world = makeWorld(server)
  const window = world.window(actorA)
  const events = watch(window)
  window.navigator.onLine = false
  seedPractice(world.group, actorA, { completed: [lesson1.id], versions: {} })
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), false)
  assert.equal(server.calls.length, 0, 'no network request is attempted while offline')
  assert(events.status.some(detail => detail.state === 'offline'))
  const database = world.indexedDB.databases.get('hallpass-cloud-' + actorA)
  assert.equal(rows(database, 'ops').length, 1)
  window.navigator.onLine = true
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(server.calls.length, 1)
  assert.equal(server.calls[0].ops.length, 1)
  client.stop()
})

test('a page without an actor exposes a fail-closed signin state', async () => {
  const server = makeServer()
  const world = makeWorld(server)
  const window = world.window('')
  const events = watch(window)
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), false)
  assert.deepEqual(events.status.at(-1), { state: 'signin', pending: 0 })
  assert.equal(server.calls.length, 0)
  client.stop()
})

test('unscoped and other-actor localStorage records are never imported', async () => {
  const server = makeServer()
  const world = makeWorld(server)
  const window = world.window(actorA)
  world.group.data.set('hallpass.practice.v1', JSON.stringify({ completed: [lesson1.id] }))
  seedPractice(world.group, actorB, { completed: [lesson1.id], versions: {} })
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(server.calls.length, 1)
  assert.equal(server.calls[0].actor, actorA)
  assert.equal(server.calls[0].ops.length, 0)
  assert.equal(world.indexedDB.databases.has('hallpass-cloud-' + actorA), true)
  assert.equal(world.indexedDB.databases.has('hallpass-cloud-' + actorB), false)
  client.stop()
})

test('server echoes and offline edits preserve draft lineage, including undo', async () => {
  const server = makeServer({ onSync: body => ({ changes: body.ops }) })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const save = text => seedPractice(world.group, actorA, {
    drafts: { [lesson1.id]: { text, exerciseId: lesson1.exerciseId, revision: lesson1.revision } },
  })
  save('first')
  const client = await start(window)
  await window.hpSyncNow()
  window.navigator.onLine = false
  for (const text of ['second', 'third', 'second']) {
    save(text)
    await window.hpSyncNow()
  }
  window.navigator.onLine = true
  assert.equal(await window.hpSyncNow(), true)
  const uploads = server.calls.flatMap(call => call.ops)
  assert.deepEqual(uploads.map(op => op.value.text), ['first', 'second', 'third', 'second'])
  assert.deepEqual(uploads.map(op => op.value.base), ['', ...uploads.slice(0, -1).map(op => op.id)])
  client.stop()
})

test('acknowledged conflict stays visible until the learner explicitly resolves it', async () => {
  const server = makeServer({ onSync: (body, count) => count === 1 ? {
    changes: [{ kind: 'conflict', key: lesson1.id, id: 'conflict', at: 1000,
      value: { origin: body.ops[0].id, conflictWith: 'server-head' } }],
  } : { changes: body.ops } })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const events = watch(window)
  const save = text => seedPractice(world.group, actorA, {
    drafts: { [lesson1.id]: { text, exerciseId: lesson1.exerciseId, revision: lesson1.revision } },
  })
  save('mine')
  const client = await start(window)
  await window.hpSyncNow()
  await window.hpSyncNow()
  assert.equal(events.status.at(-1).state, 'error')
  save('revised')
  await window.hpSyncNow()
  assert.equal(server.calls.at(-1).ops[0].value.base, '', 'typing is not an explicit resolution')
  assert.equal(events.status.at(-1).state, 'error')
  const [entry] = await window.hpDraftRecovery.list()
  assert.equal(entry.alternate, 'mine')
  assert.equal(entry.local, 'revised')
  await window.hpDraftRecovery.resolve(entry, 'local')
  assert.deepEqual(server.calls.at(-1).ops[0].value.resolves, ['conflict'])
  assert.equal(events.status.at(-1).state, 'synced')
  client.stop()
})

test('a synced pass for a revised exercise replaces stale dates and retains the local calendar day', async t => {
  const key = lesson1.id
  const at = new Date(2026, 0, 9, 0, 15).getTime()
  const change = { id: 'new-edition', kind: 'pass', key, value: passValue(lesson1), at }
  const server = makeServer({ onSync: (_, n) => ({ cursor: n, changes: [{ ...change, at: at + (n - 1) * 86400000 }] }) })
  const world = makeWorld(server)
  const window = world.window(actorA)
  seedPractice(world.group, actorA, {
    completed: [key], versions: { [key]: 'old-edition' }, practiceDays: ['2026-01-01'],
    statuses: { [key]: { status: 'checked', firstAt: '2026-01-01T12:00:00Z', at: '2026-01-02T12:00:00Z' } },
  })
  const client = await start(window)
  t.after(() => client.stop())
  await window.hpSyncNow()
  const state = readPractice(world.group, actorA)
  assert.equal(state.versions[key], lesson1.revision)
  assert.deepEqual(state.statuses[key], { status: 'practiced', at: new Date(at).toISOString() })
  assert.deepEqual(state.practiceDays, ['2026-01-01', '2026-01-09'])
  await window.hpSyncNow()
  assert.deepEqual(readPractice(world.group, actorA), state, 'a later pass must not move the original date')
  assert.deepEqual(server.calls.at(-1).ops, [])
})

test('a matching earlier pass keeps the latest review and retry while updating the first date', async t => {
  const key = lesson1.id
  const at = new Date(2026, 0, 1, 23, 45).getTime()
  const remote = { id: 'earlier-pass', kind: 'pass', key, value: passValue(lesson1), at }
  const server = makeServer({ onSync: (_, n) => ({ cursor: n, changes: n === 1 ? [remote] : [] }) })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const status = { status: 'checked', at: '2026-01-08T12:00:00Z', firstAt: '2026-01-05T12:00:00Z' }
  seedPractice(world.group, actorA, {
    completed: [key], versions: { [key]: lesson1.revision }, statuses: { [key]: status },
    missed: { [key]: lesson1.revision }, practiceDays: ['2026-01-05', '2026-01-08'],
  })
  const client = await start(window)
  t.after(() => client.stop())
  await window.hpSyncNow()
  const state = readPractice(world.group, actorA)
  assert.deepEqual(state.statuses[key], { ...status, firstAt: new Date(at).toISOString() })
  assert.equal(state.missed[key], lesson1.revision)
  assert.deepEqual(state.practiceDays, ['2026-01-01', '2026-01-05', '2026-01-08'])
})

test('offline reviews retain distinct calendar dates and never replace the original pass', async () => {
  const server = makeServer()
  const world = makeWorld(server)
  const window = world.window(actorA)
  const firstAt = new Date(2026, 0, 1, 12, 12).toISOString()
  const key = lesson1.id
  seedPractice(world.group, actorA, {
    completed: [key], versions: { [key]: lesson1.revision },
    statuses: { [key]: { status: 'checked', at: '2026-01-03T12:00:00Z', firstAt } },
    reviews: {
      '2026-01-02': { [key]: lesson1.revision },
      '2026-01-03': { [key]: lesson1.revision },
      '2026-01-04': { [key]: 'outdated' },
    },
  })
  const client = await start(window)
  await window.hpSyncNow()
  const ops = server.calls.flatMap(call => call.ops)
  assert.deepEqual(ops.map(op => op.kind), ['pass', 'review', 'review'])
  assert.equal(new Date(ops[0].at).getDate(), 1)
  assert.equal(new Date(ops[0].at).toISOString().slice(0, 10), '2026-01-01')
  if (firstAt.startsWith('2026-01-01')) assert.equal(ops[0].at, Date.parse(firstAt))
  assert.deepEqual(ops.slice(1).map(op => new Date(op.at).toISOString()), [
    '2026-01-02T12:00:00.000Z', '2026-01-03T12:00:00.000Z',
  ])
  client.stop()
})

test('passes near local midnight keep the same date at the gateway', async () => {
  for (const hour of [0, 23]) {
    const server = makeServer()
    const world = makeWorld(server)
    const key = lesson1.id
    const at = new Date(2026, 0, 1, hour, 30).toISOString()
    seedPractice(world.group, actorA, {
      completed: [key], versions: { [key]: lesson1.revision }, statuses: { [key]: { status: 'checked', at } },
    })
    const window = world.window(actorA)
    const client = await start(window)
    await window.hpSyncNow()
    const [pass] = server.calls.flatMap(call => call.ops)
    assert.equal(new Date(pass.at).getDate(), 1)
    assert.equal(new Date(pass.at).toISOString().slice(0, 10), '2026-01-01')
    client.stop()
  }
})

test('another device restores a review without replaying it or erasing a retry', async () => {
  const key = lesson1.id
  const review = { id: 'remote-review', kind: 'review', key, value: passValue(lesson1), at: Date.parse('2026-01-02T12:00:00Z') }
  const server = makeServer({ onSync: (body, count) => ({ cursor: 2, changes: count === 1 ? [review] : [] }) })
  const world = makeWorld(server)
  const window = world.window(actorA)
  seedPractice(world.group, actorA, {
    completed: [key], versions: { [key]: lesson1.revision }, missed: { [key]: lesson1.revision },
  })
  const client = await start(window)
  await window.hpSyncNow()
  const p = readPractice(world.group, actorA)
  assert.deepEqual(p.completed, [key])
  assert.equal(p.missed[key], lesson1.revision)
  assert.deepEqual(p.practiceDays, ['2026-01-02'])
  assert.equal(p.reviews['2026-01-02'][key], lesson1.revision)
  await window.hpSyncNow()
  assert.deepEqual(server.calls.at(-1).ops, [])
  client.stop()
})

test('undated Recall markers survive refresh without affecting the current day or echoing', async () => {
  const key = lesson1.id
  const marker = { id: 'recall-marker', kind: 'recall', key, value: passValue(lesson1), at: 0 }
  const pass = { ...marker, id: 'restore-pass', kind: 'pass', at: Date.parse('2026-01-01T12:00Z') }
  const server = makeServer({ onSync: (body, count) => ({ cursor: 2, changes: count === 1 ? [pass, marker] : [] }) })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const client = await start(window)
  await window.hpSyncNow()
  const practice = readPractice(world.group, actorA)
  assert.equal(practice.recalled[key], lesson1.revision)
  assert.equal(practice.practiceDays.length, 1)
  await window.hpSyncNow()
  assert.deepEqual(server.calls.at(-1).ops, [])
  client.stop()
})

test('an idle poll still reads the server without rewriting any IndexedDB stores', async t => {
  const server = makeServer({ onSync: (_, n) => n === 3 ? { cursor: 9 } : {} })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const client = await start(window)
  t.after(() => client.stop())
  assert.equal(await window.hpSyncNow(), true)
  const writes = []
  const transaction = client.db.transaction.bind(client.db)
  client.db.transaction = (store, mode) => {
    if (mode === 'readwrite') writes.push(store)
    return transaction(store, mode)
  }
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(server.calls.length, 2)
  assert.deepEqual(writes, [])
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(await client.meta('cursor'), 9)
})

test('an edit during an empty poll uploads immediately and local removal updates the snapshot', async t => {
  const draft = { text: 'entered during poll', ...passValue(lesson1) }
  const server = makeServer({ onSync: (_, n) => {
    if (n === 2) seedPractice(world.group, actorA, { drafts: { [lesson1.id]: draft } })
  } })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const client = await start(window)
  t.after(() => client.stop())
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(await window.hpSyncNow(), true)
  assert.equal(server.calls[2].ops[0].value.text, draft.text)
  seedPractice(world.group, actorA, { drafts: {} })
  assert.equal(await window.hpSyncNow(), true)
  assert.deepEqual((await client.snapshotPart('semantic', {})).drafts, {})
})

test('a different profile cannot consume an offline draft and switching back retries the same operation', async () => {
  let activeActor = actorB
  const server = makeServer({
    onSync: body => body.actor === activeActor ? {provider:'github'} : {status:409},
    onIdentity: actor => jsonResponse({actor:activeActor, provider:'github'}, actor === activeActor ? 200 : 409),
  })
  const world = makeWorld(server)
  const original = world.window(actorA)
  const events = watch(original)
  const providers = []
  original.addEventListener('hp-cloud-provider', event => providers.push(event.detail))
  seedPractice(world.group, actorA, {
    drafts: { [lesson1.id]: {text:'first draft', ...passValue(lesson1)} },
  })
  original.navigator.onLine = false
  const first = await start(original)
  assert.equal(await original.hpSyncNow(), false)
  const pending = world.indexedDB.databases.get('hallpass-cloud-' + actorA)
  const [queued] = rows(pending, 'ops')
  assert.equal(queued.kind, 'draft')
  original.navigator.onLine = true
  assert.equal(await original.hpSyncNow(), false)
  assert.deepEqual(events.status.at(-1), {state:'signin',pending:1})
  const other = world.window(actorB)
  const second = await start(other)
  assert.equal(await other.hpSyncNow(), true)
  assert.equal(server.calls.filter(body => body.actor === actorB).flatMap(body => body.ops).length, 0)
  const beforeRetry = server.calls.length
  assert.equal(await original.hpSyncNow(), false)
  assert.equal(server.calls.length, beforeRetry, 're-auth checks actor before replay')
  assert.equal(rows(pending, 'ops')[0].id, queued.id)
  const practice = readPractice(world.group, actorA)
  practice.drafts[lesson1.id].text = 'edited while signed out'
  world.group.data.set('hallpass.practice.v1.' + actorA, JSON.stringify(practice))
  assert.equal(await original.hpSyncNow(), false)
  assert.deepEqual(events.status.at(-1), {state:'signin',pending:2})
  assert.equal(server.calls.length, beforeRetry)
  activeActor = actorA
  world.group.data.set(first.leaseKey, JSON.stringify({id:'another-tab',expires:Date.now()+12000}))
  original.dispatchEvent({type:'online'})
  assert.equal(await first.running, false)
  world.group.data.delete(first.leaseKey)
  for (let i = 0; i < 100 && events.status.at(-1).state !== 'synced'; i++)
    await new Promise(resolve => setTimeout(resolve, 20))
  assert.equal(events.status.at(-1).state, 'synced')
  const sent = server.calls.at(-1)
  assert.equal(sent.actor, actorA)
  assert.equal(sent.ops[0].id, queued.id)
  assert.equal(sent.ops[1].value.base, queued.id)
  assert.equal(sent.ops[1].value.text, 'edited while signed out')
  assert.deepEqual(providers.at(-1), {actor:actorA, provider:'github'})
  assert.equal(rows(pending, 'ops').length, 0)
  first.stop()
  second.stop()
})

test('a cursor conflict with the same account does not request another sign-in', async () => {
  const server = makeServer({onSync: () => ({status:409})})
  const world = makeWorld(server)
  const window = world.window(actorA)
  const events = watch(window)
  const client = await start(window)
  assert.equal(await window.hpSyncNow(), false)
  assert.equal(events.status.at(-1).state, 'error')
  client.stop()
})

test('recent account hints retain only actor and original method, and keep resumptions scoped', async t => {
  const original = Object.getOwnPropertyDescriptor(globalThis, 'localStorage')
  const world = makeWorld(makeServer())
  Object.defineProperty(globalThis, 'localStorage', {configurable:true, value:world.window(actorA).localStorage})
  t.after(() => {
    if (original) Object.defineProperty(globalThis, 'localStorage', original)
    else delete globalThis.localStorage
  })
  const {rememberAccount, recentAccounts, forgetAccount, providerLabel, resumeURL} = await import('../website/identity.js')
  rememberAccount(actorA, 'github')
  rememberAccount(actorB, 'github')
  rememberAccount(actorA, 'unknown')
  rememberAccount('learner@example.test', 'email')
  const expected = [{actor:actorA, provider:'github'}, {actor:actorB, provider:'github'}]
  assert.deepEqual(recentAccounts(), expected)
  assert.deepEqual(JSON.parse(world.group.data.get('hallpass.signin.profiles.v1')), expected)
  assert.equal(providerLabel('constructor'), providerLabel('unknown'))
  const next = '/dashboard?path=general#Lessons/general/0/unit'
  const url = new URL(resumeURL(actorA, 'github', next), 'https://test.local')
  assert.equal(url.pathname, '/api/auth/login')
  assert.deepEqual(Object.fromEntries(url.searchParams), {resume:actorA, method:'github', next})
  assert.equal(resumeURL(actorA, 'unknown', '//example.test'), '/api/auth/login?resume=' + actorA)
  forgetAccount(actorA)
  assert.deepEqual(recentAccounts(), [expected[1]])
  rememberAccount(actorB, 'github', true)
  for (const digit of '12345') rememberAccount(digit.repeat(64), 'email')
  assert.equal(recentAccounts().length, 5)
  assert.deepEqual(recentAccounts().at(-1), {...expected[1], pending:true})
  rememberAccount(actorB, 'github', false)
  assert.equal(recentAccounts().length, 4)
})

// Use the same compaction and acknowledgement code as the hosted gateway.
async function gatewayServer() {
  const { testing } = await import('../website/server/sync.js')
  const index = testing.indexCatalog(catalog)
  let state = testing.blankState()
  const server = makeServer({ onSync: body => {
    testing.validateBody(actorA, body)
    const plan = testing.applyBatch(state, body.ops, index, undefined, body.cursor)
    state = plan.state
    return {
      ...testing.pageChanges(state, body.cursor),
      acked: plan.acked, rejected: plan.rejected,
      draftResults: plan.draftResults, resolvedConflictIds: state.resolved,
    }
  } })
  return { ...server, state: () => state }
}

for (const typing of [false, true]) {
  test('lost draft receipt followed by a second device edit, typing during retry: ' + typing, async t => {
    const server = await gatewayServer()
    const write = (world, text) => seedPractice(world.group, actorA, {
      drafts: { [lesson1.id]: { ...passValue(lesson1), text } },
    })
    let lost = false
    let edited = false
    const first = makeWorld({ fetch: async (url, init) => {
      const response = await server.fetch(url, init)
      if (url === '/api/sync') {
        if (!lost) {
          lost = true
          throw Error('connection lost after commit')
        }
        if (typing && !edited) {
          edited = true
          write(first, 'typing during retry')
        }
      }
      return response
    } })
    write(first, 'original')
    const initial = first.window(actorA)
    const client = await start(initial)
    t.after(() => client.stop())
    assert.equal(await initial.hpSyncNow(), false)
    client.stop()
    const original = server.calls[0].ops[0]

    const second = makeWorld(server)
    const other = second.window(actorA)
    const peer = await start(other)
    t.after(() => peer.stop())
    assert.equal(await other.hpSyncNow(), true)
    assert.equal(readPractice(second.group, actorA).drafts[lesson1.id].text, 'original')
    write(second, 'second device')
    assert.equal(await other.hpSyncNow(), true)
    const remote = server.calls.at(-1).ops[0]
    assert.equal(remote.value.base, original.id)

    const retryIndex = server.calls.length
    const reopened = first.window(actorA)
    const events = watch(reopened)
    const resumed = await start(reopened)
    t.after(() => resumed.stop())
    assert.equal(await reopened.hpSyncNow(), true)
    assert.deepEqual(server.calls[retryIndex].ops, [original])
    const local = readPractice(first.group, actorA).drafts[lesson1.id].text
    if (typing) {
      assert.equal(local, 'typing during retry')
      assert.equal(server.calls.at(-1).ops[0].value.base, original.id)
      const [entry] = await reopened.hpDraftRecovery.list()
      assert.equal(entry.cloud, 'second device')
      assert.equal(entry.alternate, local)
      assert.equal(server.state().events.find(op => op.kind === 'draft').id, remote.id)
      assert.equal(events.status.at(-1).state, 'error')
    } else {
      assert.equal(local, 'second device')
      assert.equal(events.status.at(-1).state, 'synced')
      assert.deepEqual(await reopened.hpDraftRecovery.list(), [])
      write(first, 'revised after reading')
      assert.equal(await reopened.hpSyncNow(), true)
      assert.equal(server.calls.at(-1).ops[0].value.base, remote.id)
    }
  })
}

for (const first of [0, 1]) {
  test('gateway conflict round trip with device ' + first + ' reconnecting first', async t => {
    const server = await gatewayServer()
    const worlds = [makeWorld(server), makeWorld(server)]
    const devices = worlds.map(world => world.window(actorA))
    const observations = devices.map(watch)
    const texts = ['one', 'two']
    const clients = []
    t.after(() => clients.forEach(client => client.stop()))
    for (const [i, device] of devices.entries()) {
      seedPractice(worlds[i].group, actorA, { drafts: { [lesson1.id]: { ...passValue(lesson1), text: texts[i] } } })
      device.navigator.onLine = false
      clients.push(await start(device))
      assert.equal(await device.hpSyncNow(), false)
    }
    for (const i of [first, 1 - first]) {
      devices[i].navigator.onLine = true
      assert.equal(await devices[i].hpSyncNow(), true)
    }
    await devices[first].hpSyncNow()
    for (const [i, device] of devices.entries()) {
      const [entry] = await device.hpDraftRecovery.list()
      assert.equal(entry.cloud, texts[first])
      assert.equal(entry.alternate, texts[1 - first])
      assert.equal(entry.local, texts[i])
      assert.equal(observations[i].status.at(-1).state, 'error')
    }
    const device = devices[1 - first]
    const [entry] = await device.hpDraftRecovery.list()
    device.navigator.onLine = false
    await device.hpDraftRecovery.resolve(entry, 'alternate')
    assert.equal((await device.hpDraftRecovery.list())[0].pending, true)
    device.navigator.onLine = true
    await device.hpSyncNow()
    await devices[first].hpSyncNow()
    for (const [i, other] of devices.entries()) {
      assert.deepEqual(await other.hpDraftRecovery.list(), [])
      assert.equal(readPractice(worlds[i].group, actorA).drafts[lesson1.id].text, texts[1 - first])
      assert.equal(observations[i].status.at(-1).state, 'synced')
    }
    assert.equal(server.state().events.filter(event => event.kind === 'conflict').length, 0)
  })
}

test('all six offline versions survive a four-conflict gateway limit and restart', async t => {
  const server = await gatewayServer()
  const owner = makeWorld(server)
  const world = makeWorld(server)
  const save = (where, text) => seedPractice(where.group, actorA, {
    drafts: { [lesson1.id]: { ...passValue(lesson1), text } },
  })
  save(owner, 'original')
  const first = await start(owner.window(actorA))
  t.after(() => first.stop())
  await first.win.hpSyncNow()
  const device = world.window(actorA)
  device.navigator.onLine = false
  const second = await start(device)
  const texts = Array.from({ length: 6 }, (_, i) => 'alternative ' + i)
  for (const text of texts) {
    save(world, text)
    await device.hpSyncNow()
  }
  device.navigator.onLine = true
  await device.hpSyncNow()
  second.stop()
  assert.equal(server.state().events.filter(event => event.kind === 'conflict').length, 4)
  const reopened = await start(world.window(actorA))
  t.after(() => reopened.stop())
  await reopened.win.hpSyncNow()
  const recovered = await reopened.recoveryList()
  assert.deepEqual(recovered.map(entry => entry.alternate), texts)
  assert(recovered.every(entry => entry.cloud === 'original'))
  save(world, 'new text while dialog open')
  await assert.rejects(() => reopened.resolveDraft(recovered[0], 'cloud'), /Draft changed/)
  assert.equal(readPractice(world.group, actorA).drafts[lesson1.id].text, 'new text while dialog open')
})

test('a page limit never reports fully synced while another page remains', async t => {
  const server = makeServer({ onSync: (body, count) => ({ cursor: count, more: count <= 50 }) })
  const world = makeWorld(server)
  const window = world.window(actorA)
  const events = watch(window)
  const client = await start(window)
  t.after(() => client.stop())
  await window.hpSyncNow()
  assert.equal(server.calls.length, 50)
  assert.equal(events.status.at(-1).state, 'syncing')
  await window.hpSyncNow()
  assert.equal(events.status.at(-1).state, 'synced')
})

test('an edit during a download uses the last observed parent, preserving both copies', async t => {
  const server = await gatewayServer()
  const world = makeWorld(server)
  const first = await start(world.window(actorA))
  t.after(() => first.stop())
  await first.win.hpSyncNow()
  const other = makeWorld(server)
  const draft = text => ({ drafts: { [lesson1.id]: { text, ...passValue(lesson1) } } })
  seedPractice(other.group, actorA, draft('their version'))
  const second = await start(other.window(actorA))
  t.after(() => second.stop())
  await second.win.hpSyncNow()
  let edited = false
  first.win.fetch = async (url, options) => {
    const response = await server.fetch(url, options)
    if (!edited && url === '/api/sync') {
      edited = true
      seedPractice(world.group, actorA, draft('typed during the download'))
    }
    return response
  }
  await first.win.hpSyncNow()
  const [entry] = await first.recoveryList()
  assert.equal(entry.cloud, 'their version')
  assert.equal(entry.alternate, 'typed during the download')
  assert.equal(entry.local, entry.alternate)
  assert.equal(server.calls.at(-1).ops[0].value.base, '')
})

test('a delayed tab cannot commit an old page after losing its lease', async t => {
  let release
  const delayed = new Promise(resolve => { release = resolve })
  const server = makeServer({ onSync: async (body, count) => {
    if (count === 1) await delayed
    return {
      cursor: count,
      changes: [{ kind: 'draft', key: lesson1.id, id: 'head' + count, at: 1000,
        value: { text: 'page ' + count, ...passValue(lesson1) } }],
    }
  } })
  const world = makeWorld(server)
  const first = await start(world.window(actorA))
  t.after(() => first.stop())
  await until(() => server.calls.length === 1)
  world.group.data.delete(first.leaseKey)
  const second = await start(world.window(actorA))
  t.after(() => second.stop())
  assert.equal(await second.win.hpSyncNow(), true)
  release()
  assert.equal(await first.running, false)
  assert.equal(await first.meta('cursor'), 2)
  assert.equal(readPractice(world.group, actorA).drafts[lesson1.id].text, 'page 2')
  assert.equal((await first.snapshotPart('draftBases', {}))[lesson1.id], 'head2')
})

test('a GPUI lesson left open across a lost receipt must not overwrite a newer draft', async t => {
  const server = await gatewayServer()
  let lost = false
  const first = makeWorld({ fetch: async (url, init) => {
    const response = await server.fetch(url, init)
    if (url === '/api/sync' && !lost) {
      lost = true
      throw Error('lost receipt')
    }
    return response
  } })
  const a = first.window(actorA)
  a.hpAccess = () => new Map([[lesson1.id, lesson1]])
  a.hpFetchStudy = async () => jsonResponse({ ...lesson1, exercise: { id: lesson1.exerciseId } })
  a.hpWatchStudyDay = () => {}
  // Exercise the real host callbacks without launching the WebGPU renderer.
  const source = require('node:fs').readFileSync(require.resolve('../website/workspace.js'), 'utf8')
    .split('const loading = document.getElementById')[0]
  require('node:vm').runInNewContext(source + '\npaths = catalog;', {
    window: a, localStorage: a.localStorage, addEventListener: a.addEventListener.bind(a), catalog,
    location: { hash: '#Practice/path/0/lesson-1' }, queueMicrotask
  })
  seedPractice(first.group, actorA, { completed: [lesson1.id], versions: { [lesson1.id]: lesson1.revision } })
  a.hpSaveDraft(lesson1.id, lesson1.exerciseId, lesson1.revision, 'original', true)
  const visible = JSON.parse(await a.hpOpenLesson(lesson1.id, 'path')).draft
  a.hpListen(() => assert.fail('Unexpected lesson redraw'), () => {}, () => {})
  const client = await start(a)
  t.after(() => client.stop())
  assert.equal(await a.hpSyncNow(), false)
  const second = makeWorld(server)
  const b = second.window(actorA)
  const peer = await start(b)
  t.after(() => peer.stop())
  assert.equal(await b.hpSyncNow(), true)
  seedPractice(second.group, actorA, { drafts: { [lesson1.id]: { ...passValue(lesson1), text: 'second device' } } })
  assert.equal(await b.hpSyncNow(), true)
  assert.equal(await a.hpSyncNow(), true)
  assert.equal(readPractice(first.group, actorA).drafts[lesson1.id].text, 'second device')
  const edit = text => a.hpSaveDraft(lesson1.id, lesson1.exerciseId, lesson1.revision, text, true)
  edit(visible + ' plus')
  await a.hpSyncNow()
  const [stale] = await a.hpDraftRecovery.list()
  edit(visible + ' plus edits')
  await a.hpSyncNow()
  await assert.rejects(a.hpDraftRecovery.resolve(stale, 'cloud'), /Draft changed/)
  assert.deepEqual(readPractice(first.group, actorA).completed, [lesson1.id])
  assert.equal(server.state().events.filter(op => op.kind === 'pass').length, 1)
  assert.equal(server.state().events.find(op => op.kind === 'draft').value.text, 'second device')
  client.stop()
  const reopened = first.window(actorA)
  const resumed = await start(reopened)
  t.after(() => resumed.stop())
  await reopened.hpSyncNow()
  const entries = await reopened.hpDraftRecovery.list()
  assert.equal(entries.length, 1)
  assert.equal(entries[0].cloud, 'second device')
  assert.equal(entries[0].alternate, 'original plus edits')
  await reopened.hpDraftRecovery.resolve(entries[0], 'alternate')
  assert.deepEqual(await reopened.hpDraftRecovery.list(), [])
  assert.equal(server.state().events.find(op => op.kind === 'draft').value.text, 'original plus edits')
  assert.equal(server.state().events.filter(op => op.kind === 'pass').length, 1)
})

test('a lost conflict receipt does not hide a resolution from another device', async t => {
  const server = await gatewayServer()
  const owner = makeWorld(server)
  const draft = text => ({ drafts: { [lesson1.id]: { ...passValue(lesson1), text } } })
  seedPractice(owner.group, actorA, draft('winning text'))
  const peer = await start(owner.window(actorA))
  t.after(() => peer.stop())
  await peer.win.hpSyncNow()
  let lost = false
  const second = makeWorld({ fetch: async (url, init) => {
    const response = await server.fetch(url, init)
    if (url === '/api/sync' && !lost) {
      lost = true
      throw Error('lost conflict receipt')
    }
    return response
  } })
  seedPractice(second.group, actorA, draft('competing text'))
  const client = await start(second.window(actorA))
  t.after(() => client.stop())
  assert.equal(await client.win.hpSyncNow(), false)
  await peer.win.hpSyncNow()
  const [entry] = await peer.win.hpDraftRecovery.list()
  await peer.win.hpDraftRecovery.resolve(entry, 'cloud')
  assert.equal(await client.win.hpSyncNow(), true)
  assert.deepEqual(await client.win.hpDraftRecovery.list(), [])
  assert.equal(readPractice(second.group, actorA).drafts[lesson1.id].text, 'winning text')
})

for (const identical of [true, false]) {
  test('typing while another draft is acknowledged, identical content: ' + identical, async t => {
    const server = await gatewayServer()
    const owner = makeWorld(server)
    const draft = text => ({ drafts: { [lesson1.id]: { ...passValue(lesson1), text } } })
    seedPractice(owner.group, actorA, draft('cloud original'))
    const peer = await start(owner.window(actorA))
    t.after(() => peer.stop())
    await peer.win.hpSyncNow()
    let typed = false
    const second = makeWorld({ fetch: async (url, init) => {
      const response = await server.fetch(url, init)
      if (url === '/api/sync' && !typed) {
        typed = true
        seedPractice(second.group, actorA, draft('new local text'))
      }
      return response
    } })
    seedPractice(second.group, actorA, draft(identical ? 'cloud original' : 'unrelated old text'))
    const client = await start(second.window(actorA))
    t.after(() => client.stop())
    assert.equal(await client.win.hpSyncNow(), true)
    assert.equal(readPractice(second.group, actorA).drafts[lesson1.id].text, 'new local text')
    const conflicts = await client.win.hpDraftRecovery.list()
    const head = server.state().events.find(op => op.kind === 'draft')
    assert.equal(head.value.text, identical ? 'new local text' : 'cloud original')
    if (identical) assert.deepEqual(conflicts, [])
    else {
      assert(conflicts.some(entry => entry.cloud === 'cloud original' && entry.local === 'new local text'))
      // The other editor saw the actual winning text, so can still build on it.
      await peer.win.hpSyncNow()
      seedPractice(owner.group, actorA, draft('edited visible winner'))
      await peer.win.hpSyncNow()
      assert.equal(server.calls.at(-1).ops[0].value.base, head.id)
      assert.equal(server.state().events.find(op => op.kind === 'draft').value.text, 'edited visible winner')
    }
  })
}

test('switching back during a local scan retries a lost pass receipt and the latest draft', async t => {
  const gateway = await gatewayServer()
  let active = actorA
  let lost = false
  const probes = []
  const world = makeWorld({ fetch: async (url, init) => {
    if (url === '/api/me') {
      probes.push(JSON.parse(init.body).actor)
      return jsonResponse({ actor: active })
    }
    if (url === '/api/sync' && JSON.parse(init.body).actor !== active) return jsonResponse({}, 409)
    const response = await gateway.fetch(url, init)
    if (url === '/api/sync' && !lost) {
      lost = true
      throw Error('connection lost after commit')
    }
    return response
  } })
  const key = lesson1.id
  const practice = {
    completed: [key], versions: { [key]: lesson1.revision },
    drafts: { [key]: { ...passValue(lesson1), text: 'saved answer' } },
  }
  seedPractice(world.group, actorA, practice)
  const win = world.window(actorA)
  const events = watch(win)
  const client = await start(win)
  t.after(() => client.stop())
  assert.equal(await win.hpSyncNow(), false)
  const original = gateway.calls[0].ops
  assert.deepEqual(original.map(op => op.kind), ['pass', 'draft'])

  active = actorB
  assert.equal(await win.hpSyncNow(), false)
  assert.deepEqual(events.status.at(-1), { state: 'signin', pending: 2 })
  assert.equal(gateway.calls.length, 1)
  assert.equal(world.group.data.has('hallpass.practice.v1.' + actorB), false)

  // Another tab saves an edit just before the original account reconnects.
  practice.drafts[key].text = 'edited while disconnected'
  const other = world.window(actorA)
  other.localStorage.setItem(other.hpKey('hallpass.practice.v1'), JSON.stringify(practice))
  await Promise.resolve()
  assert.ok(client.running)
  active = actorA
  win.dispatchEvent({ type: 'online' })
  assert.equal(await win.hpSyncNow(), true)
  assert.deepEqual(probes, [actorA, actorA], 'one mismatch and one shared reconnect check')
  assert.equal(gateway.calls.length, 2)
  assert.deepEqual(events.status.at(-1), { state: 'synced', pending: 0 })
  assert.deepEqual(gateway.calls[1].ops.slice(0, 2), original)
  assert.equal(gateway.calls[1].ops[2].value.base, original[1].id)
  assert.equal(gateway.state().events.filter(op => op.kind === 'pass').length, 1)
  assert.equal(gateway.state().events.find(op => op.kind === 'draft').value.text, 'edited while disconnected')
  assert.deepEqual(await client.getOps(), [])
})

for (const outcome of ['restored', 'different account', 'still signed out']) {
  test('foreground retries during a pending 401 share one account check: ' + outcome, async t => {
    let release, confirmAccount
    const probes = []
    const server = makeServer({
      onSync: (_, n) => {
        if (n === 1) return new Promise(resolve => { release = resolve })
        return outcome === 'still signed out' ? { status: 401 } : {}
      },
      onIdentity: actor => {
        probes.push(actor)
        return new Promise(resolve => { confirmAccount = resolve })
      },
    })
    const world = makeWorld(server)
    seedPractice(world.group, actorA, { completed: [lesson1.id], versions: {} })
    const win = world.window(actorA)
    const events = watch(win)
    const client = await start(win)
    t.after(() => client.stop())
    await until(() => !!release)
    win.dispatchEvent({ type: 'online' })
    const retries = [win.hpSyncNow(), win.hpSyncNow()]
    release({ status: 401 })
    await until(() => !!confirmAccount)
    // More foreground events during the identity check must join that check.
    win.dispatchEvent({ type: 'online' })
    retries.push(win.hpSyncNow())
    assert.equal(server.calls.length, 1)
    confirmAccount(jsonResponse({ actor: outcome === 'different account' ? actorB : actorA }))
    const restored = outcome === 'restored'
    assert.deepEqual(await Promise.all(retries), [restored, restored, restored])
    assert.deepEqual(probes, [actorA])
    assert.equal(server.calls.length, outcome === 'different account' ? 1 : 2)
    if (server.calls.length === 2) assert.deepEqual(server.calls[1], server.calls[0])
    assert.deepEqual(events.status.at(-1), restored
      ? { state: 'synced', pending: 0 }
      : { state: 'signin', pending: 1 })
    if (!restored) assert.equal(client.timer, null)
  })
}
