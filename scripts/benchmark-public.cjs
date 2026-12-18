// Cold public pages. Run after website/sync.sh. Only serves a local public build.
const fs = require('node:fs')
const { join, extname, resolve, sep } = require('node:path')
const { gzipSync } = require('node:zlib')
const { execFileSync } = require('node:child_process')
const http = require('node:http')
const { chromium } = require('playwright')
const current = resolve(process.argv[2] || 'website/public')
const baseline = process.env.COMPARE && resolve(process.env.COMPARE)
if (baseline === current) throw Error('COMPARE needs a different public build')
let root = current
const rounds = Number(process.argv[3] || 1)
if (!Number.isInteger(rounds) || rounds < 1) throw Error('Expected positive number of rounds')
const check = process.env.CHECK === '1'
// Budgets are for compressed response bodies in a fresh profile. Keep noisy
// process CPU and RSS estimates out of assertions.
const pages = [
  ['/', 1440, 'live', 2900000],
  ['/pricing', 390, 'live', 620000],
  ['/desktop', 1440, 'live', 1440000],
  ['/', 390, 'reduced', 1160000],
  ['/companions', 1440, 'live', 2600000],
]
const mime = {
  '.html': 'text/html',
  '.css': 'text/css',
  '.js': 'text/javascript',
  '.json': 'application/json',
  '.svg': 'image/svg+xml',
  '.mp4': 'video/mp4',
  '.webp': 'image/webp',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.wasm': 'application/wasm',
  '.woff2': 'font/woff2',
  '.ttf': 'font/ttf',
  '.frag': 'text/plain',
}
const assets = new Map()
const requests = []
const server = http.createServer((request, response) => {
  const path = new URL(request.url, 'http://localhost').pathname
  if (path === '/auth/options') return response.end('{"hosted":true,"direct":true,"signedIn":false}')
  const file = join(root, path === '/' ? 'index.html' : extname(path) ? path : path + '.html')
  if (!file.startsWith(root + sep) || !fs.existsSync(file) || !fs.statSync(file).isFile()) {
    response.writeHead(404).end()
    return
  }
  const ext = extname(file)
  const compressed = /html|css|js|svg|wasm|frag/.test(ext)
  if (!assets.has(file)) {
    const body = fs.readFileSync(file)
    assets.set(file, compressed ? gzipSync(body) : body)
  }
  const body = assets.get(file)
  const headers = {
    'Content-Type': mime[ext] || 'application/octet-stream',
    'Content-Length': body.length,
    'Cache-Control': ext === '.html' ? 'no-store' : 'public,max-age=60',
    'Content-Security-Policy':
      "img-src 'self' data:; connect-src 'self'; media-src 'self'; font-src 'self' data:",
  }
  if (compressed) headers['Content-Encoding'] = 'gzip'
  const range = request.headers.range && /^bytes=(\d+)-(\d*)$/.exec(request.headers.range)
  if (range && !compressed) {
    const start = Number(range[1]),
      end = range[2] ? Number(range[2]) : body.length - 1
    response.writeHead(206, {
      ...headers,
      'Content-Range': 'bytes ' + start + '-' + end + '/' + body.length,
      'Content-Length': end - start + 1,
    })
    response.end(body.subarray(start, end + 1))
    requests.push([path, end - start + 1])
  } else {
    response.writeHead(200, headers)
    response.end(body)
    requests.push([path, body.length])
  }
})
const round = (n) => Math.round(n * 10) / 10
async function probe(build, route, width, mode, budget) {
  root = build
  requests.length = 0
  const browser = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-unsafe-swiftshader'],
  })
  try {
    const page = await browser.newPage({
      viewport: { width, height: width > 600 ? 900 : 844 },
      reducedMotion: mode === 'reduced' ? 'reduce' : 'no-preference',
    })
    page.setDefaultTimeout(12000)
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    if (baseline) {
      // Count real work, not just animation callbacks. A worker ACK follows
      // putImageData, and each Earth frame is one full-screen triangle.
      await page.addInitScript(() => {
        window.framesDrawn = { earth: 0, guide: 0 }
        // Locator polling can discover the canvas tens of milliseconds late.
        // Also record the live milestones at their source in the page clock.
        const marks = window.heroTimes = {}
        document.addEventListener('DOMContentLoaded', () => {
          const roundedNow = () => Math.round(performance.now() * 10) / 10
          document.fonts.ready.then(() => { marks.fonts = roundedNow() })
          const observer = new MutationObserver(observe)
          function observe() {
            if (!marks.guide && document.querySelector('canvas[data-actor]')) marks.guide = roundedNow()
            if (!marks.earth && document.querySelector('#sunrise canvas')) marks.earth = roundedNow()
            if (marks.guide && marks.earth) observer.disconnect()
          }
          observer.observe(document, { childList: true, subtree: true, attributeFilter: ['data-actor'] })
          observe()
        }, { once: true })
        const gl = WebGL2RenderingContext.prototype
        const draw = gl.drawArrays
        gl.drawArrays = function (...args) {
          if (this.canvas.parentElement?.id === 'sunrise') window.framesDrawn.earth++
          return draw.apply(this, args)
        }
        window.Worker = class extends Worker {
          constructor(url, options) {
            super(url, options)
            if (String(url).endsWith('/guide-worker.js'))
              this.addEventListener('message', ({ data }) => {
                if (typeof data === 'number') window.framesDrawn.guide++
              })
          }
        }
      })
    }
    const all = await browser.newBrowserCDPSession(),
      cdp = await page.context().newCDPSession(page)
    await cdp.send('Performance.enable')
    const sample = async () => {
      const { processInfo } = await all.send('SystemInfo.getProcessInfo')
      const { metrics } = await cdp.send('Performance.getMetrics')
      const rss = execFileSync('ps', ['-p', processInfo.map((p) => p.id).join(','), '-o', 'rss='], {
        encoding: 'utf8',
      })
        .trim()
        .split(/\s+/)
        .map(Number)
        .reduce((s, n) => s + n, 0)
      return {
        ...Object.fromEntries(metrics.map((m) => [m.name, m.value])),
        rss,
        cpu: processInfo.reduce((s, p) => s + p.cpuTime, 0),
      }
    }
    const start = await sample()
    await page.goto('http://127.0.0.1:' + server.address().port + route, { waitUntil: 'domcontentloaded' })
    await page.evaluate(() => document.fonts.ready)
    if (mode === 'live') {
      await page.locator('canvas[data-actor]').first().waitFor({ state: 'attached' })
      if (route === '/' || route === '/companions') await page.locator('#sunrise canvas').waitFor()
    }
    const ready = await page.evaluate(() => performance.now())
    let hero
    if (baseline) {
      hero = await page.evaluate(() => window.heroTimes)
      hero.ready = Math.max(hero.fonts, hero.earth, hero.guide)
      if (!Number.isFinite(hero.ready)) errors.push('Missing hero timing')
    }
    await page.waitForTimeout(baseline ? 3200 : 1200)
    const cold = await sample()
    const bytes = () => requests.reduce((s, p) => s + p[1], 0)
    const coldBytes = bytes()
    const getFPS = async (duration = 1800) =>
      page.evaluate(
        (duration) =>
          new Promise((resolve) => {
            const first = performance.now()
            let count = 0
            function frame() {
              count++
              const delta = performance.now() - first
              if (delta < duration) requestAnimationFrame(frame)
              else resolve((count * 1000) / delta)
            }
            requestAnimationFrame(frame)
          }),
        duration,
      )
    const counts = () => page.evaluate(() => window.framesDrawn)
    const first = baseline && await counts()
    const fps = await getFPS(baseline ? 4000 : 1800)
    const last = baseline && await counts()
    const idle = await sample()
    let drawHz
    if (baseline) {
      const rate = (name) => round((last[name] - first[name]) / (idle.Timestamp - cold.Timestamp))
      drawHz = { earth: rate('earth'), guide: rate('guide') }
      if (!drawHz.earth || !drawHz.guide) errors.push('Hero animation stopped')
    }
    const interval = (a, b) => ({
      cpu: round((100 * (b.cpu - a.cpu)) / (b.Timestamp - a.Timestamp)),
      taskMs: round((1000 * (b.TaskDuration - a.TaskDuration)) / (b.Timestamp - a.Timestamp)),
      threadMs: round((1000 * (b.ThreadTime - a.ThreadTime)) / (b.Timestamp - a.Timestamp)),
      scriptMs: round((1000 * (b.ScriptDuration - a.ScriptDuration)) / (b.Timestamp - a.Timestamp)),
      styleMs: round((1000 * (b.RecalcStyleDuration - a.RecalcStyleDuration)) / (b.Timestamp - a.Timestamp)),
      rssDelta: round((b.rss - start.rss) / 1024),
      heap: round(b.JSHeapUsedSize / 1048576),
      layouts: b.LayoutCount - a.LayoutCount,
      style: b.RecalcStyleCount - a.RecalcStyleCount,
    })
    if (check) {
      if (coldBytes > budget) errors.push('Exceeded ' + budget + ' byte cold budget')
      for (const [path] of requests) {
        if (/\.ttf$|^\/showcase\/.*\.png$|^\/runtime\//.test(path))
          errors.push('Unexpected public download ' + path)
        if (mode === 'reduced' && /\.mp4$|\.wasm$|\.frag$/.test(path))
          errors.push('Reduced motion download ' + path)
      }
      if (idle.LayoutCount - cold.LayoutCount > 5) errors.push('Repeated idle layout')
    }
    let other
    if (route === '/' && !baseline) {
      const sky = check && mode === 'live' && (await page.locator('#sunrise canvas').elementHandle())
      await page
        .locator('#demo')
        .evaluate((el) => el.scrollIntoView({ block: 'center', behavior: 'instant' }))
      await page.locator('#turn').fill('15')
      await page.locator('#draw').click()
      await page.locator('#continue').waitFor()
      await page.waitForTimeout(2800)
      const lesson = await sample()
      const fps = await getFPS()
      const end = await sample()
      other = { fps: round(fps), ...interval(lesson, end) }
      if (check && other.layouts > 5) errors.push('Repeated layout at the lesson')
      if (sky) {
        if (!(await sky.evaluate((el) => !el.isConnected && el.width === 1 && el.height === 1)))
          errors.push('Detached hero retained its drawing buffer')
        await page.locator('#guide-pattern').click()
        await page.locator('#sunrise canvas').waitFor()
        for (const name of ['day', 'night', 'clouds']) {
          if (requests.filter(([path]) => path === '/orbit/' + name + '.webp').length !== 1)
            errors.push('Expected one download for ' + name)
        }
      }
    }
    const result = {
      build: baseline ? (build === current ? 'after' : 'before') : undefined,
      drawHz,
      hero,
      route,
      width,
      mode,
      ready: round(ready),
      bytes: coldBytes,
      fps: round(fps),
      idle: interval(cold, idle),
      lesson: other,
      finalBytes: bytes(),
      errors,
    }
    console.log(JSON.stringify(result))
    if (process.env.TRACE) console.error(requests.sort((a, b) => b[1] - a[1]).slice(0, 28))
    if (errors.length) process.exitCode = 1
  } finally {
    await browser.close()
  }
}
server.listen(0, '127.0.0.1', async () => {
  try {
    for (let i = 0; i < rounds; i++) {
      for (const args of pages) {
        if (!baseline) await probe(current, ...args)
        else if (args[1] === 1440 && ['/', '/companions'].includes(args[0])) {
          // Alternate order to balance warm filesystem and thermal effects.
          const builds = i % 2 ? [current, baseline] : [baseline, current]
          for (const build of builds) await probe(build, ...args)
        }
      }
    }
  } finally {
    server.close()
  }
})
