import assert from 'node:assert/strict'
import { test } from 'node:test'
import { frameBudget } from '../website/orbit/frame-budget.js'

function harness() {
  const budget = frameBudget(true)
  const pending = []
  const queue = {
    onSubmittedWorkDone() {
      return new Promise(resolve => pending.push(resolve))
    },
  }
  return {
    frames(n) {
      for (let i = 0; i < n; i++) budget.submitted(queue)
      assert(pending.length <= 1)
    },
    async finish() {
      assert.equal(pending.length, 1)
      pending.shift()()
      await Promise.resolve()
    },
    quality: budget.quality,
  }
}

test('only consecutive misses reduce the quality, with no wall-clock penalty', async () => {
  const gpu = harness()
  for (const lag of [2, 3, 0, 2, 2, 1, 0]) {
    gpu.frames(30 + lag)
    await gpu.finish()
    assert.equal(gpu.quality(), 1)
  }
})

test('three late fences fade to the reference look over sixteen frames', async () => {
  const gpu = harness()
  for (let i = 0; i < 3; i++) {
    gpu.frames(32)
    await gpu.finish()
  }
  gpu.frames(8)
  assert.equal(gpu.quality(), .5)
  gpu.frames(8)
  assert.equal(gpu.quality(), 0)
  assert.equal(frameBudget(false).quality(), 0)
})

test('a stuck fence trips fallback before another probe', () => {
  const gpu = harness()
  gpu.frames(35)
  assert.throws(() => gpu.frames(1), /stalled/)
})
