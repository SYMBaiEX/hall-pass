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
  // Quick review is a private, mount-scoped round. Only an explicit lesson link
  // leaves it. Revalidate the current profile and installed catalog before showing
  // or accepting a question, including after a cross-tab progress change.
  const reviewActor = document.body.dataset.actor
  const bank = typeof reviewQuestions === 'undefined' ? [] : reviewQuestions
  const reviewSeen = new Map()
  let reviewRound = null

  function reviewDate(value) {
    if (typeof value !== 'string' && !(value instanceof Date)) return null
    const date = new Date(value)
    if (!value || !Number.isFinite(date.getTime())) return null
    return Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()) / 86400000
  }
  function reviewDay(value) {
    if (typeof value !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(value)) return null
    const stamp = Date.parse(value + 'T00:00:00Z')
    return Number.isFinite(stamp) && new Date(stamp).toISOString().slice(0,10) === value ? stamp / 86400000 : null
  }
  function dueReview(state, question, today) {
    const id = question.lesson
    const status = state.statuses?.[id]
    const schedule = state.scheduleDates?.[id]
    const dates = [reviewDate(status?.firstAt), reviewDate(status?.at)]
    if (schedule?.revision === question.revision && Array.isArray(schedule.dates))
      dates.push(...schedule.dates.map(reviewDay))
    for (const [day, row] of Object.entries(state.reviews || {})) {
      if (row?.[id] === question.revision) dates.push(reviewDay(day))
    }
    let due = null, gap = 0
    for (const date of [...new Set(dates.filter(date => date !== null && date <= today))].sort((a,b)=>a-b)) {
      if (due !== null && date < due) continue
      gap = Math.min(30, Math.max(1, gap * 2))
      due = date + gap
    }
    return due !== null && due <= today ? due : null
  }
  function reviewCandidates(path) {
    if (!path || signal.aborted || document.body.dataset.actor !== reviewActor) return []
    let state
    try {
      state = JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1')))
    } catch { return [] }
    if (!state) return []
    const installed = library.installed(directory)
    const module = installed.find(item => item.id === path.id)
    if (!module) return []
    const available = window.hpAccess(installed, state)
    const records = new Map(module.courses.flatMap(course=>course.chapters.flatMap(chapter=>chapter.lessons.map(lesson=>[lesson.id,lesson]))))
    const today = reviewDate(new Date())
    return bank.flatMap(question => {
      const lesson = records.get(question.lesson)
      const entry = available.get(question.lesson)
      if (question.path !== module.id || !lesson || !entry?.done || entry.required ||
          !lesson.revision || question.revision !== lesson.revision ||
          question.exercise !== lesson.exerciseId || state.versions?.[lesson.id] !== lesson.revision) return []
      return [{question, title:lesson.title, due:dueReview(state,question,today)}]
    })
  }
  function reviewScope() {
    const params = new URLSearchParams(location.search)
    if (params.has('marketplace') || query.value.trim() || retryMode()) return null
    return active
  }
  function eligibleRound() {
    const scope = reviewScope()
    if (!reviewRound || !scope || scope.id !== reviewRound.path) return false
    const valid = new Set(reviewCandidates(scope).map(item=>item.question.lesson))
    return reviewRound.items.every(item=>valid.has(item.question.lesson))
  }
  function stopReview(message = 'Quick review ended.', restoreFocus = true) {
    reviewRound = null
    syllabus.querySelector('.quick-review')?.remove()
    let start = syllabus.querySelector('[data-quick-review]')
    const scope = reviewScope()
    if (start && (!scope || !reviewCandidates(scope).length)) {
      start.remove()
      start = null
    }
    if (restoreFocus) (start || query).focus({preventScroll:true})
    $('announce').textContent = message
  }
  function startReview(path, candidates) {
    const scope = path.id
    let seen = reviewSeen.get(scope)
    if (!seen || candidates.every(item=>seen.has(item.question.lesson))) {
      seen = new Set()
      reviewSeen.set(scope, seen)
    }
    const items = candidates.slice().sort((a,b) =>
      Number(seen.has(a.question.lesson)) - Number(seen.has(b.question.lesson)) ||
      (a.due ?? Infinity) - (b.due ?? Infinity)).slice(0,5)
    for (const item of items) seen.add(item.question.lesson)
    reviewRound = {path:path.id, items, index:0, answer:null, gaps:[]}
    renderReview('heading')
  }
  function renderReview(focus) {
    if (!eligibleRound()) return stopReview('Your available lessons changed. Quick review ended.')
    const round = reviewRound
    const panel = el('section','quick-review')
    panel.setAttribute('aria-label','Quick review')
    const heading = el('h3',null,'Quick review')
    heading.tabIndex = -1
    const controls = el('div','review-head')
    const stop = action('Stop review','btn',()=>stopReview())
    stop.dataset.reviewFocus = 'stop'
    controls.append(heading,stop)
    panel.append(controls)
    const footer = el('div','review-actions')
    function safe(run) {
      return event => {
        if (!eligibleRound()) {
          event?.preventDefault()
          return stopReview('Your available lessons changed. Quick review ended.')
        }
        run()
      }
    }
    function next() {
      const item = round.items[round.index]
      if (round.answer !== item.question.correct) round.gaps.push(item)
      round.index++
      round.answer = null
      renderReview('heading')
    }
    if (round.index === round.items.length) {
      panel.append(el('p','review-summary',round.gaps.length
        ? 'A few questions are worth another try.' : 'You’ve revisited each question in this round.'))
      if (round.gaps.length) {
        const gaps = el('ul','review-gaps')
        for (const item of round.gaps) gaps.append(el('li',null,item.title))
        panel.append(gaps)
        const retry = action('Retry gaps','btn-primary',safe(()=>{
          round.items = round.gaps
          round.gaps = []
          round.index = 0
          round.answer = null
          renderReview('heading')
        }))
        retry.dataset.reviewFocus = 'retry'
        footer.append(retry)
      }
      const finish = action('Finish review','btn',()=>stopReview('Quick review finished.'))
      finish.dataset.reviewFocus = 'finish'
      footer.append(finish)
    } else {
      const item = round.items[round.index]
      const question = item.question
      const solved = round.answer === question.correct
      panel.append(el('p','review-position','Question '+(round.index+1)+' of '+round.items.length),
        el('p','review-source',item.title),el('p','review-prompt',question.prompt))
      const choices = el('div','review-choices')
      choices.setAttribute('role','group')
      choices.setAttribute('aria-label','Choose an answer')
      question.choices.forEach((choice,index)=>{
        const button = action(choice,'btn',safe(()=>{
          if (round.answer === question.correct) return
          round.answer = index
          renderReview('option'+index)
          $('announce').textContent = (index===question.correct?'Correct. ':'Try again. ')+question.replies[index]
        }))
        button.dataset.reviewChoice = 'option'+index
        button.dataset.reviewFocus = 'option'+index
        button.setAttribute('aria-pressed',round.answer===index)
        if (solved) button.setAttribute('aria-disabled','true')
        choices.append(button)
      })
      panel.append(choices)
      if (round.answer !== null) {
        panel.append(el('p','review-feedback '+(solved?'review-correct':'review-retry'),
          (solved?'Correct. ':'Try again. ')+question.replies[round.answer]))
        const onward = action(solved?'Next':'Next for now',solved?'btn-primary':'btn',safe(next))
        onward.dataset.reviewFocus = 'next'
        footer.append(onward)
      }
      const open = link('Open lesson →','btn',toLesson({id:question.lesson}))
      open.dataset.reviewFocus = 'open'
      open.onclick = safe(()=>{ reviewRound = null })
      footer.append(open)
    }
    panel.append(footer,el('small','review-note','Private practice. Answers are not saved and do not earn progress or XP.'))
    const previous = syllabus.querySelector('.quick-review')
    if (previous) previous.replaceWith(panel)
    else syllabus.querySelector('.plate')?.after(panel)
    if (focus === 'heading') {
      heading.focus({preventScroll:true})
      panel.scrollIntoView({block:'start',behavior:'instant'})
      $('announce').textContent = round.index === round.items.length
        ? 'Quick review round complete.'
        : 'Question '+(round.index+1)+' of '+round.items.length+'. '+round.items[round.index].question.prompt
    } else if (focus) {
      (panel.querySelector('[data-review-focus="'+focus+'"]') || heading).focus({preventScroll:true})
    }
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
    const candidates = reviewCandidates(p)
    if (candidates.length) {
      const review = action('Quick review','btn',()=>{
        if (eligibleRound()) return renderReview('heading')
        const fresh = reviewCandidates(p)
        if (fresh.length) startReview(p,fresh)
      })
      review.dataset.quickReview = ''
      actions.append(review)
    }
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
    const focusedReview = document.activeElement?.closest('.quick-review')
      ? document.activeElement.dataset.reviewFocus || 'heading' : null
    syllabus.replaceChildren(header,title,list)
    if (hosted) {
      const manage = el('div','manage-path')
      manage.append(link('Browse Marketplace','peek',marketURL),installButton(p, true))
      syllabus.append(manage)
    }
    if (reviewRound) {
      if (eligibleRound()) renderReview(focusedReview)
      else stopReview('Your available lessons changed. Quick review ended.',!!focusedReview)
    } else {
      if (courseId) list.querySelector('details[open]')?.scrollIntoView({block:'start'})
      $('announce').textContent = p.title + ' syllabus'
    }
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
  const examples = window.hpExamples || []
  const browseView = {index:0, comparing:false}
  let suggested = -1, view = browseView
  const sampler = createSubjectPreview({
    examples,
    describe(i) {
      const path = directory.find(p=>p.id===examples[i].path)
      const installed = paths.some(p=>p.id===examples[i].path)
      return installed ? path.title+' · In your library' : path?.title
    },
    target: sampleTarget,
    announce: message => { $('announce').textContent = message },
    headerBottom: () => $('site-header').getBoundingClientRect().bottom,
  })
  function sampleTarget(actions,i,view,control) {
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
    const match = examples.findIndex(item => item.path === exact?.id)
    // Keep the learner's chosen tab and answer through a library refresh.
    if (match !== suggested) view = match < 0 ? browseView : { index:match, comparing:false }
    suggested = match
    const showSample = match >= 0 || (!requested && !search.query && examples.length)
    syllabus.replaceChildren(...(showSample ? [sampler(view)] : []),note,shelf,more)
    $('announce').textContent = matches.length + ' matching paths'
  }
  function render() {
    if (progressDirty) readProgress()
    const params = new URLSearchParams(location.search)
    active = paths.find(p=>p.slug===params.get('path'))
    query.value = (params.get('q') || '').slice(0,100)
    if (hosted) {
      const requested = !active && directory.find(p => p.slug === params.get('path'))
      if (params.has('marketplace') || requested || !paths.length) { reviewRound = null; return market(requested) }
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
    if (retry || query.value.trim()) { reviewRound = null; search() }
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
      if (reviewRound && !eligibleRound()) stopReview('Your available lessons changed. Quick review ended.')
      refreshWhenIdle()
    }, {signal})
    window.addEventListener('storage',event=>{
      if (event.key !== window.hpKey('hallpass.practice.v1') && event.key !== null) return
      progressDirty = true
      if (reviewRound && !eligibleRound()) stopReview('Your available lessons changed. Quick review ended.')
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
