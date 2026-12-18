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
    await p.goto(origin+'/api/auth/login?next=/dashboard')
    await p.locator('[data-install="edu.fieldnotes"]').click()
    const result = await p.evaluate(async () => {
      await window.hpCloudReady
      const {enableOffline}=await import('/offline.js')
      return enableOffline()
    })
    assert.equal(result.lessons,8)
    await ctx.setOffline(true)
    await p.goto(origin+'/dashboard')
    await p.locator('canvas').waitFor({timeout:8000})
    const loaded=await p.evaluate(async()=>{
      const c=await (await fetch('/data/catalog.json')).json()
      return [c.length,typeof window.hpSyncNow,document.body.hasAttribute('data-actor')]
    })
    assert(loaded[0] >= 9)
    assert.deepEqual(loaded.slice(1),['function',true])
    await ctx.setOffline(false)
    await p.evaluate(async()=>{await window.hpSyncNow(); const r=await fetch('/api/auth/sign-out',{method:'POST',headers:{'Content-Type':'application/json'},body:'{}'});if(!r.ok)throw Error('Sign out failed')})
    assert.equal(await p.evaluate(async()=>(await caches.keys()).some(x=>x.startsWith('hallpass-offline-actor-'))),false)
    console.log('Offline download, GPUI reopen, catalog retrieval, reconnect and account cache eviction passed')
  }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1})
