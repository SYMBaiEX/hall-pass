(() => {
  const brand = '<a class="hp-brand" href="/" aria-label="Hall Pass home"><svg aria-hidden="true" viewBox="5 13 90 70"><path fill="currentColor" d="M8 78L26 18H48L42 39H64L70 18H92L74 78H52L58 57H36L30 78Z"/></svg>Hall Pass</a>'
  const repo = 'https://github.com/SYMBaiEX/hall-pass'
  const path = location.pathname.replace(/\.html$/, '').replace(/\/$/, '')
  const links = [['/','Overview'],['/curriculum','Curriculum'],['/desktop','Desktop'],['/certificates','Certificates']]
  const pages = links.map(([href,title])=>'<a href="'+href+'"'+((path||'/')===href?' aria-current="page"':'')+'>'+title+'</a>').join('')
  const header = document.querySelector('#site-header')
  const footer = document.querySelector('#site-footer')
  const study = path==='/learn'
  let resume = false
  try {resume=!!JSON.parse(localStorage.getItem('hallpass.practice.v1'))?.last} catch {}
  header.innerHTML = `<a class="hp-skip" href="#main">Skip to content</a>
  <div class="hp-row wrap">${brand}
    <nav class="hp-nav" id="hp-nav" aria-label="Main">${pages}</nav>
    <div class="hp-actions">
      <a class="hp-source" href="${repo}" aria-label="Hall Pass on GitHub"><svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 .5a12 12 0 0 0-3.8 23.4c.6.1.8-.3.8-.6v-2.4c-3.3.7-4-1.4-4-1.4-.5-1.4-1.3-1.7-1.3-1.7-1.1-.8.1-.7.1-.7 1.2.1 1.8 1.2 1.8 1.2 1.1 1.9 2.8 1.4 3.5 1 .1-.8.4-1.3.8-1.6-2.7-.3-5.5-1.3-5.5-5.9 0-1.3.5-2.4 1.3-3.3-.1-.3-.6-1.5.1-3.2 0 0 1-.3 3.3 1.2a12 12 0 0 1 6 0c2.3-1.5 3.3-1.2 3.3-1.2.7 1.7.2 2.9.1 3.2.8.9 1.3 2 1.3 3.3 0 4.6-2.8 5.6-5.5 5.9.5.4.8 1.1.8 2.2v3.4c0 .3.2.7.8.6A12 12 0 0 0 12 .5Z"/></svg>GitHub</a>
      <a class="btn btn-primary" href="${study?'/curriculum':'/learn'}">${study?'All lessons':resume?'Resume':'Try a lesson'} <span aria-hidden="true">→</span></a>
      <button type="button" aria-expanded="false" aria-controls="hp-nav" aria-label="Navigation menu"><svg width="22" height="22" viewBox="0 0 22 22" stroke="currentColor" stroke-width="1.6"><path d="M2 7h18M2 15h18"/></svg></button>
    </div>
  </div>`
  const toggle = header.querySelector('button')
  const nav = header.querySelector('nav')
  function menu(open) {
    nav.classList.toggle('open',open)
    toggle.setAttribute('aria-expanded',String(open))
    toggle.querySelector('path').setAttribute('d',open?'M4 4l14 14M4 18L18 4':'M2 7h18M2 15h18')
  }
  toggle.onclick=()=>menu(!nav.classList.contains('open'))
  document.addEventListener('keydown',e=>{if(e.key==='Escape'&&nav.classList.contains('open')){menu(false);toggle.focus()}})
  document.addEventListener('click',e=>{if(!header.contains(e.target)) menu(false)})
  header.addEventListener('focusout',e=>{if(!header.contains(e.relatedTarget)) menu(false)})
  footer.innerHTML = `<div class="wrap"><div class="hp-links"><div>${brand}<p>Open-source learning from Hall Pass Labs.</p></div>
  <div><b>Study</b><a href="/curriculum">Curriculum</a><a href="/learn">Browser practice</a><a href="/certificates">Certificates</a></div>
  <div><b>Desktop</b><a href="/desktop">Mac app</a><a href="/desktop#install">Installation</a><a href="${repo}/blob/main/docs/GALLERY.md">Gallery ↗</a></div>
  <div><b>Project</b><a href="${repo}">GitHub ↗</a><a href="${repo}/blob/main/registry/CONTRIBUTING.md">Contribute ↗</a><a href="/privacy">Privacy</a></div></div>
  <div class="hp-footnote"><span>© 2026 Hall Pass Labs</span><a href="${repo}/blob/main/LICENSE">MIT license ↗</a></div></div>`
})()
