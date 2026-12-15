(() => {
'use strict'
const main = document.querySelector('.study')
const find = selector => main.querySelector(selector)
const storage = 'hallpass.practice.v1'
const first = 'ge01-arithmetic-with-meaning'
const url = id => '/learn?id=' + encodeURIComponent(id)
const escape = text => String(text).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const pad = n => String(n).padStart(2,'0')
function read() {
  try {
    const s = JSON.parse(localStorage.getItem(storage))
    if (Array.isArray(s?.completed)) return s
  } catch {}
  return {completed:[]}
}
function save(id, complete=false) {
  const state = read()
  state.last = id
  if(complete && !state.completed.includes(id)) state.completed.push(id)
  try {
    localStorage.setItem(storage, JSON.stringify(state))
  } catch {
    find('#storage').textContent = 'Browser storage unavailable. Progress lasts for this page only.'
  }
}
async function load(path) {
  const response = await fetch('/data/' + path + '.json')
  if(!response.ok) throw Error('Unavailable')
  return response.json()
}
const block = text => '<pre>' + escape(text) + '</pre>'
const inline = text => escape(text).replace(/`([^`]+)`/g,'<code>$1</code>').replace(/\*\*(.+?)\*\*/g,'<strong>$1</strong>')
function prose(text) {
  return text.split('```').map((part,i) => {
    if(i%2) return block(part.replace(/^\w*\n/,''))
    return part.trim().split(/\n\n+/).map(p => /^#+ /.test(p)
      ? '<h2>'+inline(p.replace(/^#+ /,''))+'</h2>'
      : '<p>'+inline(p)+'</p>').join('')
  }).join('')
}
function fold(title, body) {
  return '<details><summary>'+escape(title)+'</summary><div>'+body+'</div></details>'
}
function experiment() {
  const marks = Array.from({length:9},(_,i)=>'<path d="M49 '+(23+i*13)+'h'+(i%2?6:10)+'"/>').join('')
  return `<section class="tank">
    <div class="instrument">
      <svg viewBox="0 0 145 156" aria-hidden="true">
        <defs>
          <linearGradient id="water"><stop stop-color="#70401d"/><stop offset=".48" stop-color="#ce8839"/><stop offset="1" stop-color="#6e4419"/></linearGradient>
          <linearGradient id="tube"><stop stop-color="#aaa" stop-opacity=".1"/><stop offset=".2" stop-color="#fff" stop-opacity=".19"/><stop offset=".4" stop-color="#999" stop-opacity=".06"/><stop offset="1" stop-color="#fff" stop-opacity=".12"/></linearGradient>
        </defs>
        <ellipse cx="76" cy="136" rx="56" ry="14" fill="#090909" stroke="#444"/>
        <ellipse cx="76" cy="131" rx="43" ry="10" fill="url(#water)"/>
        <rect id="level" x="33" y="27" width="86" height="104" fill="url(#water)"/>
        <ellipse id="surface" cx="76" cy="27" rx="43" ry="10" fill="#e9aa5b" stroke="#ffe1b3"/>
        <path d="M33 18v113a43 10 0 0 0 86 0V18" fill="url(#tube)" stroke="#aaa"/>
        <ellipse cx="76" cy="18" rx="43" ry="10" fill="none" stroke="#ddd"/>
        <g stroke="#fff" transform="translate(0 4)">${marks}</g>
      </svg>
      <div><h2>Follow the water</h2><output id="amount" for="minutes">8 L</output>
        <div id="equation">8 − 2 × 0 = 8</div></div>
    </div>
    <label for="minutes">Run the pump <span id="time">0 min</span></label>
    <input id="minutes" type="range" min="0" max="3" value="0">
    <label><input type="checkbox" id="refill"> Pour 1 litre back in once</label>
  </section>`
}
function wireTank(){
  const update = () => {
    const min = +find('#minutes').value
    const refill = find('#refill').checked
    const litres = 8 - 2 * min + Number(refill)
    find('#level').setAttribute('height',litres*13)
    find('#level').setAttribute('y',131-litres*13)
    find('#surface').setAttribute('cy',131-litres*13)
    find('#time').textContent = min+' min'
    find('#amount').textContent = litres+' L'
    find('#equation').textContent = '8 − 2 × '+min+(refill?' + 1':'')+' = '+litres
  }
  find('#minutes').oninput = find('#refill').onchange = update
}
async function open() {
  const paths = await load('catalog')
  const id = new URLSearchParams(location.search).get('id')
  const list = paths.flatMap(path=>path.courses.flatMap(course=>course.chapters.flatMap(chapter=>
    chapter.lessons.map(lesson=>({path,course,chapter,id:lesson.id})))))
  const current = list.find(item=>item.id===(id || read().last)) || (!id && list.find(item=>item.id===first))
  if (!current) throw Error('Unknown lesson')
  const {path,course,chapter} = current
  const lessons = list.filter(entry=>entry.course===course)
  const index = lessons.indexOf(current)
  const previous = lessons[index-1], next = lessons[index+1]
  const l = await load('lessons/'+encodeURIComponent(current.id))
  const e = l.exercise
  const pick = e.kind==='pick', order = e.kind==='order', short = e.kind==='answer'
  const self = !(short || pick || order)
  const courseUrl = '/curriculum?path='+encodeURIComponent(path.slug)+'&course='+encodeURIComponent(course.id)
  const completed = read().completed.includes(l.id)
  const nextLink = next ? url(next.id) : courseUrl
  document.title = l.title+' · Hall Pass Labs'
  const intro = l.id===first
  const labels = {py:'Python',sql:'SQL',js:'JavaScript',ts:'TypeScript',portfolio:'Written response',order:'Sequence',pick:'Multiple choice',answer:'Short answer'}
  main.innerHTML = `
    <nav class="study-nav" aria-label="Course">
      <a href="${courseUrl}">← &nbsp;${escape(path.title)}</a>
      <span>/</span><span>${escape(course.title)}</span>
      <span id="storage">Practice on this device</span>
    </nav>
    <div class="study-head">
      <div class="study-count">Lesson ${pad(index+1)} of ${pad(lessons.length)} &nbsp; · &nbsp; ${escape(chapter.title)}</div>
      <h1>${escape(l.title)}</h1>
      <div class="study-track" aria-hidden="true">${lessons.map((lesson,i)=>'<i class="'+(i===index?'here':read().completed.includes(lesson.id)?'done':'')+'"></i>').join('')}</div>
    </div>
    <div class="study-grid">
      <article>
        ${intro ? prose(l.body.split('## Follow')[0])+experiment()+prose(l.body.split('## Follow the water')[1].split('## Try')[0]) : prose(l.body)}
        ${l.primer?fold('First principles',prose(l.primer)):''}
        ${l.example?fold('Worked example',block(l.example)):''}
        <div id="assets"></div>
        ${l.sources?.length ? fold('Further reading',l.sources.filter(s=>/^https?:\/\//.test(s.url)).map(s=>'<a href="'+escape(s.url)+'" target="_blank" rel="noopener noreferrer">'+escape(s.revision||s.url)+' ↗</a>').join('<br>')):''}
      </article>
      <div class="study-side">
        <form class="task">
          <div class="task-top"><h2>Your task</h2><span>${labels[e.kind]||'Simulation'}</span></div>
          <div id="prompt">${prose(e.task)}</div>
          <div id="entry"></div>
          ${e.tests?fold('Test cases',block(e.tests)+block(e.expected||'')):''}
          ${e.kind==='portfolio'?e.options.map(t=>'<label><input type="checkbox"> '+escape(t)+'</label>').join(''):''}
          ${self ? '<small>Self-review only. <a href="/desktop">Open the desktop app</a> for full exercises and grading.</small>':''}
          <div class="study-actions">
          <button type="submit" class="btn btn-primary">${self?'Compare solution':'Check answer'}</button>
          <button type="button" class="btn" id="hint" aria-expanded="false" aria-controls="clue">Hint</button></div>
          <div id="clue" hidden>${prose(e.hint)}</div>
          <div role="status" id="result"></div>
          <button type="button" id="record" class="btn btn-primary" hidden>Mark as practiced</button>
        </form>
        <div class="lesson-step">
          <a href="${previous?url(previous.id):courseUrl}">← ${previous?'Previous':'Course'}</a>
          <span id="mark">${completed?'✓ Practiced':''}</span>
          <a href="${nextLink}">${next?'Next lesson':'Course overview'} →</a>
        </div>
      </div>
    </div>`
  save(l.id)
  if(intro) wireTank()
  if(l.assets?.length) load('assets/'+path.slug).then(assets=>{
    find('#assets').innerHTML = assets.filter(a=>l.assets.includes(a.id)).map(a=>
      fold(a.caption || 'Lesson material',a.kind==='text'?prose(a.data):a.kind==='diagram'?block(a.data):'<a href="/desktop">Explore this recording on desktop</a>')).join('')
  }).catch(()=>{find('#assets').textContent='Lesson materials unavailable. Try refreshing.'})
  const form = find('form'), entry=find('#entry'), result=find('#result'), record=find('#record')
  const sequence=[]
  function clear(){result.replaceChildren();record.hidden=true}
  function drawOrder(){
    entry.innerHTML='<small>Select steps in order. Select a numbered step to remove it.</small>'+e.options.map((option,i)=>{
      const n=sequence.indexOf(i)
      return `<button type="button" aria-pressed="${n>=0}" class="option"><b>${n>=0?n+1:'+'}</b>${escape(option)}</button>`
    }).join('')
    entry.querySelectorAll('button').forEach((button,i)=>button.onclick=()=>{
      const n=sequence.indexOf(i)
      if(n<0) sequence.push(i)
      else sequence.splice(n,1)
      clear();drawOrder();entry.querySelectorAll('button')[i].focus()
    })
  }
  if(order) drawOrder()
  else if(pick) entry.innerHTML=e.options.map((option,i)=>`<label class="option"><input type="radio" name="answer" value="${i}" required> ${inline(option)}</label>`).join('')
  else if(short) entry.innerHTML='<input aria-label="Your answer" name="answer" placeholder="Enter your answer" required autocomplete="off">'
  else entry.innerHTML='<textarea aria-label="Your work" name="answer" spellcheck="false" rows="7" placeholder="Write your response" required>'+escape(e.starter||'')+'</textarea>'
  entry.oninput=clear
  find('#hint').onclick=()=>{
    const clue=find('#clue')
    clue.hidden=!clue.hidden
    find('#hint').setAttribute('aria-expanded',String(!clue.hidden))
    find('#hint').textContent=clue.hidden?'Hint':'Hide hint'
  }
  function finish(){
    save(l.id,true)
    record.hidden=true
    find('#mark').textContent='✓ Practiced'
    result.innerHTML='<strong>✓ '+(self?'Practice recorded':'Correct')+'</strong>'+prose(e.feedback)
  }
  record.onclick=finish
  form.onsubmit=event=>{
    event.preventDefault()
    const response=order?sequence.map(i=>e.options[i]).join('~'):pick?e.options[form.elements.answer.value]:form.elements.answer.value.trim()
    if(!response){result.textContent='Enter a response first.';return}
    if(self){
      result.innerHTML='<strong>Reference solution</strong>'+block(e.solution)
      record.hidden=false
    }else if(response===e.solution) finish()
    else result.innerHTML='<strong>Try again</strong><p>'+(intro?'Work out how much the pump removes in all 12 minutes. Then add the refill just once.':order?'Check each step and its position.':'Check your response against the exact format in the task. Use the hint if you need a starting point.')+'</p>'
  }
}
open().catch(()=>{main.innerHTML='<h1>Lesson unavailable</h1><p>Check the lesson link or your connection.</p><a class="btn" href="/curriculum">Browse curriculum</a>'})
})()
