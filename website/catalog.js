(() => {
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
  // Closed harmonic curves give each path its own engraved plate.
  function plate(index, miniature = false) {
    const svg = document.createElementNS('http://www.w3.org/2000/svg','svg')
    svg.setAttribute('viewBox','-100 -100 200 200')
    svg.setAttribute('aria-hidden','true')
    const count = miniature ? 1 : 25
    for (let i = 0; i < count; i++) {
      const path = document.createElementNS(svg.namespaceURI,'path')
      let d = ''
      const k = [3,4,5,7,6,2,8,9][index]
      const turn = i * .024 + index * .2
      for (let t = 0; t <= 360; t++) {
        const a = t * Math.PI / 180
        const r = 68 + 25*Math.cos(a*k) - i*1.5
        d += (t ? 'L' : 'M') + (r*Math.cos(a+turn)).toFixed(1)+' '+(r*Math.sin(a+turn)).toFixed(1)
      }
      path.setAttribute('d', d+'Z')
      path.setAttribute('stroke-width',miniature ? 12 : .65)
      path.setAttribute('opacity',miniature ? 1 : .97 - i*.03)
      svg.append(path)
    }
    return svg
  }

  let paths, all, active, last
  const done = new Set(), missed = new Set()
  const retryMode = () => new URLSearchParams(location.search).get('retry') === '1'
  let progress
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
    fetch('/data/lessons/'+lesson.id+'.json').then(r => r.json()).then(data => {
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
    const first = p.records.find(r=>!done.has(r.lesson.id)) || p.records[0]
    const hasProgress = p.records.some(r=>done.has(r.lesson.id))
    text.append(el('div','index-label','Path '+number(paths.indexOf(p)+1)+' / '+number(paths.length)),el('h2',null,p.title),el('p',null,p.description))
    const actions = el('div','actions')
    actions.append(link(hasProgress ? 'Continue path →' : 'Start path →','btn btn-primary',toLesson(first.lesson)))
    const req = el('details','requirements')
    req.append(el('summary',null,'Prerequisites'),el('p',null,p.prerequisites.join(' · ') || 'No prior experience needed.'))
    actions.append(req)
    text.append(actions)
    header.append(text,plate(paths.indexOf(p)))
    const title = el('div','section-title')
    title.append(el('h3',null,'Syllabus'),el('span',null,p.courses.length+' courses & projects · '+p.records.length+' lessons'))
    const list = el('div','courses')
    p.courses.forEach((c,i) => list.append(courseBlock(c,i,c.id===courseId)))
    syllabus.replaceChildren(header,title,list)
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
  function render() {
    const params = new URLSearchParams(location.search)
    active = paths.find(p=>p.slug===params.get('path')) || paths[0]
    query.value = (params.get('q') || '').slice(0,100)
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
    if (query.value) { params.set('q',query.value); params.delete('course') }
    else params.delete('q')
    const position = query.selectionStart
    history.replaceState(null,'','/curriculum?'+params)
    render()
    query.setSelectionRange(position,position)
  }
  function init(data) {
    paths = data
    all = []
    try {
      progress = JSON.parse(localStorage.getItem('hallpass.practice.v1'))
      if (Array.isArray(progress?.completed)) progress.completed.forEach(key=>done.add(key))
      last = progress?.last
    } catch { /* Private storage may be unavailable. */ }
    $('jump').add(new Option('Select a path',''))
    $('jump').options[0].disabled = true
    paths.forEach((path,i)=>{
      path.records = []
      for (const course of path.courses) {
        course.records = []
        for (const chapter of course.chapters) for (const lesson of chapter.lessons) {
          if (progress?.missed?.[lesson.id] === lesson.revision) missed.add(lesson.id)
          if (progress?.versions?.[lesson.id] && progress.versions[lesson.id] !== lesson.revision) done.delete(lesson.id)
          const search = [path.title,course.title,chapter.title,lesson.title,format(lesson)].join(' ').toLowerCase()
          const entry = {path,course,chapter,lesson,search}
          course.records.push(entry)
          path.records.push(entry)
          all.push(entry)
        }
      }
      const a = link('', 'path-link','/curriculum?path='+path.slug)
      a.dataset.slug = path.slug
      a.append(plate(i,true),el('span',null,path.title),el('small',null,path.records.length))
      $('rail').append(a)
      $('jump').add(new Option(path.title+' · '+path.records.length+' lessons',path.slug))
    })
    const recent = all.find(r=>r.lesson.id===last)
    if (recent) $('resume').append(el('div','index-label','Last opened'),link(recent.lesson.title+' →',null,toLesson(recent.lesson)))
    $('total').textContent = paths.length+' paths · '+paths.reduce((n,p)=>n+p.courses.length,0)+' courses and projects · '+all.length+' lessons'
    $('jump').onchange = e => {location.href='/curriculum?path='+e.target.value}
    $('find').onsubmit = e => e.preventDefault()
    query.oninput = updateQuery
    document.addEventListener('keydown',e=>{
      if (e.key==='/' && document.activeElement!==query && !preview.open && !e.ctrlKey && !e.metaKey && !e.altKey) {
        e.preventDefault()
        query.focus()
      }
    })
    window.addEventListener('pageshow', event => { if (event.persisted) location.reload() })
    window.onpopstate = render
    render()
  }
  fetch('/data/catalog.json').then(r=>r.json()).then(init).catch(()=>{
    syllabus.replaceChildren(el('h2',null,'Couldn’t load the curriculum'),action('Try again','btn',()=>location.reload()))
  })
})()
