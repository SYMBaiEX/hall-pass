import assert from 'node:assert/strict'
import test from 'node:test'
import { observe, recordBatch, recordRetry, pauseResponse } from './operations.js'
import { advance, incidentWindow, windowReport } from '../../scripts/operation-monitor.mjs'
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
    submit('/dashboard?classic=1', () => Response.json({})),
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
