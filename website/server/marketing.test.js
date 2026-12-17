import assert from 'node:assert/strict'
import { readFile, readdir, stat } from 'node:fs/promises'
import test from 'node:test'

test('public pages share navigation and resolve their local destinations', async () => {
  const paths = [
    'index',
    ...(await readdir('pages')).filter((name) => name.endsWith('.html')).map((name) => name.slice(0, -5)),
    'desktop',
    'pricing',
    'privacy',
    'delete-account',
    'blog',
    'blog/offline',
    'blog/signals',
    'blog/field-notes',
  ]
  const pages = new Map()
  for (const path of [...paths, 'sign-in']) {
    pages.set(path, await readFile('public/' + path + '.html', 'utf8'))
  }
  pages.set('learn', await readFile('.study/learn.html', 'utf8'))
  for (const path of paths) {
    const html = pages.get(path)
    assert.match(html, /<header class="topbar">/, path)
    assert.match(html, /<footer class="site-end">/, path)
    assert.match(html, /src="\/navigation.js"/, path)
    assert.match(html, /src="\/access.js"/, path)
    const ids = [...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1])
    assert.equal(new Set(ids).size, ids.length, 'Duplicate ID on ' + path)
    const header = html.match(/<header class="topbar">([\s\S]*?)<\/header>/)[1]
    assert.doesNotMatch(header, /<a[^>]+href="[^"]*#/, path)
    assert.doesNotMatch(html, /<!-- include:/)
    assert.equal([...html.matchAll(/<h1[ >]/g)].length, 1, path)
    for (const [, url] of html.matchAll(/<a\s[^>]*?href="([/#][^"]*)"/g)) {
      const { pathname, hash } = new URL(url, 'https://hallpasslabs.com/' + path)
      const route = pathname
      const id = hash.slice(1)
      const target = route.slice(1) || 'index'
      if (!pages.has(target)) {
        assert((await stat('public/' + target)).isFile(), url)
      } else if (id) {
        assert(pages.get(target).includes('id="' + id + '"'), path + ' → ' + url)
      }
    }
  }
})

test('each public companion clip has a video and a still', async () => {
  const html = await readFile('public/index.html', 'utf8')
  const clips = [...html.matchAll(/data-film="([^"]+)"/g)].map((m) => m[1])
  assert.equal(new Set(clips).size, 3)
  const guides = [...html.matchAll(/data-guide="([^"]+)"/g)].map((m) => m[1])
  assert.deepEqual(guides, ['wisp', 'kip', 'luma', 'byte', 'puff', 'sol'])
  for (const name of guides) assert((await stat('public/films/guides/' + name + '-small.png')).size > 0)
  for (const clip of [...clips, ...guides.map((name) => 'guides/' + name)]) {
    for (const extension of ['jpg', 'mp4']) {
      assert((await stat('public/films/' + clip + '.' + extension)).size > 0)
    }
  }
})

test('the standalone guide renders all six rigs and responds to pickup', async () => {
  const { instance } = await WebAssembly.instantiate(await readFile('public/orbit/guide.wasm'))
  const { draw, memory } = instance.exports
  const portraits = new Set()
  const size = 128
  for (let id = 0; id < 6; id++) {
    function pose(held) {
      const ptr = draw(id, size, 1 / 30, 0, 0, -0.3, 0.2, held ? 380 : 0, 0, held)
      return Buffer.from(new Uint8Array(memory.buffer, ptr, 4 * size * size))
    }
    const portrait = pose(false)
    const alpha = portrait.filter((_, i) => i % 4 === 3)
    assert(alpha.includes(255) && alpha.includes(0))
    portraits.add(portrait.toString('base64'))
    assert(!portrait.equals(pose(true)))
  }
  assert.equal(portraits.size, 6)
})
