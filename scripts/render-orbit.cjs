// Rebuild the stills with the same GPU program and maps as the live page.
// Run sh website/sync.sh first to assemble the WebGL shader. Optionally
// pass frame names, e.g. node scripts/render-orbit.cjs earthrise earthrise-mobile.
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
  ['signals', 1, 960, 560, { seconds: 23, framing: [0.53, 0.06, 0.78, 0] }],
  ['offline', 2, 960, 560, { seconds: 24, framing: [0.18, -1.32, 2.12, 1.28] }],
  ['field', 0, 960, 560, { seconds: 4, framing: [0.39, 0.46, 1.33, 1.2] }],
]
;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  try {
    const page = await browser.newPage({ viewport: { width: 1920, height: 1100 } })
    await page.route('https://render.local/**', (route) => {
      const path = new URL(route.request().url()).pathname
      return path === '/'
        ? route.fulfill({ contentType: 'text/html', body: '<canvas></canvas>' })
        : route.fulfill({ path: 'website/public' + path })
    })
    await page.goto('https://render.local/')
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
    const names = process.argv.slice(2)
    for (const frame of frames) {
      if (names.length && !names.includes(frame[0])) continue
      const data = await render.evaluate((draw, frame) => draw(frame), frame)
      await fs.writeFile('website/orbit/' + frame[0] + '.webp', Buffer.from(data, 'base64'))
    }
  } finally {
    await browser.close()
  }
})()
