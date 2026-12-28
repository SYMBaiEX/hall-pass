import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import test from 'node:test'
import sharp from 'sharp'

test('public media encodings are reused and invalidate on damage or change', async t => {
  const website = fileURLToPath(new URL('../', import.meta.url))
  const fixture = await mkdtemp(join(website, '.asset-check-'))
  const root = join(fixture, 'website')
  t.after(() => rm(fixture, { recursive: true, force: true }))
  for (const dir of ['scripts', 'site/showcase', 'site/orbit', 'site/media']) await mkdir(join(root, dir), { recursive: true })
  await copyFile(join(website, 'scripts/marketing-assets.mjs'), join(root, 'scripts/marketing-assets.mjs'))
  await writeFile(join(fixture, 'package-lock.json'), '{}')
  const font = 'Geist-Regular.ttf'
  await copyFile(join(website, '../Vendor/Geist', font), join(root, 'site/media', font))
  await writeFile(join(root, 'site/base.css'), "@font-face{font-family:Geist;src:url('/media/Geist-Regular.ttf')}")
  const source = join(root, 'site/showcase/photo.png')
  const output = join(root, 'site/showcase/photo.webp')
  async function build(background, hits) {
    await sharp({ create: { width: 2, height: 2, channels: 3, background } }).png().toFile(source)
    const log = execFileSync(process.execPath, ['scripts/marketing-assets.mjs', 'site'], { cwd: root, encoding: 'utf8' })
    assert.ok(log.includes('Reused ' + hits + ' of 2 '))
    const bytes = await readFile(output)
    await rm(output)
    return bytes
  }
  const cold = await build('red', 0)
  // A fresh workspace only receives the cache from the repository root.
  await rm(join(root, '.vercel'), { recursive: true, force: true })
  assert.deepEqual(await build('red', 2), cold)
  await writeFile(join(fixture, '.vercel/cache/public-media/photo.png.webp'), 'broken')
  assert.deepEqual(await build('red', 1), cold)
  assert.notDeepEqual(await build('blue', 1), cold)
  await writeFile(join(fixture, 'package-lock.json'), '{"lockfileVersion":3}')
  await build('blue', 0)
})
