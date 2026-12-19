// Keep a single GPU context and set of textures across the hero and closing sections.
// Each has its own prerendered backdrop until the first frame is ready.
;(() => {
  const motion = document.querySelector('#motion')
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  let scenes = []
  let canvas = document.createElement('canvas')
  const pointer = { x: 0, y: 0 }
  let x = 0,
    y = 0
  const saveData = !!navigator.connection?.saveData
  let paused = reduced.matches || saveData
  let active,
    renderer,
    pending,
    releaseTimer,
    frame,
    elapsed = 0
  const presentation = createPresentationClock()
  let available = true
  const earthrise = 3
  const moonrise = 4
  const sceneFor = (element) => (element.id === 'sunrise' ? earthrise : moonrise)

  function view(element) {
    const { top, width, height } = element.getBoundingClientRect()
    const pixels = sceneFor(element) === earthrise ? 3686400 : 2100000
    const scale = Math.min(devicePixelRatio, 2, Math.sqrt(pixels / (width * height)))
    const w = Math.round(width * scale), h = Math.round(height * scale)
    // At H/W <= .70 even full parallax stays inside the native texture window.
    const wide = innerWidth >= 800 && w >= 900 && h <= w * 0.7
    return { top, width, height, w, h, wide, dpr: devicePixelRatio }
  }

  // A stationary hero has fixed geometry. Reading its bounds after the guide
  // has moved would force style resolution in the middle of the frame.
  // The closing scene can shift with the content above it, so measure it live.
  let projection
  function invalidate() {
    projection = undefined
  }
  const size = new ResizeObserver(invalidate)
  window.addEventListener('scroll', invalidate, { passive: true })
  window.addEventListener('resize', invalidate)
  // Both surfaces move independently in the DOM. On WebGPU the stage sends
  // one camera and pose per frame, so neither queue can outrun the other.
  const shared = {
    enabled: !!navigator.gpu && typeof HTMLCanvasElement.prototype.transferControlToOffscreen === 'function',
    frame(dt) {
      if (active && readyScene === serial) return camera(dt)
    },
    message(data) {
      if (data.sky === 'fallback') return useWebGL()
      if (data.serial !== serial || !active || !shared.enabled) return
      // Keep the poster visible through compilation and the first submit.
      if (data.sky === 'ready') {
        readyScene = serial
        return
      }
      clearTimeout(loading)
      active.append(canvas)
    },
  }
  let serial = 0, readyScene, transferred = false, loading, mapWindow, mapLimit
  const textureLimit = () => innerWidth < 800 ? 2048 : 4096
  function useWebGL() {
    if (!shared.enabled) return
    clearTimeout(loading)
    shared.enabled = false
    canvas.remove()
    if (transferred) canvas = document.createElement('canvas')
    active = null
    refresh()
  }
  function prepareShared(next) {
    const {wide} = view(next)
    mapLimit = textureLimit()
    mapWindow = wide
    const surface = transferred ? undefined : canvas.transferControlToOffscreen()
    transferred = true
    canvas.dataset.map = wide ? 'detail' : 'full'
    stage.sendSky({sky: 'prepare', serial: ++serial, scene: sceneFor(next), wide, limit: mapLimit, surface})
    loading = setTimeout(() => {
      stage.sendSky({sky: 'cancel'})
      useWebGL()
    }, 8000)
  }
  function camera(dt) {
    elapsed += dt
    const scene = sceneFor(active)
    if (projection && projection.dpr !== devicePixelRatio) invalidate()
    const measureEarth = scene === earthrise && !projection
    const {top, width, height, w, h, wide} =
      scene === earthrise ? (projection ??= view(active)) : view(active)
    if (measureEarth && !(shared.enabled
      ? mapWindow === wide && mapLimit >= textureLimit()
      : renderer.fitsEarth(wide))) {
      canvas.remove()
      active = null
      refresh()
      return
    }
    const follow = 1 - Math.pow(0.91, 30 * dt)
    x += (pointer.x - x) * follow
    y += (pointer.y - y) * follow
    const travel = scene === earthrise
      ? Math.min(1, Math.max(0, -top / height))
      : (innerHeight - top) / (innerHeight + height) - 0.5
    return {scene, serial, w, h, seconds: elapsed, travel, x, y, compact: width <= 760}
  }

  function draw(now) {
    const dt = presentation.advance(now)
    if (dt) {
      const state = camera(dt)
      if (!state) return
      if (canvas.width !== state.w || canvas.height !== state.h) {
        canvas.width = state.w
        canvas.height = state.h
      }
      renderer.draw(state.scene, state)
    }
    frame = requestAnimationFrame(draw)
  }

  function stop(detach = true) {
    cancelAnimationFrame(frame)
    clearTimeout(loading)
    clearTimeout(releaseTimer)
    presentation.reset()
    if (detach) {
      canvas.remove()
      // Ignore quick scroll reversals. Long lessons and other pages should
      // not retain full-size Earth and Moon textures behind the guide.
      releaseTimer = setTimeout(() => {
        if (active || !available) return
        if (shared.enabled && transferred) stage.sendSky({sky: 'release'})
        else renderer?.release()
      }, 2200)
    }
  }
  async function refresh() {
    const scene = scenes.find((el) => {
      const box = el.getBoundingClientRect()
      return box.bottom > 0 && box.top < innerHeight
    })
    const next = available && !paused && !document.hidden && !document.querySelector('#launch-film[open]') && scene
    if (active === next) {
      // A paused frame belongs to its visible section. A scroll or route
      // change must still detach it and retire the previous map textures.
      if (!next && canvas.parentElement && canvas.parentElement !== scene) stop()
      return
    }
    size.disconnect()
    invalidate()
    if (next && sceneFor(next) === earthrise) size.observe(next)
    active = next
    // Freeze the current frame when paused. Keep the stills for other sections.
    stop(!available || scene !== canvas.parentElement)
    if (!next) return
    if (canvas.isConnected) {
      if (!shared.enabled) draw(performance.now())
      return
    }
    try {
      if (shared.enabled) return prepareShared(next)
      if (!pending) {
        observeLoss(canvas)
        pending = import('/orbit/renderer.js').then((module) => module.createRenderer(canvas))
      }
      renderer = await pending
      if (active !== next) return
      await renderer.prepare(sceneFor(next), view(next).wide)
      if (active !== next || canvas.isConnected) return
      next.append(canvas)
      draw(performance.now())
    } catch (error) {
      if (shared.enabled) return useWebGL()
      available = false
      stop()
      console.warn('Using still orbital scenes', error)
    }
  }
  function observeLoss(canvas) {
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
  }
  const observer = new IntersectionObserver(refresh)
  // The horizon image is deliberately outside the initial loading budget.
  // Warm the still before the animated scene enters view, even when paused.
  const approach = new IntersectionObserver((entries) => {
    for (const entry of entries) entry.target.classList.toggle('approaching', entry.isIntersecting)
  }, { rootMargin: '800px 0px' })
  window.addEventListener('pointermove', (event) => {
    if (event.pointerType !== 'mouse') return
    // Pointer capture during a throw can report positions outside the window.
    pointer.x = Math.max(-1, Math.min(1, (2 * event.clientX) / innerWidth - 1))
    pointer.y = Math.max(-1, Math.min(1, 1 - (2 * event.clientY) / innerHeight))
  })
  let effects
  function setup() {
    gsap.registerPlugin(ScrollTrigger)
    gsap.from('.intro > *', {
      y: 26,
      duration: 0.9,
      ease: 'power3.out',
      stagger: 0.075,
      clearProps: 'transform',
    })
    gsap.from('.planetarium', { scale: 0.74, duration: 1.1, ease: 'power3.out', clearProps: 'transform' })
    function travel(target, trigger, from, start = 'top bottom', end = 'center 62%') {
      if (typeof trigger === 'string' && !document.querySelector(trigger)) return
      // Keep the vanishing point fixed. Interpolating perspective towards zero
      // cancels the shrinking tilt until the very last frame.
      const { transformPerspective, ...pose } = from
      if (transformPerspective) gsap.set(target, { transformPerspective })
      gsap.from(target, {
        ...pose,
        ease: 'sine.inOut',
        scrollTrigger: { trigger, start, end, scrub: 0.5 },
      })
    }
    const controls = document.querySelector('.hero .console')
    gsap.to('.hero .intro', {
      y: (_, intro) => {
        const space = controls.offsetTop - intro.offsetTop - intro.offsetHeight
        return Math.min(intro.offsetHeight * 0.17, Math.max(0, space - 20))
      },
      opacity: 0.28,
      ease: 'none',
      scrollTrigger: { trigger: '.hero', start: 'top top', end: '65% top', scrub: true, invalidateOnRefresh: true },
    })
    travel('#practice .screenshot', '#practice', {
      rotationX: 27,
      rotationY: -11,
      y: 90,
      scale: 0.82,
      transformPerspective: 1100,
    })
    travel('.drawing-board', '#demo', { rotation: -28, scale: 0.8 })
    travel('#review', '#schools', { rotationX: 14, rotationY: -8, scale: 0.92, transformPerspective: 1000 })
    travel('#films .screen', '#films', { scale: 0.86, rotationX: 22, transformPerspective: 950 })
    for (const row of document.querySelectorAll('.gallery,.stories')) {
      for (const [i, item] of [...row.children].entries()) {
        travel(
          item,
          item,
          { y: innerWidth > 760 ? 56 + i * 62 : 45, rotation: innerWidth > 760 ? (i - 1) * 4 : 0 },
          'top bottom',
          'center 66%',
        )
      }
    }
  }
  const visible = new Set()
  const playback = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        const video = entry.target
        if (entry.intersectionRatio >= 0.35) {
          visible.add(video)
          if (!paused) video.play().catch(() => {})
        } else {
          visible.delete(video)
          video.pause()
        }
      }
    },
    { threshold: 0.35 },
  )
  // Only load a reel if the worker is unavailable or a paused visitor asks for one cue.
  const reel = document.querySelector('.character video')
  const character = reel.parentElement
  const guides = [...document.querySelectorAll('[data-guide]')]
  const cues = [...document.querySelectorAll('[data-cue]')]
  let stopAt = null
  function fallback() {
    if (!paused && visible.has(reel)) react(0)
  }
  const stage = createGuideStage(character, fallback, highlight, shared)
  // A background tab has no worker yet. Let the stage start it on the
  // first visibility change before asking it to prepare a scene.
  document.addEventListener('visibilitychange', refresh)
  const reelObserver = new IntersectionObserver(([entry]) => {
    if (entry.isIntersecting) {
      visible.add(reel)
      if (!stage.active && !paused) {
        loadReel()
        reel.play().catch(() => {})
      }
    } else {
      visible.delete(reel)
      reel.pause()
    }
  })
  reelObserver.observe(character)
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
    if (stage.active) return stage.react(start)
    loadReel()
    stopAt = paused ? start + 3 : null
    reel.loop = !paused
    reel.currentTime = start
    highlight(start)
    reel.play().catch(() => {})
  }
  character.onclick = (e) => {
    if (stage.clicked(e)) react(3)
  }
  for (const button of cues) button.onclick = () => react(Number(button.dataset.cue))
  reel.ontimeupdate = () => {
    if (stage.active) return
    if (stopAt !== null && reel.currentTime >= stopAt - 0.05) {
      reel.pause()
      stopAt = null
    }
    highlight(reel.currentTime)
  }
  const dock = document.querySelector('.escort')
  const menu = document.querySelector('.guide-menu')
  const roster = document.querySelector('.roster')
  const key = 'hallpass.guide'
  const shortcuts = guides.map((button) => {
    const option = button.cloneNode(true)
    option.removeAttribute('data-guide')
    option.onclick = () => {
      choose(button)
      menu.hidePopover()
      if (!dock.hidden) dock.focus({ preventScroll: true })
    }
    menu.querySelector('.guide-options').append(option)
    button.onclick = () => choose(button)
    return option
  })
  function arrows(group, items) {
    group.onkeydown = (e) => {
      const i = items.indexOf(e.target)
      const next = { ArrowLeft: i - 1, ArrowRight: i + 1, Home: 0, End: items.length - 1 }[e.key]
      if (i < 0 || next === undefined) return
      e.preventDefault()
      const item = items[(next + items.length) % items.length]
      item.focus()
      if (items === guides) item.click()
    }
  }
  arrows(roster, guides)
  arrows(menu, shortcuts)
  menu.addEventListener('beforetoggle', (e) => {
    if (e.newState === 'open') {
      const rect = dock.getBoundingClientRect()
      menu.style.setProperty('--dock-top', Math.max(76, rect.y - 20) + 'px')
      menu.style.setProperty('--dock-left', rect.right + 10 + 'px')
    }
  })
  // The trophy is the learner's own turtle loop. Keep its geometry through site navigation.
  let flower = 0
  function showGuide(button) {
    const speaker = document.querySelector('#lesson-guide')
    if (speaker) speaker.textContent = button.textContent.trim()
    const label = document.querySelector('[data-guide-name]')
    const bloom = document.querySelector('.orbit-bloom')
    if (!bloom) return
    bloom.replaceChildren()
    if (!label) return
    label.textContent = button.textContent.trim()
    const petals = flower || [8, 6, 12, 5, 10, 16][guides.indexOf(button)]
    bloom.classList.toggle('earned', !!flower)
    for (let i = 0; i < petals; i++) {
      const petal = document.createElementNS(bloom.namespaceURI, 'circle')
      petal.setAttribute('cx', 300)
      petal.setAttribute('cy', 102)
      petal.setAttribute('r', 108)
      petal.setAttribute('transform', 'rotate(' + (-360 * i / petals) + ' 300 210)')
      petal.setAttribute('pathLength', 1)
      petal.style.animationDelay = (i * 900) / petals + 'ms'
      bloom.append(petal)
    }
    const result = document.querySelector('#pattern-result')
    result.textContent = flower ? 'Your ' + flower + ' circles are orbiting ' + label.textContent + '.' : ''
  }
  function choose(button, remember = true) {
    const name = button.textContent.trim()
    const index = guides.indexOf(button)
    const slug = button.dataset.guide
    if (remember) {
      try {
        localStorage.setItem(key, slug)
      } catch {}
    }
    for (const options of [guides, shortcuts])
      options.forEach((item, i) => item.setAttribute('aria-pressed', String(i === index)))
    document.querySelector('.picker-label strong').textContent = name
    character.setAttribute('aria-label', 'Make ' + name + ' celebrate')
    dock.setAttribute('aria-label', 'Change companion, currently ' + name)
    dock.title = name + ' · Change companion'
    dock.querySelector('img').src = button.querySelector('img').src
    stopAt = null
    const path = '/films/guides/' + slug
    if (reel.dataset.src !== path + '.mp4') {
      reel.poster = path + '.jpg'
      reel.dataset.src = path + '.mp4'
      reel.removeAttribute('src')
      reel.load()
    }
    roster.style.setProperty('--selected', index)
    showGuide(button)
    stage.select(index)
    document.dispatchEvent(new CustomEvent('guide-choice', { detail: { picked: remember } }))
    highlight(-1)
    if (remember && !paused && (stage.active || visible.has(reel))) react(0)
  }
  let saved
  try {
    saved = localStorage.getItem(key)
  } catch {}
  choose(guides.find((b) => b.dataset.guide === saved) || guides[0], false)
  const menuMotion = menu.querySelector('.guide-motion')
  document.addEventListener('film-visibility', () => {
    refresh()
    for (const video of visible) {
      if (document.querySelector('#launch-film[open]')) video.pause()
      else if (!paused && (video !== reel || !stage.active)) video.play().catch(() => {})
    }
  })
  menuMotion.onclick = () => motion.click()
  function update() {
    stopAt = null
    reel.pause()
    reel.loop = !paused
    stage.enable(!paused)
    if (!stage.active && !paused && visible.has(reel)) loadReel()
    highlight(-1)
    const label = paused ? 'Play motion' : 'Pause motion'
    motion.setAttribute('aria-label', label)
    menuMotion.textContent = label
    motion.title = label
    motion.querySelector('span').textContent = paused ? 'Play' : 'Pause'
    for (const video of visible) {
      if (video === reel && stage.active) continue
      if (paused) video.pause()
      else video.play().catch(() => {})
    }
    document.body.classList.toggle('still', paused)
    refresh()
    effects?.revert()
    if (document.querySelector('.hero #guides') && !paused && window.gsap && window.ScrollTrigger) effects = gsap.context(setup)
  }
  motion.onclick = () => {
    paused = !paused
    update()
  }
  reduced.onchange = () => {
    paused = reduced.matches || saveData
    update()
  }
  window.PublicSite.onPage((signal) => {
    if (window.hpSpeech) {
      const buttons = document.querySelectorAll('.guide-sound')
      const updateSound = () => {
        for (const button of buttons) button.textContent = window.hpSpeech.muted ? 'Unmute voice' : 'Mute voice'
      }
      for (const button of buttons) {
        button.hidden = false
        button.addEventListener('click', () => window.hpSpeech.toggle(), { signal })
      }
      window.addEventListener('hp-speech-change', updateSound, { signal })
      updateSound()
    }
    document.querySelectorAll('#horizon, .site-end').forEach((el) => approach.observe(el))
    scenes = [...document.querySelectorAll('.orbit')]
    // The homepage already extends the launch horizon into its footer.
    const strip = document.querySelector('.lunar-strip')
    if (strip && !document.querySelector('#horizon')) scenes.push(strip)
    scenes.forEach((scene) => observer.observe(scene))
    const videos = document.querySelectorAll('#films video')
    for (const video of videos) playback.observe(video)
    const selected = () => guides.find((b) => b.getAttribute('aria-pressed') === 'true')
    showGuide(selected())
    document.addEventListener('guide-pattern', ({ detail }) => {
      if (!Number.isInteger(detail) || detail < 4 || detail > 72 || 360 % detail) return
      flower = detail
      const heading = document.querySelector('.hero h1')
      heading.tabIndex = -1
      heading.focus({ preventScroll: true })
      if (location.hash === '#demo') history.replaceState(history.state, '', location.pathname + location.search)
      scrollTo({ top: 0, behavior: paused ? 'instant' : 'smooth' })
      showGuide(selected())
      if (!paused) react(3)
    }, { signal })
    stage.attach()
    update()
    signal.addEventListener('abort', () => {
      window.hpSpeech?.stop()
      effects?.revert()
      effects = null
      observer.disconnect()
      approach.disconnect()
      scenes = []
      refresh()
      playback.disconnect()
      for (const video of videos) {
        visible.delete(video)
        video.pause()
      }
      menu.hidePopover?.()
    })
  })
})()
