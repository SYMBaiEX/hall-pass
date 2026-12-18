// Rasterize off the UI thread. The page only asks for another pose after acknowledgement.
let context, rig, image
self.onmessage = async ({ data }) => {
  try {
    if (data.canvas) {
      context = data.canvas.getContext('2d')
      const response = await fetch('/orbit/guide.wasm')
      const { instance } = await WebAssembly.instantiate(await response.arrayBuffer())
      rig = instance.exports
      if (!data.firstPose) return self.postMessage('ready')
      data = data.firstPose
    }
    const { id, side, dt, cue, age, x, y, vx, vy, held } = data
    const ptr = rig.draw(id, side, dt, cue, age, x, y, vx, vy, held, data.tint || 0)
    // Rust can grow memory when changing character, invalidating a previous view.
    if (context.canvas.width !== side) context.canvas.width = context.canvas.height = side
    if (image?.data.buffer !== rig.memory.buffer || image.data.byteOffset !== ptr || image.width !== side) {
      image = new ImageData(new Uint8ClampedArray(rig.memory.buffer, ptr, side * side * 4), side)
    }
    context.putImageData(image, 0, 0)
    self.postMessage(id)
  } catch {
    self.postMessage('fallback')
  }
}
