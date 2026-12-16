// Rasterize atmosphere and grain only on resize. Animate the lighter layers independently.
;(() => {
  const canvas = document.querySelector('#sky')
  const screen = canvas.getContext('2d')
  const background = document.createElement('canvas')
  const ctx = background.getContext('2d')
  if (!screen) return
  const motion = document.querySelector('#motion')
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  let paint,
    frame,
    elapsed = 0,
    previous = 0,
    visible = true,
    paused = reduced.matches || !motion
  if (!ctx) return
  const tau = Math.PI * 2
  function draw() {
    const w = canvas.clientWidth,
      h = canvas.clientHeight
    const scale = Math.min(devicePixelRatio, 2, 2550 / w)
    canvas.width = Math.round(w * scale)
    canvas.height = Math.round(h * scale)
    background.width = canvas.width
    background.height = canvas.height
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
    const stars = Array.from({ length: Math.min((w * h) / 700, 1800) }, () => ({
      x: rand() * w,
      y: rand() * h,
      speed: 1 + rand() ** 3 * 10,
      size: 0.45 + rand() ** 4 * 1.8,
      phase: rand() * tau,
    }))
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
    ctx.globalCompositeOperation = 'source-over'
    // Project an illuminated skyline onto the tangent of the sphere.
    const skyline = document.createElement('canvas')
    skyline.width = Math.ceil(w * scale)
    skyline.height = 110
    const city = skyline.getContext('2d')
    for (let i = 0; i < skyline.width;) {
      const width = 3 + Math.floor(rand() * 13)
      const high = Math.round((Math.sin(i * 0.022) * 0.35 + 0.65) * (8 + rand() ** 3 * 80))
      city.fillStyle = '#16171b'
      city.fillRect(i, 110 - high, width, high)
      for (let y = 108 - high; y < 108; y += 4)
        for (let x = i + 1; x < i + width - 1; x += 3) {
          city.fillStyle = rand() < 0.38 ? '#ffc58a' : '#535661'
          if (rand() < 0.52) city.fillRect(x, y, 1, 2)
        }
      if (high > 58) {
        city.fillStyle = '#ffbc7b'
        city.fillRect(i + width / 2, 100 - high, 1, 10)
      }
      i += width + Math.round(rand() * 2)
    }
    paint = (t) => {
      screen.setTransform(1, 0, 0, 1, 0, 0)
      screen.drawImage(background, 0, 0)
      screen.scale(scale, scale)
      screen.save()
      screen.beginPath()
      screen.rect(0, 0, w, h)
      screen.arc(cx, cy, radius, 0, tau)
      screen.clip('evenodd')
      screen.fillStyle = '#e6e8ff'
      for (const star of stars) {
        const sx = (star.x + star.speed * t) % w
        const center = Math.min(1, Math.abs(sx - cx) / (w * 0.37))
        screen.globalAlpha = (0.22 + center * 0.68) * (0.68 + 0.31 * Math.sin(star.phase + t))
        screen.fillRect(sx, star.y, star.size, star.size)
      }
      screen.globalAlpha = 1
      const flight = (t + 2) % 9
      if (flight < 1.6) {
        const x = w * (0.94 - flight * 0.23),
          y = h * (0.08 + flight * 0.19)
        const trail = screen.createLinearGradient(x, y, x + w * 0.11, y - h * 0.091)
        trail.addColorStop(0, '#ffe6ca')
        trail.addColorStop(1, 'transparent')
        screen.globalAlpha = Math.sin((flight * Math.PI) / 1.6)
        screen.strokeStyle = trail
        screen.beginPath()
        screen.moveTo(x, y)
        screen.lineTo(x + w * 0.11, y - h * 0.091)
        screen.stroke()
      }
      screen.restore()
      screen.save()
      screen.translate(cx, h * (w < 700 ? 0.5 : 0.475))
      screen.rotate(slope)
      const theta = Math.acos(Math.min(0.77, (0.36 * w) / rx))
      for (const a of [Math.PI + theta + Math.sin(t / 11) * 0.26, -theta + Math.sin(t / 7) * 0.23]) {
        const x = rx * Math.cos(a),
          y = ry * Math.sin(a)
        screen.shadowColor = '#ffae5e'
        screen.shadowBlur = 20
        screen.beginPath()
        screen.arc(x, y, 4, 0, tau)
        screen.fillStyle = '#ffbd77'
        screen.fill()
      }
      screen.restore()
      const strip = 4
      screen.save()
      for (let x = 0; x < w; x += strip) {
        const y = cy - Math.sqrt(radius ** 2 - (x - cx) ** 2)
        const height = Math.min(64, w / 14) * (0.55 + 0.45 * Math.sin((5 * x) / w + 0.7) ** 2)
        screen.globalAlpha = Math.min(0.85, Math.abs(x / w - 0.73) * 6)
        screen.drawImage(
          skyline,
          Math.floor((x * scale + t * 16) % skyline.width),
          0,
          strip * scale,
          110,
          x,
          y - height + 3,
          strip,
          height,
        )
      }
      screen.restore()
    }
    paint(elapsed)
  }
  function tick(now) {
    if (now - previous >= 1000 / 30) {
      elapsed += Math.min(64, now - previous) / 1000
      previous = now
      paint(elapsed)
    }
    frame = requestAnimationFrame(tick)
  }
  function play() {
    cancelAnimationFrame(frame)
    if (!paused && visible && !document.hidden) frame = requestAnimationFrame(tick)
  }
  draw()
  new ResizeObserver(draw).observe(canvas)
  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting
    play()
  }).observe(canvas)
  document.addEventListener('visibilitychange', play)
  if (!motion) return
  const wave = document.querySelector('.wave')
  for (let i = 0; i < 225; i++) {
    const line = document.createElementNS('http://www.w3.org/2000/svg', 'line')
    const amplitude = 4 + Math.abs(Math.sin(i * 0.32) * Math.cos(i * 0.08)) * 49
    line.setAttribute('x1', i * 4)
    line.setAttribute('x2', i * 4)
    line.setAttribute('y1', 55 - amplitude)
    line.setAttribute('y2', 55 + amplitude)
    wave.append(line)
  }
  let effects
  function setup() {
    gsap.registerPlugin(ScrollTrigger)
    const scrub = (subject, trigger, props, start = 'top bottom', end = 'bottom top') =>
      gsap.to(subject, { ...props, ease: 'none', scrollTrigger: { trigger, start, end, scrub: 0.4 } })
    // Camera movement stays separate from the continuous orbital animation.
    scrub('.hero > div', '.hero', { yPercent: -20, opacity: 0.12 }, 'top top')
    scrub('#sky', '.hero', { yPercent: 24, scale: 1.09 }, 'top top')
    scrub('.orbiter', '.hero', { xPercent: 90, yPercent: -165, rotation: 32 }, 'top top')
    scrub('.far-world', '.hero', { yPercent: 68, rotation: -18 }, 'top top')
    const floating = gsap
      .timeline({ repeat: -1, yoyo: true, defaults: { duration: 5, ease: 'sine.inOut' } })
      .to('.orbiter use', { y: 6, x: 6 }, 0)
      .to('.far-world use', { y: -6 }, 0)
    ScrollTrigger.create({ trigger: '.hero', onToggle: (self) => floating.paused(!self.isActive) })
    scrub('.reticle', '#practice', { yPercent: 16 })
    gsap.from('#practice>.screenshot', {
      rotateX: 27,
      scale: 0.76,
      y: 50,
      ease: 'none',
      scrollTrigger: { trigger: '#practice', start: 'top 85%', end: 'top 8%', scrub: 0.5 },
    })
    scrub('.moon', '#demo', { yPercent: 54, xPercent: 12 })
    scrub('.gridlines', '#open-source', { yPercent: 28, scale: 1.3 })
    scrub('.gallery article:nth-child(2)', '#open-source', { yPercent: -7 })
    scrub('.wave', '.voices', { scaleX: 1.65 })
    scrub('.dawn', '.launch', { yPercent: -13, scaleX: 1.3 }, 'top bottom', 'bottom 65%')
    scrub('.wordmark', '.site-end', { yPercent: 12 }, 'top bottom', 'bottom bottom')
    for (const section of document.querySelectorAll('.band,.site-end')) {
      const elements = section.querySelectorAll(
        'h2,.eyeline,.features article,#console,.gallery img,.split>div,figure div,details,.notes-list a,.sources a,blockquote,.beacon',
      )
      for (const el of elements) {
        gsap.from(el, {
          opacity: 0,
          y: 32,
          duration: 0.8,
          ease: 'power3.out',
          clearProps: 'opacity,transform',
          scrollTrigger: { trigger: el, start: 'top 96%', once: true },
        })
      }
    }
    gsap.from('.hero>div>*', {
      opacity: 0,
      y: 18,
      duration: 0.8,
      ease: 'power3.out',
      stagger: 0.09,
      clearProps: 'opacity,transform',
    })
  }
  function update() {
    motion.textContent = paused ? '▶  Play motion' : 'Ⅱ  Pause motion'
    document.body.classList.toggle('still', paused)
    play()
    effects?.revert()
    if (!paused && window.gsap && window.ScrollTrigger) effects = gsap.context(setup)
  }
  motion.onclick = () => {
    paused = !paused
    update()
  }
  reduced.onchange = () => {
    paused = reduced.matches
    update()
  }
  new ResizeObserver(() => {
    if (!paused) window.ScrollTrigger?.refresh(true)
  }).observe(document.querySelector('main'))
  update()
})()
