// A page owns one low-power device. Only the visible scene holds map textures.
// The guide worker drives both surfaces with the same pose and a single submit.
import { createGuideGPU } from './guide-gpu.js'
import { createSkyGPU } from './sky-gpu.js'
import { frameBudget } from './frame-budget.js'

export async function createOrbit(adapter, onFailure, signal, target) {
  if (signal.aborted || !adapter || adapter.info?.isFallbackAdapter) throw Error('No hardware WebGPU')
  const device = await adapter.requestDevice({label: 'Hall Pass orbit'})
  const budget = frameBudget(true)
  let sky, surface, guide, preparing, ticket, drawing, prepared, presented
  const counters = { earth: 0, moon: 0, wisp: 0, submits: 0, joint: 0 }
  const fail = error => { if (!signal.aborted) onFailure(error) }
  device.lost.then(fail)
  device.addEventListener('uncapturederror', e => fail(e.error))
  function destroy() {
    sky?.destroy()
    guide?.destroy()
    device.destroy()
  }
  if (signal.aborted) {
    destroy()
    throw Error('Orbit cancelled')
  }
  signal.addEventListener('abort', destroy, {once: true})

  function startGuide() {
    preparing ??= createGuideGPU(device, target).then(value => {
      if (signal.aborted) value.destroy()
      else guide = value
    }).catch(fail)
    return preparing
  }

  function releaseSky() {
    ticket = prepared = undefined
    sky?.release()
    if (surface) surface.width = surface.height = 1
  }

  let creating
  async function prepareSky(request) {
    const {scene, wide, limit, serial} = request
    ticket = serial
    prepared = undefined
    if (request.surface) {
      surface = request.surface
      creating = createSkyGPU(device, surface)
    }
    if (!sky) sky = await creating
    if (ticket !== serial || signal.aborted) return
    await sky.prepare(scene, wide, limit)
    if (ticket === serial && !signal.aborted) {
      prepared = serial
      self.postMessage({sky: 'ready', serial})
    }
  }

  function render(data, rig) {
    const {side, camera, id} = data
    const wisp = id === 0 && guide
    const planet = camera && camera.serial === prepared
    if (!wisp && drawing) guide.release()
    drawing = !!wisp
    if (!wisp && !planet) return false
    const encoder = device.createCommandEncoder()
    if (planet) {
      if (surface.width !== camera.w || surface.height !== camera.h) {
        surface.width = camera.w
        surface.height = camera.h
      }
      sky.draw(camera.scene, camera, encoder)
    }
    if (wisp) {
      const {dt, cue, age, x, y, vx, vy, held, tint} = data
      rig.set_packed(true)
      const ptr = rig.draw(id, side, dt, cue, age, x, y, vx, vy, held, tint || 0)
      guide.draw(rig.memory.buffer, ptr, side, encoder, budget.quality())
    }
    device.queue.submit([encoder.finish()])
    budget.submitted(device.queue)
    if (wisp) {
      counters.wisp++
      if (planet) counters.joint++
    }
    if (planet) {
      counters[camera.scene === 3 ? 'earth' : 'moon']++
      if (presented !== prepared) {
        presented = prepared
        self.postMessage({sky: 'painted', serial: presented})
      }
    }
    counters.submits++
    return !!wisp
  }
  return {
    startGuide, prepareSky, releaseSky, render, counters, quality: budget.quality,
    get skyCanvas() { return surface },
  }
}
