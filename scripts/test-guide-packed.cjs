// Check the Wasm ABI and software fallback separately from shader pixel parity.
const assert = require('node:assert/strict')
const { readFileSync } = require('node:fs')
const { resolve } = require('node:path')

const root = resolve(__dirname, '..')
function load(file) {
  return new WebAssembly.Module(readFileSync(resolve(root, file)))
}
// Point PRODUCTION_GUIDE at a previous release to compare across builds.
const current = load('website/orbit/guide.wasm')
const release = process.env.PRODUCTION_GUIDE ? load(process.env.PRODUCTION_GUIDE) : current
const instance = module => new WebAssembly.Instance(module).exports

function mesh(rig, args, packed = false) {
  const ptr = rig.draw(...args)
  const { buffer } = rig.memory
  const [xyz, count, index, total, tags, params, revision] = new Uint32Array(buffer, ptr, 7)
  const Index = packed ? Uint16Array : Uint32Array
  return {
    count, revision,
    vertices: new Float32Array(buffer, xyz, count * (packed ? 3 : 6)),
    tags: new Uint16Array(buffer, tags, count * 4),
    indices: new Index(buffer, index, total),
    scene: new Float32Array(buffer, params, 32),
    palette: packed && new Float32Array(buffer, params + 128, 8),
    thread: packed && count ? new Float32Array(buffer, params + 160, 108 * 3) : null,
  }
}

function comparePose(a, b, tint) {
  assert.equal(b.count, a.count)
  assert.equal(b.revision, a.revision)
  assert.deepEqual(b.scene, a.scene)
  const rgb = tint ? tint - 1 : 0x273764
  assert.deepEqual([...b.palette], [rgb >> 16, rgb >> 8 & 255, rgb & 255, 0, 184, 207, 241, 0])
  assert.equal(b.indices.length, a.indices.length)
  for (let j = 0; j < a.indices.length; j++) assert.equal(b.indices[j], a.indices[j])
  let raw = 0
  for (let j = 0; j < a.count; j++) {
    for (let k = 0; k < 3; k++) assert.equal(b.vertices[3*j+k], a.vertices[6*j+k])
    const x = a.tags[4*j], y = a.tags[4*j+1], material = a.tags[4*j+2], closed = a.tags[4*j+3]
    const dims = b.tags[4*j+3]
    assert.equal(b.tags[4*j], x)
    assert.equal(b.tags[4*j+1], y)
    assert.equal(b.tags[4*j+2], material | (closed << 8))
    if (material === 0) {
      assert.equal(dims, raw++)
      for (let k = 0; k < 3; k++) assert.equal(b.thread[3*dims+k], a.vertices[6*j+3+k])
    } else {
      const cols = dims & 255, rows = dims >> 8
      assert(x < cols && y < rows)
      if (!x && !y) {
        const last = j + cols * rows - 1
        assert.equal(a.tags[4*last], cols - 1)
        assert.equal(a.tags[4*last+1], rows - 1)
      }
    }
  }
  if (a.count) assert.equal(raw, 108)
}

function checkMotion() {
  const a = instance(release), b = instance(current)
  a.set_webgl(true)
  b.set_webgl(true)
  b.set_packed(true)
  let thread, folded = false
  for (let i = 0; i < 210; i++) {
    const tint = [0, 1, 0xbccffe, 0x1000000][i % 4]
    const cue = i < 35 ? 0 : i < 70 ? 3 : 6
    const args = [
      0, i % 3 ? 160 : 480, 1/60, cue, Math.max(i - 70, 0) / 60,
      Math.sin(i*.03), Math.cos(i*.04), Math.sin(i*.3)*400, Math.cos(i*.1)*200,
      i < 30 && i % 3 === 1, tint,
    ]
    const pose = mesh(b, args, true)
    comparePose(mesh(a, args), pose, tint)
    if (pose.thread) {
      // This data stays GPU-resident until the topology changes.
      thread ??= pose.thread.slice()
      assert.deepEqual(pose.thread, thread)
    } else {
      folded = true
    }
  }
  assert(folded && thread, 'exercise both the full and folded mesh')
  // Non-Wisp actors always use the original WebGL descriptor. Disable packed
  // mode when switching back to Wisp, as on WebGPU device loss.
  for (const id of [1, 2, 3, 4, 5, 0]) {
    if (!id) b.set_packed(false)
    const args = [id, 210, 1/60, 3, 0, 0, 0, 0, 0, false, 0]
    const before = mesh(a, args), after = mesh(b, args)
    for (const field of ['vertices', 'indices', 'tags', 'scene']) {
      assert.deepEqual(after[field], before[field], field)
    }
  }
}

function checkSoftware() {
  const a = instance(release), b = instance(current)
  for (const side of [72, 93, 160, 240, 259, 333, 445, 480]) {
    for (let id = 0; id < 6; id++) {
      const args = [id, side, 1/60, 3, 0, -.4, .5, 350, -80, false, 0]
      // Check a real transition from a packed Wisp frame into CPU rendering.
      // Advance both rigs identically, even with the same Wasm as the reference.
      if (id === 0) {
        a.draw(...args)
        b.set_packed(true)
        b.draw(...args)
        b.set_packed(false)
      }
      const pixels = rig => {
        const start = rig.draw(...args)
        return Buffer.from(rig.memory.buffer, start, side * side * 4)
      }
      assert(pixels(a).equals(pixels(b)), `Software pixel mismatch for actor ${id} at ${side}px`)
    }
  }
}

function startupBytes(module, side, mode) {
  const rig = instance(module)
  const args = [0, side, 1/60, 0, 0, 0, 0, 0, 0, false, 0]
  rig.draw(...args)
  rig[mode](true)
  rig.draw(...args)
  return rig.memory.buffer.byteLength
}

checkMotion()
checkSoftware()
console.log('210 Wisp poses, six WebGL fallbacks and 48 software comparisons passed.')
for (const side of [445, 480]) {
  const before = startupBytes(release, side, 'set_webgl'), after = startupBytes(current, side, 'set_packed')
  console.log(`Wasm bytes at ${side}px after first software and accelerated poses`, { before, after })
  assert(after <= before, 'Wasm startup memory regressed')
  assert(after <= 3.25 * 1024 * 1024, 'Exceeded packed Wisp startup budget')
}
