import assert from 'node:assert/strict'
import { test } from 'node:test'
import { databaseTarget, runnerTarget, verifyDeployment } from './targets.js'
import { run } from './runner.js'
import portal from '../api/portal.js'

const production = {
  VERCEL_ENV:'production', HP_AUTH_MODE:'direct',
  HP_DB_URL:'https://maincloud.spacetimedb.com/', HP_DB_NAME:'hall-pass-labs-prod',
  HP_DB_TOKEN:'example-only', HALL_PASS_GOOGLE_CLIENT_ID:'google-client',
  HALL_PASS_GOOGLE_CLIENT_SECRET:'google-example', HALL_PASS_GITHUB_CLIENT_ID:'github-client',
  HALL_PASS_GITHUB_CLIENT_SECRET:'github-example',
}

test('production checks require the canonical site, identity providers and database', () => {
  verifyDeployment(production)
  for (const change of [
    {HP_AUTH_MODE:'oidc'}, {HP_ORIGIN:'http://127.0.0.1:7402'}, {HP_DB_NAME:'hall-pass-local'},
    {HP_DB_URL:'https://other.example.test'}, {HP_DB_TOKEN:''}, {HALL_PASS_GOOGLE_CLIENT_SECRET:''},
    {HALL_PASS_GITHUB_CLIENT_ID:' '}, {HP_RUNNER_URL:'https://runner.example.test'},
    {HP_RUNNER_URL:'https://runner.example.test', HP_RUNNER_TOKEN:'x'.repeat(32), HP_DB_TOKEN:'x'.repeat(32)},
  ]) assert.throws(() => verifyDeployment({...production,...change}))
  assert.throws(() => databaseTarget({...production,VERCEL_ENV:'preview'}), /isolated/)
  assert.equal(databaseTarget({}), 'http://127.0.0.1:3700/v1/database/hall-pass-local')
})

test('service origins require TLS outside development loopback and reject ambient credentials', () => {
  assert.equal(runnerTarget({HP_RUNNER_URL:'http://127.0.0.1:7420'}).href, 'http://127.0.0.1:7420/run')
  for (const url of ['http://example.test', 'https://user@example.test', 'https://example.test/path',
    'https://example.test/?q=x', 'not-a-url', 'http://127.0.0.1:3700']) {
    assert.throws(() => runnerTarget({...production, HP_RUNNER_URL:url}))
    assert.throws(() => databaseTarget({VERCEL_ENV:'preview', HP_DB_URL:url}))
  }
})

test('runner sends learner requests to its configured origin without following redirects', async t => {
  const env = process.env
  t.after(() => { process.env = env })
  process.env = {...production,HP_RUNNER_URL:'https://runner.example.test', HP_RUNNER_TOKEN:'x'.repeat(32)}
  let options
  t.mock.method(globalThis, 'fetch', async (url, init) => {
    options = [url.href,init.redirect]
    return Response.json({stdout:'ok',stderr:'',exitCode:0})
  })
  await run({language:'python',source:'print(1)'})
  assert.deepEqual(options, ['https://runner.example.test/run', 'error'])
})

test('private responses including redirects and errors remain uncacheable and unframed', async () => {
  for (const path of ['/auth/options', '/profile', '/data/catalog.json', '/api/sync']) {
    const response = await portal.fetch(new Request('https://hallpasslabs.com' + path))
    assert.equal(response.headers.get('Cache-Control'), 'private, no-store')
    assert.equal(response.headers.get('Referrer-Policy'), 'no-referrer')
    assert.equal(response.headers.get('X-Frame-Options'), 'DENY')
    assert.match(response.headers.get('Content-Security-Policy'), /frame-ancestors 'none'/)
  }
})
