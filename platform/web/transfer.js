// A local file is a third candidate, never an implicit replacement or upload.
function snapshot({ data, mine, read, lessons }) {
  const p = data(),
    d = mine(),
    out = new Map()
  const add = (kind, id, body) => out.set(kind + '/' + id, body)
  for (const [id, l] of lessons) {
    if (p.drafts?.[id]) add('draft', id, p.drafts[id])
    if (d.notes?.[id]) add('note', id, d.notes[id])
    if (d.saved?.[id]) add('bookmark', id, true)
    if (p.missed?.[id]) add('progress', id, { status: 'retry', revision: p.missed[id] })
    else if (p.completed?.includes(id) && p.versions?.[id])
      add('progress', id, {
        status: p.statuses?.[id]?.status || 'practiced',
        at: p.statuses?.[id]?.at || null,
        revision: p.versions[id],
      })
  }
  if (lessons.has(p.last)) add('resume', 'study', p.last)
  if (d.plan) add('plan', 'study', d.plan)
  if (d.medals !== undefined) add('medals', 'study', d.medals)
  if (localStorage.getItem(window.hpKey('hallpass.reading.large')) !== null) add('reading', 'study', read())
  return out
}
function fromFile(file, { lessons, mine }) {
  if (file.format !== 'hall-pass.practice/1' || !Array.isArray(file.lessons))
    throw Error('Choose a Hall Pass practice file.')
  const items = new Map()
  let skipped = 0,
    resume
  for (const row of file.lessons) {
    const l = lessons.get(row.lesson)
    if (
      !l ||
      row.module !== l.path.id ||
      row.version !== l.path.version ||
      row.exercise !== l.exerciseId
    ) {
      skipped++
      continue
    }
    if (typeof row.note === 'string') items.set('note/' + l.id, row.note)
    if (row.bookmark === true) items.set('bookmark/' + l.id, true)
    if (row.practiced === true)
      items.set('progress/' + l.id, { status: 'practiced', revision: l.revision, at: null })
    if (typeof row.draft === 'string')
      items.set('draft/' + l.id, {
        exerciseId: l.exerciseId,
        revision: l.revision,
        text: row.draft,
        savedAt: null,
      })
    if (row.resume) {
      resume = l
      items.set('resume/study', l.id)
    }
  }
  if (Number.isInteger(file.medals) && file.medals >= 0) items.set('medals/study', file.medals)
  if (typeof file.large === 'boolean') items.set('reading/study', file.large)
  const plan = mine().plan
  if (Number.isInteger(file.goal) && file.goal > 0 && file.goal <= 7)
    items.set('plan/study', {
      minutes: 10,
      level: 'new',
      ...plan,
      path: resume?.path.slug || plan?.path || 'general',
      goal: file.goal,
    })
  return { items, skipped }
}
function restore(ctx, name, body) {
  const { lessons, data, mine, key, save } = ctx
  const [kind, id] = name.split('/'),
    l = lessons.get(id)
  const d = mine(),
    p = data()
  if (kind === 'reading') return localStorage.setItem(window.hpKey('hallpass.reading.large'), body ? '1' : '0')
  if (kind === 'medals' || kind === 'plan') {
    if (kind === 'plan' && ![...lessons.values()].some((l) => l.path.slug === body.path))
      throw Error('This path is unavailable.')
    d[kind] = body
    save(d)
    return
  }
  if (kind === 'resume') {
    if (!lessons.has(body)) throw Error('Lesson unavailable.')
    p.last = body
  } else if (!l) throw Error('Lesson unavailable.')
  else if (kind === 'note' || kind === 'bookmark') {
    const group = kind === 'note' ? 'notes' : 'saved'
    ;(d[group] ??= {})[id] = body
    save(d)
    return
  } else {
    if (body.revision !== l.revision)
      throw Error('This exercise changed. Keep the original copy for reference.')
    if (kind === 'draft') {
      if (body.exerciseId !== l.exerciseId) throw Error('Exercise mismatch.')
      ;(p.drafts ??= {})[id] = body
    } else if (body.status === 'retry') {
      ;(p.missed ??= {})[id] = l.revision
    } else {
      if (p.missed) delete p.missed[id]
      ;(p.versions ??= {})[id] = l.revision
      ;(p.statuses ??= {})[id] = { status: body.status, at: body.at || null }
      p.completed = [...new Set([...(p.completed || []), id])]
    }
  }
  localStorage.setItem(key, JSON.stringify(p))
}
const equal = (a, b) =>
  JSON.stringify(a, a && typeof a === 'object' ? Object.keys(a).sort() : null) ===
  JSON.stringify(b, b && typeof b === 'object' ? Object.keys(b).sort() : null)
export async function transfer(ctx) {
  const { panel, $, me, api, esc, action, lessons, lessonLink, message, current } = ctx
  const remote = new Map()
  let file = new Map(),
    page = 0
  if (me) for (const row of await api('list')) remote.set(row.kind + '/' + row.key, row)
  if (!current()) return
  panel.innerHTML = `<h1>Transfer practice</h1><p>Choose one record at a time. An account copy stays separate until you bring it into this browser. Practice never counts as teacher approval.</p>
  <article><h2>From Hall Pass on Mac</h2><p>On your profile, choose Save practice file. Preview it here without uploading it.</p>
  <label>Practice file<input type="file" id="file" accept=".json"></label></article>
  <details><summary>Take browser work back to Mac</summary><p>Save a private file of all compatible local drafts, notes and bookmarks. Choose Import practice on your Mac profile. Desktop credit stays separate.</p><button class="btn" id="download">Save practice file</button></details>
  ${me ? `<p>Comparing with ${esc(me.name)} · <button class="btn" id="refresh">Refresh</button></p>` : '<a href="#account">Sign in to compare account copies →</a>'}
  <button class="btn" id="importAll" hidden>Add missing file records to this browser</button><label>Find a record<input id="search" type="search" placeholder="Lesson or record type"></label><div id="records"></div>`
  $('#download').onclick = () =>
    action(() => {
      const p = ctx.data(),
        d = ctx.mine(),
        rows = []
      for (const [id, l] of lessons) {
        const draft = p.drafts?.[id],
          note = d.notes?.[id],
          bookmark = d.saved?.[id]
        const text =
          draft?.exerciseId === l.exerciseId && draft.revision === l.revision ? draft.text : null
        if (text != null || note || bookmark)
          rows.push({
            module: l.path.id,
            version: l.path.version,
            exercise: l.exerciseId,
            lesson: id,
            draft: text,
            note,
            bookmark,
          })
      }
      if (!rows.length) throw Error('No compatible drafts, notes or bookmarks to save.')
      const a = document.createElement('a')
      a.download = 'Hall-Pass-practice.json'
      a.href = URL.createObjectURL(
        new Blob([JSON.stringify({ format: 'hall-pass.practice/1', lessons: rows })], {
          type: 'application/json',
        }),
      )
      a.click()
      setTimeout(() => URL.revokeObjectURL(a.href), 5000)
    })
  const show = (body) =>
    body == null
      ? 'No copy'
      : typeof body === 'object'
        ? JSON.stringify(body, null, 2)
        : String(body)
  $('#importAll').onclick = () =>
    action(() => {
      const local = snapshot(ctx)
      let added = 0
      for (const [name, body] of file) {
        if (!local.has(name)) {
          restore(ctx, name, body)
          added++
        }
      }
      draw()
      message(added + ' missing records added. Existing records are unchanged.')
    })
  const draw = () => {
    const local = snapshot(ctx)
    const missing = [...file.keys()].filter((name) => !local.has(name)).length
    $('#importAll').hidden = !missing
    $('#importAll').textContent = 'Add ' + missing + ' missing file records to this browser'
    const list = $('#records')
    list.replaceChildren()
    const entries = [...new Set([...file.keys(), ...local.keys(), ...remote.keys()])].filter(
      (name) => {
        const id = name.split('/')[1]
        return (
          (file.has(name) || local.has(name) || remote.get(name)?.body != null) &&
          (name + ' ' + (lessons.get(id)?.title || ''))
            .toLowerCase()
            .includes($('#search').value.toLowerCase())
        )
      },
    )
    if (!entries.length) {
      list.textContent = 'No matching records yet.'
      return
    }
    if (page * 10 >= entries.length) page = 0
    for (const name of entries.slice(page * 10, page * 10 + 10)) {
      const [kind, key] = name.split('/'),
        l = lessons.get(key)
      const a = local.get(name),
        b = remote.get(name),
        c = file.get(name)
      const same = equal(a, b?.body)
      const el = document.createElement('details')
      el.innerHTML = `<summary>${esc(kind[0].toUpperCase() + kind.slice(1))} · ${esc(l?.title || key)}${same && a != null ? ' · In sync' : b?.body != null && a != null ? ' · Copies differ' : ''}</summary>
      <div class="grid"><div>Browser<pre>${esc(show(a))}</pre></div>${me ? `<div>Account<pre>${esc(show(b?.body))}</pre></div>` : ''}</div>
      ${c !== undefined ? `<div>File<pre>${esc(show(c))}</pre></div>` : ''}
      <div class="row">${l ? `<a class="btn" href="${lessonLink(key)}">Open lesson</a>` : ''}</div>`
      const add = (label, fn) => {
        const btn = document.createElement('button')
        btn.className = 'btn'
        btn.textContent = label
        btn.onclick = () =>
          action(async () => {
            if (!equal(snapshot(ctx).get(name), a))
              throw Error('This browser changed. Refresh before replacing anything.')
            btn.disabled = true
            try {
              if ((await fn()) && current()) {
                draw()
                message('Saved · ' + label)
              }
            } finally {
              btn.disabled = false
            }
          })
        el.querySelector('.row').append(btn)
      }
      const take = (body) => {
        if (a != null && !confirm('Replace the browser copy shown here?')) return false
        restore(ctx, name, body)
        return true
      }
      if (c != null && !equal(a, c)) add('Use file on this device', () => take(c))
      if (b?.body != null && !same) add('Use account copy', () => take(b.body))
      const upload = async (body) => {
        if (
          b?.body != null &&
          !confirm(
            body === null ? 'Remove this account copy?' : 'Replace the account copy shown here?',
          )
        )
          return false
        const result = await api('put', {
          kind,
          key,
          body,
          base: b?.revision || 0,
          token: crypto.randomUUID(),
        })
        remote.set(name, { body, revision: result.revision })
        return true
      }
      if (me && a != null && !same) add('Save to account', () => upload(a))
      if (b?.body != null) add('Remove account copy', () => upload(null))
      list.append(el)
    }
    for (const [label, step] of [
      ['Previous', -1],
      ['Next', 1],
    ]) {
      if ((page + step) * 10 < 0 || (page + step) * 10 >= entries.length) continue
      const b = document.createElement('button')
      b.className = 'btn'
      b.textContent = label
      b.onclick = () => {
        page += step
        draw()
        $('#search').focus()
      }
      list.append(b)
    }
  }
  $('#search').oninput = () => {
    page = 0
    draw()
  }
  if (me) $('#refresh').onclick = () => action(ctx.render)
  $('#file').onchange = (e) =>
    action(async () => {
      file.clear()
      draw()
      const selected = e.target.files[0]
      if (!selected || selected.size > 16 * 1024 * 1024)
        throw Error('Choose a practice file up to 16 MB.')
      const result = fromFile(JSON.parse(await selected.text()), ctx)
      if (!current()) return
      file = result.items
      page = 0
      $('#search').value = ''
      draw()
      message(
        file.size + ' records to preview. ' + result.skipped + ' incompatible lessons skipped.',
      )
    })
  draw()
}
