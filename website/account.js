;(() => {
  const { profile, paintProfile, practice, studyPlan, showPaths, week } = window.HallPass
  const $ = (selector) => document.querySelector(selector)
  const plan = studyPlan()
  const form = $('#preferences')
  if (form) {
    const fields = form.elements
    const submit = form.querySelector('button')
    const status = form.querySelector('[role=status]')
    const deskKey = window.hpKey('hallpass.desk.v1')
    const readingKey = window.hpKey('hallpass.reading.large')
    fields.displayName.value = profile.name
    fields.goal.value = plan.goal ?? 0
    fields.minutes.value = plan.minutes ?? 10
    try {
      fields.size.value = localStorage.getItem(readingKey) === '1' ? '1' : '0'
    } catch {}
    form.oninput = () => {
      status.textContent = ''
      submit.disabled = false
      fields.displayName.setCustomValidity(fields.displayName.value.trim() ? '' : 'Enter a display name.')
    }
    form.onsubmit = async (event) => {
      event.preventDefault()
      if (submit.disabled) return
      submit.disabled = true
      const displayName = fields.displayName.value.trim()
      status.textContent = 'Saving…'
      if (displayName !== profile.name) {
        fields.displayName.disabled = true
        try {
          const response = await fetch('/api/profile', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ displayName, actor: document.body.dataset.actor }),
          })
          if ([401, 409].includes(response.status)) return location.reload()
          if (!response.ok) throw Error()
          profile.name = (await response.json()).displayName
          fields.displayName.value = profile.name
          paintProfile()
        } catch {
          status.textContent = 'Couldn’t save your name. Check your connection and try again.'
          submit.disabled = false
          return
        } finally {
          fields.displayName.disabled = false
        }
      }
      try {
        const desk = JSON.parse(localStorage.getItem(deskKey)) || {}
        desk.plan = { ...desk.plan, goal: Number(fields.goal.value), minutes: Number(fields.minutes.value) }
        localStorage.setItem(deskKey, JSON.stringify(desk))
        localStorage.setItem(readingKey, fields.size.value)
        status.textContent = 'Changes saved'
        submit.disabled = true
      } catch {
        status.textContent = 'Study preferences couldn’t be saved. Check your browser storage settings.'
        submit.disabled = false
      }
    }
    return
  }

  const p = practice()
  $('#joined').textContent =
    'Joined ' +
    new Date(profile.createdAt).toLocaleDateString(undefined, {
      month: 'long',
      year: 'numeric',
    })
  $('#profile-week').innerHTML = week(p, plan.goal)
  $('#goal-link').textContent = plan.goal ? plan.goal + (plan.goal === 1 ? ' day' : ' days') : 'Set goal'
  fetch('/data/catalog.json')
    .then((response) => response.json())
    .then((paths) => {
      showPaths(paths)
      const lessons = paths.flatMap((path) =>
        path.courses.flatMap((course) => course.chapters.flatMap((chapter) => chapter.lessons)),
      )
      const passed = new Set(Array.isArray(p.completed) ? p.completed : [])
      $('#completed').textContent = lessons.filter(
        (l) => passed.has(l.id) && (!p.versions?.[l.id] || p.versions[l.id] === l.revision),
      ).length
      $('#draft-count').textContent = lessons.filter(
        (l) => p.drafts?.[l.id]?.revision === l.revision && p.drafts[l.id].exerciseId === l.exerciseId,
      ).length
      const last = lessons.find((l) => l.id === p.last)
      $('#recent').textContent = last?.title || 'Choose a lesson to start practicing.'
      if (last) {
        $('#resume').href = '/learn?id=' + encodeURIComponent(last.id)
        $('#resume').textContent = 'Open lesson'
      }
    })
    .catch(() => {
      $('#recent').textContent = 'Couldn’t load your study activity. Reload this page to try again.'
      $('#completed').textContent = $('#draft-count').textContent = '—'
    })
})()
