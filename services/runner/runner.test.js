import test from 'node:test'
import assert from 'node:assert/strict'
import http from 'node:http'
import { mkdtemp, mkdir, readFile, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { createRunnerServer } from './server.js'
import {
  RunnerConfigError,
  containerArgs,
  frameInput,
  languages,
  loadRunnerAssets,
  runRuntime,
  sha256,
} from './sandbox.js'
import { run } from '../../website/server/runner.js'

const token = 't'.repeat(32)

async function listen(server, t) {
  await new Promise((resolve, reject) => {
    server.once('error', reject)
    server.listen(0, '127.0.0.1', resolve)
  })
  t.after(
    () =>
      new Promise((resolve) => {
        server.close(resolve)
        server.closeAllConnections?.()
      }),
  )
  return `http://127.0.0.1:${server.address().port}`
}

async function post(origin, body, auth = token, extraHeaders = {}) {
  const headers = { 'content-type': 'application/json', connection: 'close', ...extraHeaders }
  if (auth) headers.authorization = `Bearer ${auth}`
  return fetch(origin + '/run', { method: 'POST', headers, body: JSON.stringify(body) })
}

test('runner service requires bearer auth and validates input', async (t) => {
  assert.throws(() => createRunnerServer({ token: 'short' }), /HP_RUNNER_TOKEN/)
  const calls = []
  const server = createRunnerServer({
    token,
    loadAssets: async () => ({}),
    execute: async (input) => {
      calls.push(input)
      return { stdout: 'ok', stderr: 'warn', exitCode: 7 }
    },
  })
  const origin = await listen(server, t)
  assert.equal((await fetch(origin + '/healthz')).status, 200)
  assert.equal((await post(origin, { language: 'python', source: 'print(1)' }, '')).status, 401)
  assert.equal((await post(origin, { language: 'python', source: 'print(1)' }, 'wrong')).status, 401)
  const wrongType = await fetch(origin + '/run', {
    method: 'POST',
    headers: { authorization: `Bearer ${token}`, 'content-type': 'text/plain' },
    body: '{}',
  })
  assert.equal(wrongType.status, 415)
  assert.equal((await post(origin, { language: 'ruby', source: 'puts 1' })).status, 400)
  assert.equal((await post(origin, { language: 'python', source: 'x'.repeat(64 * 1024 + 1) })).status, 400)
  const response = await post(origin, { language: 'python', source: 'print(1)' })
  assert.equal(response.status, 200)
  assert.deepEqual(await response.json(), { stdout: 'ok', stderr: 'warn', exitCode: 7 })
  assert.deepEqual(calls, [{ language: 'python', source: 'print(1)', stdin: '' }])
})

test('runner service enforces concurrency and rate limits', async (t) => {
  let release
  let started
  const startedPromise = new Promise((resolve) => (started = resolve))
  const gate = new Promise((resolve) => (release = resolve))
  const server = createRunnerServer({
    token,
    maxConcurrency: 1,
    ratePerMinute: 3,
    loadAssets: async () => ({}),
    execute: async () => {
      started()
      await gate
      return { stdout: 'done', stderr: '', exitCode: 0 }
    },
  })
  const origin = await listen(server, t)
  const first = post(origin, { language: 'python', source: 'print(1)' })
  await startedPromise
  assert.equal((await post(origin, { language: 'python', source: 'print(2)' })).status, 429)
  release()
  assert.equal((await first).status, 200)

  const limited = createRunnerServer({
    token,
    ratePerMinute: 1,
    loadAssets: async () => ({}),
    execute: async () => ({ stdout: '', stderr: '', exitCode: 0 }),
  })
  const limitedOrigin = await listen(limited, t)
  assert.equal((await post(limitedOrigin, { language: 'python', source: '' })).status, 200)
  assert.equal((await post(limitedOrigin, { language: 'python', source: '' })).status, 429)
})

test('runner service fails closed when sandbox assets are unavailable', async (t) => {
  let called = false
  const server = createRunnerServer({
    token,
    loadAssets: async () => {
      throw new Error('missing provisioned lock')
    },
    execute: async () => {
      called = true
      return { stdout: '', stderr: '', exitCode: 0 }
    },
  })
  const origin = await listen(server, t)
  const response = await post(origin, { language: 'python', source: 'print(1)' })
  assert.equal(response.status, 503)
  assert.deepEqual(await response.json(), { error: 'runner unavailable' })
  assert.equal(called, false)
})

test('runner input framing preserves bytes and container arguments isolate execution', () => {
  assert.equal(frameInput({ source: '', stdin: '' }), 'HP_RUNNER_V1\n0\n0\n')
  const source = 'print("hé")\n'
  const stdin = 'input\0bytes\n'
  const lines = frameInput({ source, stdin }).split('\n')
  assert.equal(lines[0], 'HP_RUNNER_V1')
  const readField = (at) => {
    const count = Number(lines[at])
    const rows = Math.ceil(count / 76)
    const encoded = lines.slice(at + 1, at + 1 + rows).join('')
    assert.equal(encoded.length, count)
    assert.ok(lines.slice(at + 1, at + 1 + rows).every((line) => line.length <= 76))
    return [Buffer.from(encoded, 'base64').toString('utf8'), at + 1 + rows]
  }
  const [decodedSource, stdinAt] = readField(1)
  const [decodedStdin] = readField(stdinAt)
  assert.equal(decodedSource, source)
  assert.equal(decodedStdin, stdin)

  const image = 'python@sha256:' + '0'.repeat(64)
  const args = containerArgs(image, 'script', 'python', 'hp-run-test')
  for (const required of [
    '--rm',
    '--pull=never',
    '--network=none',
    '--read-only',
    '--cap-drop=ALL',
    '--security-opt=no-new-privileges',
    '--pids-limit=64',
    '--memory=256m',
    '--memory-swap=256m',
    '--cpus=1',
  ])
    assert.ok(args.includes(required), required)
  assert.deepEqual(args.slice(args.indexOf('--user'), args.indexOf('--user') + 2), ['--user', '65534:65534'])
  assert.ok(args.includes('--entrypoint=/bin/sh'))
  assert.equal(args[args.indexOf(image) + 1], '-c')
  assert.equal(args.at(-1), 'python')
  assert(!args.includes('--privileged'))
  assert(!args.some((arg) => arg.startsWith('--volume') || arg.startsWith('--mount')))
})

test('runRuntime captures controlled process output without a shell', async () => {
  const result = await runRuntime(
    process.execPath,
    ['-e', 'process.stdout.write("out");process.stderr.write("err");process.exitCode=7'],
    '',
    { timeoutMs: 2_000, outputBytes: 1024, cleanupName: 'unused' },
  )
  assert.deepEqual(result, { stdout: 'out', stderr: 'err', exitCode: 7 })
})

async function assetFixture(t) {
  const root = await mkdtemp(join(tmpdir(), 'hp-runner-'))
  t.after(() => rm(root, { recursive: true, force: true }))
  await mkdir(join(root, 'container'), { recursive: true })
  const lockText = await readFile(new URL('./images.lock.json', import.meta.url), 'utf8')
  const script = await readFile(new URL('./container/run.sh', import.meta.url), 'utf8')
  await writeFile(join(root, 'images.lock.json'), lockText)
  await writeFile(join(root, 'container/run.sh'), script)
  const lock = JSON.parse(lockText)
  const digest = 'sha256:' + '0'.repeat(64)
  const images = {}
  for (const language of languages) images[language] = { reference: lock.languages[language].image, digest }
  const provisioned = {
    version: 1,
    runtime: 'docker',
    scriptSha256: 'sha256:' + sha256(script),
    images,
  }
  await writeFile(join(root, 'provisioned.lock.json'), JSON.stringify(provisioned))
  return { root, script }
}

test('runner assets load only provisioned digest-pinned images and pinned script', async (t) => {
  const { root, script } = await assetFixture(t)
  const assets = await loadRunnerAssets(root)
  assert.equal(assets.runtime, 'docker')
  assert.equal(assets.script, script)
  assert.equal(assets.languages.python.image, 'docker.io/library/python@sha256:' + '0'.repeat(64))
  assert.equal(assets.languages.c.image, 'docker.io/library/gcc@sha256:' + '0'.repeat(64))

  await writeFile(join(root, 'container/run.sh'), script + '\n# tampered\n')
  await assert.rejects(loadRunnerAssets(root), RunnerConfigError)
})

test('runner assets fail closed without a provisioned lock', async (t) => {
  const root = await mkdtemp(join(tmpdir(), 'hp-runner-'))
  t.after(() => rm(root, { recursive: true, force: true }))
  await mkdir(join(root, 'container'), { recursive: true })
  await writeFile(join(root, 'images.lock.json'), await readFile(new URL('./images.lock.json', import.meta.url), 'utf8'))
  await writeFile(join(root, 'container/run.sh'), await readFile(new URL('./container/run.sh', import.meta.url), 'utf8'))
  await assert.rejects(loadRunnerAssets(root), RunnerConfigError)
})

function preserveEnv(t, names) {
  const previous = new Map(names.map((name) => [name, process.env[name]]))
  t.after(() => {
    for (const [name, value] of previous) {
      if (value === undefined) delete process.env[name]
      else process.env[name] = value
    }
  })
}

test('portal runner client posts to the configured private service and fails closed', async (t) => {
  preserveEnv(t, ['HP_RUNNER_URL', 'HP_RUNNER_TOKEN', 'HP_RUNNER_CLIENT_TIMEOUT_MS'])
  delete process.env.HP_RUNNER_URL
  delete process.env.HP_RUNNER_TOKEN
  await assert.rejects(run({ language: 'python', source: 'print(1)' }), /Runner unavailable/)
  await assert.rejects(run({ language: 'ruby', source: 'puts 1' }), /Invalid run request/)

  const seen = []
  let status = 200
  let payload = { stdout: '1\n', stderr: '', exitCode: 0 }
  const upstream = http.createServer((req, res) => {
    const chunks = []
    req.on('data', (chunk) => chunks.push(chunk))
    req.on('end', () => {
      seen.push({
        url: req.url,
        authorization: req.headers.authorization,
        contentType: req.headers['content-type'],
        body: JSON.parse(Buffer.concat(chunks).toString('utf8')),
      })
      res.writeHead(status, { 'content-type': 'application/json' })
      res.end(JSON.stringify(payload))
    })
  })
  const origin = await listen(upstream, t)
  process.env.HP_RUNNER_URL = origin
  process.env.HP_RUNNER_TOKEN = token
  const result = await run({ language: 'python', source: 'print(1)', stdin: 'x' })
  assert.deepEqual(result, { stdout: '1\n', stderr: '', exitCode: 0 })
  assert.equal(seen.length, 1)
  assert.equal(seen[0].url, '/run')
  assert.equal(seen[0].authorization, `Bearer ${token}`)
  assert.equal(seen[0].contentType, 'application/json')
  assert.deepEqual(seen[0].body, { language: 'python', source: 'print(1)', stdin: 'x' })

  status = 503
  await assert.rejects(run({ language: 'python', source: 'print(1)' }), /Runner unavailable/)
  status = 200
  payload = { stdout: 1 }
  await assert.rejects(run({ language: 'python', source: 'print(1)' }), /Runner unavailable/)
})
