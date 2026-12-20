// Original, deterministic laboratory models. The diagrams use only bounded
// integer geometry from the controls, with equivalent feedback in plain text.
function fieldLabModel(topic) {
  const ink = '#d8dddf'
  const faint = '#a0abb2'
  const panel = '#262e34'
  const teal = '#81c9bf'
  const amber = '#e7bd78'
  const rose = '#de9696'

  function control(id, label, min, max, step, initial, unit = '') {
    return { id, label, min, max, step, initial, unit }
  }

  function calculate(controls, supplied) {
    const values = {}
    let valid = true
    for (const { id, min, max, step, initial } of controls) {
      const raw = supplied?.[id] ?? initial
      const n = Number.isFinite(raw) ? min + Math.round((raw - min) / step) * step : initial
      values[id] = Math.min(max, Math.max(min, n))
      if (raw !== values[id]) valid = false
    }
    return { values, valid }
  }

  function canvas(body) {
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 260" aria-hidden="true" font-family="system-ui,sans-serif" font-size="12" fill="${ink}">${body}</svg>`
  }

  function text(x, y, value, extra = '') {
    return `<text x="${x}" y="${y}" ${extra}>${value}</text>`
  }

  function model(title, brief, question, controls, solve, extensionQuestion, extensionSolve, initial) {
    const run = (calculateResult, values) => {
      const state = calculate(controls, values)
      const result = calculateResult(state.values)
      return { ...result, solved: state.valid && result.solved }
    }
    return {
      title, brief, question, controls,
      run: values => run(solve, values),
      extension: {
        question: extensionQuestion,
        run: values => run(extensionSolve, values),
        initial,
      },
    }
  }

  if (topic === 'Math') {
    const controls = [
      control('rate', 'Pump flow', 1, 12, 1, 3, 'L/min'),
      control('minutes', 'Pump time', 1, 8, 1, 4, 'min'),
    ]
    function tank({ rate, minutes }, target) {
      const pumped = rate * minutes
      const total = 36 + pumped
      const stored = Math.min(100, total)
      const spill = Math.max(0, total - 100)
      const y = n => 216 - Math.round(n * 1.64)
      const waterY = y(stored)
      const targetY = y(target)
      const ticks = [0, 25, 50, 75, 100].map(n =>
        `<path d="M282 ${y(n)}h10" stroke="${faint}"/>` + text(300, y(n) + 4, n + ' L', 'fill="' + faint + '"')).join('')
      const stripes = [8, 24, 40, 56, 72, 88].filter(n => y(n) > waterY + 5 && n < stored)
        .map(n => `<path d="M132 ${y(n)}h140" stroke="${teal}" opacity=".16"/>`).join('')
      const diagram = canvas(`
        <path d="M41 85h47v-28h54" stroke="${faint}" stroke-width="18" fill="none" stroke-linejoin="round"/>
        <path d="M41 85h47v-28h54" stroke="${panel}" stroke-width="11" fill="none" stroke-linejoin="round"/>
        <path d="M50 85h39V57h48" stroke="${teal}" stroke-width="3" fill="none" stroke-dasharray="7 6"/>
        <path d="M128 53l12 4-12 4" fill="none" stroke="${teal}" stroke-width="2"/>
        <circle cx="43" cy="85" r="23" fill="${panel}" stroke="${faint}" stroke-width="2"/>
        <path d="M43 66v38M24 85h38M30 72l26 26m-26 0 26-26" stroke="${faint}" opacity=".75"/>
        <circle cx="43" cy="85" r="7" fill="${teal}"/>
        ${text(43, 122, 'PUMP', 'text-anchor="middle" fill="' + faint + '" font-size="10" letter-spacing="1"')}
        ${text(43, 139, rate + ' L/min', 'text-anchor="middle" fill="' + teal + '" font-weight="600"')}
        <rect x="124" y="44" width="154" height="178" rx="12" fill="${panel}" stroke="${faint}" stroke-width="2"/>
        <rect x="132" y="${waterY}" width="138" height="${216 - waterY}" rx="3" fill="${teal}" opacity=".24"/>
        <path d="M132 ${waterY}h138" stroke="${teal}" stroke-width="3"/>
        ${stripes}
        <path d="M112 ${targetY}h170" stroke="${amber}" stroke-width="2" stroke-dasharray="5 4"/>
        ${text(112, targetY - 7, 'TARGET ' + target + ' L', 'fill="' + amber + '" font-size="10"')}
        <path d="M132 ${y(36)}h138" stroke="${faint}" stroke-dasharray="2 4"/>
        ${text(137, y(36) + 13, 'START 36 L', 'fill="' + ink + '" opacity=".7" font-size="10"')}
        ${ticks}
        ${text(203, 32, stored + ' L', 'text-anchor="middle" font-size="20" font-weight="650" fill="' + teal + '"')}
        ${text(203, 243, rate + ' L/min × ' + minutes + ' min = ' + pumped + ' L added', 'text-anchor="middle" font-size="11"')}
        ${spill ? `<path d="M268 49q25 1 22 28" fill="none" stroke="${rose}" stroke-width="3" stroke-dasharray="4 4"/>${text(320, 35, spill + ' L spilled', 'fill="' + rose + '"')}` : ''}
      `)
      const gap = target - stored
      return {
        svg: diagram,
        metric: spill ? `${stored} L stored · ${spill} L overflow` : `${stored} of ${target} L`,
        explanation: `The tank started with 36 L. Pumping at ${rate} L/min for ${minutes} minutes adds ${pumped} L. ${spill ? `The 100 L capacity is exceeded by ${spill} L.` : `The final level is ${stored} L.`}`,
        tip: spill ? 'Decrease the flow or time to avoid spilling water.' :
          gap > 0 ? 'Increase the amount pumped by adjusting flow or time.' :
          gap < 0 ? 'Less water is needed. Decrease flow or pumping time.' : 'The target is exact. Flow multiplied by time gives the volume added.',
        solved: total === target,
      }
    }
    return model('Fill the water tank', 'A community garden tank starts with 36 litres. The pump has a steady, adjustable flow.',
      'Bring the tank to exactly 72 litres without spilling.', controls, values => tank(values, 72),
      'The garden needs a little more water. Bring the same starting tank to exactly 90 litres.',
      values => tank(values, 90), { rate: 3, minutes: 4 })
  }

  if (topic === 'AI') {
    const controls = [control('threshold', 'Alert threshold', 30, 90, 5, 80, '%')]
    // Ten observations with fixed ground truth. The score is a detector score,
    // not a measured probability of an individual storm.
    const observations = [
      [15, false], [55, true], [35, false], [84, true], [60, false],
      [20, false], [70, true], [45, false], [95, true], [65, false],
    ]
    function detector({ threshold }, strict) {
      let caught = 0
      let missed = 0
      let falseAlerts = 0
      const y = score => 210 - Math.round(score * 1.57)
      const marks = observations.map(([score, storm], index) => {
        const x = 42 + index * 36
        const predicted = score >= threshold
        const wrong = storm !== predicted
        if (storm && predicted) caught++
        if (storm && !predicted) missed++
        if (!storm && predicted) falseAlerts++
        const color = wrong ? rose : predicted ? teal : faint
        const symbol = storm
          ? `<path d="M${x - 3} ${y(score) - 8}l8 0-4 7h5l-10 13 3-9h-5z" fill="${amber}" stroke="${panel}"/>`
          : `<circle cx="${x}" cy="${y(score)}" r="5" fill="${panel}" stroke="${ink}"/>`
        return `<path d="M${x} 211V${y(score)}" stroke="${color}" stroke-width="7" opacity=".4" stroke-linecap="round"/>
          <circle cx="${x}" cy="${y(score)}" r="12" fill="${panel}" stroke="${color}" stroke-width="1.5"/>
          ${symbol}
          ${text(x, 230, score, 'text-anchor="middle" font-size="10" fill="' + faint + '"')}
          ${wrong ? text(x, 246, storm ? 'MISS' : 'FALSE', 'text-anchor="middle" font-size="8" fill="' + rose + '" font-weight="600"') : ''}`
      }).join('')
      const guide = [0, 25, 50, 75, 100].map(n =>
        `<path d="M23 ${y(n)}H390" stroke="${faint}" opacity=".2"/>` + text(15, y(n) + 3, n, 'text-anchor="end" font-size="9" fill="' + faint + '"')).join('')
      const solved = strict ? missed <= 1 && falseAlerts === 0 : missed === 0 && falseAlerts <= 2
      return {
        svg: canvas(`
          <path d="M37 23c-10-16 10-23 17-10 9-9 21 3 18 10 9 5 2 15-8 15H39c-12 0-14-12-2-15z" fill="${panel}" stroke="${faint}"/>
          <path d="M53 22h7l-4 6h6l-10 11 2-8h-5z" fill="${amber}"/>
          ${text(78, 31, 'Observed storm', 'fill="' + ink + '"')}
          <circle cx="216" cy="26" r="5" fill="${panel}" stroke="${ink}"/>
          ${text(229, 31, 'Clear', '')}
          <path d="M300 26h18" stroke="${rose}" stroke-width="5" opacity=".7"/>
          ${text(324, 31, 'Error', '')}
          ${guide}
          <rect x="23" y="${y(100)}" width="367" height="${Math.max(0, y(threshold) - y(100))}" fill="${teal}" opacity=".06"/>
          ${marks}
          <path d="M23 ${y(threshold)}H391" stroke="${teal}" stroke-width="2" stroke-dasharray="4 3"/>
          ${text(390, y(threshold) - 7, threshold + '% ALERT', 'text-anchor="end" fill="' + teal + '" font-weight="650" font-size="10"')}
        `),
        metric: `${caught}/4 storms detected · ${falseAlerts} false alerts · ${missed} missed`,
        explanation: `The detector raises an alert when a score is at least ${threshold}%. On these 10 observed cases, ${caught} of 4 storms are detected; ${missed} storms are missed and ${falseAlerts} clear cases trigger false alerts.`,
        tip: solved ? 'The detector meets both limits in this sample.' :
          (missed > (strict ? 1 : 0) ? 'Lowering the threshold catches more storms, but can add false alerts.' :
          'Raising the threshold reduces false alerts, but can miss storms.'),
        solved,
      }
    }
    return model('Tune a storm detector', 'A weather station recorded ten cases. Its detector gives each one a score, and raises an alert at or above your threshold.',
      'Detect all four observed storms with at most two false alerts.', controls, values => detector(values, false),
      'The town can tolerate at most one missed storm, but wants no false alerts.',
      values => detector(values, true), { threshold: 50 })
  }

  if (topic === 'Coding') {
    const controls = [
      control('turn', 'Turn after each move', 30, 150, 15, 90, '°'),
      control('repeat', 'Repeat the move', 3, 12, 1, 4, 'moves'),
    ]
    function turtle({ turn, repeat }, sides) {
      const points = [[0, 0]]
      let x = 0
      let y = 0
      let heading = 0
      for (let index = 0; index < repeat; index++) {
        const radians = heading * Math.PI / 180
        x += Math.cos(radians) * 42
        y += Math.sin(radians) * 42
        points.push([x, y])
        heading += turn
      }
      const xs = points.map(p => p[0]), ys = points.map(p => p[1])
      const lowX = Math.min(...xs), highX = Math.max(...xs)
      const lowY = Math.min(...ys), highY = Math.max(...ys)
      const scale = Math.min(3, 290 / Math.max(42, highX - lowX), 160 / Math.max(42, highY - lowY))
      const plotted = points.map(([px, py]) => [
        Math.round(210 + (px - (lowX + highX) / 2) * scale),
        Math.round(127 + (py - (lowY + highY) / 2) * scale),
      ])
      const [startX, startY] = plotted[0]
      const [endX, endY] = plotted.at(-1)
      const closes = Math.hypot(x, y) < 0.001
      const cornerMarks = plotted.slice(0, -1).map(([px, py]) =>
        `<circle cx="${px}" cy="${py}" r="3" fill="${amber}"/>`).join('')
      const grid = Array.from({ length: 19 }, (_, i) => `<path d="M${30 + i * 20} 39v176" opacity=".18"/>`).join('') +
        Array.from({ length: 9 }, (_, i) => `<path d="M30 ${39 + i * 20}h360" opacity=".18"/>`).join('')
      const solved = repeat === sides && turn * repeat === 360 && closes
      return {
        svg: canvas(`
          <rect x="28" y="37" width="364" height="180" rx="7" fill="${panel}" stroke="${faint}" opacity=".7"/>
          <g stroke="${faint}">${grid}</g>
          <path d="M${plotted.map(p => p.join(' ')).join('L')}" fill="none" stroke="${teal}" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>
          ${cornerMarks}
          <circle cx="${startX}" cy="${startY}" r="8" fill="none" stroke="${amber}" stroke-dasharray="2 3"/>
          <g transform="translate(${endX} ${endY}) rotate(${heading % 360})">
            <path d="M-10-6q-5 6 0 12h10l8-6-8-6z" fill="${panel}" stroke="${teal}" stroke-width="1.5"/>
            <path d="M-9-8l4 5m-4 11 4-5" stroke="${teal}" stroke-width="2" stroke-linecap="round"/>
            <circle cx="6" cy="0" r="4" fill="${teal}"/>
          </g>
          ${text(28, 25, 'FORWARD 1 STEP', 'font-size="11" fill="' + faint + '" letter-spacing="1"')}
          ${text(392, 25, 'TURN ' + turn + '°', 'text-anchor="end" fill="' + amber + '" font-weight="650"')}
          ${text(28, 241, '◌ Start', 'fill="' + amber + '"')}
          ${text(210, 241, repeat + ' moves · ' + (turn * repeat) + '° of turns', 'text-anchor="middle"')}
          ${text(392, 241, closes ? 'CLOSED' : 'OPEN', 'text-anchor="end" fill="' + (closes ? teal : rose) + '" font-size="10" font-weight="600"')}
        `),
        metric: `${repeat} moves · ${turn * repeat}° of total turning · ${closes ? 'closed' : 'open'} path`,
        explanation: `The turtle moved forward one equal step and turned ${turn}° each time, repeating ${repeat} times. ${closes ? 'It returned to its starting point.' : 'It ended away from its starting point.'} ${solved ? 'The path has the requested number of equal sides.' : 'The selected repeat count and turn have not yet made the requested regular shape.'}`,
        tip: solved ? 'One full turn is distributed equally over the sides of this shape.' :
          repeat !== sides ? 'Choose one move for each side of the shape.' :
          'A closed regular shape distributes one full turn over its repeated corners.',
        solved,
      }
    }
    return model('Program a drawing turtle', 'Each instruction moves the turtle one equal step forward, then turns it. Change the repeated instructions and watch the trail.',
      'Draw a closed triangle using exactly three moves.', controls, values => turtle(values, 3),
      'Change the program to draw a regular, closed six-sided shape in exactly six moves.',
      values => turtle(values, 6), { turn: 120, repeat: 3 })
  }

  if (topic === 'Logic') {
    const controls = [control('probe', 'Probe number', 1, 31, 1, 7)]
    function search({ probe }, low, high) {
      const secret = 23
      const inside = probe >= low && probe <= high
      const left = inside ? probe - low : high - low + 1
      const right = inside ? high - probe : high - low + 1
      const worst = Math.max(left, right)
      const goal = Math.floor((high - low) / 2)
      const comparison = !inside ? 'Outside the search interval' : probe < secret ? 'The target is higher' :
        probe > secret ? 'The target is lower' : 'The probe found the target'
      const tiles = Array.from({ length: 31 }, (_, index) => {
        const n = index + 1
        const x = 20 + (index % 8) * 48
        const y = 45 + Math.floor(index / 8) * 44
        const active = n >= low && n <= high
        const remaining = active && (!inside || (probe < secret ? n > probe : probe > secret ? n < probe : n === probe))
        const chosen = inside && n === probe
        const color = chosen ? amber : remaining ? teal : faint
        return `<rect x="${x}" y="${y}" width="40" height="34" rx="5" fill="${chosen ? amber : panel}" fill-opacity="${chosen ? '.24' : remaining ? '.8' : '.4'}" stroke="${color}" stroke-width="${chosen ? 2 : 1}" opacity="${active ? 1 : .32}"/>
          ${text(x + 20, y + 22, n, 'text-anchor="middle" font-size="13" fill="' + color + '" opacity="' + (active ? 1 : .5) + '"' + (chosen ? ' font-weight="700"' : ''))}`
      }).join('')
      const solved = inside && worst === goal
      return {
        svg: canvas(`
          ${text(20, 27, 'SEARCH RANGE ' + low + '–' + high, 'font-size="11" fill="' + ink + '" font-weight="600" letter-spacing=".7"')}
          ${text(400, 27, 'WORST CASE ' + worst, 'text-anchor="end" fill="' + amber + '" font-weight="700"')}
          ${tiles}
          <rect x="20" y="233" width="12" height="12" rx="2" stroke="${amber}" fill="none"/>
          ${text(38, 243, 'Probe', 'font-size="10"')}
          <rect x="106" y="233" width="12" height="12" rx="2" stroke="${teal}" fill="none"/>
          ${text(124, 243, 'Still possible', 'font-size="10"')}
          <rect x="225" y="233" width="12" height="12" rx="2" stroke="${faint}" opacity=".6" fill="none"/>
          ${text(243, 243, 'Ruled out', 'font-size="10"')}
        `),
        metric: inside ? `${comparison} · at most ${worst} candidates could remain` : comparison,
        explanation: inside
          ? `Probing ${probe} leaves ${left} possible numbers below it and ${right} above it. ${comparison} for this example. Before you know the comparison, the larger group of ${worst} is the worst case.`
          : `The current range is ${low} to ${high}. Choose a number inside that interval before comparing.`,
        tip: solved ? 'Both sides are balanced. This guarantees the smallest possible worst case.' :
          'Look for a probe that leaves the two sides as close in size as possible.',
        solved,
      }
    }
    return model('Split a search range', 'A hidden number lies within a sorted range. Each probe tells you higher, lower, or exact.',
      'Choose a first probe that guarantees at most 15 possible numbers remain.', controls, values => search(values, 1, 31),
      'The first example tells you to look in 17–31. Choose the next probe that guarantees at most seven numbers remain.',
      values => search(values, 17, 31), { probe: 17 })
  }

  return null
}
