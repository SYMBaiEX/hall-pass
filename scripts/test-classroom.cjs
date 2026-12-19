// Run with Node, Playwright and Chrome. The child server and database are disposable.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const { spawn } = require('node:child_process')
const { once } = require('node:events')
const fs = require('node:fs/promises')
const os = require('node:os')
const path = require('node:path')
const readline = require('node:readline')

async function capture(page, name) {
  const dir = process.env.HALL_PASS_CLASSROOM_CAPTURES
  if (!dir) return
  await fs.mkdir(dir, {recursive:true})
  await page.evaluate(() => document.fonts.ready)
  // A full-page capture keeps fixed elements at the current viewport offset.
  const offset = await page.evaluate(() => window.scrollY)
  await page.evaluate(() => window.scrollTo(0, 0))
  await page.screenshot({path:path.join(dir, name + '.png'), fullPage:true})
  await page.evaluate(y => window.scrollTo(0, y), offset)
}

async function test() {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'hallpass-demo-'))
  const server = spawn('python3', ['-B', '-m', 'classroom.server', '--port', '0', '--db', path.join(dir, 'demo.db')],
    {cwd: path.join(__dirname, '..'), stdio: ['ignore', 'pipe', 'inherit']})
  let browser
  try {
    const roles = {}
    for await (const line of readline.createInterface({ input: server.stdout })) {
      const match = /^(teacher|alex|sam): (http:.*)$/.exec(line)
      if (match) roles[match[1]] = match[2]
      if (Object.keys(roles).length === 3) break
    }
    assert.equal(Object.keys(roles).length, 3)
    browser = await chromium.launch({channel:'chrome', headless:true})
    const context = await browser.newContext()
    const errors = []
    context.setDefaultTimeout(5000)
    async function open(role, width) {
      const page = await context.newPage()
      page.on('pageerror', e => errors.push(e.message))
      await page.setViewportSize({width, height:800})
      await page.goto(roles[role])
      await page.waitForFunction(() => !location.hash)
      return page
    }
    const teacher = await open('teacher', 1240)
    await exercise(teacher, open)
    assert.deepEqual(errors, [])
    console.log('Classroom handoff passed')
  } finally {
    if (server.exitCode === null) {
      const closed = once(server, 'exit')
      server.kill()
      await closed
    }
    await browser?.close()
    await fs.rm(dir, {recursive:true, force:true})
  }
}
test().catch(e => { console.error(e); process.exitCode=1 })

async function exercise(teacher, open) {
  const fits = async page => assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth))
  async function checkTheme(page) {
    const theme = await page.evaluate(() => {
      const root = getComputedStyle(document.documentElement)
      return [root.colorScheme, root.backgroundColor, document.querySelector('meta[name="theme-color"]').content]
    })
    assert.deepEqual(theme, ['dark', 'rgb(8, 8, 8)', '#080808'])
  }
  async function checkFocus(control) {
    assert.ok(await control.evaluate(node => {
      const style = getComputedStyle(node)
      return node === document.activeElement && style.outlineStyle === 'solid' &&
        parseFloat(style.outlineWidth) >= 2 && style.outlineColor === 'rgb(99, 215, 255)'
    }))
  }
  async function checkArithmeticReading(reading) {
    await reading.getByRole('heading', {level:5, name:'Follow the water'}).waitFor()
    assert.equal(await reading.locator('strong').textContent(), 'each minute')
    assert.ok((await reading.locator('code').allTextContents()).includes('2 × 3 = 6'))
    assert.doesNotMatch(await reading.textContent(), /## |\*\*|`|Try your first check|Run|Submit/)
    assert.match(await reading.textContent(), /Enter the number only/)
  }
  async function checkScrollableBlock(page, block) {
    await block.waitFor()
    const lines = await block.evaluate(pre => {
      const style = getComputedStyle(pre)
      const height = pre.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom)
      return {
        physical: Math.round(height / parseFloat(style.lineHeight)),
        source: pre.textContent.replace(/\n$/, '').split('\n').length,
        overflows: pre.scrollWidth > pre.clientWidth
      }
    })
    assert.equal(lines.physical, lines.source)
    assert.ok(lines.overflows)
    await page.keyboard.press('Tab')
    await checkFocus(block)
    await page.keyboard.press('ArrowRight')
    await page.waitForFunction(pre => pre.scrollLeft > 0, await block.elementHandle())
    await fits(page)
  }
  const id = 'ge01-arithmetic-with-meaning'
  await teacher.locator('#sampleButton').waitFor()
  await capture(teacher, 'teacher')
  await teacher.keyboard.press('Tab')
  await checkFocus(teacher.locator('.skip-link'))
  await teacher.keyboard.press('Enter')
  await teacher.reload()
  await teacher.locator('#sampleButton').waitFor()

  // Inspect a code exercise without assigning it, and recover from an interrupted preview.
  const lessons = teacher.locator('#lessonSelect')
  const preview = teacher.locator('#taskPreview')
  await teacher.locator('#courseSelect').selectOption('Python from Scratch')
  await teacher.locator('#lessonSearch').fill('Arithmetic as a Model')
  assert.equal(await lessons.locator('option').count(), 1)
  await teacher.locator('#lessonSearch').fill('Hello, night shift')
  await lessons.selectOption('python-hello-night-shift')
  await preview.waitFor()
  await preview.locator('summary').press('Enter')
  await checkFocus(preview.locator('summary'))
  assert.equal(await teacher.locator('#previewTask code').textContent(), 'Dome ready')
  await preview.getByRole('heading', {name:'Read the line'}).waitFor()
  assert.ok((await preview.locator('strong').allTextContents()).includes('Run'))
  assert.equal(await preview.locator('pre').textContent(), 'print("Offline")')

  // Use the bundled lessons so these checks cover both tasks and readings.
  await teacher.locator('#courseSelect').selectOption('')
  await teacher.locator('#lessonSearch').clear()
  await lessons.selectOption('cs14-first-fit-arena')
  await preview.waitFor()
  await preview.locator('summary').press('Enter')
  assert.match(await preview.locator('pre code').textContent(), /self.value = initial\n\n    def add\(self, n\):/)
  await teacher.setViewportSize({width:320,height:780})
  await teacher.locator('#assignForm #taskPreview').waitFor()
  await fits(teacher)
  await capture(teacher, 'fenced-reading')
  const example = preview.getByRole('group', {name:'Lesson example, scroll horizontally'})
  const starter = preview.getByRole('group', {name:'Starter text, scroll horizontally'})
  await preview.locator('summary').focus()
  await checkScrollableBlock(teacher, example)
  await checkScrollableBlock(teacher, starter)
  await teacher.evaluate(() => { document.documentElement.style.fontSize = '200%' })
  await preview.locator('summary').focus()
  await example.evaluate(pre => { pre.scrollLeft = 0 })
  await checkScrollableBlock(teacher, example)
  await teacher.evaluate(() => { document.documentElement.style.fontSize = '' })
  await teacher.setViewportSize({width:1240,height:800})
  await teacher.locator('#reviewColumn #taskPreview').waitFor()
  await example.waitFor({state:'detached'})
  assert.equal(await preview.locator('pre[tabindex]').count(), 0)
  await lessons.selectOption('cs18-usability-simulation')
  assert.match(await teacher.locator('#previewTask pre code').textContent(), /^trial keys errors success\nT1 /)
  await fits(teacher)
  await lessons.selectOption('cs10-lesson-learning-as-optimization')
  await teacher.locator('#reviewColumn #taskPreview').waitFor()
  await preview.locator('summary').press('Enter')
  assert.match(await preview.locator('#previewReading > pre').textContent(), /\(prediction - target\) \*\* 2/)
  await teacher.route('**/api/preview', route => route.abort(), {times:1})
  await teacher.locator('#sampleButton').press('Enter')
  await teacher.getByText(/Preview unavailable. Choose Refresh/).waitFor()
  assert.ok(await preview.isHidden())
  assert.ok(await teacher.locator('#createAssignmentButton').isDisabled())
  await capture(teacher, 'preview-error')
  await teacher.locator('#refreshButton').click()
  await preview.waitFor()
  assert.equal(await lessons.inputValue(), id)
  assert.match(await teacher.locator('#criterionInput').inputValue(), /refill/)
  assert.equal(await teacher.locator('.assignment-card').count(), 0)
  const question = await teacher.locator('#previewTask').textContent()
  assert.match(question, /1280 litres/)
  assert.doesNotMatch(question, /Enter the number only/)
  assert.match(await teacher.locator('#previewReading').textContent(), /Enter the number only/)
  await capture(teacher, 'select')
  const create = await teacher.locator('#createAssignmentButton').boundingBox()
  const buttonBottom = create.y + create.height + await teacher.evaluate(() => scrollY)
  assert.ok(buttonBottom < 800)
  await teacher.emulateMedia({colorScheme:'dark', reducedMotion:'reduce'})
  await checkTheme(teacher)
  await teacher.setViewportSize({width:320,height:780})
  await teacher.locator('#assignForm #taskPreview').waitFor()
  await preview.locator('summary').press('Enter')
  await checkArithmeticReading(teacher.locator('#previewReading'))
  await fits(teacher)
  await capture(teacher, 'narrow-preview-dark')
  await teacher.setViewportSize({width:1240,height:800})
  await teacher.emulateMedia({colorScheme:'light'})
  await checkTheme(teacher)
  await preview.locator('summary').click()
  await teacher.locator('#criterionInput').fill('Show the equation and answer.')
  const created = teacher.waitForResponse('**/api/assignments').then(response => response.json())
  await teacher.locator('#createAssignmentButton').click()
  assert.match((await created).lesson.body, /## Try your first check[\s\S]*\*\*Submit\*\*/)
  await teacher.locator('#teacherAssignments').getByText(/Arithmetic as a Model/).first().waitFor()
  assert.ok(await teacher.locator('#teacherAssignments h3').first().evaluate(node => node === document.activeElement))
  await capture(teacher, 'assigned')
  await teacher.getByText('Class progress and private dates').click()
  const date = teacher.getByLabel('Private due date for Alex')
  await date.fill('2027-01-11T12:30')
  await teacher.getByRole('button', {name:'Save date'}).first().click()
  await teacher.getByText('Private date saved for Alex.').waitFor()
  await fits(teacher)
  const alex = await open('alex', 375)
  const work = '900 <sample> & a second line\nShow **steps** next.'
  const editor = alex.locator('#answerInput')
  await editor.waitFor()
  assert.equal(await alex.locator('#lessonTask').textContent(), question)
  assert.ok(await alex.locator('#assignmentNav').isHidden())
  const editorTop = (await editor.boundingBox()).y + await alex.evaluate(() => scrollY)
  assert.ok(editorTop < 800)
  console.log(`Create button bottom ${Math.round(buttonBottom)}px · Learner input top ${Math.round(editorTop)}px`)
  assert.doesNotMatch(await alex.locator('#workspaceMeta').textContent(), /No due date/)
  await capture(alex, 'learner')
  const brief = alex.getByText('Read the lesson brief', {exact:true})
  await brief.press('Enter')
  await checkFocus(brief)
  await checkArithmeticReading(alex.locator('#lessonBody'))
  await fits(alex)
  await capture(alex, 'learner-reading')
  await alex.emulateMedia({colorScheme:'dark', reducedMotion:'reduce'})
  const textSize = () => alex.locator('#lessonTask').evaluate(node => parseFloat(getComputedStyle(node).fontSize))
  const normal = await textSize()
  await alex.evaluate(() => { document.documentElement.style.fontSize = '200%' })
  assert.equal(await textSize(), normal * 2)
  await fits(alex)
  await brief.press('Space')
  assert.ok(await alex.locator('#lessonBody').isHidden())
  await capture(alex, 'learner-dark')
  await alex.evaluate(() => { document.documentElement.style.fontSize = '' })
  await alex.emulateMedia({colorScheme:'light'})
  await checkTheme(alex)
  await editor.focus()
  await checkFocus(editor)
  await capture(alex, 'learner-focus')
  await alex.context().setOffline(true)
  await alex.getByText('Browser offline', {exact:true}).waitFor()
  // Simulate a quota failure after a previous save and check the recovery.
  await editor.fill('9')
  await failDraftWrites(alex)
  await editor.fill('90')
  assert.equal(await alex.locator('#workState').textContent(), 'Unsaved')
  assert.match(await alex.locator('#draftStatus').textContent(), /not saved/)
  await restoreWrites(alex)
  await editor.fill(work)
  assert.equal(await alex.locator('#workState').textContent(), 'Saved here')
  await alex.locator('#discardDraftButton').click()
  await alex.locator('#cancelDiscardButton').click()
  await alex.context().setOffline(false)
  await alex.reload()
  await alex.waitForFunction(value => document.querySelector('#answerInput').value === value, work)
  await alex.locator('#previewButton').press('Enter')
  assert.equal(await alex.locator('#previewWork').textContent(), work)
  await fits(alex)
  await capture(alex, 'preview')

  // Drop the connection, then let the server commit but truncate its reply.
  // A success status alone must never erase the local copy.
  const attempts = []
  alex.on('request', request => {
    if (request.url().endsWith('/api/attempts')) attempts.push(request.postDataJSON())
  })
  const pending = alex.locator('#outboxPanel')
  const retry = alex.locator('#retryOutboxButton')
  const restore = alex.locator('#restoreOutboxButton')
  const send = alex.locator('#sendButton')
  await alex.context().setOffline(true)
  await alex.keyboard.press('Tab')
  await alex.keyboard.press('Tab')
  await checkFocus(send)
  await alex.keyboard.press('Enter')
  await pending.getByText(/automatically/).waitFor()
  await checkFocus(pending)
  await fits(alex)
  await capture(alex, 'waiting')
  const first = attempts[0]
  assert.equal(first.work, work)
  let receipt
  await alex.route('**/api/attempts', async route => {
    const response = await route.fetch()
    assert.equal(response.status(), 200)
    receipt = await response.json()
    await route.fulfill({status:200,contentType:'application/json',body:'{"id":'})
  }, {times:1})
  const reconnected = alex.waitForResponse('**/api/attempts')
  await alex.context().setOffline(false)
  await reconnected
  await pending.getByText(/automatically/).waitFor()
  assert.equal(receipt.id, first.attemptId)
  assert.equal(await alex.locator('#historyList .history-item').count(), 0)
  assert.equal(await alex.locator('#outboxWork').textContent(), work)
  await alex.keyboard.press('Tab')
  await checkFocus(pending.locator('summary'))
  await alex.keyboard.press('Enter')
  await alex.keyboard.press('Tab')
  await checkFocus(retry)
  await fits(alex)
  await capture(alex, 'retry')
  const other = await open('sam', 320)
  await other.locator('#answerInput').waitFor()
  assert.ok(await other.locator('#outboxPanel').isHidden())
  assert.equal(await other.locator('#answerInput').inputValue(), '')
  assert.doesNotMatch(await other.locator('#workspaceContent').textContent(), /900 <sample>/)
  await other.close()

  // Neither a missing response nor another actor's receipt confirms Alex's work.
  await alex.setViewportSize({width:1240,height:800})
  for (const fail of [
    route => route.abort('failed'),
    route => route.fulfill({json:{...receipt, student:'sam'}})
  ]) {
    await alex.route('**/api/attempts', async route => {
      assert.ok(await restore.isDisabled())
      await fail(route)
    }, {times:1})
    await retry.press('Enter')
    await pending.getByText(/automatically/).waitFor()
    await checkFocus(pending)
    assert.equal(await alex.locator('#outboxWork').textContent(), work)
    await fits(alex)
  }
  await capture(alex, 'retry-desktop')
  // The valid retry stands even if the follow-up state request fails.
  await alex.route('**/api/state', route => route.abort(), {times:1})
  await retry.press('Enter')
  await alex.getByText('Refresh failed', {exact:true}).waitFor()
  const confirmed = alex.locator('#historyList .receipt-line')
  await confirmed.waitFor()
  await checkFocus(confirmed)
  assert.ok((await confirmed.textContent()).includes(first.attemptId.slice(0, 10)))
  assert.deepEqual(attempts, Array(5).fill(first))
  assert.equal(await alex.locator('#historyList .work-sample').textContent(), work)
  assert.ok(await pending.isHidden())
  await alex.locator('#refreshButton').press('Enter')
  await alex.getByText('Connected locally', {exact:true}).waitFor()
  assert.equal(await alex.locator('#historyList .history-item').count(), 1)
  await capture(alex, 'confirmed')
  await alex.setViewportSize({width:375,height:800})
  await teacher.reload()
  const draft = teacher.locator('#teacherAssignments textarea').first()
  await teacher.locator('#nextReview').press('Enter')
  await checkFocus(draft)
  await capture(teacher, 'review')
  await draft.fill('Show the refill in your equation.')
  await teacher.locator('#teacherAssignments').getByRole('button', {name:/feedback|return/i}).first().click()
  await teacher.locator('#teacherAssignments').getByText('Show the refill in your equation.').first().waitFor({state:'attached'})
  await alex.reload()
  await alex.locator('#writerHelp').getByText('Show the refill in your equation.').waitFor()
  await capture(alex, 'feedback')
  await editor.fill('1280 - 45 × 12 + 160 = 900')
  await alex.locator('#previewButton').click()
  // A reload can confirm a lost reply from the class history without another POST.
  const revision = alex.waitForRequest('**/api/attempts')
  await alex.route('**/api/attempts', async route => {
    assert.equal((await route.fetch()).status(), 200)
    await route.abort('failed')
  }, {times:1})
  await alex.locator('#sendButton').click()
  const second = (await revision).postDataJSON()
  assert.equal(second.previous, first.attemptId)
  assert.notEqual(second.attemptId, first.attemptId)
  await pending.getByText(/automatically/).waitFor()
  await alex.reload()
  await alex.locator('#historyList').getByText(/1280/).first().waitFor({state:'attached'})
  assert.equal(await alex.locator('#historyList .history-item').count(), 2)
  assert.ok(await pending.isHidden())
  assert.equal(attempts.length, 6)
  await fits(alex)
  await alex.getByText('Compare with previous version').click()
  await capture(alex, 'revised')
  assert.equal(await alex.locator('.compare-previous pre').textContent(), work)
  await fits(alex)
  await teacher.reload()
  await teacher.getByText('Compare with previous version').click()
  assert.equal(await teacher.locator('.compare-previous pre').textContent(), work)
  await teacher.setViewportSize({width:320,height:780})
  await teacher.getByText('Class progress and private dates').click()
  await fits(teacher)
  await capture(teacher, 'narrow')
  const sam = await open('sam', 390)
  await sam.locator('#answerInput').waitFor()
  assert.match(await sam.locator('#workspaceMeta').textContent(), /No due date/)
  assert.equal(await sam.locator('#answerInput').inputValue(), '')
  assert.doesNotMatch(await sam.locator('#historyList').textContent(), /refill|1280|900/)

  // Two assignments restore the switcher without losing a draft.
  await sam.locator('#answerInput').fill('Work in progress')
  await teacher.locator('#lessonSearch').fill('Arithmetic as a Model')
  await lessons.selectOption(id)
  await preview.waitFor()
  const criterion = 'Explain the units. **L** means `litres`.'
  await teacher.locator('#criterionInput').fill(criterion)
  await teacher.locator('#classDeadline summary').click()
  await teacher.locator('#dueInput').fill('2027-02-01T10:15')
  await teacher.locator('#classDeadline summary').click()
  assert.doesNotMatch(await teacher.locator('#classDeadline summary').textContent(), /optional/)
  await teacher.locator('#createAssignmentButton').press('Enter')
  await teacher.locator('#teacherAssignments').getByText('Explain the units.').waitFor()
  await sam.locator('#refreshButton').click()
  await sam.locator('#assignmentNav').waitFor()
  await sam.locator('#assignmentNav').getByText('Explain the units.').waitFor()
  await sam.locator('.assignment-choice[aria-current="false"]').press('Enter')
  assert.equal(await sam.locator('#answerInput').inputValue(), '')
  assert.equal(await sam.locator('#criterionText').textContent(), criterion)
  assert.doesNotMatch(await sam.locator('#workspaceMeta').textContent(), /No due date/)
  await sam.locator('.assignment-choice[aria-current="false"]').press('Enter')
  assert.equal(await sam.locator('#answerInput').inputValue(), 'Work in progress')
  await fits(sam)
  await capture(sam, 'multiple')

  // The same code must fit inside an assigned brief, including the teacher's
  // review card and the learner's narrower workspace.
  await teacher.locator('#lessonSearch').clear()
  await lessons.selectOption('cs14-first-fit-arena')
  await preview.waitFor()
  await teacher.locator('#criterionInput').fill('Explain how to change the starter.')
  await teacher.locator('#createAssignmentButton').press('Enter')
  const assigned = teacher.locator('.assignment-card').filter({hasText:'A Bounded First-Fit Arena'})
  await assigned.locator('.assignment-details summary').press('Enter')
  await checkScrollableBlock(teacher, assigned.getByRole('group', {name:'Lesson example, scroll horizontally'}))
  await sam.setViewportSize({width:320,height:780})
  await sam.locator('#refreshButton').click()
  await sam.getByRole('button', {name:/A Bounded First-Fit Arena/}).press('Enter')
  await sam.getByText('Read the lesson brief', {exact:true}).press('Enter')
  await checkScrollableBlock(sam, sam.getByRole('group', {name:'Lesson example, scroll horizontally'}))
  await capture(sam, 'learner-code')
  await exerciseConcurrentEdits(sam, open)
}

async function failDraftWrites(page) {
  await page.evaluate(() => {
    window.originalSetItem = Storage.prototype.setItem
    Storage.prototype.setItem = function(key, value) {
      if (key.includes('.draft.')) throw new DOMException('Full', 'QuotaExceededError')
      window.originalSetItem.call(this, key, value)
    }
  })
}

async function restoreWrites(page) {
  await page.evaluate(() => { Storage.prototype.setItem = window.originalSetItem })
}

async function exerciseConcurrentEdits(page, open) {
  await page.clock.install()
  const editor = page.locator('#answerInput')
  const refresh = page.locator('#refreshButton')
  const first = page.getByRole('button', {name:/Show the equation/})
  const second = page.getByRole('button', {name:/Explain the units/})
  const posts = []
  let reads = 0
  page.on('request', request => {
    if (request.url().endsWith('/api/attempts')) posts.push(request.postDataJSON())
    if (request.url().endsWith('/api/state')) reads++
  })

  // A queued response retries while the next assignment has unsaved edits.
  await first.press('Enter')
  await page.getByText('Read the lesson brief', {exact:true}).press('Enter')
  await page.route('**/api/attempts', route => route.abort(), {times:1})
  await page.locator('#previewButton').press('Enter')
  await page.locator('#sendButton').press('Enter')
  await page.locator('#outboxPanel').getByText(/automatically/).waitFor()
  await second.press('Enter')
  await editor.fill('Old draft')
  await failDraftWrites(page)
  await editor.fill('Newer unsaved draft')
  let release
  const hold = new Promise(resolve => { release = resolve })
  await page.route('**/api/attempts', async route => {
    await hold
    await route.fulfill({status:403, json:{error:'Reopen your role link'}})
  }, {times:1})
  const sending = page.waitForRequest('**/api/attempts')
  await page.clock.fastForward(16000)
  await sending
  const focusedStatus = await page.locator('#workState').textContent()
  const disabled = await refresh.isDisabled()
  await refresh.evaluate(button => button.click())
  await page.locator('#workspaceHeading').focus()
  release()
  await page.locator('#errorBanner').waitFor()
  await page.clock.fastForward(31000)
  await page.evaluate(() => dispatchEvent(new Event('online')))
  await page.clock.fastForward(100)
  assert.deepEqual({
    focusedStatus, disabled, reads, posts: posts.length,
    blurredStatus: await page.locator('#workState').textContent(),
    value: await editor.inputValue()
  }, {
    focusedStatus:'Unsaved', disabled:true, reads:0, posts:2,
    blurredStatus:'Unsaved', value:'Newer unsaved draft'
  })
  assert.match(await second.textContent(), /Unsaved/)
  await capture(page, 'unsaved')
  await first.press('Enter')
  assert.ok(await page.locator('#retryOutboxButton').isDisabled())
  assert.match(await page.locator('#outboxMessage').textContent(), /role link/)
  await capture(page, 'paused')
  await second.press('Enter')
  assert.equal(await editor.inputValue(), 'Newer unsaved draft')
  await restoreWrites(page)
  await editor.fill('Final saved work')
  assert.equal(await page.locator('#workState').textContent(), 'Saved here')

  // A new tab with the current role link resumes the same copy.
  await page.close()
  const reopened = await open('sam', 1240)
  await reopened.getByRole('button', {name:/Show the equation.*Received by teacher/}).press('Enter')
  assert.equal(await reopened.locator('#historyList .work-sample').textContent(), posts[0].work)
  assert.ok((await reopened.locator('.receipt-line').textContent()).includes(posts[0].attemptId.slice(0, 10)))
  await reopened.getByRole('button', {name:/Explain the units/}).press('Enter')
  assert.equal(await reopened.locator('#answerInput').inputValue(), 'Final saved work')

  // A rejected revision must wait for explicit action. A rejected role link
  // must also stop retrying, even if the browser signals a reconnect.
  await reopened.clock.install()
  let requests = 0
  await reopened.route('**/api/attempts', route => {
    requests++
    return route.fulfill({status:requests === 1 ? 409 : 401, json:{error:'Recheck this response'}})
  })
  await reopened.locator('#previewButton').press('Enter')
  await reopened.locator('#sendButton').press('Enter')
  await reopened.getByRole('heading', {name:'Hand-in needs attention'}).waitFor()
  await reopened.clock.fastForward(31000)
  await reopened.evaluate(() => dispatchEvent(new Event('online')))
  assert.equal(requests, 1)
  await reopened.locator('#retryOutboxButton').press('Enter')
  await reopened.getByRole('heading', {name:'Role link expired'}).waitFor()
  await reopened.clock.fastForward(31000)
  await reopened.evaluate(() => dispatchEvent(new Event('online')))
  assert.ok(await reopened.locator('#retryOutboxButton').isDisabled())
  assert.equal(requests, 2)
}
