// Isolate the packed-mesh change. Use the assembled production WebGL passes
// verbatim except for the vertex shader, its bindings and its draw call.
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { transform } from 'esbuild'

const orbit = join(process.argv[2], 'orbit')
let code = readFileSync(join(orbit, 'guide-gl.js'), 'utf8')
function replace(start, end, value) {
  const a = code.indexOf(start), b = code.indexOf(end, a + start.length)
  if (a < 0 || b < 0 || code.lastIndexOf(start) !== a || code.lastIndexOf(end) !== b)
    throw Error('Review packed WebGL adapter against guide-gl.js at ' + start)
  code = code.slice(0, a) + value + '\n' + code.slice(b)
}

const shader = readFileSync(new URL('vertex.glsl', import.meta.url), 'utf8')
replace('  const vertex =', '  const screen =', '  const vertex = ' + JSON.stringify(shader))
replace('  const points =', '  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, indices)', `
  const tags = gl.createBuffer(), indices = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, tags)
  gl.vertexAttribIPointer(0, 4, gl.UNSIGNED_SHORT, 8, 0)
  gl.enableVertexAttribArray(0)
  const stream = gl.createTexture()
  gl.bindTexture(gl.TEXTURE_2D, stream)
  gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGB32F, 128, 128)
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST)
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST)
  gl.useProgram(geometry.program)
  const uniform = name => gl.getUniformLocation(geometry.program, name)
  gl.uniform1i(uniform('xyz'), 3)
  const dye = uniform('dye'), thread = uniform('embroidery')`)
replace('    gl.bindBuffer(gl.ARRAY_BUFFER, points)', '    gl.bindVertexArray(null)', `
    if (total) {
      if (revision !== topology) {
        if (count > 128 * 128) throw Error('Wisp vertex texture capacity exceeded')
        const attributes = new Uint16Array(buffer, material, count * 4)
        gl.bindBuffer(gl.ARRAY_BUFFER, tags)
        gl.bufferData(gl.ARRAY_BUFFER, attributes, gl.STATIC_DRAW)
        gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(buffer, index, total), gl.STATIC_DRAW)
        let colors = 0
        for (let j = 0; j < attributes.length; j += 4)
          if (attributes[j+2] === 0) colors = Math.max(colors, attributes[j+3]+1)
        if (colors) gl.uniform3fv(thread, new Float32Array(buffer, params + 160, colors*3))
        topology = revision
      }
      gl.uniform4fv(dye, new Float32Array(buffer, params + 128, 8))
      bind(3, stream)
      // Upload full rows and a short tail directly from the Wasm heap.
      const xyz = new Float32Array(buffer, vertices, count * 3)
      const rows = count >> 7, tail = count & 127
      if (rows) gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 128, rows, gl.RGB, gl.FLOAT, xyz)
      if (tail) gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, rows, tail, 1, gl.RGB, gl.FLOAT, xyz, rows * 384)
      gl.drawElements(gl.TRIANGLES, total, gl.UNSIGNED_SHORT, 0)
    }`)
code += `
export async function createPackedGL(canvas) {
  const gl = canvas.getContext('webgl2', {
    alpha: true, depth: false, antialias: false, premultipliedAlpha: false,
    powerPreference: 'low-power', failIfMajorPerformanceCaveat: true,
  })
  if (!gl) throw Error('Hardware WebGL2 required')
  const draw = await createGuideGL(gl)
  return {
    render(memory, ptr, side) {
      if (gl.isContextLost()) throw Error('Wisp context lost')
      draw(memory, ptr, side)
    },
    destroy() { gl.getExtension('WEBGL_lose_context')?.loseContext() },
  }
}`
const result = await transform(code, { minify: true, format: 'esm', target: 'es2022' })
writeFileSync(join(orbit, 'packed-gl.js'), result.code)
