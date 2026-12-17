import assert from 'node:assert/strict'
import test from 'node:test'
import { observe, recordBatch, recordRetry, pauseResponse } from './operations.js'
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
