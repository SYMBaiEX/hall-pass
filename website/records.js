window.HallPass.register('/records.js', signal => {
  const select = document.querySelector('#path')
  if (select) {
    window.HallPass.catalog(signal).then(paths=>{
      if (signal.aborted) return
      window.HallPass.showPaths(paths)
      const options = paths.filter(p=>p.certificate).map(p=>new Option(p.title,p.title))
      if (options.length) select.replaceChildren(...options)
      select.value='Computer Science'
      if (select.selectedIndex<0) select.selectedIndex=0
      select.onchange=()=>document.querySelector('#subject').textContent=select.value
      select.onchange()
    }).catch(()=>{select.hidden=true})
  }
})
