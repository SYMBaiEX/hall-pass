import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFile, realpath } from 'node:fs/promises'
import { join, resolve, sep } from 'node:path'
import test from 'node:test'
import { fileURLToPath } from 'node:url'

const root = fileURLToPath(new URL('../../', import.meta.url))
const json = async path => JSON.parse(await readFile(join(root, path), 'utf8'))

test('npm resolves both deployment roots independently', async () => {
  const args = ['pkg', 'get', 'name', '--workspaces', '--json']
  const npm = process.env.npm_execpath
  const result = execFileSync(npm ? process.execPath : 'npm', npm ? [npm, ...args] : args, { cwd: root })
  const names = JSON.parse(result)
  const { packages } = await json('package-lock.json')
  for (const dir of ['website', 'music-auth']) {
    const { name } = await json(dir + '/package.json')
    assert.equal(names[name], name)
    assert.equal(packages['node_modules/' + name].resolved, dir)
  }
})

test('the callback can ship without installing or fetching website assets', async () => {
  const callback = await realpath(join(root, 'music-auth'))
  const config = await json('music-auth/vercel.json')
  assert.equal(config.installCommand, '')
  const pkg = await json('music-auth/package.json')
  assert.deepEqual(Object.keys({ ...pkg.dependencies, ...pkg.optionalDependencies }), [])
  for (const path of ['index.html', 'spotify/callback.html']) {
    const page = await readFile(join(callback, path), 'utf8')
    const assets = [...page.matchAll(/<(?:script|link)\b[^>]*?\b(?:src|href)=["']([^"']+)["']/gi)]
    assert.ok(assets.some(([, url]) => url === '/return.js'), path)
    for (const [, url] of assets) {
      assert.match(url, /^\/(?!\/)/)
      const file = await realpath(resolve(callback, '.' + url))
      assert.ok(file.startsWith(callback + sep), url)
      assert.ok((await readFile(file)).length, url)
    }
  }
})
