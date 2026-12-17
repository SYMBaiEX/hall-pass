import test from 'node:test'
import assert from 'node:assert/strict'
import { createAssessmentHandler } from './assessment.js'

const origin = 'http://127.0.0.1:7402'
const actor = 'a'.repeat(64)
const key = 'assessment:' + actor

function clone(value) {
  return value == null ? value : structuredClone(value)
}

function memoryDb() {
  const rows = new Map()
  return {
    rows,
    async get(rowKey) {
      const row = rows.get(rowKey)
      return row ? { version: row.version, value: clone(row.value) } : null
    },
    async update(rowKey, update) {
      const row = rows.get(rowKey)
      const next = await update(row ? clone(row.value) : null)
      const version = (row ? row.version : 0) + 1
      rows.set(rowKey, { version, value: clone(next) })
      return clone(next)
    },
  }
}

function deterministicRandom() {
  let seed = 0x2f6e2b1
  const next = () => (seed = (seed * 1664525 + 1013904223) >>> 0)
  return {
    int(min, max) {
      return min + (next() % (max - min + 1))
    },
    hex() {
      return next().toString(16).padStart(8, '0').repeat(4).slice(0, 32)
    },
  }
}

function request(path, body, options = {}) {
  const method = options.method || 'POST'
  const init = {
    method,
    headers: { 'content-type': 'application/json', ...(options.headers || {}) },
  }
  if (!['GET', 'HEAD'].includes(method)) init.body = options.rawBody ?? JSON.stringify(body)
  return new Request(origin + path, init)
}

function harness({ run, now } = {}) {
  const db = memoryDb()
  const credits = []
  const random = deterministicRandom()
  let clock = now ?? 1_770_000_000_000
  const handler = createAssessmentHandler({
    db,
    verifyCredit: async (...args) => credits.push(args),
    run: run || (async () => ({ stdout: '', stderr: '', exitCode: 0 })),
    now: () => clock,
    randomInt: random.int,
    randomHex: random.hex,
  })
  return {
    db,
    credits,
    handler,
    setNow(value) {
      clock = value
    },
    getNow() {
      return clock
    },
  }
}

async function startChallenge(handler, db) {
  const response = await handler(request('/api/assess/start', {}), actor)
  assert.equal(response.status, 200)
  const body = await response.json()
  const row = db.rows.get(key)
  assert.ok(row)
  assert.equal(row.value.current.id, body.id)
  return { body, cases: clone(row.value.current.cases), state: row.value }
}

test('start returns a Python challenge without exposing server-only cases', async () => {
  const { handler, db } = harness()
  const { body, cases, state } = await startChallenge(handler, db)
  assert.deepEqual(Object.keys(body).sort(), ['id', 'language', 'prompt', 'starter'])
  assert.match(body.id, /^[a-f0-9]{32}$/)
  assert.equal(body.language, 'python')
  assert.match(body.prompt, /Read a count n/)
  assert.match(body.starter, /sys\.stdin/)
  assert.equal(cases.length, 5)
  for (const testCase of cases) {
    assert.ok(testCase.stdin.length)
    assert.ok(testCase.expected.length)
  }
  assert(!JSON.stringify(body).includes('expected'))
  assert(!JSON.stringify(body).includes('"stdin":'))
  assert.equal(state.current.usedAt, null)
})

test('passing submission runs every hidden case once, records verified credit, and prevents replay', async () => {
  let cases = []
  const runs = []
  const run = async ({ language, source, stdin }) => {
    runs.push({ language, source, stdin })
    const testCase = cases.find((item) => item.stdin === stdin)
    assert.ok(testCase, 'runner received an unknown hidden case')
    return { stdout: testCase.expected, stderr: '', exitCode: 0 }
  }
  const { handler, db, credits } = harness({ run })
  const started = await startChallenge(handler, db)
  cases = started.cases
  const source = 'import sys\n# correct solution\n'

  const response = await handler(request('/api/assess/submit', { id: started.body.id, source }), actor)
  assert.equal(response.status, 200)
  assert.deepEqual(await response.json(), {
    passed: true,
    feedback: 'Passed all hidden test cases. Verified credit recorded.',
  })
  assert.equal(runs.length, cases.length)
  assert.deepEqual(
    runs.map((item) => item.stdin),
    cases.map((item) => item.stdin),
  )
  assert(runs.every((item) => item.language === 'python' && item.source === source))
  assert.equal(credits.length, 1)
  assert.equal(credits[0][0], actor)
  assert.equal(credits[0][1], 'assessment:python-core')
  assert.deepEqual(credits[0][2], { exerciseId: 'assessment:python-core', revision: 'python-core-v1' })

  const stored = db.rows.get(key).value
  assert.equal(stored.verified.challengeId, started.body.id)
  assert.equal(stored.verified.assessment, 'python-core')
  assert.equal(stored.verified.key, 'assessment:python-core')
  assert.equal(typeof stored.current.usedAt, 'number')
  assert(!('cases' in stored.current), 'used challenge retains no hidden cases')

  const status = await handler(request('/api/assess/status', {}), actor)
  assert.deepEqual(await status.json(), { verified: true })

  const replay = await handler(request('/api/assess/submit', { id: started.body.id, source }), actor)
  assert.equal(replay.status, 409)
  assert.match((await replay.json()).error, /already been used/)
  assert.equal(runs.length, cases.length)
  assert.equal(credits.length, 1)
  const restart = await handler(request('/api/assess/start', {}), actor)
  assert.equal(restart.status, 409)
})

test('wrong stdout fails closed without verified credit and consumes the challenge', async () => {
  const { handler, db, credits } = harness({
    run: async () => ({ stdout: 'wrong\n', stderr: '', exitCode: 0 }),
  })
  const started = await startChallenge(handler, db)
  const response = await handler(request('/api/assess/submit', { id: started.body.id, source: 'print(0)' }), actor)
  assert.equal(response.status, 200)
  const body = await response.json()
  assert.equal(body.passed, false)
  assert.match(body.feedback, /Case 1 produced different output/)
  assert.equal(credits.length, 0)
  const status = await handler(request('/api/assess/status', {}), actor)
  assert.deepEqual(await status.json(), { verified: false })
  const replay = await handler(request('/api/assess/submit', { id: started.body.id, source: 'print(0)' }), actor)
  assert.equal(replay.status, 409)
})

test('runtime errors and runner failures produce feedback but never credit', async () => {
  for (const result of [
    { stdout: '', stderr: 'Traceback', exitCode: 1 },
    null,
  ]) {
    const { handler, db, credits } = harness({ run: async () => result })
    const started = await startChallenge(handler, db)
    const response = await handler(request('/api/assess/submit', { id: started.body.id, source: 'raise Exception()' }), actor)
    assert.equal(response.status, 200)
    const body = await response.json()
    assert.equal(body.passed, false)
    assert.match(body.feedback, result ? /exited with code 1/ : /invalid result/)
    assert.equal(credits.length, 0)
  }

  const unavailable = harness({
    run: async () => {
      throw new Error('runner down')
    },
  })
  const started = await startChallenge(unavailable.handler, unavailable.db)
  const response = await unavailable.handler(
    request('/api/assess/submit', { id: started.body.id, source: 'print(1)' }),
    actor,
  )
  const body = await response.json()
  assert.equal(body.passed, false)
  assert.match(body.feedback, /runner is unavailable/)
  assert.equal(unavailable.credits.length, 0)
})

test('expired, unknown, malformed and oversized submissions are rejected meaningfully', async () => {
  const { handler, db, setNow, getNow } = harness()
  const started = await startChallenge(handler, db)
  setNow(getNow() + 20 * 60 * 1000 + 1)
  const expired = await handler(request('/api/assess/submit', { id: started.body.id, source: 'print(1)' }), actor)
  assert.equal(expired.status, 410)
  assert.match((await expired.json()).error, /expired/)

  for (const [body, status, pattern] of [
    [{ id: 'bad', source: '' }, 400, /valid assessment id/],
    [{ id: 'b'.repeat(32), source: 12 }, 400, /source must be a string/],
    [{ id: 'b'.repeat(32), source: '' }, 404, /not found/],
  ]) {
    const response = await handler(request('/api/assess/submit', body), actor)
    assert.equal(response.status, status)
    assert.match((await response.json()).error, pattern)
  }

  const large = await handler(
    request('/api/assess/submit', { id: 'b'.repeat(32), source: 'x'.repeat(64 * 1024 + 1) }),
    actor,
  )
  assert.equal(large.status, 413)
})

test('challenges are bound to their actor and superseded challenges cannot be replayed', async () => {
  const { handler, db } = harness()
  const first = await startChallenge(handler, db)
  const other = await handler(request('/api/assess/submit', { id: first.body.id, source: 'print(1)' }), 'b'.repeat(64))
  assert.equal(other.status, 404)

  const second = await handler(request('/api/assess/start', {}), actor)
  assert.equal(second.status, 200)
  assert.notEqual((await second.json()).id, first.body.id)
  const replay = await handler(request('/api/assess/submit', { id: first.body.id, source: 'print(1)' }), actor)
  assert.equal(replay.status, 404)
})

test('start and submit are rate limited per actor', async () => {
  const starts = harness()
  for (let index = 0; index < 6; index++) {
    assert.equal((await starts.handler(request('/api/assess/start', {}), actor)).status, 200)
  }
  const limitedStart = await starts.handler(request('/api/assess/start', {}), actor)
  assert.equal(limitedStart.status, 429)
  assert.ok((await limitedStart.json()).retryAfter > 0)
  assert.ok(Number(limitedStart.headers.get('retry-after')) > 0)

  const submits = harness()
  for (let index = 0; index < 12; index++) {
    const response = await submits.handler(
      request('/api/assess/submit', { id: 'c'.repeat(32), source: '' }),
      actor,
    )
    assert.equal(response.status, 404)
  }
  const limitedSubmit = await submits.handler(
    request('/api/assess/submit', { id: 'c'.repeat(32), source: '' }),
    actor,
  )
  assert.equal(limitedSubmit.status, 429)
})

test('practice run is authenticated, validated, rate limited, and returns runner output', async () => {
  const calls = []
  const { handler } = harness({
    run: async (args) => {
      calls.push(args)
      return { stdout: 'ok\n', stderr: 'warning\n', exitCode: 0 }
    },
  })
  const response = await handler(request('/api/run', { language: 'rust', source: 'fn main() {}' }), actor)
  assert.equal(response.status, 200)
  assert.deepEqual(await response.json(), { stdout: 'ok\n', stderr: 'warning\n', exitCode: 0 })
  assert.deepEqual(calls, [{ language: 'rust', source: 'fn main() {}', stdin: '' }])

  const unsupported = await handler(request('/api/run', { language: 'ruby', source: 'puts 1' }), actor)
  assert.equal(unsupported.status, 400)
  assert.match((await unsupported.json()).error, /python, javascript, typescript, rust, go, cpp, c/)
  assert.equal(calls.length, 1)

  for (let index = 0; index < 59; index++) {
    assert.equal((await handler(request('/api/run', { language: 'python', source: 'print(1)' }), actor)).status, 200)
  }
  const limited = await handler(request('/api/run', { language: 'python', source: 'print(1)' }), actor)
  assert.equal(limited.status, 429)
  assert.equal(calls.length, 60)
})

test('runner errors on practice run are isolated service errors, not local execution', async () => {
  const throwing = harness({
    run: async () => {
      throw new Error('offline')
    },
  })
  const failure = await throwing.handler(request('/api/run', { language: 'python', source: 'print(1)' }), actor)
  assert.equal(failure.status, 502)
  assert.match((await failure.json()).error, /Isolated runner unavailable/)

  const invalid = harness({ run: async () => ({ stdout: 1, stderr: '', exitCode: 0 }) })
  const malformed = await invalid.handler(request('/api/run', { language: 'python', source: 'print(1)' }), actor)
  assert.equal(malformed.status, 502)
  assert.match((await malformed.json()).error, /invalid or oversized/)
})

test('routes require the assessment paths, POST JSON, and a hex actor', async () => {
  const { handler } = harness()
  assert.equal(await handler(request('/api/other', {}), actor), null)
  assert.equal((await handler(request('/api/assess/status', {}), 'not-an-actor')).status, 401)
  assert.equal((await handler(request('/api/assess/status', {}, { method: 'GET' }), actor)).status, 405)

  const noType = new Request(origin + '/api/assess/status', { method: 'POST', body: '{}' })
  assert.equal((await handler(noType, actor)).status, 415)
  const badJson = await handler(request('/api/assess/status', {}, { rawBody: '{' }), actor)
  assert.equal(badJson.status, 400)
  const extra = await handler(request('/api/assess/start', { surprise: true }), actor)
  assert.equal(extra.status, 400)
  const arrayBody = await handler(request('/api/assess/status', {}, { rawBody: '[]' }), actor)
  assert.equal(arrayBody.status, 400)
})

test('credit recording failure is reported instead of claiming success', async () => {
  let cases = []
  const db = memoryDb()
  const random = deterministicRandom()
  const handler = createAssessmentHandler({
    db,
    verifyCredit: async () => {
      throw new Error('sync unavailable')
    },
    run: async ({ stdin }) => {
      const testCase = cases.find((item) => item.stdin === stdin)
      return { stdout: testCase.expected, stderr: '', exitCode: 0 }
    },
    randomInt: random.int,
    randomHex: random.hex,
  })
  const started = await startChallenge(handler, db)
  cases = started.cases
  const response = await handler(request('/api/assess/submit', { id: started.body.id, source: 'correct' }), actor)
  assert.equal(response.status, 502)
  assert.match((await response.json()).error, /verified credit could not be recorded/)
})
