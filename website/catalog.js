window.HallPass.register('/catalog.js', signal => {
  const $ = id => document.getElementById(id)
  const syllabus = $('syllabus'), query = $('query'), preview = $('preview')
  const formats = {pick:'Multiple choice', order:'Sequence', answer:'Short answer', portfolio:'Written work', py:'Python', js:'JavaScript', ts:'TypeScript', sql:'SQL', pair:'Matching'}
  const format = lesson => formats[lesson.kind] || 'Simulation'
  const number = n => String(n).padStart(2, '0')
  function el(tag, css, text) {
    const node = document.createElement(tag)
    if (css) node.className = css
    if (text != null) node.textContent = text
    return node
  }
  function action(label, css, handler) {
    const button = el('button', css, label)
    button.onclick = handler
    return button
  }
  function link(label, css, href) {
    const a = el('a', css, label)
    a.href = href
    return a
  }
  const {plateFor} = window.HallPass
  const hosted = document.body.hasAttribute('data-hosted')
  const marketURL = '/curriculum?marketplace=1'
  const library = window.hpLibrary
  let directory
  let paths, all, active, recent, access
  const done = new Set(), missed = new Set(), drafted = new Set()
  const retryMode = () => new URLSearchParams(location.search).get('retry') === '1'
  let progressDirty = true
  const toLesson = lesson => '/learn?id=' + encodeURIComponent(lesson.id)
  function showPreview(record) {
    const {path, course, chapter, lesson} = record
    const article = preview.querySelector('article')
    const heading = el('h2', null, lesson.title)
    heading.id = 'preview-title'
    const body = el('p', 'excerpt', 'Loading preview…')
    body.setAttribute('role','status')
    const go = link(done.has(lesson.id) ? 'Practice again →' : 'Open lesson →', 'btn btn-primary', toLesson(lesson))
    article.replaceChildren(el('div','index-label',path.title),heading,el('p','trail',course.title+' / '+chapter.title),body,go)
    preview.showModal()
    preview.scrollTop = 0
    fetch('/data/lessons/'+lesson.id+'.json', {signal}).then(r => r.json()).then(data => {
      const intro = data.body.split('\n\n').find(t => t.trim() && !t.startsWith('#')) || ''
      body.textContent = intro.replace(/\*\*|`/g, '')
      article.insertBefore(el('div','index-label',format(lesson)),go)
      article.insertBefore(el('p','exercise',data.exercise.task),go)
    }).catch(() => { body.textContent = 'The lesson preview could not load. Try opening the lesson directly.' })
  }
  preview.onclick = event => {
    if (event.target !== preview) return
    const r = preview.getBoundingClientRect()
    if (event.clientX < r.left || event.clientX > r.right || event.clientY < r.top || event.clientY > r.bottom) preview.close()
  }
  function lessonRow(record, searching = false) {
    const {lesson,path,course} = record
    const row = el('div','lesson-row')
    const {required} = access.get(lesson.id)
    if (required) {
      const label = el('span','lesson-link')
      label.append(el('span','empty'), el('strong',null,lesson.title))
      const why = link('Locked · Start here','peek',toLesson(required))
      why.setAttribute('aria-label', 'Locked. Complete '+required.title+' before '+lesson.title)
      why.title = 'Complete '+required.title+' first'
      row.append(label, why)
      return row
    }
    const a = link('', 'lesson-link', toLesson(lesson))
    const marker = el('span',done.has(lesson.id) ? 'checked' : 'empty',done.has(lesson.id) ? '✓' : '')
    if (done.has(lesson.id)) marker.setAttribute('aria-label','Completed')
    const info = el('span')
    info.append(el('strong',null,lesson.title),el('small',null,searching ? path.title+' / '+course.title : format(lesson)))
    a.append(marker, info)
    const peek = action('Preview','peek', () => showPreview(record))
    peek.setAttribute('aria-label','Preview '+lesson.title)
    row.append(a,peek)
    return row
  }
  function courseBlock(c, i, expanded) {
    const box = el('details', 'course')
    box.open = expanded
    const head = el('summary')
    const text = el('div')
    const completed = c.records.filter(r => done.has(r.lesson.id)).length
    text.append(el('strong', null, c.title),el('small',null,(c.project ? 'Project · ' : '') + c.chapters.length + (c.chapters.length === 1 ? ' chapter' : ' chapters') + ' · ' + c.records.length + ' lessons'+ (completed ? ' · '+completed+' completed' : '')))
    head.append(el('span','ordinal',number(i+1)),text,el('span','toggle'))
    box.append(head,el('p','about',c.description))
    for (const chapter of c.chapters) {
      box.append(el('h4', 'chapter',chapter.title))
      for (const record of c.records.filter(r=>r.chapter === chapter)) box.append(lessonRow(record))
    }
    box.ontoggle = () => {
      if (!box.isConnected) return
      const url = new URL(location.href)
      if (box.open) url.searchParams.set('course',c.id)
      else if (url.searchParams.get('course') === c.id) url.searchParams.delete('course')
      else return
      history.replaceState(null,'',url)
    }
    return box
  }
  function showPath(courseId) {
    const p = active
    const header = el('div','plate')
    const text = el('div')
    const next = p.records.find(r => !access.get(r.lesson.id).done)
    const returning = recent?.path === p
    const target = next || (returning ? recent : p.records[0])
    const start = !returning && next === p.records[0] && !drafted.has(next.lesson.id) && !missed.has(next.lesson.id)
    text.append(el('h2',null,p.title),el('p',null,p.description))
    const actions = el('div','actions')
    const label = start ? 'Start path' : (next ? 'Continue' : 'Review') + ' · ' + target.lesson.title
    actions.append(link(label + ' →','btn btn-primary',toLesson(target.lesson)))
    if (!next) text.append(el('span', 'index-label', 'Path complete'))
    const req = el('details','requirements')
    req.append(el('summary',null,'Prerequisites'),el('p',null,p.prerequisites.join(' · ') || 'No prior experience needed.'))
    actions.append(req)
    text.append(actions)
    header.append(text,plateFor(p))
    const title = el('div','section-title')
    title.append(el('h3',null,'Syllabus'),el('span',null,p.courses.length+' courses & projects · '+p.records.length+' lessons'))
    const list = el('div','courses')
    p.courses.forEach((c,i) => list.append(courseBlock(c,i,c.id===courseId)))
    syllabus.replaceChildren(header,title,list)
    if (hosted) {
      const manage = el('div','manage-path')
      manage.append(link('Browse Marketplace','peek',marketURL),installButton(p, true))
      syllabus.append(manage)
    }
    if (courseId) list.querySelector('details[open]')?.scrollIntoView({block:'start'})
    $('announce').textContent = p.title + ' syllabus'
  }
  function search() {
    const words = query.value.trim().toLowerCase().split(/\s+/)
    const retry = retryMode()
    const matches = all.filter(r => (!retry || missed.has(r.lesson.id)) && words.every(w=>r.search.includes(w)))
    const heading = el('div','section-title')
    const count = matches.length + (matches.length === 1 ? ' lesson' : ' lessons')
    $('announce').textContent = retry ? 'Retry missed · '+count : count
    if (retry) heading.append(el('h2',null,'Retry missed · '+matches.length),link('All lessons','peek','/curriculum'))
    else heading.append(el('h2',null,count),action('Clear search','peek',()=>{query.value='';updateQuery();query.focus()}))
    const results = el('div','results')
    let offset = 0
    const more = action('Show more lessons','btn',page)
    function page() {
      for (const record of matches.slice(offset,offset+15)) results.append(lessonRow(record,true))
      offset += 15
      more.hidden = offset >= matches.length
      if (offset>15) results.children[offset-15].firstChild.focus()
    }
    page()
    syllabus.replaceChildren(heading,results,more)
    if (retry && !matches.length) results.append(el('p',null,query.value ? 'Clear your search to see other missed questions.' : 'No missed checks to retry. Your earlier practice stays recorded.'))
    else if (!matches.length) results.append(el('p',null,'Try a broader term such as “probability”, “SQL” or “Python”.'))
  }
  function installButton(path, installed) {
    const label = installed ? 'Remove' : 'Install'
    const button = action(label, installed ? 'peek' : 'btn-primary', async () => {
      button.disabled = true
      const notice = $('library-status')
      try {
        await library.changeInstall(path, !installed)
      } catch {
        button.disabled = false
        notice.textContent = 'Couldn’t change your library. Close other downloads, check browser storage and try again.'
        return
      }
      if (signal.aborted) return
      notice.textContent = installed
        ? path.title + ' removed from this browser. Your progress and drafts are saved.'
        : path.title + ' installed. Use the account menu to download lessons for offline study.'
      const target = installed ? '[data-install]' : '[data-open]'
      const focus = [...syllabus.querySelectorAll(target)].find(el => el.dataset.open === path.id || el.dataset.install === path.id)
      ;(focus || syllabus.querySelector('a, button') || query).focus({ preventScroll: true })
    })
    button.dataset[installed ? 'remove' : 'install'] = path.id
    button.setAttribute('aria-label', label + ' ' + path.title)
    return button
  }
  function listing(path) {
    const installed = paths.some(p => p.id === path.id)
    const card = el('article', 'listing')
    const cover = el('div', 'cover')
    cover.dataset.subject = path.slug
    const type = path.id.startsWith('org.hallpass.') ? 'Official' : 'Community'
    cover.append(el('span',null,type + ' / ' + path.difficulty), plateFor(path, 'cover'))
    const name = el('h2',null,path.title)
    const lessons = path.courses.reduce((n,c) => n + c.chapters.reduce((m,h) => m + h.lessons.length,0),0)
    const info = el('details','outline')
    const list = el('ol')
    for (const course of path.courses) list.append(el('li',null,course.title))
    info.append(el('summary',null,path.courses.length + (path.courses.length === 1 ? ' course' : ' courses') +
      ' · ' + lessons + (lessons === 1 ? ' lesson' : ' lessons')),list)
    if (path.prerequisites.length) info.append(el('p',null,'Before you start · ' + path.prerequisites.join(' · ')))
    info.append(el('small',null,path.author + ' · ' + path.license + ' · v' + path.version))
    const actions = el('div','listing-actions')
    if (installed) {
      const open = link('Open path →','btn','/curriculum?path=' + encodeURIComponent(path.slug))
      open.dataset.open = path.id
      open.setAttribute('aria-label','Open ' + path.title)
      actions.append(open)
    }
    actions.append(installButton(path,installed))
    card.append(cover,name,el('p',null,path.description),info,actions)
    return card
  }
  // A preview never touches the practice store, changes the current path or loads a lesson.
  const freshAttempt = () => ({minutes:0, answer:null, twist:false, twistAnswer:null})
  const attempts = (window.hpExamples || []).map(freshAttempt)
  const browseView = { index:0, comparing:false }
  let suggested = -1, view = browseView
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
  function sampler() {
    const examples = window.hpExamples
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
    function update(key, message) {
      if (!panel.isConnected) return
      const next = sampler()
      panel.replaceWith(next)
      const choice = next.querySelector('[data-choice="'+key+'"]')
      choice?.focus({preventScroll:true})
      if (key === 'back' || key.startsWith('topic')) {
        next.scrollIntoView({block:'start',behavior:'instant'})
      }
      if (choice && (key.startsWith('option') || key === 'pump')) {
        choice.scrollIntoView({block:'nearest',behavior:'instant'})
        const onward = next.querySelector('[data-choice="install"], a')?.parentElement || next.querySelector('.sample-feedback')
        // Keep the focused answer visible while revealing feedback and the next action.
        const room = choice.getBoundingClientRect().top - $('site-header').getBoundingClientRect().bottom - 12
        const overflow = onward ? onward.getBoundingClientRect().bottom - window.innerHeight + 12 : 0
        if (room > 0 && overflow > 0) window.scrollBy({top:Math.min(room, overflow), behavior:'instant'})
      }
      $('announce').textContent = message
    }
    function control(label, key, run, style = 'btn') {
      const button = action(label,style,run)
      button.dataset.choice = key
      return button
    }
    function select(i) {
      view.index = i
      view.comparing = false
      update('topic'+i, examples[i].title + ' ' + (attempts[i].twist ? examples[i].twist.prompt : examples[i].prompt))
    }
    function trial(i) {
      const {answer,minutes,twist,twistAnswer} = attempts[i]
      const finished = answer === examples[i].correct && (!twist || twistAnswer === examples[i].twist.correct)
      const label = finished ? 'Review' : minutes || answer !== null ? 'Resume' : 'Try'
      return control(label+' '+examples[i].topic,'trial'+i,()=>select(i))
    }
    function target(actions,i) {
      const path = directory.find(p => p.id === examples[i].path)
      if (!path) {
        actions.append(el('span',null,'This path is unavailable.'))
        return
      }
      const installed = paths.find(p => p.id === path.id)
      const style = view.comparing && !installed ? 'btn' : 'btn-primary'
      if (installed) {
        const activity = installed.records.find(r=>!done.has(r.lesson.id)) || installed.records[0]
        const first = access.get(activity.lesson.id)?.required || activity.lesson
        const open = link(view.comparing ? 'Open lesson' : 'Open lesson · '+first.title, style, toLesson(first))
        open.dataset.target = i
        if (view.comparing) open.setAttribute('aria-label','Open lesson in '+path.title+' · '+first.title)
        actions.prepend(open)
        return
      }
      const error = el('span','sample-error')
      error.setAttribute('role','alert')
      const label = view.comparing ? 'Install path' : 'Install '+path.title
      const button = control(label,'install',async () => {
        if (button.getAttribute('aria-disabled') === 'true') return
        error.textContent = ''
        button.setAttribute('aria-disabled','true')
        button.textContent = 'Installing…'
        $('announce').textContent = 'Installing '+path.title+'…'
        try {
          await library.changeInstall(path,true)
          if (signal.aborted) return
          $('library-status').textContent = path.title+' installed in this browser. Offline download is separate.'
          const onward = syllabus.querySelector('.sampler a[data-target="'+i+'"], .plate .btn-primary')
          onward?.focus()
        } catch {
          button.removeAttribute('aria-disabled')
          button.textContent = view.comparing ? 'Retry install' : label
          if (view.comparing) button.setAttribute('aria-label','Retry install · '+path.title)
          error.textContent = 'Couldn’t install '+path.title+'. Check your browser storage and try again.'
        }
      },style)
      if (view.comparing) button.setAttribute('aria-label','Install path · '+path.title)
      actions.append(button,error)
    }
    if (view.comparing) {
      const header = el('div','sample-line')
      header.append(el('h2',null,'Compare paths'),control('Back to example','back',()=>select(example)))
      panel.append(header,el('p','sample-intro','Try any example in this session. Your answers aren’t saved.'))
      examples.forEach((sample,i) => {
        const row = el('article','sample-row')
        const details = el('div')
        const path = directory.find(p=>p.id===sample.path)
        const installed = paths.some(p=>p.id===sample.path)
        const detail = installed ? path.title+' · In your library' : path?.title
        details.append(el('h3',null,sample.goal),el('p',null,sample.work),el('small',null,detail))
        const actions = el('div','sample-line')
        actions.append(trial(i))
        target(actions,i)
        row.append(illustration(sample,attempts[i]),details,actions)
        panel.append(row)
      })
      return panel
    }
    examples.forEach(({topic}, i) => {
      const button = control(topic,'topic'+i,()=>select(i),'sample-topic')
      button.setAttribute('aria-pressed',i === example)
      tabs.append(button)
    })
    const drawing = illustration(item,attempt)
    const heading = el('h2', null, round.title)
    const prompt = el('div','sample-prompt')
    prompt.append(el('p',null,round.prompt))
    if (answer === null) prompt.append(el('small',null,'Choose an answer to see what changes.'))
    work.append(tabs, heading, prompt, drawing)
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
        update('option'+i,prediction + round.replies[i] + (!twist && i === round.correct ? ' ' + item.next : ''))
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
      target(actions,example)
      if (item.twist) actions.append(control(twist ? 'Back to example' : 'Try a twist','twist',()=>{
        attempt.twist = !twist
        update('option0', (twist ? 'Example. ' + item.prompt : 'Try a twist. ' + item.twist.prompt))
      }))
      const coding = examples.findIndex(e => e.path === 'org.hallpass.web')
      if (item.path === 'org.hallpass.ai' && coding >= 0) actions.append(trial(coding))
      work.append(actions)
    }
    const footer = el('div','sample-line')
    footer.append(control('Compare paths','compare',()=>{
      view.comparing = true
      update('back','Compare paths')
    }))
    if (minutes || attempt.answer !== null || twist) footer.append(control('Start over','reset',()=>{
      Object.assign(attempt, freshAttempt())
      update(tank ? 'pump' : 'option0', 'Example reset. '+item.prompt)
    }))
    footer.append(el('small', null, 'Your answers aren’t saved.'))
    work.append(footer)
    panel.append(work)
    return panel
  }
  function market(requested) {
    document.title = 'Marketplace · Hall Pass'
    $('main').querySelector('h1').textContent = 'Explore a subject'
    $('main').querySelector('aside').hidden = true
    $('total').textContent = directory.length + ' paths · ' + paths.length + ' installed in this browser'
    query.placeholder = 'Find a path or course'
    query.setAttribute('aria-label',query.placeholder)
    const search = hpPathQuery(query.value)
    const exact = search.query ? directory.find(p => search.exact(p.slug,p.title)) : requested
    const matches = directory.filter(p => {
      if (requested && !search.query) return p === requested
      const text = [p.title,p.description,p.category,p.difficulty,p.author,...p.tags,...p.courses.map(c => c.title)].join(' ')
      return p !== exact && search.matches(text)
    })
    if (exact && search.query) matches.unshift(exact)
    const shelf = el('div','shelf')
    let cursor = 0
    const more = action('Show more paths', 'btn', () => {
      const first = cursor
      next()
      shelf.children[first]?.querySelector('summary')?.focus()
    })
    function next() {
      for (const path of matches.slice(cursor,cursor+9)) shelf.append(listing(path))
      cursor = shelf.childElementCount
      more.hidden = cursor === matches.length
    }
    next()
    const note = el('div','market-note')
    if ((requested && !search.query) || !matches.length) {
      note.append(el('p',null,!matches.length ? 'No paths found.' : 'Install this path to open its syllabus.'),
        link('View all paths','peek',marketURL))
    } else {
      note.append(el('p',null,'Choose a path to add to your library. Lessons load as you open them.'),
        link('Contribute a course ↗','peek','https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/CONTRIBUTING.md'))
    }
    const samples = window.hpExamples || []
    const match = samples.findIndex(item => item.path === exact?.id)
    // Keep the learner's chosen tab and answer through a library refresh.
    if (match !== suggested) view = match < 0 ? browseView : { index:match, comparing:false }
    suggested = match
    const showSample = match >= 0 || (!requested && !search.query && samples.length)
    syllabus.replaceChildren(...(showSample ? [sampler()] : []),note,shelf,more)
    $('announce').textContent = matches.length + ' matching paths'
  }
  function render() {
    if (progressDirty) readProgress()
    const params = new URLSearchParams(location.search)
    active = paths.find(p=>p.slug===params.get('path'))
    query.value = (params.get('q') || '').slice(0,100)
    if (hosted) {
      const requested = !active && directory.find(p => p.slug === params.get('path'))
      if (params.has('marketplace') || requested || !paths.length) return market(requested)
      $('main').querySelector('h1').textContent = 'Curriculum'
      $('main').querySelector('aside').hidden = false
      document.title = 'Curriculum · Hall Pass'
      query.placeholder = 'Search curriculum'
      query.setAttribute('aria-label','Search all lessons and courses')
    }
    active ||= recent?.path || paths[0]
    const retry = retryMode()
    $('retry').hidden = retry || !missed.size
    $('retry').textContent = 'Retry missed · '+missed.size
    $('jump').value = query.value || retry ? '' : active.slug
    for (const a of $('rail').children) {
      if (!retry && !query.value && a.dataset.slug===active.slug) a.setAttribute('aria-current','page')
      else a.removeAttribute('aria-current')
    }
    if (retry || query.value.trim()) search()
    else showPath(params.get('course'))
  }
  function updateQuery() {
    const params = new URLSearchParams(location.search)
    params.delete('focus')
    if (query.value) { params.set('q',query.value); params.delete('course') }
    else params.delete('q')
    const position = query.selectionStart
    history.replaceState(null,'','/curriculum?'+params)
    render()
    query.setSelectionRange(position,position)
  }
  function refreshLibrary() {
    paths = structuredClone(library.installed(directory))
    all = []
    $('rail').replaceChildren()
    $('jump').replaceChildren()
    $('jump').add(new Option('Select a path',''))
    $('jump').options[0].disabled = true
    paths.forEach(path=>{
      path.records = []
      for (const course of path.courses) {
        course.records = []
        for (const chapter of course.chapters) for (const lesson of chapter.lessons) {
          const search = [path.title,course.title,chapter.title,lesson.title,format(lesson)].join(' ').toLowerCase()
          const entry = {path,course,chapter,lesson,search}
          course.records.push(entry)
          path.records.push(entry)
          all.push(entry)
        }
      }
      const a = link('', 'path-link','/curriculum?path='+path.slug)
      a.dataset.slug = path.slug
      a.append(plateFor(path,true),el('span',null,path.title),el('small',null,path.records.length))
      $('rail').append(a)
      $('jump').add(new Option(path.title+' · '+path.records.length+' lessons',path.slug))
    })
    $('total').textContent = paths.length+(paths.length===1?' path':' paths')+' · '+paths.reduce((n,p)=>n+p.courses.length,0)+' courses and projects · '+all.length+' lessons'
    progressDirty = true
    render()
  }
  function readProgress() {
    progressDirty = false
    let progress, selected
    try {
      progress = JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1')))
      if (hosted) selected = localStorage.getItem(window.hpKey('hallpass.workspace.path'))
    } catch { /* Private storage may be unavailable. */ }
    access = window.hpAccess(paths, progress)
    done.clear()
    missed.clear()
    drafted.clear()
    const last = all.find(r => r.lesson.id === progress?.last)
    recent = last
    // GPUI saves a draft on edit, before a submission sets the last lesson.
    // Its selected path can differ from the last recorded lesson.
    const selectedPath = paths.find(path => path.slug === selected)
    let newest = -Infinity
    for (const record of all) {
      const {lesson} = record
      const entry = access.get(lesson.id)
      if (entry.done) done.add(lesson.id)
      if (progress?.missed?.[lesson.id] === lesson.revision) missed.add(lesson.id)
      if (entry.done || entry.required) continue
      const draft = progress?.drafts?.[lesson.id]
      if (!draft || draft.started === false || draft.exerciseId !== lesson.exerciseId ||
          draft.revision !== lesson.revision || typeof draft.text !== 'string' || !draft.text.trim()) continue
      const saved = typeof draft.savedAt === 'string' ? Date.parse(draft.savedAt) : NaN
      if (!Number.isFinite(saved)) continue
      drafted.add(lesson.id)
      if (last && (!selectedPath || last.path === selectedPath || record.path !== selectedPath)) continue
      if (saved > newest) {
        newest = saved
        recent = record
      }
    }
    $('resume').replaceChildren()
    if (recent) {
      const required = access.get(recent.lesson.id).required
      const lesson = required || recent.lesson
      const label = required ? 'Required first' : recent === last ? 'Last opened' : 'Saved draft'
      $('resume').append(el('div','index-label',label),link(lesson.title+' →',null,toLesson(lesson)))
    }
  }
  function refreshWhenIdle() {
    // Keep the preview's return target, search pagination and focused controls intact.
    if (!progressDirty || signal.aborted || preview.open || query.value || retryMode() ||
        !syllabus.querySelector('.plate') || syllabus.querySelector('details[open]') ||
        syllabus.contains(document.activeElement) || $('resume').contains(document.activeElement)) return
    render()
  }
  function init(data) {
    directory = data
    refreshLibrary()
    window.addEventListener('hp-library-change',refreshLibrary,{signal})
    window.addEventListener('hp-cloud-change', () => {
      progressDirty = true
      refreshWhenIdle()
    }, {signal})
    $('main').addEventListener('focusout', () => {
      // Wait for the next control to receive focus before deciding to redraw.
      if (progressDirty) setTimeout(refreshWhenIdle, 0)
    }, {signal})
    syllabus.addEventListener('toggle',refreshWhenIdle,{capture:true, signal})
    $('jump').onchange = e => {window.HallPass.navigate(new URL('/curriculum?path='+e.target.value, location.href))}
    $('find').onsubmit = e => e.preventDefault()
    query.oninput = updateQuery
    document.addEventListener('keydown',e=>{
      if (e.key==='/' && document.activeElement!==query && !preview.open && !e.ctrlKey && !e.metaKey && !e.altKey) {
        e.preventDefault()
        query.focus()
      }
    }, {signal})
    if (new URLSearchParams(location.search).get('focus')==='search') query.focus()
    if (!document.body.hasAttribute('data-hosted')) window.onpopstate = render
  }
  window.HallPass.marketplace(signal).then(paths => { if (!signal.aborted) init(paths) }).catch(()=>{
    syllabus.replaceChildren(el('h2',null,'Couldn’t load the curriculum'),action('Try again','btn',()=>location.reload()))
  })
})
