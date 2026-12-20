// Compare the shipped WebGL and experimental WebGPU canvases before CSS scaling.
// Set DIFF=1 to save the worst pose, left to right: WebGL, WebGPU, 8x error.
const { chromium, webkit } = require('playwright')
const fs = require('node:fs')
const path = require('node:path')

async function compare({saveDiff, packedGL, studio}) {
  const { createGuideGL } = await import('/orbit/guide-gl.js')
  const createRenderer = packedGL ? (await import('/orbit/packed-gl.js')).createPackedGL :
    (await import('/orbit/guide-vgpu.js')).createGuideVGPU
  async function load(url) {
    const { instance } = await WebAssembly.instantiateStreaming(fetch(url))
    instance.exports.set_webgl(true)
    return instance.exports
  }
  const rig = await load('/production/guide.wasm')
  const experiment = await load('/orbit/guide.wasm')
  experiment.set_packed(true)
  const adapter = await navigator.gpu?.requestAdapter()
  if (!packedGL && (!adapter || adapter.info?.isFallbackAdapter)) throw Error('Hardware WebGPU required')
  const before = new OffscreenCanvas(1, 1)
  const after = new OffscreenCanvas(1, 1)
  const gl = before.getContext('webgl2', {
    alpha: true, depth: false, antialias: false, premultipliedAlpha: false,
    powerPreference: 'low-power', failIfMajorPerformanceCaveat: true,
  })
  if (!gl) throw Error('Hardware WebGL2 required')
  const render = await createGuideGL(gl)
  const candidate = await createRenderer(after, studio)
  const readback = new OffscreenCanvas(1, 1).getContext('2d', { willReadFrequently: true })

  // Match the worker's ImageBitmap handoff, including browser alpha conversion.
  function read(canvas, side) {
    if (canvas.width !== side || canvas.height !== side) throw Error('Unexpected canvas size')
    if (readback.canvas.width !== side) readback.canvas.width = readback.canvas.height = side
    const bitmap = canvas.transferToImageBitmap()
    readback.globalCompositeOperation = 'copy'
    readback.drawImage(bitmap, 0, 0)
    bitmap.close()
    const pixels = readback.getImageData(0, 0, side, side).data
    // getImageData returns straight RGBA. Compare the visible RGB over black,
    // plus the original alpha, so transparent edges count on any background.
    for (let i = 0; i < pixels.length; i += 4) {
      const alpha = pixels[i + 3] / 255
      for (let c = 0; c < 3; c++) pixels[i + c] *= alpha
    }
    return pixels
  }

  function score(a, b) {
    let visible = 0, delta = 0, large = 0, silhouette = 0
    for (let i = 0; i < a.length; i += 4) {
      if (!a[i + 3] && !b[i + 3]) continue
      visible++
      if (!!a[i + 3] !== !!b[i + 3]) silhouette++
      for (let c = 0; c < 4; c++) {
        const error = Math.abs(a[i + c] - b[i + c])
        delta += error
        if (error > 5) large++
      }
    }
    if (!visible) throw Error('Empty Wisp frame')
    return {
      coverage: visible * 4 / a.length,
      mae: delta / (visible * 4),
      outliers: large / (visible * 4),
      silhouette: silhouette / visible,
    }
  }

  function panel({ side, a, b }) {
    const canvas = document.createElement('canvas')
    canvas.width = 3 * side
    canvas.height = side
    const ctx = canvas.getContext('2d')
    const image = ctx.createImageData(canvas.width, side)
    for (let i = 0; i < a.length; i += 4) {
      const p = i + Math.floor(i / (4 * side)) * 8 * side
      const alpha = Math.abs(a[i + 3] - b[i + 3])
      for (let c = 0; c < 3; c++) {
        image.data[p + c] = a[i + c]
        image.data[p + 4 * side + c] = b[i + c]
        image.data[p + 8 * side + c] = 8 * Math.max(alpha, Math.abs(a[i + c] - b[i + c]))
      }
      for (let j = 0; j < 3; j++) image.data[p + j * 4 * side + 3] = 255
    }
    ctx.putImageData(image, 0, 0)
    return canvas.toDataURL().split(',')[1]
  }

  const frames = []
  let worst, hero, tick = 0
  try {
    // Step both Rust rigs at 60 Hz and sample eight moments per sequence.
    // Include odd-sized canvases, the small dock, dragging, release and dye.
    const sizes = [445, 480, 320, 160, 445, 480, 160, 480]
    for (const [sequence, cue] of [0, 1, 3, 6, -1, -1, -1, 0].entries()) {
      const side = sizes[sequence]
      for (let i = 0; i <= 105; i++, tick++) {
        const t = tick / 60
        const pose = [0, side, 1 / 60, cue, i / 60, Math.sin(3 * t), Math.cos(2 * t),
          Math.sin(4 * t) * 200, Math.cos(5 * t) * 100, sequence === 5, sequence === 7 ? 0xdd6543 : 0]
        const ptr = rig.draw(...pose)
        const next = experiment.draw(...pose)
        if (i % 15) continue
        // Allow WebGPU completion callbacks between submissions as in the worker.
        if (studio) await new Promise(requestAnimationFrame)
        render(rig.memory.buffer, ptr, side)
        candidate.render(experiment.memory.buffer, next, side)
        const a = read(before, side)
        const b = read(after, side)
        if (gl.getError() !== gl.NO_ERROR || (packedGL && after.getContext('webgl2').getError())) throw Error('WebGL error at frame ' + tick)
        const frame = { tick, cue, side, ...score(a, b) }
        frames.push(frame)
        if (tick === 30 && saveDiff) hero = panel({side, a, b})
        if (!worst || frame.mae > worst.frame.mae) worst = { a, b, side, frame }
      }
    }
    return { frames, hero, worst: worst.frame, png: saveDiff && panel(worst) }
  } finally {
    candidate.destroy()
  }
}

async function main() {
  const output = path.resolve(__dirname, '../../.build/wisp-vgpu')
  const packedGL = process.argv.includes('--gl')
  const studio = process.argv.includes('--studio')
  if (studio && packedGL) throw Error('Studio needs WebGPU')
  const prefix = studio ? 'studio-' : packedGL ? 'gl-' : ''
  const root = path.join(output, studio ? 'studio' : packedGL ? 'gl' : 'public')
  const script = packedGL ? 'packed-gl.js' : 'guide-vgpu.js'
  const browser = process.env.WEBKIT === '1'
    ? await webkit.launch({ executablePath: process.env.WEBKIT_PATH })
    : await chromium.launch({ channel: 'chrome' })
  try {
    const page = await browser.newPage()
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    page.on('console', (msg) => {
      if (msg.type() === 'error' || msg.type() === 'warning') console.error(msg.text())
      if (msg.type() === 'error') errors.push(msg.text())
    })
    await page.route('https://guide.test/', (route) =>
      route.fulfill({ contentType: 'text/html', body: '<title>Wisp parity</title>' }))
    const production = path.resolve(__dirname, '../../website/public/orbit')
    for (const [url, asset] of [
      ['/production/guide.wasm', path.join(production, 'guide.wasm')],
      ['/orbit/guide-gl.js', path.join(production, 'guide-gl.js')],
      ['/orbit/guide.wasm', path.join(root, 'orbit', 'guide.wasm')],
      ['/orbit/' + script, path.join(root, 'orbit', script)],
    ]) {
      fs.accessSync(asset)
      await page.route('https://guide.test' + url, (route) => route.fulfill({ path: asset }))
    }
    await page.goto('https://guide.test/')
    const { frames, worst, hero, png } = await page.evaluate(compare, {saveDiff: process.env.DIFF === '1', packedGL, studio})
    if (png) {
      fs.writeFileSync(path.join(output, prefix + 'hero.png'), Buffer.from(hero, 'base64'))
      fs.mkdirSync(output, { recursive: true })
      fs.writeFileSync(path.join(output, prefix + 'parity.png'), Buffer.from(png, 'base64'))
    }
    // Retain the public guide's per-pose bounds and guard the silhouette too.
    // Studio intentionally changes color and edge alpha, never geometry.
    const failures = frames.filter(f =>
      !(f.coverage > .02 && f.silhouette < .005 && (studio ? f.mae < 18 : f.mae < 1 && f.outliers < .01)))
    if (studio && !frames.some(f => f.mae > 1)) throw Error('Missing enhanced shading')
    console.log(JSON.stringify({
      poses: frames.length, failures: failures.length, errors: errors.length, worst,
      maxOutliers: Math.max(...frames.map((f) => f.outliers)),
      maxSilhouette: Math.max(...frames.map((f) => f.silhouette)),
    }))
    if (frames.length !== 64 || failures.length || errors.length) {
      throw Error('Wisp parity failed ' + JSON.stringify({ frames: failures.slice(0, 4), errors: errors.slice(0, 4) }))
    }
  } finally {
    await browser.close()
  }
}

main().catch((error) => {
  console.error(error)
  process.exitCode = 1
})
