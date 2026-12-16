import { execute } from './execution.js'

const ranges = {
  line: [
    ['Weight', -5, 5, 1, 0],
    ['Bias', -5, 5, 1, 0],
  ],
  rate: [['Learning rate', 0, 1, 0.1, 0]],
  votes: [
    ['First round (%)', 0, 100, 5, 50],
    ['Second round (%)', 0, 100, 5, 50],
  ],
  pods: [['Desired replicas', 1, 8, 1, 1]],
}
const tiles = {
  utxo: ['3', '5', '8', '11'],
  locks: ['A', 'B', 'C'],
  tlv: '07 00 03 00 aa bb cc 08 00 01 00 ff'.split(' '),
  circuit: ['H', 'X', 'Z'],
  pair: ['H0', 'X0', 'Z0', 'H1', 'X1', 'Z1', 'CX'],
}
const initial = { hash: 'Hall Pass', sig: 'Pay 6', mine: '0' }

function buildLab(container, kind, field, update) {
  const group = document.createElement('div')
  group.className = 'tools'
  container.append(group)
  const button = (text, click) => {
    const b = document.createElement('button')
    b.textContent = text
    b.onclick = () => {
      click()
      update()
    }
    group.append(b)
    return b
  }
  if (ranges[kind]) {
    const values = field.value.split(',')
    const inputs = ranges[kind].map(([name, min, max, step, start], i) => {
      const label = document.createElement('label')
      const range = document.createElement('input')
      const value = document.createElement('strong')
      Object.assign(range, { type: 'range', min, max, step, value: values[i] || start })
      value.textContent = range.value
      label.append(name + ' ', range, value)
      container.append(label)
      range.oninput = () => {
        value.textContent = range.value
        field.value = inputs.map((x) => x.value).join(',')
        update()
      }
      return range
    })
    field.value = inputs.map((x) => x.value).join(',')
  } else if (kind === 'mine') {
    for (const n of [1, 10, 100])
      button('+' + n, () => (field.value = String(Math.min(4294967295, (Number(field.value) || 0) + n))))
  } else if (tiles[kind]) {
    const gates = kind === 'pair' || kind === 'circuit'
    const buttons = tiles[kind].map((tile, i) =>
      button(kind === 'tlv' ? i + ' · ' + tile : tile, () => {
        if (gates) {
          if (field.value.length < 177) field.value = (field.value + ' ' + tile).trim()
        } else if (kind === 'tlv') field.value = String(i)
        else {
          const selected = new Set(field.value.split('+').filter(Boolean))
          if (!selected.delete(tile)) selected.add(tile)
          field.value = [...selected].join('+')
        }
        highlight()
      }),
    )
    function highlight() {
      if (!gates)
        buttons.forEach((b, i) =>
          b.setAttribute(
            'aria-pressed',
            String(
              kind === 'tlv' ? field.value === String(i) : field.value.split('+').includes(tiles[kind][i]),
            ),
          ),
        )
    }
    highlight()
    if (gates) button('Undo', () => (field.value = field.value.split(' ').slice(0, -1).join(' ')))
  }
}

export function installPractice(storage, assess) {
  const dialog = document.querySelector('#activity')
  const get = (id) => dialog.querySelector('#' + id)
  const field = get('draft'),
    run = get('run'),
    submit = get('submit'),
    output = get('output'),
    review = get('review')
  function lessonMaterials({ materials = [], primer }) {
    const text = [primer, ...materials.map((m) => m.caption + '\n' + m.data)].filter(Boolean).join('\n\n')
    get('materials').querySelector('pre').textContent = text
    return text
  }
  window.hpPractice = async (json) => {
    const lesson = JSON.parse(json)
    const { exercise: e, id, title, revision } = lesson
    const kind = e.kind,
      code = ['py', 'js', 'ts', 'sql'].includes(kind),
      writing = kind === 'portfolio'
    const grade = (input, actual = '') => JSON.parse(assess(JSON.stringify(e), input, actual))
    const controller = new AbortController()
    const read = () => JSON.parse(localStorage.getItem(storage)) || {}
    let draft
    try {
      draft = read().drafts?.[id]
    } catch {}
    const starter = e.starter || initial[kind] || ''
    field.value = (draft?.revision === revision && draft.exerciseId === e.id ? draft.text : null) ?? starter
    field.hidden = !!(tiles[kind] || ranges[kind])
    field.rows = code || writing ? 12 : 1
    field.wrap = code ? 'off' : 'soft'
    const reset = get('reset')
    reset.hidden = !code
    reset.textContent = 'Reset code'
    reset.onclick = () => {
      if (reset.textContent === 'Reset code') {
        reset.textContent = 'Confirm reset'
        return
      }
      field.value = starter
      update()
      field.focus()
    }
    field.spellcheck = writing
    get('language').textContent = grade('').label
    get('activity-name').textContent = title
    get('prompt').textContent = e.task
    get('hint').textContent = e.hint
    dialog.querySelectorAll('details').forEach((el) => (el.open = false))
    get('materials').hidden = !lessonMaterials(lesson)
    get('fixtures').hidden = !code
    get('fixtures').querySelector('pre').textContent = [
      ...Object.entries(e.files || {}).map(([k, v]) => k + '\n' + v),
      e.tests,
    ].join('\n\n')
    get('saved').textContent = ''
    const model = get('model')
    model.hidden = true
    model.querySelector('pre').textContent = writing ? e.solution : ''
    get('controls').replaceChildren()
    review.replaceChildren()
    output.textContent = ''
    run.disabled = false
    run.textContent = code ? 'Run checks' : writing ? 'Check structure' : 'Check result'
    submit.hidden = true
    submit.textContent = writing ? 'Finish self-review' : 'Submit'
    let version = 0
    function preview() {
      let info = field.value + '\n' + grade(field.value).output
      if (kind === 'line') {
        const [weight, bias] = field.value.split(',').map(Number)
        for (const x of [0, 1, 2])
          info += '\nx = ' + x + '   Target ' + (2 * x + 1) + '   Prediction ' + (weight * x + bias)
      }
      output.textContent = info
    }
    function update() {
      version++
      reset.textContent = 'Reset code'
      submit.hidden = true
      model.hidden = true
      review.replaceChildren()
      output.textContent = ''
      if (!code && !writing) preview()
      try {
        const state = read()
        state.drafts ??= {}
        state.drafts[id] = {
          exerciseId: e.id,
          revision,
          text: field.value,
          savedAt: new Date().toISOString(),
        }
        localStorage.setItem(storage, JSON.stringify(state))
        get('saved').textContent = 'Draft saved on this device'
      } catch {
        get('saved').textContent = 'Draft unavailable after closing. Copy your work first.'
      }
    }
    buildLab(get('controls'), kind, field, update)
    if (!code && !writing) preview()
    field.oninput = update
    run.onclick = async () => {
      const input = field.value,
        attempt = version
      submit.hidden = true
      model.hidden = true
      review.replaceChildren()
      if (!input.trim() && kind !== 'pair' && kind !== 'circuit') {
        output.textContent = 'Enter a response first.'
        return
      }
      run.disabled = true
      output.textContent = code ? 'Running locally…' : 'Checking…'
      try {
        const actual = code ? await execute(e, input, controller.signal) : ''
        if (controller.signal.aborted || version !== attempt) return
        const result = grade(input, actual)
        output.textContent = (writing ? '' : result.pass ? 'Passed\n' : 'Try again\n') + result.output
        if (result.pass && writing) {
          model.hidden = false
          const boxes = e.options.map((criterion) => {
            const label = document.createElement('label'),
              box = document.createElement('input')
            box.type = 'checkbox'
            box.onchange = () => (submit.hidden = !boxes.every((b) => b.checked))
            label.append(box, ' ' + criterion)
            review.append(label)
            return box
          })
        } else submit.hidden = !result.pass
      } catch (err) {
        if (!controller.signal.aborted && version === attempt) output.textContent = err.message
      } finally {
        if (!controller.signal.aborted) run.disabled = false
      }
    }
    field.onkeydown = (event) => {
      if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
        event.preventDefault()
        run.click()
      }
    }
    return new Promise((resolve) => {
      function finish(accepted) {
        controller.abort()
        dialog.close()
        resolve(accepted)
      }
      dialog.oncancel = (event) => {
        event.preventDefault()
        finish(false)
      }
      submit.onclick = () => finish(!submit.hidden)
      get('close').onclick = () => finish(false)
      dialog.showModal()
      if (!field.hidden) field.focus({ preventScroll: true })
      dialog.scrollTop = 0
    })
  }
}
