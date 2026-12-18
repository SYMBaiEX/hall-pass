// Run with hardware Chrome after assembling website/public. Only serve local files.
const assert = require('node:assert/strict')
const { existsSync, readFileSync } = require('node:fs')
const { resolve, sep } = require('node:path')
const { chromium } = require('playwright')

const root = resolve(__dirname, '../website/public')
const origin = 'https://orbit.test'
const desktop = {width:1440,height:900}

// Inject into the actual guide worker only. Never fake a successful GPU.
function instrument(fault) {
  const probe = self.probe = {devices:0, attempts:0, draws:0, releases:0, transfers:0}
  self.addEventListener('message', ({data}) => {
    if (data.surface) {
      probe.transfers++
      probe.surface = data.surface
    }
    if (data.sky === 'release') probe.releases++
  })
  // Guide GL draws the indexed geometry once, then several full-screen passes.
  const draw = WebGL2RenderingContext.prototype.drawElements
  WebGL2RenderingContext.prototype.drawElements = function (...args) {
    probe.draws++
    return draw.apply(this, args)
  }
  if (fault === 'denied' || fault === 'pending') {
    Object.defineProperty(navigator, 'gpu', {value:{
      async requestAdapter() {
        probe.attempts++
        return fault === 'denied' ? null : new Promise(() => {})
      }
    }})
  } else {
    const request = GPUAdapter.prototype.requestDevice
    GPUAdapter.prototype.requestDevice = async function (...args) {
      probe.device = await request.apply(this, args)
      probe.devices++
      return probe.device
    }
  }
}

async function verify(browser, fault) {
  const page = await browser.newPage({viewport:desktop})
  const errors = []
  page.on('pageerror', e => errors.push(e.message))
  page.setDefaultTimeout(10000)
  await page.addInitScript(() => {
    window.skyDraws = 0
    const draw = WebGL2RenderingContext.prototype.drawArrays
    WebGL2RenderingContext.prototype.drawArrays = function (...args) {
      if (this.canvas.parentElement?.id === 'sunrise') window.skyDraws++
      return draw.apply(this, args)
    }
  })
  await page.route('**/*', route => {
    const url = new URL(route.request().url())
    if (url.origin !== origin) return route.abort()
    if (url.pathname === '/auth/options') return route.fulfill({json:{signedIn:false}})
    const name = url.pathname.slice(1) || 'index'
    const path = resolve(root, name.includes('.') ? name : name + '.html')
    if (!path.startsWith(root + sep) || !existsSync(path)) return route.fulfill({status:404,body:''})
    if (url.pathname === '/orbit/guide-worker.js') {
      return route.fulfill({contentType:'text/javascript',
        body:'(' + instrument.toString() + ')(' + JSON.stringify(fault) + ');\n' + readFileSync(path,'utf8')})
    }
    return route.fulfill({path})
  })
  const ready = page.waitForEvent('worker', w => w.url().endsWith('/orbit/guide-worker.js'))
  if (!fault) await page.addInitScript(() => {
    Object.defineProperty(document, 'hidden', {configurable: true, value: true})
  })
  await page.goto(origin + '/', {waitUntil:'domcontentloaded'})
  if (!fault) {
    assert.equal(page.workers().length, 0, 'hidden page started its worker')
    await page.evaluate(() => {
      delete document.hidden
      document.dispatchEvent(new Event('visibilitychange'))
    })
  }
  const worker = await ready
  await page.locator('canvas[data-actor="wisp"]').waitFor()

  async function until(label, condition, arg) {
    const end = Date.now() + 10000
    do {
      if (await worker.evaluate(condition, arg)) return
      await page.waitForTimeout(60)
    } while (Date.now() < end)
    const state = await worker.evaluate(() => ({
      selected, counters:orbit?.counters, aborted:abort?.signal.aborted, gl:!!gpu,
      width:probe.surface?.width, devices:probe.devices, draws:probe.draws,
    }))
    throw Error(label + ' timed out on ' + page.url() + ' ' + JSON.stringify({state, errors}))
  }

  const counters = () => worker.evaluate(() => orbit.counters)
  const resume = async () => {
    const before = (await counters()).joint
    await until('Earth and Wisp submitting together', n => orbit.counters.joint >= n + 5, before)
  }
  const adapterFault = fault === 'denied' || fault === 'pending'
  if (!adapterFault) {
    await until('shared renderer', () => orbit?.counters.joint >= 10)
  }
  if (fault === 'fence') {
    await worker.evaluate(() => {
      probe.fences = 0
      GPUQueue.prototype.onSubmittedWorkDone = () => {
        probe.fences++
        return new Promise(() => {})
      }
    })
  } else if (!fault) {
    assert.equal(await worker.evaluate(() => orbit.quality()), 1)
    // Count actual queue calls on settled frames, after map mip generation.
    await worker.evaluate(() => {
      probe.start = orbit.counters.joint
      probe.calls = 0
      probe.submit = GPUQueue.prototype.submit
      GPUQueue.prototype.submit = function (...args) {
        probe.calls++
        return probe.submit.apply(this, args)
      }
    })
    await resume()
    const batch = await worker.evaluate(() => {
      GPUQueue.prototype.submit = probe.submit
      return {calls:probe.calls, frames:orbit.counters.joint - probe.start}
    })
    assert.equal(batch.calls, batch.frames, 'each joint frame should use a single submit')
    const pause = page.locator('#motion')
    await pause.evaluate(el => el.click())
    await page.waitForTimeout(200)
    const frozen = await counters()
    await page.waitForTimeout(300)
    assert.deepEqual(await counters(), frozen, 'paused motion still submitted work')
    await pause.evaluate(el => el.click())
    await resume()

    await page.setViewportSize({width:390,height:900})
    await page.locator('#sunrise canvas[data-map="full"]').waitFor()
    await until('compact canvas', () => probe.surface.width > 1 && probe.surface.width < 800)
    await resume()
    await page.setViewportSize(desktop)
    await until('desktop canvas', () => probe.surface.width >= 1200)
    const cdp = await page.context().newCDPSession(page)
    const width = await worker.evaluate(() => probe.surface.width)
    for (const deviceScaleFactor of [2,1]) {
      await cdp.send('Emulation.setDeviceMetricsOverride', {...desktop,deviceScaleFactor,mobile:false})
      await until('DPR ' + deviceScaleFactor, ([factor, w]) =>
        factor === 2 ? probe.surface.width > w : probe.surface.width === w, [deviceScaleFactor, width])
      await resume()
    }
    await cdp.detach()

    await pause.evaluate(el => el.click())
    await page.locator('#demo').evaluate(el => el.scrollIntoView({block:'center',behavior:'instant'}))
    await until('release', () => probe.releases > 0 && probe.surface.width === 1 && probe.surface.height === 1)
    await pause.evaluate(el => el.click())
    const idle = await counters()
    await until('Wisp between scenes', n => orbit.counters.wisp > n + 4, idle.wisp)
    const offscreen = await counters()
    assert.equal(offscreen.earth, idle.earth)
    assert.equal(offscreen.moon, idle.moon)
    await page.evaluate(() => scrollTo({top:document.body.scrollHeight,behavior:'instant'}))
    await page.locator('#horizon canvas').waitFor()
    await until('Moon', n => orbit.counters.moon > n + 4, idle.moon)
    await page.evaluate(() => scrollTo({top:0,behavior:'instant'}))
    await page.locator('#sunrise canvas').waitFor()
    await resume()
    assert((await counters()).earth > idle.earth)

    // Retain the same worker handle across navigation. A remount must fail.
    await page.locator('a[href="/companions"]').first().evaluate(a => a.click())
    await page.waitForURL(origin + '/companions')
    await page.locator('#sunrise canvas').waitFor()
    await resume()
    const names = ['wisp','kip','luma','byte','puff','sol']
    const rounds = process.env.STRESS === '1' ? 10 : 2
    for (let round = 0; round < rounds; round++) {
      for (const name of [...names.slice(1), 'wisp']) {
        await page.locator('.roster [data-guide="' + name + '"]').click()
        await page.evaluate(() => scrollTo({top:0,behavior:'instant'}))
        await page.locator('canvas[data-actor="' + name + '"]').waitFor()
        if (name === 'wisp') await resume()
        else {
          const before = await worker.evaluate(() => probe.draws)
          await until(name, ([id, n]) => selected === id && !!orbit && !!gpu &&
            !gpu.gl.isContextLost() && probe.draws > n + 4, [names.indexOf(name),before])
        }
      }
      assert.equal(await worker.evaluate(() => orbit.quality()), 1)
    }
    const counts = await counters()
    assert.equal(counts.submits, counts.earth + counts.moon + counts.wisp - counts.joint)
    assert.equal(await worker.evaluate(() => probe.transfers), 1)
    assert.equal(await page.evaluate(() => window.skyDraws), 0)
    await worker.evaluate(() => probe.device.destroy())
  }

  // Require both real renderers to animate after loss, denial or a stalled request.
  await until('WebGL guide fallback', () => !orbit && abort?.signal.aborted && !!gpu && !gpu.gl.isContextLost())
  await page.locator('#sunrise canvas').waitFor()
  const guide = await worker.evaluate(() => probe.draws)
  const sky = await page.evaluate(() => window.skyDraws)
  await until('animated guide', n => probe.draws > n + 4, guide)
  await page.waitForFunction(n => window.skyDraws > n + 4, sky)
  assert.equal(await worker.evaluate(() => probe.devices), adapterFault ? 0 : 1)
  if (adapterFault) assert.equal(await worker.evaluate(() => probe.attempts), 1)
  if (fault === 'fence') assert.equal(await worker.evaluate(() => probe.fences), 1)
  assert.deepEqual(errors, [])
  await page.close()
  console.log(fault || 'shared GPU, pause, resize, DPR, release, Moon, SPA, guide switching, device loss',
    'passed with animated WebGL fallback')
}

async function main() {
  const browser = await chromium.launch({channel:'chrome'})
  try {
    for (const fault of [null, 'denied', 'pending', 'fence']) await verify(browser, fault)
  } finally {
    await browser.close()
  }
}

main().catch(error => { console.error(error); process.exitCode = 1 })
