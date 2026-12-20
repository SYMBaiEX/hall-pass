// Each host owns a small, in-memory state object per topic. The lab uses only
// the deterministic model, and does not read or write learner records.
function createFieldLab({ topic, state, back, actions, announce }) {
  const model = fieldLabModel(topic)
  const slug = topic.toLowerCase()
  const initialValues = (goal) => Object.fromEntries(
    model.controls.map(control => [
      control.id,
      goal === 1 ? model.extension.initial[control.id] : control.initial,
    ]),
  )
  const freshRound = (goal) => ({ values: initialValues(goal), hint: false })
  if (!state.rounds) state.rounds = [freshRound(0), freshRound(1)]
  if (state.goal !== 1) state.goal = 0

  function el(tag, css, text) {
    const node = document.createElement(tag)
    if (css) node.className = css
    if (text != null) node.textContent = text
    return node
  }
  function button(label, css, act) {
    const node = el('button', css, label)
    node.type = 'button'
    node.onclick = act
    return node
  }
  function format(value, unit) {
    return unit ? value + (unit === '°' || unit === '%' ? '' : ' ') + unit : String(value)
  }

  const panel = el('section', 'field-lab')
  panel.dataset.topic = topic
  panel.setAttribute('aria-labelledby', 'lab-title-' + slug)
  const heading = el('div', 'lab-heading')
  const title = el('h2', 'lab-title', model.title)
  title.id = 'lab-title-' + slug
  heading.append(
    button('Back to example', 'lab-back btn', back),
    title,
    el('p', 'lab-brief', model.brief),
  )
  const goal = el('div', 'lab-goal')
  const roundLabel = el('small', 'lab-round-label')
  const question = el('p', 'lab-question')
  question.id = 'lab-question-' + slug
  goal.append(roundLabel, question)

  const body = el('div', 'lab-body')
  const visual = el('div', 'lab-visual')
  const illustration = el('div', 'lab-illustration')
  illustration.setAttribute('aria-hidden', 'true')
  const metric = el('p', 'lab-metric')
  const explanation = el('p', 'lab-explanation')
  visual.append(illustration, metric, explanation)
  const controls = el('div', 'lab-controls')
  controls.setAttribute('role', 'group')
  controls.setAttribute('aria-labelledby', question.id)
  body.append(visual, controls)

  const feedback = el('div', 'lab-feedback')
  const resultText = el('p', 'lab-result')
  const hintText = el('p', 'lab-hint')
  hintText.id = 'lab-hint-' + slug
  feedback.append(resultText, hintText)

  const footer = el('div', 'lab-actions')
  const roundActions = el('div', 'lab-round-actions')
  const pathActions = actions
  pathActions.classList.add('lab-path-actions')
  footer.append(roundActions, pathActions)

  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  let result
  let committedResult
  const fields = new Map()
  const round = () => state.rounds[state.goal]
  const experiment = () => state.goal === 1 ? model.extension : model
  const hint = button('Hint', 'lab-hint-toggle btn', () => {
    round().hint = !round().hint
    updateHint()
    if (round().hint) announce(result.tip)
  })
  hint.setAttribute('aria-controls', hintText.id)
  const reset = button('Reset experiment', 'lab-reset btn', () => {
    state.rounds[state.goal] = freshRound(state.goal)
    syncControls()
    updateResult(true)
  })
  const next = button('Try next challenge', 'lab-next btn-primary', () => switchGoal(1))
  const first = button('Back to first challenge', 'lab-first btn', () => switchGoal(0))
  roundActions.append(hint, reset, next, first)

  function updateHint() {
    const visible = round().hint
    hintText.hidden = !visible
    hint.setAttribute('aria-expanded', String(visible))
    hint.textContent = visible ? 'Hide hint' : 'Hint'
    hintText.textContent = result.tip
  }

  function animateResult() {
    if (reduced.matches || document.body.classList.contains('still')) return
    illustration.animate([{ opacity: 0.72 }, { opacity: 1 }], {
      duration: 200,
      easing: 'ease-out',
    })
  }

  function updateResult(commit = false) {
    const previous = result
    result = experiment().run(round().values)
    // This markup is generated exclusively by fieldLabModel from bounded numbers.
    illustration.innerHTML = result.svg
    metric.textContent = result.metric
    explanation.textContent = result.explanation
    resultText.textContent = result.solved
      ? state.goal === 1 ? 'Both challenges complete!' : 'Goal reached! Try a new challenge.'
      : 'Keep experimenting. You can change the controls and try again.'
    resultText.classList.toggle('is-solved', result.solved)
    panel.classList.toggle('is-solved', result.solved)
    next.hidden = state.goal === 1 || !result.solved
    first.hidden = state.goal === 0
    pathActions.hidden = !result.solved
    updateHint()
    if (previous && !previous.solved && result.solved) animateResult()
    if (commit) {
      const message = result.metric + '. ' + result.explanation +
        (result.solved ? ' ' + resultText.textContent : '')
      if (message !== committedResult) announce(message)
      committedResult = message
    }
  }

  function syncControl(control) {
    const field = fields.get(control.id)
    const input = field.input
    const value = round().values[control.id]
    input.value = value
    const valueText = format(value, control.unit)
    field.output.value = valueText
    input.setAttribute('aria-valuetext', valueText)
    const atMinimum = value <= control.min
    const atMaximum = value >= control.max
    if ((atMinimum && document.activeElement === field.down) ||
        (atMaximum && document.activeElement === field.up)) {
      input.focus({ preventScroll: true })
    }
    field.down.disabled = atMinimum
    field.up.disabled = atMaximum
  }
  function syncControls() {
    for (const control of model.controls) syncControl(control)
  }

  function switchGoal(goal) {
    state.goal = goal
    result = undefined
    committedResult = undefined
    showGoal()
    question.tabIndex = -1
    question.focus({ preventScroll: true })
    announce(question.textContent + ' ' + result.metric + '. ' + result.explanation)
    animateResult()
  }

  for (const control of model.controls) {
    const wrapper = el('div', 'lab-control')
    const controlHead = el('div', 'lab-control-head')
    const input = el('input', 'lab-range')
    input.type = 'range'
    input.id = 'lab-' + slug + '-' + control.id
    input.min = control.min
    input.max = control.max
    input.step = control.step
    const label = el('label', 'lab-control-label', control.label)
    label.htmlFor = input.id
    const output = el('output', 'lab-value')
    output.htmlFor = input.id
    output.setAttribute('aria-live', 'off')
    controlHead.append(label, output)

    function apply(commit) {
      round().values[control.id] = input.valueAsNumber
      syncControl(control)
      updateResult(commit)
    }
    input.oninput = () => apply()
    input.onchange = () => apply(true)

    const step = (direction) => {
      input.stepUp(direction)
      apply(true)
    }
    const down = button('−', 'lab-step', () => step(-1))
    down.setAttribute('aria-label', 'Decrease ' + control.label)
    const up = button('+', 'lab-step', () => step(1))
    up.setAttribute('aria-label', 'Increase ' + control.label)
    const stepper = el('div', 'lab-stepper')
    stepper.append(down, input, up)
    wrapper.append(controlHead, stepper)
    controls.append(wrapper)
    fields.set(control.id, { input, output, down, up })
  }

  function showGoal() {
    roundLabel.textContent = state.goal === 1 ? 'Challenge 2 of 2' : 'Challenge 1 of 2'
    question.textContent = experiment().question
    syncControls()
    updateResult()
  }

  panel.append(heading, goal, body, feedback, footer)
  showGoal()
  return panel
}
