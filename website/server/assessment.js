import { randomBytes, randomInt } from 'node:crypto'

const PATHS = new Set(['/api/assess/start', '/api/assess/submit', '/api/assess/status', '/api/run'])
const LANGUAGES = new Set(['python', 'javascript', 'typescript', 'rust', 'go', 'cpp', 'c'])
const SOURCE_LIMIT = 64 * 1024
const BODY_LIMIT = 72 * 1024
const SMALL_BODY_LIMIT = 4 * 1024
const RUN_OUTPUT_LIMIT = 256 * 1024
const CHALLENGE_TTL = 20 * 60 * 1000
const ASSESSMENT_NAME = 'python-core'
const CREDIT_KEY = 'assessment:python-core'
const CREDIT_EXERCISE = { exerciseId: 'assessment:python-core', revision: 'python-core-v1' }
const RATE_LIMITS = {
  start: { limit: 6, windowMs: 60 * 60 * 1000, noun: 'assessment starts' },
  submit: { limit: 12, windowMs: 60 * 60 * 1000, noun: 'assessment submissions' },
  run: { limit: 60, windowMs: 60 * 60 * 1000, noun: 'code runs' },
}

class HttpError extends Error {
  constructor(status, message) {
    super(message)
    this.status = status
  }
}

function json(status, body, headers = {}) {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      'content-type': 'application/json; charset=utf-8',
      'cache-control': 'no-store',
      'x-content-type-options': 'nosniff',
      ...headers,
    },
  })
}

function pathOf(req) {
  try {
    return new URL(req.url).pathname
  } catch {
    return ''
  }
}

function keyFor(actor) {
  return 'assessment:' + actor
}

function validActor(actor) {
  return typeof actor === 'string' && /^[a-f0-9]{64}$/.test(actor)
}

function byteLength(text) {
  return Buffer.byteLength(text, 'utf8')
}

async function readText(req, limit) {
  if (!req.body) return ''
  const reader = req.body.getReader()
  const chunks = []
  let size = 0
  for (;;) {
    const { done, value } = await reader.read()
    if (done) break
    size += value.byteLength
    if (size > limit) {
      await reader.cancel().catch(() => {})
      throw new HttpError(413, 'JSON body is too large')
    }
    chunks.push(value)
  }
  const bytes = new Uint8Array(size)
  let offset = 0
  for (const chunk of chunks) {
    bytes.set(chunk, offset)
    offset += chunk.byteLength
  }
  return new TextDecoder().decode(bytes)
}

async function readJson(req, limit) {
  const type = (req.headers.get('content-type') || '').split(';')[0].trim().toLowerCase()
  if (type !== 'application/json') throw new HttpError(415, 'Content-Type must be application/json')
  const length = Number(req.headers.get('content-length'))
  if (Number.isFinite(length) && length > limit) throw new HttpError(413, 'JSON body is too large')
  const text = await readText(req, limit)
  let body
  try {
    body = text ? JSON.parse(text) : {}
  } catch {
    throw new HttpError(400, 'Invalid JSON body')
  }
  if (!body || typeof body !== 'object' || Array.isArray(body)) throw new HttpError(400, 'JSON object body required')
  return body
}

function exactFields(body, fields) {
  const keys = Object.keys(body)
  if (keys.length !== fields.length || fields.some((field) => !Object.hasOwn(body, field))) {
    throw new HttpError(400, fields.length ? 'Expected JSON fields: ' + fields.join(', ') : 'Expected an empty JSON object')
  }
}

function emptyState() {
  return { version: 1, verified: null, current: null, rates: { start: [], submit: [], run: [] } }
}

function copyJson(value) {
  return JSON.parse(JSON.stringify(value))
}

function normalizeState(value) {
  const state = emptyState()
  if (!value || typeof value !== 'object' || Array.isArray(value)) return state
  if (value.verified && typeof value.verified === 'object' && !Array.isArray(value.verified)) {
    state.verified = copyJson(value.verified)
  }
  if (value.current && typeof value.current === 'object' && !Array.isArray(value.current)) {
    state.current = copyJson(value.current)
  }
  if (value.rates && typeof value.rates === 'object' && !Array.isArray(value.rates)) {
    for (const action of Object.keys(RATE_LIMITS)) {
      const times = value.rates[action]
      if (Array.isArray(times)) state.rates[action] = times.filter((time) => Number.isFinite(time)).slice(-RATE_LIMITS[action].limit)
    }
  }
  return state
}

function consumeRate(state, action, now) {
  const rule = RATE_LIMITS[action]
  const times = (state.rates[action] || []).filter((time) => time > now || now - time < rule.windowMs)
  state.rates[action] = times
  if (times.length >= rule.limit) return Math.max(1, Math.ceil((times[0] + rule.windowMs - now) / 1000))
  times.push(now)
  return 0
}

function rateOutcome(action, retryAfter) {
  return {
    status: 429,
    body: { error: `Too many ${RATE_LIMITS[action].noun}. Try again later.`, retryAfter },
    headers: { 'retry-after': String(retryAfter) },
  }
}

function outcomeResponse(outcome) {
  return json(outcome.status, outcome.body, outcome.headers)
}

function ints(rand, count, min, max) {
  return Array.from({ length: count }, () => rand(min, max))
}

function lines(values) {
  return values.join('\n') + '\n'
}

function formatCents(cents) {
  return String(Math.floor(cents / 100)) + '.' + String(cents % 100).padStart(2, '0')
}

function makeCase(stdin, expected) {
  return { stdin, expected }
}

function shuffled(values, rand) {
  const copy = [...values]
  for (let index = copy.length - 1; index > 0; index--) {
    const other = rand(0, index)
    const hold = copy[index]
    copy[index] = copy[other]
    copy[other] = hold
  }
  return copy
}

function distribute(total, count) {
  const base = Math.floor(total / count)
  const values = Array.from({ length: count }, () => base)
  values[count - 1] += total - base * count
  return values
}

const templates = [
  {
    name: 'filter-total',
    build(rand) {
      const threshold = rand(10, 60)
      const bonus = rand(2, 9)
      const makeValuesCase = (values) => {
        const chosen = values.filter((value) => value > threshold)
        const total = chosen.reduce((sum, value) => sum + value + bonus, 0)
        return makeCase(lines([values.length, ...values]), `${chosen.length} ${total}\n`)
      }
      const count = rand(4, 7)
      const mixed = shuffled([threshold, rand(threshold + 1, 90), rand(-20, threshold), ...ints(rand, 2, -20, 90)], rand)
      const cases = [
        makeValuesCase(shuffled(ints(rand, count, -20, threshold), rand)),
        makeValuesCase(shuffled(ints(rand, count, threshold + 1, 90), rand)),
        makeValuesCase(mixed),
        makeValuesCase(ints(rand, count, -20, 90)),
        makeValuesCase(ints(rand, count + 1, -20, 90)),
      ]
      return {
        prompt: `Read a count n followed by n integers. Consider only values strictly greater than ${threshold}. Print two space-separated integers: how many values qualify, and the sum of each qualifying value after adding ${bonus} to it. If no values qualify, print 0 0.`,
        starter: 'import sys\n\ndef main():\n    data = sys.stdin.read().split()\n    # TODO: parse the values and print the two required integers.\n\nif __name__ == "__main__":\n    main()\n',
        cases,
      }
    },
  },
  {
    name: 'discount-total',
    build(rand) {
      const percent = rand(5, 30)
      const threshold = rand(20, 80) * 100
      const makeTotalCase = (total, count) => {
        const prices = shuffled(distribute(total, count), rand)
        const discount = total >= threshold ? Math.floor((total * percent) / 100) : 0
        return makeCase(lines([count, ...prices]), formatCents(total - discount) + '\n')
      }
      const cases = [
        makeTotalCase(threshold - rand(1, 500), rand(3, 7)),
        makeTotalCase(threshold, rand(3, 7)),
        makeTotalCase(threshold + rand(1, 500), rand(3, 7)),
        makeTotalCase(rand(500, 10_000), rand(3, 7)),
        makeTotalCase(rand(500, 10_000), rand(3, 7)),
      ]
      return {
        prompt: `Read a count n followed by n item prices in cents. If the subtotal is at least ${formatCents(threshold)} dollars, subtract ${percent}% rounded down to a whole cent. Print the final total in dollars with exactly two decimal places and no currency symbol.`,
        starter: 'import sys\n\ndef main():\n    data = sys.stdin.read().split()\n    # TODO: calculate the total and print it with two decimal places.\n\nif __name__ == "__main__":\n    main()\n',
        cases,
      }
    },
  },
  {
    name: 'curve-scores',
    build(rand) {
      const bonus = rand(3, 12)
      const cap = rand(85, 100)
      const makeScoresCase = (scores) => {
        const curved = scores.map((score) => Math.min(cap, score + bonus))
        return makeCase(lines([scores.length, ...scores]), lines(curved))
      }
      const boundary = cap - bonus
      const cases = [
        makeScoresCase(shuffled([0, boundary, Math.min(boundary + 1, 100), cap], rand)),
        makeScoresCase(shuffled([100, cap, boundary, rand(0, boundary)], rand)),
        makeScoresCase(ints(rand, 5, 0, 100)),
        makeScoresCase(ints(rand, 6, 0, 100)),
        makeScoresCase(ints(rand, 7, 0, 100)),
      ]
      return {
        prompt: `Read a count n followed by n integer scores. Add ${bonus} points to every score, but do not let any score exceed ${cap}. Print each adjusted score on its own line in the original order.`,
        starter: 'import sys\n\ndef main():\n    data = sys.stdin.read().split()\n    # TODO: adjust every score and print one result per line.\n\nif __name__ == "__main__":\n    main()\n',
        cases,
      }
    },
  },
]

function makeChallenge(now, rand, randomHex) {
  const index = rand(0, templates.length - 1)
  const template = templates[index]
  const built = template.build(rand)
  return {
    id: randomHex(),
    template: template.name,
    createdAt: now,
    expiresAt: now + CHALLENGE_TTL,
    usedAt: null,
    prompt: built.prompt,
    starter: built.starter,
    cases: built.cases,
  }
}

function publicChallenge(challenge) {
  return { id: challenge.id, prompt: challenge.prompt, language: 'python', starter: challenge.starter }
}

function scrubChallenge(challenge, usedAt) {
  return {
    id: challenge.id,
    template: challenge.template,
    createdAt: challenge.createdAt,
    expiresAt: challenge.expiresAt,
    usedAt,
  }
}

function normalOutput(value) {
  return value.replace(/\r\n?/g, '\n').replace(/\s+$/, '')
}

function sameOutput(actual, expected) {
  return byteLength(actual) <= 1024 * 1024 && normalOutput(actual) === normalOutput(expected)
}

async function grade(challenge, source, run) {
  for (let index = 0; index < challenge.cases.length; index++) {
    const testCase = challenge.cases[index]
    let result
    try {
      result = await run({ language: 'python', source, stdin: testCase.stdin })
    } catch {
      return { passed: false, feedback: 'The isolated runner is unavailable, so this attempt could not be verified.' }
    }
    if (!result || typeof result.stdout !== 'string' || typeof result.stderr !== 'string' || !Number.isInteger(result.exitCode) || result.exitCode < 0 || result.exitCode > 255) {
      return { passed: false, feedback: 'The isolated runner returned an invalid result, so this attempt could not be verified.' }
    }
    if (result.exitCode !== 0) {
      return { passed: false, feedback: `Case ${index + 1} exited with code ${result.exitCode}. Fix the runtime error and try a new assessment.` }
    }
    if (!sameOutput(result.stdout, testCase.expected)) {
      return { passed: false, feedback: `Case ${index + 1} produced different output. Check the calculation and exact output format.` }
    }
  }
  return { passed: true, feedback: 'Passed all hidden test cases. Verified credit recorded.' }
}

function validRunResult(result) {
  return (
    result &&
    typeof result.stdout === 'string' &&
    typeof result.stderr === 'string' &&
    Number.isInteger(result.exitCode) &&
    result.exitCode >= 0 &&
    result.exitCode <= 255 &&
    byteLength(result.stdout) <= RUN_OUTPUT_LIMIT &&
    byteLength(result.stderr) <= RUN_OUTPUT_LIMIT
  )
}

export function createAssessmentHandler({ db, verifyCredit, run, now = () => Date.now(), randomInt: rand, randomHex } = {}) {
  if (!db || typeof db.get !== 'function' || typeof db.update !== 'function') throw new TypeError('db with get and update is required')
  if (typeof verifyCredit !== 'function') throw new TypeError('verifyCredit is required')
  if (typeof run !== 'function') throw new TypeError('run is required')
  const randInt = rand || ((min, max) => randomInt(min, max + 1))
  const hex = randomHex || (() => randomBytes(16).toString('hex'))

  async function start(req, actor) {
    const body = await readJson(req, SMALL_BODY_LIMIT)
    exactFields(body, [])
    const at = now()
    let outcome
    await db.update(keyFor(actor), (previous) => {
      const state = normalizeState(previous)
      if (state.verified) {
        outcome = { status: 409, body: { error: 'Assessment is already verified for this account.' }, headers: {} }
        return state
      }
      const retryAfter = consumeRate(state, 'start', at)
      if (retryAfter) {
        outcome = rateOutcome('start', retryAfter)
      } else {
        const challenge = makeChallenge(at, randInt, hex)
        state.current = challenge
        outcome = { status: 200, body: publicChallenge(challenge), headers: {} }
      }
      return state
    })
    return outcomeResponse(outcome)
  }

  async function submit(req, actor) {
    const body = await readJson(req, BODY_LIMIT)
    exactFields(body, ['id', 'source'])
    if (typeof body.id !== 'string' || !/^[a-f0-9]{32,64}$/i.test(body.id)) throw new HttpError(400, 'A valid assessment id is required')
    if (typeof body.source !== 'string') throw new HttpError(400, 'source must be a string')
    if (byteLength(body.source) > SOURCE_LIMIT) throw new HttpError(413, 'source must be at most 64 KiB')

    const at = now()
    let outcome
    let claimed = null
    await db.update(keyFor(actor), (previous) => {
      const state = normalizeState(previous)
      const retryAfter = consumeRate(state, 'submit', at)
      if (retryAfter) {
        outcome = rateOutcome('submit', retryAfter)
        return state
      }
      const challenge = state.current
      if (!challenge || challenge.id !== body.id) {
        outcome = { status: 404, body: { error: 'Assessment challenge not found. Start a new assessment.' }, headers: {} }
      } else if (challenge.usedAt) {
        outcome = { status: 409, body: { error: 'Assessment challenge has already been used.' }, headers: {} }
      } else if (state.verified) {
        outcome = { status: 409, body: { error: 'Assessment is already verified for this account.' }, headers: {} }
      } else if (!Number.isFinite(challenge.expiresAt) || challenge.expiresAt <= at || !Array.isArray(challenge.cases) || !challenge.cases.length) {
        outcome = { status: 410, body: { error: 'Assessment challenge has expired. Start a new assessment.' }, headers: {} }
      } else {
        claimed = copyJson(challenge)
        state.current = scrubChallenge(challenge, at)
        outcome = null
      }
      return state
    })
    if (outcome) return outcomeResponse(outcome)
    if (!claimed) return json(500, { error: 'Assessment challenge could not be claimed' })

    const result = await grade(claimed, body.source, run)
    if (!result.passed) return json(200, { passed: false, feedback: result.feedback })

    const passedAt = now()
    const credit = { ...CREDIT_EXERCISE }
    try {
      await verifyCredit(actor, CREDIT_KEY, credit)
    } catch {
      return json(502, { error: 'Assessment passed, but verified credit could not be recorded' })
    }
    try {
      await db.update(keyFor(actor), (previous) => {
        const state = normalizeState(previous)
        state.verified = { assessment: ASSESSMENT_NAME, key: CREDIT_KEY, challengeId: claimed.id, at: passedAt }
        return state
      })
    } catch {
      return json(502, { error: 'Assessment passed, but verification state could not be recorded' })
    }
    return json(200, { passed: true, feedback: result.feedback })
  }

  async function status(req, actor) {
    const body = await readJson(req, SMALL_BODY_LIMIT)
    exactFields(body, [])
    const stored = await db.get(keyFor(actor))
    const state = normalizeState(stored ? stored.value : null)
    return json(200, { verified: Boolean(state.verified) })
  }

  async function practiceRun(req, actor) {
    const body = await readJson(req, BODY_LIMIT)
    exactFields(body, ['language', 'source'])
    if (typeof body.language !== 'string' || !LANGUAGES.has(body.language)) {
      throw new HttpError(400, 'language must be one of: ' + Array.from(LANGUAGES).join(', '))
    }
    if (typeof body.source !== 'string') throw new HttpError(400, 'source must be a string')
    if (byteLength(body.source) > SOURCE_LIMIT) throw new HttpError(413, 'source must be at most 64 KiB')

    const at = now()
    let outcome
    await db.update(keyFor(actor), (previous) => {
      const state = normalizeState(previous)
      const retryAfter = consumeRate(state, 'run', at)
      outcome = retryAfter ? rateOutcome('run', retryAfter) : null
      return state
    })
    if (outcome) return outcomeResponse(outcome)

    let result
    try {
      result = await run({ language: body.language, source: body.source, stdin: '' })
    } catch {
      return json(502, { error: 'Isolated runner unavailable' })
    }
    if (!validRunResult(result)) return json(502, { error: 'Isolated runner returned an invalid or oversized result' })
    return json(200, { stdout: result.stdout, stderr: result.stderr, exitCode: result.exitCode })
  }

  return async function assessmentHandler(req, actor) {
    const path = pathOf(req)
    if (!PATHS.has(path)) return null
    if (!validActor(actor)) return json(401, { error: 'Sign in required' })
    if (req.method !== 'POST') return json(405, { error: 'POST required' }, { allow: 'POST' })
    try {
      if (path === '/api/assess/start') return await start(req, actor)
      if (path === '/api/assess/submit') return await submit(req, actor)
      if (path === '/api/assess/status') return await status(req, actor)
      return await practiceRun(req, actor)
    } catch (error) {
      if (error instanceof HttpError) return json(error.status, { error: error.message })
      return json(503, { error: 'Assessment service unavailable' })
    }
  }
}

export async function assessment(req, actor) {
  if (!PATHS.has(pathOf(req))) return null
  let handler
  try {
    const [{ get, update }, { verifyCredit }, { run }] = await Promise.all([
      import('./db.js'),
      import('./sync.js'),
      import('./runner.js'),
    ])
    handler = createAssessmentHandler({ db: { get, update }, verifyCredit, run })
  } catch {
    return json(503, { error: 'Assessment service is not configured' })
  }
  return handler(req, actor)
}
