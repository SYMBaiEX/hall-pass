// Isolate the Rust pose producer. Excludes upload, GPU, presentation and page work.
const assert = require('node:assert/strict')
const { readFileSync } = require('node:fs')
const { resolve } = require('node:path')

const frames = 600
const rounds = 8
const motion = Array.from({length: frames}, (_, i) => {
  const t = i * Math.PI * 2 / frames
  return [Math.sin(t * 5), Math.cos(t * 3), Math.sin(t * 8) * 200, Math.cos(t * 6) * 100]
})

function producer(file, mode) {
  const bytes = readFileSync(resolve(__dirname, '../../..', file))
  const rig = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
  rig[mode](true)
  return (round) => {
    let ptr
    const start = process.threadCpuUsage()
    const now = performance.now()
    for (let i = 0; i < frames; i++) {
      const [x, y, vx, vy] = motion[i]
      ptr = rig.draw(0, 445, 1/60, -1, 4 + (round * frames + i) / 60, x, y, vx, vy, false, 0)
    }
    const wall = performance.now() - now
    const cpu = process.threadCpuUsage(start)
    const buffer = rig.memory.buffer
    const [xyz, count, index, total] = new Uint32Array(buffer, ptr, 7)
    assert.equal(count, 11073)
    assert.equal(total, 59484)
    const sample = Array.from(new Float32Array(buffer, xyz, 3))
    assert(sample.every(Number.isFinite))
    assert(index + total * (mode === 'set_webgl' ? 4 : 2) <= buffer.byteLength)
    return { cpu: (cpu.user + cpu.system) / frames, elapsed: wall * 1000 / frames, sample }
  }
}

const production = producer('website/public/orbit/guide.wasm', 'set_webgl')
const packed = producer('.build/wisp-vgpu/packed.wasm', 'set_packed')
const runs = {production: [], packed: []}
for (let i = 0; i <= rounds; i++) {
  const [a, b] = i % 2 ? [production(i), packed(i)] : [packed(i), production(i)].reverse()
  assert.deepEqual(a.sample, b.sample)
  if (!i) continue // Warm both instances before timing the paired rounds.
  runs.production.push(a)
  runs.packed.push(b)
}
console.log(process.version, process.arch, rounds, 'alternating pairs of', frames, 'frames, µs per pose')
for (const [label, data] of Object.entries(runs)) {
  for (const metric of ['cpu', 'elapsed']) {
    const values = data.map(r => r[metric]).sort((a, b) => a - b)
    const middle = (values[rounds / 2 - 1] + values[rounds / 2]) / 2
    console.log(label, metric, middle.toFixed(2), '[' + values[0].toFixed(2), 'to', values.at(-1).toFixed(2) + ']')
  }
}
