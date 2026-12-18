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
  const encoded = []
  const loaded = new Map()
  const earthMaps = [0, 1, 2]
  const maxSize = gl.getParameter(gl.MAX_TEXTURE_SIZE)
  const textureLimit = () => Math.min(maxSize, innerWidth < 800 ? 2048 : 4096)
  let earthWindow = false, earthLimit = 0
  async function download(unit) {
    const response = await fetch('/orbit/' + maps[unit] + '.webp')
    if (!response.ok) throw Error('Missing orbital map')
    return response.blob()
  }
  async function load(unit, windowed, limit) {
    // The GPU retains its own mip chain. Release the CPU-side decode as
    // soon as the upload finishes, including when the context is lost.
    const slot = slots[unit]
    encoded[unit] ??= download(unit)
    const source = await encoded[unit]
    if (slots[unit] !== slot) return
    // The wide flyover only visits the middle half of the northern hemisphere.
    // Keep every source texel in that rectangle, including the cloud deck.
    const quarter = unit === 2 ? 768 : 1024
    const image = windowed
      ? await createImageBitmap(source, quarter, 0, 2 * quarter, quarter)
      : await createImageBitmap(source)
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
      const format = unit === 2 || unit === 4 ? gl.RED : gl.RGBA
      gl.texImage2D(target, 0, format === gl.RED ? gl.R8 : gl.RGBA, format, gl.UNSIGNED_BYTE, resized || image)
      if (windowed) gl.texParameteri(target, gl.TEXTURE_MIN_FILTER, gl.LINEAR)
      else gl.generateMipmap(target)
    } finally {
      resized?.close()
      image.close()
    }
  }
  return {
    fitsEarth(wide) {
      return earthWindow ? wide : earthLimit >= textureLimit()
    },
    release() {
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
      if (units === earthMaps && (earthWindow !== windowed || earthLimit !== limit)) {
        for (const unit of units) {
          if (loaded.delete(unit)) reset(unit)
        }
        earthWindow = windowed
        earthLimit = limit
      }
      const uploads = units.map((unit) => {
        if (!loaded.has(unit)) loaded.set(unit, load(unit, windowed, limit))
        return loaded.get(unit)
      })
      const [program] = await Promise.all([compilation, ...uploads])
      uniforms ??= bindProgram(gl, program, textures)
      gl.uniform1i(uniforms.earthWindow, earthWindow)
    },
    draw(scene, { seconds = 0, travel = 0, x = 0, y = 0, received = 0, compact = false, framing }) {
      gl.viewport(0, 0, canvas.width, canvas.height)
      gl.uniform2f(uniforms.resolution, canvas.width, canvas.height)
      gl.uniform2f(uniforms.look, x, y)
      if (framing) gl.uniform4fv(uniforms.framing, framing)
      else gl.uniform4f(uniforms.framing, 0, 0, 0, 0)
      gl.uniform1i(uniforms.scene, scene)
      gl.uniform1f(uniforms.compact, compact ? 1 : 0)
      gl.uniform1f(uniforms.seconds, seconds)
      gl.uniform1f(uniforms.travel, travel)
      gl.uniform1f(uniforms.received, received)
      gl.drawArrays(gl.TRIANGLES, 0, 3)
    },
  }
}
