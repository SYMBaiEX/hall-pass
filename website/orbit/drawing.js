window.PublicSite.register('/orbit/drawing.js', (signal) => {
  // Model just the displayed turtle loop. Both inputs are bounded whole numbers.
  const demo = document.querySelector('#demo')
  if (!demo) return
  const form = demo.querySelector('#console')
  const count = demo.querySelector('#count')
  const turn = demo.querySelector('#turn')
  const feedback = demo.querySelector('#feedback')
  const next = demo.querySelector('#continue')
  const pattern = demo.querySelector('#guide-pattern')
  const home = document.body.classList.contains('home')
  const sample = location.pathname === '/sample-lesson'
  const challenge = demo.querySelector('#drawing-challenge')
  const challengePrompt = demo.querySelector('#drawing-challenge-prompt')
  const challengeStart = demo.querySelector('#drawing-challenge-start')
  const course = demo.querySelector('#drawing-course')
  let guidedChallenge = false
  let previousPattern
  let challengeCount = 45
  // A shared exercise must set both inputs together. Keep the HTML defaults for Reset.
  if (sample) {
    const params = new URLSearchParams(location.search)
    function readNumber(name, input) {
      const values = params.getAll(name)
      if (values.length !== 1 || !/^\d+$/.test(values[0])) return
      const value = Number(values[0])
      if (value >= Number(input.min) && value <= Number(input.max)) return value
    }
    const circles = readNumber('circles', count)
    const angle = readNumber('angle', turn)
    if (circles !== undefined && angle !== undefined) {
      count.value = circles
      turn.value = angle
    }
  }
  pattern.onclick = () => {
    if (next.hidden || !home) return
    document.dispatchEvent(new CustomEvent('guide-pattern', { detail: count.valueAsNumber }))
  }
  const hint = form.querySelector('[aria-controls="drawing-hint"]')
  const curves = demo.querySelector('.drawing-curves')
  const plot = curves.ownerSVGElement
  const track = demo.querySelector('.turn-track')
  const needle = demo.querySelector('.turn-needle')
  const pen = demo.querySelector('.drawing-pen')
  const label = demo.querySelector('figcaption span')
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  const stationary = () => reduced.matches || document.body.classList.contains('still')
  let frame
  let untouched = true

  const { reply } = window.PublicSite
  hint.onclick = () => {
    const text = demo.querySelector('#drawing-hint')
    text.hidden = !text.hidden
    hint.setAttribute('aria-expanded', String(!text.hidden))
    if (!text.hidden) reply(text.textContent, 1)
    else window.hpSpeech?.stop()
  }

  const steppers = [count, turn].map((input) => {
    const down = input.previousElementSibling
    const up = input.nextElementSibling
    function step(direction) {
      if (!input.validity.valid) input.value = input.defaultValue
      input.stepUp(direction)
      // Move focus before the button at this limit becomes disabled.
      const button = direction < 0 ? down : up
      const limit = direction < 0 ? input.min : input.max
      if (input.value === limit && button.matches(':focus-visible')) input.focus()
      input.dispatchEvent(new Event('input', { bubbles: true }))
    }
    down.onclick = () => step(-1)
    up.onclick = () => step(1)
    return () => {
      down.disabled = input.value === input.min
      up.disabled = input.value === input.max
    }
  })

  function updateChallenge(complete = false) {
    if (!sample) return
    challenge.hidden = !guidedChallenge && !complete
    course.hidden = !guidedChallenge || !complete
    if (!guidedChallenge) challengeCount = count.valueAsNumber === 45 ? 12 : 45
    const wrongCount = guidedChallenge && count.valueAsNumber !== challengeCount
    const prompt = guidedChallenge
      ? wrongCount
        ? 'For this puzzle, set the number of circles back to ' + challengeCount + '.'
        : complete
          ? 'You used the same rule with a different number of petals. Keep experimenting, or take it into Python.'
          : 'Fit ' + challengeCount + ' circles into one full turn. Change the turn angle to reach 360°.'
      : 'You closed the gap! Can you use the same rule to fit ' + challengeCount + ' circles into one turn?'
    if (challengePrompt.textContent !== prompt) challengePrompt.textContent = prompt
    challengeStart.textContent = guidedChallenge ? 'Return to first flower' : 'Try ' + challengeCount + ' circles'
  }

  function draw(animate = false) {
    for (const update of steppers) update()
    cancelAnimationFrame(frame)
    pen.style.display = 'none'
    next.hidden = pattern.hidden = true
    if (!count.validity.valid || !turn.validity.valid) {
      feedback.value = 'Use 4 to 72 circles and a turn of 1° to 90°, in whole numbers.'
      curves.replaceChildren()
      needle.style.display = 'none'
      track.setAttribute('stroke-dasharray', '0 360')
      label.textContent = '—'
      updateChallenge()
      return
    }
    const n = count.valueAsNumber
    const angle = turn.valueAsNumber
    const total = n * angle
    label.textContent = total + '°'
    needle.style.display = ''
    needle.setAttribute('transform', 'rotate(' + -total + ')')
    track.setAttribute('stroke-dasharray', Math.min(360, total) + ' 360')
    const delta = total - 360
    feedback.value =
      delta === 0
        ? n + ' × ' + angle + '° = 360°. One complete turn!'
        : delta < 0
          ? n + ' turns of ' + angle + '° leave a ' + -delta + '° gap.'
          : 'You went ' + delta + '° past a full turn. Try a smaller number.'
    const wrongCount = guidedChallenge && n !== challengeCount
    if (wrongCount) {
      feedback.value = n + ' × ' + angle + '° = ' + total + '°. This puzzle needs ' + challengeCount + ' circles.'
    }
    const complete = delta === 0 && !wrongCount
    next.hidden = !complete || guidedChallenge
    pattern.hidden = !home || next.hidden
    updateChallenge(complete)

    // Turtle starts heading right, sweeps counterclockwise, then turns in place.
    curves.replaceChildren()
    const paths = Array.from({ length: n }, (_, i) => {
      const path = document.createElementNS(curves.namespaceURI, 'path')
      path.setAttribute('d', 'M0 0 A100 100 0 1 0 0 -200 A100 100 0 1 0 0 0')
      path.setAttribute('transform', 'rotate(' + -i * angle + ')')
      curves.append(path)
      return path
    })
    if (!animate || stationary()) return
    pen.style.display = ''
    const circumference = 200 * Math.PI
    for (const path of paths) {
      path.setAttribute('stroke-dasharray', circumference)
      path.setAttribute('stroke-dashoffset', circumference)
    }
    const start = performance.now()
    const duration = Math.min(2400, 700 + n * 42)
    let current = 0
    function trace(now) {
      const progress = stationary() ? n : Math.min(1, Math.max(0, (now - start) / duration)) * n
      while (current < Math.floor(progress)) {
        paths[current++].removeAttribute('stroke-dasharray')
      }
      if (current === n) {
        pen.style.display = 'none'
        return
      }
      const sweep = progress - current
      paths[current].setAttribute('stroke-dashoffset', (1 - sweep) * circumference)
      const theta = sweep * Math.PI * 2
      pen.setAttribute(
        'transform',
        'rotate(' +
          -current * angle +
          ') translate(' +
          100 * Math.sin(theta) +
          ' ' +
          100 * (Math.cos(theta) - 1) +
          ')',
      )
      frame = requestAnimationFrame(trace)
    }
    frame = requestAnimationFrame(trace)
  }

  // Scrub the same angle input horizontally. Keep vertical swipes for scrolling the page.
  let drag
  plot.onpointerdown = (event) => {
    if (!event.isPrimary || event.button !== 0) return
    drag = { id: event.pointerId, x: event.clientX, angle: turn.validity.valid ? turn.valueAsNumber : 12 }
    plot.setPointerCapture(event.pointerId)
  }
  plot.onpointermove = (event) => {
    if (event.pointerId !== drag?.id) return
    const steps = Math.round((event.clientX - drag.x) / 6)
    const angle = Math.min(90, Math.max(1, drag.angle + steps))
    if (angle === turn.valueAsNumber) return
    turn.value = angle
    turn.dispatchEvent(new Event('input', { bubbles: true }))
  }
  plot.onlostpointercapture = () => (drag = null)

  challengeStart.onclick = () => {
    untouched = false
    guidedChallenge = !guidedChallenge
    if (guidedChallenge) {
      previousPattern = [count.value, turn.value]
      count.value = challengeCount
      turn.value = challengeCount === 45 ? 7 : 25
    } else {
      count.value = previousPattern[0]
      turn.value = previousPattern[1]
    }
    draw()
    turn.focus()
    reply(challengePrompt.textContent, 1)
  }

  form.oninput = () => {
    untouched = false
    draw()
  }
  form.onsubmit = (event) => {
    event.preventDefault()
    untouched = false
    draw(true)
    reply(feedback.value, next.hidden && course.hidden ? 1 : 3)
  }
  form.onreset = () => {
    window.hpSpeech?.stop()
    guidedChallenge = false
    untouched = false
    if (hint.getAttribute('aria-expanded') === 'true') hint.click()
    // Native reset restores the inputs after this event's microtasks have run.
    setTimeout(() => draw(), 0)
  }
  draw()
  const reveal = new IntersectionObserver(
    ([entry]) => {
      if (!entry.isIntersecting) return
      reveal.disconnect()
      if (untouched) draw(true)
    },
    { threshold: 0.4 },
  )
  reveal.observe(plot)
  signal.addEventListener('abort', () => {
    reveal.disconnect()
    cancelAnimationFrame(frame)
  })
})
