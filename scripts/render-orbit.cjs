// Rebuild the stills with the same GPU program and maps as the live page.
// Run sh website/sync.sh first to assemble the WebGL shader. Optionally
// pass frame names, e.g. node scripts/render-orbit.cjs earthrise earthrise-mobile.
// "moonrise" encodes the FFrames background after the render in launch-film/README.md.
const { chromium } = require('playwright')
const fs = require('node:fs/promises')
const frames = [
  ['earthrise', 3, 1920, 1920],
  ['earthrise-mobile', 3, 960, 2592, { compact: true }],
  ['earth', 0, 1920, 1100],
  ['tablet', 0, 1350, 1620, { compact: true }],
  ['vertical', 0, 828, 1792, { compact: true }],
  ['luna', 1, 1600, 900],
  ['lunar-mobile', 1, 900, 1600, { compact: true }],
  ['sunrise', 2, 1920, 820],
  ['local-pass', 1, 960, 480, { seconds: 8, framing: [0.97, 0.04, 0.83, 0] }],
  ['cloud-pass', 0, 960, 480, { seconds: 21, framing: [1.04, -0.09, 0.98, 2.36] }],
  ['dawn', 0, 1080, 540, { seconds: 168, framing: [1.24, 0.28, 1.07, 2.8] }],
  ['daybreak', 2, 1080, 540, { seconds: 66, framing: [1.14, -0.64, 1.48, 2.03] }],
  ['signals', 1, 960, 560, { seconds: 23, framing: [0.53, 0.06, 0.78, 0] }],
  ['offline', 2, 960, 560, { seconds: 24, framing: [0.18, -1.32, 2.12, 1.28] }],
  ['field', 0, 960, 560, { seconds: 4, framing: [0.39, 0.46, 1.33, 1.2] }],
]
;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  try {
    const page = await browser.newPage({ viewport: { width: 1920, height: 1100 } })
    const names = process.argv.slice(2)
    await page.route('https://render.local/**', (route) => {
      const path = new URL(route.request().url()).pathname
      if (path === '/moon.png') return route.fulfill({ path: 'launch-film/frames/sky/57s.png' })
      return path === '/'
        ? route.fulfill({ contentType: 'text/html', body: '<canvas></canvas>' })
        : route.fulfill({ path: 'website/public' + path })
    })
    await page.goto('https://render.local/')
    if (names.includes('moonrise')) {
      const data = await page.evaluate(async () => {
        const image = new Image()
        image.src = '/moon.png'
        await image.decode()
        const canvas = document.createElement('canvas')
        canvas.width = image.naturalWidth
        canvas.height = image.naturalHeight
        canvas.getContext('2d').drawImage(image, 0, 0)
        return canvas.toDataURL('image/webp', 0.88).split(',')[1]
      })
      await fs.writeFile('website/orbit/moonrise.webp', Buffer.from(data, 'base64'))
      if (names.length === 1) return
    }
    const render = await page.evaluateHandle(async () => {
      const canvas = document.querySelector('canvas')
      const renderer = await (await import('/orbit/renderer.js')).createRenderer(canvas)
      return async ([, scene, width, height, params = {}]) => {
        await renderer.prepare(scene)
        canvas.width = width
        canvas.height = height
        renderer.draw(scene, params)
        const url = canvas.toDataURL('image/webp', 0.85)
        if (!url.startsWith('data:image/webp;')) throw Error('WebP encoding unavailable')
        return url.split(',')[1]
      }
    })
    for (const frame of frames) {
      if (names.length && !names.includes(frame[0])) continue
      const data = await render.evaluate((draw, frame) => draw(frame), frame)
      await fs.writeFile('website/orbit/' + frame[0] + '.webp', Buffer.from(data, 'base64'))
    }
  } finally {
    await browser.close()
  }
})()
