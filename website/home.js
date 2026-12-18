window.HallPass.register('/home.js', signal => {
  const dialog = document.querySelector('dialog[aria-label="Desktop tour preview"]')
  const viewer = dialog.querySelector('#viewer')
  const preview = document.querySelector('#enlarge')
  const image = preview.querySelector('img')
  const steps = document.querySelectorAll('.steps button')
  steps.forEach(step => step.onclick = () => {
    steps.forEach(b => b.setAttribute('aria-pressed', b === step))
    image.src = preview.href = '/media/' + step.dataset.page + '.png'
    image.alt = 'Hall Pass desktop · ' + step.firstChild.textContent
    if (matchMedia('(max-width:800px)').matches) {
      preview.scrollIntoView({block:'center'})
    }
  })
  preview.onclick = event => {
    event.preventDefault()
    const detail = new Image()
    detail.src = image.src
    detail.alt = image.alt
    viewer.replaceChildren(detail)
    dialog.showModal()
  }
  document.querySelector('#watch').onclick = event => {
    event.preventDefault()
    const video = document.createElement('video')
    video.src = event.currentTarget.href
    video.controls = video.playsInline = true
    viewer.replaceChildren(video)
    dialog.showModal()
    video.play().catch(() => {})
  }
  dialog.onclose = () => viewer.replaceChildren()
  dialog.onclick = event => {if (event.target === dialog) dialog.close()}

  const dashboard = document.getElementById('dashboard')
  window.HallPass.marketplace(signal).then(catalog=>{
    if (signal.aborted) return
    const refresh = () => {
      const tab = dashboard.querySelector('.dashboard-tabs [aria-pressed=true]')?.textContent
      window.HallPass.dashboard(catalog,window.HallPass.practice())
      if (tab) [...dashboard.querySelectorAll('.dashboard-tabs button')].find(b => b.textContent === tab)?.click()
    }
    refresh()
    window.hpWatchStudyDay(refresh, signal)
    addEventListener('hp-cloud-change', refresh, {signal})
  }).catch(()=>{
    dashboard.innerHTML='<h1>Study dashboard</h1><p>Couldn’t open the lesson index. <a href="/dashboard">Try again</a> or <a href="/desktop">study offline on your Mac</a>.</p>'
  })
})
