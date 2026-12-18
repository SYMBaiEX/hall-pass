// One full-screen triangle. The fragment shader projects the planet, samples
// geographic maps and shades the atmosphere at each point on the viewing ray.
const vertex = `#version 300 es
void main() {
  vec2 pos = vec2(gl_VertexID == 1 ? 3. : -1., gl_VertexID == 2 ? 3. : -1.);
  gl_Position = vec4(pos, 0., 1.);
}`

async function compile(gl) {
  const response = await fetch('/orbit/planet.frag')
  if (!response.ok) throw new Error('Missing orbital shader')
  const program = gl.createProgram()
  for (const [kind, source] of [
    [gl.VERTEX_SHADER, vertex],
    [gl.FRAGMENT_SHADER, await response.text()],
  ]) {
    const shader = gl.createShader(kind)
    gl.shaderSource(shader, source)
    gl.compileShader(shader)
    gl.attachShader(program, shader)
    gl.deleteShader(shader)
  }
  gl.linkProgram(program)
  // Send the link command to the GPU while the maps decode. Reading link
  // status or uniform locations here would block the browser until it finishes.
  gl.flush()
  return program
}

function bindProgram(gl, program, textures) {
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    throw new Error(
      gl
        .getAttachedShaders(program)
        .map((shader) => gl.getShaderInfoLog(shader))
        .join(' ') + gl.getProgramInfoLog(program),
    )
  }
  gl.useProgram(program)
  const uniforms = {}
  for (const key of ['resolution', 'framing', 'compact', 'scene', 'look', 'travel', 'received', 'seconds', 'earthWindow']) {
    uniforms[key] = gl.getUniformLocation(program, key)
  }
  textures.forEach((name, unit) => gl.uniform1i(gl.getUniformLocation(program, name), unit))
  return uniforms
}

export async function createRenderer(canvas) {
  const gl = canvas.getContext('webgl2', {
    alpha: false,
    depth: false,
    antialias: false,
    powerPreference: 'low-power',
  })
  if (!gl) throw new Error('WebGL 2 unavailable')
  let compilation, uniforms
  let width, height, lastScene, lastCompact, lastTravel
  const textures = ['albedo', 'lights', 'clouds', 'lunar', 'elevation', 'lunarPlate', 'noiseMap']
  const target = gl.TEXTURE_2D
  const bind = (unit) => gl.activeTexture(gl.TEXTURE0 + unit)
  const slots = []
  function reset(unit) {
    bind(unit)
    if (slots[unit]) gl.deleteTexture(slots[unit])
    slots[unit] = gl.createTexture()
    gl.bindTexture(target, slots[unit])
    gl.texParameteri(target, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR)
    if (textures[unit] !== 'noiseMap') gl.texParameteri(target, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE)
    // WebGL requires complete samplers even for the inactive scene.
    gl.texImage2D(target, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, null)
  }
  textures.forEach((_, unit) => reset(unit))
  const noise = new Uint8Array(256 * 256 * 4)
  let seed = 9519
  for (let i = 0; i < noise.length; ++i) {
    seed = (seed * 16807) % 2147483647
    noise[i] = seed & 255
  }
  gl.texImage2D(target, 0, gl.RGBA, 256, 256, 0, gl.RGBA, gl.UNSIGNED_BYTE, noise)
  gl.texParameteri(target, gl.TEXTURE_MIN_FILTER, gl.LINEAR)

  const maps = ['day', 'night', 'clouds', 'moon', 'relief', 'moonrise']
  const encoded = new Map()
  const loaded = new Map()
  const earthMaps = [0, 1, 2]
  const detailMaps = ['day-detail', 'lights-detail', 'clouds-detail']
  const maxSize = gl.getParameter(gl.MAX_TEXTURE_SIZE)
  const textureLimit = () => Math.min(maxSize, innerWidth < 800 ? 2048 : 4096)
  let earthWindow = false, earthLimit = 0
  async function download(name) {
    const response = await fetch('/orbit/' + name + '.webp')
    if (!response.ok) throw Error('Missing orbital map')
    return response.blob()
  }
  async function load(unit, windowed, limit) {
    // The GPU retains its own mip chain. Release the CPU-side decode as
    // soon as the upload finishes, including when the context is lost.
    const slot = slots[unit]
    // The desktop flyover has its own native-detail geographic tiles.
    // Keep only encoded data for the other aspect ratio across rotations.
    const name = windowed ? detailMaps[unit] : maps[unit]
    if (!encoded.has(name)) encoded.set(name, download(name))
    const source = await encoded.get(name)
    if (slots[unit] !== slot) return
    const image = await createImageBitmap(source)
    let resized
    try {
      if (image.width > limit) {
        resized = await createImageBitmap(image, {
          resizeWidth: limit,
          resizeHeight: Math.round(limit * image.height / image.width),
        })
      }
      if (slots[unit] !== slot) return
      bind(unit)
      const bitmap = resized || image
      const [storage, format] = unit === 2 || unit === 4 ? [gl.R8, gl.RED]
        : unit === 1 && windowed ? [gl.RG8, gl.RG] : [gl.RGBA8, gl.RGBA]
      const levels = 1 + Math.floor(Math.log2(Math.max(bitmap.width, bitmap.height)))
      gl.texStorage2D(target, levels, storage, bitmap.width, bitmap.height)
      gl.texSubImage2D(target, 0, 0, 0, format, gl.UNSIGNED_BYTE, bitmap)
      // The new source tiles resolve individual lights. Filter the fine
      // detail at the limb, where several texels project onto one pixel.
      gl.generateMipmap(target)
    } finally {
      resized?.close()
      image.close()
    }
  }
  return {
    fitsEarth(wide) {
      return earthWindow === (wide && textureLimit() >= 4096) && earthLimit >= textureLimit()
    },
    release() {
      width = height = 0
      earthLimit = 0
      // Retain the small encoded maps and program for an immediate return,
      // but surrender the GPU mip chains and drawing buffer between scenes.
      for (const unit of loaded.keys()) reset(unit)
      loaded.clear()
      canvas.width = canvas.height = 1
    },
    async prepare(scene, wide = false) {
      compilation ??= compile(gl)
      const units = scene === 4 ? [5] : scene === 1 ? [3, 4] : earthMaps
      const limit = textureLimit()
      const windowed = scene === 3 && wide && limit >= 4096
      // A jump to the footer can bypass the delayed offscreen cleanup.
      // Invalidate pending decodes too. Only the visible family owns mipmaps.
      const remap = units === earthMaps && (earthWindow !== windowed || earthLimit !== limit)
      for (const unit of loaded.keys()) {
        if (!units.includes(unit) || remap) {
          loaded.delete(unit)
          reset(unit)
        }
      }
      earthWindow = windowed
      earthLimit = units === earthMaps ? limit : 0
      const uploads = units.map((unit) => {
        if (!loaded.has(unit)) loaded.set(unit, load(unit, windowed, limit))
        return loaded.get(unit)
      })
      const [program] = await Promise.all([compilation, ...uploads])
      uniforms ??= bindProgram(gl, program, textures)
      gl.uniform1i(uniforms.earthWindow, earthWindow)
    },
    draw(scene, { seconds = 0, travel = 0, x = 0, y = 0, received = 0, compact = false, framing }) {
      if (width !== canvas.width || height !== canvas.height) {
        width = canvas.width
        height = canvas.height
        gl.viewport(0, 0, width, height)
        gl.uniform2f(uniforms.resolution, width, height)
      }
      // Only the clock and camera move continuously. Avoid submitting
      // unchanged scene state to the GPU process on every mouse event.
      if (lastScene !== scene) gl.uniform1i(uniforms.scene, scene)
      if (lastCompact !== compact) gl.uniform1f(uniforms.compact, compact ? 1 : 0)
      if (lastTravel !== travel) gl.uniform1f(uniforms.travel, travel)
      lastScene = scene
      lastCompact = compact
      lastTravel = travel
      gl.uniform2f(uniforms.look, x, y)
      gl.uniform1f(uniforms.seconds, seconds)
      if (scene < 3) {
        // Only the editorial stills use custom framing and beacon light.
        if (framing) gl.uniform4fv(uniforms.framing, framing)
        else gl.uniform4f(uniforms.framing, 0, 0, 0, 0)
        gl.uniform1f(uniforms.received, received)
      }
      gl.drawArrays(gl.TRIANGLES, 0, 3)
    },
  }
}
