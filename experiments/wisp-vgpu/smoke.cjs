// Exercise the actual worker, including transitions between the two APIs.
// Local fixture only. Never sign in or fetch remote page assets.
const assert = require('node:assert/strict')
const { existsSync, readFileSync } = require('node:fs')
const { resolve, sep } = require('node:path')
const { chromium } = require('playwright')

const fixtures = resolve(__dirname, '../../.build/wisp-vgpu')
const builds = {vgpu: 'public', 'packed-gl': 'gl', studio: 'studio'}

async function verify(browser, variant, fault) {
  const origin = 'https://wisp.test'
  const root = resolve(fixtures, builds[variant])
  const page = await browser.newPage({viewport: {width: 1440,height: 900}})
  const errors = []
  page.on('pageerror', e => errors.push(e.message))
  page.setDefaultTimeout(8000)
  await page.route('**/*', route => {
    const url = new URL(route.request().url())
    if (url.origin !== origin) return route.abort()
    if (url.pathname === '/auth/options') return route.fulfill({json:{signedIn:false}})
    const name = url.pathname.slice(1) || 'index'
    const path = resolve(root, name.includes('.') ? name : name + '.html')
    if (!path.startsWith(root + sep) || !existsSync(path)) return route.fulfill({status:404,body:''})
    if (fault && fault !== 'fence' && url.pathname === '/orbit/guide-worker.js') {
      // Inject in the worker only. Exercise the real renderer import, Wasm
      // first pose, adapter check and live fallback without changing Earth.
      const stub = `
        self.adapterRequests = 0
        Object.defineProperty(navigator, 'gpu', {value: {
          async requestAdapter() {
            self.adapterRequests++
            return ${fault === 'denied' ? 'null' : 'new Promise(() => {})'}
          }
        }})
      `
      return route.fulfill({contentType:'text/javascript', body:stub + readFileSync(path, 'utf8')})
    }
    return route.fulfill({path})
  })
  const ready = page.waitForEvent('worker', w => w.url().endsWith('/orbit/guide-worker.js'))
  await page.goto(origin+'/', {waitUntil:'domcontentloaded'})
  const worker = await ready
  async function running(expected) {
    const end = Date.now() + 8000
    while (Date.now() < end) {
      if (await worker.evaluate(expected => expected === 'webgl'
        ? (!wisp && !!gpu && !gpu.gl.isContextLost())
        : (wisp?.variant === expected && wisp.frames >= 10), expected)) return
      await page.waitForTimeout(80)
    }
    throw Error('Missing ' + expected + ' on ' + page.url())
  }
  if (fault === 'fence') {
    await running('studio')
    await worker.evaluate(() => {
      self.probes = 0
      GPUQueue.prototype.onSubmittedWorkDone = () => {
        self.probes++
        return new Promise(() => {})
      }
    })
  }
  if (fault) {
    await running('webgl')
    assert.equal(await worker.evaluate(() => disabled && (self.probes ?? self.adapterRequests) === 1), true)
    await worker.evaluate(() => {
      const draw = gpu.render
      self.fallbackDraws = 0
      gpu.render = (...args) => {
        draw(...args)
        self.fallbackDraws++
      }
    })
    await page.locator('canvas[data-actor="wisp"]').waitFor()
    await page.waitForTimeout(500)
    assert(await worker.evaluate(() => self.fallbackDraws > 1 && !wisp && !preparing))
    assert.deepEqual(errors, [])
    await page.close()
    console.log(variant, fault, 'WebGPU fell back to animated WebGL')
    return
  }
  await running(variant)
  await page.locator('a[href="/companions"]').first().evaluate(a => a.click())
  await page.waitForURL(origin+'/companions')
  const rounds = variant === 'studio' && process.env.STRESS === '1' ? 10 : 1
  const heaps = []
  for (let round = 0; round < rounds; round++) {
    for (const name of ['kip','luma','byte','puff','sol','wisp']) {
      await page.locator('.roster [data-guide="'+name+'"]').click()
      await page.evaluate(() => window.scrollTo({top:0,behavior:'instant'}))
      await page.locator('canvas[data-actor="'+name+'"]').waitFor()
      await running(name === 'wisp' ? variant : 'webgl')
    }
    for (const width of [390,1440]) {
      await page.setViewportSize({width,height:900})
      await page.evaluate(() => window.scrollTo({top:0,behavior:'instant'}))
      const before = await worker.evaluate(() => wisp.frames)
      await page.waitForTimeout(500)
      assert(await worker.evaluate(() => wisp.frames) > before)
    }
    if (rounds > 1) {
      const metrics = await worker.evaluate(() => ({
        bytes: rig.memory.buffer.byteLength, variant: wisp.variant, quality: wisp.quality(),
      }))
      assert.equal(metrics.variant, 'studio')
      assert.equal(metrics.quality, 1)
      heaps.push(metrics.bytes)
      console.log('Studio cycle', round+1, metrics)
    }
  }
  if (rounds > 1) assert.equal(new Set(heaps.slice(2)).size, 1, 'Wasm heap grew across cycles')
  const pause = page.locator('#motion')
  await pause.evaluate(el => el.click())
  await page.waitForTimeout(200)
  const count = await worker.evaluate(() => wisp.frames)
  await page.waitForTimeout(300)
  assert.equal(await worker.evaluate(() => wisp.frames),count)
  await pause.evaluate(el => el.click())
  await page.waitForTimeout(400)
  assert(await worker.evaluate(() => wisp.frames) > count)
  await worker.evaluate(() => wisp.destroy())
  await running('webgl')
  assert.equal(await worker.evaluate(() => disabled),true)
  await page.locator('canvas[data-actor="wisp"]').waitFor()
  assert.deepEqual(errors,[])
  await page.close()
  console.log(variant, 'navigation, six guides, resizing, pause/resume and device loss passed')
}

async function main() {
  const browser = await chromium.launch({channel:'chrome'})
  try {
    for (const variant of Object.keys(builds)) await verify(browser, variant)
    await verify(browser, 'studio', 'fence')
    for (const fault of ['denied', 'pending']) await verify(browser, 'vgpu', fault)
  } finally {
    await browser.close()
  }
}
main().catch(error => {console.error(error);process.exitCode = 1})
