// Shared by the homepage and Companions. Keep the rig's 120 Hz simulation
// independent of display refresh, the GPU scene and the worker's draw rate.
function createGuideStage(character, fallback, highlight) {
  const root = character.closest('#guides')
  const orbit = root.querySelector('.orrery')
  const hero = root.closest('.hero')
  const landing = document.querySelector('#practice .chapter')
  const moons = [orbit.querySelector('#satellite-a'), orbit.querySelector('#satellite-b')]
  // A short wake in local coordinates follows a thrown guide or a scroll flight.
  const sparks = Array.from({ length: 12 }, (_, index) => {
    const dot = document.createElement('span')
    dot.className = 'stardust'
    dot.setAttribute('aria-hidden', 'true')
    orbit.after(dot)
    return { dot, x: 0, y: 0, delay: (index + 1) / 12 }
  })
  const canvas = document.createElement('canvas')
  canvas.setAttribute('aria-hidden', 'true')
  const clamp = (v, limit) => Math.max(-limit, Math.min(limit, v))
  const body = { x: 0, y: 0, vx: 0, vy: 0 }
  let flying = false
  let grip, pointer, moved, worker, ready, busy, enabled, visible, failed
  let id = 0,
    cue = 0,
    age = 0,
    clock = 0,
    previous,
    lastDraw,
    frame,
    timeout
  let centerX, centerY, radius, destination, side
  let panX = 0,
    panY = 0
  function measure() {
    const box = root.getBoundingClientRect()
    centerX = box.left + box.width / 2
    centerY = box.top + scrollY + orbit.parentElement.offsetHeight / 2
    radius = character.offsetWidth / 2
    side = Math.min(480, Math.ceil(radius * 2 * devicePixelRatio))
    destination = null
    if (landing && innerWidth > 1000) {
      const desk = landing.getBoundingClientRect()
      destination = { x: desk.left + 55 - centerX, y: desk.top + scrollY - centerY - 89 }
    }
  }
  const resize = new ResizeObserver(measure)
  resize.observe(hero)
  resize.observe(root)
  if (landing) resize.observe(landing)
  window.addEventListener('resize', measure)
  function fail() {
    clearTimeout(timeout)
    failed = true
    worker?.terminate()
    canvas.remove()
    root.classList.remove('live')
    reset()
    fallback()
  }
  function start() {
    try {
      worker = new Worker('/orbit/guide-worker.js')
      const target = canvas.transferControlToOffscreen()
      timeout = setTimeout(fail, 8000)
      worker.onerror = fail
      worker.onmessage = ({ data }) => {
        if (data === 'fallback') return fail()
        clearTimeout(timeout)
        busy = false
        ready = true
        if (data === id && enabled && !root.classList.contains('live')) {
          root.classList.add('live')
          canvas.dataset.actor = root.querySelector('[aria-pressed=true]').dataset.guide
        }
      }
      character.append(canvas)
      worker.postMessage({ canvas: target }, [target])
    } catch {
      fail()
    }
  }
  function react(next) {
    cue = next
    age = 0
    highlight(next)
    if (next !== 3 || !enabled || !visible) return
    // A short spray follows the actor, even during a throw.
    for (let i = 0; i < 18; ++i) {
      const star = document.createElement('i')
      const a = (i * Math.PI) / 9
      const r = radius * (0.86 + Math.random() * 0.38)
      character.append(star)
      const animation = star.animate(
        [
          { transform: 'scale(0)', opacity: 0 },
          { opacity: 1, offset: 0.28 },
          {
            transform:
              'translate(' + r * Math.cos(a) + 'px,' + r * Math.sin(a) + 'px) rotate(140deg) scale(1)',
            opacity: 0,
          },
        ],
        { duration: 800 + Math.random() * 550, easing: 'cubic-bezier(.08,.57,.39,1)' },
      )
      animation.onfinish = animation.oncancel = () => star.remove()
    }
  }
  function trail(x, y, dt) {
    let px = x,
      py = y
    for (const spark of sparks) {
      const speed = Math.min(1, dt * 27)
      spark.x += (px - spark.x) * speed
      spark.y += (py - spark.y) * speed
      px = spark.x
      py = spark.y
      const strength = Math.min(1, Math.hypot(x - px, y - py) / 120) * (1 - spark.delay)
      spark.dot.style.opacity = strength
      if (strength > 0.01)
        spark.dot.style.transform =
          'translate3d(' + px + 'px,' + py + 'px,0) scale(' + (1 - spark.delay * 0.72) + ')'
    }
  }
  function tick(now) {
    const dt = previous ? Math.min((now - previous) / 1000, 0.05) : 1 / 60
    previous = now
    clock += dt
    age += dt
    if (age >= 3 && cue !== -1) {
      cue = -1
      highlight(-1)
    }
    const dx = pointer ? (pointer.x - centerX - body.x) / radius : -0.42
    const dy = pointer ? (pointer.y + scrollY - centerY - body.y) / radius : 0.04
    panX += (clamp(dx * 0.5, 1) - panX) * dt * 5
    panY += (clamp(dy * 0.5, 1) - panY) * dt * 5

    // Scroll a single actor along a curved path to the desk, in either direction.
    const top = centerY - scrollY
    const distance = Math.max(0, radius * 0.98 + 76 - top)
    const p = !destination || grip ? 0 : Math.min(1, distance / Math.max(380, destination.y * 0.8))
    const flight = p * p * (3 - 2 * p)
    flying = flight > 0.02
    const arc = Math.sin(flight * Math.PI)
    const jump = cue === 3 && age < 1.7 ? Math.abs(Math.sin(age * 7.4)) * (1 - age / 1.7) : 0
    const targetX = grip
      ? grip.x
      : (destination?.x || 0) * flight + arc * 68 + panX * 10 + 6 * Math.sin(clock * 1.35)
    const targetY = grip
      ? grip.y
      : (destination?.y || 0) * flight -
        arc * 68 +
        panY * 7 +
        9 * Math.cos(clock * 1.8) -
        jump * radius * 0.29
    // A lightly damped spring retains release velocity. Substep on slow screens.
    for (let left = dt; left > 0; left -= 1 / 120) {
      const step = Math.min(left, 1 / 120)
      const k = grip ? 1300 : flight ? 420 : 95
      const drag = grip ? 55 : flight ? 36 : 10
      body.vx += ((targetX - body.x) * k - body.vx * drag) * step
      body.vy += ((targetY - body.y) * k - body.vy * drag) * step
      body.x += body.vx * step
      body.y += body.vy * step
    }
    const scale = 1 - 0.68 * flight - 0.22 * arc + (grip ? 0.05 : 0)
    const x =
      clamp(body.x + centerX - innerWidth / 2, Math.max(0, innerWidth / 2 - radius * scale)) -
      centerX +
      innerWidth / 2
    trail(x, body.y, dt)
    character.style.transform = 'translate3d(' + x + 'px,' + body.y + 'px,0) scale(' + scale + ')'
    orbit.style.transform =
      'translate3d(' +
      -panX * 11 +
      'px,' +
      (-panY * 8 + Math.min(92, distance * 0.24)) +
      'px,0) rotateX(' +
      -panY * 12 +
      'deg) rotateY(' +
      panX * 15 +
      'deg) rotate(' +
      -flight * 52 +
      'deg)'
    moons.forEach((moon, i) => {
      const a = 2.66 - clock * 0.32 + i * Math.PI + flight * 2
      moon.setAttribute('cx', 300 + 294 * Math.cos(a))
      moon.setAttribute('cy', 210 + 92 * Math.sin(a))
    })
    if (ready && !busy && (!lastDraw || now - lastDraw >= 32)) {
      const seconds = lastDraw ? Math.min(0.08, (now - lastDraw) / 1000) : 1 / 30
      lastDraw = now
      busy = true
      worker.postMessage({
        id,
        side,
        dt: seconds,
        cue,
        age,
        x: clamp(dx, 1),
        y: clamp(dy, 1),
        vx: body.vx,
        vy: body.vy,
        held: !!grip,
      })
    }
    frame = requestAnimationFrame(tick)
  }
  function reset() {
    cancelAnimationFrame(frame)
    frame = previous = lastDraw = grip = null
    character.style.transform = orbit.style.transform = ''
    character.querySelectorAll('i').forEach((star) => star.remove())
    for (const spark of sparks) {
      spark.x = spark.y = 0
      spark.dot.style.opacity = 0
    }
    Object.assign(body, { x: 0, y: 0, vx: 0, vy: 0 })
  }
  function refresh() {
    if (failed) return
    if (!enabled || document.hidden || !visible) {
      cancelAnimationFrame(frame)
      frame = previous = lastDraw = grip = null
    } else if (!frame) {
      measure()
      if (!worker) start()
      if (!failed) frame = requestAnimationFrame(tick)
    }
  }
  const observer = new IntersectionObserver(
    ([entry]) => {
      visible = entry.isIntersecting
      refresh()
    },
    { rootMargin: landing ? '290px 0px 0px' : '0px' },
  )
  observer.observe(hero)
  document.addEventListener('visibilitychange', refresh)
  window.addEventListener('pointermove', (e) => {
    if (e.pointerType === 'mouse') pointer = { x: e.clientX, y: e.clientY }
    if (grip?.id !== e.pointerId) return
    const x = e.clientX - grip.startX,
      y = e.clientY - grip.startY
    moved ||= Math.hypot(x, y) > 5
    grip.x = clamp(grip.originX + x, Math.min(innerWidth * 0.35, radius * 1.35))
    grip.y = clamp(grip.originY + y, radius * 0.75)
  })
  document.documentElement.addEventListener('pointerleave', () => (pointer = null))
  character.onpointerdown = (e) => {
    moved = false
    if (flying || !enabled || !ready || failed || !e.isPrimary || e.button !== 0) return
    character.setPointerCapture(e.pointerId)
    grip = {
      id: e.pointerId,
      startX: e.clientX,
      startY: e.clientY,
      originX: body.x,
      originY: body.y,
      x: body.x,
      y: body.y,
    }
  }
  character.onlostpointercapture = () => (grip = null)
  return {
    get active() {
      return enabled && !failed
    },
    clicked(e) {
      return !e.detail || !moved
    },
    react,
    select(index) {
      id = index
      root.classList.remove('live')
      if (enabled && !failed && ready) {
        canvas.getAnimations().forEach((animation) => animation.cancel())
        canvas.animate(
          [
            { opacity: 0.2, transform: 'translateY(16%) rotate(-12deg) scale(.5)' },
            { opacity: 1, transform: 'translateY(-2%) rotate(3deg) scale(1.06)', offset: 0.7 },
            { transform: 'none' },
          ],
          { duration: 480, easing: 'cubic-bezier(.2,.65,.25,1)' },
        )
      }
    },
    enable(value) {
      enabled = value
      if (!value) {
        reset()
        root.classList.remove('live')
      }
      refresh()
    },
  }
}
