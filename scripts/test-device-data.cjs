// Isolated browser. Use the shipped public pages, real IndexedDB and a fake account.
const { chromium } = require('playwright')
const { test } = require('node:test')
const assert = require('node:assert/strict')
const { readFile } = require('node:fs/promises')

test('keyboard export, cancel and confirmed deletion leave another profile intact', async () => {
  const browser = await chromium.launch(process.env.CI ? {} : { channel:'chrome' })
  try {
    const page = await browser.newPage({ viewport:{width:390,height:820}, reducedMotion:'reduce' })
    page.setDefaultTimeout(6000)
    const actor = 'a'.repeat(64)
    const other = 'b'.repeat(64)
    const origin = 'https://test.local'
    let deleted = 0
    const errors = []
    page.on('pageerror', error => errors.push(error.message))
    await page.route('**/*', route => {
      const request = route.request()
      const url = new URL(request.url())
      if (url.origin !== origin) return route.abort()
      const path = url.pathname
      if (path === '/auth/options') return route.fulfill({json:{hosted:true, signedIn:true, direct:true}})
      if (path === '/api/me') return route.fulfill({json:{hosted:true,actor,provider:'google',email:'fictional@example.test'}})
      if (path === '/api/auth/delete-user') {
        assert.deepEqual(request.postDataJSON(), {actor,confirmation:'DELETE'})
        deleted++
        return route.fulfill({json:{success:true}})
      }
      if (path === '/settings') return route.fulfill({body:'Settings'})
      return route.fulfill({path:'website/public' + path + (path.includes('.') ? '' : '.html')})
    })
    await page.goto(origin+'/help')
    await page.getByRole('button',{name:'Lost work'}).press('Enter')
    await page.getByText('Report missing work').waitFor()
    await page.evaluate(async actors => {
      localStorage.setItem('unrelated', 'never-export')
      for (const owner of actors) {
        for (const tool of ['notes','bookmark','lab'])
          localStorage.setItem('hallpass.workspace.'+tool+'.lesson.'+owner, owner[0]+'-'+tool)
        localStorage.setItem('hallpass.practice.v1.'+owner, JSON.stringify({draft:owner[0]+'-local'}))
        await new Promise((resolve,reject) => {
          const req = indexedDB.open('hallpass-cloud-'+owner,1)
          req.onupgradeneeded = () => {
            req.result.createObjectStore('snapshots',{keyPath:'key'})
            req.result.createObjectStore('ops',{keyPath:'id'}).put({id:'pending',value:owner[0]+'-queued'})
            req.result.createObjectStore('meta',{keyPath:'key'}).put({key:'conflicts',value:{one:{key:'lesson'}}})
          }
          req.onsuccess = () => { req.result.close(); resolve() }
          req.onerror = () => reject(req.error)
        })
      }
    }, [actor,other])
    await page.goto(origin+'/delete-account')
    await page.locator('[data-device-status]').filter({hasText:'1 queued'}).waitFor()
    const download = page.waitForEvent('download')
    await page.getByRole('button',{name:'Export study data'}).press('Enter')
    const file = await readFile(await (await download).path(), 'utf8')
    for (const tool of ['notes','bookmark','lab'])
      assert.equal(JSON.parse(file).practice['hallpass.workspace.'+tool+'.lesson'], 'a-'+tool)
    assert.doesNotMatch(file,/b-notes|b-bookmark|b-lab/)
    assert.match(file,/a-local/)
    assert.match(file,/a-queued/)
    assert.doesNotMatch(file,/never-export|fictional@example.test|b-queued|b-local/)
    await page.getByRole('link',{name:'Cancel',exact:true}).press('Enter')
    await page.waitForURL(origin+'/settings')
    assert.equal(deleted,0)
    await page.goto(origin+'/delete-account')
    await page.locator('#confirm').fill('DELETE')
    await page.getByRole('button',{name:'Delete my account'}).press('Enter')
    await page.locator('#notice').filter({hasText:'Local work removed'}).waitFor()
    assert.equal(deleted,1)
    const copies = await page.evaluate(async () => ({
      databases:(await indexedDB.databases()).map(db => db.name),
      work:Object.keys(localStorage).filter(key => key.startsWith('hallpass.practice.')),
    }))
    assert.deepEqual(copies,{databases:['hallpass-cloud-'+other], work:['hallpass.practice.v1.'+other]})
    assert.deepEqual(errors,[])
  } finally { await browser.close() }
})
