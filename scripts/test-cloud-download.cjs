// Opt in on a fresh disposable Chrome profile, then navigate without the server.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const origin = 'http://127.0.0.1:' + (process.env.HP_TEST_ALT_PORT === '1' ? 17402 : 7402)
;(async () => {
  const provider = await fetch('http://127.0.0.1:7411/.well-known/openid-configuration')
  assert.equal((await provider.json()).issuer,'http://127.0.0.1:7411')
  const browser = await chromium.launch({channel:'chrome',args:['--enable-unsafe-swiftshader']})
  try {
    const ctx = await browser.newContext()
    const p = await ctx.newPage()
    p.on('pageerror', e=>console.log(e.message.slice(0,110)))
    p.on('response', r=>{if(r.status()>=400) console.log(r.status(),new URL(r.url()).pathname)})
    p.setDefaultTimeout(15000)
    await p.goto(origin + '/api/auth/login?next=' + encodeURIComponent('/curriculum?marketplace=1'))
    await p.locator('[data-install="edu.fieldnotes"]').click()
    await p.waitForFunction(() => window.hpLibrary.installedIds().has('edu.fieldnotes'))
    const id = 'ge05-hear-a-ratio'
    const {count, course, prior, revision} = await p.evaluate(async id => {
      await window.hpCloudReady
      const general = (await window.HallPass.marketplace()).find(path => path.slug === 'general')
      await window.hpLibrary.changeInstall(general, true)
      const {enableOffline} = await import('/offline.js')
      const downloaded = await enableOffline()
      const lessons = general.courses.flatMap(c => c.chapters.flatMap(ch => ch.lessons))
      const current = lessons.findIndex(l => l.id === id)
      const course = general.courses.findIndex(c => c.chapters.some(ch => ch.lessons.includes(lessons[current])))
      return {count:downloaded.lessons - lessons.length, course, prior:lessons.slice(0,current).map(l => l.id),
        revision:lessons[current].revision}
    }, id)
    assert.equal(count,8)
    assert.ok(course >= 0 && prior.length > 0)
    await ctx.setOffline(true)
    await p.goto(origin+'/dashboard')
    await p.locator('canvas').waitFor({timeout:8000})
    const loaded=await p.evaluate(async()=>{
      const c=await (await fetch('/data/catalog.json')).json()
      return [c.length,typeof window.hpSyncNow,document.body.hasAttribute('data-actor')]
    })
    assert(loaded[0] >= 9)
    assert.deepEqual(loaded.slice(1),['function',true])
    // Unlock the recording only in this offline, disposable learner. Restore
    // the profile before reconnecting so these fixture passes never sync.
    const original = await p.evaluate(prior => {
      const key = window.hpKey('hallpass.practice.v1')
      const original = localStorage.getItem(key)
      localStorage.setItem(key, JSON.stringify({completed:prior}))
      return original
    }, prior)
    const recording = p.waitForResponse(r => new URL(r.url()).pathname === '/data/assets/general-ge05-intervals.json')
    await p.goto(origin + '/dashboard#Lessons/general/' + course + '/' + id)
    await p.waitForFunction(() => typeof window.hpOpenRecording === 'function' && !document.getElementById('workspace-loading'))
    const lessonData = await p.evaluate(async ({id, revision}) => {
      await window.hpOpenLesson(id, 'general')
      await window.hpOpenRecording(id, revision, 'ge05-intervals')
      const audio = document.querySelector('dialog audio')
      audio.muted = true
      await audio.play()
      return audio.src.startsWith('blob:')
    }, {id, revision})
    assert.ok(lessonData)
    assert.ok((await recording).fromServiceWorker())
    await p.waitForFunction(() => document.querySelector('dialog audio')?.currentTime > 0.25)
    await p.evaluate(original => {
      document.querySelector('dialog audio').pause()
      const key = window.hpKey('hallpass.practice.v1')
      if (original === null) localStorage.removeItem(key)
      else localStorage.setItem(key, original)
    }, original)
    await ctx.setOffline(false)
    await p.evaluate(async()=>{await window.hpSyncNow(); const r=await fetch('/api/auth/sign-out',{method:'POST',headers:{'Content-Type':'application/json'},body:'{}'});if(!r.ok)throw Error('Sign out failed')})
    assert.equal(await p.evaluate(async()=>(await caches.keys()).some(x=>x.startsWith('hallpass-offline-actor-'))),false)
    console.log('Offline download, GPUI reopen, catalog, muted recording playback, reconnect and account cache eviction passed')
  }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1})
