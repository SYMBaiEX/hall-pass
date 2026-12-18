// Run from the repository root after sh website/sync.sh. Requires Playwright and Chrome.
const { chromium } = require('playwright')
const fs = require('node:fs/promises')
const path = require('node:path')
const assert = require('node:assert/strict')
;(async()=>{
 const b=await chromium.launch(process.env.CI ? {} : {channel:'chrome'})
 try {
 const p=await b.newPage({viewport:{width:375,height:780}})
 p.setDefaultTimeout(3500)
 p.on('pageerror',e=>console.error(e.message))
 await p.route('**/*',async route=>{
  const url=new URL(route.request().url())
  if(url.host!=='test.local')return route.abort()
  const target='website/.study'+url.pathname+(path.extname(url.pathname)?'':'.html')
  try {await fs.access(target);await route.fulfill({path:target})} catch{await route.fulfill({status:404})}
 })
 const go=path=>p.goto('https://test.local/'+path)
 for(const width of [320,375,430,768,900,1280]){
  await p.setViewportSize({width,height:800})
  for (const [path,selector] of [['curriculum?retry=1','#jump'],['certificates','#path']]){
   if(width>900 && selector==='#jump')continue
   await go(path)
   await p.waitForFunction(s=>document.querySelector(s).options.length>2,selector)
   await p.evaluate(()=>document.fonts.ready)
   const picker=p.locator(selector)
   await picker.focus()
   const inset = await picker.evaluate(s => {
     const style = getComputedStyle(s)
     const position = style.backgroundPositionX.match(/- (.+)px/)
     const gap = position && parseFloat(position[1])
     return style.appearance === 'none' && style.backgroundImage !== 'none'
       && gap >= 12 && parseFloat(style.paddingRight) >= gap + parseFloat(style.backgroundSize) + 8
       && s.getBoundingClientRect().right <= innerWidth
   })
   assert(inset, path+' needs room for its chevron at '+width)
   if(selector==='#jump'){
    await picker.selectOption('agentic-engineering')
    await p.waitForSelector('.plate')
    assert.equal(await picker.inputValue(),'agentic-engineering')
   } else {
    const eligible = (await p.evaluate(async () => window.HallPass.catalog())).filter(row => row.certificate)
    for (const item of eligible) {
      await picker.selectOption(item.slug)
      assert.equal(await p.textContent('#subject'), item.title)
      const code = item.id.startsWith('org.hallpass.') ? 'HP · ' + item.slug.toUpperCase() : item.id
      assert.equal(await p.textContent('#path-code'), code + ' · v' + item.version)
      const fits = await p.evaluate(() => ['subject', 'path-code'].every(id => {
        const label = document.getElementById(id)
        return label.getComputedTextLength() <= (id === 'subject' ? 920 : 320)
      }))
      assert(fits, item.title + ' at ' + width)
    }
    await p.locator('#expand-paper').click()
    await p.locator('#paper-viewer #subject').waitFor()
    const isZoomed = () => p.locator('.paper-scroll').evaluate(el => el.scrollWidth > el.clientWidth)
    assert(!await isZoomed(), 'The entire sample fits before zooming')
    await p.locator('#zoom-paper').click()
    assert(await isZoomed())
    await p.keyboard.press('Escape')
    await p.locator('.paper-frame #subject').waitFor()
    assert.equal(await p.locator('#subject').count(), 1)
   }
   assert(await p.evaluate(()=>document.body.scrollWidth<=innerWidth),path+' at '+width)
  }
 }
 // Exercise a completion from a second device, including the first missing prerequisite.
 const fixture = await p.evaluate(async () => {
   const item = (await window.HallPass.catalog()).find(row => row.slug === 'vibe-coding')
   const rows = item.courses.flatMap(course => course.chapters.flatMap(chapter => chapter.lessons))
   const practice = { completed: [], versions: {}, statuses: {} }
   for (const row of rows) {
     practice.completed.push(row.id)
     practice.versions[row.id] = row.revision
     practice.statuses[row.id] = { at: '2026-12-13T12:00:00Z' }
   }
   return { practice, first: rows[0], second: rows[1] }
 })
 const { practice, first, second } = fixture
 const displayName = 'Taylor Montgomery '.repeat(3).trim()
 const refresh = (name = displayName) => p.evaluate(({ state, name }) => {
   window.HallPass.profile = { displayName: name }
   localStorage.setItem(window.hpKey('hallpass.practice.v1'), JSON.stringify(state))
   window.dispatchEvent(new Event('hp-cloud-change'))
 }, { state: practice, name })
 await p.selectOption('#path', 'vibe-coding')
 practice.versions[first.id] = 'earlier'
 practice.versions[second.id] = 'earlier'
 await refresh()
 assert.equal(await p.getAttribute('#path-action','href'), '/learn?id=' + first.id)
 assert(await p.locator('#print-paper').isHidden())
 practice.versions[first.id] = first.revision
 await refresh()
 assert.equal(await p.getAttribute('#path-action','href'), '/learn?id=' + second.id)
 practice.versions[second.id] = second.revision
 delete practice.statuses[first.id]
 await refresh()
 assert.equal(await p.textContent('#recipient'), 'Sample Learner')
 assert(await p.locator('#print-paper').isHidden())
 practice.statuses[first.id] = {at:'2026-12-17T12:00:00Z',firstAt:'2026-12-14T12:00:00Z'}
 await refresh('private@example.test')
 assert.equal(await p.textContent('#recipient'), 'Sample Learner')
 assert(await p.locator('#print-paper').isHidden())
 await refresh()
 assert.equal(await p.textContent('#recipient'), displayName)
 for (const width of [1280, 375]) {
   await p.setViewportSize({width,height:800})
   const length = await p.locator('#recipient').evaluate(label => label.getComputedTextLength())
   assert(length > 0 && length <= 922, 'Recipient width ' + length + ' at ' + width)
 }
 await refresh('Ada')
 assert.equal(await p.getAttribute('#recipient','textLength'), null)
 assert(await p.locator('#recipient').evaluate(label => label.getComputedTextLength() < 250))
 assert(await p.locator('#print-paper').isVisible())
 console.log('Picker checks passed')
 } finally {await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
