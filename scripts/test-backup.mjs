// Only freshly provisioned loopback databases. No environment tokens or production state.
import test from 'node:test'
import { testing as sync } from '../website/server/sync.js'
import { verifiedCheckpoint } from './backup.mjs'
import assert from 'node:assert/strict'
import { createHash, randomBytes, randomUUID } from 'node:crypto'
import { execFileSync, spawn, spawnSync } from 'node:child_process'
import { once } from 'node:events'
import { chmodSync, copyFileSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const host = 'http://127.0.0.1:3700/v1'
const root = fileURLToPath(new URL('../', import.meta.url))
const nonce = () => randomBytes(32).toString('hex')
const digest = value => createHash('sha3-256').update(value).digest('hex')

test('publisher recovery and an independent deletion fence on isolated databases', async t => {
  execFileSync('cargo', ['build','--release','--locked','--target','wasm32-unknown-unknown',
    '--manifest-path','services/spacetime/Cargo.toml'], {cwd:root})
  const wasm = readFileSync(join(root,'services/spacetime/target/wasm32-unknown-unknown/release/hall_pass_spacetime.wasm'))
  const createIdentity = async () => (await fetch(host+'/identity', {method:'POST',redirect:'error'})).json()
  const publisher = await createIdentity()
  const delegate = await createIdentity()
  const headers = token => ({authorization:'Bearer '+token})
  async function create() {
    const name = 'hall-pass-test-backup-' + nonce().slice(0,16)
    const response = await fetch(host+'/database/'+name, {method:'PUT',redirect:'error',body:wasm,
      headers:{...headers(publisher.token),'content-type':'application/wasm'}})
    assert.equal(response.ok,true)
    const {Success:{database_identity:id,op}} = await response.json()
    assert.equal(op,'created')
    assert.match(id,/^[a-f0-9]{64}$/)
    t.after(async () => {
      const response = await fetch(host+'/database/'+id,{method:'DELETE',redirect:'error',headers:headers(publisher.token)})
      assert(response.ok, 'Failed to remove isolated test database')
    })
    return id
  }
  const source = await create(), target = await create()
  const call = (id, method, args, token = publisher.token) =>
    fetch(host+'/database/'+id+'/call/'+method+'?confirmed=true', {
      method:'POST', redirect:'error', headers:{...headers(token),'content-type':'application/json'},
      body:JSON.stringify(args),
    })
  async function ok(id, method, args) {
    const result = await call(id, method, args)
    assert(result.ok, method + ' failed ' + result.status)
    return result.text()
  }
  const write = (key, value, version = 0) => ok(source,'hp_cas',[key,version,JSON.stringify(value),false])
  const read = async (key, database = target) => JSON.parse(JSON.parse(await ok(database, 'hp_get', [key])))
  const exportDir = mkdtempSync(join(tmpdir(), 'study-'))
  const journalDir = mkdtempSync(join(tmpdir(), 'fence-'))
  const receipts = mkdtempSync(join(tmpdir(), 'receipts-'))
  t.after(() => {
    for (const dir of [exportDir,journalDir,receipts]) rmSync(dir,{recursive:true,force:true})
  })
  const archive = join(exportDir,'archive')
  const journal = join(journalDir,'journal')
  const key = randomBytes(32)
  async function run(args, {secret=key,token=publisher.token,fail}={}) {
    const p = spawn(process.execPath, ['scripts/backup.mjs','--loopback',...args], {
      cwd:root, env:{}, stdio:['ignore','pipe','pipe','pipe','pipe'],
    })
    let out = '', err = ''
    p.stdout.on('data', data => { out += data })
    p.stderr.on('data', data => { err += data })
    p.stdio[3].end(secret)
    if (!args[0].startsWith('verify')) p.stdio[4].end(token)
    const [status] = await once(p,'close')
    assert(!out.includes('sensitive') && !err.includes('sensitive'))
    if (fail) {
      assert.equal(status,1,'unexpected success')
      assert.match(err,fail)
      return
    }
    assert.equal(status,0,err)
    return JSON.parse(out)
  }

  const principal = nonce()
  const learner = nonce()
  const session = 'session:'+nonce()
  const courses = JSON.parse(readFileSync(join(root,'website/.study/data/catalog.json')))
  const catalog = sync.indexCatalog(courses)
  const [lesson] = catalog.lessons.values()
  const draft = (text, base = '') => ({
    id:randomUUID(), kind:'draft', key:lesson.id, at:Date.now(),
    value:{text, base, exerciseId:lesson.exerciseId, revision:lesson.revision},
  })
  const saved = draft('sensitive draft ☾')
  const state = sync.applyBatch(null,[saved],catalog).state
  assert.equal(state.cursor,1)
  const remove = async generation => {
    const actor = generation ? digest('hall-pass/account:'+principal+':'+generation) : principal
    const grant = 'session:'+nonce()
    await write(grant,{actor,principal,provider:'oidc',expiresAt:Date.now()+60000})
    await ok(source,'hp_delete_account',[grant])
  }
  await remove(0)
  const old = digest('hall-pass/account:'+principal+':1')
  await write('profile:'+old,{name:'sensitive erased name'})
  await write('sync:'+old,state)
  await write('profile:'+learner,{name:'sensitive saved name'})
  await write('sync:'+learner,state)
  await write('sync:'+learner,state,1)
  await write('assessment:'+learner,{private:'sensitive assessment'})
  await write(session,{actor:learner,provider:'oidc',expiresAt:Date.now()+60000})
  await ok(source,'set_portal',[['0x'+delegate.identity]])
  await run(['capture',source,archive], {token:delegate.token,fail:/Snapshot refused/})
  const command = ['checkpoint',source,exportDir,journalDir,receipts]
  const refresh = ['refresh', ...command.slice(1)]
  const verifyLatest = ['verify-latest', ...command.slice(1)]
  const restoreLatest = ['restore-latest', ...command.slice(1)]
  // No extra descriptors, environment credentials or loopback flag.
  function health(expected, database = source) {
    const result = spawnSync(process.execPath,
      ['scripts/backup.mjs','health',database,exportDir,journalDir,receipts],
      {cwd:root, env:{}, encoding:'utf8', timeout:5000})
    assert.equal(result.status, expected ? 1 : 0, result.stderr)
    const output = result.stdout + result.stderr
    for (const privateValue of [source, database, exportDir, journalDir, receipts, 'sensitive'])
      assert(!output.includes(privateValue))
    if (expected instanceof RegExp) return assert.match(result.stderr, expected)
    const report = JSON.parse(result.stdout)
    assert.equal(report.status, expected || 'current')
    assert(report.snapshotAgeSeconds >= report.journalAgeSeconds)
  }
  health(/No checkpoint/)
  await run([...command.slice(0,-1),journalDir],{fail:/separate/})
  const {checkpoint} = await run(command)
  const receiptFile = join(receipts,checkpoint+'.json')
  assert.equal(statSync(receiptFile).mode & 0o777,0o600)
  const pin = JSON.parse(readFileSync(receiptFile))
  assert.equal(pin.source,source)
  assert.equal(pin.checkpoint,checkpoint)
  assert(pin.snapshotAt < pin.journalAt)
  const studyFile = join(exportDir,checkpoint+'.study')
  assert.equal(pin.snapshotReceipt,createHash('sha256').update(readFileSync(studyFile)).digest('hex'))
  const checked = await run(['verify',source,studyFile,join(journalDir,checkpoint+'.journal'),pin.journalReceipt])
  assert.equal(checked.records,5)
  health()
  health(/Unexpected source/,target)
  const updatePin = changes => writeFileSync(receiptFile,JSON.stringify({...pin,...changes}))
  updatePin({snapshotAt:pin.snapshotAt - 3600_000_000})
  health('stale')
  await run(verifyLatest, {fail:/Stale checkpoint/})
  updatePin({snapshotAt:pin.snapshotAt - 1000_000_000, journalAt:pin.journalAt - 950_000_000})
  health('stale')
  await run([...restoreLatest,target], {fail:/Stale checkpoint/})
  updatePin({snapshotAt:pin.snapshotAt - 1})
  await run(verifyLatest, {fail:/timestamps differ/})
  updatePin({journalAt:pin.journalAt + 3600_000_000})
  health(/future/)
  updatePin({snapshotReceipt:nonce()})
  health(/mismatch for snapshot/)
  updatePin({journalReceipt:nonce()})
  health(/mismatch for journal/)
  updatePin({})
  const later = await run(command)
  health()
  rmSync(join(receipts,later.checkpoint+'.json'))
  health(/missing receipt/)
  await run(verifyLatest,{fail:/missing receipt/})
  rmSync(join(journalDir,later.checkpoint+'.journal'))
  health(/missing journal/)
  rmSync(join(exportDir,later.checkpoint+'.study'))
  const early = await run(['journal',source,journal+'.before'])
  const snapshot = await run(['capture',source,archive])
  assert.equal(snapshot.records,5)
  assert.equal(statSync(archive).mode & 0o777,0o600)
  assert(!readFileSync(archive).includes('sensitive'))
  await run(['capture',source,archive],{fail:/Recovery failed/})
  await remove(1)
  const firstRemoval = await run(refresh)
  assert.equal(firstRemoval.snapshot, checkpoint)
  assert.equal(firstRemoval.records, 3)
  health()
  await remove(2)
  const current = await run(refresh)
  assert.equal(current.snapshot, checkpoint)
  assert(current.checkpoint > firstRemoval.checkpoint && current.journalAt > firstRemoval.journalAt)
  assert.deepEqual(JSON.parse(readFileSync(receiptFile)),pin)
  assert.equal((await run(verifyLatest)).journalAt,current.journalAt)
  health()
  await run(refresh,{secret:randomBytes(32),fail:/Recovery failed/})
  const headFile = join(receipts,current.checkpoint + '.json')
  const trusted = readFileSync(headFile)
  const stale = readFileSync(join(receipts,firstRemoval.checkpoint + '.json'))
  writeFileSync(headFile,stale)
  await run([...restoreLatest,target],{fail:/Unexpected source or checkpoint/})
  writeFileSync(headFile,trusted)
  const {receipt} = await run(['journal',source,journal])
  const args = ['verify',source,archive,journal,receipt]
  await run(['verify',source,archive,archive,receipt],{fail:/Independent journal/})
  await run(['verify',source,archive,journal+'.missing',receipt],{fail:/Recovery failed/})
  assert.equal((await run(args)).records,3)
  await run(['verify',source,archive,journal+'.before',early.receipt],{fail:/later deletion journal/})
  await run(['verify',source,archive,journal,nonce()],{fail:/receipt mismatch/})
  await run(['verify',target,archive,journal,receipt],{fail:/Recovery failed/})
  await run(args,{secret:randomBytes(32),fail:/Recovery failed/})
  const damaged = readFileSync(archive)
  damaged[22] ^= 1
  writeFileSync(archive+'.bad',damaged,{mode:0o600})
  await run(['verify',source,archive+'.bad',journal,receipt],{fail:/Recovery failed/})
  chmodSync(archive,0o644)
  await run(args,{fail:/private operator/})
  chmodSync(archive,0o600)
  const restore = ['restore',source,archive,journal,receipt]
  await run([...restore,source],{fail:/Separate destination/})
  await run([...restore,target],{token:delegate.token,fail:/Database refused/})
  await ok(target,'set_portal',[['0x'+delegate.identity]])
  await run([...restore,target],{fail:/Database refused/})
  await ok(target,'set_portal',[['0x'+publisher.identity]])
  const bad = JSON.stringify({['profile:'+learner]:[1,'{"name":"ok"}'],[session]:[1,'{}']})
  const fakeManifest = JSON.stringify({['profile:'+learner]:[1,digest('{"name":"ok"}')],[session]:[1,digest('{}')]})
  const badRead = await call(target,'hp_restore_study',[source,target,bad,fakeManifest])
  assert.equal(badRead.ok,false)
  assert.match(await badRead.text(),/unsupported recovery row/)
  const row = 'profile:'+learner
  const data = JSON.stringify({[row]:[1,'{"name":"ok"}']})
  const wrong = JSON.stringify({[row]:[1,digest('not the original')]})
  const mismatch = await call(target,'hp_restore_study',[source,target,data,wrong])
  assert.equal(mismatch.ok,false)
  assert.match(await mismatch.text(),/recovery journal mismatch/)
  assert.equal(await read('profile:'+learner),null)
  // Restore in clean directories using only the pinned study and latest journal.
  const isolated = ['study','journal','receipt'].map(label => mkdtempSync(join(tmpdir(),label + '-')))
  t.after(() => isolated.forEach(dir => rmSync(dir,{recursive:true,force:true})))
  for (const [index,name] of [current.snapshot+'.study',current.checkpoint+'.journal',current.checkpoint+'.json'].entries())
    copyFileSync(join(command[index+2],name),join(isolated[index],name))
  const latestResult = await run(['restore-latest',source,...isolated,target])
  assert.equal(latestResult.records,3)
  assert.equal(latestResult.journalAt,current.journalAt)
  assert.deepEqual(await read('sync:'+learner),[2,state])
  assert.deepEqual(await read('profile:'+learner),[1,{name:'sensitive saved name'}])
  assert.deepEqual(await read('deleted:'+principal),[3,{}])
  for (const key of [session,'assessment:'+learner,'profile:'+old,'sync:'+old])
    assert.equal(await read(key),null)
  await run([...restore,target],{fail:/Database refused/})

  // An offline device replays the saved op and one unsent draft. The original
  // acknowledgement is preserved and the new edit advances the cursor once.
  const pending = draft('offline edit',saved.id)
  const recovered = (await read('sync:'+learner))[1]
  const replay = sync.applyBatch(recovered,[saved,pending],catalog)
  assert.deepEqual(replay.acked,[saved.id,pending.id])
  assert.equal(replay.state.cursor,2)
  assert.equal(sync.applyBatch(replay.state,[pending],catalog).changed,false)

  // A later journal must reject this snapshot once another write was accepted.
  await write('sync:'+learner,replay.state,2)
  const newer = await run(['journal',source,journal+'.new'])
  await run(['verify',source,archive,journal+'.new',newer.receipt],{fail:/diverged/})
  const changed = await run(refresh)
  assert.equal(changed.snapshot,changed.checkpoint)
  assert(changed.snapshotAt > current.journalAt)
  assert.equal((await run(verifyLatest)).snapshotAt,changed.snapshotAt)
  health()

  // Checkout can create a profile before a learner supplies a display name.
  // Preserve the released lease and idempotency state exactly as billing.js saves them.
  const billingTarget = await create()
  const checkout = {lock:null, binding:randomUUID(), customer:'cus_A', attempt:null, session:'cs_test_A'}
  const lock = {token:randomUUID(), until:Math.floor(Date.now()/1000)+90}
  const profiles = [
    {billing:checkout},
    {name:'sensitive learner', billing:{lock, binding:randomUUID(), customer:'cus_B', attempt:randomUUID()}},
    {billing:{lock:null}},
  ]
  const keys = profiles.map(() => 'profile:'+nonce())
  for (const [i,profile] of profiles.entries()) await write(keys[i],profile)
  const withBilling = await run(refresh)
  assert.equal(withBilling.snapshot,withBilling.checkpoint)
  assert.equal(withBilling.records,changed.records+profiles.length)
  assert.equal((await run(verifyLatest)).records,withBilling.records)

  // Send each malformed profile directly to the empty Rust destination with
  // a matching manifest, so the JS validator cannot mask a restore defect.
  const invalid = [
    {}, {name:null, billing:checkout}, {name:'ok', unexpected:true},
    {billing:{}}, {billing:[]}, {name:'ok', billing:null}, {billing:{...checkout, access:true}},
    {billing:{...checkout, customer:'not-a-customer'}}, {billing:{...checkout, session:'not-a-session'}},
    {billing:{...checkout, binding:'not-a-uuid'}}, {billing:{...checkout, attempt:'not-a-uuid'}},
    {billing:{lock:{...lock, token:'not-a-uuid'}}}, {billing:{lock:{...lock, until:1.5}}},
    {billing:{lock:{...lock, until:0}}}, {billing:{lock:{...lock, extra:true}}},
  ]
  const invalidRow = 'profile:'+nonce()
  for (const [i,profile] of invalid.entries()) {
    await write(invalidRow,profile,i)
    await run(['capture',source,archive+'.invalid-profile'],{fail:/Invalid study record \(profile\)/})
    const encoded = JSON.stringify(profile)
    const payload = JSON.stringify({[invalidRow]:[i+1,encoded]})
    const manifest = JSON.stringify({[invalidRow]:[i+1,digest(encoded)]})
    const rejected = await call(billingTarget,'hp_restore_study',[source,billingTarget,payload,manifest])
    assert.equal(rejected.ok,false,`accepted invalid profile ${i}`)
    assert.match(await rejected.text(),/invalid recovery record/)
    assert.equal(await read(invalidRow,billingTarget),null)
  }
  await ok(source,'hp_cas',[invalidRow,invalid.length,'{}',true])
  assert.equal((await run([...restoreLatest,billingTarget])).records,withBilling.records)
  for (const [i,profile] of profiles.entries())
    assert.deepEqual(await read(keys[i],billingTarget),[1,profile])

  // One consistent capture must cover verified ownership, the customer link,
  // earned credit and progress. No temporary grant or reusable verifier travels.
  const accountTarget = await create()
  const user = nonce(), pendingUser = nonce(), verifiedAt = Date.now()
  const credential = {
    verifiedAt, credentialId:nonce().slice(0,48), salt:nonce().slice(0,48), hash:nonce()+nonce(),
    challenge:{purpose:'reset',proof:nonce(),expiresAt:Date.now()+600000},
  }
  const marker = {recoveryRequired:true,verifiedAt}
  const verified = {assessment:'python-core',key:'assessment:python-core',challengeId:nonce().slice(0,32),at:verifiedAt}
  const assessment = {version:1,verified,current:{private:'sensitive test attempt'},rates:{start:[verifiedAt]}}
  const credit = {version:1,verified,current:null,rates:{start:[],submit:[],run:[]}}
  const grant = 'session:'+nonce()
  const identity = {actor:user,provider:'email',credentialId:credential.credentialId,expiresAt:Date.now()+600000}
  await write('password:'+pendingUser,{challenge:{purpose:'register',proof:nonce(),expiresAt:identity.expiresAt}})
  await write('password:'+user,credential)
  await write('sync:'+user,state)
  await write('profile:'+user,{billing:{customer:'cus_Recovered'}})
  await write('assessment:'+user,assessment)
  await write(grant,identity)
  const all = await run(refresh)
  assert.equal(all.records,withBilling.records+4)
  const opened = verifiedCheckpoint(source,exportDir,journalDir,receipts,key)
  assert.equal(opened.snapshot.schema,2)
  assert.equal(opened.journal.schema,2)
  assert.deepEqual(JSON.parse(opened.rows['password:'+user][1]),marker)
  assert.deepEqual(JSON.parse(opened.rows['assessment:'+user][1]),credit)
  for (const absent of [grant,'password:'+pendingUser]) {
    assert(!Object.hasOwn(opened.snapshot.rows,absent))
    assert(!Object.hasOwn(opened.journal.rows,absent))
  }
  for (const secret of [credential.salt, credential.hash, credential.credentialId, credential.challenge.proof])
    assert(!JSON.stringify(opened).includes(secret))

  // A second line of defense at import must reject even correctly hashed
  // credentials or attempts and leave the destination empty.
  for (const [type,record] of [['password',credential], ['password',{...marker,challenge:credential.challenge}],
    ['password',{...marker,verifiedAt:0}], ['assessment',assessment], ['assessment',{...credit,verified:null}]]) {
    const name = type+':'+user, encoded = JSON.stringify(record)
    const invalid = await call(accountTarget,'hp_restore_study',[source,accountTarget,
      JSON.stringify({[name]:[1,encoded]}),JSON.stringify({[name]:[1,digest(encoded)]})])
    assert(!invalid.ok)
    assert.equal(await read(name,accountTarget),null)
  }
  await run([...restoreLatest,accountTarget])
  assert.deepEqual(await read('password:'+user,accountTarget),[1,marker])
  assert.deepEqual(await read('assessment:'+user,accountTarget),[1,credit])
  assert.deepEqual(await read('profile:'+user,accountTarget),[1,{billing:{customer:'cus_Recovered'}}])
  assert.deepEqual(await read('sync:'+user,accountTarget),[1,state])
  assert.equal(await read(grant,accountTarget),null)
  const update = (key,version,value) => ok(accountTarget,'hp_cas',[key,version,JSON.stringify(value),false])
  await update('password:'+user,1,{...marker,challenge:{purpose:'reset',expiresAt:1}})
  await ok(accountTarget,'hp_cleanup',[])
  assert.deepEqual(await read('password:'+user,accountTarget),[3,marker])
  const recaptured = JSON.parse(JSON.parse(await ok(accountTarget,'hp_study_snapshot',[false])))
  assert.deepEqual(JSON.parse(recaptured[2]['password:'+user][1]),marker)

  // A subsequent deletion fences off every row even if the study artifact
  // predates it. Registering again gets a separate generation.
  await ok(source,'hp_delete_account',[grant])
  const erased = await run(refresh)
  assert.equal(erased.snapshot,all.snapshot)
  const postDeletion = await create()
  await run([...restoreLatest,postDeletion])
  assert.deepEqual(await read('deleted:'+user,postDeletion),[1,{}])
  for (const type of ['password','assessment','profile','sync'])
    assert.equal(await read(type+':'+user,postDeletion),null)
  const replacement = digest('hall-pass/account:'+user+':1')
  await write('password:'+replacement,{...credential,credentialId:nonce().slice(0,48)})
  await run(refresh)
  const after = verifiedCheckpoint(source,exportDir,journalDir,receipts,key)
  assert.deepEqual(JSON.parse(after.rows['password:'+replacement][1]),marker)
  assert(!after.rows['password:'+user] && !after.rows['profile:'+replacement])

  await write('sync:'+learner,{...state, cursor:-1},3)
  await run(['capture',source,archive+'.corrupt'],{fail:/Invalid study record/})
})
