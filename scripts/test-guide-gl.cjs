// Run after sh website/sync.sh. Compare the actual Rust fallback with the
// WebGL path frame by frame, without a screenshot baseline or a web server.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const path = require('node:path')

async function compare() {
  const { createGuideGL } = await import('/orbit/guide-gl.js')
  const module = await WebAssembly.compileStreaming(fetch('/orbit/guide.wasm'))
  const cpu = new WebAssembly.Instance(module).exports
  const gpu = new WebAssembly.Instance(module).exports
  const gl = new OffscreenCanvas(1, 1).getContext('webgl2', {
    alpha: true,
    depth: false,
    antialias: false,
    premultipliedAlpha: false,
  })
  if (!gl) throw Error('Parity test requires WebGL2')
  const render = await createGuideGL(gl)
  gpu.set_webgl(true)
  let uploads = 0, vertexStores = 0, targetAllocations = 0, resizes = 0, previousSize
  const allocate = gl.texImage2D.bind(gl)
  gl.texImage2D = (...args) => {
    targetAllocations++
    allocate(...args)
  }
  const upload = gl.bufferData.bind(gl)
  gl.bufferData = (target, ...args) => {
    if (target === gl.ELEMENT_ARRAY_BUFFER) uploads++
    if (target === gl.ARRAY_BUFFER) vertexStores++
    upload(target, ...args)
  }
  const frames = []
  for (const [id, actor] of ['Wisp', 'Kip', 'Luma', 'Byte', 'Puff', 'Sol'].entries()) {
    // Simulate repeated resizing and character swaps on a single worker.
    for (const [i, cue] of [0, 1, 3, 6, 6, -1, 1, 3].entries()) {
      const side = i === 7 ? 160 : 480
      if (side !== previousSize) resizes++
      previousSize = side
      const args = [
        id,
        side,
        1 / 60,
        cue,
        i * 0.2,
        -Math.sin(i * 0.5),
        Math.cos(i * 0.44),
        Math.sin(i * 0.6) * 200,
        Math.sin(i * 0.1) * 100,
        i === 4,
        i === 5 ? 0xdd6543 : 0,
      ]
      const ptr = cpu.draw(...args)
      const reference = new Uint8Array(cpu.memory.buffer, ptr, side * side * 4)
      const mesh = gpu.draw(...args)
      render(gpu.memory.buffer, mesh, side)
      const result = new Uint8Array(reference.length)
      gl.readPixels(0, 0, side, side, gl.RGBA, gl.UNSIGNED_BYTE, result)
      if (gl.getError() !== gl.NO_ERROR) throw Error('WebGL error on ' + actor)
      // Ignore empty background. WebGL reads bottom-up, Rust writes top-down.
      let visible = 0,
        delta = 0,
        large = 0
      for (let y = 0; y < side; y++) {
        for (let x = 0; x < side; x++) {
          const a = (y * side + x) * 4
          const b = ((side - 1 - y) * side + x) * 4
          if (!reference[a + 3] && !result[b + 3]) continue
          visible++
          for (let c = 0; c < 4; c++) {
            const d = Math.abs(reference[a + c] - result[b + c])
            delta += d
            if (d > 5) large++
          }
        }
      }
      frames.push({
        actor,
        i,
        coverage: visible / (side * side),
        mae: delta / (visible * 4),
        outliers: large / (visible * 4),
      })
    }
  }
  if (uploads < 6 || uploads > frames.length / 2) throw Error('Unexpected index uploads ' + uploads)
  // One position and one material store per layout. Repeated poses update
  // those stores. A resize needs two color buffers and their depth buffers.
  if (vertexStores > 2 * uploads) throw Error('Guide reallocates vertex buffers between topology changes')
  if (targetAllocations > 4 * resizes) throw Error('Guide created extra render targets across resizes')
  return frames
}

// Force a real GL loss immediately after the first GPU frame transfers.
// Capture the following software frame before any browser alpha conversion.
const lossProbe = `
let lost = false
const get = OffscreenCanvas.prototype.getContext
OffscreenCanvas.prototype.getContext = function(type, options) {
  const ctx = get.call(this, type, { ...options, failIfMajorPerformanceCaveat: false })
  if (type === 'webgl2' && ctx) {
    const transfer = this.transferToImageBitmap.bind(this)
    this.transferToImageBitmap = () => {
      const bitmap = transfer()
      ctx.getExtension('WEBGL_lose_context').loseContext()
      lost = true
      return bitmap
    }
  }
  if (type === '2d' && ctx) {
    const put = ctx.putImageData.bind(ctx)
    ctx.putImageData = (image, ...args) => {
      put(image, ...args)
      if (lost) self.postMessage(image.data)
    }
  }
  return ctx
}
`

async function checkLoss() {
  const module = await WebAssembly.compileStreaming(fetch('/orbit/guide.wasm'))
  const cpu = new WebAssembly.Instance(module).exports
  const worker = new Worker('/orbit/guide-worker.js')
  const canvas = document.createElement('canvas').transferControlToOffscreen()
  const pose = { id: 0, side: 160, dt: 1 / 60, cue: 3, age: 0, x: 0.4, y: 0.2, vx: 80, vy: 40, held: false }
  try {
    await new Promise((resolve, reject) => {
      const timeout = setTimeout(() => reject(Error('No software recovery after context loss')), 5000)
      let frame
      worker.onerror = (e) => reject(Error(e.message))
      worker.onmessage = ({ data }) => {
        if (data instanceof Uint8ClampedArray) {
          frame = data
          return
        }
        if (data !== pose.id) return reject(Error('Unexpected worker response ' + data))
        const { id, side, dt, cue, age, x, y, vx, vy, held } = pose
        const ptr = cpu.draw(id, side, dt, cue, age, x, y, vx, vy, held, 0)
        if (frame) {
          clearTimeout(timeout)
          const reference = new Uint8Array(cpu.memory.buffer, ptr, pose.side ** 2 * 4)
          if (frame.length !== reference.length || frame.some((v, i) => v !== reference[i])) {
            return reject(Error('Fallback skipped a pose or reset the rig'))
          }
          return resolve()
        }
        pose.age += pose.dt
        requestAnimationFrame(() => worker.postMessage(pose))
      }
      worker.postMessage({ canvas, firstPose: pose, accelerate: true }, [canvas])
    })
  } finally {
    worker.terminate()
  }
}

async function main() {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  try {
    const page = await browser.newPage()
    await page.route('https://guide.test/', (route) =>
      route.fulfill({ contentType: 'text/html', body: '<title>Guide</title>' }),
    )
    for (const file of ['guide.wasm', 'guide-gl.js']) {
      await page.route('https://guide.test/orbit/' + file, (route) =>
        route.fulfill({
          path: path.resolve(__dirname, '../website/public/orbit', file),
        }),
      )
    }
    const worker = require('node:fs').readFileSync(
      path.resolve(__dirname, '../website/public/orbit/guide-worker.js'),
      'utf8',
    )
    await page.route('https://guide.test/orbit/guide-worker.js', (route) =>
      route.fulfill({
        contentType: 'text/javascript',
        body: lossProbe + worker,
      }),
    )
    await page.goto('https://guide.test/')
    await page.evaluate(checkLoss)
    console.log('Guide recovered from GL loss without skipping a pose.')
    const frames = await page.evaluate(compare)
    for (const frame of frames) {
      // Subpixel triangle edge coverage differs between CPU and GPU drivers.
      assert(frame.coverage > 0.02 && frame.mae < 1 && frame.outliers < 0.01, JSON.stringify(frame))
    }
    console.log(
      'Guide GPU parity passed for %d poses. Worst visible-channel mean error %s/255.',
      frames.length,
      Math.max(...frames.map((f) => f.mae)).toFixed(3),
    )
  } finally {
    await browser.close()
  }
}

main().catch((error) => {
  console.error(error)
  process.exitCode = 1
})
