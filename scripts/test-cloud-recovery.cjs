// Real browser storage and two tabs. Only the network is simulated.
const test = require('node:test')
const assert = require('node:assert/strict')
const { chromium } = require('playwright')
const { existsSync, readFileSync } = require('node:fs')
const { join } = require('node:path')

const actor = 'a'.repeat(64)
const lesson = { id: 'lesson', title: 'A first program', exerciseId: 'exercise', revision: 'revision' }
const identity = { exerciseId: lesson.exerciseId, revision: lesson.revision }
const catalog = [{ courses: [{ chapters: [{ lessons: [lesson] }] }] }]
const practiceKey = 'hallpass.practice.v1.' + actor
const draft = text => ({ drafts: { lesson: { ...identity, text } } })
const origin = 'https://hallpass.test'
const source = name => readFileSync(join(__dirname, '../website', name), 'utf8')
const windowHtml = `<!doctype html><link rel="stylesheet" href="/base.css"><body data-actor="${actor}">
  <div class="hp-cloud-actions"><button data-draft-recovery hidden>Review draft conflicts</button></div></body>`

let browser
test.before(async () => {
  const useChrome = process.env.HP_TEST_CHROME || (!existsSync(chromium.executablePath()) &&
    existsSync('/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'))
  browser = await chromium.launch(useChrome ? { channel: 'chrome' } : {})
})
test.after(async () => browser?.close())

async function setup(t, onSync) {
  const context = await browser.newContext({ viewport: { width: 375, height: 720 } })
  t.after(() => context.close())
  const calls = []
  await context.route('**/*', async route => {
    const request = route.request()
    const path = new URL(request.url()).pathname
    if (path === '/') return route.fulfill({ contentType: 'text/html', body: windowHtml })
    if (path === '/cloud.js') return route.fulfill({ contentType: 'application/javascript', body: source('cloud.js') })
    if (path === '/base.css') return route.fulfill({ contentType: 'text/css', body: source('base.css') })
    if (path === '/data/catalog.json') return route.fulfill({ json: catalog })
    if (path !== '/api/sync') return route.abort()
    const body = request.postDataJSON()
    calls.push(body)
    return route.fulfill({ json: {
      cursor: body.cursor + body.ops.length,
      provider: 'github', resolvedConflictIds: [], more: false, changes: [],
      acked: body.ops.map(op => op.id), rejected: [],
      draftResults: body.ops.filter(op => op.kind === 'draft').map(op => ({ id: op.id, headId: op.id, conflictId: '' })),
      ...onSync(body, calls.length),
    } })
  })
  async function open() {
    const page = await context.newPage()
    await page.goto(origin)
    return page
  }
  return { open, calls }
}

async function start(page) {
  return page.evaluate(async () => {
    window.states = []
    addEventListener('hp-cloud-status', e => states.push(e.detail.state))
    window.client = await (await import('/cloud.js')).startCloud()
    return hpSyncNow()
  })
}

for (const boundary of ['scan', 'journal', 'practice', 'desk', 'reading', 'cursor', 'settled']) {
  test('reopen two tabs after interruption at ' + boundary, async t => {
    const { open, calls } = await setup(t, body => body.cursor === 0 ? {
      cursor: 9,
      changes: [
        ...body.ops,
        { id: 'credit', kind: 'pass', key: 'lesson', value: identity, at: 1000 },
        { id: 'goal', kind: 'pref', key: 'goal', value: 4, at: 1000 },
        { id: 'large', kind: 'pref', key: 'large', value: true, at: 1000 },
      ],
    } : {})
    const page = await open()
    await page.evaluate(({ boundary, practiceKey, initial }) => {
      localStorage.setItem(practiceKey, JSON.stringify(initial))
      const put = IDBObjectStore.prototype.put
      IDBObjectStore.prototype.put = function (row, ...args) {
        const request = put.call(this, row, ...args)
        if ((boundary === 'scan' && this.name === 'ops') ||
            (boundary === 'journal' && row.key === 'journal' && row.value) ||
            (boundary === 'cursor' && row.key === 'cursor')) this.transaction.abort()
        return request
      }
      const set = Storage.prototype.setItem
      Storage.prototype.setItem = function (key, value) {
        if (key.startsWith('hallpass.' + boundary + '.')) throw Error('Stopped at ' + boundary)
        return set.call(this, key, value)
      }
    }, { boundary, practiceKey, initial: draft('first') })
    assert.equal(await start(page), boundary === 'settled')
    const saved = await page.evaluate(async () => ({
      cursor: await client.meta('cursor', 0), journal: !!await client.meta('journal'),
      queue: (await client.getOps()).length, reported: states.includes('synced'),
    }))
    assert.deepEqual(saved, {
      cursor: boundary === 'settled' ? 9 : 0,
      journal: ['practice', 'desk', 'reading', 'cursor'].includes(boundary),
      queue: ['scan', 'settled'].includes(boundary) ? 0 : 1,
      reported: boundary === 'settled',
    })
    await page.close()
    const [left, right] = await Promise.all([open(), open()])
    await left.evaluate(key => {
      const practice = JSON.parse(localStorage.getItem(key))
      practice.drafts.lesson.text = 'newer'
      localStorage.setItem(key, JSON.stringify(practice))
    }, practiceKey)
    await Promise.all([start(left), start(right)])
    const state = await right.evaluate(async key => ({
      practice: JSON.parse(localStorage.getItem(key)),
      goal: JSON.parse(localStorage.getItem(client.deskKey))?.plan?.goal, large: localStorage.getItem(client.largeKey),
      cursor: await client.meta('cursor'), journal: await client.meta('journal'), queue: await client.getOps(),
    }), practiceKey)
    assert.deepEqual(state.practice.completed, ['lesson'])
    assert.equal(state.practice.practiceDays.length, 1)
    assert.equal(state.practice.drafts.lesson.text, 'newer')
    assert.equal(state.goal, 4)
    assert.equal(state.large, '1')
    assert.deepEqual(state.queue, [])
    assert.equal(state.journal, null)
    assert(state.cursor >= 9)
    const sent = calls.flatMap(call => call.ops)
    assert(sent.every(op => op.kind === 'draft'), 'no credit or setting replay')
    if (boundary !== 'scan') assert.equal(sent.at(-1).value.base, sent[0].id)
    if (boundary === 'journal') assert.equal(sent[1].id, sent[0].id)
    assert.equal(sent.filter(op => op.value.text === 'newer').length, 1)
    for (let i = 1; i < calls.length; i++) assert(calls[i].cursor >= calls[i - 1].cursor)
  })
}

test('competing draft survives paging and restart, export and resolution from the dialog', async t => {
  const { open, calls } = await setup(t, (body, n) => {
    if (n === 1) return {
      more: true, cursor: 1,
      draftResults: [{ id: body.ops[0].id, headId: 'head', conflictId: 'alternate' }],
    }
    if (n === 2) return {
      cursor: 3, changes: [
        { id: 'head', key: 'lesson', kind: 'draft', at: 1, value: { ...identity, text: 'winning draft' } },
        { id: 'alternate', key: 'lesson', kind: 'conflict', at: 2,
          value: { ...identity, text: 'competing draft', origin: calls[0].ops[0].id, conflictWith: 'head' } },
      ],
    }
    return body.ops.length ? { resolvedConflictIds: ['alternate'], changes: body.ops } : {}
  })
  const page = await open()
  await page.evaluate(([key, initial]) => localStorage.setItem(key, JSON.stringify(initial)), [practiceKey, draft('competing draft')])
  await start(page)
  assert.equal(await page.evaluate(() => states.at(-1)), 'error')
  await page.close()
  const next = await open()
  await start(next)
  await next.locator('[data-draft-recovery]').click()
  const dialog = next.locator('dialog')
  await dialog.waitFor({ timeout: 3000 })
  assert.deepEqual(await dialog.locator('pre').allTextContents(), ['winning draft', 'competing draft'])
  assert(await dialog.evaluate(element => element.scrollWidth <= element.clientWidth))
  await next.evaluate(() => Object.defineProperty(navigator, 'clipboard', {
    value: { writeText: async text => { window.copied = text } },
  }))
  await dialog.locator('section button').first().click()
  assert.equal(await next.evaluate(() => window.copied), 'winning draft')
  const download = next.waitForEvent('download')
  await dialog.locator('[data-export]').click()
  const [exported] = JSON.parse(readFileSync(await (await download).path(), 'utf8'))
  assert.equal(exported.lesson, lesson.title)
  assert.equal(exported.alternate, 'competing draft')
  assert.equal(exported.cloud, 'winning draft')
  await dialog.locator('[value=cloud]').check()
  await dialog.locator('[type=submit]').click()
  await dialog.waitFor({ state: 'hidden', timeout: 3000 })
  const resolution = calls.at(-1).ops[0]
  assert.deepEqual(resolution.value.resolves, ['alternate'])
  assert.equal(resolution.value.base, 'head')
  assert.equal(resolution.value.text, 'winning draft')
  assert.equal(await next.evaluate(() => states.at(-1)), 'synced')
  assert.deepEqual(await next.evaluate(() => hpDraftRecovery.list()), [])
})

test('a private open-editor copy survives reload until chosen in the recovery dialog', async t => {
  const { open, calls } = await setup(t, body => ({ changes: body.ops }))
  const page = await open()
  const key = 'hallpass.workspace.open-drafts.' + actor
  await page.evaluate(([practice, current, copies, alternate]) => {
    localStorage.setItem(practice, JSON.stringify(current))
    localStorage.setItem(copies, JSON.stringify({ 'open-test': { key: 'lesson', alternate } }))
  }, [practiceKey, draft('current'), key, draft('still typing').drafts.lesson])
  await start(page)
  assert.equal(await page.evaluate(() => states.at(-1)), 'error')
  assert.equal(calls[0].ops[0].value.text, 'current')
  await page.close()
  const next = await open()
  await start(next)
  await next.locator('[data-draft-recovery]').click()
  const dialog = next.locator('dialog')
  await dialog.waitFor({ timeout: 3000 })
  assert.deepEqual(await dialog.locator('pre').allTextContents(), ['current', 'still typing'])
  await dialog.locator('[value=alternate]').check()
  await dialog.locator('[type=submit]').click()
  await dialog.waitFor({ state: 'hidden', timeout: 3000 })
  assert.equal(calls.at(-1).ops[0].value.text, 'still typing')
  assert.equal(calls.at(-1).ops[0].value.base, calls[0].ops[0].id)
  assert.equal(calls.at(-1).ops[0].value.resolves, undefined)
  assert.deepEqual(await next.evaluate(() => hpDraftRecovery.list()), [])
  assert.equal(await next.evaluate(() => states.at(-1)), 'synced')
})

for (const [store, method] of [['meta', 'get'], ['ops', 'getAll']]) {
  test('stopping during the initial ' + store + ' read leaves no stale recovery control or updates', async t => {
    const { open, calls } = await setup(t, () => ({}))
    const page = await open()
    const copies = 'hallpass.workspace.open-drafts.' + actor
    const result = await page.evaluate(async ({ store, method, copies, alternate }) => {
      const key = 'lesson'
      localStorage.setItem(copies, JSON.stringify({ 'open-test': { key, alternate } }))
      const button = document.querySelector('[data-draft-recovery]')
      let changes = 0
      addEventListener('hp-cloud-change', () => changes++)
      const original = IDBObjectStore.prototype[method]
      IDBObjectStore.prototype[method] = function (...args) {
        const request = original.apply(this, args)
        if (this.name === store) {
          IDBObjectStore.prototype[method] = original
          // Closing IndexedDB allows transactions already in flight to finish.
          window.hpStopCloud()
        }
        return request
      }
      const client = await (await import('/cloud.js')).startCloud()
      // A second receiver lets us await delivery on the same event loop.
      const actor = document.body.dataset.actor
      const sender = new BroadcastChannel('hallpass.cloud.' + actor)
      const witness = new BroadcastChannel(sender.name)
      const delivered = new Promise(resolve => { witness.onmessage = resolve })
      sender.postMessage({ actor, type: 'applied', keys: [key] })
      await delivered
      sender.close()
      witness.close()
      return { stopped: client.stopped, visible: !button.hidden, changes }
    }, { store, method, copies, alternate: draft('keep me').drafts.lesson })
    assert.deepEqual(result, { stopped: true, visible: false, changes: 0 })
    assert.equal(calls.length, 0)
    await start(page)
    await page.locator('[data-draft-recovery]').click()
    await page.locator('dialog').waitFor({ timeout: 3000 })
    assert.equal(await page.locator('dialog pre').textContent(), 'keep me')
  })
}

test('a stop while opening IndexedDB prevents a late first sync', async t => {
  const { open, calls } = await setup(t, () => ({}))
  const page = await open()
  const result = await page.evaluate(async () => {
    const { startCloud } = await import('/cloud.js')
    const pending = startCloud()
    window.hpStopCloud?.()
    const client = await pending
    return { sync: await hpSyncNow(), stopped: client.stopped, recovery: !!window.hpDraftRecovery }
  })
  assert.deepEqual(result, { sync: false, stopped: true, recovery: false })
  assert.equal(calls.length, 0)
})

for (const stopFirst of [true, false]) {
  test('a stale stop preserves the new client’s recovery controls, prior stop: ' + stopFirst, async t => {
    const { open } = await setup(t, () => ({}))
    const page = await open()
    const result = await page.evaluate(async ({ stopFirst, alternate }) => {
      const { startCloud } = await import('/cloud.js')
      const previous = await startCloud()
      await hpSyncNow()
      if (stopFirst) previous.stop()
      localStorage.setItem('hallpass.workspace.open-drafts.' + document.body.dataset.actor,
        JSON.stringify({ 'open-test': { key: 'lesson', alternate } }))
      const current = await startCloud()
      await hpSyncNow()
      const recovery = window.hpDraftRecovery
      previous.stop()
      return {
        visible: !document.querySelector('[data-draft-recovery]').hidden,
        retained: window.hpDraftRecovery === recovery,
        active: !current.stopped,
      }
    }, { stopFirst, alternate: draft('retained').drafts.lesson })
    assert.deepEqual(result, { visible: true, retained: true, active: true })
    await page.locator('[data-draft-recovery]').click()
    await page.locator('dialog').waitFor({ timeout: 3000 })
    assert.equal(await page.locator('dialog pre').textContent(), 'retained')
  })
}

test('a final commit after stop keeps the pass without refreshing the old page', async t => {
  const { open } = await setup(t, () => ({
    cursor: 1, changes: [{ id: 'credit', kind: 'pass', key: 'lesson', value: identity, at: 1000 }],
  }))
  const page = await open()
  const result = await page.evaluate(async key => {
    const put = IDBObjectStore.prototype.put
    IDBObjectStore.prototype.put = function (row, ...args) {
      const request = put.call(this, row, ...args)
      if (row.key === 'cursor') {
        IDBObjectStore.prototype.put = put
        request.addEventListener('success', window.hpStopCloud)
      }
      return request
    }
    let changes = 0
    addEventListener('hp-cloud-change', () => changes++)
    const client = await (await import('/cloud.js')).startCloud()
    await hpSyncNow()
    return { stopped: client.stopped, changes, completed: JSON.parse(localStorage.getItem(key)).completed }
  }, practiceKey)
  assert.deepEqual(result, { stopped: true, changes: 0, completed: ['lesson'] })
})

test('a replacement account owns the controls even while the first database opens', async t => {
  const { open, calls } = await setup(t, () => ({}))
  const page = await open()
  const nextActor = 'b'.repeat(64)
  const result = await page.evaluate(async actor => {
    const { startCloud } = await import('/cloud.js')
    const previous = startCloud()
    document.body.dataset.actor = actor
    const current = startCloud()
    const stopCurrent = window.hpStopCloud
    const [oldClient, newClient] = await Promise.all([previous, current])
    await hpSyncNow()
    const retained = window.hpStopCloud === stopCurrent
    stopCurrent?.()
    return { retained, oldStopped: oldClient.stopped, newStopped: newClient.stopped }
  }, nextActor)
  assert.deepEqual(result, { retained: true, oldStopped: true, newStopped: true })
  assert.deepEqual(calls.map(body => body.actor), [nextActor])
})
