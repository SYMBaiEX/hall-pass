// Opt-in integration rehearsal. No database name or portal token is accepted.
// CLI publisher authentication stays inside the CLI. Tests see only synthetic records and an ephemeral delegate.
import assert from 'node:assert/strict'
import { execFileSync, spawn } from 'node:child_process'
import { once } from 'node:events'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { verifiedCheckpoint } from './backup.mjs'
import { randomBytes } from 'node:crypto'
import { setTimeout as sleep } from 'node:timers/promises'
import { fileURLToPath } from 'node:url'
import test from 'node:test'
import { authRoute, authenticatedKey, session } from '../website/server/auth.js'
import { get, cas, withSession, deleteAccountData } from '../website/server/db.js'
import { accountLifecycle, restoreStudy, rotatePortal, transientRetention } from './study-lifecycle.mjs'

const withClients = process.argv[3] === '--cutover'
assert.deepEqual(process.argv.slice(2), withClients ? ['--maincloud','--cutover'] : ['--maincloud'], 'Run node scripts/check-maincloud.mjs --maincloud')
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

async function encryptedRecovery(t, delegate) {
  const sourceId = created.get(source), targetId = created.get(target)
  assert(sourceId && targetId && sourceId !== targetId)
  assert.equal(process.env.HP_DB_NAME, source)
  const dirs = []
  t.after(() => {
    for (const dir of dirs) rmSync(dir, {recursive:true, force:true})
  })
  for (const label of ['study','journal','receipt'])
    dirs.push(mkdtempSync(join(tmpdir(), 'hp-' + label + '-')))
  const key = randomBytes(32)
  async function capture(command) {
    const env = {...process.env}
    delete env.HP_DB_TOKEN
    const child = spawn(process.execPath, ['scripts/backup.mjs','--publisher-cli',command,sourceId,...dirs],
      {cwd:root, env, stdio:['ignore','pipe','pipe','pipe']})
    let out = '', err = ''
    child.stdout.on('data', data => { out += data })
    child.stderr.on('data', data => { err += data })
    child.stdio[3].end(key)
    const [code] = await once(child, 'close')
    assert.equal(code, 0, err)
    return JSON.parse(out)
  }
  const id = () => randomBytes(32).toString('hex')
  const removed = id(), erase = 'session:' + id()
  assert(await cas(erase, 0, {actor:removed, provider:'oidc', expiresAt:Date.now()+120000}))
  assert(await withSession(erase, () => cas('profile:'+removed, 0, {name:'Synthetic'})))

  const env = process.env, origin = 'http://127.0.0.1:7402'
  t.after(() => { process.env = env })
  process.env = {...env, HP_AUTH_MODE:'direct', HP_ORIGIN:origin}
  const email = nonce + '@example.invalid', password = id()
  const mail = {key:id(), async send(message) { this.code = message.code }}
  const auth = data => authRoute(new Request(origin + '/api/auth/login?provider=email', {
    method:'POST', headers:{origin, 'content-type':'application/json', 'x-vercel-forwarded-for':nonce},
    body:JSON.stringify({email, ...data}),
  }), {mail})
  const browser = response => {
    assert.equal(response.status, 200)
    return new Request(origin, {headers:{cookie:response.headers.get('set-cookie').split(';')[0]}})
  }
  assert.equal((await auth({action:'create', password})).status, 202)
  const original = browser(await auth({action:'register', code:mail.code, password}))
  const {actor:learner} = await session(original)
  const save = authenticatedKey(original)
  const billing = {customer:'cus_' + nonce}
  assert(await withSession(save, () => cas('profile:'+learner, 0, {name:'Synthetic', billing})))
  const passwordKey = 'password:' + learner
  const {verifiedAt} = (await get(passwordKey)).value
  mail.code = undefined
  assert.equal((await auth({action:'recover'})).status, 202)
  const pending = mail.code
  assert(pending && (await get(passwordKey)).value.challenge?.purpose === 'reset')
  const initial = await capture('checkpoint')
  await withSession(erase, deleteAccountData)
  const afterRemoval = await capture('refresh')
  assert.equal(afterRemoval.snapshot, initial.checkpoint)
  const filtered = verifiedCheckpoint(sourceId, ...dirs, key)
  assert(!filtered.rows['profile:'+removed])
  assert.deepEqual(filtered.rows['deleted:'+removed], [1,'{}'])
  const profile = {name:'Newer', billing}
  assert(await withSession(save, () => cas('profile:'+learner, 1, profile)))
  const updated = await capture('refresh')
  assert.equal(updated.snapshot, updated.checkpoint)
  assert.notEqual(updated.snapshot, initial.checkpoint)
  const start = performance.now()
  const {rows,journal} = verifiedCheckpoint(sourceId, ...dirs, key)
  assert.deepEqual(rows['profile:'+learner], [2,JSON.stringify(profile)])
  const marker = {recoveryRequired:true, verifiedAt}
  assert(rows[passwordKey]?.[1] === JSON.stringify(marker), 'Expected only a verified mailbox reservation')
  // Only this tiny, freshly-created synthetic fixture may travel through CLI
  // arguments. Real restores use a POST body and protected descriptor 4.
  assert(Object.keys(rows).every(k => k.startsWith('deleted:') || k === 'profile:'+learner || k === passwordKey))
  const data = [sourceId,targetId,JSON.stringify(rows),JSON.stringify(journal.rows)]
  cli('call', targetId, 'hp_restore_study', ...data.map(value => JSON.stringify(value)))
  const result = JSON.parse(JSON.parse(cli('call',targetId,'hp_study_snapshot','true')))
  assert.equal(result[0],targetId)
  assert.equal(result[3],2)
  assert.deepEqual(result[2],journal.rows)
  t.diagnostic('Encrypted checkpoint through verified import and readback took ' +
    Math.ceil(performance.now()-start) + ' ms after capture')

  grant(target, delegate)
  process.env.HP_DB_NAME = target
  assert(await session(original) === null)
  assert.equal((await auth({action:'login', password})).status, 401)
  const replacement = id()
  assert.equal((await auth({action:'reset', code:pending, password:replacement})).status, 401)
  mail.code = undefined
  assert.equal((await auth({action:'recover'})).status, 202)
  assert.equal((await auth({action:'reset', code:mail.code, password:replacement})).status, 200)
  const fresh = browser(await auth({action:'login', password:replacement}))
  assert.equal((await session(fresh)).actor, learner)
  assert(await session(original) === null)
  const restored = await withSession(authenticatedKey(fresh), () => get('profile:'+learner))
  assert.deepEqual(restored, {version:2, value:profile})
  t.diagnostic('Fresh email proof restored the original profile and synthetic Stripe binding')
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
  await t.test('encrypted recovery, deletion refresh, mailbox reset and billing continuity',
    t => encryptedRecovery(t, delegate))
  t.diagnostic('Delegated reads and writes transferred to replacement portal')
  await t.test('synthetic registration, revocation, re-registration and stale queue isolation', t => accountLifecycle(t, absent))
  await t.test('retention and challenge cleanup', transientRetention)
  await t.test('isolated restore, later deletion and offline replay', t => restoreStudy(t, absent))
  await t.test('idle sweep removes aged plan preferences without a new write', idleSweep)
  if (withClients) {
    await t.test('Mac and Chrome replay against disposable Maincloud databases', async () => {
      const token = process.env.HP_DB_TOKEN
      delete process.env.HP_DB_TOKEN
      const {default:cutover} = await import('./test-cloud-cutover.cjs')
      await cutover({source,target,token})
    })
  }
})
