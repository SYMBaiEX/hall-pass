import { createHash, randomUUID } from 'node:crypto'

const MAX_OPS = 32
const MAX_BATCH_BYTES = 256 * 1024
const MAX_VALUE_BYTES = 96 * 1024
const PAGE_OPS = 32
const PAGE_BYTES = 192 * 1024
// A review carries a learner's calendar date encoded as UTC noon. It may
// preserve a streak but never unlock a lesson, grant XP or replace a pass.
const DAY_MS = 86400000
const REVIEW_DAYS = 366
const DAILY_STARS = 3
const SEEN_LIMIT = 512
const CONFLICTS_PER_KEY = 4
const CONFLICTS_TOTAL = 32
const RESOLVED_LIMIT = 128
const MAX_AT = 4102444800000
const ACTOR = /^[0-9a-f]{64}$/
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i
const HEX = /^[0-9a-f]{16,128}$/i
const KEY = /^[a-z0-9][a-z0-9:._-]{0,179}$/i
const CANONICAL_KINDS = new Set(['pass', 'draft', 'pref', 'verified', 'recall'])

export class SyncError extends Error {
  constructor(message, status = 400) {
    super(message)
    this.name = 'SyncError'
    this.status = status
  }
}

function jsonBytes(value) {
  try {
    const text = JSON.stringify(value)
    return text === undefined ? null : Buffer.byteLength(text, 'utf8')
  } catch {
    return null
  }
}

function isJson(value, depth = 0) {
  if (value === null) return true
  if (Array.isArray(value)) return depth < 64 && value.every((item) => isJson(item, depth + 1))
  if (typeof value === 'string' || typeof value === 'boolean') return true
  if (typeof value === 'number') return Number.isFinite(value)
  if (typeof value !== 'object' || depth >= 64) return false
  const prototype = Object.getPrototypeOf(value)
  return (
    (prototype === Object.prototype || prototype === null) &&
    Object.values(value).every((item) => isJson(item, depth + 1))
  )
}

function stableStringify(value) {
  if (value === null || typeof value !== 'object') return JSON.stringify(value)
  if (Array.isArray(value)) return '[' + value.map(stableStringify).join(',') + ']'
  return (
    '{' +
    Object.keys(value)
      .sort()
      .map((key) => JSON.stringify(key) + ':' + stableStringify(value[key]))
      .join(',') +
    '}'
  )
}

function fingerprint(op) {
  return createHash('sha256').update(stableStringify([op.kind, op.key, op.value, op.at])).digest('hex')
}

function sameJson(a, b) {
  return stableStringify(a) === stableStringify(b)
}

function rejectId(op) {
  return typeof op?.id === 'string' ? op.id.slice(0, 128) : ''
}

function validId(id) {
  return UUID.test(id) || (HEX.test(id) && id.length % 2 === 0)
}

function exactKeys(value, keys) {
  const actual = Object.keys(value).sort()
  return actual.length === keys.length && keys.every((key, index) => actual[index] === key)
}

function indexCatalog(paths) {
  if (!Array.isArray(paths)) throw new SyncError('Catalog is unavailable', 503)
  const lessons = new Map()
  for (const [pathIndex, path] of paths.entries()) {
    const order = []
    for (const course of path?.courses || []) {
      for (const chapter of course?.chapters || []) {
        for (const lesson of chapter?.lessons || []) {
          if (
            typeof lesson?.id !== 'string' ||
            typeof lesson.exerciseId !== 'string' ||
            typeof lesson.revision !== 'string'
          )
            continue
          if (!lessons.has(lesson.id))
            lessons.set(lesson.id, {
              id: lesson.id,
              exerciseId: lesson.exerciseId,
              revision: lesson.revision,
              positions: [],
            })
          order.push(lesson.id)
        }
      }
    }
    order.forEach((id, index) => {
      lessons.get(id)?.positions.push({ path: pathIndex, order, index })
    })
  }
  return { lessons }
}

function validateOperation(op, catalog) {
  if (!op || typeof op !== 'object' || Array.isArray(op) || !exactKeys(op, ['at', 'id', 'key', 'kind', 'value']))
    return 'malformed operation'
  if (typeof op.id !== 'string' || !validId(op.id)) return 'operation id must be random hex or UUID'
  if (typeof op.kind !== 'string' || typeof op.key !== 'string' || !KEY.test(op.key))
    return 'malformed operation'
  if (!Number.isSafeInteger(op.at) || op.at < 0 || op.at > MAX_AT) return 'operation time must be epoch milliseconds'
  if (!isJson(op.value)) return 'value must be JSON'
  const size = jsonBytes(op.value)
  if (size === null || size > MAX_VALUE_BYTES) return 'value exceeds 96KiB'
  if (op.kind === 'verified' || op.kind === 'conflict' || op.kind === 'recall') return op.kind + ' operations are server-only'
  if (op.kind === 'pref') {
    if (op.key === 'goal')
      return Number.isInteger(op.value) && op.value >= 0 && op.value <= 7 ? null : 'invalid goal preference'
    if (op.key === 'large') return typeof op.value === 'boolean' ? null : 'invalid reading preference'
    return 'unknown preference'
  }
  if (op.kind !== 'pass' && op.kind !== 'review' && op.kind !== 'draft') return 'unknown operation kind'
  const lesson = catalog.lessons.get(op.key)
  if (!lesson) return 'unknown lesson'
  if (!op.value || typeof op.value !== 'object' || Array.isArray(op.value)) return 'invalid ' + op.kind
  if (
    op.value.exerciseId !== lesson.exerciseId ||
    op.value.revision !== lesson.revision
  )
    return 'exercise or revision mismatch'
  if (op.kind === 'review') {
    // A local calendar date may already be tomorrow in the learner's timezone.
    if (op.at % DAY_MS !== DAY_MS / 2 || Math.floor(op.at / DAY_MS) > Math.floor(Date.now() / DAY_MS) + 1)
      return 'invalid review date'
    return exactKeys(op.value, ['exerciseId', 'revision']) ? null : 'invalid review'
  }
  if (op.kind === 'pass') return exactKeys(op.value, ['exerciseId', 'revision']) ? null : 'invalid pass'
  const draftKeys = exactKeys(op.value, ['base', 'exerciseId', 'revision', 'text'])
  if (!draftKeys) {
    const ids = op.value.resolves
    if (!exactKeys(op.value, ['base', 'exerciseId', 'resolves', 'revision', 'text']) ||
        !Array.isArray(ids) || ids.length < 1 || ids.length > CONFLICTS_TOTAL ||
        ids.some(id => typeof id !== 'string' || !validId(id)) || new Set(ids).size !== ids.length)
      return 'invalid draft'
  }
  if (typeof op.value.text !== 'string') return 'draft text must be a string'
  if (
    typeof op.value.base !== 'string' || (op.value.base !== '' && !validId(op.value.base))
  )
    return 'invalid draft base'
  return null
}

function checkDuplicateIds(ops) {
  const byId = new Map()
  for (const op of ops) {
    if (!op || typeof op !== 'object' || typeof op.id !== 'string') continue
    const signature = isJson(op) ? stableStringify(op) : null
    if (!byId.has(op.id)) {
      byId.set(op.id, signature)
      continue
    }
    if (!signature || byId.get(op.id) !== signature) throw new SyncError('duplicate operation id', 400)
  }
}

function validateBody(actor, body) {
  if (typeof actor !== 'string' || !ACTOR.test(actor)) throw new SyncError('invalid actor', 400)
  if (!body || typeof body !== 'object' || Array.isArray(body)) throw new SyncError('invalid sync body', 400)
  if (!exactKeys(body, ['actor', 'cursor', 'ops'])) throw new SyncError('invalid sync body', 400)
  if (body.actor !== actor) throw new SyncError('actor mismatch', 403)
  if (!Number.isSafeInteger(body.cursor) || body.cursor < 0) throw new SyncError('invalid cursor', 400)
  if (!Array.isArray(body.ops)) throw new SyncError('ops must be an array', 400)
  if (body.ops.length > MAX_OPS) throw new SyncError('too many operations', 413)
  const size = jsonBytes({ actor: body.actor, cursor: body.cursor, ops: body.ops })
  if (size === null || size > MAX_BATCH_BYTES) throw new SyncError('sync batch exceeds 256KiB', 413)
  checkDuplicateIds(body.ops)
}

function blankState() {
  return { v: 2, cursor: 0, events: [], seen: [], resolved: [] }
}

export function normalizeState(value) {
  if (value === null || value === undefined) return blankState()
  if (
    !value ||
    typeof value !== 'object' ||
    value.v !== 2 ||
    !Number.isSafeInteger(value.cursor) ||
    value.cursor < 0 ||
    !Array.isArray(value.events) ||
    !Array.isArray(value.seen) ||
    !Array.isArray(value.resolved) ||
    value.resolved.length > RESOLVED_LIMIT ||
    value.resolved.some(id => typeof id !== 'string' || !validId(id))
  )
    throw new SyncError('sync state is corrupt', 500)
  let previous = 0
  for (const event of value.events) {
    if (
      !event ||
      typeof event !== 'object' ||
      !Number.isSafeInteger(event.seq) ||
      event.seq <= previous ||
      event.seq > value.cursor ||
      typeof event.id !== 'string' ||
      typeof event.kind !== 'string' ||
      typeof event.key !== 'string' ||
      !Number.isSafeInteger(event.at) ||
      !isJson(event.value) ||
      jsonBytes(event.value) > MAX_VALUE_BYTES + 1024
    )
      throw new SyncError('sync state is corrupt', 500)
    previous = event.seq
  }
  for (const seen of value.seen) {
    if (
      !seen ||
      typeof seen !== 'object' ||
      typeof seen.id !== 'string' ||
      typeof seen.fingerprint !== 'string' ||
      !Number.isSafeInteger(seen.seq)
    )
      throw new SyncError('sync state is corrupt', 500)
  }
  return {
    v: 2,
    cursor: value.cursor,
    events: [...value.events],
    seen: [...value.seen],
    resolved: [...value.resolved],
  }
}

function derive(state) {
  const result = { pass: new Map(), reviews: new Map(), recall: new Map(), draft: new Map(), pref: new Map(), verified: new Map(), conflicts: [] }
  for (const event of state.events) {
    if (event.kind === 'review') {
      const day = result.reviews.get(event.at) || new Map()
      day.set(event.key, event.value)
      result.reviews.set(event.at, day)
    } else if (event.kind === 'conflict') result.conflicts.push(event)
    else if (CANONICAL_KINDS.has(event.kind)) result[event.kind].set(event.key, event)
  }
  return result
}

function completedLessons(catalog, passes) {
  const completed = new Set()
  for (const [key, event] of passes) {
    const lesson = catalog.lessons.get(key)
    if (
      lesson &&
      event.value.exerciseId === lesson.exerciseId &&
      event.value.revision === lesson.revision
    )
      completed.add(key)
  }
  return completed
}

function locked(lesson, completed) {
  for (const position of lesson.positions) {
    let blocked = false
    for (let index = 0; index < position.index; index++) {
      if (!completed.has(position.order[index])) {
        blocked = true
        break
      }
    }
    if (!blocked) return false
  }
  return true
}

function clone(value) {
  return JSON.parse(JSON.stringify(value))
}

function appendEvent(state, op) {
  state.cursor += 1
  const event = { seq: state.cursor, ...clone(op) }
  state.events.push(event)
  return event
}

function rememberSeen(state, op, event) {
  const entry = { id: op.id, fingerprint: fingerprint(op), seq: event?.seq || state.cursor }
  if (event?.kind === 'conflict') {
    entry.conflictId = event.id
    entry.key = event.key
  }
  state.seen = state.seen.filter((seen) => seen.id !== op.id)
  state.seen.push(entry)
  if (state.seen.length > SEEN_LIMIT) state.seen.splice(0, state.seen.length - SEEN_LIMIT)
}

function findSeen(state, id) {
  for (let index = state.seen.length - 1; index >= 0; index--) {
    if (state.seen[index].id === id) return state.seen[index]
  }
  for (let index = state.events.length - 1; index >= 0; index--) {
    const event = state.events[index]
    if (event.kind === 'conflict' && event.value.origin === id) {
      const { origin, conflictWith, ...value } = event.value
      return { id, fingerprint: fingerprint({ ...event, kind: 'draft', value }), seq: event.seq }
    }
    if (event.id === id) return { id, fingerprint: fingerprint(event), seq: event.seq }
  }
  return null
}

function firstReviewDay() {
  return (Math.floor(Date.now() / DAY_MS) - REVIEW_DAYS + 1) * DAY_MS
}

function compactState(state) {
  const cutoff = firstReviewDay()
  const latest = new Map()
  const conflicts = []
  for (const event of state.events) {
    if (event.kind === 'review') {
      if (event.at >= cutoff)
        latest.set('review:' + event.at + ':' + event.key, event)
      continue
    }
    if (event.kind === 'conflict') {
      if (!state.resolved.includes(event.id)) conflicts.push(event)
    } else latest.set(event.kind + '\0' + event.key, event)
  }
  const keep = new Set([...latest.values()].map((event) => event.seq))
  const perKey = new Map()
  let total = 0
  for (let index = conflicts.length - 1; index >= 0 && total < CONFLICTS_TOTAL; index--) {
    const event = conflicts[index]
    const count = perKey.get(event.key) || 0
    if (count >= CONFLICTS_PER_KEY) continue
    perKey.set(event.key, count + 1)
    keep.add(event.seq)
    total++
  }
  state.events = state.events.filter((event) => keep.has(event.seq))
  if (state.seen.length > SEEN_LIMIT) state.seen.splice(0, state.seen.length - SEEN_LIMIT)
  return state
}

function normalizedOp(input) {
  if (
    !input ||
    typeof input !== 'object' ||
    Array.isArray(input) ||
    !exactKeys(input, ['at', 'id', 'key', 'kind', 'value']) ||
    !isJson(input) ||
    typeof input.id !== 'string' ||
    typeof input.kind !== 'string' ||
    typeof input.key !== 'string' ||
    typeof input.at !== 'number' ||
    !Object.hasOwn(input, 'value')
  )
    return null
  return clone(input)
}

function applyBatch(previous, ops, catalog, makeId = randomUUID, cursor = previous?.cursor ?? 0) {
  checkDuplicateIds(ops)
  const state = normalizeState(previous)
  const before = state.cursor
  if (cursor > before) throw new SyncError('cursor is ahead of the server', 409)
  let changed = false
  const acked = []
  const ackedIds = new Set()
  const rejected = []
  const derived = derive(state)
  const completed = completedLessons(catalog, derived.pass)
  const acknowledge = (id) => {
    if (!ackedIds.has(id)) {
      ackedIds.add(id)
      acked.push(id)
    }
  }

  for (const input of ops) {
    const normalized = normalizedOp(input)
    if (normalized) {
      const print = fingerprint(normalized)
      const seen = findSeen(state, normalized.id)
      if (seen) {
        if (seen.fingerprint === print) {
          acknowledge(normalized.id)
        } else rejected.push({ id: normalized.id, reason: 'duplicate id' })
        continue
      }
    }
    const invalid = validateOperation(input, catalog)
    if (invalid) {
      rejected.push({ id: rejectId(input), reason: invalid })
      continue
    }
    const op = normalized
    let event = null
    if (op.kind === 'pass') {
      const existing = derived.pass.get(op.key)
      if (!existing || !sameJson(existing.value, op.value)) {
        const lesson = catalog.lessons.get(op.key)
        if (locked(lesson, completed)) {
          rejected.push({ id: op.id, reason: 'lesson locked' })
          continue
        }
        event = appendEvent(state, op)
        derived.pass.set(op.key, event)
        completed.add(op.key)
      }
    } else if (op.kind === 'review') {
      if (!completed.has(op.key)) {
        rejected.push({ id: op.id, reason: 'review needs an existing pass' })
        continue
      }
      const day = derived.reviews.get(op.at) || new Map()
      if (op.at >= firstReviewDay() && (day.size < DAILY_STARS || day.has(op.key)) &&
          !sameJson(day.get(op.key), op.value)) {
        event = appendEvent(state, op)
        day.set(op.key, op.value)
        derived.reviews.set(op.at, day)
      }
      // One undated marker per lesson survives review expiry and the daily
      // cap. The first pass may arrive from a device that studied later.
      const first = derived.pass.get(op.key)
      if (op.at >= firstReviewDay() && first &&
          Math.floor(first.at / DAY_MS) !== Math.floor(op.at / DAY_MS) &&
          !sameJson(derived.recall.get(op.key)?.value, op.value)) {
        const marker = appendEvent(state, { ...op, id: makeId(), kind: 'recall', at: 0 })
        derived.recall.set(op.key, marker)
      }
    } else if (op.kind === 'pref') {
      const existing = derived.pref.get(op.key)
      if (!existing || !sameJson(existing.value, op.value)) {
        // Client clocks can disagree. Only overwrite a preference the caller
        // has observed, or one written earlier in the same ordered batch.
        if (existing && existing.seq > cursor && existing.seq <= before) {
          rejected.push({ id: op.id, reason: 'stale preference' })
          continue
        }
        event = appendEvent(state, op)
        derived.pref.set(op.key, event)
      }
    } else {
      const head = derived.draft.get(op.key)
      const base = op.value.base
      const unchanged =
        head &&
        head.value.text === op.value.text &&
        head.value.exerciseId === op.value.exerciseId &&
        head.value.revision === op.value.revision
      // Only an explicit choice against the current head can dismiss another
      // copy. A concurrent edit is a new conflict, even on a resolution.
      const resolves = op.value.resolves ?? []
      if (resolves.some(id => !state.resolved.includes(id) &&
          !derived.conflicts.some(c => c.id === id && c.key === op.key) &&
          !state.seen.some(c => c.conflictId === id && c.key === op.key))) {
        rejected.push({ id: op.id, reason: 'unknown draft conflict' })
        continue
      }
      if (!unchanged || (head && head.id === base) || resolves.length) {
        if ((head && head.id === base) || (!head && !base)) {
          event = appendEvent(state, op)
          derived.draft.set(op.key, event)
          if (resolves.length) {
            state.resolved = [...state.resolved.filter(id => !resolves.includes(id)), ...resolves].slice(-RESOLVED_LIMIT)
          }
        } else {
          const conflict = {
            id: makeId(),
            kind: 'conflict',
            key: op.key,
            value: {
              ...op.value,
              base,
              conflictWith: head?.id || '',
              origin: op.id,
            },
            at: op.at,
          }
          event = appendEvent(state, conflict)
          derived.conflicts.push(event)
        }
      }
    }

    acknowledge(op.id)
    changed = true
    rememberSeen(state, op, event)
  }
  // Return the outcome even if a page ends before the conflict, compaction
  // drops a copy, or a client retries a batch after losing the response.
  const drafts = new Map(ops.filter(op => op?.kind === 'draft').map(op => [op.id, op]))
  const draftResults = []
  for (const id of acked) {
    const op = drafts.get(id)
    if (!op) continue
    const conflictId = derived.conflicts.find(c => c.value.origin === id)?.id ??
      state.seen.find(c => c.id === id)?.conflictId ?? ''
    draftResults.push({ id, headId: derived.draft.get(op.key)?.id ?? '', conflictId })
  }
  return { state: compactState(state), acked, rejected, changed, draftResults }
}

function publicOp(event) {
  return { id: event.id, kind: event.kind, key: event.key, value: event.value, at: event.at }
}

function pageChanges(state, requestedCursor) {
  if (requestedCursor > state.cursor) throw new SyncError('cursor is ahead of the server', 409)
  const start = requestedCursor
  // An inactive account may not have had a compacting write in a long time.
  const cutoff = firstReviewDay()
  const pending = state.events.filter((event) =>
    event.seq > start && (event.kind !== 'review' || event.at >= cutoff),
  )
  const changes = []
  let bytes = 2
  let last = start
  for (const event of pending) {
    const op = publicOp(event)
    const size = jsonBytes(op) + 1
    if (changes.length >= PAGE_OPS || bytes + size > PAGE_BYTES) break
    changes.push(op)
    bytes += size
    last = event.seq
  }
  const more = changes.length < pending.length
  return { cursor: more ? last : state.cursor, changes, more }
}

async function loadCatalog() {
  const { read } = await import('./read.js')
  const bytes = await read('/data/catalog.json')
  if (!bytes) throw new SyncError('Catalog is unavailable', 503)
  return indexCatalog(JSON.parse(bytes.toString('utf8')))
}

let catalogPromise
function catalog() {
  catalogPromise ??= loadCatalog().catch((error) => {
    catalogPromise = null
    throw error
  })
  return catalogPromise
}

async function database() {
  return import('./db.js')
}

export async function sync(actor, body) {
  validateBody(actor, body)
  const key = 'sync:' + actor
  const db = await database()
  const index = await catalog()
  if (body.ops.length === 0) {
    const record = await db.get(key)
    const state = normalizeState(record?.value)
    const page = pageChanges(state, body.cursor)
    return { ...page, acked: [], rejected: [], draftResults: [], resolvedConflictIds: state.resolved }
  }
  let plan
  await db.update(key, (previous) => {
    plan = applyBatch(previous, body.ops, index, randomUUID, body.cursor)
    return plan.changed ? plan.state : db.unchanged
  })
  const page = pageChanges(plan.state, body.cursor)
  return {
    cursor: page.cursor,
    changes: page.changes,
    acked: plan.acked,
    rejected: plan.rejected,
    draftResults: plan.draftResults,
    resolvedConflictIds: plan.state.resolved,
    more: page.more,
  }
}

function validateCredit(actor, key, value) {
  if (typeof actor !== 'string' || !ACTOR.test(actor)) throw new SyncError('invalid actor', 400)
  if (typeof key !== 'string' || !KEY.test(key)) throw new SyncError('invalid credit key', 400)
  if (!isJson(value)) throw new SyncError('value must be JSON', 400)
  const size = jsonBytes(value)
  if (size === null || size > MAX_VALUE_BYTES) throw new SyncError('value exceeds 96KiB', 413)
}

export async function verifyCredit(actor, key, value) {
  validateCredit(actor, key, value)
  let op = { id: randomUUID(), kind: 'verified', key, value: clone(value), at: Date.now() }
  const db = await database()
  await db.update('sync:' + actor, (previous) => {
    const state = normalizeState(previous)
    const existing = derive(state).verified.get(key)
    if (existing && sameJson(existing.value, value)) {
      op = publicOp(existing)
      return db.unchanged
    }
    appendEvent(state, op)
    return compactState(state)
  })
  return op
}

export const testing = {
  CONFLICTS_PER_KEY,
  CONFLICTS_TOTAL,
  MAX_BATCH_BYTES,
  MAX_AT,
  MAX_OPS,
  MAX_VALUE_BYTES,
  PAGE_BYTES,
  PAGE_OPS,
  SEEN_LIMIT,
  applyBatch,
  blankState,
  compactState,
  completedLessons,
  indexCatalog,
  normalizeState,
  pageChanges,
  stableStringify,
  validateBody,
  validateCredit,
  validateOperation,
}
