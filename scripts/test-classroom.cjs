// Run with Node, Playwright and Chrome. The child server and database are disposable.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const { spawn } = require('node:child_process')
const { once } = require('node:events')
const fs = require('node:fs/promises')
const os = require('node:os')
const path = require('node:path')
const readline = require('node:readline')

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
  const id = 'ge01-arithmetic-with-meaning'
  await teacher.locator('#lessonSearch').fill('Arithmetic as a Model')
  await teacher.locator('#lessonSelect').selectOption(id)
  await teacher.locator('#criterionInput').fill('Show the equation and answer.')
  await teacher.locator('#createAssignmentButton').click()
  await teacher.locator('#teacherAssignments').getByText(/Arithmetic as a Model/).first().waitFor()
  await teacher.getByText('Class progress and private dates').click()
  const date = teacher.getByLabel('Private due date for Alex')
  await date.fill('2027-01-11T12:30')
  await teacher.getByRole('button', {name:'Save date'}).first().click()
  await teacher.getByText('Private date saved for Alex.').waitFor()
  await fits(teacher)
  const alex = await open('alex', 375)
  const work = '900 <sample> & a second line\nShow steps next.'
  const editor = alex.locator('#answerInput')
  await editor.waitFor()
  assert.doesNotMatch(await alex.locator('#workspaceMeta').textContent(), /No due date/)
  await editor.fill(work)
  await alex.locator('#discardDraftButton').click()
  await alex.locator('#cancelDiscardButton').click()
  await alex.reload()
  await alex.waitForFunction(value => document.querySelector('#answerInput').value === value, work)
  await alex.locator('#previewButton').click()
  assert.equal(await alex.locator('#previewWork').textContent(), work)
  await fits(alex)
  let first
  await alex.route('**/api/attempts', async route => {
    first = route.request().postDataJSON()
    const response = await route.fetch()
    assert.equal(response.status(), 200)
    await route.abort('failed')
  }, {times:1})
  await alex.locator('#sendButton').click()
  await alex.locator('#retryOutboxButton').waitFor()
  const resent = alex.waitForRequest('**/api/attempts')
  await alex.locator('#retryOutboxButton').click()
  assert.deepEqual((await resent).postDataJSON(), first)
  await alex.locator('#historyList').getByText(/900/).first().waitFor({state:'attached'})
  await teacher.reload()
  const draft = teacher.locator('#teacherAssignments textarea').first()
  await draft.fill('Show the refill in your equation.')
  await teacher.locator('#teacherAssignments').getByRole('button', {name:/feedback|return/i}).first().click()
  await teacher.locator('#teacherAssignments').getByText('Show the refill in your equation.').first().waitFor({state:'attached'})
  await alex.reload()
  await alex.locator('#writerHelp').getByText('Show the refill in your equation.').waitFor()
  await editor.fill('1280 - 45 × 12 + 160 = 900')
  await alex.locator('#previewButton').click()
  const revision = alex.waitForRequest('**/api/attempts')
  await alex.locator('#sendButton').click()
  const second = (await revision).postDataJSON()
  assert.equal(second.previous, first.attemptId)
  assert.notEqual(second.attemptId, first.attemptId)
  await alex.locator('#historyList').getByText(/1280/).first().waitFor({state:'attached'})
  await fits(alex)
  await alex.getByText('Compare with previous version').click()
  assert.equal(await alex.locator('.compare-previous pre').textContent(), work)
  await fits(alex)
  await teacher.reload()
  await teacher.getByText('Compare with previous version').click()
  assert.equal(await teacher.locator('.compare-previous pre').textContent(), work)
  await teacher.setViewportSize({width:320,height:780})
  await teacher.getByText('Class progress and private dates').click()
  await fits(teacher)
  const sam = await open('sam', 390)
  await sam.locator('#answerInput').waitFor()
  assert.match(await sam.locator('#workspaceMeta').textContent(), /No due date/)
  assert.equal(await sam.locator('#answerInput').inputValue(), '')
  assert.doesNotMatch(await sam.locator('#historyList').textContent(), /refill|1280|900/)
}
