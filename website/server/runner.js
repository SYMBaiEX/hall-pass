const languages = new Set(['python', 'javascript', 'typescript', 'rust', 'go', 'cpp', 'c'])
const sourceBytes = 64 * 1024
const stdinBytes = 16 * 1024
const outputBytes = 64 * 1024

function unavailable() {
  return new Error('Runner unavailable')
}

function endpointFrom(value) {
  if (!value) throw unavailable()
  let base
  try {
    base = new URL(value)
  } catch {
    throw unavailable()
  }
  if (!['http:', 'https:'].includes(base.protocol) || base.username || base.password) throw unavailable()
  return new URL('/run', base)
}

async function readJsonLimited(response, limit = 1024 * 1024) {
  if (!response.body) throw unavailable()
  const reader = response.body.getReader()
  const chunks = []
  let size = 0
  for (;;) {
    const { done, value } = await reader.read()
    if (done) break
    size += value.byteLength
    if (size > limit) {
      await reader.cancel().catch(() => {})
      throw unavailable()
    }
    chunks.push(value)
  }
  const bytes = new Uint8Array(size)
  let offset = 0
  for (const chunk of chunks) {
    bytes.set(chunk, offset)
    offset += chunk.byteLength
  }
  return JSON.parse(new TextDecoder().decode(bytes))
}

function validateInput({ language, source, stdin = '' }) {
  if (!languages.has(language) || typeof source !== 'string' || Buffer.byteLength(source, 'utf8') > sourceBytes)
    throw new Error('Invalid run request')
  if (typeof stdin !== 'string' || Buffer.byteLength(stdin, 'utf8') > stdinBytes)
    throw new Error('Invalid run request')
  return { language, source, stdin }
}

export async function run(request) {
  const input = validateInput(request || {})
  const token = process.env.HP_RUNNER_TOKEN
  if (!token || Buffer.byteLength(token, 'utf8') < 32) throw unavailable()
  const endpoint = endpointFrom(process.env.HP_RUNNER_URL)
  const timeoutMs = Math.min(30_000, Math.max(1_000, Number(process.env.HP_RUNNER_CLIENT_TIMEOUT_MS) || 25_000))
  const controller = new AbortController()
  const timer = setTimeout(() => controller.abort(), timeoutMs)
  let response
  try {
    response = await fetch(endpoint, {
      method: 'POST',
      headers: {
        accept: 'application/json',
        authorization: `Bearer ${token}`,
        'content-type': 'application/json',
      },
      body: JSON.stringify(input),
      signal: controller.signal,
    })
  } catch {
    clearTimeout(timer)
    throw unavailable()
  }
  if (response.status !== 200) {
    clearTimeout(timer)
    throw unavailable()
  }
  let result
  try {
    result = await readJsonLimited(response)
  } catch {
    clearTimeout(timer)
    throw unavailable()
  }
  clearTimeout(timer)
  if (
    !result ||
    typeof result.stdout !== 'string' ||
    typeof result.stderr !== 'string' ||
    Buffer.byteLength(result.stdout, 'utf8') > outputBytes + 128 ||
    Buffer.byteLength(result.stderr, 'utf8') > outputBytes + 128 ||
    !Number.isInteger(result.exitCode) ||
    result.exitCode < 0 ||
    result.exitCode > 255
  )
    throw unavailable()
  return { stdout: result.stdout, stderr: result.stderr, exitCode: result.exitCode }
}
