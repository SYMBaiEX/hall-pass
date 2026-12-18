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
const pointer = process.env.POINTER === '1'
if (pointer && !baseline) throw Error('Use POINTER=1 with COMPARE for matched runs')
const together = process.env.TOGETHER === '1'
if (together && !baseline) throw Error('Use TOGETHER=1 with COMPARE for synchronized runs')
const verifyShared = process.env.SHARED === '1'
const moon = process.env.MOON === '1'
if ((verifyShared || moon) && !baseline) throw Error('Use SHARED or MOON with COMPARE')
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
  '.wgsl': 'text/plain',
}
const assets = new Map()
function serve(root, requests, request, response) {
  const path = new URL(request.url, 'http://localhost').pathname
  if (path === '/auth/options') return response.end('{"hosted":true,"direct":true,"signedIn":false}')
  const file = join(root, path === '/' ? 'index.html' : extname(path) ? path : path + '.html')
  if (!file.startsWith(root + sep) || !fs.existsSync(file) || !fs.statSync(file).isFile()) {
    response.writeHead(404).end()
    return
  }
  const ext = extname(file)
  const compressed = /html|css|js|svg|wasm|frag|wgsl/.test(ext)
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
}
const round = (n) => Math.round(n * 10) / 10
async function probe(build, route, width, mode, budget, synchronize) {
  const requests = []
  const server = http.createServer((req, res) => serve(build, requests, req, res))
  let browser, move
  try {
    await new Promise((resolve, reject) => {
      server.once('error', reject)
      server.listen(0, '127.0.0.1', resolve)
    })
    browser = await chromium.launch({
      channel: 'chrome',
      headless: true,
      args: ['--enable-unsafe-swiftshader'],
    })
    const page = await browser.newPage({
      viewport: { width, height: width > 600 ? 900 : 844 },
      reducedMotion: mode === 'reduced' ? 'reduce' : 'no-preference',
    })
    page.setDefaultTimeout(12000)
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    page.on('response', (response) => {
      const url = new URL(response.url())
      if (url.pathname.startsWith('/orbit/') && response.status() >= 400)
        errors.push(response.status() + ' ' + url.pathname)
    })
    if (baseline) {
      // Count real work, not just animation callbacks. A worker ACK follows
      // a canvas update, and each Earth frame is one full-screen triangle.
      await page.addInitScript(() => {
        window.framesDrawn = { earth: 0, moon: 0, guide: 0 }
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
          if (this.canvas.parentElement?.matches('#horizon, .lunar-strip')) window.framesDrawn.moon++
          return draw.apply(this, args)
        }
        window.Worker = class extends Worker {
          postMessage(data, ...rest) {
            // The stage allows only one outstanding pose. Associate the
            // latest real motion with the first pose that consumes it.
            if (this.guide && data?.camera) this.scene = data.camera.scene
            if (this.guide && window.pendingInput !== undefined && typeof data?.id === 'number') {
              this.input = window.pendingInput
              this.sent = performance.now()
              window.pendingInput = undefined
            }
            super.postMessage(data, ...rest)
          }
          constructor(url, options) {
            super(url, options)
            this.guide = String(url).endsWith('/guide-worker.js')
            if (!this.guide) return
            this.addEventListener('message', ({ data }) => {
              if (typeof data !== 'number') return
              window.framesDrawn.guide++
              if (this.scene) window.framesDrawn[this.scene === 3 ? 'earth' : 'moon']++
              this.scene = 0
              if (this.input !== undefined) {
                const now = performance.now()
                window.poseSamples.push(now - this.input)
                window.workerSamples.push(now - this.sent)
                this.input = undefined
              }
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
      const byId = new Map(processInfo.map(({ id, type }) => [id, type]))
      const rows = execFileSync('ps', ['-p', [...byId.keys()].join(','), '-o', 'pid=,rss='], {
        encoding: 'utf8',
      }).trim().split('\n')
      let rss = 0, rendererRSS = 0, gpuRSS = 0
      for (const row of rows) {
        const [pid, kb] = row.trim().split(/\s+/).map(Number)
        const type = byId.get(pid)
        rss += kb
        if (type === 'renderer') rendererRSS += kb
        if (type === 'GPU' || type === 'gpu-process') gpuRSS += kb
      }
      return {
        ...Object.fromEntries(metrics.map((m) => [m.name, m.value])),
        rss, rendererRSS, gpuRSS,
        renderer: processInfo.filter(p => p.type === 'renderer').reduce((s, p) => s + p.cpuTime, 0),
        gpu: processInfo.filter(p => p.type === 'GPU' || p.type === 'gpu-process').reduce((s, p) => s + p.cpuTime, 0),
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
    if (moon) {
      await page.evaluate(() => scrollTo({top: document.body.scrollHeight, behavior: 'instant'}))
      await page.locator('#horizon canvas, .lunar-strip canvas').first().waitFor()
    }
    await page.waitForTimeout(baseline ? 3200 : 1200)
    // A software/WebGL fallback still sends a valid frame ACK. Inspect the
    // worker outside the timed interval so it cannot silently win the test.
    const worker = verifyShared && page.workers().find(w => w.url().endsWith('/orbit/guide-worker.js'))
    if (verifyShared && !worker) throw Error('Missing Wisp worker')
    const backend = () => worker.evaluate(() => {
      const shared = typeof orbit !== 'undefined' && orbit
      return {
        name: shared ? 'shared' : gpu?.gl && !gpu.gl.isContextLost() ? 'webgl' : 'software',
        quality: shared ? orbit.quality() : undefined,
        counters: shared ? orbit.counters : undefined,
        wasmBytes: rig.memory.buffer.byteLength,
      }
    })
    if (synchronize) await synchronize()
    if (pointer) {
      // Use browser input so hit testing, coalescing and hover transitions
      // contribute to the cost. Time to the pose ACK excludes display scanout.
      await page.evaluate(() => {
        window.poseSamples = []
        window.workerSamples = []
        window.inputCount = 0
        addEventListener('pointermove', (event) => {
          if (!event.isTrusted) return
          window.inputCount++
          window.pendingInput = event.timeStamp
        })
      })
      const start = performance.now()
      move = setInterval(() => {
        const phase = (performance.now() - start) * .003
        cdp.send('Input.dispatchMouseEvent', {
          type: 'mouseMoved', pointerType: 'mouse',
          x: 865 + 460 * Math.cos(phase), y: 405 + 230 * Math.sin(phase),
        }).catch((e) => errors.push(e.message))
      }, 16)
      await page.waitForTimeout(180)
      await page.evaluate(() => { window.poseSamples.length = window.workerSamples.length = window.inputCount = 0 })
    }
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
    const initial = verifyShared && await backend()
    const first = baseline && await counts()
    const fps = await getFPS(baseline ? 4000 : 1800)
    const last = baseline && await counts()
    const idle = await sample()
    clearInterval(move)
    const renderer = verifyShared ? await backend() : undefined
    if (verifyShared) {
      const expected = build === current ? 'shared' : 'webgl'
      if (initial.name !== expected || renderer.name !== expected) errors.push('Expected ' + expected)
      else if (expected === 'shared') {
        if (initial.quality !== 1 || renderer.quality !== 1) errors.push('Studio shading was reduced')
        const draws = key => renderer.counters[key] - initial.counters[key]
        if (draws('joint') < last.guide - first.guide - 2 || draws('joint') !== draws('submits') ||
            draws(moon ? 'moon' : 'earth') !== draws('joint')) errors.push('Missing joint submissions')
      }
    }
    let input
    if (pointer) {
      const [count, samples, submits] = await page.evaluate(() =>
        [window.inputCount, window.poseSamples, window.workerSamples])
      const p95 = values => round(values.sort((a, b) => a - b)[Math.floor(.95 * values.length)])
      const hz = round(count / (idle.Timestamp - cold.Timestamp))
      input = {
        hz, responses: samples.length, poseP95: p95(samples), workerP95: p95(submits),
      }
      if (!samples.length) errors.push('Missing pointer to worker timings')
      if (hz < 0.8 * Math.min(fps, 60)) errors.push('Insufficient continuous input')
    }
    let drawHz
    if (baseline) {
      const rate = (name) => round((last[name] - first[name]) / (idle.Timestamp - cold.Timestamp))
      drawHz = moon ? {moon: rate('moon'), guide: rate('guide')} : {earth: rate('earth'), guide: rate('guide')}
      if (!(drawHz.earth || drawHz.moon) || !drawHz.guide) errors.push('Hero animation stopped')
      if (check && build === current && Math.min(drawHz.earth ?? drawHz.moon, drawHz.guide) < .9 * Math.min(fps, 60))
        errors.push('Hero falling behind the presentation clock')
    }
    const interval = (a, b) => ({
      rendererCPU: round((100 * (b.renderer - a.renderer)) / (b.Timestamp - a.Timestamp)),
      gpuProcessCPU: round((100 * (b.gpu - a.gpu)) / (b.Timestamp - a.Timestamp)),
      cpu: round((100 * (b.cpu - a.cpu)) / (b.Timestamp - a.Timestamp)),
      taskMs: round((1000 * (b.TaskDuration - a.TaskDuration)) / (b.Timestamp - a.Timestamp)),
      threadMs: round((1000 * (b.ThreadTime - a.ThreadTime)) / (b.Timestamp - a.Timestamp)),
      scriptMs: round((1000 * (b.ScriptDuration - a.ScriptDuration)) / (b.Timestamp - a.Timestamp)),
      styleMs: round((1000 * (b.RecalcStyleDuration - a.RecalcStyleDuration)) / (b.Timestamp - a.Timestamp)),
      rssDelta: round((b.rss - start.rss) / 1024),
      rendererRSSDelta: round((b.rendererRSS - start.rendererRSS) / 1024),
      gpuRSSDelta: round((b.gpuRSS - start.gpuRSS) / 1024),
      heap: round(b.JSHeapUsedSize / 1048576),
      layouts: b.LayoutCount - a.LayoutCount,
      style: b.RecalcStyleCount - a.RecalcStyleCount,
    })
    if (check) {
      if (!moon && coldBytes > budget) errors.push('Exceeded ' + budget + ' byte cold budget')
      for (const [path] of requests) {
        if (/\.ttf$|^\/showcase\/.*\.png$|^\/runtime\//.test(path))
          errors.push('Unexpected public download ' + path)
        if (mode === 'reduced' && /\.mp4$|\.wasm$|\.frag$|\.wgsl$/.test(path))
          errors.push('Reduced motion download ' + path)
      }
      if (!moon && idle.LayoutCount - cold.LayoutCount > 5)
        errors.push(pointer ? 'Repeated layout during pointer movement' : 'Repeated idle layout')
    }
    let other
    if (route === '/' && !baseline) {
      const sky = check && mode === 'live' && (await page.locator('#sunrise canvas').elementHandle())
      // A transferred DOM canvas reports the last frame it presented, even
      // after detachment. Inspect the real drawing buffer in its owner.
      const transferred = sky && await sky.evaluate(el => el.hasAttribute('data-map'))
      const owner = transferred && page.workers().find(w => w.url().endsWith('/orbit/guide-worker.js'))
      const buffer = transferred
        ? await owner.evaluateHandle(() => orbit.skyCanvas)
        : sky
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
        if (await sky.evaluate(el => el.isConnected)) errors.push('Hero still mounted at lesson')
        if (!await buffer.evaluate(canvas => canvas.width === 1 && canvas.height === 1))
          errors.push('Detached hero retained its drawing buffer')
        if (transferred) {
          const configured = await buffer.evaluate(canvas => !!canvas.getContext('webgpu').getConfiguration?.())
          if (configured) errors.push('Detached hero still configured for WebGPU')
          await buffer.dispose()
        }
        await page.locator('#guide-pattern').click()
        await page.locator('#sunrise canvas').waitFor()
        for (const name of ['day', 'lights', 'clouds']) {
          if (requests.filter(([path]) => path === '/orbit/' + name + '-detail.webp').length !== 1)
            errors.push('Expected one download for ' + name)
        }
      }
    }
    const result = {
      build: baseline ? (build === current ? 'after' : 'before') : undefined,
      drawHz,
      renderer,
      hero,
      route,
      width,
      mode,
      ready: round(ready),
      bytes: coldBytes,
      fps: round(fps),
      input,
      [pointer ? 'moving' : 'idle']: interval(cold, idle),
      lesson: other,
      finalBytes: bytes(),
      errors,
    }
    console.log(JSON.stringify(result))
    if (process.env.TRACE) console.error(requests.sort((a, b) => b[1] - a[1]).slice(0, 28))
    if (errors.length) process.exitCode = 1
  } finally {
    clearInterval(move)
    server.close()
    await browser?.close()
  }
}

// Run two isolated Chrome instances through the same input at the same time.
// This is a cross-check for CPU drift, separate from the single-browser run.
async function pair(builds, args) {
  let ready = 0, release
  const gate = new Promise((resolve) => { release = resolve })
  const synchronize = () => {
    if (++ready === builds.length) release()
    return gate
  }
  // An early browser failure must also release the other probe.
  await Promise.all(builds.map((build) => probe(build, ...args, synchronize).finally(release)))
}

async function main() {
  for (let i = 0; i < rounds; i++) {
    for (const args of pages) {
      if (!baseline) await probe(current, ...args)
      else if (args[1] === 1440 && ['/', '/companions'].includes(args[0])) {
        // Alternate order to balance warm filesystem and thermal effects.
        const builds = i % 2 ? [current, baseline] : [baseline, current]
        if (together) await pair(builds, args)
        else for (const build of builds) await probe(build, ...args)
      }
    }
  }
}
main().catch((error) => {
  console.error(error)
  process.exitCode = 1
})
