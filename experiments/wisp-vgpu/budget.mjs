// Probe an occasional fence rather than waiting for every submitted frame.
// Count submitted poses, not wall time, so background tabs and pauses don't
// look like lag. Allow at most one unresolved fence. No pixel readback.
export function frameBudget(enabled) {
  let pending = false, age = 0, misses = 0, samples = 0, quality = enabled ? 1 : 0
  function complete() {
    misses = age >= 2 ? misses + 1 : 0
    pending = false
  }
  return {
    quality: () => quality,
    submitted(queue) {
      if (pending) {
        if (++age >= 6) throw Error('Wisp GPU queue stalled')
      } else if (++samples % 30 === 0) {
        pending = true
        age = 0
        queue.onSubmittedWorkDone().then(complete, complete)
      }
      if (misses >= 3 || (quality > 0 && quality < 1)) {
        quality = Math.max(0, quality - 1 / 16)
      }
    },
  }
}
