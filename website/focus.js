window.HallPass.register('/focus.js', signal => {
  'use strict'
  const key = window.hpKey('hallpass.reading.large')
  const host = () => document.querySelector('.study #focus-tools')
  let mounted = false
  function mount(place) {
    if (mounted) return
    mounted = true
    const study = place.closest('.study')
    place.innerHTML = `
    <div class="focus-bar">
      <button type="button" class="btn focus-toggle" aria-expanded="false" aria-controls="focus-panel">Focus</button>
      <div class="focus-panel" id="focus-panel" hidden>
        <select class="picker focus-minutes" id="focus-minutes" aria-label="Timer length">
          <option value="600">10 min</option>
          <option value="1200">20 min</option>
          <option value="1800">30 min</option>
        </select>
        <output class="focus-clock" for="focus-minutes">10:00</output>
        <button type="button" class="btn focus-start">Start</button>
        <button type="button" class="btn focus-reset">Reset</button>
        <button type="button" class="btn focus-size" aria-pressed="false">Larger text</button>
        <button type="button" class="btn focus-exit">Exit</button>
      </div>
    </div>
    <p class="focus-note" role="status" aria-live="polite"></p>`
    const toggle = place.querySelector('.focus-toggle')
    const panel = place.querySelector('.focus-panel')
    const minutes = place.querySelector('.focus-minutes')
    const clock = place.querySelector('.focus-clock')
    const start = place.querySelector('.focus-start')
    const reset = place.querySelector('.focus-reset')
    const size = place.querySelector('.focus-size')
    const exit = place.querySelector('.focus-exit')
    const note = place.querySelector('.focus-note')
    let active = false
    let running = false
    // The optional study desk runs on its own origin.
    try {
      const goal = JSON.parse(localStorage.getItem(window.hpKey('hallpass.desk.v1')))?.plan?.minutes
      if ([10, 20, 30].includes(goal)) minutes.value = String(goal * 60)
    } catch {}
    let total = Number(minutes.value)
    let left = total,
      deadline = 0
    let timer = null
    let large = false
    try {
      large = localStorage.getItem(key) === '1'
    } catch {}
    const format = (seconds) =>
      Math.floor(seconds / 60) + ':' + String(seconds % 60).padStart(2, '0')
    const paintSize = () => {
      study.classList.toggle('reading-large', large)
      size.setAttribute('aria-pressed', String(large))
      size.textContent = large ? 'Normal text' : 'Larger text'
    }
    const paint = () => {
      clock.textContent = format(left)
      start.textContent = running ? 'Pause' : 'Start'
      start.setAttribute('aria-pressed', String(running))
      minutes.disabled = running
      note.textContent = left === 0 ? 'Timer finished' : ''
    }
    const stop = () => {
      clearInterval(timer)
      timer = null
      running = false
    }
    const tick = () => {
      left = Math.max(0, Math.ceil((deadline - Date.now()) / 1000))
      if (left === 0) stop()
      paint()
    }
    const setActive = (on) => {
      active = on
      study.classList.toggle('focus-on', on)
      toggle.setAttribute('aria-expanded', String(on))
      panel.hidden = !on
      if (!on) {
        stop()
        paint()
        toggle.focus({ preventScroll: true })
      }
    }
    toggle.onclick = () => setActive(!active)
    exit.onclick = () => setActive(false)
    start.onclick = () => {
      if (running) stop()
      else {
        if (left === 0) left = total
        deadline = Date.now() + left * 1000
        running = true
        timer = setInterval(tick, 1000)
      }
      paint()
    }
    reset.onclick = () => {
      stop()
      total = Number(minutes.value)
      left = total
      paint()
    }
    minutes.onchange = () => {
      total = Number(minutes.value)
      left = total
      paint()
    }
    size.onclick = () => {
      large = !large
      try {
        localStorage.setItem(key, large ? '1' : '0')
      } catch {}
      paintSize()
    }
    document.addEventListener('keydown', (event) => {
      if (active && event.key === 'Escape') setActive(false)
    }, {signal})
    signal.addEventListener('abort', () => clearInterval(timer))
    paintSize()
    paint()
  }
  const attach = () => {
    const place = host()
    if (place) mount(place)
    return mounted
  }
  if (!attach()) {
    const observer = new MutationObserver(() => {
      const place = host()
      if (place) {
        observer.disconnect()
        mount(place)
      }
    })
    signal.addEventListener('abort', () => observer.disconnect())
    observer.observe(document.documentElement, { childList: true, subtree: true })
  }
})
