// Opt-in integration rehearsal. No database name or portal token is accepted.
// CLI publisher authentication stays inside the CLI. Tests see only an ephemeral delegate.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { randomBytes } from 'node:crypto'
import { setTimeout as sleep } from 'node:timers/promises'
import { fileURLToPath } from 'node:url'
import test from 'node:test'
import { get, cas } from '../website/server/db.js'
import { accountLifecycle, restoreStudy, rotatePortal, transientRetention } from './study-lifecycle.mjs'

assert.deepEqual(process.argv.slice(2), ['--maincloud'], 'Run node scripts/check-maincloud.mjs --maincloud')
const root = fileURLToPath(new URL('../', import.meta.url))
const base = 'https://maincloud.spacetimedb.com'
const nonce = randomBytes(12).toString('hex')
const source = 'hall-pass-test-drill-' + nonce
const target = 'hall-pass-test-restore-' + nonce
const modulePath = 'services/spacetime/target/wasm32-unknown-unknown/release/hall_pass_spacetime.wasm'
const created = new Map()

function cli(command, ...args) {
  // Never pass the ephemeral gateway token through to a publisher command.
  const env = {...process.env, NO_COLOR:'1'}
  delete env.HP_DB_TOKEN
  return execFileSync('spacetime', [command, '--server', base, '--no-config', ...args], {
    cwd:root, env, encoding:'utf8', timeout:60000, stdio:['ignore','pipe','pipe'],
  }).replace(/\x1b\[[\d;]*m/g, '')
}

function publish(name) {
  assert(name === source || name === target)
  assert(!created.has(name))
  const output = cli('publish', '--bin-path', modulePath, '--delete-data=never', '--yes=remote', name)
  const match = output.match(/Created (?:new )?database with name: ([a-z0-9-]+), identity: ([a-f0-9]{64})/)
  assert.equal(match?.[1], name, 'Expected new database ' + name + '. Check the publisher inventory.')
  created.set(name, match[2])
}

function grant(name, identity) {
  assert(created.has(name))
  cli('call', created.get(name), 'set_portal', JSON.stringify(['0x' + identity]))
}

function absent(actor) {
  const id = created.get(process.env.HP_DB_NAME)
  assert(id)
  assert.match(actor, /^[a-f0-9]{64}$/)
  const where = ['sync', 'profile', 'assessment'].map(prefix => `record_key = '${prefix}:${actor}'`).join(' OR ')
  const result = cli('sql', id, 'SELECT COUNT(*) AS remaining FROM cas_record WHERE ' + where)
  assert.match(result, /^\s*0\s*$/m)
}

async function idleSweep(t) {
  // Age the synthetic plan preference to a few seconds before its retention cutoff.
  const key = 'access-request:' + nonce
  const sentinel = 'test:keep:' + nonce
  const started = performance.now()
  const at = Date.now() - 90 * 86400000 + 5000
  assert(await cas(sentinel, 0, {keep:true}))
  assert(await cas(key, 0, {interest:'cloud', at}))
  assert(await get(key))
  // No portal writes, cleanup calls or scheduled jobs fired by this script.
  await sleep(60000)
  while (await get(key)) {
    assert(performance.now() - started < 90000, 'idle retention did not run in time')
    await sleep(2500)
  }
  assert.deepEqual(await get(sentinel), {version:1, value:{keep:true}})
  t.diagnostic('Observed removal by ' + Math.ceil(performance.now() - started) + ' ms, sentinel unchanged')
}

function dispose() {
  const failures = []
  for (const [name, id] of created) {
    try {
      cli('delete', '--yes', id)
    } catch {
      failures.push(name)
    }
  }
  assert.deepEqual(failures, [], 'Check the inventory and remove remaining rehearsal databases')
  const inventory = cli('list')
  for (const [name, id] of created)
    assert(!inventory.includes(id) && !inventory.includes(name), 'Still listed: ' + name)
}

await test('Maincloud disposable deployment', async t => {
  execFileSync('cargo', ['build','--release','--locked','--target','wasm32-unknown-unknown',
    '--manifest-path','services/spacetime/Cargo.toml'], {cwd:root})
  const inventory = cli('list')
  assert(!inventory.includes(nonce))
  t.after(() => {
    delete process.env.HP_DB_TOKEN
    dispose()
    t.diagnostic('Verified removal of ' + created.size + ' disposable database(s)')
  })
  publish(source)
  publish(target)
  assert.notEqual(created.get(source), created.get(target))
  process.env.HP_DB_URL = base
  process.env.HP_DB_NAME = source
  process.env.HP_TEST_RESTORE_DATABASE = target
  const delegate = await rotatePortal(id => grant(source, id))
  grant(target, delegate)
  t.diagnostic('Delegated reads and writes transferred to replacement portal')
  await t.test('synthetic registration, revocation, re-registration and stale queue isolation', t => accountLifecycle(t, absent))
  await t.test('retention and challenge cleanup', transientRetention)
  await t.test('isolated restore, later deletion and offline replay', t => restoreStudy(t, absent))
  await t.test('idle sweep removes aged plan preferences without a new write', idleSweep)
})
