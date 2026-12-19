window.HallPass.register('/account.js', signal => {
  const { profile, paintProfile, practice, studyPlan, showPaths, icon } = window.HallPass
  const $ = (selector) => document.querySelector(selector)
  const actor = document.body.dataset.actor
  const device = $('[data-device-data]')
  if (device && actor) {
    import('/device-data.js').then(({bindDeviceData}) => {
      if (!signal?.aborted) bindDeviceData(device, actor, signal)
    }).catch(() => { device.hidden = true })
  }
  const form = $('#preferences')
  if (form) {
    const fields = form.elements
    const submit = form.querySelector('.btn-primary')
    const status = form.querySelector('.setting-actions [role=status]')
    const { photoKey } = window.HallPass
    const photo = $('#photo')
    const choose = $('#choose-photo')
    const reset = $('#reset-photo')
    const message = $('#photo-status')
    try {
      reset.hidden = !localStorage.getItem(photoKey)
    } catch {}
    choose.onclick = () => photo.click()
    reset.onclick = () => {
      try {
        localStorage.removeItem(photoKey)
        reset.hidden = true
        paintProfile()
        message.textContent = 'Default photo restored.'
      } catch {
        message.textContent = 'Check your browser storage settings and try again.'
      }
    }
    photo.onchange = async () => {
      const file = photo.files[0]
      if (!file) return
      photo.value = ''
      if (!['image/jpeg', 'image/png', 'image/webp'].includes(file.type) || file.size > 5 * 1024 * 1024) {
        message.textContent = 'Choose a JPEG, PNG or WebP image up to 5 MB.'
        return
      }
      choose.disabled = reset.disabled = true
      try {
        const image = await createImageBitmap(file)
        const side = Math.min(image.width, image.height)
        const canvas = document.createElement('canvas')
        canvas.width = canvas.height = 192
        canvas
          .getContext('2d')
          .drawImage(image, (image.width - side) / 2, (image.height - side) / 2, side, side, 0, 0, 192, 192)
        image.close()
        localStorage.setItem(photoKey, canvas.toDataURL('image/jpeg', 0.9))
        paintProfile()
        reset.hidden = false
        message.textContent = 'Photo saved in this browser.'
      } catch {
        message.textContent = 'Couldn’t save that photo. Try another image or check browser storage.'
      } finally {
        choose.disabled = reset.disabled = false
      }
    }
    const deskKey = window.hpKey('hallpass.desk.v1')
    const readingKey = window.hpKey('hallpass.reading.large')
    fields.displayName.value = profile.displayName
    let baseline
    const edited = name => fields[name].value !== baseline[name]
    function updateSubmit() {
      submit.disabled = fields.displayName.disabled ||
        (fields.displayName.value.trim() === profile.displayName && !Object.keys(baseline).some(edited))
    }
    function refreshPreferences() {
      const plan = studyPlan()
      const latest = { goal: String(window.hpStudyGoal(plan.goal)), minutes: String(plan.minutes ?? 10), size: '0' }
      try {
        if (localStorage.getItem(readingKey) === '1') latest.size = '1'
      } catch {}
      // Update untouched controls only. A local edit stays pending until
      // saved or until the other device sends the same value.
      for (const name of Object.keys(latest)) {
        if (!baseline || !edited(name)) fields[name].value = latest[name]
      }
      baseline = latest
      updateSubmit()
    }
    refreshPreferences()
    addEventListener('hp-cloud-change', refreshPreferences, {signal})
    form.oninput = (event) => {
      if (event.target === photo) return
      status.textContent = ''
      updateSubmit()
      fields.displayName.setCustomValidity(fields.displayName.value.trim() ? '' : 'Enter a display name.')
    }
    form.onsubmit = async (event) => {
      event.preventDefault()
      if (submit.disabled) return
      submit.disabled = true
      const displayName = fields.displayName.value.trim()
      status.textContent = 'Saving…'
      if (displayName !== profile.displayName) {
        fields.displayName.disabled = true
        try {
          const response = await fetch('/api/profile', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ displayName, actor }),
          })
          if ([401, 409].includes(response.status)) {
            window.hpRequireSignIn()
            submit.disabled = false
            status.textContent = 'Sign in to this profile, then save your changes here.'
            return
          }
          if (!response.ok) throw Error()
          const saved = await response.json().catch(() => ({}))
          profile.displayName = saved.displayName
          fields.displayName.value = profile.displayName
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
        // Storage can be newer than the form while a profile save is in flight.
        const changes = ['goal', 'minutes'].filter(edited)
        if (changes.length) {
          const desk = JSON.parse(localStorage.getItem(deskKey)) || {}
          desk.plan = { ...desk.plan }
          for (const name of changes) desk.plan[name] = Number(fields[name].value)
          localStorage.setItem(deskKey, JSON.stringify(desk))
        }
        if (edited('size')) localStorage.setItem(readingKey, fields.size.value)
        refreshPreferences()
        status.textContent = 'Changes saved'
        submit.disabled = true
      } catch {
        status.textContent = 'Study preferences couldn’t be saved. Check your browser storage settings.'
        submit.disabled = false
      }
    }
    return
  }

  const joinedAt = profile.createdAt ? new Date(profile.createdAt) : null
  $('#joined').textContent =
    joinedAt && !Number.isNaN(joinedAt.valueOf())
      ? 'Joined ' +
        joinedAt.toLocaleDateString(undefined, {
          month: 'long',
          year: 'numeric',
        })
      : 'Hall Pass Cloud account'
  function renderWeek(state, goal) {
    const today = new Date()
    const { week, todayIndex } = window.hpStudyWeek(state, today)
    const count = week.filter(Boolean).length
    const days = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].map((name, i) => {
      const date = new Date(today)
      date.setDate(date.getDate() + i - todayIndex)
      const active = week[i]
      const current = i === todayIndex
      return `<div ${current ? 'aria-current="date"' : ''} class="${active ? 'studied' : ''}" aria-label="${name}${current ? ', today' : ''}${active ? ', practiced' : ''}">${name}<span>${active ? icon('check') : date.getDate()}</span></div>`
    })
    return `<div class="week-title">${icon('week')}This week</div>
      <div class="day-total"><b>${count}</b> of ${goal} ${goal === 1 ? 'study day' : 'study days'}</div>
      <div class="days">${days.join('')}</div>`
  }
  function refreshWeek() {
    const goal = window.hpStudyGoal(studyPlan().goal)
    $('#profile-week').innerHTML = renderWeek(practice(), goal)
    $('#goal-link').textContent = goal + (goal === 1 ? ' day' : ' days')
  }
  refreshWeek()
  addEventListener('hp-cloud-change', refreshWeek, {signal})
  window.hpWatchStudyDay(refreshWeek, signal)
  window.HallPass.marketplace(signal)
    .then((paths) => {
      if (signal.aborted) return
      showPaths(window.hpLibrary.installed(paths))
      const p = practice()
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
      if (signal.aborted) return
      $('#recent').textContent = 'Couldn’t load your study activity. Reload this page to try again.'
      $('#completed').textContent = $('#draft-count').textContent = '—'
    })
})
