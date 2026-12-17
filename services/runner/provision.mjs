import { execFile } from 'node:child_process'
import { readFile, rename, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { promisify } from 'node:util'
import { languages, runnerRoot, sha256 } from './sandbox.js'

const execFileAsync = promisify(execFile)
const root = runnerRoot()
const runtime = process.env.HP_RUNNER_RUNTIME || 'docker'

if (!['docker', 'podman'].includes(runtime)) {
  console.error('HP_RUNNER_RUNTIME must be docker or podman')
  process.exit(2)
}

async function command(args, timeout = 120_000) {
  const { stdout } = await execFileAsync(runtime, args, {
    timeout,
    maxBuffer: 1024 * 1024,
    windowsHide: true,
  })
  return stdout
}

async function requireRootless() {
  if (runtime === 'docker') {
    const output = await command(['info', '--format', '{{.CgroupVersion}} {{json .SecurityOptions}}'])
    if (!/rootless/i.test(output)) throw new Error('Docker is not running rootless')
    if (!/^\s*2\s/.test(output)) throw new Error('Docker is not using cgroup v2')
    return
  }
  const output = await command(['info', '--format', '{{.Host.CgroupVersion}} {{json .Host.Security.Rootless}}'])
  if (!/true/i.test(output)) throw new Error('Podman is not running rootless')
  if (!/^\s*v?2\s/i.test(output)) throw new Error('Podman is not using cgroup v2')
}

async function digestFor(reference) {
  const output = await command(['image', 'inspect', '--format', '{{json .RepoDigests}}', reference])
  const match = output.match(/sha256:[0-9a-f]{64}/)
  if (!match) throw new Error(`No registry digest recorded for ${reference}`)
  return match[0]
}

try {
  await requireRootless()
  const lock = JSON.parse(await readFile(join(root, 'images.lock.json'), 'utf8'))
  const script = await readFile(join(root, lock.script.path), 'utf8')
  const images = {}
  const digests = new Map()
  for (const language of languages) {
    const reference = lock.languages[language].image
    if (!digests.has(reference)) {
      await command(['pull', reference], 15 * 60_000)
      digests.set(reference, await digestFor(reference))
    }
    images[language] = { reference, digest: digests.get(reference) }
    console.log(`${language}: ${images[language].digest}`)
  }
  const provisioned = {
    version: 1,
    runtime,
    provisionedAt: new Date().toISOString(),
    scriptSha256: 'sha256:' + sha256(script),
    images,
  }
  const target = join(root, 'provisioned.lock.json')
  const temporary = join(root, '.provisioned.lock.json.tmp')
  await writeFile(temporary, JSON.stringify(provisioned, null, 2) + '\n', { mode: 0o644 })
  await rename(temporary, target)
  console.log(`provisioned ${languages.length} language images with rootless ${runtime}`)
} catch (error) {
  console.error(`runner provisioning failed: ${error.message}`)
  process.exit(1)
}
