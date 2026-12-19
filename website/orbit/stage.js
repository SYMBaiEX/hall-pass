// Advance on presentation frames. Carry the fractional deadline on 90/144 Hz
// displays, tolerate timestamp rounding at 60 Hz and never queue catch-up work.
function createPresentationClock() {
  const step = 1000 / 60
  let previous, next
  return {
    reset() {
      previous = undefined
    },
    advance(now) {
      if (previous !== undefined && now < next - 0.75) return 0
      const dt = previous === undefined ? step : now - previous
      next = (previous === undefined || now >= next + step ? now : next) + step
      previous = now
      return Math.min(dt, 80) / 1000
    },
  }
}

// One rig for the public site. Keep the rig's 120 Hz simulation
// independent of display refresh, the GPU scene and the worker's draw rate.
function createGuideStage(character, fallback, highlight, sky) {
  const root = character.closest('#guides')
  const orbit = root.querySelector('.orrery')
  let featured, landing, feedback
  const moons = orbit.querySelectorAll('.satellite')
  // A short wake in local coordinates follows a thrown guide or a scroll flight.
  // Delay 12/12 has zero strength for every possible trajectory.
  const sparks = Array.from({ length: 11 }, (_, index) => {
    const dot = document.createElement('span')
    dot.className = 'stardust'
    dot.setAttribute('aria-hidden', 'true')
    orbit.after(dot)
    return { dot, x: 0, y: 0, tx: 0, ty: 0, covered: false, delay: (index + 1) / 12 }
  })
  const bitmap = document.createElement('canvas')
  let canvas = bitmap
  canvas.setAttribute('aria-hidden', 'true')
  // Move the same worker canvas into a small control as the guide leaves
  // the desk. On compact screens the guide takes the place of the mast icon.
  const mast = document.querySelector('.topbar .mast img')
  const escort = document.querySelector('.escort')
  // A 54px mast icon never needs the full hero raster. Reserve enough
  // headroom for its 1.28× greeting and keep the same high-DPI ceiling.
  const dockSize = () => Math.max(72, Math.min(192, Math.ceil(escort.offsetWidth * devicePixelRatio * 1.3)))
  let dockSide
  // The browser dispatches scroll before animation callbacks. Avoid a
  // synchronous style pass to read scrollY between every pair of frames.
  let pageY = scrollY
  window.addEventListener('scroll', () => { pageY = scrollY }, { passive: true })
  let docked = false,
    lastScroll = scrollY,
    dockY = 0,
    dockX = 0,
    mastX,
    mastY
  function dock(value) {
    if (docked === value) return
    // Bridge the two render sizes only during a visible handoff.
    const before = canvas.getBoundingClientRect()
    stopLoops()
    settleAt = clock + 2.5
    docked = value
    escort.hidden = !value
    character.inert = value
    document.body.classList.toggle('following', value)
    if (value) {
      escort.append(canvas)
      dockSide = dockSize()
      dockY = featured ? centerY + body.y - scrollY : mastY
      dockX = featured ? centerX + body.x : mastX
    } else {
      const menu = document.querySelector('.guide-menu')
      menu.hidePopover?.()
      character.append(canvas)
      body.x = dockX - centerX
      body.y = dockY + scrollY - centerY
      body.vx = body.vy = 0
    }
    const after = canvas.getBoundingClientRect()
    if (enabled && !failed && before.bottom > 0 && before.top < innerHeight && after.width) {
      canvas.animate([{ scale: before.width / after.width }, { scale: 1 }], {
        duration: 300,
        easing: 'ease-out',
      })
    }
  }
  const clamp = (v, limit) => Math.max(-limit, Math.min(limit, v))
  const body = { x: 0, y: 0, vx: 0, vy: 0 }
  let flying = false
  let grip, pointer, moved, worker, ready, busy, enabled, failed
  let id = 0,
    cue = 0,
    age = 0,
    clock = 0,
    previous,
    frame,
    timeout
  const presentation = createPresentationClock()
  let centerX, centerY, radius, destination, side
  let panX = 0,
    panY = 0
  function measure() {
    pageY = scrollY
    const mark = mast.getBoundingClientRect()
    mastX = mark.left + mark.width / 2
    mastY = mark.top + mark.height / 2
    const box = root.getBoundingClientRect()
    centerX = box.left + box.width / 2
    centerY = box.top + scrollY + orbit.parentElement.offsetHeight / 2
    radius = character.offsetWidth / 2 || 96
    side = Math.min(480, Math.ceil(radius * 2 * devicePixelRatio))
    if (docked) dockSide = dockSize()
    destination = null
    if (landing && innerWidth > 1000) {
      const desk = landing.getBoundingClientRect()
      destination = { x: desk.left + 55 - centerX, y: desk.top + scrollY - centerY - 89 }
    }
  }
  const resize = new ResizeObserver(measure)
  function attach() {
    stopLoops()
    settleAt = clock + 2.5
    resize.disconnect()
    const hero = root.closest('.hero, .auth-art')
    featured = !!hero
    feedback = hero && document.querySelector('.lesson-response')
    landing = hero && document.querySelector('#practice .chapter')
    if (hero) {
      resize.observe(hero)
      resize.observe(root)
    }
    if (landing) resize.observe(landing)
    measure()
    grip = null
    lastScroll = scrollY
    // Moving between full-size and docked views does not reset the rig clock.
    if (ready && enabled && !failed)
      dock(!featured || centerY + (destination?.y || 0) - scrollY < (destination ? 220 : 130))
    if (!docked) Object.assign(body, { x: 0, y: 0, vx: 0, vy: 0 })
    reflect()
  }
  // Keep a selectable portrait even without OffscreenCanvas or with motion paused.
  function reflect() {
    const still = !enabled || failed
    escort.classList.toggle('portrait', still || !ready)
    escort.hidden = !docked && featured
    if (still) escort.style.removeProperty('transform')
    if (still && featured) escort.hidden = root.getBoundingClientRect().bottom > 0
    document.body.classList.toggle('following', !escort.hidden)
  }
  new IntersectionObserver(() => {
    if (failed || !enabled) reflect()
  }).observe(root)
  window.addEventListener('resize', measure)
  function fail() {
    clearTimeout(timeout)
    failed = true
    worker?.terminate()
    if (sky.enabled) sky.message({sky:'fallback'})
    dock(false)
    canvas.remove()
    root.classList.remove('live')
    reset()
    reflect()
    fallback()
  }
  function start() {
    try {
      worker = new Worker('/orbit/guide-worker.js')
      const target = bitmap.transferControlToOffscreen()
      const direct = sky.enabled ? bitmap.cloneNode() : null
      const sharedTarget = direct?.transferControlToOffscreen()
      timeout = setTimeout(fail, 8000)
      worker.onerror = fail
      worker.onmessage = ({ data }) => {
        if (data?.voice) return window.hpSpeech?.receive(data)
        if (data?.sky) return sky.message(data)
        if (data?.direct !== undefined) {
          const next = data.direct ? direct : bitmap
          if (canvas.dataset.actor) next.dataset.actor = canvas.dataset.actor
          for (const animation of canvas.getAnimations()) animation.effect.target = next
          canvas.replaceWith(next)
          canvas = next
          return
        }
        if (data === 'fallback') return fail()
        clearTimeout(timeout)
        busy = false
        ready = true
        if (data === id && enabled && frame && !root.classList.contains('live')) {
          root.classList.add('live')
          escort.classList.remove('portrait')
          canvas.dataset.actor = root.querySelector('[aria-pressed=true]').dataset.guide
        }
      }
      character.append(canvas)
      // Draw the initial hero pose as soon as Wasm is ready, without
      // waiting for a worker round trip and the next animation frame.
      const firstPose = featured && !docked
        ? poseData(side, 1 / 60, centerX, centerY - pageY, body.vx, body.vy)
        : null
      worker.postMessage({ canvas: target, firstPose, accelerate: true, sharedTarget },
        sharedTarget ? [target, sharedTarget] : [target])
    } catch {
      fail()
    }
  }
  function react(next) {
    cue = next
    age = 0
    highlight(next)
    if (next !== 3 || !enabled) return
    if (docked) {
      escort.animate([{ scale: 1 }, { scale: 1.28, rotate: '-9deg' }, { scale: 1 }], { duration: 580 })
      return
    }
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
  function trail(x, y, dt, atRest) {
    const speed = Math.min(1, dt * 27)
    // Across idle poses Luma covers a 14% square, the other five cover
    // at least 16%. Allow 3px for resampling and 21px for the dot + shadow.
    const cover = atRest ? radius * (id === 2 ? 0.14 : 0.16) - 3 : 0
    let px = x,
      py = y
    for (const spark of sparks) {
      spark.x += (px - spark.x) * speed
      spark.y += (py - spark.y) * speed
      px = spark.x
      py = spark.y
      const strength = Math.min(1, Math.hypot(x - px, y - py) / 120) * (1 - spark.delay)
      const scale = 1 - spark.delay * 0.72
      // Faint particles retain their last drawn position. Keep integrating
      // even behind the actor so the wake is correct on the first drag frame.
      if (strength > 0.01) {
        spark.tx = px
        spark.ty = py
      }
      const offset = Math.max(Math.abs(spark.tx - x), Math.abs(spark.ty - y))
      if (offset + 21 * scale < cover) {
        if (!spark.covered) {
          // Zero opacity alone still leaves a separate compositor layer for
          // every particle. Restore its transform on the first visible frame.
          spark.dot.style.opacity = 0
          spark.dot.style.transform = ''
          spark.dot.style.willChange = 'auto'
        }
        spark.covered = true
        continue
      }
      if (spark.covered) spark.dot.style.willChange = ''
      spark.dot.style.opacity = strength
      if (strength > 0.01 || spark.covered)
        spark.dot.style.transform =
          'translate3d(' + spark.tx + 'px,' + spark.ty + 'px,0) scale(' + scale + ')'
      spark.covered = false
    }
  }
  // The simulated spring keeps running during compositor playback so a grab,
  // scroll or pointer move always inherits the correct velocity and phase.
  function spring(body, targetX, targetY, dt, k = 95, drag = 10) {
    for (let left = dt; left > 0; left -= 1 / 120) {
      const step = Math.min(left, 1 / 120)
      body.vx += ((targetX - body.x) * k - body.vx * drag) * step
      body.vy += ((targetY - body.y) * k - body.vy * drag) * step
      body.x += body.vx * step
      body.y += body.vy * step
    }
  }
  const bobX = (t) => 6 * Math.sin(t * 1.35)
  const bobY = (t) => 9 * Math.cos(t * 1.8)
  const orbitSpeed = 0.32
  const angle = (i) => 2.66 - clock * orbitSpeed + i * Math.PI
  function position(x, scale, distance, flight) {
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
    // Tilting the parent toward the pointer doesn't change the local ellipse.
    if (loops) return
    moons.forEach((moon, i) => {
      const a = angle(i) + flight * 2
      // Each satellite layer spans 24 of the orbit's 600 drawing units.
      // Move just that small layer along the parent ellipse without layout.
      const x = (294 / 24) * 100 * Math.cos(a)
      const y = (92 / 24) * 100 * Math.sin(a)
      moon.style.transform = 'translate(' + x + '%, ' + y + '%)'
    })
  }
  // 1.35 and 1.8 radians/s make three and four cycles in one loop.
  const period = (2 * Math.PI) / 0.45
  let drift, float, loops, settleAt = 2.5
  function floatFrames() {
    const b = { x: 0, y: 0, vx: 0, vy: 0 }
    const frames = []
    const dt = period / 840
    // Warm up the same spring at 60 Hz. Between samples (every fourth
    // frame) linear interpolation differs by less than 0.02 CSS pixels.
    for (let i = -150; i <= 840; i++) {
      const t = i * dt
      spring(b, -2.1 + bobX(t), 0.14 + bobY(t), dt)
      if (i >= 0 && i % 4 === 0) frames.push({ transform: `translate3d(${b.x}px,${b.y}px,0)` })
    }
    return frames
  }
  function startFloat(now) {
    drift ??= floatFrames()
    float = character.animate(drift, { duration: period * 1000, iterations: Infinity })
    float.startTime = now - (clock % period) * 1000
  }
  function startOrbits(now) {
    loops = []
    // Stretch a circular orbit into the same 294 × 92 ellipse, undoing
    // the rotation and stretch on the moon itself to preserve its lighting.
    const at = (a) => ({
      transform: `scaleY(${92 / 294}) rotate(${a}rad) translateX(1225%) rotate(${-a}rad) scaleY(${294 / 92})`,
    })
    moons.forEach((moon, i) => {
      const a = angle(i)
      const loop = moon.animate([at(a), at(a - 2 * Math.PI)], {
        duration: (2000 * Math.PI) / orbitSpeed,
        iterations: Infinity,
      })
      loop.startTime = now
      loops.push(loop)
    })
  }
  function stopFloat() {
    float?.cancel()
    float = null
  }
  function stopLoops(freeze = false) {
    stopFloat()
    if (!loops) return
    for (const loop of loops) loop.cancel()
    loops = null
    // Cancelling exposes the inline transforms from the start of the loop.
    // Keep the current angle on screen when the clock is about to stop.
    if (freeze) position(body.x, 1, 0, 0)
  }
  function tick(now) {
    const scrollY = pageY
    const dt = previous ? Math.min((now - previous) / 1000, 0.05) : 1 / 60
    previous = now
    clock += dt
    age += dt
    if (age >= 3 && cue !== -1) {
      cue = -1
      highlight(-1)
    }
    const homeY = centerY + (destination?.y || 0)
    const compact = innerWidth <= 1000
    const threshold = destination ? 220 : 130
    if (ready) dock(!featured || (!grip && homeY - scrollY < threshold))
    if (!featured && !ready) {
      frame = requestAnimationFrame(tick)
      return
    }
    const velocity = clamp((scrollY - lastScroll) / dt, 1200)
    lastScroll = scrollY
    if (docked) {
      const gutter = Math.max(innerWidth * 0.03, (innerWidth - 1200) / 4)
      // Join the feedback line when the learner is working on their loop.
      // A reserved space keeps the rig clear of the inputs and focus targets.
      const note = !compact && feedback?.getBoundingClientRect()
      const teaching = note && note.top > 120 && note.bottom < innerHeight - 22
      const tx = teaching ? note.left + 42 : compact ? mastX : gutter
      const ty = teaching ? note.top + note.height / 2 :
        compact ? mastY : innerHeight * (0.33 + 0.13 * Math.sin(scrollY * 0.0024))
      dockX += (tx - dockX) * Math.min(1, dt * 11)
      dockY += (ty - dockY) * Math.min(1, dt * 9)
      if (Math.abs(dockX - tx) < 0.5) dockX = tx
      if (Math.abs(dockY - ty) < 0.5) dockY = ty
      dockY = Math.max(28, Math.min(innerHeight - 30, dockY))
      escort.style.transform = 'translate3d(' + dockX + 'px,' + dockY + 'px,0) translate(-50%,-50%)'
      pose(now, dockSide, dockX, dockY, 0, velocity)
      return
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
      : (destination?.x || 0) * flight + arc * 68 + panX * 10 + bobX(clock)
    const targetY = grip
      ? grip.y
      : (destination?.y || 0) * flight -
        arc * 68 +
        panY * 7 +
        bobY(clock) -
        jump * radius * 0.29
    spring(body, targetX, targetY, dt, grip ? 1300 : flight ? 420 : 95, grip ? 55 : flight ? 36 : 10)
    const scale = 1 - 0.68 * flight - 0.22 * arc + (grip ? 0.05 : 0)
    const x =
      clamp(body.x + centerX - innerWidth / 2, Math.max(0, innerWidth / 2 - radius * scale)) -
      centerX +
      innerWidth / 2
    const room = Math.min(centerX, innerWidth - centerX) > radius + 12
    if (grip || distance || jump || dt >= 0.05) settleAt = clock + 2.5
    const resting = clock >= settleAt && ready && cue === -1
    trail(x, body.y, dt, resting)
    if (!resting || !room) stopLoops()
    else if (pointer) stopFloat()
    if (!float) position(x, scale, distance, flight)
    if (resting && room) {
      if (!loops) startOrbits(now)
      if (!pointer && !float) startFloat(now)
    }
    pose(now, side, centerX + body.x, centerY + body.y - scrollY, body.vx, body.vy)
  }
  function poseData(side, dt, x, y, vx, vy) {
    const dx = pointer ? (pointer.x - x) / radius : -0.42
    const dy = pointer ? (pointer.y - y) / radius : 0.04
    return { id, side, dt, cue, age, x: clamp(dx, 1), y: clamp(dy, 1), vx, vy, held: !!grip }
  }
  function pose(now, size, x, y, vx, vy) {
    const seconds = ready && !busy && presentation.advance(now)
    if (seconds) {
      busy = true
      const pose = poseData(size, seconds, x, y, vx, vy)
      if (window.hpSpeech?.active) Object.assign(pose, window.hpSpeech.pose(id))
      if (sky.enabled) pose.camera = sky.frame(seconds)
      worker.postMessage(pose)
    }
    frame = requestAnimationFrame(tick)
  }
  function reset() {
    window.hpSpeech?.stop()
    stopLoops(true)
    settleAt = clock + 2.5
    dock(false)
    cancelAnimationFrame(frame)
    presentation.reset()
    frame = previous = grip = null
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
    if (!enabled || document.hidden || document.querySelector('#launch-film[open]')) {
      window.hpSpeech?.stop()
      stopLoops(true)
      cancelAnimationFrame(frame)
      presentation.reset()
      frame = previous = grip = null
    } else if (!frame) {
      measure()
      if (!worker) start()
      if (!failed) frame = requestAnimationFrame(tick)
    }
  }
  document.addEventListener('guide-reply', ({ detail: { cue, text } }) => {
    if (!enabled || !ready || failed || !frame || document.hidden) return
    if (cue !== undefined) react(cue)
    window.hpSpeech?.speak(id, text, worker)
  })
  document.addEventListener('visibilitychange', refresh)
  document.addEventListener('film-visibility', refresh)
  window.addEventListener('pointermove', (e) => {
    if (e.pointerType === 'mouse') pointer = { x: e.clientX, y: e.clientY }
    if (grip?.id !== e.pointerId) return
    const x = e.clientX - grip.startX,
      y = e.clientY - grip.startY
    moved ||= Math.hypot(x, y) > 5
    grip.x = clamp(grip.originX + x, Math.min(innerWidth * 0.35, radius * 1.35))
    grip.y = clamp(grip.originY + y, radius * 0.75)
  })
  document.documentElement.addEventListener('pointerleave', () => {
    if (pointer) settleAt = clock + 2.5
    pointer = null
  })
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
    attach,
    sendSky(message) {
      worker.postMessage(message, message.surface ? [message.surface] : [])
    },
    get active() {
      return enabled && !failed
    },
    clicked(e) {
      return !e.detail || !moved
    },
    react,
    select(index) {
      window.hpSpeech?.stop()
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
      reflect()
      refresh()
    },
  }
}
