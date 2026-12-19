// Generated web app with an isolated signed-in browser. No live identity,
// external requests, or pre-seeded installs.
const { test } = require('node:test')
const assert = require('node:assert/strict')
const { readFile } = require('node:fs/promises')
const { chromium } = require('playwright')

const origin = 'https://marketplace.test'
const profile = encodeURIComponent(JSON.stringify({ displayName: 'Test Learner', email: 'local@example.test' }))
const path = 'edu.fieldnotes'
const lesson = 'outage'

test('fresh GPUI, selective website installs, deep links and separate local libraries', async t => {
  const browser = await chromium.launch(process.env.CI ? {} : { channel: 'chrome' })
  t.after(() => browser.close())
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } })
  page.setDefaultTimeout(6000)
  const errors = [], downloads = []
  let actor = 'a'.repeat(64)
  page.on('pageerror', error => errors.push(error.message))
  await page.route('**/*', async route => {
    const url = new URL(route.request().url())
    if (url.origin !== origin) return route.abort()
    const file = url.pathname
    if (file.startsWith('/api/')) return route.fulfill({ status: 503, json: {} })
    if (file.startsWith('/data/lessons/') || file.startsWith('/data/assets/') || file.startsWith('/gpui/'))
      downloads.push(file)
    if (['/dashboard','/curriculum','/workspace','/learn'].includes(file)) {
      const template = file === '/dashboard' ? '/workspace' : file
      const html = await readFile('website/.study' + template + '.html','utf8')
      return route.fulfill({ contentType:'text/html', body:html.replace('<body>',
        `<body data-hosted data-actor="${actor}" data-provider="email" data-profile="${profile}">`) })
    }
    const root = file.startsWith('/orbit/') ? 'website/public' : 'website/.study'
    return route.fulfill({path:root + file})
  })
  const browse = () => page.goto(origin + '/curriculum?marketplace=1')
  const selected = () => page.evaluate(async () => (await window.HallPass.catalog()).map(p => p.id))
  const install = id => page.locator('[data-install="' + id + '"]').click()
  const remove = id => page.locator('[data-remove="' + id + '"]').click()
  const verifyWidth = async () => {
    assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth))
    if (process.env.HP_SHOTS) await page.screenshot({path:process.env.HP_SHOTS + '/market-' + page.viewportSize().width + '.png'})
  }
  await page.addInitScript(() => Object.defineProperty(navigator, 'gpu', {value:undefined}))
  await page.goto(origin + '/dashboard')
  await page.waitForURL(origin + '/curriculum?marketplace=1')
  await page.getByRole('heading',{ name:'Field Notes' }).waitFor()
  assert((await page.locator('[data-install]').count()) >= 9)
  assert.deepEqual(await selected(), [])
  await verifyWidth()
  await page.setViewportSize({width:375,height:790})
  await verifyWidth()
  const sample = page.getByRole('region',{name:'Try a subject'})
  const choose = name => sample.getByRole('button',{name,exact:true}).press('Enter')
  async function checkSolved(name) {
    const install = sample.getByRole('button',{name:'Install '+name})
    await install.waitFor()
    assert.ok(await install.evaluate(button => {
      const answer = document.activeElement
      return answer.matches('.sample-line [aria-pressed=true]') &&
        answer.getBoundingClientRect().top >= document.querySelector('#site-header').getBoundingClientRect().bottom &&
        button.getBoundingClientRect().bottom <= innerHeight
    }), 'The selected answer and Install action should be visible together')
  }
  await sample.waitFor()
  assert(await sample.locator('img').evaluate(img => img.complete && img.naturalWidth > 0))
  await choose('Pump for 1 minute')
  await sample.getByText('8 − (2 × 1) = 6 litres').waitFor()
  await choose('Compare paths')
  const focused = locator => locator.evaluate(el => el === document.activeElement)
  assert(await focused(sample.getByRole('button',{name:'Back to example'})))
  assert.equal(await sample.getByRole('article').count(),4)
  for (const width of [1440,320]) {
    await page.setViewportSize({width,height:800})
    await verifyWidth()
    if (process.env.HP_SHOTS) await sample.screenshot({path:process.env.HP_SHOTS + '/compare-'+width+'.png'})
  }
  await choose('Try Coding')
  assert(await focused(sample.getByRole('button',{name:'Coding',exact:true})))
  await choose('12 degrees')
  await choose('Compare paths')
  await choose('Resume Math')
  await sample.getByText('8 − (2 × 1) = 6 litres').waitFor()
  for (let minute = 1; minute <= 3; minute++) {
    if (minute > 1) await choose('Pump for 1 minute')
    await choose('2 litres')
    await sample.getByText('8 − (2 × '+minute+') = '+(8-2*minute)+' litres').waitFor()
    assert.match(await sample.locator('.sample-hint').textContent(), /After all 3 minutes, 2 litres remain/)
  }
  await choose('3 litres')
  await checkSolved('General Education')
  if (process.env.HP_SHOTS) await page.screenshot({path:process.env.HP_SHOTS + '/math-solved.png'})
  await choose('Start over')
  await page.setViewportSize({width:320,height:720})
  await choose('AI')
  await choose('One saves the report')
  await sample.locator('.sample-hint').waitFor()
  await choose('One adjusts its predictions')
  await checkSolved('Artificial Intelligence')
  if (process.env.HP_SHOTS) await page.screenshot({path:process.env.HP_SHOTS + '/ai-solved.png'})
  assert(await sample.getByRole('button',{name:'Resume Coding'}).evaluate(el => el.getBoundingClientRect().bottom <= innerHeight))
  await choose('Resume Coding')
  await sample.locator('.sample-hint').waitFor()
  await choose('15 degrees')
  await choose('Compare paths')
  await choose('Review AI')
  await sample.getByRole('button',{name:'Review Coding'}).waitFor()
  await choose('Compare paths')
  await choose('Back to example')
  assert(await focused(sample.getByRole('button',{name:'AI',exact:true})))
  await page.setViewportSize({width:375,height:790})
  assert.deepEqual(await selected(), [])
  const shortMatches = await page.evaluate(() => {
    const titles = ['C# basics', 'C basics', 'C++ basics', 'AI basics', 'Blockchain basics']
    return ['C#', 'c# basics', 'AI'].map(term => titles.filter(window.hpPathQuery(term).matches))
  })
  assert.deepEqual(shortMatches, [['C# basics'], ['C# basics'], ['AI basics']])
  const query = page.getByRole('searchbox')
  for (const [term, subject, topic] of [['CS','Computer Science','Logic'],['Math','General Education','Math'],['coding','Full-Stack Development','Coding'],[' AI ','Artificial Intelligence','AI'],['Artificial   Intelligence','Artificial Intelligence','AI']]) {
    await query.fill(term)
    assert.equal(await page.locator('.listing h2').first().innerText(),subject)
    assert.equal(await sample.locator('.sample-topic[aria-pressed=true]').innerText(),topic)
    assert(await query.evaluate(el => el === document.activeElement))
  }
  await query.fill('ai')
  assert(!(await page.locator('.listing h2').allTextContents()).includes('Blockchain Engineering'))
  assert.equal(await sample.locator('h2').innerText(),'A missed storm')
  await page.goto(origin + '/curriculum?path=ai')
  await sample.getByRole('heading',{name:'A missed storm'}).waitFor()
  assert.equal(await page.locator('.listing').count(),1)
  await choose('One saves the report')
  await sample.locator('.sample-hint').waitFor()
  await choose('One adjusts its predictions')
  await checkSolved('Artificial Intelligence')
  assert.deepEqual(await selected(), [])
  assert(!downloads.some(file => file.includes('/lessons/')))
  await browse()
  await page.getByRole('searchbox').fill('Field Notes')
  assert.equal(await sample.count(),0)
  assert.equal(await page.locator('[data-install]').count(), 1)
  await install(path)
  await page.locator('[data-open="edu.fieldnotes"]').waitFor()
  assert.deepEqual(await selected(), [path])
  await page.reload()
  await page.locator('[data-open="edu.fieldnotes"]').click()
  await page.getByRole('link',{name:'Start path →'}).click()
  await page.locator('#task').waitFor()
  assert.deepEqual(downloads.filter(file => file.includes('/lessons/')), ['/data/lessons/outage.json'])
  const before = await page.evaluate(async () => {
    const cloud = await window.hpCloudReady
    const key = window.hpKey('hallpass.practice.v1')
    const lesson = (await window.HallPass.catalog())[0].courses[0].chapters[0].lessons[0]
    const {id, exerciseId, revision} = lesson
    const state = {completed:[id],last:id,drafts:{[id]:{exerciseId,revision,text:'sample',savedAt:new Date().toISOString()}}}
    localStorage.setItem(key, JSON.stringify(state))
    await window.hpSyncNow()
    return (await cloud.getOps()).map(op => op.id)
  })
  assert(before.length > 0)
  await browse()
  await remove(path)
  await page.locator('[data-install="edu.fieldnotes"]').waitFor()
  assert.deepEqual(await selected(), [])
  const saved = await page.evaluate(async () => {
    const cloud = await window.hpCloudReady
    return {ops:(await cloud.getOps()).map(op => op.id), state:window.HallPass.practice()}
  })
  assert(before.every(id => saved.ops.includes(id)))
  assert.equal(saved.state.drafts[lesson].text, 'sample')
  assert(saved.state.completed.includes(lesson))
  downloads.length = 0
  await page.goto(origin + '/learn?id=' + lesson)
  await page.locator('[data-install]').waitFor()
  assert.deepEqual(downloads, [])
  await install(path)
  await page.locator('#task').waitFor()
  await page.goto(origin + '/curriculum?path=general')
  await install('org.hallpass.general')
  await page.locator('.plate').waitFor()
  assert.deepEqual(await selected(), ['org.hallpass.general', path])
  // The older review and today's credit are in a path about to be removed.
  // A stale revision must not contribute toward the account total.
  await page.evaluate(async () => {
    const [general, notes] = await window.HallPass.catalog()
    const [one, two, stale] = general.courses[0].chapters[0].lessons
    const local = notes.courses[0].chapters[0].lessons[0]
    const state = window.HallPass.practice()
    for (const [lesson, ago] of [[one, 3], [local, 1], [two, 0], [stale, 0]]) {
      const date = new Date()
      date.setDate(date.getDate() - ago)
      window.hpMarkPractice(state, lesson.id, 'checked', lesson === stale ? 'old' : lesson.revision, date)
    }
    localStorage.setItem(window.hpKey('hallpass.practice.v1'), JSON.stringify(state))
  })
  await browse()
  await remove('org.hallpass.general')
  await page.locator('[data-install="org.hallpass.general"]').waitFor()
  assert.deepEqual(await selected(), [path])
  actor = 'b'.repeat(64)
  await page.goto(origin + '/dashboard')
  await page.waitForURL(origin + '/curriculum?marketplace=1')
  await page.locator('[data-install="edu.fieldnotes"]').waitFor()
  assert.deepEqual(await selected(), [])
  actor = 'a'.repeat(64)
  await page.goto(origin + '/dashboard')
  await page.waitForURL(origin + '/curriculum')
  await page.locator('.plate').waitFor()
  assert.deepEqual(await selected(), [path])
  const journey = await page.evaluate(async () => {
    const { catalog, practice, marketplace } = window.HallPass
    return window.hpJourney(await catalog(), practice(), undefined, new Date(), null, await marketplace())
  })
  assert.equal(journey.lessons, 3)
  assert.equal(journey.stars, 1)
  assert.equal(journey.steps[2].id, lesson)
  assert(!downloads.some(file => file.startsWith('/gpui/')))
  actor = 'e'.repeat(64)
  downloads.length = 0
  await browse()
  await choose('AI')
  await choose('One adjusts its predictions')
  await choose('Try Coding')
  await sample.getByRole('heading',{name:'Can a loop draw a flower?'}).waitFor()
  await choose('Compare paths')
  await query.fill('math')
  await choose('Pump for 1 minute')
  await query.fill('')
  await sample.getByRole('button',{name:'Resume Math'}).waitFor()
  const installAI = 'Install path · Artificial Intelligence'
  await page.evaluate(() => {
    const install = window.hpLibrary.changeInstall
    window.hpLibrary.changeInstall = async () => {
      window.hpLibrary.changeInstall = install
      throw new Error('Storage full')
    }
  })
  await choose(installAI)
  await sample.getByRole('alert').filter({hasText:'Couldn’t install Artificial Intelligence'}).waitFor()
  const retryAI = 'Retry install · Artificial Intelligence'
  assert(await focused(sample.getByRole('button',{name:retryAI})))
  assert.deepEqual(await selected(), [])
  await choose(retryAI)
  const firstAI = sample.getByRole('link',{name:/Open lesson in Artificial Intelligence/})
  await firstAI.waitFor()
  assert(await focused(firstAI))
  assert(await firstAI.evaluate(el => el === el.parentElement.firstElementChild))
  await sample.getByText('Artificial Intelligence · In your library').waitFor()
  if (process.env.HP_SHOTS) await sample.screenshot({path:process.env.HP_SHOTS + '/compare-installed.png'})
  assert.equal(await firstAI.getAttribute('href'),'/learn?id=ml-first-what-makes-a-system-learn')
  assert.deepEqual(await selected(), ['org.hallpass.ai'])
  assert.deepEqual(downloads, [])
  actor = 'd'.repeat(64)
  downloads.length = 0
  await page.goto(origin + '/curriculum?marketplace=1&q=AI')
  await sample.getByRole('heading',{name:'A missed storm'}).waitFor()
  await choose('Logic')
  await choose('Pages 1 to 50')
  await choose('Install Computer Science')
  await sample.locator('a').waitFor()
  assert(await sample.locator('a').evaluate(el => el === document.activeElement))
  assert.deepEqual(await selected(), ['org.hallpass.cs'])
  await page.goto(origin + '/curriculum?path=ai')
  await choose('One adjusts its predictions')
  await choose('Install Artificial Intelligence')
  await page.locator('.plate .btn-primary').first().waitFor()
  assert(await page.locator('.plate .btn-primary').first().evaluate(el => el === document.activeElement))
  assert.deepEqual(downloads, [])
  actor = 'c'.repeat(64)
  downloads.length = 0
  await page.goto(origin + '/learn?id=ge01-arithmetic-with-meaning')
  await page.getByRole('heading',{name:'General Education'}).waitFor()
  assert.deepEqual(downloads, [])
  await page.locator('[data-install="org.hallpass.general"]').press('Enter')
  await page.locator('#task').waitFor()
  assert.deepEqual(downloads, ['/data/lessons/ge01-arithmetic-with-meaning.json'])
  await page.getByRole('textbox',{name:'Your answer'}).fill('900')
  await page.keyboard.press('Enter')
  await page.locator('#record').waitFor()
  assert.deepEqual(errors, [])
})
