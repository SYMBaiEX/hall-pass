// Mac release drill. Run with website dependencies installed and loopback SpacetimeDB on 3700.
// Ports 17402 and 7411 must be free. Never point these checks at an existing profile.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const { spawn, execFileSync } = require('node:child_process')
const { once } = require('node:events')
const fs = require('node:fs')
const path = require('node:path')
const { setTimeout: sleep } = require('node:timers/promises')
const root = path.resolve(__dirname, '..')
const origin = 'http://127.0.0.1:17402'
const id = 'ge01-arithmetic-with-meaning'
const lesson = '/learn?id=' + id
const baseline = '9c3d3c6f9f402cdca1f7ddb36c7121356da580de' // first v2 release
const env = { ...process.env, HP_TEST_ALT_PORT:'1', HP_ORIGIN:origin, HP_AUTH_MODE:'oidc' }

delete env.HP_DB_TOKEN

function build(tmp, revision) {
  // Build each client against the supported gateway. Keep the current
  // checkout and any live development portal's generated files untouched.
  const directory = path.join(tmp, revision || 'candidate')
  fs.mkdirSync(directory)
  const sources = ['website','src/typescript.js','src/rewards.json',
    'scripts/cloud-dev.mjs','scripts/spacetime-local.sh']
  if (revision) {
    sources.push('modules','cloud/catalog.json')
    const file = path.join(tmp,'previous.tar')
    execFileSync('git', ['archive','-o',file,revision,...sources], {cwd:root})
    execFileSync('tar', ['-xf',file,'-C',directory])
  } else {
    sources.push('src/samples.json','launch-film/Hall-Pass-Launch.en.srt','scripts/marketplace.py','marketplace.lock')
    fs.symlinkSync(path.join(root,'marketplace'), path.join(directory,'marketplace'))
    const files = execFileSync('git',['ls-files','-co','--exclude-standard','-z','--',...sources],{cwd:root})
    const file = path.join(tmp,'candidate.tar')
    execFileSync('tar',['-cf',file,'--null','-T','-'],{cwd:root,input:files})
    execFileSync('tar', ['-xf',file,'-C',directory])
  }
  // Roll back the client only. Every supported release needs the current
  // session-aware gateway even when the local test host is the publisher.
  if (revision) {
    for (const dir of ['website/server', 'website/api']) {
      fs.cpSync(path.join(root,dir),path.join(directory,dir),{recursive:true})
    }
  }
  for (const dir of ['.build/cloud','Art','Vendor','docs/screens','website/node_modules']) {
    fs.mkdirSync(path.dirname(path.join(directory, dir)), {recursive:true})
    fs.symlinkSync(path.join(root, dir), path.join(directory, dir))
  }
  execFileSync('sh', ['website/sync.sh'], {cwd:directory, env:{...env, VERCEL:'1'}})
  return directory
}

async function waitFor(predicate, message, timeout = 30000) {
  const start = Date.now()
  while (!await predicate()) {
    if (Date.now()-start > timeout) throw Error(message)
    await sleep(70)
  }
}

async function stop(server) {
  if (!server || server.exitCode != null || server.signalCode) return
  const done = once(server, 'exit')
  server.kill('SIGTERM')
  await done
}

const sync = page => page.evaluate(() => window.hpSyncNow())
async function openLesson(page) {
  page.setDefaultTimeout(12000)
  await page.goto(origin + '/api/auth/login?next=' + encodeURIComponent(lesson))
  await page.waitForURL(origin + lesson)
  const install = page.locator('[data-install="org.hallpass.general"]')
  const answer = page.locator('[name=answer]').first()
  await answer.or(install).first().waitFor()
  if (await install.isVisible()) await install.click()
  await answer.waitFor()
  await page.evaluate(() => window.hpCloudReady.then(() => true))
  assert(await sync(page))
}

async function summary(page) {
  return page.evaluate(async id => {
    const paths = await (await fetch('/data/catalog.json')).json()
    const state = JSON.parse(localStorage.getItem(window.hpKey('hallpass.practice.v1')))
    const desk = JSON.parse(localStorage.getItem(window.hpKey('hallpass.desk.v1')))
    const access = window.hpAccess(paths, state)
    const journey = window.hpJourney(paths, state, access)
    const lessons = paths.flatMap(p => p.courses.flatMap(c => c.chapters.flatMap(h => h.lessons)))
    const subject = paths.find(p => p.courses[0].chapters[0].lessons[0].id === id)
    const next = subject.courses.flatMap(c => c.chapters.flatMap(h => h.lessons)).find(l =>
      !access.get(l.id).done && !access.get(l.id).required)
    const client = await window.hpCloudReady
    if ((await client.getOps()).length || (await client.recoveryList()).length) throw Error('unsettled work')
    return {
      draft:state.drafts[id].text, next:next.id, goal:desk.plan.goal,
      xp:lessons.reduce((n,l) => n + (access.get(l.id).done ? l.xp : 0), 0),
      stars:window.hpDailyStars(state, new Date(), access), rank:journey.rank,
      quests:journey.quests.map(q => q.count), medals:journey.medals.map(t => [t.count,t.earned]),
    }
  }, id)
}

async function drill(browser, candidate, previous, control, macFirst, hosted) {
  fs.mkdirSync(control)
  const config = {...env, HP_LOCAL_DATABASE:'hall-pass-test-cutover-' + process.pid + '-' + Date.now()}
  if (hosted) {
    const name = macFirst ? hosted.source : hosted.target
    assert.match(name, /^hall-pass-test-(drill|restore)-[a-f0-9]{24}$/)
    assert(hosted.token)
    Object.assign(config,{HP_DB_NAME:name,HP_DB_URL:'https://maincloud.spacetimedb.com',HP_DB_TOKEN:hosted.token})
  } else execFileSync('sh', ['scripts/spacetime-local.sh','publish'], {cwd:root,env:config,stdio:'inherit'})
  const context = await browser.newContext()
  let gateway, native
  const signal = name => fs.writeFileSync(path.join(control,name), '')
  const wait = name => waitFor(() => {
    if (native.exitCode != null || native.signalCode) throw Error('Native process quit before ' + name)
    return fs.existsSync(path.join(control,name))
  }, 'Native process stalled before ' + name)
  const serve = async (cwd, paused) => {
    await stop(gateway)
    const args = hosted ? ['scripts/cloud-dev.mjs'] : ['scripts/spacetime-local.sh','dev']
    gateway = spawn(hosted ? process.execPath : 'sh',[...args,'--test-idp'], {
      cwd, env:{...config,HP_PAUSE_STUDY_WRITES:paused ? '1' : '0'}, stdio:['ignore','pipe','inherit'],
    })
    let started = false
    gateway.stdout.on('data', b => { if (b.toString().includes('Hall Pass local dev server: ' + origin)) started = true })
    await waitFor(() => {
      assert.equal(gateway.exitCode, null, 'isolated portal exited')
      return started
    }, 'Portal did not start', 10000)
  }
  try {
    await serve(candidate, false)
    let page = await context.newPage()
    await openLesson(page)
    const identity = await page.evaluate(async () => (await fetch('/api/me', {
      method:'POST',headers:{'Content-Type':'application/json'},body:'{}',
    })).json())
    assert.equal(identity.email, 'local-test-user@hallpasslabs.test')
    assert.equal(identity.provider, 'oidc')
    await page.evaluate(async () => {
      const { enableOffline } = await import('/offline.js')
      await enableOffline()
    })
    native = spawn('cargo', ['test','--release','--locked','--offline','--test','cloud_cutover',
      'offline_cutover','--','--ignored','--exact'], {cwd:root, stdio:'inherit', env:{...env,HP_TEST_CUTOVER:control}})
    const exit = once(native, 'exit')
    await wait('queued')
    await context.setOffline(true)
    const answer = page.locator('[name=answer]').first()
    await answer.fill('11')
    await page.locator('#check').press('Enter')
    await page.locator('#retry-later').press('Enter')
    await answer.fill('900')
    await page.locator('#check').press('Enter')
    await page.locator('#record').press('Enter')
    await page.locator('#result').filter({hasText:'Recorded on this device'}).waitFor()
    const receipt = await page.locator('#result').innerText()
    assert.equal(receipt.match(/reached Scout rank/g)?.length, 1)
    assert.equal(receipt.match(/Scholar · Bronze medal/g)?.length, 1)
    await answer.fill('901')
    await page.locator('.draft-box summary').press('Enter')
    await page.locator('#save-draft').press('Enter')
    await page.locator('#draft-status').filter({hasText:'Draft saved'}).waitFor()
    assert.equal(await sync(page), false)
    const queued = () => page.evaluate(async () => (await (await window.hpCloudReady).getOps()).map(op => op.id))
    await waitFor(async () => {
      await sync(page)
      return (await queued()).length >= 2
    }, 'Browser failed to queue both the pass and draft', 3000)
    const before = await queued()
    await page.close()
    page = await context.newPage()
    page.setDefaultTimeout(12000)
    await page.goto(origin + lesson)
    await page.locator('#restore-draft').press('Enter')
    assert.equal(await page.locator('[name=answer]').first().inputValue(), '901')
    assert.equal(await sync(page), false)
    assert.deepEqual(await queued(), before)
    assert.doesNotMatch(await page.locator('#result').textContent(), /Scout rank|Bronze medal/)
    await serve(candidate, true)
    signal('paused')
    await wait('paused-on-mac')
    const paused = page.waitForResponse(r => r.url() === origin + '/api/sync' && r.status() === 503)
    await context.setOffline(false)
    assert.equal(await sync(page), false)
    assert.equal((await paused).headers()['retry-after'], '60')
    const retryAt = await page.evaluate(async () => (await window.hpCloudReady).meta('retryAt'))
    assert(retryAt > Date.now() && retryAt <= Date.now() + 60000)
    assert.equal(await sync(page), false)
    assert.deepEqual(await queued(), before)
    await context.setOffline(true)
    // Roll the server back while Chrome has a live offline tab and Mac has a durable outbox.
    await serve(previous, false)
    if (macFirst) {
      signal('mac-online')
      await wait('sent')
    }
    // Fast-forward only the test tab past the server's hold. Native transport
    // is exercised directly, with desktop scheduling checked in Rust.
    await page.clock.setFixedTime(new Date(retryAt + 1))
    await context.setOffline(false)
    assert(await sync(page))
    if (!macFirst) {
      signal('mac-online')
      await wait('sent')
    }
    signal('both-online')
    await wait('review')
    assert(await sync(page))
    const conflicts = await page.evaluate(() => window.hpDraftRecovery.list())
    assert.equal(conflicts.length,1)
    assert.equal(conflicts[0].cloud, macFirst ? '902':'901')
    assert.equal(conflicts[0].alternate, macFirst ? '901':'902')
    await page.locator('#hp-user').press('Enter')
    await page.locator('[data-draft-recovery]').press('Enter')
    const dialog = page.locator('#hp-draft-recovery')
    await dialog.getByRole('radio', {name:macFirst ? 'Competing draft':'Cloud draft'}).press('Space')
    await dialog.getByRole('button',{name:'Keep selected version'}).press('Enter')
    await dialog.waitFor({state:'detached'})
    const restored = await browser.newPage()
    await openLesson(restored)
    const previousSummary = await summary(restored)
    await restored.close()
    await serve(candidate, false)
    signal('resolved')
    assert.equal((await exit)[0],0)
    const expected = JSON.parse(fs.readFileSync(path.join(control,'native.json')))
    assert.deepEqual(previousSummary, expected)
    assert(await sync(page))
    assert.deepEqual(await summary(page), expected)
    await page.reload()
    await page.waitForFunction(() => !!window.hpDraftRecovery)
    assert(await sync(page))
    assert.deepEqual(await summary(page), expected)
    const fresh = await browser.newPage()
    await openLesson(fresh)
    assert.deepEqual(await summary(fresh), expected)
    await fresh.locator('[name=answer]').first().fill('900')
    await fresh.locator('#check').press('Enter')
    await fresh.locator('#record').press('Enter')
    const repeat = await fresh.locator('#result').innerText()
    assert.match(repeat, /Practice already recorded/)
    assert.doesNotMatch(repeat, /Scout rank|Bronze medal/)
    assert(await sync(fresh))
    assert.deepEqual(await summary(fresh), expected)
    await fresh.close()
    console.log(macFirst ? 'Mac first' : 'Browser first', 'passed', JSON.stringify(expected))
  } finally {
    signal('abort')
    try {
      if (native) await waitFor(() => native.exitCode != null || native.signalCode, 'Native cleanup timed out', 15000)
    } finally {
      await Promise.all([context.close(), stop(gateway)])
    }
  }
}

async function cutover(hosted) {
  assert.equal(process.platform, 'darwin')
  const tmp = fs.mkdtempSync(path.join(root,'.build/cutover-'))
  const browser = await chromium.launch({channel:'chrome'})
  try {
    const previous = build(tmp, baseline)
    const candidate = build(tmp)
    for (const order of [true,false]) await drill(browser, candidate, previous, path.join(tmp,String(order)), order, hosted)
  } finally {
    await browser.close()
    fs.rmSync(tmp, {recursive:true,force:true})
  }
}

module.exports = cutover
if (require.main === module) cutover().catch(e => { console.error(e); process.exitCode = 1 })
