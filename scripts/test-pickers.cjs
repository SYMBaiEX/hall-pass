// Run from the repository root after sh website/sync.sh. Requires Playwright and Chrome.
const { chromium } = require('playwright')
const fs = require('node:fs/promises')
const path = require('node:path')
const assert = require('node:assert/strict')
;(async()=>{
 const b=await chromium.launch({channel:'chrome',headless:true})
 try {
 const p=await b.newPage({viewport:{width:375,height:780}})
 p.setDefaultTimeout(3500)
 p.on('pageerror',e=>console.error(e.message))
 await p.route('**/*',async route=>{
  const url=new URL(route.request().url())
  if(url.host!=='test.local')return route.abort()
  const target='website/public'+url.pathname+(path.extname(url.pathname)?'':'.html')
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
   }else await picker.selectOption({index:2})
   assert(await p.evaluate(()=>document.body.scrollWidth<=innerWidth),path+' at '+width)
  }
 }
 console.log('Picker checks passed')
 } finally {await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
