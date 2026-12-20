// A preview keeps answers in memory for a single mount. Its host supplies only
// path actions, labels and announcements; it never accesses learner storage.
function createSubjectPreview({examples, describe, target, announce, headerBottom, selected}) {
  function el(tag, css, text) {
    const node = document.createElement(tag)
    if (css) node.className = css
    if (text != null) node.textContent = text
    return node
  }
  const freshAttempt = () => ({minutes:0, answer:null, twist:false, twistAnswer:null})
  const attempts = examples.map(freshAttempt)
  const experiments = examples.map(() => ({}))
  function tankLevel(attempt) {
    if (attempt.twist) return attempt.twistAnswer === null ? 3 : [7,1,5][attempt.twistAnswer]
    return attempt.answer === null ? 8 - 2 * attempt.minutes : [2,3,5][attempt.answer]
  }
  const volume = litres => litres + (litres === 1 ? ' litre' : ' litres')
  function illustration(item, attempt) {
    const drawing = el('img','sample-art')
    drawing.alt = ''
    const answer = attempt.twist ? attempt.twistAnswer : attempt.answer
    const state = answer === null ? 0 : (attempt.twist ? 4 : 1) + answer
    // Each tick is 15 SVG units. The pump moves the water as a single layer.
    const svg = item.art === 'tank'
      ? item.svg.replace('translate(0 0)', 'translate(0 '+(15*(8-tankLevel(attempt)))+')')
      : state ? item.svg.replace('id="view-0" opacity="1"', 'id="view-0" opacity="0"')
        .replace('id="view-'+state+'" opacity="0"', 'id="view-'+state+'" opacity="1"') : item.svg
    drawing.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg)
    return drawing
  }
  function render(view) {
    const example = view.index
    const item = examples[example]
    const attempt = attempts[example]
    const {minutes, twist} = attempt
    const round = twist ? item.twist : item
    const answer = twist ? attempt.twistAnswer : attempt.answer
    const solved = answer === round.correct
    const firstSolved = attempt.answer === item.correct
    const tank = item.art === 'tank'
    const litres = tank ? tankLevel(attempt) : null
    const panel = el('section', 'sampler')
    panel.setAttribute('aria-label', 'Try a subject')
    const work = el('div','sample-work')
    const tabs = el('div','sample-topics')
    function update(key, message, transition) {
      if (!panel.isConnected) return
      const next = render(view)
      if (transition === 'correct') next.querySelector('.sample-success')?.classList.add('just-solved')
      panel.replaceWith(next)
      const choice = next.querySelector('[data-choice="'+key+'"]')
      choice?.focus({preventScroll:true})
      if (transition === 'question' || key === 'back' || key.startsWith('topic')) {
        next.scrollIntoView({block:'start',behavior:'instant'})
      }
      if (key.startsWith('work')) choice?.scrollIntoView({block:'nearest',behavior:'instant'})
      if (choice && (key.startsWith('option') || key === 'pump')) {
        // Keep the reader's install, open and resume actions alongside the
        // choice even when that row wraps on a phone.
        const end = next.querySelector('[data-choice="install"], a[data-target]')?.parentElement ||
          next.querySelector('.sample-feedback') || choice
        const top = headerBottom() + 12
        const bottom = end.getBoundingClientRect().bottom
        const canFit = bottom - next.getBoundingClientRect().top <= innerHeight - top - 12
        const first = canFit ? next : choice
        const room = first.getBoundingClientRect().top - top
        const overflow = bottom - innerHeight + 12
        const delta = Math.min(room, Math.max(0, overflow))
        if (delta) window.scrollBy({top:delta, behavior:'instant'})
      }
      announce(message)
    }
    function control(label, key, run, style = 'btn') {
      const button = el('button', style, label)
      button.type = 'button'
      button.onclick = run
      button.dataset.choice = key
      return button
    }
    function select(i, manual=true, lab=false) {
      view.index = i
      view.comparing = false
      view.lab = lab
      const item = examples[i]
      update('topic'+i, lab ? fieldLabModel(item.topic).title :
        item.title + ' ' + (attempts[i].twist ? item.twist.prompt : item.prompt))
      if (manual) selected?.(i, lab)
    }
    function trial(i) {
      const {answer,minutes,twist,twistAnswer} = attempts[i]
      const finished = answer === examples[i].correct && (!twist || twistAnswer === examples[i].twist.correct)
      const label = finished ? 'Review' : minutes || answer !== null ? 'Resume' : 'Try'
      return control(label+' '+examples[i].topic,'trial'+i,()=>select(i))
    }
    if (view.comparing) {
      const header = el('div','sample-line')
      header.append(el('h2',null,'Compare paths'),control('Back to example','back',()=>select(example,false)))
      panel.append(header,el('p','sample-intro','Try any example in this session. Your answers aren’t saved.'))
      examples.forEach((sample,i) => {
        const row = el('article','sample-row')
        const details = el('div')
        details.append(el('small','sample-role',sample.role),el('h3',null,sample.goal),
          el('p',null,sample.work),el('small',null,describe(i)))
        const open = view.workOpen === i
        const label = open ? 'Hide the work' : 'See the work'
        const toggle = control(label, 'work'+i, () => {
          view.workOpen = open ? null : i
          update('work'+i, open ? sample.role : sample.tryAtWork)
        }, 'sample-disclosure')
        toggle.setAttribute('aria-label',label+' · '+sample.topic)
        toggle.setAttribute('aria-expanded',String(open))
        const job = el('dl','sample-job')
        job.id = 'work-'+sample.topic.toLowerCase()
        toggle.setAttribute('aria-controls',job.id)
        job.hidden = !open
        for (const [name, value] of [
          ['At work',sample.tryAtWork], ['Project',sample.project], ['Start with',sample.start],
        ]) job.append(el('dt',null,name),el('dd',null,value))
        details.append(toggle,job)
        const actions = el('div','sample-line')
        actions.append(trial(i))
        target(actions,i,view,control)
        row.append(illustration(sample,attempts[i]),details,actions)
        panel.append(row)
      })
      return panel
    }
    examples.forEach(({topic}, i) => {
      const button = control(topic,'topic'+i,()=>select(i,true,!!view.lab),'sample-topic')
      button.id = 'try-' + topic.toLowerCase()
      button.setAttribute('aria-pressed',i === example)
      tabs.append(button)
    })
    if (view.lab) {
      const actions = el('div','sample-line')
      target(actions,example,view,control)
      const lab = createFieldLab({
        topic:item.topic, state:experiments[example], actions, announce,
        back:() => {
          view.lab = false
          update('experiment',round.title,'question')
          selected?.(example,false)
        },
      })
      lab.id = 'lab-'+item.topic.toLowerCase()
      const title = lab.querySelector('.lab-title')
      title.tabIndex = -1
      title.dataset.choice = 'experiment-title'
      work.classList.add('sample-laboratory')
      work.append(tabs,lab)
      panel.append(work)
      return panel
    }
    const drawing = illustration(item,attempt)
    const heading = el('h2', null, round.title)
    const prompt = el('div','sample-prompt')
    prompt.append(el('p',null,round.prompt))
    if (answer === null) prompt.append(el('small',null,'Choose an answer to see what changes.'))
    work.append(tabs, heading, prompt)
    if (item.art === 'rain' && answer !== null) {
      const figure = el('figure','sample-forecast')
      const labels = el('figcaption')
      labels.append(el('span',null,'Forecast'),el('span',null,twist && !solved ? 'Reports' : 'Weather'))
      drawing.alt = twist && !solved ? 'A rain forecast and a stack of saved reports.'
        : solved ? 'Rain was forecast and it rained.' : 'Sun was forecast but it rained.'
      figure.append(drawing,labels)
      work.append(figure)
    } else work.append(drawing)
    if (tank) {
      const status = answer !== null
        ? solved ? (twist ? '3 + 4 − 2 = 5 litres' : '8 − (2 × 3) + 1 = 3 litres') : 'Your prediction · '+volume(litres)
        : twist ? 'Start with 3 litres' : minutes ? '8 − (2 × '+minutes+') = '+litres+' litres' : 'Start with 8 litres'
      const pump = control('Pump for 1 minute', 'pump', () => {
        if (minutes >= 3 || solved) return
        attempt.minutes++
        attempt.answer = null
        update(attempt.minutes === 3 ? 'option0' : 'pump', (8 - 2 * attempt.minutes) + ' litres left after pumping.')
      })
      pump.disabled = solved || minutes === 3
      const line = el('div','sample-line')
      if (!twist) line.append(pump)
      line.append(el('span',null,status))
      work.append(line)
    }
    const choices = el('div','sample-line')
    round.choices.forEach((option,i) => {
      const button = control(option,'option'+i,() => {
        if (solved) return
        if (twist) attempt.twistAnswer = i
        else attempt.answer = i
        const prediction = tank && i !== round.correct ? 'Your prediction was '+volume(tankLevel(attempt))+'. ' : ''
        update('option'+i,prediction + round.replies[i] + (!twist && i === round.correct ? ' ' + item.next : ''),
          i === round.correct ? 'correct' : 'retry')
      })
      if (solved) button.setAttribute('aria-disabled','true')
      button.setAttribute('aria-pressed',i === answer)
      choices.append(button)
    })
    work.append(choices)
    if (answer !== null) work.append(el('p','sample-feedback '+(solved ? 'sample-success' : 'sample-hint'),round.replies[answer]))
    if (firstSolved) {
      if (!twist) work.append(el('p',null,item.next))
      const actions = el('div','sample-line')
      target(actions,example,view,control)
      if (item.twist) actions.append(control(twist ? 'Back to example' : 'Try a twist','twist',()=>{
        attempt.twist = !twist
        update('option0', (twist ? 'Example. ' + item.prompt : 'Try a twist. ' + item.twist.prompt), 'question')
      }))
      const coding = examples.findIndex(e => e.path === 'org.hallpass.web')
      if (item.path === 'org.hallpass.ai' && coding >= 0) actions.append(trial(coding))
      work.append(actions)
    }
    const footer = el('div','sample-line')
    footer.append(control('Try an experiment','experiment',()=>{
      view.lab = true
      update('experiment-title',fieldLabModel(item.topic).title,'question')
      selected?.(example,true)
    }))
    footer.append(control('Compare paths','compare',()=>{
      view.comparing = true
      update('back','Compare paths')
    }))
    if (minutes || attempt.answer !== null || twist) footer.append(control('Start over','reset',()=>{
      Object.assign(attempt, freshAttempt())
      update(tank ? 'pump' : 'option0', 'Example reset. '+item.prompt, 'question')
    }))
    footer.append(el('small', null, 'Your answers aren’t saved.'))
    work.append(footer)
    panel.append(work)
    return panel
  }
  return render
}
