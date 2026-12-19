import { transfer } from './transfer.js'
import { classroom, sharing } from './school.js'

const $ = (selector) => document.querySelector(selector)
const panel = $('#panel')
const message = (text) => {
  $('#status').textContent = text
}
const esc = (value) =>
  String(value)
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
const key = window.hpKey('hallpass.practice.v1')
const desk = window.hpKey('hallpass.desk.v1')
const data = () => JSON.parse(localStorage.getItem(key) || '{}')
const mine = () => JSON.parse(localStorage.getItem(desk) || '{}')
const save = (value) => localStorage.setItem(desk, JSON.stringify(value))
const read = () => localStorage.getItem(window.hpKey('hallpass.reading.large')) === '1'
let me, paths, lessons
const lessonLink = (id) => '/learn?id=' + encodeURIComponent(id)
const action = async (fn) => {
  message('')
  try {
    await fn()
  } catch (e) {
    message(e.message || 'Check your connection and try again.')
  }
}
async function api(op, body = {}) {
  const r = await fetch('/api/' + op, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ ...body, expectedActor: me?.name }),
  })
  if (r.status === 401) {
    location.replace('/')
    throw Error('Your session changed. Sign in again.')
  }
  if (r.status === 409)
    throw new Error('This item changed elsewhere. Refresh to compare both copies. Your local work is safe.')
  if (!r.ok) throw new Error('Could not save. Check your details or refresh to see recent changes.')
  return r.json()
}
const account = () => {
  const b = $('#account')
  b.disabled = false
  b.textContent = me ? me.name : 'Sign in'
  b.onclick = () => {
    location.hash = 'account'
  }
}
function auth() {
  if (me) {
    panel.innerHTML = `<h1>${esc(me.name)}</h1><p>${me.teacher ? 'Teacher' : 'Personal'} account on this computer. Signing out ends your session. This browser keeps local work unless you clear it.</p>
    <div class="row"><button class="btn-primary" id="out">Sign out</button><button class="btn" id="clear">Clear browser work</button></div>`
    $('#out').onclick = () =>
      action(async () => {
        await api('logout')
        window.hpSession?.postMessage({ type: 'logout', actor: me.name })
        location.replace('/')
      })
    $('#clear').onclick = () => {
      if (
        confirm('Delete all browser practice, drafts, notes and settings here? Account copies stay intact.')
      ) {
        for (const k of [key, key + '.corrupt-backup', desk, window.hpKey('hallpass.reading.large')])
          localStorage.removeItem(k)
        message('Local work cleared.')
      }
    }
  }
}
const options = (list, current) =>
  list
    .map(
      ([v, t]) =>
        `<option value="${esc(v)}" ${String(v) === String(current) ? 'selected' : ''}>${esc(t)}</option>`,
    )
    .join('')
const field = (label, name, choices, current) =>
  `<label>${label}<select class="picker" name="${name}">${options(choices, current)}</select></label>`
function today() {
  const p = data(),
    d = mine()
  const plan = d.plan || {
    path: lessons.get(p.last)?.path.slug || paths[0].slug,
    level: 'new',
    minutes: 10,
    goal: 3,
  }
  const path = paths.find((m) => m.slug === plan.path) || paths[0]
  const access = window.hpAccess([path], p)
  const next = [...access].find(([, entry]) => !entry.done && !entry.required)
  const lesson = lessons.get(next?.[0] || (access.has(p.last) ? p.last : access.keys().next().value))
  panel.innerHTML = `<h1>Today</h1>
    <p><a href="/curriculum?path=${encodeURIComponent(path.slug)}">${esc(path.title)}</a> · ${Number(plan.minutes)} min</p>
    <div class="row">
      ${lesson ? `<a class="btn-primary" href="${lessonLink(lesson.id)}">${next ? 'Study' : 'Review'} ${esc(lesson.title)}</a>` : ''}
      <button class="btn" id="edit-plan">Edit study plan</button>
    </div>
    <article><h2>Study plan</h2>
    <form id="plan">
    ${field(
      'Learning path',
      'path',
      paths.map((m) => [m.slug, m.title]),
      path.slug,
    )}
    ${field(
      'Experience',
      'level',
      [
        ['new', 'Start with the basics'],
        ['familiar', 'Let me try first'],
      ],
      plan.level,
    )}
    <div class="grid">${field(
      'Focus time',
      'minutes',
      [10, 20, 30].map((n) => [n, n + ' min']),
      plan.minutes,
    )}
    ${field(
      'Weekly goal',
      'goal',
      Array.from({ length: 7 }, (_, i) => [i + 1, i + 1 + (i ? ' days' : ' day')]),
      plan.goal,
    )}</div>
    <button class="btn">Save plan</button></form>
    ${d.medals !== undefined ? `<small>${Number(d.medals)} medals in your desktop snapshot</small>` : ''}
    </article>`
  $('#edit-plan').onclick = () => {
    $('#plan').scrollIntoView({ block: 'center' })
    $('#plan select').focus({ preventScroll: true })
  }
  $('#plan').onsubmit = (e) => {
    e.preventDefault()
    const form = Object.fromEntries(new FormData(e.target))
    action(() => {
      save({ ...mine(), plan: { ...form, goal: +form.goal, minutes: +form.minutes } })
      today()
      message('Study plan saved on this device.')
      $('#edit-plan').focus()
      window.scrollTo(0, 0)
    })
  }
}
function notebook(id) {
  const d = mine(),
    p = data(),
    l = lessons.get(id) || lessons.get(p.last) || lessons.values().next().value
  const saved = [...lessons.values()].filter((x) => d.notes?.[x.id] || d.saved?.[x.id] || p.drafts?.[x.id])
  panel.innerHTML = `<h1>Notebook</h1><div class="grid"><article><h2>${esc(l.title)}</h2>
    <label>Private lesson note<textarea id="note" maxlength="20000">${esc(d.notes?.[l.id] || '')}</textarea></label>
    <label class="row"><input style="width:auto" id="save" type="checkbox" ${d.saved?.[l.id] ? 'checked' : ''}> Bookmark lesson</label>
    <div class="row"><button class="btn-primary" id="write">Save changes</button><a class="btn" href="${lessonLink(l.id)}">Open lesson</a></div></article>
    <article><h2>Saved lessons</h2>${saved.map((x) => `<a class="line" href="#notes/${x.id}">${esc(x.title)}<span>${p.drafts?.[x.id] ? 'Draft' : 'Open'} →</span></a>`).join('') || '<p>Open a lesson, then come back here to add a note or bookmark.</p>'}</article></div>`
  $('#write').onclick = () =>
    action(() => {
      const current = mine()
      ;(current.notes ??= {})[l.id] = $('#note').value
      ;(current.saved ??= {})[l.id] = $('#save').checked
      save(current)
      notebook(l.id)
      message('Saved in this browser.')
    })
}
let version = 0
async function render() {
  const generation = ++version
  const [page, id] = (location.hash.slice(1) || 'today').split('/')
  if (page !== 'today') $('#hp-context').replaceChildren()
  for (const a of document.querySelectorAll('#hp-nav > a')) {
    if (a.hash === '#' + page) a.setAttribute('aria-current', 'page')
    else a.removeAttribute('aria-current')
  }
  panel.replaceChildren()
  const ctx = {
    panel,
    $,
    api,
    lessons,
    esc,
    me,
    action,
    message,
    lessonLink,
    key,
    desk,
    data,
    mine,
    save,
    read,
    options,
    render,
    current: () => generation === version,
  }
  if (page === 'sync') await transfer(ctx)
  else if (page === 'notes') notebook(id)
  else if (page === 'account' || (!me && ['class', 'sharing'].includes(page))) auth()
  else if (page === 'class') await classroom(ctx)
  else if (page === 'sharing') await sharing(ctx)
  else today()
  if (ctx.current()) panel.focus({ preventScroll: true })
}
action(async () => {
  paths = await (await fetch('/data/catalog.json')).json()
  lessons = new Map()
  for (const path of paths)
    for (const course of path.courses)
      for (const c of course.chapters) for (const l of c.lessons) lessons.set(l.id, { ...l, path, course })
  me = await api('me')
  if (me.name !== document.body.dataset.actor) return location.replace('/')
  account()
  window.onhashchange = () => {
    window.scrollTo(0, 0)
    action(render)
  }
  window.addEventListener('pageshow', (e) => {
    if (e.persisted) location.reload()
  })
  await render()
})
