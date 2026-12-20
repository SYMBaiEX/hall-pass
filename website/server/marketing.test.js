import assert from 'node:assert/strict'
import { readFile, readdir, stat } from 'node:fs/promises'
import test from 'node:test'

test('public pages share navigation and resolve their local destinations', async () => {
  const paths = [
    'index',
    ...(await readdir('pages')).filter((name) => name.endsWith('.html')).map((name) => name.slice(0, -5)),
    'desktop',
    'pricing',
    'sign-in',
    'privacy',
    'delete-account',
    'blog',
    'blog/offline',
    'blog/signals',
    'blog/field-notes',
  ]
  const pages = new Map()
  pages.set('billing', await readFile('public/billing.html', 'utf8'))
  const directories = {
    Learn: ['/study-desk', '/sample-lesson', '/paths', '/study-guide', '/teachers'],
    Resources: ['/blog', '/sync', '/install', '/create-course', '/releases', '/faq'],
  }
  for (const path of paths) {
    pages.set(path, await readFile('public/' + path + '.html', 'utf8'))
  }
  for (const path of ['learn', 'settings', 'curriculum']) pages.set(path, await readFile('.study/' + path + '.html', 'utf8'))
  for (const path of paths) {
    const html = pages.get(path)
    assert.match(html, /<header class="topbar">/, path)
    assert.match(html, /<footer class="site-end">/, path)
    assert.match(html, /src="\/navigation.js"/, path)
    assert.match(html, /src="\/access.js"/, path)
    const routes = html.match(/src="\/orbit\/shell.js" data-routes="([^"]+)"/)
    assert(routes, path)
    assert(routes[1].split(' ').includes(path === 'index' ? '/' : '/' + path), path)
    assert(html.indexOf(routes[0]) < html.indexOf('src="/navigation.js"'), path)
    assert.match(html, /id="guides"/, path)
    const current = path.startsWith('blog/') ? '/blog' : '/' + path
    const section = Object.keys(directories).find((name) => directories[name].includes(current))
    if (section) {
      const rail = html.match(/<nav id="site-directory" aria-label="([^"]+)">([\s\S]*?)<\/nav>/)
      assert.equal(rail?.[1], section, path)
      assert.deepEqual([...rail[2].matchAll(/<a href="([^"]+)"/g)].map((m) => m[1]), directories[section], path)
      const active = path.startsWith('blog/') ? 'location' : 'page'
      assert(rail[2].includes(`href="${current}" aria-current="${active}"`), path)
      assert.equal(rail[2].match(/aria-current=/g)?.length, 1, path)
    } else assert.doesNotMatch(html, /id="site-directory"|class="manual"/, path)
    const ids = [...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1])
    assert.equal(new Set(ids).size, ids.length, 'Duplicate ID on ' + path)
    const header = html.match(/<header class="topbar">([\s\S]*?)<\/header>/)[1]
    assert.doesNotMatch(header, /<a[^>]+href="[^"]*#/, path)
    assert.doesNotMatch(html, /<!-- include:/)
    assert.equal([...html.matchAll(/<h1[ >]/g)].length, 1, path)
    for (const [, url] of html.matchAll(/<a\s[^>]*?href="([/#][^"]*)"/g)) {
      const { pathname, hash } = new URL(url, 'https://hallpasslabs.com/' + path)
      if (path === 'sign-in' && pathname === '/api/auth/login') continue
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

test('home and paths publish the same illustrated catalog and course counts', async () => {
  const catalog = JSON.parse(await readFile('.study/data/catalog.json', 'utf8'))
  const plates = async (page) => {
    const html = await readFile('public/' + page + '.html', 'utf8')
    return html.match(/<details class="path-plate"[\s\S]*?<\/details>/g)
  }
  const cards = await plates('paths')
  assert.deepEqual(await plates('index'), cards)
  assert.equal(cards.length, catalog.length)
  const art = new Set()
  for (const card of cards) {
    const path = catalog.find((item) => card.includes('<strong>' + item.title + '</strong>'))
    assert(path)
    assert.equal(card.match(/<li>/g).length, path.courses.length)
    const src = card.match(/<img src="([^"]+)"/)[1]
    assert((await stat('public' + src)).size > 0)
    art.add(src)
  }
  assert.equal(art.size, 9) // Eight core illustrations and the community path illustration.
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

test('all six idle guides cover the center reserved for hidden trail particles', async () => {
  const { instance } = await WebAssembly.instantiate(await readFile('public/orbit/guide.wasm'))
  const { draw, memory } = instance.exports
  const size = 200
  for (let id = 0; id < 6; id++) {
    const inset = id === 2 ? 86 : 84 // Luma covers 14% of the canvas, the other five cover 16%.
    for (let frame = 0; frame < 90; frame++) {
      const ptr = draw(id, size, 1 / 15, -1, 3 + frame / 15, Math.cos(frame / 8), Math.sin(frame / 8), 8, 16, false, 0)
      const pixels = new Uint8Array(memory.buffer, ptr, size * size * 4)
      for (let y = inset; y < size - inset; y++) {
        for (let x = inset; x < size - inset; x++) {
          assert.equal(pixels[4 * (y * size + x) + 3], 255)
        }
      }
    }
  }
})

test('the guide worker can reuse one ImageData view across steady hero frames', async () => {
  const { instance } = await WebAssembly.instantiate(await readFile('public/orbit/guide.wasm'))
  const { draw, memory } = instance.exports
  const pose = (frame) => draw(0, 445, 1 / 30, -1, frame / 30, -0.42, 0.04, 0, 0, false, 0)
  const start = pose(0)
  const buffer = memory.buffer
  for (let frame = 1; frame <= 8; frame++) {
    assert.equal(pose(frame), start, 'frame buffer moved')
    assert.ok(memory.buffer === buffer, 'WASM memory grew')
  }
})

test('independent learners can review sync, support and Guide disclosure before registration', async () => {
  const page = name => readFile('public/' + name + '.html', 'utf8')
  const signIn = (await page('sign-in')).split('<main')[1].split('</main>')[0]
  for (const path of ['privacy', 'help', 'terms']) assert(signIn.includes('href="/' + path + '"'))
  const terms = await page('terms')
  assert.match(terms, /independent practice/)
  assert.match(terms, /no academic credit/)
  assert.match(terms, /fictional examples/)
  const privacy = await page('privacy')
  assert.match(privacy, /up to three earlier AI exchanges/)
  assert.match(privacy, /On device in Settings → Chat/)
  assert.match(privacy, /Queued or synced copies may return/)
})

test('offline installation advice distinguishes bundled paths from newer versions', async () => {
  const install = await readFile('public/install.html', 'utf8')
  const faq = await readFile('public/faq.html', 'utf8')
  for (const platform of ['windows', 'linux', 'faq']) {
    const section = platform === 'faq' ? faq : install.split('id="' + platform + '"')[1]?.split('</section>')[0]
    assert.ok(section, platform)
    const text = section.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ')
    assert.match(text, /fresh setup[^.]*nine included paths/i, platform)
    assert.match(text, /newer version[^.]*reconnect to install/i, platform)
    assert.match(text, /installed lessons work offline/i, platform)
  }
})

test('the launch price agrees across signup, checkout, FAQ and billing terms', async () => {
  for (const file of ['pricing.html', 'billing.js', 'faq.html', 'terms.html']) {
    const content = await readFile('public/' + file, 'utf8')
    assert.ok(content.includes('$11.99'), file)
    assert.doesNotMatch(content, /\$12\b/)
  }
})

test('pricing gives both plans an action and discloses the trial and renewal', async () => {
  const html = await readFile('public/pricing.html', 'utf8')
  const plans = html.match(/<article class="pass[^"]*">[\s\S]*?<\/article>/g)
  assert.equal(plans.length, 2)
  assert.match(plans[0], /Free[\s\S]+href="\/install">Choose your desktop download/)
  assert.match(plans[1], /\$11\.99[\s\S]+USD per month[\s\S]+7 days free with a card/)
  assert.match(html, /Differences only[\s\S]+<table id="features"/)
  assert.match(html, /id="first-trial"[\s\S]+Cancel before the trial ends/)
  assert.match(html, /id="restart"[\s\S]+at confirmation and monthly until you cancel/)
})

test('public preview and font budgets guard against uncompressed downloads', async () => {
  const dir = 'public/showcase/'
  const files = await readdir(dir)
  let bytes = 0
  for (const file of files) bytes += (await stat(dir + file)).size
  assert(bytes < 4_000_000, 'Public screenshot assets exceed 4 MB')
  const fonts = await readFile('public/orbit/font.css', 'utf8')
  assert.match(fonts, /Geist-Regular\.woff2/)
  for (const [, file] of fonts.matchAll(/url\(['"]?(\/orbit\/[\w-]+\.woff2)/g))
    assert((await stat('public' + file)).size < 60_000, file)
  for (const page of ['index', 'desktop', 'companions', 'pricing', 'study-desk']) {
    const html = await readFile('public/' + page + '.html', 'utf8')
    assert.match(html, /href="\/orbit\/font\.css"/)
    assert.doesNotMatch(html, /(?:src|href)="\/showcase\/[^"]+\.png"/)
  }
})
