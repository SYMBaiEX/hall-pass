import assert from 'node:assert/strict'
import test from 'node:test'
import { observe, recordBatch, recordRetry, pauseResponse } from './operations.js'
import { chmodSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { execFileSync } from 'node:child_process'
import { manage } from '../../scripts/operation-agent.mjs'
import { advance, poll, monitorStatus, readDelivery, incidentWindow, windowReport } from '../../scripts/operation-monitor.mjs'
import { report } from '../../scripts/operation-report.mjs'

test('concurrent operations emit counts without learner or error data', async t => {
  const env = process.env
  t.after(() => { process.env = env })
  process.env = { HP_OPERATIONS:'1', HP_PAUSE_STUDY_WRITES:'1' }
  const samples = []
  t.mock.method(console, 'info', line => samples.push(JSON.parse(line)))
  const submit = (path, fn) => observe(new Request('https://test.invalid' + path), fn)
  await Promise.all([
    submit('/api/sync?secret=private', async () => {
      recordRetry()
      await new Promise(resolve => setImmediate(resolve))
      recordBatch([{at:Date.now()-9000, value:'private'}],
        {acked:['private'], rejected:[], changes:[{kind:'conflict', value:'private'}]})
      return Response.json({})
    }),
    submit('/api/auth/private', () => Response.json({}, {status:401})),
    submit('/api/assess/submit', () => pauseResponse('/api/assess/submit')),
    submit('/dashboard', () => Response.json({})),
    submit('/learn?id=private', () => Response.json({})),
  ])
  assert(!JSON.stringify(samples).includes('private'))
  const {rows, alerts} = report(samples)
  assert.deepEqual(alerts, ['assessment paused'])
  const sync = rows.find(row => row.group === 'sync')
  assert.equal(sync.accepted,1)
  assert.equal(sync.conflicts,1)
  assert.equal(sync.retries,1)
  assert(sync.oldestBatchSeconds >= 9)
  assert.equal(rows.find(row => row.group === 'auth').retries,0)
  assert.equal(rows.find(row => row.group === 'workspace').reader,1)
})

test('alert on sustained errors and recover on the next healthy window', () => {
  const sample = {event:'hp.operation', group:'sync', status:503, ms:6010}
  const healthy = {...sample, status:200, ms:91}
  const baseline = Array(20).fill(healthy)
  assert.deepEqual(report([...baseline, sample, sample, sample]).alerts,['sync errors','sync latency'])
  assert.deepEqual(report(baseline).alerts,[])
})


function logs(statuses, group = 'sync', overrides = {}) {
  const lines = statuses.map(status => JSON.stringify({type:'log',data:{
    message:JSON.stringify({event:'hp.operation',group,status,ms:12}), path:'/private',
  }}))
  lines.push(JSON.stringify({type:'summary',pagination:{hasMore:false},
    recordsReturned:statuses.length,excludedIntervals:[],...overrides}))
  return lines.join('\n')
}

test('an incomplete or malformed log window cannot signal recovery', () => {
  for (const summary of [{recordsReturned:0},{excludedIntervals:[1]},{pagination:{hasMore:true}}])
    assert.throws(() => windowReport(logs([200],'sync',summary)), /Incomplete/)
  assert.throws(() => windowReport(logs([200]).replace('hp.operation','other')), /Invalid/)
  assert.throws(() => windowReport(logs([600])), /Invalid/)
  assert.throws(() => windowReport(logs([200], 'unknown')), /Invalid/)
  assert.throws(() => windowReport(logs([200]).split('\n')[0]), /Incomplete/)
})

test('sync alert deduplicates, survives quiet or mixed results and clears on a clean sync', () => {
  const failure = windowReport(logs([400,400,400,200]))
  assert(!JSON.stringify(failure).includes('private'))
  const incident = advance([], failure)
  assert.deepEqual(incident.messages,['Investigate sync requests invalid'])
  for (const sample of [failure,windowReport(logs([])),windowReport(logs([200],'auth')),
      windowReport(logs([401])),windowReport(logs([400,200]))]) {
    assert.deepEqual(advance(incident.alerts,sample).messages,[])
  }
  const missing = advance(incident.alerts,{alerts:['monitor unavailable'],rows:[]})
  assert.deepEqual(missing.messages,['Investigate monitor unavailable'])
  const quiet = advance(missing.alerts,windowReport(logs([])))
  assert.deepEqual(quiet.messages,['Recovered · monitor unavailable'])
  assert.deepEqual(advance(quiet.alerts,windowReport(logs([200]))).messages,[])
  const good = advance(quiet.alerts,report([{event:'hp.operation',group:'sync',status:200,accepted:1}]))
  assert.deepEqual(good.messages,['Recovered · sync requests invalid'])
  assert.deepEqual(good.alerts,[])
})

test('sync alerts count affected requests and require clean write evidence', () => {
  const ok = {event:'hp.operation', group:'sync', status:200, accepted:1}
  for (const [fields,alert] of [
    [{status:413,accepted:0},'sync requests invalid'],
    [{status:429,accepted:0},'sync throttled'],
    [{rejected:12},'sync writes rejected'],
    [{retries:8},'sync database retries'],
  ]) {
    const bad = {...ok,...fields}
    const sustained = Array(3).fill(bad)
    assert.deepEqual(report([bad]).alerts,[])
    assert.deepEqual(report([...sustained,...Array(58).fill(ok)]).alerts,[])
    const current = report([...sustained,...Array(57).fill(ok)])
    assert.deepEqual(current.alerts,[alert])
    assert.deepEqual(advance(current.alerts,report([ok,bad])).alerts,[alert])
    assert.deepEqual(advance(current.alerts,report([ok])).alerts,[])
  }
})

test('escalation uses separate failing windows and acknowledgement expires on recovery', () => {
  const bad = windowReport(logs([429,429,429]))
  const min = 60000
  const first = incidentWindow({}, bad, [], min)
  assert.deepEqual(first.messages,['Investigate sync throttled'])
  const receipt = first.state.incidents
  assert.deepEqual(incidentWindow(first.state,bad,[],2*min).messages,[])
  assert.deepEqual(incidentWindow(first.state,report([]),[],6*min).messages,[])
  const second = incidentWindow(first.state,bad,[],6*min)
  assert.deepEqual(second.messages,['Escalate sync throttled · unacknowledged'])
  assert.deepEqual(incidentWindow(second.state,bad,[],11*min).messages,[])
  assert.deepEqual(incidentWindow(second.state,bad,[],21*min).messages,second.messages)
  const seen = incidentWindow(second.state,bad,receipt,21*min)
  assert.deepEqual(seen.messages,[])
  assert.equal(seen.state.incidents[0].acknowledged,true)
  const ok = report([{event:'hp.operation',group:'sync',status:200,accepted:1}])
  const recovered = incidentWindow(seen.state,ok,receipt,22*min)
  assert.deepEqual(recovered.messages,['Recovered · sync throttled'])
  const recurrence = incidentWindow(recovered.state,bad,receipt,23*min)
  assert.equal(recurrence.state.incidents[0].acknowledged,false)
  assert.deepEqual(recurrence.messages,first.messages)
})

function temporary(t) {
  const dir = mkdtempSync(join(tmpdir(), 'hp-ops-'))
  t.after(() => rmSync(dir, {force:true, recursive:true}))
  return dir
}

test('watchdog flags a missing or hung poll once and reports when polling resumes', async t => {
  const root = temporary(t)
  const alerts = []
  const run = (watchdog, mins) => poll({
    root, watchdog, now:mins * 60000, sample:() => report([]), local:m => alerts.push(m),
  })
  await run(true, 0)
  await run(true, 1)
  assert.deepEqual(alerts,['Investigate missing monitor heartbeat'])
  await run(false, 2)
  await run(true, 3)
  assert.equal(alerts.pop(), 'Recovered · monitor heartbeat')
  assert.equal(monitorStatus(root, 3 * 60000).healthy,true)
  await run(true, 11)
  assert.equal(alerts.length, 1)
  await run(true, 12)
  assert.equal(alerts.pop(), 'Investigate missing monitor heartbeat')
  assert.equal(monitorStatus(root, 12 * 60000).healthy,false)
  await run(false, 15)
  await run(true, 16)
  assert.equal(alerts.pop(), 'Recovered · monitor heartbeat')
  assert.equal(alerts.pop(), 'Review missed gateway checks')
  assert.equal(monitorStatus(root, 16 * 60000).healthy,true)
  assert.equal(monitorStatus(root, 26 * 60000).watching,false)
})

test('failed alert delivery is retried before recovery without resending successful notifications', async t => {
  const root = temporary(t)
  const endpoints = {incidents:'https://alert.invalid/private',heartbeat:'https://beat.invalid/private'}
  writeFileSync(join(root,'delivery.json'),JSON.stringify(endpoints), {mode:0o600})
  const external = [], notifications = []
  const options = {root, now:0, local:m => notifications.push(m), send:async (url,body) => {
    external.push({url,body})
    if (external.length === 1) throw Error('private delivery error')
  }}
  const first = await poll({...options, sample:() => windowReport(logs([429,429,429]))})
  assert.equal(first.deliveryError,true)
  assert.equal(external.length,1)
  assert.equal(first.outbox.length,1)
  assert.equal(notifications.length,1)
  const file = join(root,'window.json')
  assert(!readFileSync(file,'utf8').includes('private'))
  assert.equal(statSync(file).mode & 0o777, 0o600)
  const good = report([{event:'hp.operation',group:'sync',status:200,accepted:1}])
  const next = await poll({...options,now:240000,sample:() => good})
  assert.equal(next.outbox.length, 0)
  assert.deepEqual(notifications,['Investigate sync throttled','Recovered · sync throttled'])
  assert.deepEqual(external[0],external[1])
  assert.deepEqual(external[2].body.messages,[notifications[1]])
  assert.equal(external[3].url,endpoints.heartbeat)
  assert(!JSON.stringify(external.map(e => e.body)).includes('private'))
  await poll({...options,now:480000,sample:() => ({alerts:['monitor unavailable'],rows:[]})})
  assert.equal(external.length,5)
  assert.deepEqual(external[4].body.messages,['Investigate monitor unavailable'])
})

test('a failing local notification cannot suppress external paging', async t => {
  const root = temporary(t)
  writeFileSync(join(root,'delivery.json'),'{"incidents":"https://alert.invalid"}', {mode:0o600})
  const alerts = []
  const inputs = {root, sample:() => windowReport(logs([503,503,503])),send:(url,body) => alerts.push(body)}
  const first = await poll({...inputs,local:() => {throw Error('failed')}})
  assert.equal(alerts.length,1)
  assert.equal(first.outbox.length,1)
  const next = await poll({...inputs,local:() => {}})
  assert.equal(alerts.length,1)
  assert.equal(next.outbox.length,0)
})

test('delivery settings must be private HTTPS endpoints and never appear in errors', t => {
  const root = temporary(t)
  for (const url of ['http://example.invalid/private','https://private@example.invalid','non-url-sensitive','https://a.invalid/#private']) {
    writeFileSync(join(root,'delivery.json'),JSON.stringify({incidents:url}),{mode:0o600})
    assert.throws(() => readDelivery(root), e => !e.message.includes(url))
  }
  rmSync(join(root,'delivery.json'))
  writeFileSync(join(root,'delivery.json'),'{"heartbeat":"https://beat.invalid/private"}',{mode:0o644})
  chmodSync(join(root,'delivery.json'),0o644)
  assert.throws(() => readDelivery(root), /private delivery/)
})

test('launch agent install, replacement and removal use fixed jobs without environment secrets',
  {skip:process.platform !== 'darwin'}, t => {
    const root = temporary(t)
    const dir = join(root,'Launch Agents')
    const registered = new Set()
    const control = (action, target, file) => {
      if (action === 'bootstrap') {
        const spec = JSON.parse(execFileSync('/usr/bin/plutil',['-convert','json','-o','-',file]))
        assert.equal(statSync(file).mode & 0o777,0o600)
        assert.equal(spec.ProgramArguments[1],join(root,'operation-monitor.mjs'))
        assert.equal(spec.StartInterval, spec.ProgramArguments[2] === '--notify' ? 240 : 60)
        assert.deepEqual(Object.keys(spec.EnvironmentVariables), ['PATH'])
        registered.add(target + '/' + spec.Label)
      } else if (action === 'bootout') assert(registered.delete(target))
      else if (!registered.has(target)) throw Object.assign(Error('missing'),{status:113})
    }
    const run = command => manage(command,root,dir,control)
    const {files} = run('plan')
    assert.equal(registered.size,0)
    run('install')
    run('install')
    assert.equal(run('status').registered.length,2)
    run('uninstall')
    assert.equal(registered.size,0)
    for (const file of files) assert.throws(() => statSync(file), {code:'ENOENT'})
  })

test('required backup shares incident, retry and recovery state with the external signal', async t => {
  const root = temporary(t)
  const alerts = []
  writeFileSync(join(root,'external.json'),JSON.stringify({enabled:true,requireBackup:true}))
  const run = mins => poll({root,now:mins*60000,sample:()=>report([]),local:m=>alerts.push(m)})
  const receipt = join(root,'backup-status.json')
  await run(0)
  await poll({root,now:0,watchdog:true,local:m=>alerts.push(m)})
  await run(1)
  assert.deepEqual(alerts,['Investigate backup unavailable'])
  assert.equal(monitorStatus(root,60000).healthy,false)
  writeFileSync(receipt,JSON.stringify({verified:true,checkedAt:new Date(60000)}))
  await run(2)
  assert.equal(alerts.pop(),'Recovered · backup unavailable')
  assert.equal(monitorStatus(root,120000).healthy,true)
  await run(11)
  assert.deepEqual(monitorStatus(root,660000).alerts,['backup unavailable'])
  writeFileSync(receipt,'{')
  await run(12)
  assert.equal(alerts.pop(),'Investigate backup unavailable')
})
