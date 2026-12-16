export async function classroom(ctx) {
  const { panel, $, me, api, action, message, esc, lessonLink, lessons, data, render, current } =
    ctx
  const [rooms, awards] = await Promise.all([api('rooms'), api('awards')])
  if (!current()) return
  const lesson = lessons.get(data().last) || lessons.values().next().value
  const send = (op, body, notice) =>
    action(async () => {
      await api(op, body)
      if (current()) {
        await render()
        message(notice)
      }
    })
  panel.innerHTML = `<h1>Classroom</h1><p>${me.teacher ? 'Only the text a learner submits appears here.' : 'Practice privately. Only text you submit here goes to the teacher.'}</p>
    <button id="refresh" class="btn">Refresh classroom</button>
    ${
      me.teacher
        ? `<article><h2>Assign a lesson</h2><form id="assign">
    <label>Learner alias<input required name="learner"></label>
    <label>Find a lesson<input type="search" id="filter" placeholder="Search by lesson or course"></label>
    <label>Lesson<select required class="picker" name="lesson" id="lesson"></select></label>
    <label>Instructions<textarea name="title" required maxlength="1000"></textarea></label><button class="btn-primary">Assign</button></form></article>`
        : ''
    }
    <h2>Assignments</h2>${rooms.length ? '' : '<p>No assignments yet. You can keep practicing while you wait.</p>'}
    <div id="rooms"></div>
    <h2>Demo records</h2><p>Only teacher-approved work is eligible. These local records have no academic standing.</p>
    <div id="records"></div><label>Check a demo record<input type="file" accept=".json" id="verify"></label>`
  $('#refresh').onclick = () => action(render)
  if (me.teacher) {
    const filter = () => {
      const s = $('#filter').value.toLowerCase()
      const rows = [...lessons.values()].filter(
        (l) => (l === lesson && !s) || (l.title + ' ' + l.course.title).toLowerCase().includes(s),
      )
      $('#lesson').innerHTML = ctx.options(
        rows.map((l) => [l.id, l.title + ' · ' + l.course.title]),
        lesson.id,
      )
    }
    $('#filter').oninput = filter
    filter()
    $('#assign').onsubmit = (e) => {
      e.preventDefault()
      send('assign', Object.fromEntries(new FormData(e.target)), 'Assigned.')
    }
  }
  for (const r of rooms.reverse()) {
    const el = document.createElement('article')
    const last = r.attempts.at(-1)
    const pending = last && last.accepted === null
    const accepted = last?.accepted === true
    const canAct = !accepted && (me.teacher ? pending : !pending)
    const person = me.teacher ? r.learner : r.teacher
    el.innerHTML = `<p>${esc(person)} · ${accepted ? 'Approved' : pending ? 'Awaiting review' : last ? 'Revision requested' : 'Assigned'}</p>
      <h2>${esc(lessons.get(r.lesson)?.title || r.lesson)}</h2><p>${esc(r.title)}</p>
      <a class="btn" href="${lessonLink(r.lesson)}">Open lesson</a>
      ${r.attempts.map((a) => `<h3>Attempt ${a.number}</h3><pre>${esc(a.text)}</pre>${a.feedback ? `<p>Teacher feedback</p><pre>${esc(a.feedback)}</pre>` : ''}`).join('')}
      ${
        canAct
          ? `<form><label>${me.teacher ? 'Feedback' : 'Your response'}<textarea required maxlength="20000"></textarea></label>
      <div class="row">${me.teacher ? '<button class="btn" value="return">Request revision</button><button class="btn-primary" value="accept">Approve</button>' : '<button class="btn-primary">Submit to teacher</button>'}</div></form>`
          : ''
      }
      ${accepted && me.teacher ? '<button class="btn issue">Issue demo record</button>' : ''}`
    if (canAct) {
      if (!me.teacher && last) el.querySelector('textarea').value = last.text
      el.querySelector('form').onsubmit = (e) => {
        e.preventDefault()
        const text = el.querySelector('textarea').value
        if (!text.trim()) return message('Enter a response before sending.')
        send(
          me.teacher ? 'review' : 'submit',
          {
            id: r.id,
            number: r.attempts.length + (me.teacher ? 0 : 1),
            text,
            accepted: e.submitter.value === 'accept',
          },
          me.teacher ? 'Feedback sent.' : 'Received. Your teacher can review this version.',
        )
      }
    }
    if (el.querySelector('.issue'))
      el.querySelector('.issue').onclick = () =>
        send('issue', { id: r.id }, 'Demo record requested. Check its current status below.')
    $('#rooms').append(el)
  }
  for (const { record, valid } of awards) {
    const el = document.createElement('article')
    el.innerHTML = `<h3>${esc(lessons.get(record.assessment)?.title || record.assessment)} · ${valid ? 'Signature valid' : 'Revoked or invalid'}</h3>
    <small>${esc(record.review)}</small><div class="row"><button class="btn">Save record</button>
    ${valid && me.teacher ? '<button class="btn revoke">Revoke</button>' : ''}</div>`
    el.querySelector('button').onclick = () => {
      const a = document.createElement('a')
      a.href = URL.createObjectURL(new Blob([JSON.stringify(record)], { type: 'application/json' }))
      a.download = 'Hall-Pass-demo.json'
      a.click()
      setTimeout(() => URL.revokeObjectURL(a.href), 5000)
    }
    if (el.querySelector('.revoke'))
      el.querySelector('.revoke').onclick = () => {
        if (confirm('Permanently revoke this demo record?'))
          send('withdraw', { record }, 'Record revoked.')
      }
    $('#records').append(el)
  }
  $('#verify').onchange = (e) =>
    action(async () => {
      const file = e.target.files[0]
      if (!file || file.size > 8192) throw Error('Choose a demo record file.')
      message(
        (await api('verify', { record: JSON.parse(await file.text()) }))
          ? 'Valid local demo signature.'
          : 'Revoked or invalid record.',
      )
    })
}
export async function sharing({ panel, $, api, esc, render, action, current, message }) {
  const { viewers, summaries } = await api('summary')
  if (!current()) return
  panel.innerHTML = `<h1>Sharing</h1><p>Share your alias and the number of lessons marked practiced in your account. Notes, drafts and grades stay private. Anyone with your single-use code can accept. A code does not verify guardianship.</p>
  <div class="grid"><article><h2>Share a summary</h2>
    <button id="invite" class="btn">Create 10-minute code</button><output id="code"></output>
    <h3>Who can see my count</h3><div id="viewers"></div></article>
    <article><h2>View a summary</h2><form id="accept"><label>Invitation code<input name="code" required autocomplete="off"></label>
    <button class="btn">Accept invitation</button></form>
    ${summaries.map((s) => `<p>${esc(s.learner)} · ${s.practiced} practiced</p>`).join('')}</article></div>
    <button class="btn" id="refresh">Refresh sharing</button>`
  $('#invite').onclick = () =>
    action(async () => {
      const code = await api('invite')
      if (current()) $('#code').textContent = ' ' + code
    })
  $('#accept').onsubmit = (e) => {
    e.preventDefault()
    action(async () => {
      await api('accept', { code: e.target.elements.code.value.trim() })
      await render()
    })
  }
  $('#refresh').onclick = () => action(render)
  if (!viewers.length) $('#viewers').textContent = 'Only you'
  for (const viewer of viewers) {
    const b = document.createElement('button')
    b.className = 'btn'
    b.textContent = 'Remove ' + viewer
    b.onclick = () =>
      action(async () => {
        await api('remove', { viewer })
        await render()
        message('Access removed.')
      })
    $('#viewers').append(b)
  }
}
