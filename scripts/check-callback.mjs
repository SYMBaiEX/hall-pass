// Exercise the static return page without credentials, requests or a browser.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {runInNewContext} from 'node:vm'

const script = readFileSync(new URL('../music-auth/return.js', import.meta.url), 'utf8')
const state = 'a'.repeat(43)
function run(search) {
  let cleaned = false
  let next
  const pathname = '/spotify/callback'
  runInNewContext(script, {
    URL, URLSearchParams,
    history: {replaceState(_, title, path) { cleaned = path === pathname }},
    document: {querySelector() { return {} }},
    location: {search, pathname, replace(value) {
      assert.ok(cleaned)
      next = new URL(value)
      assert.equal(next.origin + next.pathname, 'http://127.0.0.1:51763/callback')
    }}
  })
  assert.ok(cleaned)
  return next && Object.fromEntries(next.searchParams)
}
assert.equal(run('?code=sample'), undefined)
assert.equal(run('?state=short&code=sample'), undefined)
assert.equal(run('?state=' + state), undefined)
assert.deepEqual(run('?state=' + state + '&code=sample&url=https://example.com'), {state, code:'sample'})
assert.deepEqual(run('?state=' + state + '&error=access_denied&code=sample'), {state, error:'access_denied'})
