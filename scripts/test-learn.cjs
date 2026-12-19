#!/usr/bin/env node
'use strict'

const assert = require('node:assert/strict')
const fs = require('node:fs')
const http = require('node:http')
const path = require('node:path')

let chromium
try {
  ;({chromium} = require('playwright'))
} catch {
  try {
    ;({chromium} = require('playwright-core'))
  } catch {
    console.error('Playwright is required for scripts/test-learn.cjs. No install was attempted because this check is offline-first.')
    process.exit(1)
  }
}

const root = path.resolve(__dirname, '..', 'website', '.study')
const storageKey = 'hallpass.practice.v1'
const firstLesson = 'ge01-arithmetic-with-meaning'
const codeLesson = 'cs01-variables-and-values'

if (!fs.existsSync(path.join(root, 'data', 'catalog.json'))) {
  console.error('website/.study/data/catalog.json is missing. Run sh website/sync.sh first.')
  process.exit(1)
}

const types = {
  '.html':'text/html; charset=utf-8',
  '.css':'text/css; charset=utf-8',
  '.js':'text/javascript; charset=utf-8',
  '.wasm':'application/wasm',
  '.json':'application/json; charset=utf-8',
  '.svg':'image/svg+xml',
  '.png':'image/png',
  '.mp4':'video/mp4',
  '.ttf':'font/ttf',
  '.txt':'text/plain; charset=utf-8'
}
function resolveFile(requestUrl) {
  const pathname = decodeURIComponent(new URL(requestUrl, 'http://127.0.0.1').pathname)
  if (pathname === '/') return path.join(root, 'curriculum.html')
  const parts = pathname.split('/').filter(Boolean)
  if (parts.some(part => part === '..')) return null
  if (['runtime','gpui'].includes(parts[0])) return path.join(root,'../public',...parts)
  let file = path.resolve(root, ...parts)
  if (file !== root && !file.startsWith(root + path.sep)) return null
  if (!path.extname(file)) file += '.html'
  return fs.existsSync(file) && fs.statSync(file).isFile() ? file : null
}
const server = http.createServer((request, response) => {
  const file = resolveFile(request.url)
  if (!file) {
    response.writeHead(404, {'content-type':'text/plain; charset=utf-8'})
    response.end('Not found')
    return
  }
  response.writeHead(200, {'content-type':types[path.extname(file)] || 'application/octet-stream'})
  fs.createReadStream(file).pipe(response)
})

async function listen() {
  await new Promise((resolve, reject) => {
    server.once('error', reject)
    server.listen(0, '127.0.0.1', resolve)
  })
  return 'http://127.0.0.1:' + server.address().port
}

async function launch() {
  try {
    return await chromium.launch({headless:true, channel:'chrome'})
  } catch {
    return chromium.launch({headless:true})
  }
}

const tests = []
function test(name, run) {
  tests.push({name, run})
}

let browser
let baseUrl
const contexts = []
const pageErrors = []
const externalRequests = []

async function waitForTask(page) {
  await page.locator('#task').waitFor({timeout:10000})
}
async function lessonPage(options={}) {
  const context = await browser.newContext({viewport:options.viewport || {width:1280, height:900}})
  context.setDefaultTimeout(5000)
  contexts.push(context)
  if (options.earned) {
    const catalog = require(path.join(root,'data/catalog.json'))
    const lessons = catalog.map(p=>p.courses.flatMap(c=>c.chapters.flatMap(h=>h.lessons.map(l=>l.id)))).find(ids=>ids.includes(options.id))
    const completed = lessons.slice(0,lessons.indexOf(options.id))
    await context.addInitScript(({key,completed}) => {
      if (window===window.top && !localStorage.getItem(key)) localStorage.setItem(key, JSON.stringify({completed}))
    },{key:storageKey,completed})
  }
  if (options.init) await context.addInitScript(options.init)
  if (options.route) await context.route(options.route.url, options.route.handler)
  const page = await context.newPage()
  page.on('pageerror', error => pageErrors.push(error.message))
  page.on('request', request => {
    const url = new URL(request.url())
    if ((url.protocol === 'http:' || url.protocol === 'https:') && !['127.0.0.1','localhost'].includes(url.hostname)) {
      externalRequests.push(request.url())
    }
  })
  await page.goto(baseUrl + '/learn?id=' + encodeURIComponent(options.id || firstLesson), {waitUntil:'domcontentloaded'})
  if (!options.expectError && !options.locked) await waitForTask(page)
  return {context, page}
}
async function progress(page) {
  return page.evaluate(key => JSON.parse(localStorage.getItem(key) || 'null'), storageKey)
}
function beforeUnloadPrevented(page) {
  return page.evaluate(() => {
    const event = new Event('beforeunload', {cancelable:true})
    window.dispatchEvent(event)
    return event.defaultPrevented
  })
}
async function openDrafts(page) {
  const box = page.locator('.draft-box')
  if (!(await box.evaluate(element => element.open))) await box.locator('summary').click()
}

test('lesson formulas use local images with text alternatives and keep code literal', async () => {
  const id = 'ge06-transfer-period-model'
  const tex = String.raw`T^2=\frac{4\pi^2}{k}m+\frac{4\pi^2}{k}m_e`
  const {page,context} = await lessonPage({id,earned:true,viewport:{width:320,height:720}})
  const equation = page.getByRole('img',{name:tex,exact:true})
  await equation.waitFor()
  assert.ok(await equation.evaluate(async img=>{
    await img.decode()
    return img.src.startsWith('data:image/svg+xml') && img.naturalWidth > 0
  }))
  const lesson = JSON.parse(fs.readFileSync(path.join(root,'data/lessons',id+'.json')))
  lesson.body = [
    '## Keep $$x$$ literal',
    'Inline $$P(n)$$ and $\\frac{1}{2}$ next to `$$x$$`.',
    '```text\n$$x$$\n```',
    '<b>plain text</b>',
    '$$' + 'a+'.repeat(60) + 'b$$'
  ].join('\n\n')
  // Supply only previously downloaded files while the simulated network is offline.
  await context.route('**/*',route=>{
    const url = route.request().url()
    if (!url.startsWith(baseUrl+'/')) return route.abort()
    if (url.endsWith('/'+id+'.json')) return route.fulfill({json:lesson})
    const file = resolveFile(url)
    return file ? route.fulfill({path:file}) : route.abort()
  })
  await context.setOffline(true)
  await page.reload()
  await page.getByRole('img',{name:'P(n)',exact:true}).waitFor()
  assert.equal(await page.locator('#lesson-start .lesson-formula').count(),3)
  for (const selector of ['h2','pre','code'])
    assert.match(await page.locator('#lesson-start '+selector).first().innerText(),/\$\$x\$\$/)
  assert.ok((await page.locator('#lesson-start').innerText()).includes('<b>plain text</b>'))
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
  await context.route('**/gpui/math.js*',route=>route.abort())
  const unavailable = page.waitForEvent('requestfailed',request=>request.url().includes('/gpui/math.js'))
  await page.reload()
  await unavailable
  await waitForTask(page)
  assert.ok((await page.locator('#lesson-start').innerText()).includes('$$P(n)$$'))
})

test('hosted lesson links identify the lesson before installation and open it by keyboard', async () => {
  const profile = encodeURIComponent(JSON.stringify({displayName:'Demo',email:'demo@example.test'}))
  const body = '<body data-hosted data-actor="demo" data-provider="email" data-profile="'+profile+'">'
  const html = fs.readFileSync(path.join(root,'learn.html'),'utf8').replace('<body>',body)
  const downloads = []
  const {page} = await lessonPage({
    viewport:{width:320,height:568}, locked:true,
    route:{url:'**/*',handler:route=>{
      const {pathname} = new URL(route.request().url())
      if (pathname === '/learn') return route.fulfill({contentType:'text/html',body:html})
      if (pathname.startsWith('/data/lessons/')) downloads.push(pathname)
      return route.continue()
    }}
  })
  const install = page.locator('[data-install]')
  await install.waitFor()
  const title = 'Arithmetic as a Model of Change'
  assert.equal(await page.locator('h1').innerText(),'General Education')
  assert.ok((await page.locator('.load-error').innerText()).includes(title))
  assert.deepEqual(downloads, [])
  await install.press('Enter')
  await waitForTask(page)
  await page.locator('h1:focus').waitFor()
  assert.equal(await page.locator('h1').innerText(),title)
  assert.deepEqual(downloads, ['/data/lessons/'+firstLesson+'.json'])
  await page.goto(baseUrl+'/learn?id=missing')
  await page.getByRole('heading',{name:'Lesson unavailable'}).waitFor()
  assert.equal(await install.count(),0)
})

test('large text keeps offline correction, completion and keyboard Next reachable on a short phone', async () => {
  const {page,context} = await lessonPage({
    viewport:{width:320,height:568},
    init:()=>localStorage.setItem('hallpass.reading.large','1')
  })
  const input = page.locator('input[name=answer]')
  const visible = selector => page.locator(selector).evaluate(el=>{
    const rect = el.getBoundingClientRect()
    return rect.height > 0 && rect.top >= document.querySelector('#site-header').getBoundingClientRect().bottom && rect.bottom <= innerHeight
  })
  await context.setOffline(true)
  const wrong = '🦋水é'.repeat(250)
  await input.fill(wrong)
  await input.press('Enter')
  assert.ok(await visible('#retry-later'))
  await page.locator('#recovery-edit').press('Enter')
  assert.equal(await input.inputValue(),wrong)
  assert.ok(await visible('input[name=answer]:focus'))
  await page.keyboard.press('ControlOrMeta+a')
  await page.keyboard.type('900')
  await page.keyboard.press('Enter')
  assert.ok(await visible('#record'))
  await page.locator('#record').press('Enter')
  assert.ok(await visible('#result > strong'))
  assert.ok(await visible('#onward a:focus'))
  assert.match(await page.locator('#onward').innerText(),/Units Are Part of the Number/)
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth <= innerWidth))
  await context.setOffline(false)
  await page.keyboard.press('Enter')
  await page.waitForURL(baseUrl+'/learn?id=ge01-units-and-conversions')
  await waitForTask(page)
  await page.goBack()
  await waitForTask(page)
  assert.match(await page.locator('#mark').innerText(),/Checked on this device/)
})

test('first lesson keeps required landmarks, task jumps and 320px layout', async () => {
  const {page} = await lessonPage({viewport:{width:320, height:720}})
  assert.equal(await page.locator('#entry').count(), 1)
  assert.equal(await page.locator('.task').count(), 1)
  assert.equal(await page.locator('input[name="answer"]').count(), 1)
  assert.match(await page.locator('body').innerText(), /Follow the water/)
  assert.match(await page.locator('.privacy-note').innerText(), /Practice stays in this browser.*no school credit/)
  const course = page.getByText('Quantitative Evidence and Scientific Judgment',{exact:true})
  assert.ok(await course.isVisible())
  assert.ok(await course.evaluate(el => el.scrollWidth <= el.clientWidth &&
    el.getBoundingClientRect().bottom <= document.querySelector('#storage').getBoundingClientRect().top))
  assert.ok(await page.locator('.jump-task').evaluate(el => el.getBoundingClientRect().bottom <= innerHeight))
  await page.locator('.jump-task').press('Enter')
  await page.waitForFunction(()=>document.activeElement.id==='task',null,{timeout:2500})
  assert.equal(await page.evaluate(() => location.hash), '#task')
  assert.equal(await page.evaluate(() => document.activeElement.id), 'task')
  await page.locator('.return-link').press('Enter')
  await page.locator('#lesson-start:focus').waitFor()
  const width = await page.evaluate(() => ({scroll:document.documentElement.scrollWidth, inner:window.innerWidth}))
  assert.ok(width.scroll <= width.inner + 1, JSON.stringify(width))
})

test('a pending task jump does not reclaim focus from the next control', async () => {
  const {page} = await lessonPage({viewport:{width:320,height:720}})
  await page.evaluate(async () => {
    const jump = document.querySelector('.jump-task')
    jump.focus()
    jump.click()
    // Move before the reader's fallback runs, as a fast keyboard user can.
    document.querySelector('.return-link').focus()
    await new Promise(resolve => setTimeout(resolve, 0))
  })
  assert.ok(await page.locator('.return-link:focus').isVisible())
  await page.keyboard.press('Enter')
  await page.locator('#lesson-start:focus').waitFor()
})

test('lesson history restores landmark focus without overriding a new focus choice', async () => {
  const {page} = await lessonPage({viewport:{width:320,height:720}})
  await page.locator('.jump-task').press('Enter')
  await page.locator('#task:focus').waitFor()
  await page.locator('.return-link').press('Enter')
  await page.locator('#lesson-start:focus').waitFor()
  const readingY = await page.evaluate(() => scrollY)
  await page.goBack()
  await page.locator('#task:focus').waitFor()
  await page.goForward()
  await page.locator('#lesson-start:focus').waitFor()
  assert.equal(await page.evaluate(() => scrollY), readingY)

  await page.goBack()
  await page.locator('#task:focus').waitFor()
  await page.evaluate(() => {
    window.addEventListener('hashchange', () => {
      document.querySelector('.return-link').focus({preventScroll:true})
    }, {once:true, capture:true})
  })
  await page.goForward()
  await page.locator('.return-link:focus').waitFor()
})

test('numeric units guidance precedes conceptual help and recording stays explicit', async () => {
  const {page} = await lessonPage()
  const input = page.locator('input[name="answer"]')
  await input.fill('900 L')
  await page.locator('#check').click()
  let result = await page.locator('#result').innerText()
  assert.match(result, /number matches/i)
  assert.match(result, /number only/i)
  assert.equal((await progress(page))?.completed?.includes(firstLesson) || false, false)
  await input.fill('900')
  await page.locator('#check').click()
  result = await page.locator('#result').innerText()
  assert.match(result, /^Correct/)
  assert.equal((await progress(page))?.completed?.includes(firstLesson) || false, false)
  await page.locator('#record').click()
  assert.equal((await page.locator('#mark').innerText()).trim(), '✓ Checked on this device')
  const saved = await progress(page)
  assert.equal(saved.completed.filter(id => id === firstLesson).length, 1)
  assert.equal(saved.statuses[firstLesson].status, 'checked')
  assert.equal(await page.locator('#onward a').innerText(), 'Next lesson →')
  assert.equal(typeof saved.versions[firstLesson], 'string')
  result = await page.locator('#result').innerText()
  assert.match(result, /local practice only/)
})

test('the tank, partial answer and saved lesson give distinct feedback from the keyboard', async () => {
  const {page} = await lessonPage({viewport:{width:320,height:720}})
  await page.emulateMedia({reducedMotion:'reduce'})
  await page.locator('#minutes').press('End')
  await page.locator('#refill').press('Space')
  assert.equal(await page.locator('#amount').innerText(), '3 L')
  assert.equal(await page.locator('#minutes').getAttribute('aria-valuetext'), '3 minutes')
  const input = page.locator('input[name=answer]')
  for (const [answer, advice] of [['540','Subtract'],['740','add 160 litres']]) {
    await input.fill(answer)
    await input.press('Enter')
    assert.ok((await page.locator('#result').innerText()).includes(advice))
    assert.ok(await page.locator('#feedback-actions').evaluate(el=>el.getBoundingClientRect().bottom<=innerHeight))
    assert.ok(await input.evaluate(el=>document.activeElement===el))
    assert.equal(await page.locator('#record').isVisible(), false)
  }
  await input.fill('900')
  await input.press('Enter')
  await page.locator('#record').press('Enter')
  assert.match(await page.locator('#result').innerText(), /Lesson complete/)
  assert.match(await page.locator('#task').innerText(), /Units Are Part of the Number/)
  assert.equal(await page.evaluate(() => document.activeElement.matches('#onward a')), true)
  assert.ok(await page.evaluate(() => {
    const heading = document.querySelector('#result > strong').getBoundingClientRect()
    return heading.top >= document.querySelector('#site-header').getBoundingClientRect().bottom &&
      document.activeElement.getBoundingClientRect().bottom <= innerHeight
  }), 'The completion heading and focused next lesson should be visible together')
  if (process.env.HP_SHOTS) await page.screenshot({path:path.join(process.env.HP_SHOTS,'saved-320.png')})
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true)
  await input.press('Enter')
  await page.locator('#record').press('Enter')
  assert.match(await page.locator('#result').innerText(), /Practice already recorded/)
  assert.equal(await page.locator('#onward a').count(), 1)
})

test('a completed chapter or course names the boundary and the next step', async () => {
  const catalog = require(path.join(root,'data/catalog.json'))
  const course = catalog.find(p=>p.id==='org.hallpass.general').courses[0]
  for (const [chapter, scope] of [[course.chapters[0],'Chapter'],[course.chapters.at(-1),'Course']]) {
    const id = chapter.lessons.at(-1).id
    const e = require(path.join(root,'data/lessons/'+id+'.json')).exercise
    const {page} = await lessonPage({id,earned:true})
    if (e.kind==='pick') await page.locator('input[name=answer]').nth(e.options.indexOf(e.solution)).check()
    else await page.locator('input[name=answer]').fill(e.solution)
    await page.locator('#check').click()
    await page.locator('#record').click()
    assert.ok((await page.locator('#result').innerText()).includes(scope+' complete'))
    assert.equal(await page.locator('#onward a').innerText(), 'Next '+scope.toLowerCase()+' →')
  }
})

test('direct links stop before fetching locked material and point to the missing lesson', async () => {
  let fetched = false
  const {page} = await lessonPage({id:codeLesson,locked:true,route:{url:'**/data/lessons/*.json',handler:r=>{fetched=true;return r.continue()}}})
  const link=page.getByRole('link',{name:'Continue learning'})
  await link.waitFor()
  assert.equal(fetched,false)
  assert.equal(await link.getAttribute('href'),'/learn?id=cs01-algorithms-across-cultures')
  await link.click()
  await waitForTask(page)
  assert.equal(await page.locator('#onward a').count(),0)
})

test('failed checks preserve the answer, expose adjacent recovery and support retry later', async () => {
  const {page} = await lessonPage()
  const input = page.locator('input[name="answer"]')
  await input.fill('500')
  await input.press('Enter')
  await page.locator('#result strong').waitFor()
  assert.equal(await page.locator('#result strong').count(), 1)
  assert.match(await page.locator('#result').innerText(), /Try again/)
  await page.locator('#hint').click()
  assert.equal(await page.locator('#clue').isVisible(), true)
  await page.locator('#recovery-edit').click()
  assert.equal(await page.evaluate(() => document.activeElement.name), 'answer')
  assert.equal(await input.inputValue(), '500')
  assert.equal(await page.evaluate(() => document.activeElement.selectionStart), 3)
  await page.locator('#retry-later').click()
  assert.match(await page.locator('#result').innerText(), /Retry missed/)
  const missed = (await progress(page)).missed[firstLesson]
  assert.equal(typeof missed, 'string')
  await input.fill('900')
  await input.press('Enter')
  await page.locator('#record').click()
  assert.equal((await progress(page)).missed[firstLesson], undefined)
})

test('code requires passing tests and editing invalidates a pass', async () => {
  const {page} = await lessonPage({id:codeLesson,earned:true})
  const answer = page.locator('textarea[name="answer"]')
  const starter = await answer.inputValue()
  await page.locator('#check').click()
  assert.match(await page.locator('#result').innerText(), /Change the starter/i)
  assert.equal(await page.locator('#record').isDisabled(), true)
  assert.equal((await progress(page))?.completed?.includes(codeLesson) || false, false)
  await answer.fill(starter + ' ')
  await page.locator('#check').click()
  assert.equal(await page.locator('#record').isDisabled(), true)
  await answer.fill(starter + '\n# reviewed')
  await page.locator('#check').click()
  await page.locator('#result strong').waitFor({timeout:30000})
  assert.match(await page.locator('#result').innerText(), /Try again/)
  assert.equal(await page.locator('#record').isVisible(),false)
  const solution = require(path.join(root,'data/lessons/'+codeLesson+'.json')).exercise.solution
  await answer.fill(solution)
  await page.locator('#check').click()
  await page.locator('#record').waitFor({timeout:30000})
  await answer.fill(starter)
  assert.equal(await page.locator('#record').isVisible(),false)
  await answer.fill(solution)
  await page.locator('#check').click()
  await page.locator('#record').click({timeout:30000})
  assert.equal((await progress(page)).statuses[codeLesson].status, 'checked')
})

test('simulations use the Rust grader and written work requires structure plus the whole rubric', async () => {
  for (const id of ['foundations-digital-fingerprints','ge00-revise-notice']) {
    const {page} = await lessonPage({id,earned:true})
    const e = require(path.join(root,'data/lessons/'+id+'.json')).exercise
    const field=page.locator('textarea[name=answer]')
    await field.fill('wrong')
    await page.locator('#check').click()
    await page.locator('#result strong').waitFor({timeout:20000})
    assert.match(await page.locator('#result').innerText(),/Try again/)
    assert.equal(await page.locator('#record').isVisible(),false)
    await field.fill(e.solution)
    await page.locator('#check').click()
    const record=page.locator('#record')
    await record.waitFor()
    if (e.kind==='portfolio') {
      assert.equal(await record.isDisabled(),true)
      for (const box of await page.locator('[data-criterion]').all()) await box.check()
    }
    await record.click()
    assert((await progress(page)).completed.includes(id))
    assert.equal(await page.locator('#onward a').count(),1)
  }
})

test('draft recovery is explicit, exact and deletable on a shared device', async () => {
  const {page} = await lessonPage({id:codeLesson,earned:true})
  const answer = page.locator('textarea[name="answer"]')
  const starter = await answer.inputValue()
  const draftText = 'first line\n    indented answer\nlast line'
  assert.equal(await beforeUnloadPrevented(page), false)
  await answer.fill(draftText)
  assert.equal(await beforeUnloadPrevented(page), true)
  await openDrafts(page)
  await page.locator('#save-draft').click()
  assert.equal(await beforeUnloadPrevented(page), false)
  await page.reload({waitUntil:'domcontentloaded'})
  await waitForTask(page)
  assert.equal(await answer.inputValue(), starter)
  assert.equal(await page.locator('#restore-draft').isVisible(), true)
  await page.locator('#restore-draft').click()
  assert.equal(await answer.inputValue(), draftText)
  assert.equal(await beforeUnloadPrevented(page), false)
  await page.locator('#delete-draft').click()
  await page.locator('#delete-draft').click()
  assert.equal(((await progress(page)).drafts || {})[codeLesson], undefined)
  assert.equal(await beforeUnloadPrevented(page), true)
  await page.evaluate(text => { document.querySelector('textarea[name="answer"]').value = text }, starter)
  await page.reload({waitUntil:'domcontentloaded'})
  await waitForTask(page)
  assert.equal(await page.locator('#restore-draft').count(), 1)
  assert.equal(await page.locator('#restore-draft').isVisible(), false)
})

test('multiline Enter does not submit and Ctrl+Enter performs one comparison', async () => {
  const {page} = await lessonPage({id:codeLesson,earned:true})
  const answer = page.locator('textarea[name="answer"]')
  const before = await answer.inputValue()
  await answer.focus()
  await answer.evaluate(el=>el.setSelectionRange(el.value.length,el.value.length))
  await page.keyboard.press('Enter')
  assert.equal(await answer.inputValue(), before + '\n')
  assert.equal(await page.locator('#result').innerText(), '')
  await page.keyboard.press('Control+Enter')
  await page.locator('#result strong').waitFor()
  assert.equal(await page.locator('#result strong').count(), 1)
  assert.match(await page.locator('#result').innerText(), /Change the starter/)
})

test('optional task speech requires a voice marked local', async () => {
  const localInit = () => {
    const voices = [
      {name:'Network voice', lang:'en-US', localService:false},
      {name:'Device voice', lang:'en-US', localService:true}
    ]
    class Utterance {
      constructor(text) { this.text = text }
    }
    const synthesis = {
      speaking:false,
      getVoices:() => voices,
      addEventListener() {},
      cancel() { this.speaking = false },
      speak(utterance) {
        this.speaking = true
        window.__spoken = (window.__spoken || []).concat({text:utterance.text, voice:utterance.voice && utterance.voice.name})
        setTimeout(() => { this.speaking = false; if (utterance.onend) utterance.onend() }, 0)
      }
    }
    Object.defineProperty(window, 'speechSynthesis', {value:synthesis, configurable:true})
    Object.defineProperty(window, 'SpeechSynthesisUtterance', {value:Utterance, configurable:true})
  }
  const {page} = await lessonPage({init:localInit})
  assert.equal(await page.locator('#speak-task').isDisabled(), false)
  await page.locator('#speak-task').click()
  await page.waitForFunction(() => window.__spoken && window.__spoken.length === 1)
  const spoken = await page.evaluate(() => window.__spoken[0])
  assert.equal(spoken.voice, 'Device voice')
  assert.match(spoken.text, /water tank begins with 1280 litres/i)

  const remoteInit = () => {
    class Utterance {
      constructor(text) { this.text = text }
    }
    Object.defineProperty(window, 'speechSynthesis', {value:{
      speaking:false,
      getVoices:() => [{name:'Network voice', lang:'en-US', localService:false}],
      addEventListener() {},
      cancel() {},
      speak() {}
    }, configurable:true})
    Object.defineProperty(window, 'SpeechSynthesisUtterance', {value:Utterance, configurable:true})
  }
  const remote = await lessonPage({init:remoteInit})
  assert.equal(await remote.page.locator('#speak-task').isDisabled(), true)
  assert.match(await remote.page.locator('#speech-note').innerText(), /No local English voice available/)
})

test('data failure offers a retry that can recover without losing the page', async () => {
  let blocked = true
  const route = {
    url:'**/data/catalog.json',
    handler:route => blocked ? route.abort() : route.continue()
  }
  const {page} = await lessonPage({route, expectError:true})
  await page.locator('.load-error').waitFor()
  assert.match(await page.locator('.load-error').innerText(), /Lesson unavailable/)
  assert.equal(await page.evaluate(() => document.activeElement.id), 'retry-lesson')
  blocked = false
  await page.locator('#retry-lesson').click()
  await waitForTask(page)
  assert.equal(await page.locator('#entry').count(), 1)
})

test('clearing browser practice is deliberate and removes local records', async () => {
  const {page} = await lessonPage()
  const input = page.locator('input[name="answer"]')
  await input.fill('900')
  await input.press('Enter')
  await page.locator('#record').click()
  assert.equal((await progress(page)).completed.includes(firstLesson), true)
  await openDrafts(page)
  await page.locator('#clear-practice').click()
  await page.locator('#clear-practice').click()
  assert.equal(await page.evaluate(() => localStorage.getItem('hallpass.practice.v1')), null)
  assert.equal((await page.locator('#mark').innerText()).trim(), '')
  assert.equal(await page.locator('#result').textContent(), '')
  assert.equal(await page.locator('#onward a').count(), 0)
  assert.equal(await page.locator('.lesson-step #onward').textContent(), 'Complete to unlock')
  assert.equal(await input.inputValue(), '900')
})

test('a blocked write never claims that practice was saved', async () => {
  const {page} = await lessonPage({init:() => {
    Storage.prototype.setItem = () => { throw new Error('no space') }
  }})
  const answer = page.locator('input[name="answer"]')
  await answer.fill('900')
  await answer.press('Enter')
  await page.locator('#record').click()
  assert.match(await page.locator('#result').innerText(), /Could not save practice/)
  assert.equal(await page.locator('#mark').innerText(), '')
  assert.equal(await answer.inputValue(), '900')
  assert.equal(await progress(page), null)
})

async function main() {
  baseUrl = await listen()
  browser = await launch()
  let failed = 0
  for (const {name, run} of tests) {
    try {
      await run()
      console.log('✓ ' + name)
    } catch (error) {
      failed += 1
      console.error('✗ ' + name)
      console.error(error && error.stack ? error.stack : error)
    }
  }
  for (const context of contexts) await context.close().catch(() => {})
  await browser.close().catch(() => {})
  await new Promise(resolve => server.close(resolve))
  for (const message of pageErrors) console.error('Page error: ' + message)
  for (const url of externalRequests) console.error('External request: ' + url)
  if (pageErrors.length) failed += pageErrors.length
  if (externalRequests.length) failed += externalRequests.length
  if (failed) {
    console.error(failed + ' learn browser check' + (failed === 1 ? '' : 's') + ' failed')
    process.exit(1)
  }
  console.log(tests.length + ' learn browser checks passed')
}

main().catch(error => {
  console.error(error && error.stack ? error.stack : error)
  process.exit(1)
})
