const { chromium } = require('playwright')
const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs/promises')
const path = require('node:path')

const origin = 'https://test.local'
const actor = 'a'.repeat(64)
const profile = { displayName: 'Taylor Lee', email: 'taylor.lee@example.test', createdAt: '2026-12-01T12:30:00Z' }
const svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" fill="#191919"/><text x="16" y="21" text-anchor="middle" fill="#ffc27c" font-size="16">H</text></svg>'

test('cloud lab sandbox, assessment, offline, XSS safety, responsive layout and sign-out', async () => {
  const browser = await chromium.launch(process.env.CI ? {} : { channel: 'chrome' })
  try {
    const context = await browser.newContext({
      viewport: { width: 1440, height: 900 },
      reducedMotion: 'reduce',
    })
    const page = await context.newPage()
    page.setDefaultTimeout(5000)
    const errors = []
    const posts = []
    const runs = []
    const submissions = []
    let verified = false
    let failNextRun = false
    let starts = 0
    let signedOut = false
    let meAuth = true
    page.on('pageerror', (error) => errors.push(error.message))

    await page.route('**/*', async (route) => {
      const request = route.request()
      const url = new URL(request.url())
      if (url.host !== 'test.local') return route.abort()
      const file = url.pathname
      if (file === '/lab') {
        const html = await fs.readFile(path.join(__dirname, '../website/lab.html'), 'utf8')
        const data = encodeURIComponent(JSON.stringify(profile))
        return route.fulfill({
          contentType: 'text/html',
          body: html.replace('<body>', `<body data-hosted data-actor="${actor}" data-profile="${data}">`),
        })
      }
      if (['/base.css', '/lab.css', '/shell.js', '/lab.js', '/offline.js'].includes(file))
        return route.fulfill({
          contentType: file.endsWith('.css') ? 'text/css' : 'text/javascript',
          path: path.join(__dirname, '../website', file),
        })
      if (file.startsWith('/media/') && file.endsWith('.svg'))
        return route.fulfill({ contentType: 'image/svg+xml', body: svg })
      if (file === '/') return route.fulfill({ contentType: 'text/html', body: 'Signed out' })
      if (file.startsWith('/api/')) {
        const headers = request.headers()
        posts.push({
          path: file,
          method: request.method(),
          contentType: headers['content-type'],
          origin: headers.origin,
          body: request.postData(),
        })
        if (file === '/api/me') {
          if (!meAuth) return route.fulfill({ status: 401, json: { ok: false } })
          return route.fulfill({
            json: {
              actor,
              hosted: true,
              email: profile.email,
              displayName: profile.displayName,
              expiresAt: Date.now() + 3600000,
            },
          })
        }
        if (file === '/api/assess/status') return route.fulfill({ json: { verified } })
        if (file === '/api/assess/start') {
          return route.fulfill({
            json: {
              id: 'assessment-' + ++starts,
              prompt: 'Print the word pass exactly.\n<img id="prompt-xss" src="x">',
              language: 'python',
              starter: 'print("start")\n',
            },
          })
        }
        if (file === '/api/assess/submit') {
          const body = request.postDataJSON()
          submissions.push(body)
          const passed = body.source.includes('pass')
          if (passed) verified = true
          return route.fulfill({
            json: {
              passed,
              feedback: passed
                ? 'Hidden test passed. <img id="feedback-xss" src="x">'
                : 'Not yet: the hidden test expected different output. <script id="feedback-xss"></script>',
            },
          })
        }
        if (file === '/api/run') {
          if (failNextRun) {
            failNextRun = false
            return route.fulfill({ status: 503, json: { error: 'Isolated runner unavailable' } })
          }
          const body = request.postDataJSON()
          runs.push(body)
          return route.fulfill({
            json: {
              stdout: 'mock stdout\n<img id="run-xss" src="x">\n',
              stderr: '',
              exitCode: 0,
            },
          })
        }
        if (file === '/api/auth/sign-out') {
          assert.equal(request.postDataJSON().actor, actor)
          signedOut = true
          return route.fulfill({ json: { success: true } })
        }
      }
      return route.abort()
    })

    await page.goto(origin + '/lab')
    await page.waitForFunction(() => document.getElementById('run')?.disabled === false)
    assert.equal(await page.locator('h1').first().textContent(), 'Cloud lab')
    assert.deepEqual(await page.locator('#language option').allTextContents(), [
      'Python',
      'JavaScript',
      'TypeScript',
      'Rust',
      'Go',
      'C++',
      'C',
    ])
    assert.deepEqual(
      await page.locator('#language option').evaluateAll((options) => options.map((option) => option.value)),
      ['python', 'javascript', 'typescript', 'rust', 'go', 'cpp', 'c'],
    )
    await page.waitForFunction(() =>
      document.getElementById('assessment-status')?.textContent.includes('Start one server-issued assessment'),
    )

    await page.selectOption('#language', 'javascript')
    assert((await page.locator('#source').inputValue()).includes('Hello from JavaScript'))
    await page.locator('#run').click()
    await page.waitForFunction(() => document.getElementById('exit-code').textContent === '0')
    assert((await page.locator('#stdout').textContent()).includes('mock stdout'))
    assert((await page.locator('#stdout').textContent()).includes('<img id="run-xss"'))
    assert.equal(await page.locator('#run-xss').count(), 0)
    assert.equal(runs.length, 1)
    assert.deepEqual(Object.keys(runs[0]).sort(), ['language', 'source'])
    assert.equal(runs[0].language, 'javascript')

    failNextRun = true
    await page.locator('#run').click()
    await page.waitForFunction(() =>
      document.getElementById('lab-banner')?.textContent.includes('Isolated runner unavailable'),
    )
    assert((await page.locator('#stderr').textContent()).includes('Isolated runner unavailable'))

    await page.locator('#source').fill('x'.repeat(64 * 1024 + 1))
    assert(await page.locator('#run').isDisabled())
    assert((await page.locator('#byte-count').textContent()).includes('over limit'))
    await page.locator('#source').fill('console.log("within limit")\n')
    await page.waitForFunction(() => document.getElementById('run')?.disabled === false)

    await page.locator('#start').click()
    await page.locator('#prompt:not([hidden])').waitFor()
    assert.equal(await page.locator('#language').inputValue(), 'python')
    assert(await page.locator('#language').isDisabled())
    assert((await page.locator('#prompt').textContent()).includes('<img id="prompt-xss"'))
    assert.equal(await page.locator('#prompt-xss').count(), 0)

    await page.locator('#submit').click()
    await page.locator('#feedback.failed').waitFor()
    assert((await page.locator('#feedback').textContent()).includes('Not yet'))
    assert.equal(await page.locator('#feedback-xss').count(), 0)
    assert.deepEqual(Object.keys(submissions[0]).sort(), ['id', 'source'])
    await page.waitForFunction(() => document.getElementById('submit')?.hidden === true)
    assert.equal(await page.locator('#start').textContent(), 'Start new assessment')

    await page.locator('#start').click()
    await page.waitForFunction(() => document.getElementById('feedback')?.textContent.includes('Assessment loaded'))
    await page.locator('#source').fill('print("pass")\n')
    await page.locator('#submit').click()
    await page.locator('#verified-badge:not([hidden])').waitFor()
    assert((await page.locator('#feedback').textContent()).includes('Hidden test passed'))
    assert.equal(await page.locator('#feedback-xss').count(), 0)
    assert.equal(submissions.length, 2)
    assert.notEqual(submissions[0].id, submissions[1].id)

    await context.setOffline(true)
    await page.locator('#offline-banner:not([hidden])').waitFor()
    assert(await page.locator('#run').isDisabled())
    assert((await page.locator('#connection-text').textContent()) === 'Offline')
    await context.setOffline(false)
    await page.waitForFunction(() => document.getElementById('offline-banner')?.hidden === true)
    await page.waitForFunction(() => document.getElementById('run')?.disabled === false)

    for (const width of [320, 390, 768, 1440]) {
      await page.setViewportSize({ width, height: 900 })
      await page.evaluate(() => document.fonts.ready)
      assert(
        await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
        'horizontal overflow at ' + width,
      )
    }

    await page.setViewportSize({ width: 1440, height: 900 })
    const download = 'hallpass-offline-actor-older-' + actor
    await page.evaluate(async name => { await caches.open(name) }, download)
    await page.locator('#hp-user').click()
    await page.locator('#signout').click()
    await page.waitForURL(origin + '/')
    assert(signedOut)
    assert.equal(await page.evaluate(name => caches.has(name), download), false)

    meAuth = false
    await page.goto(origin + '/lab')
    await page.getByRole('heading', {name: 'Session expired'}).waitFor()
    assert.equal(await page.locator('.lab-error a.btn-primary').getAttribute('href'), '/?signin=1&next=%2Flab')

    assert(posts.length > 0)
    for (const post of posts) {
      assert.equal(post.method, 'POST', post.path)
      assert.match(post.contentType || '', /^application\/json/, post.path)
      if (post.origin) assert.equal(post.origin, origin, post.path)
    }
    assert.deepEqual(errors, [])
  } finally {
    await browser.close()
  }
})
