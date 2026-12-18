window.HallPass.register('/account.js', signal => {
  const { profile, paintProfile, practice, studyPlan, showPaths, week } = window.HallPass
  const $ = (selector) => document.querySelector(selector)
  const actor = document.body.dataset.actor
  const device = $('[data-device-data]')
  if (device && actor) {
    import('/device-data.js').then(({bindDeviceData}) => {
      if (!signal?.aborted) bindDeviceData(device, actor, signal)
    }).catch(() => { device.hidden = true })
  }
  const plan = studyPlan()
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
    fields.goal.value = plan.goal ?? 0
    fields.minutes.value = plan.minutes ?? 10
    try {
      fields.size.value = localStorage.getItem(readingKey) === '1' ? '1' : '0'
    } catch {}
    form.oninput = (event) => {
      if (event.target === photo) return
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
  const joinedAt = profile.createdAt ? new Date(profile.createdAt) : null
  $('#joined').textContent =
    joinedAt && !Number.isNaN(joinedAt.valueOf())
      ? 'Joined ' +
        joinedAt.toLocaleDateString(undefined, {
          month: 'long',
          year: 'numeric',
        })
      : 'Hall Pass Cloud account'
  $('#profile-week').innerHTML = week(p, plan.goal)
  $('#goal-link').textContent = plan.goal ? plan.goal + (plan.goal === 1 ? ' day' : ' days') : 'Set goal'
  window.HallPass.marketplace(signal)
    .then((paths) => {
      if (signal.aborted) return
      showPaths(window.hpLibrary.installed(paths))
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
