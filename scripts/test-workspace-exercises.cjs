const { chromium } = require('playwright')
const fs = require('node:fs')
const root = 'website/.study/data/lessons/'
const lessons = fs.readdirSync(root).map((name) => JSON.parse(fs.readFileSync(root + name)))
;(async () => {
  const browser = await chromium.launch({ channel: 'chrome' })
  try {
    const page = await browser.newPage()
    page.on('console', (m) => {
      if (m.type() === 'error') console.log(m.text().slice(0, 180))
    })
    await page.route('**/*', (route) => {
      const path = new URL(route.request().url()).pathname
      return path === '/'
        ? route.fulfill({ contentType: 'text/html', body: '<body></body>' })
        : route.fulfill({ path: 'website' + (path.startsWith('/runtime/') ? '/public' : '') + path })
    })
    await page.goto('https://test.local/')
    const kinds = new Set()
    const subset = lessons.filter(({ exercise: e }) => {
      if (process.env.SMOKE && kinds.has(e.kind)) return false
      kinds.add(e.kind)
      return true
    })
    if (kinds.size !== 20) throw Error('Exercise type coverage changed')
    const failures = await page.evaluate(async (lessons) => {
      const { execute } = await import('/execution.js')
      const { default: init, assess } = await import('/gpui/hall.js')
      await init()
      const errors = []
      for (const { exercise: e, id } of lessons) {
        try {
          const actual = ['py', 'js', 'ts', 'sql'].includes(e.kind)
            ? await execute(e, e.solution, new AbortController().signal)
            : ''
          const report = JSON.parse(assess(JSON.stringify(e), e.solution, actual))
          if (!report.pass) errors.push([id, report.output.slice(-240)])
        } catch (err) {
          errors.push([id, String(err).slice(-260)])
        }
      }
      return errors
    }, subset)
    console.log(
      subset.length,
      'exercises',
      kinds.size,
      'types',
      failures.length,
      'failed',
      failures.slice(0, 18),
    )
    if (failures.length) process.exitCode = 1
  } finally {
    await browser.close()
  }
})()
