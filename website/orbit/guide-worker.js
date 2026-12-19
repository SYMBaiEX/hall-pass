// Keep one simulation across both renderers. The first frame is available
// before the GPU program loads, and the page requests poses only after ACK.
let canvas, context, rig, image, output, gpu

let orbit, opening, abort, deadline, selected, glStarted
function fallback(error) {
  if (!abort || abort.signal.aborted) return
  clearTimeout(deadline)
  abort.abort()
  orbit = opening = null
  rig?.set_packed?.(false)
  self.postMessage({sky: 'fallback'})
  console.warn('Switching to the WebGL renderer', error)
  if (rig && output) prepareGPU()
}

function startOrbit(target) {
  abort = new AbortController()
  deadline = setTimeout(() => fallback(Error('GPU initialization timed out')), 2500)
  opening = Promise.all([
    import('/orbit/shared-gpu.js'),
    navigator.gpu?.requestAdapter({powerPreference: 'low-power'}),
  ])
    .then(([module, adapter]) => module.createOrbit(adapter, fallback, abort.signal, target))
    .then(shared => {
      if (abort.signal.aborted) return
      orbit = shared
      clearTimeout(deadline)
      if (!selected) startWisp()
    }).catch(fallback)
}

function startWisp() {
  if (!orbit) return
  clearTimeout(deadline)
  deadline = setTimeout(() => fallback(Error('Guide setup timed out')), 2500)
  orbit.startGuide().then(() => clearTimeout(deadline))
}

async function prepareGPU() {
  if (glStarted || gpu) return
  glStarted = true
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

function paintLegacy(data) {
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

// A transferred canvas can't change its context type. Keep the existing
// bitmap surface for the first pose, other actors, and device recovery.
// Switch only after the replacement has produced its first frame.
let direct = false
function present(useDirect) {
  if (direct === useDirect) return
  direct = useDirect
  if (direct) resize(canvas, 1)
  self.postMessage({direct})
}

function paint(data) {
  if (data.voiceMs !== undefined) rig.speech_seek?.(data.voiceMs)
  if (selected !== data.id) {
    selected = data.id
    if (opening && selected === 0) startWisp()
    else if (output && selected !== 0) prepareGPU()
  }
  if (orbit && output) {
    try {
      if (orbit.render(data, rig)) {
        present(true)
        if (gpu) {
          gpu.gl.getExtension('WEBGL_lose_context')?.loseContext()
          gpu = null
          glStarted = false
          rig.set_webgl(false)
        }
        if (image) {
          resize(context.canvas, 1)
          image = undefined
        }
        return
      }
    } catch (error) {
      fallback(error)
      // The rig may have advanced before submission failed.
      if (!selected) data = {...data, dt: 0}
    }
  }
  if (opening) rig.set_packed(false)
  paintLegacy(data)
  present(false)
}

// Use the worker's existing Wasm instance. Audio preparation is independent
// of the render ACK, and a failed clip must never disable the guide.
function prepareSpeech({voice, id, text, audible}) {
  try {
    if (rig?.speech_prepare) {
      const ptr = rig.speech_input()
      const input = new Uint8Array(rig.memory.buffer, ptr, 4096)
      const {written} = new TextEncoder().encodeInto(text, input)
      const duration = rig.speech_prepare(id, written, audible)
      const samples = audible
        ? new Int16Array(rig.memory.buffer, rig.speech_pcm(), rig.speech_len()).slice()
        : null
      self.postMessage({voice, duration, samples}, samples ? [samples.buffer] : [])
      return
    }
  } catch {}
  self.postMessage({voice, duration:0})
}

self.onmessage = async ({ data }) => {
  if (data.voice) return prepareSpeech(data)
  try {
    if (data.sky) {
      if (data.sky === 'cancel') return fallback(Error('Sky setup timed out'))
      await opening
      if (data.sky === 'release') orbit?.releaseSky()
      else {
        try {
          if (orbit) await orbit.prepareSky(data)
        } catch (error) { fallback(error) }
      }
      return
    }
    if (data.canvas) {
      if (data.sharedTarget) startOrbit(data.sharedTarget)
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
      if (opening && (!output || !rig.set_packed)) fallback(Error('Incompatible guide renderer'))
      if (data.firstPose) paint(data.firstPose)
      self.postMessage(data.firstPose?.id ?? 'ready')
      if (output && !opening) prepareGPU()
      return
    }
    paint(data)
    self.postMessage(data.id)
  } catch {
    self.postMessage('fallback')
  }
}
