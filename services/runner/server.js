import http from 'node:http'
import https from 'node:https'
import { timingSafeEqual } from 'node:crypto'
import { readFile } from 'node:fs/promises'
import { pathToFileURL } from 'node:url'
import {
  defaultLimits,
  executeInSandbox,
  languages,
  loadRunnerAssets,
  probeRuntime,
} from './sandbox.js'

const languageSet = new Set(languages)

class HttpError extends Error {
  constructor(status, message) {
    super(message)
    this.status = status
  }
}

function positiveInteger(value, fallback, min, max) {
  const parsed = Number.parseInt(value ?? '', 10)
  if (!Number.isInteger(parsed)) return fallback
  return Math.min(max, Math.max(min, parsed))
}

function send(res, status, body) {
  const payload = JSON.stringify(body)
  res.writeHead(status, {
    'content-type': 'application/json; charset=utf-8',
    'content-length': Buffer.byteLength(payload),
    'cache-control': 'private, no-store',
    'x-content-type-options': 'nosniff',
  })
  res.end(payload)
}

function authorized(header, token) {
  const match = typeof header === 'string' ? /^Bearer ([^ ]+)$/.exec(header) : null
  if (!match) return false
  const presented = Buffer.from(match[1], 'utf8')
  const expected = Buffer.from(token, 'utf8')
  return presented.length === expected.length && timingSafeEqual(presented, expected)
}

async function readBody(req, maxBytes) {
  const declared = Number(req.headers['content-length'])
  if (Number.isFinite(declared) && declared > maxBytes) throw new HttpError(413, 'request too large')
  const chunks = []
  let size = 0
  for await (const chunk of req) {
    size += chunk.length
    if (size > maxBytes) throw new HttpError(413, 'request too large')
    chunks.push(chunk)
  }
  return Buffer.concat(chunks).toString('utf8')
}

function validateRunBody(text, limits) {
  let data
  try {
    data = JSON.parse(text)
  } catch {
    throw new HttpError(400, 'invalid json')
  }
  if (!data || typeof data !== 'object' || Array.isArray(data)) throw new HttpError(400, 'invalid run request')
  if (!languageSet.has(data.language)) throw new HttpError(400, 'unsupported language')
  if (typeof data.source !== 'string' || Buffer.byteLength(data.source, 'utf8') > limits.sourceBytes)
    throw new HttpError(400, 'invalid source')
  if (data.stdin !== undefined && typeof data.stdin !== 'string') throw new HttpError(400, 'invalid stdin')
  const stdin = data.stdin || ''
  if (Buffer.byteLength(stdin, 'utf8') > limits.stdinBytes) throw new HttpError(400, 'invalid stdin')
  return { language: data.language, source: data.source, stdin }
}

function validResult(result, limits) {
  const outputLimit = limits.outputBytes + 128
  return (
    result &&
    typeof result.stdout === 'string' &&
    typeof result.stderr === 'string' &&
    Buffer.byteLength(result.stdout, 'utf8') <= outputLimit &&
    Buffer.byteLength(result.stderr, 'utf8') <= outputLimit &&
    Number.isInteger(result.exitCode) &&
    result.exitCode >= 0 &&
    result.exitCode <= 255
  )
}

export function createRunnerServer(options = {}) {
  const token = options.token ?? process.env.HP_RUNNER_TOKEN
  if (!token || Buffer.byteLength(token, 'utf8') < 32)
    throw new Error('HP_RUNNER_TOKEN must be at least 32 bytes')

  const execute = options.execute || executeInSandbox
  const loadAssets = options.loadAssets || (() => loadRunnerAssets())
  const limits = Object.freeze({ ...defaultLimits, ...(options.limits || {}) })
  const maxBodyBytes = positiveInteger(options.maxBodyBytes ?? process.env.HP_RUNNER_BODY_BYTES, 512 * 1024, 1024, 1024 * 1024)
  const maxConcurrency = positiveInteger(
    options.maxConcurrency ?? process.env.HP_RUNNER_MAX_CONCURRENCY,
    4,
    1,
    32,
  )
  const ratePerMinute = positiveInteger(
    options.ratePerMinute ?? process.env.HP_RUNNER_RATE_PER_MINUTE,
    120,
    1,
    10_000,
  )
  let assetsPromise = null
  let active = 0
  const buckets = new Map()

  async function assets() {
    if (!assetsPromise) assetsPromise = Promise.resolve().then(loadAssets)
    try {
      return await assetsPromise
    } catch (error) {
      assetsPromise = null
      throw error
    }
  }

  function rateLimited(ip) {
    const now = Date.now()
    if (buckets.size >= 1024) buckets.clear()
    let bucket = buckets.get(ip)
    if (!bucket || now - bucket.start >= 60_000) bucket = { start: now, count: 0 }
    bucket.count += 1
    buckets.set(ip, bucket)
    return bucket.count > ratePerMinute
  }

  async function handle(req, res) {
    const url = new URL(req.url || '/', 'http://runner.invalid')
    if (req.method === 'GET' && url.pathname === '/healthz') return send(res, 200, { ok: true })
    if (!authorized(req.headers.authorization, token)) return send(res, 401, { error: 'unauthorized' })

    if (req.method === 'GET' && url.pathname === '/readyz') {
      const loaded = await assets()
      await probeRuntime(loaded.runtime)
      return send(res, 200, { ok: true })
    }
    if (url.pathname !== '/run') return send(res, 404, { error: 'not found' })
    if (req.method !== 'POST') return send(res, 405, { error: 'method not allowed' })
    if (rateLimited(req.socket.remoteAddress || 'unknown')) return send(res, 429, { error: 'rate limited' })
    if (req.headers['content-type']?.split(';', 1)[0].trim().toLowerCase() !== 'application/json')
      return send(res, 415, { error: 'unsupported media type' })
    if (active >= maxConcurrency) return send(res, 429, { error: 'runner busy' })

    active += 1
    try {
      const input = validateRunBody(await readBody(req, maxBodyBytes), limits)
      const loaded = await assets()
      const result = await execute(input, loaded, limits)
      if (!validResult(result, limits)) throw new HttpError(502, 'invalid runner result')
      return send(res, 200, {
        stdout: result.stdout,
        stderr: result.stderr,
        exitCode: result.exitCode,
      })
    } finally {
      active -= 1
    }
  }

  const handler = (req, res) => {
    handle(req, res).catch((error) => {
      if (!res.headersSent) {
        const status = Number.isInteger(error.status) ? error.status : 503
        send(res, status, { error: status < 500 ? error.message : 'runner unavailable' })
      } else res.end()
      if (!error.status || error.status >= 500) console.error('runner request failed:', error.message)
    })
  }
  const server = options.tls ? https.createServer(options.tls, handler) : http.createServer(handler)
  server.headersTimeout = 5_000
  server.requestTimeout = 20_000
  server.maxConnections = 128
  return server
}

export async function startRunnerServer(env = process.env) {
  const host = env.HP_RUNNER_HOST || '127.0.0.1'
  const port = positiveInteger(env.HP_RUNNER_PORT, 7410, 1, 65535)
  const keyPath = env.HP_RUNNER_TLS_KEY
  const certPath = env.HP_RUNNER_TLS_CERT
  if ((keyPath && !certPath) || (!keyPath && certPath))
    throw new Error('HP_RUNNER_TLS_KEY and HP_RUNNER_TLS_CERT must be set together')
  const tls = keyPath ? { key: await readFile(keyPath), cert: await readFile(certPath) } : null
  const server = createRunnerServer({ tls })
  await new Promise((resolve, reject) => {
    server.once('error', reject)
    server.listen(port, host, resolve)
  })
  return server
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const server = await startRunnerServer()
  const address = server.address()
  console.log(`runner listening on ${address.address}:${address.port}`)
}
