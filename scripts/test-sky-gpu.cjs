// Run after sh website/sync.sh on a machine with hardware WebGPU.
// Compare identical camera poses before CSS scaling, using the WebGL production
// shader (including earthrise.sksl) as the reference. All assets are local.
const assert = require('node:assert/strict')
const path = require('node:path')
const { chromium, webkit } = require('playwright')

async function setup() {
  const { createRenderer } = await import('/orbit/renderer.js')
  const { createSkyGPU } = await import('/orbit/sky-gpu.js')
  const adapter = await navigator.gpu?.requestAdapter({ powerPreference: 'low-power' })
  if (!adapter || adapter.info?.isFallbackAdapter) throw Error('Hardware WebGPU required')
  const device = await adapter.requestDevice()
  const errors = []
  device.addEventListener('uncapturederror', (event) => errors.push(event.error.message))
  // Track explicit retirement of full map mip chains, independent of when
  // the browser garbage-collects views and command bundles.
  const resident = new Set()
  const createTexture = device.createTexture.bind(device)
  device.createTexture = descriptor => {
    const texture = createTexture(descriptor)
    if (texture.mipLevelCount > 1) {
      resident.add(texture)
      const destroy = texture.destroy.bind(texture)
      texture.destroy = () => {
        resident.delete(texture)
        destroy()
      }
    }
    return texture
  }
  const canvas = new OffscreenCanvas(1, 1)
  const current = new OffscreenCanvas(1, 1)
  const gpu = await createSkyGPU(device, canvas)
  const gl = await createRenderer(current)
  const context = current.getContext('webgl2')
  const sample = new OffscreenCanvas(1, 1).getContext('2d', { willReadFrequently: true })
  function capture(source) {
    const image = source.transferToImageBitmap()
    sample.globalCompositeOperation = 'copy'
    sample.drawImage(image, 0, 0)
    image.close()
    return sample.getImageData(0, 0, source.width, source.height).data
  }

  // Measure surface pixels separately. Dark empty sky could otherwise hide
  // washed-out clouds or missing craters, especially on a portrait display.
  function score(a, b) {
    let sum = 0, square = 0, samples = 0, spikes = 0, total = 0
    for (let i = 0; i < a.length; i += 4) {
      if (a[i + 3] !== 255 || b[i + 3] !== 255) throw Error('Unexpected sky transparency')
      const bright = Math.max(a[i], a[i + 1], a[i + 2]) > 32
      for (let c = i; c < i + 3; c++) {
        const d = Math.abs(a[c] - b[c])
        total += d
        if (bright) {
          sum += d
          square += d * d
          samples++
          if (d > 16) spikes++
        }
      }
    }
    return {
      mean: total / (a.length * .75),
      surface: samples / (a.length * .75),
      mae: sum / samples,
      rms: Math.sqrt(square / samples),
      spikes: spikes / samples,
    }
  }

  window.measure = async ({ scene, resume }) => {
    const w = innerWidth, h = innerHeight
    const wide = w >= 900 && h <= w * .7
    const limit = w < 800 ? 2048 : 4096
    const pending = []
    if (resume) {
      // Finish a resize and a quick footer visit after release. Neither
      // obsolete decode may win over the latest desktop Earth request.
      pending.push(gpu.prepare(3, false, 2048))
      gl.release()
      gpu.release()
      if (resident.size) throw Error('Offscreen maps still resident after release')
      pending.push(gpu.prepare(4, false, limit), gpu.prepare(scene, wide, limit))
    }
    await Promise.all([...pending, gl.prepare(scene, wide), gpu.prepare(scene, wide, limit)])
    if (resident.size !== (scene === 3 ? 3 : 1)) throw Error('Unexpected live map count ' + resident.size)
    for (const target of [current, canvas, sample.canvas]) {
      target.width = w
      target.height = h
    }
    const frames = []
    let first, motion
    for (const [seconds, travel, x, y] of [
      [0, 0, 0, 0],
      [1, 0, 0, 0],
      [Math.PI / .15, scene === 3 ? 1 : -.5, 1, -1],
      [Math.PI / .05, .5, -1, 1],
    ]) {
      const pose = { seconds, travel, x, y, compact: w <= 760 }
      gl.draw(scene, pose)
      const a = capture(current)
      if (context.isContextLost() || context.getError()) throw Error('WebGL capture failed')
      const encoder = device.createCommandEncoder()
      gpu.draw(scene, pose, encoder)
      device.queue.submit([encoder.finish()])
      const b = capture(canvas)
      frames.push({ scene, w, h, seconds, ...score(a, b) })
      if (seconds === 0) first = b
      if (seconds === 1) motion = score(first, b).mae
    }
    await device.queue.onSubmittedWorkDone()
    if (errors.length) throw Error(errors.join('\n'))
    return { frames, motion }
  }
  window.cleanup = () => {
    gpu.destroy()
    if (resident.size) throw Error('Maps still resident after teardown')
    gl.release()
    device.destroy()
  }
}

async function main() {
  const browser = process.env.WEBKIT === '1'
    ? await webkit.launch({ executablePath: process.env.WEBKIT_PATH })
    : await chromium.launch({ channel: 'chrome' })
  try {
    const page = await browser.newPage()
    const origin = 'https://sky.test'
    const errors = []
    page.on('pageerror', e => errors.push(e.message))
    page.on('console', m => {
      if (m.type() === 'error') errors.push(m.text())
    })
    await page.route('**/*', route => {
      const url = new URL(route.request().url())
      if (url.origin !== origin) return route.abort()
      if (url.pathname === '/') return route.fulfill({ contentType: 'text/html', body: '<title>Sky parity</title>' })
      const match = /^\/orbit\/([\w-]+\.(?:js|webp|wgsl|frag))$/.exec(url.pathname)
      if (!match) return route.abort()
      const source = ['sky-gpu.js', 'sky.wgsl'].includes(match[1]) ? 'orbit' : 'public/orbit'
      return route.fulfill({ path: path.resolve(__dirname, '../website', source, match[1]) })
    })
    await page.goto(origin)
    await page.evaluate(setup)
    const results = []
    // Keep one device. Swap scenes immediately, rotate, cross the crop
    // boundary, then resume Earth after an idle release at desktop size.
    for (const [width, height, scenes] of [
      [1440, 900, [3, 4]],
      [390, 844, [3, 4]],
      [901, 949, [3]],
      [900, 630, [3, 4]],
      [1440, 900, [3]],
    ]) {
      await page.setViewportSize({ width, height })
      for (const scene of scenes) {
        const resume = width === 1440 && scene === 3 && results.length > 0
        const { frames, motion } = await page.evaluate(args => window.measure(args), { scene, resume })
        assert(motion > 0.1, 'No terrain motion at ' + [scene, width, height, motion].join(' '))
        results.push(...frames)
      }
    }
    await page.evaluate(() => window.cleanup())
    assert.deepEqual(errors, [])
    const worst = key => results.reduce((a, b) => a[key] > b[key] ? a : b)
    console.log(results.length, 'sky frames. Worst mean, surface RMS, surface fraction over 16/255:',
      worst('mean').mean, worst('rms').rms, worst('spikes').spikes)
    const failed = results.filter(f => !(f.surface > .01 && f.mean < 1 && f.rms < 4 && f.spikes < .01))
    assert.equal(failed.length, 0, JSON.stringify(failed.slice(0, 4)))
  } finally {
    await browser.close()
  }
}

main().catch(error => {
  console.error(error)
  process.exitCode = 1
})
