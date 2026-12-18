;(() => {
  const { icon, showPaths } = window.HallPass
  const pad = (n) => String(n).padStart(2, '0')
  const esc = (s) =>
    String(s)
      .replaceAll('&', '&amp;')
      .replaceAll('<', '&lt;')
      .replaceAll('>', '&gt;')
      .replaceAll('"', '&quot;')
  const lesson = (l) => '/learn?id=' + encodeURIComponent(l.id)
  const chapters = (c) => c.chapters.flatMap((h) => h.lessons)
  const names = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun']

  function week(p, goal) {
    const today = new Date()
    const index = (today.getDay() + 6) % 7
    const stamp = (d) => [d.getFullYear(), pad(d.getMonth() + 1), pad(d.getDate())].join('-')
    const dates = new Set(Array.isArray(p.practiceDays) ? p.practiceDays : [])
    for (const entry of Object.values(p.statuses || {})) {
      if (entry?.at) dates.add(stamp(new Date(entry.at)))
    }
    let count = 0
    const days = names.map((name, i) => {
      const date = new Date(today)
      date.setDate(date.getDate() + i - index)
      const active = i <= index && dates.has(stamp(date))
      if (active) count++
      return `<div ${i === index ? 'aria-current="date"' : ''} class="${active ? 'studied' : ''}" aria-label="${name}${i === index ? ', today' : ''}${active ? ', practiced' : ''}">${name}<span>${active ? icon('check') : date.getDate()}</span></div>`
    })
    return `<div class="week-title">${icon('week')}This week</div>
      <div class="day-total"><b>${count}</b> ${goal ? 'of ' + Number(goal) + (goal === 1 ? ' study day' : ' study days') : count === 1 ? 'study day' : 'study days'}</div>
      <div class="days">${days.join('')}</div>`
  }

  window.HallPass.week = week
  window.HallPass.dashboard = (catalog, p, plan) => {
    const paths = window.hpLibrary.installed(catalog)
    const host = document.getElementById('dashboard')
    if (!paths.length) {
      showPaths([])
      host.innerHTML = `<section class="empty-desk">
        <h1>What would you like to learn?</h1>
        <p>Install a path from the Marketplace to start your library in this browser. Already started on Mac? Install the same path to pick up your synced work.</p>
        <a class="btn-primary" href="/curriculum?marketplace=1">Browse Marketplace ${icon('next')}</a>
      </section>`
      return
    }
    const rows = paths.flatMap((path) =>
      path.courses.flatMap((course) =>
        course.chapters.flatMap((chapter) => chapter.lessons.map((l) => ({ ...l, path, course, chapter }))),
      ),
    )
    const access = window.hpAccess(paths,p)
    const done = l => access.get(l.id).done
    const unlocked = l => !access.get(l.id).required
    const draft = (l) =>
      p.drafts?.[l.id]?.revision === l.revision && p.drafts[l.id].exerciseId === l.exerciseId
    const missed = (l) => p.missed?.[l.id] === l.revision
    const recent = rows.find((l) => l.id === p.last)
    const selection = plan?.path || new URLSearchParams(location.search).get('path')
    const path = paths.find((v) => v.slug === selection) || recent?.path || paths[0]
    const journey = window.hpJourney(paths, p, access, new Date(), path.slug, catalog)
    const { stars, lessons } = journey
    const all = rows.filter((l) => l.path === path)
    const last = recent?.path === path && unlocked(recent) && recent
    const next =
      (last && (!done(last) || draft(last)) && last) ||
      all.find(l => unlocked(l) && missed(l)) ||
      all.find((l) => !done(l)) ||
      all[0]
    const { course, chapter } = next
    const list = chapters(course)
    const current = list.findIndex((l) => l.id === next.id)
    const complete = list.filter(done).length
    const retry = rows.filter(missed)
    const syllabus = '/curriculum?path=' + encodeURIComponent(path.slug)
    const courseLink = (c) => syllabus + '&amp;course=' + encodeURIComponent(c.id)
    const cta = missed(next)
      ? 'Try again'
      : last === next
        ? 'Continue'
        : done(next)
          ? 'Practice again'
          : plan
            ? 'Open lesson'
            : 'Start learning'
    const start = Math.max(0, Math.min(current - 2, list.length - 5))
    const steps = list
      .slice(start, start + 5)
      .map(
        (l, i) =>
          !unlocked(l) ? `<a aria-disabled="true" title="Complete ${esc(access.get(l.id).required.title)} first" aria-label="Lesson ${start+i+1}, locked">${pad(i+start+1)}</a>` :
          `<a href="${lesson(l)}" title="${esc(l.title)}" aria-label="Lesson ${start + i + 1}, ${esc(l.title)}${done(l) ? ', completed' : ''}" ${l.id === next.id ? 'aria-current="step"' : ''} class="${done(l) ? 'finished' : ''}">${done(l) ? icon('check') : l.id === next.id ? icon('play') : ''}${pad(i + start + 1)}</a>`,
      )
    showPaths(paths, path.slug)
    host.innerHTML = `<div class="dashboard-head">
      <div><h1>${plan ? 'Today' : 'Study dashboard'}</h1>
      ${
        recent && unlocked(recent) && recent.path !== path
          ? `<a href="${lesson(recent)}">Resume ${esc(recent.title)} in ${esc(recent.path.title)}</a>`
          : plan
            ? `<p>${Number(plan.minutes)} min focus goal · ${plan.level === 'new' ? 'Reading first' : 'Exercise first'}</p>`
            : `<p>Practice ${rows.length} lessons in your browser or <a href="#tour">study offline on your Mac</a>.</p>`
      }</div>
      ${
        plan
          ? `<button class="btn" id="edit-plan">${icon('target')}Study plan</button>`
          : `<select class="picker" aria-label="Switch learning path" id="switch-path">${paths.map((v) => `<option value="${esc(v.slug)}" ${v === path ? 'selected' : ''}>${esc(v.title)}</option>`).join('')}</select>`
      }
    </div>
    <div class="today-grid">
      <div class="lesson-panel">
        <div class="lesson-copy">
          <div class="lesson-crumb"><a href="${syllabus}">${icon('book')}${esc(path.title)}</a><span>Lesson ${pad(current + 1)} of ${pad(list.length)}</span></div>
          <h2>${esc(next.title)}</h2>
          <div class="lesson-chapter">Chapter ${course.chapters.indexOf(chapter) + 1} · ${esc(chapter.title)}</div>
          <div class="lesson-go"><a class="btn btn-primary" href="${lesson(next)}${plan?.level === 'familiar' ? '#task' : ''}">${icon('arrow')}${cta}</a>
          ${draft(next) ? '<span>Draft available</span>' : ''}</div>
        </div>
        <figure class="orbit">${orbit(list.map(done), current)}<figcaption>${pad(complete)} / ${pad(list.length)} complete</figcaption></figure>
        <div class="lesson-steps" aria-label="Nearby lessons">${steps.join('<i></i>')}</div>
      </div>
      <div class="activity">
        ${week(p, plan?.goal ?? window.HallPass.studyPlan().goal)}
        <div class="daily-stars">
          <div><strong>${window.hpStarSummary(stars)}</strong><span aria-hidden="true">${[0,1,2].map(i => '<i class="' + (i < stars ? 'lit' : '') + '">✦</i>').join('')}</span></div>
          <small>${['Pass or review 3 different lessons.', '2 more lessons to go.', 'One more lesson to go.', 'Come back tomorrow for another 3.'][stars]}</small>
        </div>
        <div class="metric">Lessons practiced <b>${lessons}</b></div>
        <a class="metric" href="/curriculum?retry=1">Retry missed <b>${retry.length} ${icon('next')}</b></a>
      </div>
    </div>
    <div class="dashboard-tabs" role="group" aria-label="Browse your work">
      <button aria-pressed="true">${icon('chapters')}Chapters</button>
      <button aria-pressed="false">${icon('map')}Courses</button>
      <button aria-pressed="false">${icon('target')}Review</button>
      <button aria-pressed="false">${icon('week')}Rewards</button>
    </div><div id="outline"></div>`
    const picker = host.querySelector('#switch-path')
    if (picker)
      picker.onchange = () => {
        window.HallPass.navigate(new URL('?path=' + encodeURIComponent(picker.value), location.href))
      }
    const outline = host.querySelector('#outline')
    function section(title, count, href) {
      return `<div class="outline-title"><h2>${esc(title)}</h2><span>${count}</span><a href="${href}">View syllabus ${icon('next')}</a></div>`
    }
    const tabs = [...host.querySelectorAll('.dashboard-tabs button')]
    function browse(index) {
      tabs.forEach((b, i) => b.setAttribute('aria-pressed', i === index))
      if (index === 3) {
        const { guide, rank, quests, medals, steps: questSteps, suggestion } = journey
        function questAction({ id, hint, label }, style) {
          const target = id && rows.find(l => l.id === id)
          const message = `<p>${esc(hint)}</p>`
          if (!target || !unlocked(target)) return message
          return message + `<a class="btn quest-action ${style}" href="${lesson(target)}#task">
            <span>${esc(target.title)}</span><b>${esc(label)} ${icon('next')}</b></a>`
        }
        const { ranks, tiers } = window.hpRewardRules
        const next = ranks[rank + 1]
        const earned = medals.reduce((n, m) => n + m.earned, 0)
        outline.innerHTML = `<div class="quest-board">
          <section><h2>${esc(guide)} · ${ranks[rank].name}</h2>
            <p>Companion rank ${rank + 1} · ${lessons} lessons passed</p>
            <progress aria-label="Rank progress" value="${lessons - ranks[rank].goal + (next ? 0 : 1)}"
              max="${next ? next.goal - ranks[rank].goal : lessons - ranks[rank].goal + 1}"></progress>
            <p>${next ? next.goal - lessons + ' to go for ' + next.name : 'Highest rank'} · Shared by all guides</p>
            <details><summary>All companion ranks</summary>
              ${ranks.map((r, i) => '<p>' + r.name + ' · ' + r.goal + (r.goal === 1 ? ' lesson' : ' lessons') + (i <= rank ? ' ✓' : '') + '</p>').join('')}
            </details>
            <div data-guide-next>
              <h3>${icon('target')} Next with ${esc(guide)}</h3>
              ${questAction(suggestion, 'btn-primary')}
            </div>
          </section>
          <section><h2>Weekly quests</h2><p>Resets Monday</p>
            ${quests.map((q, i) => `<div data-quest="${i}">
              <h3>${esc(q.title)} · ${q.count}/${q.goal}${q.count === q.goal ? icon('check') : ''}</h3>
              ${questAction(questSteps[i], i === 2 ? 'quest-review' : '')}
            </div>`).join('')}
          </section></div>
          <h2>${earned} / ${medals.length * tiers.length} medals earned</h2>
          <div class="quest-board medal-board">${medals.map(m => `<details>
            <summary>${m.title} · ${m.earned}/${tiers.length}</summary>
            <p>${m.instruction}</p><p>${m.count} ${m.unit}</p>
            ${m.goals.map((goal, i) => '<p>' + tiers[i] + ' · ' + goal + (i < m.earned ? ' ✓ Earned' : ' · ' + (goal - m.count) + ' to go') + '</p>').join('')}
          </details>`).join('')}</div>`
        return
      }
      if (index === 2) {
        outline.innerHTML =
          `<h2>Retry missed</h2>` +
          (retry.length
            ? retry
                .map((l) => {
                  const {required} = access.get(l.id)
                  return `<a class="review-row" href="${lesson(required || l)}">${esc(l.title)}${required ? ' · Complete '+esc(required.title)+' first' : ''}${icon('next')}</a>`
                })
                .join('')
            : '<p>No missed checks. Questions you miss will appear here for another try.</p>')
        return
      }
      const byCourse = index === 1
      const items = byCourse ? path.courses : course.chapters
      outline.innerHTML =
        (byCourse
          ? section(path.title, all.filter(done).length + ' / ' + all.length + ' lessons', syllabus)
          : section(course.title, complete + ' / ' + list.length + ' lessons', courseLink(course))) +
        `<div class="outline-grid">${items
          .map((item, i) => {
            const lessons = byCourse ? chapters(item) : item.lessons
            const n = lessons.filter(done).length
            const active = item === (byCourse ? course : chapter)
            const finished = n === lessons.length
            const target = active ? next : lessons.find((l) => !done(l)) || lessons[0]
            const locked = !unlocked(target)
            return `<a href="${byCourse ? courseLink(item) : lesson(access.get(target.id).required || target)}" ${active ? 'aria-current="true"' : ''}>
            <div>${icon(finished ? 'check' : active ? 'play' : 'book')}${locked ? 'Locked · '+(byCourse ? 'Course' : 'Chapter') : finished ? 'Complete' : active ? 'Current' : byCourse ? 'Course' : 'Chapter'} ${pad(i + 1)}<span>${n} / ${lessons.length}</span></div>
            <strong>${esc(item.title)}</strong><i><span style="width:${(n / lessons.length) * 100}%"></span></i>
          </a>`
          })
          .join('')}</div>`
    }
    tabs.forEach((b, i) => (b.onclick = () => browse(i)))
    browse(0)
  }
  // The same clockwise course dial as src/ui/orbit.rs, with one arc per lesson.
  function orbit(done, current) {
    const step = 360 / done.length
    const arcs = done.map((finished, i) => {
      const color = finished ? '#88dcab' : current === i ? '#ffc27c' : '#666'
      return `<circle r="92" pathLength="360" stroke-dasharray="${0.84 * step} 360" transform="rotate(${step * (i - 0.42) - 90})" stroke="${color}" stroke-width="${finished ? 5 : current === i ? 4 : 1.35}"/>`
    })
    const latitudes = [-57, -49, -36, -20, -2, 17, 34, 48, 57].map((y) => {
      const x = Math.sqrt(61 * 61 - y * y)
      return `<path d="M-${x} ${y} q${x} ${0.26 * x} ${2 * x} 0"/>`
    })
    return `<svg viewBox="0 0 340 218" aria-hidden="true" fill="none">
      <defs>
        <radialGradient id="mist"><stop stop-color="#fff" stop-opacity=".26"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
        <radialGradient id="globe" cx=".28" cy=".21" r=".82"><stop stop-color="#858585"/><stop offset=".46" stop-color="#383838"/><stop offset=".89" stop-color="#0b0b0b"/><stop offset="1" stop-color="#333"/></radialGradient>
        <linearGradient id="grid" x1=".16" x2=".8" y2=".83"><stop stop-color="#fff"/><stop offset=".6" stop-color="#bbb"/><stop offset="1" stop-color="#555"/></linearGradient>
      </defs>
      <g transform="translate(170 109)">
        <ellipse rx="164" ry="108" fill="url(#mist)"/>
        <g stroke="#ddd" stroke-opacity=".23" stroke-width=".7">
          <path d="M-168 0h336M0-109v218" stroke-dasharray="1 4"/>
          <path d="M-164-24h35l23 23M107 0l23 23h35M-147-29v10M145 18v10"/>
          <circle r="102" stroke-dasharray="1 4"/><circle r="81"/><circle r="76" stroke-dasharray="1 3"/>
        </g>
        <g transform="rotate(-20)">
          <ellipse rx="145" ry="23" stroke="#ccc" stroke-opacity=".52"/>
          <circle r="61" fill="url(#globe)" stroke="url(#grid)" stroke-width="1.4"/>
          <g stroke="url(#grid)" stroke-width=".8" opacity=".88">
            ${[11, 30, 46, 56].map((x) => `<ellipse rx="${x}" ry="61"/>`).join('')}
            ${latitudes.join('')}
          </g>
          <path d="M-145 0A145 23 0 0 0 145 0" stroke="#ddd" stroke-width="1.7"/>
          <g fill="#fff"><circle cx="-120" cy="13" r="2.4"/><circle cx="112" cy="14.6" r="2.2"/></g>
        </g>
        ${arcs.join('')}
        <g transform="rotate(${step * current}) translate(0 -92)">
          <circle r="14" fill="#ffc27c" fill-opacity=".13"/>
          <circle r="7" stroke="#ffc27c" stroke-width="1.6" fill="#101010"/>
          <circle r="3.7" fill="#ffc27c"/>
        </g>
      </g>
    </svg>`
  }
})()
