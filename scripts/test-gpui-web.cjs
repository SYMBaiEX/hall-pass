const { chromium } = require('playwright')
const fs = require('node:fs/promises')
const assert = require('node:assert/strict')
;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-swiftshader'] })
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 850 } })
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))

    let activity
    const fixtures = {}
    for (const file of await fs.readdir('website/.study/data/lessons')) {
      const { exercise } = JSON.parse(await fs.readFile('website/.study/data/lessons/' + file))
      fixtures[exercise.kind] = exercise
    }
    await page.route('**/*', async (route) => {
      const path = new URL(route.request().url()).pathname
      if (path === '/workspace')
        return route.fulfill({
          contentType: 'text/html',
          body: (await fs.readFile('website/workspace.html', 'utf8')).replace(
            '<body>',
            '<body data-actor="local" data-hosted>',
          ),
        })
      if (path.startsWith('/runtime/')) return route.fulfill({ path: 'website/public' + path })
      if (activity && path.startsWith('/data/lessons/')) {
        const lesson = JSON.parse(await fs.readFile('website/.study' + path))
        return route.fulfill({
          json: {
            ...lesson,
            exercise: {
              ...fixtures[activity],
              task: 'Practice task',
              feedback: 'Well done.',
              ...(activity === 'portfolio'
                ? { starter: fixtures.portfolio.solution, options: ['First criterion'] }
                : activity === 'js'
                  ? { starter: 'let x = 0', tests: 'console.log(x)', expected: '1', files: {} }
                  : {}),
            },
          },
        })
      }
      if (path.startsWith('/data/')) return route.fulfill({ path: 'website/.study' + path })
      if (path === '/learn') return route.fulfill({ body: 'lesson' })
      return route.fulfill({ path: 'website' + path })
    })
    await page.goto('https://test.local/workspace')
    await page.waitForTimeout(1500)
    await page.waitForTimeout(1300)
    for (activity of ['answer', 'js', 'rate', 'portfolio']) {
      await page.mouse.click(130, 320)
      await page.waitForTimeout(400)
      if (activity === 'answer' || activity === 'js') {
        if (activity === 'answer') {
          await page.mouse.click(760, 160)
          await page.keyboard.type(fixtures.answer.solution)
        } else {
          await page.mouse.click(800, 270)
          await page.keyboard.press('End')
          await page.keyboard.press('Backspace')
          await page.keyboard.type('1')
        }
        await page.waitForTimeout(300)
      }
      if (activity === 'rate') {
        for (let i = 0; i < 5; i++) {
          await page.mouse.click(1242, 169)
          await page.waitForTimeout(75)
        }
      }
      await page.mouse.click(700, { answer: 220, js: 605, rate: 308, portfolio: 580 }[activity])
      await page.waitForTimeout(500)
      if (activity === 'portfolio') {
        await page.mouse.click(1220, 812)
        await page.waitForTimeout(250)
        await page.mouse.wheel(0, 2500)
        await page.waitForTimeout(450)
      }
      await page.mouse.click(800, { answer: 386, js: 504, rate: 477, portfolio: 807 }[activity])
      await page.waitForTimeout(350)
      const state = await page.evaluate(() => JSON.parse(localStorage.getItem('hallpass.practice.v1.local')))
      console.log(activity, 'completed')
      assert.equal(
        state?.statuses?.['ge01-arithmetic-with-meaning']?.status,
        activity === 'portfolio' ? 'self-reviewed' : 'checked',
      )
      assert.equal(await page.locator('dialog').count(), 0)
      await page.evaluate(() => localStorage.clear())
      await page.mouse.click(65, 25)
      await page.waitForTimeout(300)
    }
    // The canvas has no DOM controls. Use the fixed viewport and verify the persisted edit.
    const controls = {
      pair: [670, 168],
      circuit: [670, 168],
      utxo: [720, 187],
      locks: [740, 187],
      tlv: [1030, 192],
      line: [1242, 168],
      votes: [1242, 168],
      pods: [1242, 168],
      pick: [700, 180],
      order: [700, 212],
      mine: [666, 355],
      hash: [780, 165],
      sig: [780, 165],
      sql: [780, 270],
      py: [780, 270],
      ts: [780, 270],
    }
    const missing = []
    for (activity of Object.keys(controls)) {
      await page.mouse.click(130, 320)
      await page.waitForTimeout(450)
      await page.mouse.click(...controls[activity])
      if (['hash', 'sig', 'sql', 'py', 'ts'].includes(activity)) {
        await page.keyboard.press('End')
        await page.keyboard.type('x')
      }
      await page.waitForTimeout(300)
      const draft = await page.evaluate(
        () =>
          JSON.parse(localStorage.getItem('hallpass.practice.v1.local'))?.drafts?.[
            'ge01-arithmetic-with-meaning'
          ],
      )
      if (!draft || draft.exerciseId !== fixtures[activity]?.id) missing.push(activity)
      console.log(activity, draft?.text?.slice(0, 20))
      await page.mouse.click(65, 25)
      await page.waitForTimeout(350)
      await page.evaluate(() => localStorage.clear())
    }
    activity = 'js'
    await page.mouse.click(130, 320)
    await page.waitForTimeout(500)
    await page.setViewportSize({ width: 390, height: 844 })
    await page.waitForTimeout(500)
    await page.mouse.move(220, 450)
    await page.mouse.wheel(0, 6000)
    await page.waitForTimeout(500)
    await page.screenshot({ path: '.build/workspace.png' })
    assert.equal(await page.locator('canvas').count(), 1)
    assert.deepEqual(errors, [])
    assert.deepEqual(missing, [])
  } finally {
    await browser.close()
  }
})()
