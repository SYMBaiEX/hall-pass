const BATCH_OPS = 32
const BATCH_BYTES = 256 * 1024
const VALUE_BYTES = 96 * 1024
const POLL_MS = 15000
const REQUEST_MS = 12000
const RETRIES = [1000, 2000, 5000, 10000, 30000]

const clone = value => value === undefined ? undefined : JSON.parse(JSON.stringify(value))
const blank = () => ({ passes: {}, reviews: {}, drafts: {}, prefs: {} })
const stable = value => JSON.stringify(value, (_, v) => {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return v
  return Object.fromEntries(Object.keys(v).sort().map(key => [key, v[key]]))
})
const same = (a, b) => stable(a) === stable(b)
const bytes = text => new TextEncoder().encode(text).length
const opKey = op => op.kind + ':' + op.key + (op.kind === 'review' ? ':' + op.at : '')

function requestDone(request) {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result)
    request.onerror = () => reject(request.error || Error('IndexedDB request failed'))
  })
}

function transactionDone(transaction) {
  return new Promise((resolve, reject) => {
    transaction.oncomplete = () => resolve()
    transaction.onerror = () => reject(transaction.error || Error('IndexedDB transaction failed'))
    transaction.onabort = () => reject(transaction.error || Error('IndexedDB transaction aborted'))
  })
}

function cloudError(kind, message, cause) {
  const error = Error(message)
  error.cloudKind = kind
  error.cause = cause
  return error
}

function parseObject(raw) {
  if (raw == null) return { ok: true, value: {} }
  try {
    const value = JSON.parse(raw)
    return value && typeof value === 'object' && !Array.isArray(value)
      ? { ok: true, value }
      : { ok: true, value: {} }
  } catch {
    return { ok: false, value: {} }
  }
}

function lessonIndex(catalog) {
  const lessons = new Map()
  if (!Array.isArray(catalog)) return lessons
  for (const path of catalog) {
    for (const course of path?.courses || []) {
      for (const chapter of course?.chapters || []) {
        for (const lesson of chapter?.lessons || []) {
          if (
            typeof lesson?.id === 'string' &&
            typeof lesson.exerciseId === 'string' &&
            typeof lesson.revision === 'string' &&
            !lessons.has(lesson.id)
          ) {
            lessons.set(lesson.id, { title: lesson.title || lesson.id, exerciseId: lesson.exerciseId, revision: lesson.revision })
          }
        }
      }
    }
  }
  return lessons
}

function largeValue(raw) {
  if (raw === '1' || raw === 'true') return true
  if (raw === '0' || raw === 'false') return false
  return undefined
}

function extractSemantic(practice, desk, largeRaw, lessons) {
  const semantic = blank()
  const versions = practice?.versions && typeof practice.versions === 'object' ? practice.versions : {}
  for (const id of Array.isArray(practice?.completed) ? practice.completed : []) {
    const lesson = lessons.get(id)
    if (!lesson || typeof id !== 'string') continue
    if (typeof versions[id] === 'string' && versions[id] !== lesson.revision) continue
    semantic.passes[id] = { exerciseId: lesson.exerciseId, revision: lesson.revision }
  }
  for (const [day, entries] of Object.entries(practice?.reviews || {})) {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(day) || !Number.isFinite(Date.parse(day))) continue
    for (const [key, revision] of Object.entries(entries || {})) {
      const value = semantic.passes[key]
      if (value && value.revision === revision) semantic.reviews[day + '/' + key] = value
    }
  }
  for (const [id, draft] of Object.entries(practice?.drafts && typeof practice.drafts === 'object' ? practice.drafts : {})) {
    const lesson = lessons.get(id)
    if (!lesson || typeof draft?.text !== 'string') continue
    if (draft.exerciseId !== lesson.exerciseId || draft.revision !== lesson.revision) continue
    semantic.drafts[id] = { text: draft.text, exerciseId: lesson.exerciseId, revision: lesson.revision }
  }
  const rawGoal = desk?.plan?.goal
  const goal = typeof rawGoal === 'number' ? rawGoal : typeof rawGoal === 'string' && rawGoal.trim() ? Number(rawGoal) : NaN
  if (Number.isInteger(goal) && goal >= 0 && goal <= 7) semantic.prefs.goal = goal
  const large = largeValue(largeRaw)
  if (large !== undefined) semantic.prefs.large = large
  return semantic
}

function randomId(cryptoObject) {
  if (cryptoObject?.randomUUID) return cryptoObject.randomUUID()
  const bytes = new Uint8Array(16)
  cryptoObject.getRandomValues(bytes)
  return Array.from(bytes, byte => byte.toString(16).padStart(2, '0')).join('')
}

function makeOp(kind, key, value, cryptoObject) {
  return { id: randomId(cryptoObject), kind, key, value, at: Date.now() }
}

function diffSemantic(before, after, bases, cryptoObject, practice) {
  const ops = []
  for (const [key, value] of Object.entries(after.passes)) {
    if (same(before.passes[key], value)) continue
    const op = makeOp('pass', key, clone(value), cryptoObject)
    const entry = practice?.statuses?.[key]
    const first = Date.parse(entry?.firstAt || entry?.at)
    if (first > 0 && first <= op.at) {
      // Align the day used by the gateway with the learner's calendar
      // even for late-night passes that fall on a different UTC date.
      const start = Date.parse(dayStamp(first))
      op.at = Math.min(Math.max(start, first), start + 86400000 - 1)
    }
    ops.push(op)
  }
  for (const [slot, value] of Object.entries(after.reviews)) {
    if (same(before.reviews?.[slot], value)) continue
    const day = slot.slice(0, 10)
    const key = slot.slice(11)
    ops.push({ ...makeOp('review', key, clone(value), cryptoObject), at: Date.parse(day + 'T12:00:00Z') })
  }
  for (const [key, value] of Object.entries(after.drafts)) {
    if (!same(before.drafts[key], value)) {
      ops.push(makeOp('draft', key, { ...clone(value), base: bases[key] || '' }, cryptoObject))
    }
  }
  for (const [key, value] of Object.entries(after.prefs)) {
    if (!same(before.prefs[key], value)) ops.push(makeOp('pref', key, value, cryptoObject))
  }
  return ops
}

function validReply(reply) {
  return !!reply &&
    Number.isSafeInteger(reply.cursor) && reply.cursor >= 0 &&
    typeof reply.provider === 'string' &&
    Array.isArray(reply.draftResults) && Array.isArray(reply.resolvedConflictIds) &&
    reply.resolvedConflictIds.every(id => typeof id === 'string') &&
    reply.draftResults.every(entry => typeof entry?.id === 'string' && typeof entry.headId === 'string' &&
      typeof entry.conflictId === 'string') &&
    Array.isArray(reply.changes) && Array.isArray(reply.acked) && Array.isArray(reply.rejected) &&
    typeof reply.more === 'boolean' &&
    reply.acked.every(id => typeof id === 'string') &&
    reply.rejected.every(entry => entry && typeof entry.id === 'string' && typeof entry.reason === 'string')
}

function dayStamp(at) {
  const date = new Date(at)
  const pad = number => String(number).padStart(2, '0')
  return [date.getFullYear(), pad(date.getMonth() + 1), pad(date.getDate())].join('-')
}

class CloudClient {
  constructor(win, actor) {
    this.win = win
    this.actor = actor
    this.storage = win.localStorage
    this.crypto = win.crypto || globalThis.crypto
    this.dbName = 'hallpass-cloud-' + actor
    this.key = name => {
      const scoped = typeof win.hpKey === 'function' ? win.hpKey(name) : ''
      return typeof scoped === 'string' && scoped.endsWith('.' + actor) ? scoped : name + '.' + actor
    }
    this.practiceKey = this.key('hallpass.practice.v1')
    this.openDraftKey = this.key('hallpass.workspace.open-drafts')
    this.deskKey = this.key('hallpass.desk.v1')
    this.largeKey = this.key('hallpass.reading.large')
    this.leaseKey = this.key('hallpass.cloud.leader')
    this.lockName = 'hallpass-cloud-sync-' + actor
    this.tabId = randomId(this.crypto)
    this.seq = Date.now() * 1000
    this.running = null
    this.reconnecting = false
    this.timer = null
    this.reloadRequired = false
    this.stopped = false
    this.failures = 0
    this.authFailed = false
    this.scanError = false
    this.pendingCount = 0
    this.catalogData = null
    this.lessons = null
    this.db = null
    this.channel = null
  }

  async start() {
    this.win.hpStopCloud = () => this.stop()
    this.win.hpSyncNow = async () => this.synchronize(true)
    try {
      if (!this.win.indexedDB) throw Error('IndexedDB unavailable')
      const db = await this.open()
      if (this.stopped) {
        db.close()
        return this
      }
      this.db = db
      db.onversionchange = () => this.stop()
      // A second tab can open a conflict as soon as updateRecovery reveals it.
      this.onRecovery = event => {
        if (!event.target.closest?.('[data-draft-recovery]')) return
        showRecovery(this).catch(() => this.emit('error', this.pendingCount))
      }
      this.win.document?.addEventListener?.('click', this.onRecovery)
      this.win.hpDraftRecovery = {
        list: () => this.recoveryList(),
        refresh: () => this.updateRecovery().then(count => {
          if (count) this.emit('error', this.pendingCount + count, count)
        }).catch(() => this.emit('error', this.pendingCount)),
        resolve: (entry, choice) => this.resolveDraft(entry, choice),
      }
      await this.updateRecovery()
      this.pendingCount = (await this.getOps()).length
    } catch (error) {
      this.emit('error', 0)
      return this
    }
    // Closing IndexedDB still lets the current read complete.
    if (this.stopped) return this
    this.listen()
    this.emit('syncing', this.pendingCount)
    this.synchronize(true)
    return this
  }

  open() {
    return new Promise((resolve, reject) => {
      const request = this.win.indexedDB.open(this.dbName, 1)
      request.onupgradeneeded = () => {
        const db = request.result
        if (!db.objectStoreNames.contains('ops')) db.createObjectStore('ops', { keyPath: 'id' })
        if (!db.objectStoreNames.contains('meta')) db.createObjectStore('meta', { keyPath: 'key' })
        if (!db.objectStoreNames.contains('snapshots')) db.createObjectStore('snapshots', { keyPath: 'key' })
      }
      request.onsuccess = () => resolve(request.result)
      request.onerror = () => reject(request.error || Error('Could not open cloud database'))
      request.onblocked = () => reject(Error('Cloud database is blocked by another tab'))
    })
  }

  store(store, mode, action) {
    const transaction = this.db.transaction(store, mode)
    const result = requestDone(action(transaction.objectStore(store)))
    const done = transactionDone(transaction)
    return Promise.all([result, done]).then(([value]) => value)
  }

  get(store, key) {
    return this.store(store, 'readonly', objectStore => objectStore.get(key))
  }

  // A lease can expire while a tab waits for the network. Fence every
  // writer inside the transaction itself, including browsers without Web Locks.
  async atomic(revision, write) {
    const tx = this.db.transaction(['ops', 'meta', 'snapshots'], 'readwrite', { durability: 'strict' })
    const done = transactionDone(tx)
    const meta = tx.objectStore('meta')
    const request = meta.get('revision')
    let failure
    request.onsuccess = () => {
      try {
        if (this.stopped || (request.result?.value || 0) !== revision) throw Error('Sync state changed in another tab')
        // All reads are complete. Never await within this callback.
        write({
          ops: tx.objectStore('ops'),
          meta: (key, value) => meta.put({ key, value }),
          snapshot: (key, value) => tx.objectStore('snapshots').put({ key, value, at: Date.now() }),
        })
        meta.put({ key: 'revision', value: revision + 1 })
      } catch (error) {
        failure = error
        tx.abort?.()
      }
    }
    await done.catch(error => { throw failure || error })
    if (failure) throw failure
  }

  all(store) {
    return this.store(store, 'readonly', objectStore => objectStore.getAll())
  }

  async meta(key, fallback = null) {
    const record = await this.get('meta', key)
    return record && typeof record === 'object' ? record.value : fallback
  }

  async snapshotPart(key, fallback) {
    const record = await this.get('snapshots', key)
    const value = record && typeof record === 'object' ? record.value : undefined
    return value && typeof value === 'object' ? value : clone(fallback)
  }

  async getOps() {
    const ops = await this.all('ops')
    return (Array.isArray(ops) ? ops : [])
      .filter(op => op && typeof op.id === 'string' && typeof op.kind === 'string' && typeof op.key === 'string')
      .sort((a, b) => (a.seq || 0) - (b.seq || 0) || a.at - b.at || a.id.localeCompare(b.id))
  }

  // These calls hold the writer lock for every tab on this account. Bound
  // both the wait for headers and the download of a successful response.
  async request(url, options) {
    const fetcher = this.win.fetch || globalThis.fetch
    const controller = new AbortController()
    this.requestController = controller
    const timer = setTimeout(() => controller.abort(), REQUEST_MS)
    try {
      const response = await fetcher.call(this.win, url, { ...options, signal: controller.signal })
      const data = response.ok ? await response.json() : undefined
      return { response, data }
    } catch (error) {
      if (error instanceof SyntaxError) throw cloudError('error', 'Cloud reply was not JSON', error)
      throw cloudError('offline', 'Cloud request failed', error)
    } finally {
      clearTimeout(timer)
      this.requestController = null
    }
  }

  async catalog() {
    if (this.catalogData) return this.catalogData
    const { response, data } = await this.request('/data/catalog.json', { credentials: 'same-origin' })
    if (response.status === 401) throw cloudError('auth', 'Sign in required')
    if (response.status === 402) throw cloudError('billing', 'Cloud plan required')
    if (!response.ok) throw cloudError('error', 'Catalog returned ' + response.status)
    if (!Array.isArray(data)) throw cloudError('error', 'Catalog was not a list')
    this.catalogData = data
    this.lessons = lessonIndex(data)
    return data
  }

  readAll() {
    const practiceRaw = this.storage.getItem(this.practiceKey)
    const deskRaw = this.storage.getItem(this.deskKey)
    const largeRaw = this.storage.getItem(this.largeKey)
    const practice = parseObject(practiceRaw)
    const desk = parseObject(deskRaw)
    const semantic = this.lessons
      ? extractSemantic(practice.value, desk.value, largeRaw, this.lessons)
      : blank()
    return {
      practiceOk: practice.ok,
      deskOk: desk.ok,
      practice: practice.value,
      desk: desk.value,
      largeRaw,
      semantic,
    }
  }

  async scan() {
    await this.catalog()
    const revision = await this.recover()
    const current = this.readAll()
    if (!current.practiceOk || !current.deskOk) throw Error('Local study data could not be read')
    const [before, bases, imported, pending, conflicts] = await Promise.all([
      this.snapshotPart('semantic', blank()), this.snapshotPart('draftBases', {}),
      this.meta('imported', false), this.getOps(), this.meta('conflicts', {}),
    ])
    // An unresolved alternate does not authorize overwriting the cloud head.
    // Only an explicit resolution can use that unseen parent.
    if (Object.keys(conflicts).length) {
      const heads = await this.snapshotPart('draftHeads', {})
      for (const { key, rejected } of Object.values(conflicts)) {
        const head = heads[key]
        const { text, exerciseId, revision } = head?.value || {}
        const visible = head?.id === bases[key] && same(before.drafts[key], { text, exerciseId, revision })
        if (!rejected && !visible) bases[key] = ''
      }
    }
    // Preserve edit order across reloads. A retry can already be committed
    // on the server, so never mutate or discard earlier queued operations.
    const latest = new Map()
    for (const op of pending) {
      latest.set(opKey(op), op)
      this.seq = Math.max(this.seq, op.seq || 0)
      if (op.kind === 'draft') bases[op.key] = op.id
    }
    const changes = diffSemantic(before, current.semantic, bases, this.crypto, current.practice)
    // The wire diff only reports additions and updates. A local removal
    // still has to replace the snapshot, even if there is nothing to send.
    const snapshotChanged = !imported || changes.length > 0 || Object.entries(current.semantic)
      .some(([group, values]) => Object.keys(values).length !== Object.keys(before[group] || {}).length)
    const ops = changes.filter(op => {
      const last = latest.get(opKey(op))
      if (!last) return true
      if (op.kind !== 'draft') return !same(last.value, op.value)
      const { base, ...draft } = last.value
      return !same(draft, current.semantic.drafts[op.key])
    })
    const accepted = []
    let oversized = false
    for (const op of ops) {
      if (bytes(JSON.stringify(op.value)) > VALUE_BYTES) {
        oversized = true
        if (op.kind === 'pass') delete current.semantic.passes[op.key]
        if (op.kind === 'draft') delete current.semantic.drafts[op.key]
        if (op.kind === 'pref') delete current.semantic.prefs[op.key]
        continue
      }
      op.seq = ++this.seq
      accepted.push(op)
    }
    this.scanError = oversized
    if (snapshotChanged) await this.atomic(revision, tx => {
      for (const op of accepted) tx.ops.put(op)
      tx.snapshot('semantic', current.semantic)
      if (!imported) tx.meta('imported', true)
    })
    this.pendingCount = pending.length + accepted.length
    if (accepted.length) this.postMessage({ type: 'queued', count: accepted.length })
    return accepted.length
  }

  pack(cursor, ops) {
    const batch = []
    for (const op of ops) {
      if (batch.length >= BATCH_OPS) break
      const candidate = batch.concat(op)
      const body = JSON.stringify(this.syncBody(cursor, candidate))
      if (bytes(body) > BATCH_BYTES) break
      batch.push(op)
    }
    return batch
  }

  syncBody(cursor, batch) {
    return { actor: this.actor, cursor, ops: batch.map(op => this.wireOp(op)) }
  }

  // A tab can outlive its cookie. Re-check the original actor before retrying
  // its outbox, even when another method uses the very same email.
  async checkAccount() {
    const { response, data: account } = await this.request('/api/me', {
      method: 'POST', credentials: 'same-origin', cache: 'no-store',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ actor: this.actor }),
    })
    if ([401, 409].includes(response.status)) throw cloudError('auth', 'Sign in required')
    if (!response.ok) throw cloudError('error', 'Could not check account')
    if (account.actor !== this.actor) throw cloudError('auth', 'Account changed')
    this.reportProvider(account.provider)
  }

  reportProvider(provider) {
    if (!provider || provider === this.win.document.body.dataset.provider) return
    this.dispatch('hp-cloud-provider', { actor: this.actor, provider })
  }

  wireOp(op) {
    const { seq, resolutionId, ...wire } = op
    return wire
  }

  async post(body) {
    if (this.win.navigator?.onLine === false) throw cloudError('offline', 'Browser is offline')
    const { response, data } = await this.request('/api/sync', {
      method: 'POST',
      credentials: 'same-origin',
      cache: 'no-store',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    })
    if (response.status === 401) throw cloudError('auth', 'Sign in required')
    if (response.status === 402) throw cloudError('billing', 'Cloud plan required')
    // Replaying an unchanged rejected request cannot repair the payload.
    // Leave the local batch intact for a fresh client or explicit retry.
    if ([400, 413].includes(response.status)) throw cloudError('reload', 'Sync request rejected')
    if ([429, 503].includes(response.status)) {
      const delay = response.headers?.get('Retry-After')
      // The gateway uses delta seconds. Ignore malformed or unbounded values.
      if (/^[0-9]+$/.test(delay) && Number(delay) > 0 && Number(delay) <= 3600) {
        const pause = cloudError('paused', 'Sync paused by the server')
        pause.retryAt = Date.now() + Number(delay) * 1000
        throw pause
      }
    }
    // A cursor conflict also returns 409. Only show sign-in if the identity changed.
    if (response.status === 409) await this.checkAccount()
    if (!response.ok) throw cloudError('error', 'Sync returned ' + response.status)
    return data
  }

  validRemote(op) {
    if (!op || typeof op.id !== 'string' || typeof op.kind !== 'string' || typeof op.key !== 'string' || !Number.isFinite(op.at)) return false
    if (op.kind === 'recall' && op.at !== 0) return false
    if (op.kind === 'review' && (op.at % 86400000 !== 43200000 || op.at < 0 || op.at > 4102444800000)) return false
    if (op.kind === 'recall' || op.kind === 'review' || op.kind === 'pass' || op.kind === 'verified') {
      const lesson = this.lessons.get(op.key)
      return !!lesson && op.value?.exerciseId === lesson.exerciseId && op.value?.revision === lesson.revision
    }
    if (op.kind === 'draft') {
      const lesson = this.lessons.get(op.key)
      return !!lesson && typeof op.value?.text === 'string' &&
        op.value.exerciseId === lesson.exerciseId && op.value.revision === lesson.revision &&
        bytes(op.value.text) <= VALUE_BYTES
    }
    if (op.kind === 'pref' && op.key === 'goal') {
      return Number.isInteger(op.value) && op.value >= 0 && op.value <= 7
    }
    if (op.kind === 'pref' && op.key === 'large') return typeof op.value === 'boolean'
    return false
  }

  applyChanges(changes, context) {
    const { semantic, bases, heads } = context
    const current = this.readAll()
    if (!current.practiceOk || !current.deskOk) throw Error('Local study data could not be read')
    const nextSemantic = clone(semantic)
    const nextBases = { ...bases }
    const practice = current.practice
    const desk = current.desk
    let largeRaw = current.largeRaw
    let practiceDirty = false
    let deskDirty = false
    let largeDirty = false
    const appliedKeys = []
    const ownIds = new Set(context.pendingBefore.map(op => op.id))
    const protectedKeys = new Set()
    // A retry after a lost reply can return a newer edit from another device.
    // Start from the last version this learner wrote until we apply that edit.
    for (const op of context.batch) {
      const result = context.results.get(op.id)
      if (op.kind === 'draft' && result && !result.conflictId) nextBases[op.key] = op.id
      else protectedKeys.add(opKey(op))
    }
    for (const entry of Object.values(context.conflicts)) protectedKeys.add('draft:' + entry.key)
    const pendingKeys = new Set(context.pendingBefore.filter(op => !context.batchIds.has(op.id)).map(opKey))

    for (const op of changes) {
      if (!this.validRemote(op)) continue
      const previousBase = nextBases[op.key]
      if (op.kind === 'draft') {
        nextBases[op.key] = op.id
        heads[op.key] = op
      }
      // The server echoes accepted drafts. Their ids become the next edit bases.
      if (ownIds.has(op.id)) continue
      const conflict = pendingKeys.has(opKey(op)) || protectedKeys.has(opKey(op))
      if (op.kind === 'recall') {
        if (!practice || !same(current.semantic.passes[op.key], op.value)) continue
        practice.recalled = { ...practice.recalled, [op.key]: op.value.revision }
        practiceDirty = true
        appliedKeys.push(op.key)
        continue
      }
      if (op.kind === 'review') {
        // Add date evidence only. Keep the learner's completion, draft and retry state intact.
        if (!practice || !same(current.semantic.passes[op.key], op.value)) continue
        const day = new Date(op.at).toISOString().slice(0, 10)
        if (!practice.reviews || typeof practice.reviews !== 'object' || Array.isArray(practice.reviews)) practice.reviews = {}
        const entries = practice.reviews[day] = { ...practice.reviews[day] }
        entries[op.key] = op.value.revision
        if (!practice.scheduleDates || typeof practice.scheduleDates !== 'object' || Array.isArray(practice.scheduleDates)) practice.scheduleDates = {}
        const previous = practice.scheduleDates[op.key]
        const dates = previous?.revision === op.value.revision && Array.isArray(previous.dates)
          ? previous.dates : []
        practice.scheduleDates[op.key] = {revision: op.value.revision, dates: [...new Set([...dates, day])].sort()}
        for (const old of Object.keys(practice.reviews).sort().slice(0,-366)) delete practice.reviews[old]
        const days = Array.isArray(practice.practiceDays) ? practice.practiceDays : []
        practice.practiceDays = [...new Set([...days, day])].sort().slice(-366)
        nextSemantic.reviews ||= {}
        nextSemantic.reviews[day + '/' + op.key] = clone(op.value)
        practiceDirty = true
        appliedKeys.push(op.key)
        continue
      }
      if (op.kind === 'pass' || op.kind === 'verified') {
        if (!practice) continue
        const remote = { exerciseId: op.value.exerciseId, revision: op.value.revision }
        const local = current.semantic.passes[op.key]
        const snapshot = nextSemantic.passes[op.key]
        const matching = same(local, remote)
        if (!matching && (conflict || (local && !same(local, snapshot)))) continue
        // Only the same exercise revision can share pass dates. A second
        // device may have passed it earlier than this browser did.
        const prior = matching && practice.versions?.[op.key] === remote.revision
          ? practice.statuses?.[op.key] : null
        const first = Date.parse(prior?.firstAt || prior?.at)
        if (first <= op.at) {
          nextSemantic.passes[op.key] = clone(remote)
          continue
        }
        practice.completed = Array.isArray(practice.completed) ? practice.completed : []
        practice.versions = practice.versions && typeof practice.versions === 'object' ? practice.versions : {}
        practice.statuses = practice.statuses && typeof practice.statuses === 'object' ? practice.statuses : {}
        practice.missed = practice.missed && typeof practice.missed === 'object' ? practice.missed : {}
        if (!practice.completed.includes(op.key)) practice.completed.push(op.key)
        practice.versions[op.key] = remote.revision
        if (!matching) delete practice.missed[op.key]
        const at = new Date(op.at).toISOString()
        practice.statuses[op.key] = Number.isFinite(first)
          ? { ...prior, firstAt: at } : { status: 'practiced', at }
        // Like the Mac bridge, interpret pass timestamps on the local calendar.
        const days = Array.isArray(practice.practiceDays) ? practice.practiceDays : []
        practice.practiceDays = [...new Set([...days, dayStamp(op.at)])].sort().slice(-366)
        current.semantic.passes[op.key] = clone(remote)
        nextSemantic.passes[op.key] = clone(remote)
        practiceDirty = true
        appliedKeys.push(op.key)
        continue
      }
      if (op.kind === 'draft') {
        const remote = { text: op.value.text, exerciseId: op.value.exerciseId, revision: op.value.revision }
        const local = current.semantic.drafts[op.key]
        const snapshot = nextSemantic.drafts[op.key]
        if (same(local, remote)) {
          nextSemantic.drafts[op.key] = clone(remote)
          continue
        }
        if (!same(local, snapshot)) {
          // The learner typed during an incremental read. This new text
          // descends from the draft they saw, not the just-arrived head.
          // The gateway can reuse a different id for identical text.
          if (!same(remote, snapshot)) nextBases[op.key] = previousBase || ''
          continue
        }
        if (conflict) continue
        practice.drafts = practice.drafts && typeof practice.drafts === 'object' ? practice.drafts : {}
        practice.drafts[op.key] = {
          text: remote.text,
          exerciseId: remote.exerciseId,
          revision: remote.revision,
          savedAt: new Date(op.at || Date.now()).toISOString(),
        }
        current.semantic.drafts[op.key] = clone(remote)
        nextSemantic.drafts[op.key] = clone(remote)
        practiceDirty = true
        appliedKeys.push(op.key)
        continue
      }
      if (op.kind === 'pref') {
        const local = current.semantic.prefs[op.key]
        const snapshot = nextSemantic.prefs[op.key]
        if (same(local, op.value)) {
          nextSemantic.prefs[op.key] = op.value
          continue
        }
        if (conflict || !same(local, snapshot)) continue
        if (op.key === 'goal') {
          if (!desk) continue
          desk.plan = { ...(desk.plan && typeof desk.plan === 'object' ? desk.plan : {}), goal: op.value }
          deskDirty = true
        } else if (op.key === 'large') {
          largeRaw = op.value ? '1' : '0'
          largeDirty = true
        }
        current.semantic.prefs[op.key] = op.value
        nextSemantic.prefs[op.key] = op.value
        appliedKeys.push(op.key)
      }
    }

    if (practiceDirty) this.storage.setItem(this.practiceKey, JSON.stringify(practice))
    if (deskDirty) this.storage.setItem(this.deskKey, JSON.stringify(desk))
    if (largeDirty) this.storage.setItem(this.largeKey, largeRaw)
    return { semantic: nextSemantic, bases: nextBases, keys: [...new Set(appliedKeys)] }
  }

  // Keep the old snapshot, cursor and queue intact until the browser has
  // projected the page to localStorage. A crash anywhere in that projection
  // replays this same page against live text before another scan can run.
  async recover() {
    const revision = await this.meta('revision', 0)
    const journal = await this.meta('journal')
    if (!journal) return revision
    const [semantic, bases, heads, conflicts, unresolved, pendingBefore] = await Promise.all([
      this.snapshotPart('semantic', blank()), this.snapshotPart('draftBases', {}),
      this.snapshotPart('draftHeads', {}), this.meta('conflicts', {}),
      this.meta('unresolved', []), this.getOps(),
    ])
    const context = { semantic, bases, heads, conflicts, unresolved, pendingBefore }
    let keys
    await this.atomic(revision, tx => {
      keys = journal.resolution
        ? this.applyResolution(tx, context, journal.resolution)
        : this.settle(tx, context, journal)
      tx.meta('journal', null)
    })
    this.notifyChanges(keys)
    await this.updateRecovery()
    return revision + 1
  }

  notifyChanges(keys) {
    if (keys.length) this.dispatch('hp-cloud-change', { keys })
    this.postMessage({ type: 'applied', keys })
  }

  settle(tx, context, { reply, ids }) {
    const { pendingBefore, conflicts, heads, unresolved } = context
    const batchIds = new Set(ids)
    const batch = pendingBefore.filter(op => batchIds.has(op.id))
    for (const id of reply.resolvedConflictIds) delete conflicts[id]
    const failures = new Set(unresolved)
    const rejected = new Map(reply.rejected.map(entry => [entry.id, entry.reason]))
    // A receipt describes the original submission. Its conflict may already
    // have been resolved by another device before the retry reached us.
    const results = new Map(reply.draftResults.map(entry => [
      entry.id, reply.resolvedConflictIds.includes(entry.conflictId) ? { ...entry, conflictId: '' } : entry,
    ]))
    const { semantic, bases, keys } = this.applyChanges(reply.changes, { ...context, batchIds, batch, results })
    for (const op of batch) {
      tx.ops.delete(op.id)
      if (rejected.has(op.id)) failures.add(opKey(op))
      else failures.delete(opKey(op))
      if (op.kind !== 'draft') continue
      const result = results.get(op.id)
      if (rejected.has(op.id)) {
        conflicts[op.id] = { id: op.id, key: op.key, reason: rejected.get(op.id), rejected: true, alternate: op.value }
      } else {
        if (op.resolutionId && !result.conflictId) delete conflicts[op.resolutionId]
        if (result.headId === op.id) heads[op.key] = op
        if (result.conflictId) {
          bases[op.key] = result.headId
          conflicts[result.conflictId] = {
            id: result.conflictId, key: op.key, reason: 'Drafts changed on two devices', alternate: op.value,
          }
        }
      }
    }
    for (const op of reply.changes) {
      if (op.kind !== 'conflict' || !op.value?.origin) continue
      if (!this.validRemote({ ...op, kind: 'draft' })) continue
      conflicts[op.id] = { id: op.id, key: op.key, reason: 'Drafts changed on two devices', alternate: op.value }
    }
    for (const id of reply.resolvedConflictIds) delete conflicts[id]
    tx.snapshot('semantic', semantic)
    tx.snapshot('draftBases', bases)
    tx.snapshot('draftHeads', heads)
    tx.meta('conflicts', conflicts)
    tx.meta('unresolved', [...failures])
    tx.meta('cursor', reply.cursor)
    tx.meta('more', reply.more)
    return keys
  }

  openCopies() {
    const copies = parseObject(this.storage.getItem(this.openDraftKey))
    if (!copies.ok) throw Error('Could not read private draft copies')
    return copies.value
  }

  async recoveryList() {
    const [conflicts, heads, bases, pending, more] = await Promise.all([
      this.meta('conflicts', {}), this.snapshotPart('draftHeads', {}), this.snapshotPart('draftBases', {}),
      this.getOps(), this.meta('more', false),
    ])
    const local = this.readAll().practice.drafts || {}
    const openDraftCopies = this.openCopies()
    const copies = Object.entries(openDraftCopies).map(([id, { key, alternate }]) => ({
      id, key, alternate, reason: 'This lesson changed while it was open. Your separate edit is the competing draft.',
    }))
    return [...Object.values(conflicts), ...copies].map(({ id, key, reason, alternate }) => {
      const head = heads[key]
      return {
        id, key, reason, lesson: this.lessons?.get(key)?.title || key,
        base: bases[key] || '', local: local[key]?.text, alternate: alternate.text,
        cloud: head?.id === bases[key] ? head?.value.text : undefined,
        pending: more || pending.some(op => op.kind === 'draft' && op.key === key),
      }
    })
  }

  async updateRecovery() {
    const count = Object.keys(await this.meta('conflicts', {})).length +
      Object.keys(this.openCopies()).length
    if (this.stopped) return 0
    for (const button of this.win.document.querySelectorAll?.('[data-draft-recovery]') || []) {
      button.hidden = !count
      button.textContent = 'Review draft conflicts (' + count + ')'
    }
    return count
  }

  async resolveDraft(entry, choice) {
    if (this.running) await this.running
    const queued = await this.withLock(() => this.queueResolution(entry, choice))
    if (!queued) throw Error('Another tab is syncing. Reopen the list to review it.')
    this.postMessage({ type: 'queued', count: 1 })
    await this.synchronize(true)
  }

  async queueResolution(entry, choice) {
    await this.catalog()
    const revision = await this.recover()
    const current = (await this.recoveryList()).find(item => item.id === entry.id)
    if (!current || current.pending || !same(current, entry)) throw Error('Draft changed. Reopen the list to review it.')
    if (!['alternate', 'cloud', 'local'].includes(choice) || typeof current[choice] !== 'string') {
      throw Error('That version is unavailable.')
    }
    const { key, id, base, local } = current
    // A retained editor's private copy never went to the gateway. Persist the
    // choice before removing the copy so an interruption can only retain both.
    if (id.startsWith('open-')) {
      const { practice, practiceOk } = this.readAll()
      const copies = this.openCopies()
      const copy = copies[id]
      const lesson = this.lessons.get(key)
      if (!practiceOk || copy?.key !== key || copy.alternate.text !== current.alternate ||
          practice.drafts?.[key]?.text !== local) throw Error('Draft changed. Reopen the list to review it.')
      if (!lesson || lesson.revision !== copy.alternate.revision || lesson.exerciseId !== copy.alternate.exerciseId) {
        throw Error('Lesson changed. Export the drafts before continuing.')
      }
      practice.drafts ||= {}
      if (choice !== 'local') practice.drafts[key] = {
        text: current[choice], exerciseId: lesson.exerciseId, revision: lesson.revision, savedAt: new Date().toISOString(),
      }
      this.storage.setItem(this.practiceKey, JSON.stringify(practice))
      delete copies[id]
      this.storage.setItem(this.openDraftKey, JSON.stringify(copies))
      this.notifyChanges([key])
      await this.updateRecovery()
      return true
    }
    const conflict = (await this.meta('conflicts', {}))[id]
    const lesson = this.lessons.get(key)
    const value = { text: current[choice], base, exerciseId: lesson?.exerciseId, revision: lesson?.revision }
    if (!conflict.rejected) value.resolves = [id]
    if (!lesson || lesson.revision !== conflict.alternate.revision ||
        lesson.exerciseId !== conflict.alternate.exerciseId || bytes(JSON.stringify(value)) > VALUE_BYTES) {
      throw Error('This draft cannot be uploaded. Export a copy before editing it.')
    }
    const op = { ...makeOp('draft', key, value, this.crypto), resolutionId: id, seq: ++this.seq }
    await this.atomic(revision, tx => tx.meta('journal', { resolution: { op, local } }))
    await this.recover()
    if (!(await this.get('ops', op.id))) throw Error('Draft changed. Reopen the list to review it.')
    return true
  }

  applyResolution(tx, { semantic }, { op, local }) {
    const { practice, practiceOk } = this.readAll()
    if (!practiceOk) throw Error('Local study data could not be read')
    const { text, exerciseId, revision } = op.value
    const now = practice.drafts?.[op.key]?.text
    // An edit between opening the dialog and the write wins. On replay
    // after a crash, the chosen text may already have reached localStorage.
    if (now !== local && now !== text) return []
    practice.drafts ||= {}
    practice.drafts[op.key] = { text, exerciseId, revision, savedAt: new Date(op.at).toISOString() }
    this.storage.setItem(this.practiceKey, JSON.stringify(practice))
    semantic.drafts[op.key] = { text, exerciseId, revision }
    tx.snapshot('semantic', semantic)
    tx.ops.put(op)
    return [op.key]
  }

  validateReply(reply, batch, cursor) {
    if (!validReply(reply) || reply.cursor < cursor) throw cloudError('error', 'Sync reply was invalid')
    const settled = new Set([...reply.acked, ...reply.rejected.map(entry => entry.id)])
    if (settled.size !== batch.length || settled.size !== reply.acked.length + reply.rejected.length) {
      throw cloudError('error', 'Sync reply did not match the submitted operations')
    }
    for (const op of batch) {
      if (op.kind === 'draft' && reply.acked.includes(op.id) && !reply.draftResults.some(entry => entry.id === op.id)) {
        throw cloudError('error', 'Missing draft result')
      }
      if (!settled.has(op.id)) throw cloudError('error', 'Sync reply did not settle every submitted op')
    }
  }

  acquireLease() {
    try {
      const now = Date.now()
      const current = parseObject(this.storage.getItem(this.leaseKey)).value
      if (current.id && current.id !== this.tabId && Number(current.expires) > now) return false
      this.storage.setItem(this.leaseKey, JSON.stringify({ id: this.tabId, expires: now + 12000 }))
      const owner = parseObject(this.storage.getItem(this.leaseKey)).value
      return owner.id === this.tabId
    } catch {
      return false
    }
  }

  touchLease() {
    try {
      const owner = parseObject(this.storage.getItem(this.leaseKey)).value
      if (owner.id === this.tabId) {
        this.storage.setItem(this.leaseKey, JSON.stringify({ id: this.tabId, expires: Date.now() + 12000 }))
      }
    } catch {}
  }

  releaseLease() {
    try {
      const owner = parseObject(this.storage.getItem(this.leaseKey)).value
      if (owner.id === this.tabId) this.storage.removeItem(this.leaseKey)
    } catch {}
  }

  async syncLoop() {
    let more = false
    let rounds = 0
    do {
      const revision = await this.recover()
      const ops = await this.getOps()
      const cursor = Number(await this.meta('cursor', 0)) || 0
      const batch = this.pack(cursor, ops)
      let reply
      try {
        reply = await this.post(this.syncBody(cursor, batch))
      } catch (error) {
        if (error?.cloudKind === 'paused') {
          // Fence the cooldown like the outbox. Another tab or a reopened
          // lesson must observe it even after this tab has gone away.
          await this.atomic(revision, tx => tx.meta('retryAt', error.retryAt))
        }
        throw error
      }
      this.validateReply(reply, batch, cursor)
      this.reportProvider(reply.provider)
      const idle = !batch.length && reply.cursor === cursor && !reply.more &&
        !reply.changes.length && !reply.acked.length && !reply.rejected.length
      if (!idle || await this.meta('more', false)) {
        await this.atomic(revision, tx => tx.meta('journal', { reply, ids: batch.map(op => op.id) }))
      } else if (await this.meta('revision', 0) !== revision) {
        throw Error('Sync state changed in another tab')
      }
      // Always rescan. The learner may have typed while the request was in flight.
      await this.scan()
      rounds++
      more = reply.more
      this.touchLease()
    } while (!this.stopped && rounds < 50 && (more || (await this.getOps()).length))
    return this.getOps()
  }

  async withLock(action, force = false) {
    const locks = this.win.navigator?.locks
    if (locks?.request) return locks.request(this.lockName, action)
    if (!this.acquireLease()) {
      this.schedule(250, force && this.authFailed)
      return false
    }
    try {
      return await action()
    } finally {
      this.releaseLease()
    }
  }

  async runWithScan(force) {
    // Snapshot local edits even if the current browser cookie has changed.
    // No queued operation leaves this partition until the actor matches.
    await this.scan()
    if (this.billingPaused && !force) {
      this.emit('billing', this.pendingCount)
      return false
    }
    this.billingPaused = false
    if (this.authFailed) {
      if (!force) {
        this.emit('signin', this.pendingCount)
        return false
      }
      this.reconnecting = true
      await this.checkAccount()
      this.authFailed = false
      this.dispatch('hp-auth-restored')
    }
    // Always collect local edits first. A new edit, foreground or reconnect
    // must not resubmit an unchanged invalid request or shorten a pause.
    if (this.reloadRequired) throw cloudError('reload', 'Sync request rejected')
    const delay = (await this.meta('retryAt', 0)) - Date.now()
    if (delay > 0 && delay <= 3600000) {
      this.emit('paused', this.pendingCount)
      this.schedule(delay)
      return false
    }
    this.emit('syncing', this.pendingCount)
    const remaining = await this.syncLoop()
    if (this.authFailed) throw cloudError('auth', 'Sign in required')
    this.failures = 0
    this.pendingCount = remaining.length
    const more = await this.meta('more', false)
    const conflicts = await this.updateRecovery()
    if (this.scanError || conflicts || (await this.meta('unresolved', [])).length) this.emit('error', this.pendingCount + conflicts, conflicts)
    else this.emit(this.pendingCount || more ? 'syncing' : 'synced', this.pendingCount)
    this.schedule(this.pendingCount || more ? 0 : POLL_MS)
    return true
  }

  // An edit can arrive while a request is in flight. Even if that request
  // ends in a 401, capture the edit under the original actor after it settles.
  async localChange() {
    if (this.running) await this.running
    return this.synchronize()
  }

  async synchronize(force = false) {
    if (this.stopped || !this.db) return false
    if (this.running) {
      // An in-flight request may carry the old session. If it fails auth, let
      // foreground callers share one reconnect after the lock is released.
      // Join an existing reconnect or a scan that has yet to send a request.
      if (!force || this.reconnecting || (!this.authFailed && !this.requestController)) return this.running
      const result = await this.running
      return this.authFailed ? this.synchronize(true) : result
    }
    this.reconnecting = force && this.authFailed
    this.running = this.withLock(() => this.runWithScan(force), force)
      .catch(error => {
        if (error?.cloudKind === 'billing') {
          this.billingPaused = true
          clearTimeout(this.timer)
          this.emit('billing', this.pendingCount)
          return false
        }
        if (error?.cloudKind === 'auth') this.authFailed = true
        if (error?.cloudKind === 'paused') {
          this.emit('paused', this.pendingCount)
          this.schedule(Math.max(0, error.retryAt - Date.now()))
          return false
        }
        if (error?.cloudKind === 'reload') {
          this.reloadRequired = true
          clearTimeout(this.timer)
          this.timer = null
          this.emit('reload', this.pendingCount)
          return false
        }
        this.failures++
        const state = this.authFailed ? 'signin' : error?.cloudKind === 'offline' ? 'offline' : 'error'
        this.emit(state, this.pendingCount)
        if (!this.authFailed) this.schedule(RETRIES[Math.min(this.failures - 1, RETRIES.length - 1)])
        return false
      })
      .finally(() => {
        this.running = null
      })
    return this.running
  }

  schedule(delay, force = false) {
    if (this.stopped) return
    clearTimeout(this.timer)
    this.timer = setTimeout(() => {
      this.timer = null
      this.synchronize(force)
    }, delay)
    if (this.timer?.unref) this.timer.unref()
  }

  emit(state, pending, conflicts = 0) {
    this.dispatch('hp-cloud-status', conflicts ? { state, pending, conflicts } : { state, pending })
  }

  event(name, detail) {
    const EventType = this.win.CustomEvent || globalThis.CustomEvent
    return EventType ? new EventType(name, { detail }) : { type: name, detail }
  }

  dispatch(name, detail) {
    if (this.stopped) return
    if (typeof this.win.dispatchEvent === 'function') this.win.dispatchEvent(this.event(name, detail))
  }

  postMessage(message) {
    if (this.stopped) return
    try {
      this.channel?.postMessage({ ...message, actor: this.actor, source: this.tabId })
    } catch {}
  }

  listen() {
    const watched = new Set([this.practiceKey, this.openDraftKey, this.deskKey, this.largeKey])
    this.onStorage = event => {
      if (!event.key || !watched.has(event.key)) return
      if (event.key === this.openDraftKey && event.newValue === null) {
        this.dialog?.close()
        this.win.hpDraftRecovery?.refresh()
      }
      this.localChange()
    }
    this.onOnline = () => this.synchronize(true)
    this.onAuthRequired = () => { this.authFailed = true }
    this.onVisible = () => {
      if (!this.win.document?.hidden) this.synchronize(true)
    }
    this.win.addEventListener?.('storage', this.onStorage)
    this.win.addEventListener?.('online', this.onOnline)
    this.win.addEventListener?.('hp-auth-required', this.onAuthRequired)
    this.win.document?.addEventListener?.('visibilitychange', this.onVisible)
    const Broadcast = this.win.BroadcastChannel || globalThis.BroadcastChannel
    if (Broadcast) {
      this.channel = new Broadcast('hallpass.cloud.' + this.actor)
      this.channel.onmessage = event => {
        const data = event.data || {}
        if (data.actor !== this.actor || data.source === this.tabId) return
        if (data.type === 'applied') {
          if (data.keys?.length) this.dispatch('hp-cloud-change', { keys: data.keys })
          this.updateRecovery().then(count => {
            if (count && !this.authFailed) this.emit('error', this.pendingCount + count, count)
          }).catch(() => this.emit('error', this.pendingCount))
        }
        if (data.type === 'queued') this.synchronize(false)
      }
    }
  }

  stop() {
    if (this.stopped) return
    this.stopped = true
    this.requestController?.abort()
    this.win.document?.removeEventListener?.('click', this.onRecovery)
    for (const button of this.win.document.querySelectorAll?.('[data-draft-recovery]') || []) button.hidden = true
    this.dialog?.remove()
    delete this.win.hpDraftRecovery
    clearTimeout(this.timer)
    this.win.removeEventListener?.('storage', this.onStorage)
    this.win.removeEventListener?.('online', this.onOnline)
    this.win.removeEventListener?.('hp-auth-required', this.onAuthRequired)
    this.win.document?.removeEventListener?.('visibilitychange', this.onVisible)
    try {
      this.channel?.close()
    } catch {}
    try {
      this.db?.close()
    } catch {}
  }
}

// The account menu and settings page share this one recovery dialog. Use
// textContent for all learner, catalog and gateway data, including errors.
async function showRecovery(client) {
  const { document, navigator } = client.win
  const entries = await client.recoveryList()
  if (!entries.length || client.stopped || client.dialog?.open) return
  const dialog = client.dialog = document.createElement('dialog')
  dialog.id = 'hp-draft-recovery'
  dialog.setAttribute('aria-labelledby', 'hp-recovery-title')
  dialog.innerHTML = `
    <header><h2 id="hp-recovery-title">Review draft conflicts</h2>
      <button type="button" class="btn" data-close>Close</button></header>
    <label>Lesson<select></select></label>
    <p data-reason></p>
    <form><div data-versions></div>
      <p>Choose the version to keep on all devices. Export a copy first if you need both.</p>
      <footer><button type="button" class="btn" data-export>Export all drafts</button>
        <button type="submit" class="btn-primary" disabled>Keep selected version</button></footer>
    </form>
    <p role="status"></p>`
  const form = dialog.querySelector('form')
  const submit = form.querySelector('[type=submit]')
  const select = dialog.querySelector('select')
  const status = dialog.querySelector('[role=status]')
  entries.forEach((entry, index) => {
    const option = document.createElement('option')
    option.textContent = (index + 1) + ' of ' + entries.length + ' · ' + entry.lesson
    select.append(option)
  })
  const render = () => {
    const entry = entries[select.selectedIndex]
    submit.disabled = true
    dialog.querySelector('[data-reason]').textContent = entry.reason
    status.textContent = entry.pending ? 'Finish syncing this lesson before choosing a version.' : ''
    const versions = dialog.querySelector('[data-versions]')
    versions.replaceChildren()
    const choices = [['cloud', 'Cloud draft'], ['alternate', 'Competing draft']]
    if (entry.local !== entry.cloud && entry.local !== entry.alternate) choices.push(['local', 'This browser'])
    for (const [value, label] of choices) {
      if (entry[value] === undefined) continue
      const section = document.createElement('section')
      section.innerHTML = `<label><input type="radio" name="version" required><span></span></label>
        <button type="button" class="btn">Copy</button><pre tabindex="0"></pre>`
      section.querySelector('span').textContent = label
      section.querySelector('pre').textContent = entry[value] || '(Empty draft)'
      const radio = section.querySelector('input')
      radio.value = value
      radio.disabled = entry.pending
      radio.onchange = () => { submit.disabled = false }
      section.querySelector('button').onclick = async () => {
        try {
          await navigator.clipboard.writeText(entry[value])
          status.textContent = 'Draft copied.'
        } catch {
          status.textContent = 'Select the text to copy it, or export all drafts.'
        }
      }
      versions.append(section)
    }
  }
  select.onchange = render
  dialog.querySelector('[data-close]').onclick = () => dialog.close()
  dialog.querySelector('[data-export]').onclick = () => {
    const url = URL.createObjectURL(new Blob([JSON.stringify(entries, null, 2)], { type: 'application/json' }))
    const link = document.createElement('a')
    link.download = 'hall-pass-draft-conflicts.json'
    link.href = url
    link.click()
    setTimeout(() => URL.revokeObjectURL(url), 30000)
  }
  form.onsubmit = async event => {
    event.preventDefault()
    submit.disabled = select.disabled = true
    status.textContent = 'Saving your choice…'
    try {
      await client.resolveDraft(entries[select.selectedIndex], form.elements.version.value)
      dialog.close()
      if (entries.length > 1) await showRecovery(client)
    } catch (error) {
      status.textContent = error.message || 'Could not save this choice. Reopen the list and try again.'
      select.disabled = false
    }
  }
  dialog.onclose = () => dialog.remove()
  render()
  document.body.append(dialog)
  dialog.showModal()
}

export async function startCloud() {
  const win = globalThis.window
  const actor = win?.document?.body?.dataset?.actor || ''
  if (!win) throw Error('Cloud sync requires a browser window')
  // Only one client can own the recovery controls and sync hooks in a window.
  win.hpStopCloud?.()
  if (!actor) {
    win.hpSyncNow = async () => false
    const EventType = win.CustomEvent || globalThis.CustomEvent
    if (typeof win.dispatchEvent === 'function' && EventType) {
      win.dispatchEvent(new EventType('hp-cloud-status', { detail: { state: 'signin', pending: 0 } }))
    }
    return { stop() {}, syncNow: async () => false }
  }
  const client = new CloudClient(win, actor)
  await client.start()
  return client
}
