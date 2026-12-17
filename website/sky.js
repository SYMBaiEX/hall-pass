// Keep a single GPU context and set of textures for the three distant sections.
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
      const scene = scenes.indexOf(active)
      const progress = scene === 0 ? -top / height : (innerHeight - top) / (innerHeight + height) - 0.5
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
      await renderer.prepare(scenes.indexOf(next))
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
    const scrub = (subject, trigger, props, start = 'top bottom', end = 'bottom top') =>
      gsap.to(subject, { ...props, ease: 'none', scrollTrigger: { trigger, start, end, scrub: 0.4 } })
    scrub('.flight', '.hero', { yPercent: 24, rotation: -9 }, 'top top')
    scrub('.intro', '.hero', { yPercent: -17, opacity: 0.12 }, 'top top')
    gsap.from('#practice>.screenshot', {
      rotateX: 12,
      scale: 0.94,
      y: 50,
      ease: 'none',
      scrollTrigger: { trigger: '#practice', start: 'top 85%', end: 'top 8%', scrub: 0.5 },
    })
    scrub('.gallery article:nth-child(2)', '#open-source', { yPercent: -7 })
    scrub('.wordmark', '.site-end', { yPercent: 12 }, 'top bottom', 'bottom bottom')
    for (const section of document.querySelectorAll('.band,.site-end')) {
      const elements = section.querySelectorAll(
        'h2,.eyeline,.features article,#console,.gallery img,.split>div,figure div,details,.notes-list a,.sources a,blockquote',
      )
      for (const el of elements) {
        gsap.from(el, {
          y: 22,
          duration: 0.8,
          ease: 'power3.out',
          clearProps: 'opacity,transform',
          scrollTrigger: { trigger: el, start: 'top 96%', once: true },
        })
      }
    }
    gsap.from('.intro>*', {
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
  new ResizeObserver(() => {
    if (!paused) window.ScrollTrigger?.refresh(true)
  }).observe(document.querySelector('main'))
  update()
})()
