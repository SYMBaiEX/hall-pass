const select = document.querySelector('#path')
if (select) {
  fetch('/data/catalog.json').then(r=>r.json()).then(paths=>{
    const options = paths.filter(p=>p.certificate).map(p=>new Option(p.title,p.title))
    if (options.length) select.replaceChildren(...options)
    select.value='Computer Science'
    if (select.selectedIndex<0) select.selectedIndex=0
    select.onchange=()=>document.querySelector('#subject').textContent=select.value
    select.onchange()
  }).catch(()=>{select.hidden=true})
}
const clearButton=document.querySelector('#clear')
if(clearButton) clearButton.onclick=()=>{
  if(!confirm('Remove all Hall Pass practice, retries and drafts saved in this browser?')) return
  try {
    localStorage.removeItem('hallpass.practice.v1')
    localStorage.removeItem('hallpass.practice.v1.corrupt-backup')
    document.querySelector('#report').textContent='Browser practice and saved drafts cleared.'
  } catch {
    document.querySelector('#report').textContent='Browser storage is unavailable. Use your browser settings to clear site data.'
  }
}
