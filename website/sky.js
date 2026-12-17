// Keep a single GPU context and set of textures for the demo and closing sections.
// Each has its own prerendered backdrop until the first frame is ready.
;(() => {
  const motion = document.querySelector('#motion')
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  const scenes = [...document.querySelectorAll('.orbit')]
  const canvas = document.createElement('canvas')
  const received = document.querySelector('#continue')
  const pointer = { x: 0, y: 0 }
  let x = 0,
    y = 0,
    signal = 0
  const saveData = !!navigator.connection?.saveData
  let paused = reduced.matches || saveData
  let active,
    renderer,
    pending,
    frame,
    previous,
    elapsed = 0
  let available = true

  function draw(now) {
    if (!previous || now - previous >= 1000 / 30 - 1) {
      elapsed += previous ? Math.min(now - previous, 66) / 1000 : 0
      previous = now
      const { top, width, height } = active.getBoundingClientRect()
      const scale = Math.min(devicePixelRatio, 2, Math.sqrt(2100000 / (width * height)))
      const w = Math.round(width * scale),
        h = Math.round(height * scale)
      if (canvas.width !== w || canvas.height !== h) {
        canvas.width = w
        canvas.height = h
      }
      x += (pointer.x - x) * 0.09
      y += (pointer.y - y) * 0.09
      signal += (Number(!received.hidden) - signal) * 0.12
      const scene = scenes.indexOf(active) + 1
      const progress = (innerHeight - top) / (innerHeight + height) - 0.5
      renderer.draw(scene, {
        seconds: elapsed,
        travel: progress,
        x,
        y,
        received: signal,
        compact: width <= 900,
      })
    }
    frame = requestAnimationFrame(draw)
  }

  function stop(detach = true) {
    cancelAnimationFrame(frame)
    previous = 0
    if (detach) canvas.remove()
  }
  async function refresh() {
    const scene = scenes.find((el) => {
      const box = el.getBoundingClientRect()
      return box.bottom > 0 && box.top < innerHeight
    })
    const next = available && !paused && !document.hidden && scene
    if (active === next) return
    active = next
    // Freeze the current frame when paused. Keep the stills for other sections.
    stop(!available || scene !== canvas.parentElement)
    if (!next) return
    if (canvas.isConnected) {
      draw(performance.now())
      return
    }
    try {
      pending ??= import('/orbit/renderer.js').then((module) => module.createRenderer(canvas))
      renderer = await pending
      await renderer.prepare(scenes.indexOf(next) + 1)
      if (active !== next || canvas.isConnected) return
      next.append(canvas)
      draw(performance.now())
    } catch (error) {
      available = false
      stop()
      console.warn('Using still orbital scenes', error)
    }
  }
  canvas.addEventListener('webglcontextlost', (event) => {
    event.preventDefault()
    available = false
    stop()
    refresh()
  })
  canvas.addEventListener('webglcontextrestored', () => {
    available = true
    pending = undefined
    refresh()
  })
  const observer = new IntersectionObserver(refresh)
  scenes.forEach((scene) => observer.observe(scene))
  document.addEventListener('visibilitychange', refresh)
  window.addEventListener('pointermove', (event) => {
    if (event.pointerType !== 'mouse') return
    pointer.x = (2 * event.clientX) / innerWidth - 1
    pointer.y = 1 - (2 * event.clientY) / innerHeight
  })
  let effects
  function setup() {
    gsap.registerPlugin(ScrollTrigger)
    gsap.from('.intro', {
      y: 14,
      duration: 0.7,
      ease: 'power3.out',
      stagger: 0.08,
      clearProps: 'transform',
    })
    for (const section of document.querySelectorAll('.gallery,.stories')) {
      gsap.from(section, {
        y: 24,
        duration: 0.7,
        ease: 'power3.out',
        clearProps: 'transform',
        scrollTrigger: { trigger: section, start: 'top 94%', once: true },
      })
    }
  }
  const visible = new Set()
  const videos = document.querySelectorAll('video')
  const playback = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        const video = entry.target
        if (entry.intersectionRatio >= 0.35) {
          visible.add(video)
          if (!paused && !video.dataset.stopped) video.play().catch(() => {})
        } else {
          visible.delete(video)
          video.pause()
        }
      }
    },
    { threshold: 0.35 },
  )
  for (const video of videos) {
    video.onpause = () => {
      if (video.controls && visible.has(video) && !paused && video.readyState) video.dataset.stopped = 'true'
    }
    video.onplay = () => delete video.dataset.stopped
    playback.observe(video)
  }
  // One reel per guide. The native renderer puts a keyframe at each cue.
  const reel = document.querySelector('.character video')
  const character = reel.parentElement
  const guides = [...document.querySelectorAll('[data-guide]')]
  const cues = [...document.querySelectorAll('[data-cue]')]
  let stopAt = null
  function highlight(time) {
    for (const cue of cues) {
      const start = Number(cue.dataset.cue)
      cue.setAttribute('aria-current', String(time >= start && time < start + 3))
    }
  }
  function loadReel() {
    if (!reel.hasAttribute('src')) reel.src = reel.dataset.src
  }
  function react(start) {
    loadReel()
    stopAt = paused ? start + 3 : null
    reel.loop = !paused
    reel.currentTime = start
    highlight(start)
    reel.play().catch(() => {})
  }
  character.onclick = () => react(3)
  for (const button of cues) button.onclick = () => react(Number(button.dataset.cue))
  reel.ontimeupdate = () => {
    if (stopAt !== null && reel.currentTime >= stopAt - 0.05) {
      reel.pause()
      stopAt = null
    }
    highlight(reel.currentTime)
  }
  for (const button of guides) {
    button.onclick = () => {
      const name = button.textContent.trim()
      for (const guide of guides) guide.setAttribute('aria-pressed', String(guide === button))
      document.querySelector('.picker-label strong').textContent = name
      character.setAttribute('aria-label', 'Make ' + name + ' celebrate')
      stopAt = null
      const path = '/films/guides/' + button.dataset.guide
      reel.poster = path + '.jpg'
      reel.dataset.src = path + '.mp4'
      if (paused) {
        reel.removeAttribute('src')
        reel.load()
      } else reel.src = reel.dataset.src
      highlight(0)
      if (!paused && visible.has(reel)) reel.play().catch(() => {})
    }
  }
  function update() {
    stopAt = null
    reel.loop = !paused
    if (!paused) loadReel()
    const label = paused ? 'Play motion' : 'Pause motion'
    motion.setAttribute('aria-label', label)
    motion.title = label
    motion.textContent = paused ? '▶' : 'Ⅱ'
    for (const video of visible) {
      if (paused) video.pause()
      else if (!video.dataset.stopped) video.play().catch(() => {})
    }
    document.body.classList.toggle('still', paused)
    refresh()
    effects?.revert()
    if (!paused && window.gsap && window.ScrollTrigger) effects = gsap.context(setup)
  }
  motion.onclick = () => {
    paused = !paused
    update()
  }
  reduced.onchange = () => {
    paused = reduced.matches || saveData
    update()
  }
  update()
})()
