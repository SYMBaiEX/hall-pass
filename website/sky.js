// An orbital diagram drawn once per size, with a band of light over the horizon.
;(() => {
  const canvas = document.querySelector('#sky')
  const ctx = canvas.getContext('2d')
  if (!ctx) return
  const tau = Math.PI * 2
  function draw() {
    const w = canvas.clientWidth,
      h = canvas.clientHeight
    const scale = Math.min(devicePixelRatio, 2, 2550 / w)
    canvas.width = Math.round(w * scale)
    canvas.height = Math.round(h * scale)
    ctx.scale(scale, scale)
    let seed = 381
    const rand = () => (seed = (seed * 16807) % 2147483647) / 2147483647
    function disk(x, y, r, color) {
      ctx.fillStyle = color
      ctx.beginPath()
      ctx.arc(x, y, r, 0, tau)
      ctx.fill()
    }
    function light(x, y, r, color) {
      const glow = ctx.createRadialGradient(x, y, 0, x, y, r)
      glow.addColorStop(0, color)
      glow.addColorStop(1, 'transparent')
      disk(x, y, r, glow)
    }
    ctx.fillStyle = '#080809'
    ctx.fillRect(0, 0, w, h)
    const cx = w * 0.5,
      top = h * 0.785,
      rise = Math.min(h * 0.224, w * 0.205)
    const radius = ((w * w) / 4 + rise * rise) / (2 * rise)
    const cy = top + radius
    const halo = ctx.createRadialGradient(cx, cy, radius - 1, cx, cy, radius + h * 0.69)
    for (const [at, color] of [
      [0, '#c5c9d2'],
      [0.015, '#767982'],
      [0.07, '#34353b'],
      [0.24, '#1a1a1f'],
      [0.65, '#0e0e11'],
      [1, '#080809'],
    ])
      halo.addColorStop(at, color)
    ctx.fillStyle = halo
    ctx.fillRect(0, 0, w, h)
    for (let i = 0; i < (w * h) / 640; i++) {
      const x = rand() * w,
        y = rand() * h
      const faint = Math.abs(x - cx) < Math.min(w * 0.38, 310) && y < h * 0.72
      const a = rand() ** 3 * (faint ? 0.28 : 0.86)
      const r = 0.22 + rand() ** 4 * 0.97
      disk(x, y, r, 'rgba(231,232,248,' + a + ')')
      if (r > 0.99 && a > 0.65) light(x, y, 6, '#e6e8ff55')
    }
    // Tilted orbits and two tracking points.
    const rx = Math.max(w * 0.595, 475),
      ry = h * 0.34,
      slope = w < 700 ? -0.1 : -0.15
    ctx.save()
    ctx.translate(cx, h * (w < 700 ? 0.5 : 0.475))
    ctx.rotate(slope)
    for (const offset of [0, 15, 74]) {
      ctx.strokeStyle = offset === 0 ? '#daddf343' : '#daddf31a'
      ctx.lineWidth = 0.8
      ctx.beginPath()
      ctx.ellipse(0, 0, rx + offset, ry + offset, 0, 0, tau)
      ctx.stroke()
    }
    const theta = Math.acos(Math.min(0.77, (0.36 * w) / rx))
    for (const [t, sz] of [
      [Math.PI + theta, 5],
      [-theta, 3],
    ]) {
      const x = rx * Math.cos(t),
        y = ry * Math.sin(t)
      light(x, y, sz * 5, '#ffc27955')
      disk(x, y, sz, '#ffbe78')
      disk(x, y, sz * 0.56, '#ffe1b9')
    }
    ctx.restore()
    // Tone and grain on the night side. Sample only the visible rim of the sphere.
    const y0 = Math.floor((top - 4) * scale)
    const rim = ctx.getImageData(0, y0, canvas.width, canvas.height - y0)
    for (let i = 0; i < rim.data.length; i += 4) {
      const x = ((i / 4) % rim.width) / scale - cx,
        y = (Math.floor(i / 4 / rim.width) + y0) / scale
      const d = radius - Math.sqrt(x * x + (y - cy) ** 2)
      if (d < 0) continue
      const k = 1 - Math.min(1, Math.abs(x) / cx)
      const v =
        7 +
        (1 - Math.min(1, d / 140)) *
          ((0.2 + k * 0.8) * (165 * Math.exp(-d / 2) + 40 * Math.exp(-d / 28)) * (0.5 + rand()) + rand() * 9)
      rim.data[i] = v
      rim.data[i + 1] = v
      rim.data[i + 2] = v * 1.045
    }
    ctx.putImageData(rim, 0, y0)
    ctx.beginPath()
    ctx.arc(cx, cy, radius, Math.PI, tau)
    ctx.lineWidth = 1
    ctx.strokeStyle = '#f2f2ffb0'
    ctx.stroke()
    const x = w * 0.73,
      y = cy - Math.sqrt(radius ** 2 - (x - cx) ** 2)
    ctx.globalCompositeOperation = 'lighter'
    light(x, y, Math.min(w * 0.26, 190), '#ffc07844')
    light(x, y, 48, '#ffbb7866')
    light(x, y, 13, '#ffd9aabb')
    ctx.save()
    ctx.translate(x, y)
    ctx.rotate(Math.asin((x - cx) / radius))
    ctx.scale(1, 0.06)
    light(0, 0, Math.min(w * 0.23, 170), '#ffdbb3cc')
    ctx.restore()
  }
  draw()
  let last = canvas.clientWidth
  window.addEventListener('resize', () => {
    if (canvas.clientWidth === last && Math.abs(canvas.height / devicePixelRatio - canvas.clientHeight) < 2)
      return
    last = canvas.clientWidth
    draw()
  })
})()
