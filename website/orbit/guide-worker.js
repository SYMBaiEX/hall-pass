// Keep one simulation across both renderers. The first frame is available
// before the GPU program loads, and the page requests poses only after ACK.
let canvas, context, rig, image, output, gpu

async function prepareGPU() {
  // Only the public hero opts in. Keep the workspace's offline 2D path.
  try {
    const { createGuideGL } = await import('/orbit/guide-gl.js')
    const target = new OffscreenCanvas(1, 1)
    const gl = target.getContext('webgl2', {
      alpha: true,
      depth: false, // Only the intermediate geometry targets need depth.
      antialias: false,
      premultipliedAlpha: false,
      powerPreference: 'low-power',
      failIfMajorPerformanceCaveat: true,
    })
    if (!gl) return
    const render = await createGuideGL(gl)
    if (gl.isContextLost()) return
    // Keep the software path available for context loss without retaining
    // its full-size staging canvas or a view into the previous pixel buffer.
    resize(context.canvas, 1)
    image = undefined
    rig.set_webgl(true)
    gpu = { gl, render, target }
  } catch {
    // WebGL, shader compilation or the optional script may be unavailable.
    gpu = null
  }
}

function resize(target, side) {
  if (target.width !== side) target.width = target.height = side
}

function paint(data) {
  const { id, side, dt, cue, age, x, y, vx, vy, held } = data
  const draw = (seconds) => rig.draw(id, side, seconds, cue, age, x, y, vx, vy, held, data.tint || 0)
  resize(canvas, side)
  let ptr = draw(dt)
  if (gpu) {
    try {
      if (gpu.gl.isContextLost()) throw Error('Guide context lost')
      gpu.render(rig.memory.buffer, ptr, side)
      output.transferFromImageBitmap(gpu.target.transferToImageBitmap())
      return
    } catch {
      // Redraw the same pose without advancing the clock a second time.
      gpu = null
      rig.set_webgl(false)
      ptr = draw(0)
    }
  }
  // Rust can grow memory when changing character, invalidating a previous view.
  resize(context.canvas, side)
  if (image?.data.buffer !== rig.memory.buffer || image.data.byteOffset !== ptr || image.width !== side) {
    image = new ImageData(new Uint8ClampedArray(rig.memory.buffer, ptr, side * side * 4), side)
  }
  context.putImageData(image, 0, 0)
  if (output) output.transferFromImageBitmap(context.canvas.transferToImageBitmap())
}

self.onmessage = async ({ data }) => {
  try {
    if (data.canvas) {
      canvas = data.canvas
      const response = await fetch('/orbit/guide.wasm')
      const { instance } = await WebAssembly.instantiate(await response.arrayBuffer())
      rig = instance.exports
      if (
        data.accelerate &&
        rig.set_webgl &&
        typeof OffscreenCanvas !== 'undefined' &&
        typeof OffscreenCanvas.prototype.transferToImageBitmap === 'function'
      ) {
        try {
          output = canvas.getContext('bitmaprenderer')
        } catch {}
      }
      context = (output ? new OffscreenCanvas(1, 1) : canvas).getContext('2d')
      if (data.firstPose) paint(data.firstPose)
      self.postMessage(data.firstPose?.id ?? 'ready')
      if (output) prepareGPU()
      return
    }
    paint(data)
    self.postMessage(data.id)
  } catch {
    self.postMessage('fallback')
  }
}
