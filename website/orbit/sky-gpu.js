// Public Earth and Moon passes. The worker owns the WebGPU device, presentation
// clock, canvas dimensions and the command encoder shared with the guide.
export async function createSkyGPU(device, canvas) {
  const context = canvas.getContext('webgpu')
  if (!context) throw Error('Sky WebGPU context unavailable')
  const format = navigator.gpu.getPreferredCanvasFormat()
  const { queue } = device
  const camera = new Float32Array(8)
  const uniform = device.createBuffer({
    size: camera.byteLength,
    usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
  })
  const globe = device.createSampler({
    addressModeU: 'repeat', magFilter: 'linear', minFilter: 'linear', mipmapFilter: 'linear',
  })
  const repeat = device.createSampler({
    addressModeU: 'repeat', addressModeV: 'repeat', magFilter: 'linear', minFilter: 'linear',
  })

  // Reproduce the film grain and the star positions from renderer.js.
  const grain = device.createTexture({
    size: [256, 256], format: 'rgba8unorm',
    usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST,
  })
  const noise = new Uint8Array(256 * 256 * 4)
  let seed = 9519
  for (let i = 0; i < noise.length; i++) {
    seed = (seed * 16807) % 2147483647
    noise[i] = seed & 255
  }
  queue.writeTexture({ texture: grain }, noise, { bytesPerRow: 1024 }, [256, 256])

  let module, current, destroyed = false
  const encoded = new Map()
  const pipelines = new Map()
  const fetchAsset = async path => {
    const response = await fetch('/orbit/' + path)
    if (!response.ok) throw Error('Missing orbital asset ' + path)
    return response
  }
  function pipeline(entryPoint, target) {
    const key = entryPoint + target
    if (!pipelines.has(key)) {
      module ??= fetchAsset('sky.wgsl').then(r => r.text()).then(code => device.createShaderModule({ code }))
      pipelines.set(key, module.then(shader => device.createRenderPipelineAsync({
        layout: 'auto',
        vertex: { module: shader, entryPoint: 'screen' },
        fragment: { module: shader, entryPoint, targets: [{ format: target }] },
      })))
    }
    return pipelines.get(key)
  }

  // Render directly from one mip into the next. No staging canvas, CPU
  // readback, or extra full-size RGBA texture for the R8 and RG8 maps.
  function downsample(encoder, texture, filter) {
    let source = texture.createView({ mipLevelCount: 1 })
    for (let i = 1; i < texture.mipLevelCount; i++) {
      const view = texture.createView({ baseMipLevel: i, mipLevelCount: 1 })
      const group = device.createBindGroup({
        layout: filter.getBindGroupLayout(0),
        entries: [{ binding: 3, resource: globe }, { binding: 4, resource: source }],
      })
      const pass = encoder.beginRenderPass({
        colorAttachments: [{ view, loadOp: 'clear', storeOp: 'store' }],
      })
      pass.setPipeline(filter)
      pass.setBindGroup(0, group)
      pass.draw(3)
      pass.end()
      source = view
    }
  }

  // Overlap decoding of the cropped desktop tiles with upload. For the
  // much larger whole-planet maps decode only one bitmap at a time.
  let uploads = Promise.resolve()
  async function load(state, name, storage) {
    if (!encoded.has(name)) encoded.set(name, fetchAsset(name + '.webp').then(r => r.blob()))
    const source = await encoded.get(name)
    if (state !== current) return
    const image = state.windowed ? await createImageBitmap(source) : null
    const result = uploads.then(() => upload(state, image, source, storage))
    // Forward failure to the requesting scene without blocking the next one
    // or retaining the last texture through the queue.
    uploads = result.then(() => {}, () => {})
    return result
  }

  async function upload(state, image, source, storage) {
    let resized
    try {
      if (state !== current) return
      image ??= await createImageBitmap(source)
      if (state !== current) return
      if (image.width > state.limit) {
        resized = await createImageBitmap(image, {
          resizeWidth: state.limit,
          resizeHeight: Math.round(state.limit * image.height / image.width),
        })
      }
      if (state !== current) return
      const bitmap = resized || image
      const size = [bitmap.width, bitmap.height]
      const texture = device.createTexture({
        size, format: storage,
        mipLevelCount: 1 + Math.floor(Math.log2(Math.max(...size))),
        usage: GPUTextureUsage.COPY_DST | GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.RENDER_ATTACHMENT,
      })
      state.textures.push(texture)
      // Bound the browser's upload scratch space to one strip (<= 2 MiB
      // at 4096 px). Waiting here yields to the guide between strips.
      const rows = 128
      for (let y = 0; y < bitmap.height; y += rows) {
        const origin = [0, y]
        const extent = [bitmap.width, Math.min(rows, bitmap.height - y)]
        queue.copyExternalImageToTexture({ source: bitmap, origin }, { texture, origin }, extent)
        await queue.onSubmittedWorkDone()
        if (state !== current) return
      }
      return texture
    } finally {
      resized?.close()
      image?.close()
    }
  }

  async function prepareMaps(state) {
    const maps = state.scene === 4 ? ['moonrise']
      : state.windowed ? ['day-detail', 'lights-detail', 'clouds-detail'] : ['day', 'night', 'clouds']
    const storage = ['rgba8unorm', state.windowed ? 'rg8unorm' : 'rgba8unorm', 'r8unorm']
    const [program, textures, filters] = await Promise.all([
      pipeline(state.scene === 4 ? 'moon' : 'earth', format),
      Promise.all(maps.map((name, i) => load(state, name, storage[i]))),
      Promise.all(maps.map((_, i) => pipeline('downsample', storage[i]))),
    ])
    if (state !== current) return
    const encoder = device.createCommandEncoder()
    textures.forEach((texture, i) => downsample(encoder, texture, filters[i]))
    queue.submit([encoder.finish()])

    const entries = [{ buffer: uniform }, grain.createView(), repeat, globe, ...textures.map(t => t.createView())]
    const group = device.createBindGroup({
      layout: program.getBindGroupLayout(0),
      entries: entries.map((resource, binding) => ({ binding, resource })),
    })
    const commands = device.createRenderBundleEncoder({ colorFormats: [format] })
    commands.setPipeline(program)
    commands.setBindGroup(0, group)
    commands.draw(3)
    state.commands = [commands.finish()]
    // Both shaders cover the canvas and write alpha 1. Avoid a second
    // browser pass to force opaque alpha before presentation.
    context.configure({ device, format, alphaMode: 'premultiplied' })
  }

  function release() {
    if (!current) return
    for (const texture of current.textures) texture.destroy()
    current = undefined
    context.unconfigure()
  }

  return {
    async prepare(scene, wide = false, limit = 4096) {
      if (destroyed || (scene !== 3 && scene !== 4)) throw Error('Unavailable sky scene')
      limit = Math.min(limit, device.limits.maxTextureDimension2D)
      const windowed = scene === 3 && wide && limit >= 4096
      if (current?.scene !== scene || current.windowed !== windowed || current.limit !== limit) {
        release()
        current = { scene, windowed, limit, textures: [] }
        current.ready = prepareMaps(current)
      }
      const state = current
      try {
        await state.ready
      } catch (error) {
        if (state !== current) return
        release()
        throw error
      }
    },
    draw(scene, { seconds = 0, travel = 0, x = 0, y = 0, compact = false }, encoder) {
      if (current?.scene !== scene || !current.commands) throw Error('Unprepared sky scene')
      camera[0] = canvas.width
      camera[1] = canvas.height
      camera[2] = x
      camera[3] = y
      camera[4] = seconds
      camera[5] = travel
      camera[6] = +compact
      camera[7] = +current.windowed
      queue.writeBuffer(uniform, 0, camera)
      const pass = encoder.beginRenderPass({
        colorAttachments: [{ view: context.getCurrentTexture().createView(), loadOp: 'clear', storeOp: 'store' }],
      })
      pass.executeBundles(current.commands)
      pass.end()
    },
    release,
    destroy() {
      release()
      destroyed = true
      grain.destroy()
      uniform.destroy()
      encoded.clear()
      pipelines.clear()
    },
  }
}
