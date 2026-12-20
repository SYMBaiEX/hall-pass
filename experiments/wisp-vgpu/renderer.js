// Local experiment. vgpu owns the lifetime of the WebGPU device, buffers,
// targets and replayable commands. Use its native interop for the depth
// passes, indexed draw and exact presentation format of the worker canvas.
import { Device, createRenderBundle } from 'vgpu/core'
import { frameBudget } from './budget.mjs'
import studio from './studio.wgsl'
import guide from './guide.wgsl'
import materials from './material.wgsl'

const depthFormat = 'depth24plus'
const colorFormat = 'rgba8unorm'

function offsets(data, side) {
  // Mirror the contact and occlusion taps in orbit/guide-gl.js.
  const pairs = [
    [.009, 0], [0, .009], [.015, .015], [-.015, .015],
    [.038, .014], [-.014, .038], [.032, .061], [-.061, .032],
  ]
  const round = x => Math.sign(x) * Math.round(Math.abs(x))
  for (const [i, [x, y]] of pairs.entries()) {
    data.set([round(side*x), round(side*y), 1 / (.45 * Math.hypot(x,y))], 32 + i*4)
    const h = (i+1) * .011
    data.set([round(side*h*(-.46 + .23*Math.cos(i*2.4))), round(-.8*side*h), 1/h], 64 + i*4)
  }
  data[96] = side
}

export async function createGuideVGPU(canvas, enhanced = false) {
  const adapter = await navigator.gpu?.requestAdapter({powerPreference: 'low-power'})
  if (!adapter || adapter.info?.isFallbackAdapter) throw Error('Wisp needs a hardware WebGPU adapter')
  const device = new Device(await adapter.requestDevice({label: 'Wisp'}), adapter.info)
  try {
    return await initialize(device, canvas, enhanced)
  } catch (error) {
    device.destroy()
    throw error
  }
}

async function initialize(device, canvas, enhanced) {
  const gpu = device.gpu
  const budget = frameBudget(enhanced)
  let failure
  gpu.lost.then(info => { failure = Error('Wisp device lost: ' + info.message) })
  gpu.addEventListener('uncapturederror', event => { failure = Error(event.error.message) })
  const format = navigator.gpu.getPreferredCanvasFormat()
  const module = gpu.createShaderModule({code: guide + '\n' + materials + '\n' + studio})
  const pipeline = (name, depthCompare) => {
    const mesh = name === 'mesh'
    return gpu.createRenderPipelineAsync({
      label: name, layout: 'auto',
      vertex: {
        module, entryPoint: mesh ? 'vertex' : 'screen',
        buffers: mesh ? [{arrayStride: 8, attributes: [
          {shaderLocation: 0, offset: 0, format: 'uint16x4'},
        ]}] : [],
      },
      primitive: {frontFace: 'cw'},
      fragment: {module, entryPoint: name, targets: [{format: name === 'finish' ? format : colorFormat}]},
      depthStencil: depthCompare && {format: depthFormat, depthCompare, depthWriteEnabled: true},
    })
  }
  const [mesh, pearl, visor, contact, finish] = await Promise.all([
    pipeline('mesh', 'greater-equal'), pipeline('pearl', 'greater-equal'),
    pipeline('visor', 'always'), pipeline('contact'), pipeline('finish'),
  ])

  const context = canvas.getContext('webgpu')
  context.configure({device: gpu, format, alphaMode: 'premultiplied'})
  const params = new Float32Array(108)
  const buffer = (size, usage) => device.createBuffer({size, usage: [usage, 'copy_dst']})
  const uniform = buffer(params.byteLength, 'uniform')
  const group = (pass, inputs) => gpu.createBindGroup({
    layout: pass.getBindGroupLayout(0),
    entries: Object.entries({0: {buffer: uniform.gpu}, ...inputs})
      .map(([binding, resource]) => ({binding: Number(binding), resource})),
  })
  function bundle(pass, inputs, depth, record) {
    const bindings = group(pass, inputs)
    return createRenderBundle(device, {
      colorFormats: [pass === finish ? format : colorFormat],
      depthStencilFormat: depth ? depthFormat : undefined,
      record(commands) {
        commands.setPipeline(pass)
        commands.setBindGroup(0, bindings, [])
        if (record) record(commands)
        else commands.draw(3)
      },
    })
  }

  // A change of expression or gaze does not change mesh connectivity.
  // Only the packed xyz stream and the scene uniforms move each frame.
  let layout, revision, targets
  function geometry(memory, count, index, total, tags, colors) {
    const positions = buffer(count*12, 'storage')
    const attributes = buffer(count*8, 'vertex')
    const indices = buffer((total*2+3) & ~3, 'index')
    const info = new Uint16Array(memory, tags, count*4)
    let colorCount = 1
    for (let j = 0; j < info.length; j += 4) {
      if (info[j+2] === 0) colorCount = Math.max(colorCount, info[j+3]+1)
    }
    const thread = buffer(colorCount*12, 'storage')
    if (colorCount > 1) thread.write(new Float32Array(memory, colors, colorCount*3))
    attributes.write(info)
    const elements = new Uint16Array(memory, index, total)
    if (total % 2) {
      const aligned = new Uint16Array(total+1)
      aligned.set(elements)
      indices.write(aligned)
    } else indices.write(elements)
    const command = bundle(mesh, {4: {buffer: positions.gpu}, 5: {buffer: thread.gpu}}, true, b => {
      b.setVertexBuffer(0, attributes)
      b.gpu.setIndexBuffer(indices.gpu, 'uint16')
      b.gpu.drawIndexed(total)
    })
    return {
      positions, command,
      destroy() { for (const b of [positions, attributes, indices, thread]) b.destroy() },
    }
  }

  const face = bundle(pearl, {}, true)
  function resize(side) {
    canvas.width = canvas.height = side
    offsets(params, side)
    const texture = format => device.createTexture({
      format, kind: '2d', size: [side,side], usage: ['render_attachment','texture_binding'],
    })
    const layer = () => ({color: texture(colorFormat), depth: texture(depthFormat)})
    const solid = layer(), glass = layer()
    const read = target => ({1: target.color.view, 2: target.depth.view})
    const project = (source, scratch) => ({
      contact: [bundle(contact, read(source), false)],
      finish: [bundle(finish, {1: source.color.view, 3: scratch.color.view}, false)],
      scratch: scratch.color.view,
    })
    return {
      side, solid, glass,
      visor: [bundle(visor, read(solid), true)],
      bare: project(solid, glass), helmet: project(glass, solid),
      destroy() {
        for (const t of [solid, glass]) { t.color.destroy(); t.depth.destroy() }
      },
    }
  }
  function paint(encoder, view, commands, depth) {
    const pass = encoder.beginRenderPass({
      colorAttachments: [{view, loadOp: 'clear', storeOp: 'store'}],
      depthStencilAttachment: depth && {
        view: depth, depthClearValue: 0, depthLoadOp: 'clear', depthStoreOp: 'store',
      },
    })
    if (commands.length) pass.executeBundles(commands)
    pass.end()
  }
  function render(memory, ptr, side) {
    if (failure) throw failure
    const [xyz, count, index, total, tags, scene, version] = new Uint32Array(memory, ptr, 7)
    if (side !== targets?.side) {
      targets?.destroy()
      targets = resize(side)
    }
    if (revision !== version) {
      layout?.destroy()
      layout = total ? geometry(memory, count, index, total, tags, scene + 160) : null
      revision = version
    }
    const source = new Float32Array(memory, scene, 40)
    params.set(source.subarray(0,32))
    params.set(source.subarray(32),100)
    params[97] = budget.quality()
    uniform.write(params)
    const commands = []
    if (layout) {
      layout.positions.write(new Float32Array(memory, xyz, count*3))
      commands.push(layout.command)
    }
    if (source[7]) commands.push(face)
    const {solid, glass} = targets
    const encoder = gpu.createCommandEncoder()
    paint(encoder, solid.color.view, commands, solid.depth.view)
    if (source[3]) paint(encoder, glass.color.view, targets.visor, glass.depth.view)
    const resolve = source[3] ? targets.helmet : targets.bare
    paint(encoder, resolve.scratch, resolve.contact)
    paint(encoder, context.getCurrentTexture().createView(), resolve.finish)
    gpu.queue.submit([encoder.finish()])
    if (enhanced) budget.submitted(gpu.queue)
  }
  return {
    render, quality: budget.quality,
    destroy() {
      context.unconfigure()
      device.destroy()
    },
  }
}
