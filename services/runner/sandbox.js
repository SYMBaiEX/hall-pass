import { spawn } from 'node:child_process'
import { createHash, randomBytes, timingSafeEqual } from 'node:crypto'
import { readFile } from 'node:fs/promises'
import { fileURLToPath } from 'node:url'
import { join } from 'node:path'

export const languages = Object.freeze(['python', 'javascript', 'typescript', 'rust', 'go', 'cpp', 'c'])
export const defaultLimits = Object.freeze({
  timeoutMs: 12_000,
  outputBytes: 64 * 1024,
  sourceBytes: 64 * 1024,
  stdinBytes: 16 * 1024,
})

const digestPattern = /^sha256:[0-9a-f]{64}$/
const imagePattern = /^[a-z0-9][a-z0-9./-]*:[a-z0-9][a-z0-9._-]*$/i

export class RunnerConfigError extends Error {
  constructor(message) {
    super(message)
    this.name = 'RunnerConfigError'
  }
}

export function runnerRoot() {
  return fileURLToPath(new URL('.', import.meta.url))
}

export function sha256(value) {
  return createHash('sha256').update(value).digest('hex')
}

export function frameInput({ source, stdin = '' }) {
  const encode = (value) => {
    const encoded = Buffer.from(value, 'utf8').toString('base64')
    const lines = []
    for (let index = 0; index < encoded.length; index += 76) lines.push(encoded.slice(index, index + 76))
    return String(encoded.length) + '\n' + lines.join('\n') + (lines.length ? '\n' : '')
  }
  return 'HP_RUNNER_V1\n' + encode(source) + encode(stdin)
}

function repositoryOf(reference) {
  const colon = reference.lastIndexOf(':')
  const slash = reference.lastIndexOf('/')
  return colon > slash ? reference.slice(0, colon) : reference
}

async function readJson(file, label) {
  let text
  try {
    text = await readFile(file, 'utf8')
  } catch {
    throw new RunnerConfigError(`Missing or invalid ${label}`)
  }
  try {
    return JSON.parse(text)
  } catch {
    throw new RunnerConfigError(`Missing or invalid ${label}`)
  }
}

function validateShape(lock, provisioned) {
  if (lock?.version !== 1 || lock.script?.path !== 'container/run.sh')
    throw new RunnerConfigError('Unsupported runner image lock')
  if (provisioned?.version !== 1 || !['docker', 'podman'].includes(provisioned.runtime))
    throw new RunnerConfigError('Runner images have not been provisioned')
  if (!digestPattern.test(provisioned.scriptSha256 || ''))
    throw new RunnerConfigError('Runner script is not pinned')
  const configured = Object.keys(lock.languages || {}).sort()
  if (configured.length !== languages.length || configured.some((name) => !languages.includes(name)))
    throw new RunnerConfigError('Runner language lock is incomplete')
  for (const language of languages) {
    const reference = lock.languages[language]?.image
    const pinned = provisioned.images?.[language]
    if (!imagePattern.test(reference || '') || reference.includes('@'))
      throw new RunnerConfigError(`Invalid image reference for ${language}`)
    if (pinned?.reference !== reference || !digestPattern.test(pinned.digest || ''))
      throw new RunnerConfigError(`Image for ${language} is not provisioned by digest`)
  }
}

export async function loadRunnerAssets(root = runnerRoot()) {
  const [lock, provisioned] = await Promise.all([
    readJson(join(root, 'images.lock.json'), 'image lock'),
    readJson(join(root, 'provisioned.lock.json'), 'provisioned image lock'),
  ])
  validateShape(lock, provisioned)
  const script = await readFile(join(root, lock.script.path), 'utf8').catch(() => {
    throw new RunnerConfigError('Missing runner container script')
  })
  const actual = 'sha256:' + sha256(script)
  const expected = provisioned.scriptSha256
  const same = Buffer.byteLength(actual) === Buffer.byteLength(expected)
  if (!same || !timingSafeEqual(Buffer.from(actual), Buffer.from(expected)))
    throw new RunnerConfigError('Runner container script does not match its provisioned pin')
  const images = {}
  for (const language of languages) {
    const { image: reference } = lock.languages[language]
    images[language] = {
      image: `${repositoryOf(reference)}@${provisioned.images[language].digest}`,
      reference,
    }
  }
  return Object.freeze({
    runtime: provisioned.runtime,
    script,
    languages: Object.freeze(images),
  })
}

function captureOutput(stream, output, limit, onOverflow) {
  stream.on('data', (chunk) => {
    const remaining = limit - output.bytes
    if (remaining > 0) {
      const part = chunk.subarray(0, remaining)
      output.chunks.push(part)
      output.bytes += part.length
    }
    if (chunk.length > remaining) onOverflow()
  })
}

function cleanupCommand(runtime, args) {
  return new Promise((resolve) => {
    let child
    try {
      child = spawn(runtime, args, { stdio: 'ignore', windowsHide: true })
    } catch {
      resolve(1)
      return
    }
    const timer = setTimeout(() => child.kill('SIGKILL'), 1_500)
    timer.unref()
    const finish = (code) => {
      clearTimeout(timer)
      resolve(typeof code === 'number' ? code : 1)
    }
    child.once('error', () => finish(1))
    child.once('close', finish)
  })
}

async function cleanupRuntime(runtime, name) {
  const deadline = Date.now() + 4_000
  do {
    if ((await cleanupCommand(runtime, ['kill', name])) === 0) return
    if ((await cleanupCommand(runtime, ['rm', '-f', name])) === 0) return
    await new Promise((resolve) => setTimeout(resolve, 100))
  } while (Date.now() < deadline)
}

function runtimeFailure(stderr, code) {
  if (![125, 126, 127].includes(code)) return false
  return (
    code !== 127 ||
    /(^|\n)(docker:|podman:|error:|time=.*level=(error|fatal))/i.test(stderr) ||
    /no such image|executable file not found|container create failed/i.test(stderr)
  )
}

export function runRuntime(runtime, args, input, { timeoutMs, outputBytes, cleanupName }) {
  return new Promise((resolve, reject) => {
    const child = spawn(runtime, args, { stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true })
    const stdout = { chunks: [], bytes: 0 }
    const stderr = { chunks: [], bytes: 0 }
    let closed = false
    let timedOut = false
    let overflowed = false
    let cleanup = null

    const terminate = () => {
      if (!cleanup) cleanup = cleanupRuntime(runtime, cleanupName)
      try {
        child.kill('SIGKILL')
      } catch {}
    }
    const timer = setTimeout(() => {
      timedOut = true
      terminate()
    }, timeoutMs)
    timer.unref()

    captureOutput(child.stdout, stdout, outputBytes, () => {
      overflowed = true
      terminate()
    })
    captureOutput(child.stderr, stderr, outputBytes, () => {
      overflowed = true
      terminate()
    })
    child.stdin.once('error', () => {})
    child.stdin.end(input)

    child.once('error', (error) => {
      if (closed) return
      closed = true
      clearTimeout(timer)
      reject(error)
    })
    child.once('close', async (code) => {
      if (closed) return
      closed = true
      clearTimeout(timer)
      if (cleanup) await cleanup
      let out = Buffer.concat(stdout.chunks).toString('utf8')
      let err = Buffer.concat(stderr.chunks).toString('utf8')
      let exitCode = typeof code === 'number' ? code : 1
      if (timedOut) {
        exitCode = 124
        err += `${err.endsWith('\n') || !err ? '' : '\n'}execution timed out\n`
      } else if (overflowed) {
        exitCode = 125
        err += `${err.endsWith('\n') || !err ? '' : '\n'}output limit exceeded\n`
      } else if (runtimeFailure(err, exitCode)) {
        reject(new Error('Container runtime rejected the isolated execution'))
        return
      }
      resolve({ stdout: out, stderr: err, exitCode })
    })
  })
}

export function containerArgs(image, script, language, name) {
  return [
    'run',
    '--rm',
    '--interactive',
    '--name',
    name,
    '--pull=never',
    '--network=none',
    '--read-only',
    '--user',
    '65534:65534',
    '--cap-drop=ALL',
    '--security-opt=no-new-privileges',
    '--pids-limit=64',
    '--memory=256m',
    '--memory-swap=256m',
    '--cpus=1',
    '--ulimit',
    'nofile=64:64',
    '--ulimit',
    'core=0:0',
    '--tmpfs',
    '/tmp:rw,nosuid,nodev,noexec,size=96m,mode=1777',
    '--tmpfs',
    '/work:rw,nosuid,nodev,exec,size=160m,mode=1777',
    '--env',
    'HOME=/work',
    '--env',
    'TMPDIR=/tmp',
    '--env',
    'GOCACHE=/work/.gocache',
    '--env',
    'GOPATH=/work/.gopath',
    '--env',
    'CGO_ENABLED=0',
    '--env',
    'CARGO_HOME=/work/.cargo',
    '--env',
    'RUSTUP_HOME=/usr/local/rustup',
    '--stop-timeout=1',
    '--entrypoint=/bin/sh',
    image,
    '-c',
    script,
    'runner',
    language,
  ]
}

export async function executeInSandbox({ language, source, stdin = '' }, assets, limits = defaultLimits) {
  const spec = assets?.languages?.[language]
  if (!spec) throw new RunnerConfigError('Unsupported runner language')
  await probeRuntime(assets.runtime)
  const name = 'hp-run-' + randomBytes(12).toString('hex')
  const args = containerArgs(spec.image, assets.script, language, name)
  return runRuntime(assets.runtime, args, frameInput({ source, stdin }), {
    timeoutMs: limits.timeoutMs,
    outputBytes: limits.outputBytes,
    cleanupName: name,
  })
}

export function probeRuntime(runtime) {
  return new Promise((resolve, reject) => {
    const format =
      runtime === 'docker'
        ? '{{.CgroupVersion}} {{json .SecurityOptions}}'
        : '{{.Host.CgroupVersion}} {{json .Host.Security.Rootless}}'
    const child = spawn(runtime, ['info', '--format', format], {
      stdio: ['ignore', 'pipe', 'ignore'],
      windowsHide: true,
    })
    let stdout = ''
    child.stdout.on('data', (chunk) => {
      if (stdout.length < 64 * 1024) stdout += chunk.toString('utf8')
    })
    const timer = setTimeout(() => child.kill('SIGKILL'), 4_000)
    timer.unref()
    const fail = () => reject(new Error('Rootless container runtime unavailable'))
    child.once('error', () => {
      clearTimeout(timer)
      fail()
    })
    child.once('close', (code) => {
      clearTimeout(timer)
      const rootless = runtime === 'docker' ? /rootless/i.test(stdout) : /true/i.test(stdout)
      const cgroupV2 = runtime === 'docker' ? /^\s*2\s/.test(stdout) : /^\s*v?2\s/i.test(stdout)
      code === 0 && rootless && cgroupV2 ? resolve() : fail()
    })
  })
}
