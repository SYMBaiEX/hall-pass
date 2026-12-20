// Run after sh website/sync.sh. The homepage must work without the GPUI runtime.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')

// Sample the scroll animation independently of wheel speed. A changing vanishing
// point leaves the card severely foreshortened even when its tilt is almost zero.
async function checkLandings(page) {
  for (const [section, card] of [['practice', '.screenshot'], ['films', '.screen'], ['schools', '#review']]) {
    const samples = await page.evaluate(([section, card]) => {
      const trigger = ScrollTrigger.getAll().find((t) => t.trigger.id === section)
      const animation = trigger.animation
      const saved = animation.progress()
      const element = document.querySelector(card)
      try {
        return [0.5, 0.95, 1].map((progress) => {
          animation.progress(progress)
          const matrix = new DOMMatrix(getComputedStyle(element).transform)
          return { tilt: Math.abs(matrix.m23), perspective: matrix.m34 / matrix.m33 }
        })
      } finally {
        animation.progress(saved)
      }
    }, [section, card])
    const [mid, near, end] = samples
    assert(mid.tilt > 0.05 && near.tilt > 0 && near.tilt < mid.tilt * 0.05 && end.tilt === 0, section)
    assert(mid.perspective < 0 && Math.abs(mid.perspective - near.perspective) < 0.00001, section)
  }
}

// Sample what visitors see, including the CSS crops, masks and filters.
async function sampleSky(page, clip) {
  const frame = await page.screenshot({
    clip, type: 'jpeg',
    style: '.hero .intro, #guides, .escort { opacity: 0 !important; }',
  })
  return page.evaluate(async (data) => {
    const image = new Image()
    image.src = 'data:image/jpeg;base64,' + data
    await image.decode()
    const sample = document.createElement('canvas').getContext('2d')
    sample.drawImage(image, 0, 0, 64, 24)
    const pixels = sample.getImageData(0, 0, 64, 24).data
    let blue = 0, silver = 0
    for (let i = 0; i < pixels.length; i += 4) {
      if (pixels[i + 2] > pixels[i] + 24 && pixels[i + 2] > pixels[i + 1] + 6) blue++
      if (pixels[i] > 85 && Math.abs(pixels[i + 2] - pixels[i]) < 24) silver++
    }
    return { blue: blue / (pixels.length / 4), silver: silver / (pixels.length / 4) }
  }, frame.toString('base64'))
}

async function checkEarth(page, mode) {
  const sunrise = page.locator('#sunrise')
  const canvas = sunrise.locator('canvas')
  if (mode === 'live') await canvas.waitFor()
  else assert.equal(await canvas.count(), 0, mode + ' should use the Earth still')
  const { x, y, width, height } = await sunrise.boundingBox()
  const { blue: coverage } = await sampleSky(page, { x, y: y + height / 2, width, height: height / 2 })
  assert(coverage > 0.04, `${mode} Earth at ${width}px lacks ocean color (${(coverage * 100).toFixed(1)}% blue)`)
}

// Compare the actual film shader against its full-map projection. Exercise
// both limits of the camera, the maximum supported aspect and slot reuse.
async function checkEarthWindow(page) {
  const result = await page.evaluate(async () => {
    const { createRenderer } = await import('/orbit/renderer.js')
    const canvas = document.createElement('canvas')
    canvas.width = 900
    canvas.height = 630
    const renderer = await createRenderer(canvas)
    const gl = canvas.getContext('webgl2')
    const poses = [
      { seconds: 0, travel: 0 },
      { seconds: Math.PI / .15, travel: 1, x: 1, y: 1 },
      { seconds: Math.PI / .05, travel: 1, x: -1, y: 1 },
    ]
    function capture(pose, scene = 3) {
      renderer.draw(scene, pose)
      const data = new Uint8Array(canvas.width * canvas.height * 4)
      gl.readPixels(0, 0, canvas.width, canvas.height, gl.RGBA, gl.UNSIGNED_BYTE, data)
      return data
    }
    await renderer.prepare(3, true)
    const cropped = poses.map((pose) => capture(pose))
    const windowed = renderer.fitsEarth(true) && !renderer.fitsEarth(false)
    await renderer.prepare(3)
    const expanded = renderer.fitsEarth(false)
    // Detail tiles use the original high-resolution imagery, so individual
    // lights differ. Compare the visible Earth band rather than empty sky.
    const errors = poses.map((pose, i) => {
      const full = capture(pose)
      let squared = 0, spikes = 0
      const pixels = canvas.width * Math.floor(canvas.height * 0.34)
      for (let j = 0; j < pixels * 4; j += 4) {
        for (let c = j; c < j + 3; c++) {
          const diff = full[c] - cropped[i][c]
          squared += diff * diff
          if (Math.abs(diff) > 60) spikes++
        }
      }
      return { rms: Math.sqrt(squared / (pixels * 3)), outliers: spikes / (pixels * 3) }
    })
    // A fast trip from hero to footer and back skips the idle release timer.
    // Neither live scene should keep the other one's textures resident.
    function texture(unit) {
      gl.activeTexture(gl.TEXTURE0 + unit)
      return gl.getParameter(gl.TEXTURE_BINDING_2D)
    }
    const earth = [0, 1, 2].map(texture)
    await renderer.prepare(4)
    const earthReleased = earth.every((map) => !gl.isTexture(map))
    const moon = texture(5)
    // Only lunar terrain, well below the stars and moving rim highlight.
    const start = capture({ seconds: 0 }, 4)
    const end = capture({ seconds: 1 }, 4)
    let moving = 0, samples = 0
    for (let y = 16; y < 96; y++) {
      for (let x = 250; x < 650; x++) {
        const i = (y * canvas.width + x) * 4
        if (Math.abs(start[i] - end[i]) > 10) moving++
        samples++
      }
    }
    await renderer.prepare(3, true)
    const moonReleased = !gl.isTexture(moon)
    const resumed = capture(poses[0]).every((value, i) => value === cropped[0][i])
    renderer.release()
    return { windowed, expanded, errors, earthReleased, moonReleased, resumed, motion: moving / samples, error: gl.getError() }
  })
  assert(result.windowed && result.expanded && !result.error, JSON.stringify(result))
  assert(result.earthReleased && result.moonReleased && result.resumed, JSON.stringify(result))
  for (const { rms, outliers } of result.errors)
    assert(rms < 6 && outliers < 0.002, 'Earth maps misaligned ' + JSON.stringify(result))
  assert(result.motion > 0.15, 'Lunar terrain stayed still ' + JSON.stringify(result))

  const size = page.viewportSize()
  const shared = await page.locator('#sunrise canvas').getAttribute('data-map') !== null
  const worker = shared && page.workers().find((w) => w.url().endsWith('/orbit/guide-worker.js'))
  if (shared) assert(worker, 'transferred sky has no guide worker')
  async function waitForMap(width, windowed, enlarged = false) {
    const expected = { width, windowed, enlarged }
    if (!shared) {
      return page.waitForFunction(({ width, windowed, enlarged }) => {
        const canvas = document.querySelector('#sunrise canvas')
        if (!canvas || (enlarged ? canvas.width <= width : canvas.width !== width)) return false
        const gl = canvas.getContext('webgl2')
        const program = gl.getParameter(gl.CURRENT_PROGRAM)
        return gl.getUniform(program, gl.getUniformLocation(program, 'earthWindow')) === windowed
      }, expected)
    }
    // The DOM canvas is a placeholder after transfer. Verify the mounted map
    // and observe the actual sky camera uniform on the worker's GPU queue.
    const map = windowed ? 'detail' : 'full'
    await page.locator('#sunrise canvas[data-map="' + map + '"]').waitFor()
    await worker.evaluate(({ width, windowed, enlarged }) => new Promise((resolve, reject) => {
      const write = GPUQueue.prototype.writeBuffer
      const timeout = setTimeout(() => {
        GPUQueue.prototype.writeBuffer = write
        reject(Error('No matching sky camera for width ' + width + ', windowed=' + windowed))
      }, 8000)
      GPUQueue.prototype.writeBuffer = function (...args) {
        const result = write.apply(this, args)
        const [buffer, , camera] = args
        if ((buffer.usage & GPUBufferUsage.UNIFORM) && camera instanceof Float32Array && camera.length === 8 &&
            (enlarged ? camera[0] > width : camera[0] === width) && camera[7] === +windowed) {
          GPUQueue.prototype.writeBuffer = write
          clearTimeout(timeout)
          resolve()
        }
        return result
      }
    }), expected)
  }
  await waitForMap(size.width, true)
  await page.setViewportSize({ width: 700, height: 1000 })
  await waitForMap(700, false)
  await checkEarth(page, 'live')
  await page.setViewportSize(size)
  await waitForMap(size.width, true)
  // The CSS viewport can stay fixed when moving between displays.
  const cdp = await page.context().newCDPSession(page)
  try {
    const display = (deviceScaleFactor) => cdp.send('Emulation.setDeviceMetricsOverride', {
      ...size, deviceScaleFactor, mobile: false,
    })
    await display(2)
    await waitForMap(size.width, true, true)
    await display(1)
    await waitForMap(size.width, true)
  } finally {
    await cdp.detach()
  }
}

async function checkIdleMotion(page) {
  const rates = await page.evaluate(() => [60, 90, 120, 144].map((hz) => {
    const clock = createPresentationClock()
    let frames = 0
    for (let i = 0; i < hz * 5; i++) {
      if (clock.advance(Math.round(i * 1000 / hz))) frames++
    }
    clock.reset()
    return [frames, clock.advance(10000), clock.advance(10001)]
  }))
  for (const [frames, resumed, duplicate] of rates) {
    assert.equal(frames, 300)
    assert(Math.abs(resumed - 1 / 60) < 1e-6 && !duplicate)
  }
  // At rest the browser moves the three layers without JS rewriting their
  // transforms. Check the rendered positions as well as the handoff to drag.
  await page.waitForFunction(() =>
    [...document.querySelectorAll('.character, .satellite')].every((el) =>
      el.getAnimations().some((a) => a.playState === 'running' && a.effect.getTiming().iterations === Infinity),
    ),
  )
  const moved = await page.evaluate(async () => {
    const actor = document.querySelector('.character')
    const moons = [...document.querySelectorAll('.satellite')]
    const layers = [actor, ...moons]
    const start = layers.map((el) => getComputedStyle(el).transform)
    const inline = layers.map((el) => el.style.transform)
    for (let i = 0; i < 6; i++) await new Promise(requestAnimationFrame)
    for (const moon of moons) {
      const style = getComputedStyle(moon)
      const m = new DOMMatrix(style.transform)
      const unit = parseFloat(style.width) / 24
      const radius = Math.hypot(m.e / (294 * unit), m.f / (92 * unit))
      if (Math.abs(radius - 1) > 0.001 || Math.abs(m.a - 1) + Math.abs(m.d - 1) > 0.001) return false
    }
    return moons.length === 2 && layers.every((el, i) =>
      el.style.transform === inline[i] && getComputedStyle(el).transform !== start[i],
    )
  })
  assert(moved, 'idle guide and both round moons should move continuously on their own layers')
  const released = await page.locator('.stardust').evaluateAll((sparks) =>
    sparks.filter((spark) => {
      const style = getComputedStyle(spark)
      return style.opacity === '0' && style.willChange === 'auto' && style.transform === 'none'
    }).length,
  )
  assert(released >= 9, 'the idle guide should release covered trail layers')
  await page.mouse.move(1350, 220)
  await page.waitForFunction(() => !document.querySelector('.character').getAnimations().length)
  const tilt = () => page.locator('.orrery').evaluate((el) => el.style.transform)
  const before = await tilt()
  await page.mouse.move(580, 610, { steps: 12 })
  assert.notEqual(await tilt(), before, 'orbit should follow the pointer')
  assert(await page.locator('.satellite').evaluateAll((moons) =>
    moons.every((moon) => moon.getAnimations().some((a) => a.playState === 'running')),
  ), 'satellites should keep orbiting during pointer movement')
  const jump = await page.evaluate(() => {
    const moon = document.querySelector('.satellite')
    const position = () => new DOMMatrix(getComputedStyle(moon).transform)
    const before = position()
    // A mouse move would already have handed control back to the spring.
    const pause = document.querySelector('#motion')
    pause.click()
    const after = position()
    pause.click()
    return Math.hypot(before.e - after.e, before.f - after.f)
  })
  assert(jump < 4, 'pausing should retain the current satellite position')
}

async function checkMoon(page, mode) {
  const horizon = page.locator('#horizon')
  if (mode === 'live') await horizon.locator('canvas').waitFor()
  const still = horizon.locator('img')
  assert.equal(await still.getAttribute('src'), '/orbit/moonrise.webp')
  // A jump to the footer can reach decode() before native lazy loading starts.
  await page.waitForFunction(() => document.querySelector('#horizon img').naturalWidth > 0)
  await still.evaluate((img) => img.decode())
  const { y, width, height } = await horizon.boundingBox()
  const actions = await page.locator('.launch .actions').boundingBox()
  const footer = page.locator('.site-end')
  assert(y + height > (await footer.boundingBox()).y, 'the same horizon should extend into the footer')
  assert.equal(await footer.evaluate((el) => getComputedStyle(el, '::before').content), 'none')
  // In the 1920 × 1080 shot the highest point of the Moon is 250px above the bottom.
  const depth = 250 * Math.max(width / 1920, height / 1080)
  assert(actions.y + actions.height < y + height - depth, 'lesson buttons should stay above the Moon')
  const { silver } = await sampleSky(page, {
    x: width * 0.36, y: y + height - depth * 0.9, width: width * 0.28, height: depth * 0.22,
  })
  assert(silver > 0.35, `${mode} Moon at ${width}px is missing its sunlit surface`)
}

async function checkLanding(browser, width, mode) {
  const page = await browser.newPage({
    viewport: { width, height: 850 },
    reducedMotion: mode === 'reduced' ? 'reduce' : 'no-preference',
  })
  page.setDefaultTimeout(10000)
  const errors = []
  const requests = new Set()
  page.on('pageerror', (e) => errors.push(e.message))
  await page.route('https://api.producthunt.com/widgets/embed-image/v1/featured.svg?*', (route) =>
    route.fulfill({ contentType: 'image/svg+xml', body: '<svg xmlns="http://www.w3.org/2000/svg" width="250" height="54"/>' }),
  )
  // Hold the shader until all three Earth downloads begin. Serializing the
  // downloads behind shader compilation would prevent the live canvas mounting.
  const maps = width > 1000 ? ['day-detail', 'lights-detail', 'clouds-detail'] : ['day', 'night', 'clouds']
  const mapsStarted = mode === 'live' && Promise.all(
    maps.map((name) => page.waitForRequest('https://test.local/orbit/' + name + '.webp')),
  )
  await page.route('https://test.local/**', async (route) => {
    const path = new URL(route.request().url()).pathname
    requests.add(path)
    if (path === '/orbit/planet.frag' || path === '/orbit/sky.wgsl') await mapsStarted
    if (path === '/auth/options') {
      return route.fulfill({ json: { spacetime: true, hosted: true, signedIn: false } })
    }
    const file = path === '/' ? '/index.html' : path.includes('.') ? path : path + '.html'
    return route.fulfill({ path: 'website/public' + file })
  })
  if (mode === 'no-webgl') {
    await page.addInitScript(() => {
      // Exercise the MP4 fallback independently of installed browser codecs or Wasm support.
      window.Worker = undefined
      const getContext = HTMLCanvasElement.prototype.getContext
      HTMLCanvasElement.prototype.getContext = function (kind, ...args) {
        return kind === 'webgl2' ? null : getContext.call(this, kind, ...args)
      }
    })
  }
  await Promise.all([page.goto('https://test.local/'), mapsStarted])
  const badge = page.locator('.product-hunt img')
  assert.equal(new URL(await badge.getAttribute('src')).searchParams.get('post_id'), '1368599')
  for (const mark of ['header .mast img', 'footer .brand img', 'dialog .seal', '.product-hunt img']) {
    await page.locator(mark).evaluate((image) => image.decode())
  }
  assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth))
  const hero = page.locator('#guides video')
  const live = mode === 'live'
  const actor = page.locator('.character')
  const rendered = async (name) => {
    const canvas = actor.locator('canvas[data-actor="' + name + '"]')
    await canvas.waitFor()
    // Read actual worker pixels, independent of CSS transforms.
    await page.waitForFunction((name) => {
      // The direct WebGPU and bitmap presentation paths can swap canvases.
      const source = document.querySelector('.character canvas[data-actor="' + name + '"]')
      if (!source?.width || !source.height) return false
      const sample = document.createElement('canvas').getContext('2d')
      sample.drawImage(source, 0, 0, 48, 48)
      const pixels = sample.getImageData(0, 0, 48, 48).data
      let solid = 0
      for (let i = 3; i < pixels.length; i += 4) if (pixels[i] > 150) solid++
      return solid > 40 && solid < 2000
    }, name)
    assert(await hero.evaluate((v) => v.paused && !v.hasAttribute('src')))
  }
  const movie = page.locator('#films video')
  const playing = (locator) =>
    locator.evaluate(async (video) => {
      const start = video.currentTime
      for (let i = 0; i < 80; i++) {
        if (video.error) throw new Error(video.error.message)
        if (video.currentTime > start + 0.1 && video.videoWidth > 0) return true
        await new Promise((resolve) => setTimeout(resolve, 80))
      }
      return false
    })
  assert(!requests.has('/films/companions.mp4'), 'defer videos until visible')
  await checkEarth(page, mode)
  if (live) {
    await rendered('wisp')
    if (width > 1000) {
      await checkIdleMotion(page)
      await checkEarthWindow(page)
      await checkLandings(page)
    }
    const start = await actor.boundingBox()
    const x = start.x + start.width / 2,
      y = start.y + start.height / 2
    await page.mouse.move(x, y)
    await page.mouse.down()
    await page.mouse.move(x - 120, y + 50, { steps: 10 })
    // The guide stops at the viewport edge. On phones there's less than
    // 70px of travel once the entrance animation reaches full size.
    const travel = Math.min(70, start.x * 0.75)
    await page.waitForFunction(
      (target) => document.querySelector('.character').getBoundingClientRect().left < target &&
        [...document.querySelectorAll('.stardust')].some((el) => {
          const style = getComputedStyle(el)
          return Number(style.opacity) > 0.02 && style.willChange.includes('transform') && style.transform !== 'none'
        }),
      start.x - travel,
    )
    assert(await actor.evaluate((el) => el.getAnimations().length === 0), 'drag should take over from idle')
    await page.mouse.up()
    await page.waitForFunction(
      (x) => Math.abs(document.querySelector('.character').getBoundingClientRect().left - x) < 30,
      start.x,
    )
    await page.locator('#motion').click()
    assert.equal(await actor.locator('canvas').isVisible(), false)
    await page.locator('#motion').click()
    await rendered('wisp')
  } else if (mode === 'reduced') {
    assert(!requests.has('/orbit/guide-worker.js'))
    assert(!requests.has('/films/guides/wisp.mp4'))
    assert(await hero.evaluate((v) => v.paused))
  } else {
    assert(await playing(hero), 'Wisp should move')
    await page.locator('#motion').click()
    const position = await hero.evaluate((v) => v.currentTime)
    await page.waitForTimeout(250)
    assert.equal(await hero.evaluate((v) => v.currentTime), position)
    await page.locator('#motion').click()
    assert(await playing(hero), 'Wisp should resume')
  }
  assert(!requests.has('/films/guides/kip.mp4'))
  for (const name of ['kip', 'luma', 'byte', 'puff', 'sol', 'wisp']) {
    const guide = page.locator('[data-guide="' + name + '"]')
    await guide.click()
    assert.equal(await guide.getAttribute('aria-pressed'), 'true')
    assert.equal(
      await hero.getAttribute(mode === 'no-webgl' ? 'src' : 'data-src'),
      '/films/guides/' + name + '.mp4',
    )
    assert.equal(await hero.getAttribute('poster'), '/films/guides/' + name + '.jpg')
    if (live) await rendered(name)
    else if (mode === 'reduced') {
      assert(!requests.has('/films/guides/' + name + '.mp4'))
      assert(await hero.evaluate((v) => v.paused))
    } else assert(await playing(hero), name + ' should move')
  }
  await page.keyboard.press('ArrowLeft')
  assert.equal(await page.locator('[data-guide][aria-pressed=true]').getAttribute('data-guide'), 'sol')
  for (const start of [3, 6, 0]) {
    await page.locator('[data-cue="' + start + '"]').click()
    if (live) {
      await page.locator('[data-cue="' + start + '"][aria-current=true]').waitFor()
      await rendered('sol')
      continue
    }
    await page.waitForFunction((offset) => {
      const v = document.querySelector('#guides video')
      return !v.paused && v.readyState >= 2 && v.currentTime >= offset && v.currentTime < offset + 2
    }, start)
    assert(await playing(hero))
  }
  if (mode === 'reduced') {
    await page.waitForFunction(() => document.querySelector('#guides video').paused)
    assert(await hero.evaluate((v) => Math.abs(v.currentTime - 3) < 0.4))
  }
  if (live && width > 1000) {
    await page.evaluate(() => scrollTo(0, 650))
    await page.waitForFunction(() => {
      const actor = document.querySelector('.character').getBoundingClientRect()
      const title = document.querySelector('#practice h2').getBoundingClientRect()
      return actor.x < innerWidth * 0.25 && actor.bottom <= title.y + 4 && actor.y > 75 && actor.width < 185
    })
    await page.evaluate(() => scrollTo(0, 0))
  }
  const toggle = page.locator('.nav-toggle')
  if (width <= 920) await toggle.click()
  const learn = page.locator('.nav-set button').first()
  if (width > 920) await learn.hover()
  else await learn.click()
  await page.locator('#menu-Learn').waitFor()
  await page.keyboard.press('Escape')
  assert.equal(await learn.getAttribute('aria-expanded'), 'false')
  await page.keyboard.press('ArrowDown')
  assert.equal(await page.evaluate(() => document.activeElement.getAttribute('href')), '/study-desk')
  await page.keyboard.press('Escape')
  if (width <= 920) await page.keyboard.press('Escape')
  await page.evaluate(() => (location.hash = 'quantum'))
  await page.locator('#quantum[open]').waitFor()
  const search = page.locator('.path-search input')
  await search.fill('poetry')
  await page.locator('#general[open]').waitFor()
  assert.match(await page.locator('#general li:visible').first().innerText(), /Close Reading/)
  await search.fill('Python from Scratch')
  // Other paths recommend this course in their descriptions. The exact
  // course is still first and can be opened by keyboard.
  assert.deepEqual(await page.locator('.path-plate:visible').evaluateAll(paths => paths.map(path => path.id)),
    ['full-stack', 'ai', 'quantum'])
  await search.press('Tab')
  const fullStack = page.locator('#full-stack summary')
  assert(await fullStack.evaluate(el => el === document.activeElement))
  await fullStack.press('Enter')
  await page.locator('#full-stack[open]').waitFor()
  assert.deepEqual(await page.locator('#full-stack li:visible span').allTextContents(), ['Python from Scratch'])
  await search.fill('zzzzzzzz')
  await page.locator('.empty-paths').waitFor()
  await search.fill('')
  await page.locator('#films .stage').evaluate((el) => el.scrollIntoView({ block: 'start' }))
  assert(await movie.evaluate((v) => v.loop && v.muted && v.playsInline && !v.controls))
  for (const key of ['companions', 'guide-emotions', 'guide-chat']) {
    const tab = page.locator('[data-film="' + key + '"]')
    await tab.click()
    assert.equal(await movie.getAttribute('src'), '/films/' + key + '.mp4')
    if (mode === 'reduced') {
      assert(await movie.evaluate((v) => v.paused))
      await movie.evaluate((v) => v.play())
    }
    assert(await playing(movie), key + ' should play')
  }
  assert(await hero.evaluate((v) => v.paused))
  const catalog = require('../website/.study/data/catalog.json')
  for (const [selector, label, prefix] of [
    ['a.path-desktop', 'Study free on desktop', '/install?path='],
    ['a.path-cloud', 'View in Hall Pass Cloud', '/curriculum?path='],
  ]) {
    // Most path details are collapsed here. Verify all generated destinations,
    // not just the links exposed in the currently expanded card.
    const links = page.locator('.subjects details .course-map ' + selector)
    const paths = await links.evaluateAll(nodes => nodes.map(link => link.getAttribute('href')))
    assert.deepEqual(paths.sort(), catalog.map(path => prefix + path.slug).sort(), label)
    assert((await links.allTextContents()).every(text => text.trim() === label), label)
  }
  for (const shot of ['home', 'code', 'market', 'awards', 'guide-recommendation', 'web-gpui']) {
    const tab = page.locator(`[data-shot="${shot}"]`)
    await tab.click()
    assert.equal(await tab.getAttribute('aria-pressed'), 'true')
    const preview = page.locator('#practice .screenshot img')
    assert.equal(await preview.getAttribute('src'), '/showcase/' + shot + '.webp')
    await preview.evaluate((img) => img.decode())
  }
  assert(await movie.evaluate((v) => v.paused))
  await page.keyboard.press('ArrowRight')
  assert.equal(await page.locator('#tour [aria-pressed=true]').getAttribute('data-shot'), 'code')
  await page.locator('#demo').evaluate((el) => el.scrollIntoView({ block: 'center' }))
  if (live) await page.locator('.escort canvas[data-actor="sol"]').waitFor()
  else {
    assert.equal(await page.locator('.orbit canvas').count(), 0)
    assert.equal(requests.has('/orbit/renderer.js'), mode !== 'reduced')
    assert(!requests.has('/orbit/day.webp'))
  }
  assert(await page.locator('#guide-pattern').isHidden())
  for (let i = 0; i < 3; i++) await page.locator('#turn + button').click()
  assert.equal(await page.locator('#turn').inputValue(), '15')
  await page.locator('#draw').click()
  await page.locator('#continue').waitFor()
  await page.locator('#guide-pattern').click()
  await page.waitForFunction(() => scrollY < 5)
  assert.equal(await page.locator('.orbit-bloom.earned circle').count(), 24)
  assert.equal(await page.locator('[data-guide-name]').innerText(), 'Sol')
  assert.match(await page.locator('#pattern-result').innerText(), /24 circles.*Sol/)
  await page.locator('[data-review="units"]').click()
  await page.locator('#compare-drafts').click()
  await page.locator('#alex-revision').waitFor()
  assert.match(await page.locator('#alex-revision').innerText(), /540/)
  await page.locator('[data-review="steps"]').click()
  assert.match(await page.locator('#alex-revision').innerText(), /900/)
  await page.locator('.install-help summary').click()
  // Opening details can precede the first lazy-load intersection.
  await page.waitForFunction(() => document.querySelector('.install-demo img').naturalWidth > 0)
  await page.locator('.install-demo img').evaluate((image) => image.decode())
  const play = page.locator('.install-play')
  await play.click()
  if (mode === 'reduced') {
    assert.equal(await page.locator('.install-target').evaluate((el) => getComputedStyle(el).opacity), '1')
    assert.equal(await page.locator('.install-copy').evaluate((el) => el.getAnimations().length), 0)
  } else {
    await play.click()
    assert.equal(await page.locator('.install-copy').evaluate((el) => el.getAnimations().length), 1)
  }
  assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth))
  await page.locator('.install-help summary').click()
  await page.locator('.launch').evaluate((el) => el.scrollIntoView({ behavior: 'instant' }))
  await checkMoon(page, mode)
  assert(!requests.has('/orbit/relief.webp') && !requests.has('/orbit/moon.webp'))
  if (live) {
    const guide = page.locator('.escort canvas[data-actor="sol"]')
    await guide.waitFor()
    await page.waitForFunction(() => {
      const rect = document.querySelector('.escort').getBoundingClientRect()
      return rect.left >= 0 && rect.bottom <= innerHeight && rect.right < innerWidth * 0.25
    })
  }
  assert.equal(await page.locator('.orbit canvas').count(), mode === 'live' ? 1 : 0)
  assert.equal(await page.locator('header .signin-link').getAttribute('href'), '/sign-in')
  for (const selector of ['.launch [data-study]', '.hero [data-study]']) {
    assert.equal(await page.locator(selector).getAttribute('href'), '/sign-in')
  }
  await page.locator('footer [data-request]').click()
  await page.getByRole('dialog', { name: 'Get plan updates' }).waitFor()
  await page.keyboard.press('Escape')
  assert(![...requests].some((path) => path.startsWith('/gpui/') || path.startsWith('/data/')))
  await page.locator('.hero a[href="/sample-lesson"]').click()
  await page.waitForURL('**/sample-lesson')
  await page.locator('#turn').fill('15')
  await page.locator('#draw').click()
  await page.locator('#continue').waitFor()
  if (width <= 920) await toggle.click()
  await page.locator('header a[href="/companions"]').click()
  await page.waitForURL('**/companions')
  if (live) {
    // Count buffers without sending any sound to an output device.
    await page.evaluate(() => {
      window.guideClips = []
      const start = AudioBufferSourceNode.prototype.start
      AudioBufferSourceNode.prototype.start = function (...args) {
        this.disconnect()
        start.apply(this, args)
        window.guideClips.push(this.buffer.getChannelData(0).some(sample => Math.abs(sample) > 0.01))
      }
    })
  }
  await page.locator('[data-guide="luma"]').click()
  await actor.press('Enter')
  if (live) {
    await rendered('luma')
    await page.locator('[data-cue="3"][aria-current=true]').waitFor()
    await page.waitForFunction(() => window.guideClips.length > 0)
    const mute = page.locator('.crew-note .guide-sound')
    await mute.click()
    assert.equal(await mute.innerText(), 'Unmute voice')
    await page.locator('[data-cue="0"]').click()
    await page.waitForFunction(() => window.hpSpeech.pose(2)?.voiceMs > 0)
    assert.deepEqual(await page.evaluate(() => window.guideClips), [true])
    await mute.click()
    await page.locator('.quiz-hint').click()
    await page.waitForFunction(() => window.guideClips.length > 1)
    assert.deepEqual(await page.evaluate(() => window.guideClips), [true, true])
  } else {
    assert(await playing(hero))
    assert.equal(await hero.getAttribute('src'), '/films/guides/luma.mp4')
  }
  await page.locator('.site-end').evaluate((el) => el.scrollIntoView({ behavior: 'instant' }))
  if (live) {
    await page.locator('.lunar-strip canvas').waitFor()
    assert.equal(await page.locator('#sunrise canvas, #horizon canvas').count(), 0)
    const footer = page.locator('.site-end')
    assert.equal(await footer.evaluate((el) => getComputedStyle(el, '::before').content), 'none')
  } else {
    assert.equal(await page.locator('.lunar-strip canvas').count(), 0)
  }
  if (mode === 'live') {
    for (const route of ['study-guide', 'releases', 'sync', 'install']) {
      await page.goto('https://test.local/' + route)
      const switcher = page.locator('[data-switch]').first()
      await switcher.locator('.segments button').first().press('End')
      const last = switcher.locator('[data-label]').last()
      assert(await last.isVisible())
      await page.reload()
      assert(await last.isVisible())
    }
    await page.goto('https://test.local/faq')
    const filter = page.locator('.question-filter input')
    await filter.fill('unknown-query')
    await page.locator('#no-answers button').click()
    assert(await page.locator('.questions details').first().isVisible())
    await page.goto('https://test.local/create-course')
    await page.locator('#readings').press('End')
    assert.match(await page.locator('.intervals output').innerText(), /45 min/)
  }
  assert.deepEqual(errors, [])
  console.log(width, mode, 'passed')
  await page.close()
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  try {
    await checkLanding(browser, 1440, 'live')
    await checkLanding(browser, 390, 'live')
    await checkLanding(browser, 390, 'no-webgl')
    await checkLanding(browser, 320, 'reduced')
  } finally {
    await browser.close()
  }
})()
