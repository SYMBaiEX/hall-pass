// A single worker follows GPUI's guide slot from the toolbar to the Guide and
// Settings pages. The application owns scrolling, selection, input and focus.
;(() => {
  const motion = matchMedia('(prefers-reduced-motion: reduce)')
  let worker, canvas, frame, slot, pointer, timeout
  let failed = false, ready = false, busy = false, last = 0, since = 0
  let cue, focusX = 0, focusY = 0
  let covered = false
  const supported = typeof Worker === 'function' && !!HTMLCanvasElement.prototype.transferControlToOffscreen
  const enabled = () => supported && !covered && !failed && !motion.matches

  // Speech belongs to a reply, not a paint. A Guide opened from the drawer
  // can receive the reply before GPUI has placed its first visible actor.
  let pendingReply
  function stopSpeech() {
    pendingReply = undefined
    window.hpSpeech?.stop()
  }
  function deliver() {
    if (!pendingReply || !slot || !ready || document.hidden) return
    const text = pendingReply
    pendingReply = undefined
    window.hpSpeech?.speak(slot.id, text, worker)
  }
  // The GPUI host writes through hpPreference using exactly this scope. Keep
  // chat history on this device, out of cloud progress and browser URLs.
  window.hpGuideRead = name => localStorage.getItem(window.hpKey('hallpass.workspace.' + name))
  window.hpGuideStopSpeech = stopSpeech
  window.hpGuidePrime = () => {
    if (slot && enabled() && !document.hidden) window.hpSpeech?.prime()
  }
  window.hpGuideSpeak = (text) => {
    if (!text || !supported || failed || motion.matches || document.hidden) return
    pendingReply = text
    if (!slot || !ready) window.hpSpeech?.prime()
    deliver()
  }
  window.hpGuideMuted = () => window.hpSpeech?.muted ?? true
  window.hpGuideToggleSound = () => window.hpSpeech?.toggle()
  // The toggle can originate in GPUI. Repaint after its action handler returns.
  addEventListener('hp-speech-change', () => queueMicrotask(() => window.hpRefreshGuide?.()))

  function stop() {
    stopSpeech()
    cancelAnimationFrame(frame)
    frame = 0
    clearTimeout(timeout)
    if (worker) {
      worker.onmessage = worker.onerror = null
      worker.terminate()
    }
    canvas?.remove()
    slot = canvas = worker = null
    ready = busy = false
    last = 0
  }
  function fallback() {
    failed = true
    stop()
    queueMicrotask(() => window.hpRefreshGuide?.())
  }
  function start() {
    try {
      canvas = document.createElement('canvas')
      canvas.id = 'workspace-guide'
      canvas.setAttribute('aria-hidden', 'true')
      canvas.style.cssText = 'position:fixed;left:0;top:0;pointer-events:none;z-index:1'
      canvas.hidden = true
      worker = new Worker('/orbit/guide-worker.js')
      worker.onerror = fallback
      const target = canvas.transferControlToOffscreen()
      worker.onmessage = ({data}) => {
        if (data?.voice) return window.hpSpeech?.receive(data)
        if (data === 'fallback') return fallback()
        clearTimeout(timeout)
        ready = true
        busy = false
        if (slot && data === slot.id) {
          canvas.hidden = false
          canvas.dataset.actor = String(data)
        }
        schedule()
      }
      worker.postMessage({canvas:target}, [target])
      timeout = setTimeout(fallback, 8000)
      document.body.append(canvas)
    } catch { fallback() }
  }
  function schedule() {
    if (pendingReply) deliver()
    if (frame || busy || !ready || !slot || document.hidden) return
    frame = requestAnimationFrame(tick)
  }
  function tick(now) {
    frame = 0
    if (!slot || document.hidden) return stopSpeech()
    const {id, tint, x, y, side} = slot
    const age = (now - since) / 1000
    const speaking = window.hpSpeech?.active
    const interval = speaking || age < 2 || pointer?.at > now - 700 ? 33 : 80
    if (now - last < interval) return schedule()
    const dt = Math.min((now - last) / 1000, .08)
    const gaze = (p, start) => Math.max(-1, Math.min(1, ((p - start) / side - .5) * .8))
    const follow = pointer && pointer.at > now - 3500
    focusX += ((follow ? gaze(pointer.x, x) : .25) - focusX) * Math.min(1, dt * 9)
    focusY += ((follow ? gaze(pointer.y, y) : 0) - focusY) * Math.min(1, dt * 9)
    last = now
    busy = true
    worker.postMessage({id, tint, side:Math.min(480, Math.ceil(side * devicePixelRatio)),
      dt, cue, age, x:focusX, y:focusY, vx:0, vy:0, held:false,
      ...(speaking ? window.hpSpeech.pose(id) : null)})
  }
  window.hpGuideEnabled = enabled
  window.hpGuideFrame = (occluded) => {
    covered = occluded
    // GPUI clears the previous slot before painting. Only drop the reply
    // when this frame really has no visible actor (e.g. a narrow reader).
    if (pendingReply || window.hpSpeech?.active) {
      if (covered) stopSpeech()
      else queueMicrotask(() => { if (!slot) stopSpeech() })
    }
    slot = null
    if (canvas) canvas.hidden = true
  }
  window.hpGuidePaint = (id, tint, action, x, y, side, top, bottom) => {
    if (!enabled() || side <= 0 || y + side <= top || y >= bottom) return window.hpGuideFrame(covered)
    if (!worker) start()
    if (!canvas) return
    const identity = [id, tint, action, side].join('/')
    if (canvas.dataset.pose !== identity) {
      canvas.dataset.pose = identity
      cue = action
      since = performance.now()
    }
    slot = {id, tint, x, y, side}
    canvas.style.width = canvas.style.height = side + 'px'
    canvas.style.transform = 'translate3d(' + x + 'px,' + y + 'px,0)'
    canvas.style.clipPath = 'inset(' + Math.max(0,top-y) + 'px 0 ' + Math.max(0,y+side-bottom) + 'px 0)'
    canvas.hidden = canvas.dataset.actor !== String(id)
    schedule()
  }
  addEventListener('pointermove', event => {
    if (slot) pointer = {x:event.clientX, y:event.clientY, at:performance.now()}
  }, {passive:true})
  addEventListener('pointerdown', event => {
    if (!slot || event.clientX < slot.x || event.clientX > slot.x + slot.side ||
        event.clientY < slot.y || event.clientY > slot.y + slot.side) return
    cue = 3
    since = performance.now()
  }, {passive:true})
  motion.addEventListener('change', () => { stop(); window.hpRefreshGuide?.() })
  document.addEventListener('visibilitychange', () => document.hidden ? stopSpeech() : schedule())
  addEventListener('pagehide', event => event.persisted ? stopSpeech() : stop())
})()
