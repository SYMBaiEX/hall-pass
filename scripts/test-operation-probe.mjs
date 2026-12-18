import assert from 'node:assert/strict'
import test from 'node:test'
import {checkPulse, probes} from './operation-probe.mjs'

test('external check fails on missing, stale, future or unhealthy monitor status', () => {
  const now = 1797550000000
  checkPulse(String(now - 899999), now)
  for (const value of [undefined, '', 'incident', String(now - 900000), String(now + 61000)])
    assert.throws(() => checkPulse(value, now))
})

test('external check rejects error pages masquerading as a successful deployment', async () => {
  const responses = {
    '/auth/options': JSON.stringify({hosted:true, direct:true, spacetime:true, signedIn:false}),
    '/': '<main id="guides"></main>',
    '/offline-worker.js': 'const OFFLINE_VERSION = "sample"',
    '/orbit/guide.wasm': Uint8Array.of(0,97,115,109,1,0,0,0),
  }
  const probe = bad => probes(async (url, options) => {
    assert.equal(options.redirect,'error')
    const {origin,pathname} = new URL(url)
    assert.equal(origin, 'https://hallpasslabs.com')
    return new Response(pathname === bad ? '<html>Error</html>' : responses[pathname])
  })
  await probe()
  for (const path of Object.keys(responses)) await assert.rejects(probe(path))
})
