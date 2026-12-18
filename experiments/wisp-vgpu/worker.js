// Load the release worker as a classic script. Its first pose, message
// protocol, simulation, bitmap transfer and non-Wisp renderers stay intact.
importScripts('/orbit/production-worker.js')
const prepareGL = prepareGPU
const paintGL = paint
const variant = 'vgpu'
const setupTimeoutMs = 2000
let wisp, preparing, selected, disabled, attemptedGL
async function fallback() {
  if (!gpu && !attemptedGL) {
    attemptedGL = true
    await prepareGL()
  }
}
// Adapter discovery and compilation can stall without rejecting. Give the
// release renderer a turn, and dispose any late result instead of adopting it.
async function startRenderer(target) {
  let timer, expired = false
  const setup = import('/orbit/guide-vgpu.js').then(async ({createGuideVGPU}) => {
    if (expired) return
    const renderer = await createGuideVGPU(target, variant === 'studio')
    if (expired) return renderer.destroy()
    return renderer
  })
  const deadline = new Promise((_, reject) => {
    timer = setTimeout(() => {
      expired = true
      reject(Error('Guide accelerator setup timed out'))
    }, setupTimeoutMs)
  })
  try {
    return await Promise.race([setup, deadline])
  } finally {
    clearTimeout(timer)
  }
}
async function prepare() {
  if (selected !== 0 || disabled) {
    await fallback()
    return
  }
  if (wisp) return
  try {
    const target = new OffscreenCanvas(1, 1)
    const renderer = await startRenderer(target)
    if (selected !== 0) return renderer.destroy()
    wisp = {target, ...renderer, frames: 0, variant}
    if (gpu) {
      gpu.gl.getExtension('WEBGL_lose_context')?.loseContext()
      gpu = null
      attemptedGL = false
      rig.set_webgl(false)
    }
    resize(context.canvas, 1)
    image = undefined
  } catch (error) {
    console.warn('Wisp accelerator unavailable', error)
    disabled = true
    await fallback()
  }
}
prepareGPU = () => {
  if (!preparing) {
    const actor = selected
    preparing = prepare().finally(() => {
      preparing = null
      if (actor !== selected) prepareGPU()
    })
  }
  return preparing
}
paint = (data) => {
  const changed = selected !== data.id
  selected = data.id
  if (wisp && selected !== 0) {
    wisp.destroy()
    wisp = undefined
    rig.set_packed(false)
  }
  if (!wisp) {
    if (output && changed) prepareGPU()
    return paintGL(data)
  }
  const {id, side, dt, cue, age, x, y, vx, vy, held, tint} = data
  rig.set_packed(true)
  resize(canvas, side)
  const ptr = rig.draw(id, side, dt, cue, age, x, y, vx, vy, held, tint || 0)
  try {
    wisp.render(rig.memory.buffer, ptr, side)
    output.transferFromImageBitmap(wisp.target.transferToImageBitmap())
    wisp.frames++
  } catch (error) {
    console.warn('Wisp accelerator lost', error)
    wisp.destroy()
    wisp = undefined
    disabled = true
    rig.set_packed(false)
    prepareGPU()
    paintGL({...data, dt: 0})
  }
}
