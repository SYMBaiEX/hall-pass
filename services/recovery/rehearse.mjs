// Rehearse the latest independently pinned archive. This command never accepts a destination.
import assert from 'node:assert/strict'
import {execFileSync, spawn} from 'node:child_process'
import {generateKeyPairSync, randomInt, randomUUID} from 'node:crypto'
import {once} from 'node:events'
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {setTimeout as sleep} from 'node:timers/promises'
import {fileURLToPath} from 'node:url'
import {verifiedCheckpoint} from '../../scripts/backup.mjs'
import {privatePath} from './archive.mjs'
import {root,run} from './worker.mjs'

process.umask(0o077)
const repo = fileURLToPath(new URL('../../',import.meta.url))
const binary = join(repo,'.build/cloud/bin/spacetimedb-standalone')
const wasm = join(repo,'services/spacetime/target/wasm32-unknown-unknown/release/hall_pass_spacetime.wasm')
const temp = mkdtempSync(join(tmpdir(),'hp-drill-'))
const port = randomInt(20000,49000)
const host = 'http://127.0.0.1:'+port+'/v1'
const start = performance.now()
let stage = 'fetch', server
// Interruptions must not leave the isolated copy running after the CLI exits.
for (const signal of ['SIGINT','SIGHUP','SIGTERM']) {
  process.once(signal,() => {
    if (server?.pid && server.exitCode === null && !server.signalCode) server.kill('SIGKILL')
    rmSync(temp,{recursive:true,force:true})
    process.exit(1)
  })
}
try {
  assert.equal(process.argv.length,2)
  const dir = join(temp,'copy')
  await run('fetch',dir)
  const {source} = JSON.parse(privatePath(join(root,'config.json')))
  const key = privatePath(join(root,'data.key'))
  const {rows,snapshot,journal} = verifiedCheckpoint(source,...['study','journal','pins'].map(n=>join(dir,n)),key)
  stage = 'start isolated database'
  const {privateKey,publicKey} = generateKeyPairSync('ec',{namedCurve:'prime256v1'})
  const priv = join(temp,'priv.pem'), pub = join(temp,'pub.pem')
  writeFileSync(priv,privateKey.export({format:'pem',type:'pkcs8'}),{flag:'wx'})
  writeFileSync(pub,publicKey.export({format:'pem',type:'spki'}),{flag:'wx'})
  server = spawn(binary,['start','--in-memory','--non-interactive','--listen-addr','127.0.0.1:'+port,
    '--data-dir',join(temp,'data'),'--jwt-priv-key-path',priv,'--jwt-pub-key-path',pub],
    {stdio:'ignore',cwd:temp,env:{HOME:temp,PATH:'/usr/bin:/bin'}})
  await once(server,'spawn')
  function owned() {
    assert(server.exitCode === null && !server.signalCode)
    const listener = execFileSync('/usr/sbin/lsof',['-nP','-a','-p',String(server.pid),'-iTCP:'+port,'-sTCP:LISTEN','-Fn'],{stdio:'pipe',encoding:'utf8',timeout:2500})
    assert(listener.split('\n').includes('n127.0.0.1:'+port))
  }
  for (let i=0;i<50;i++) {
    if (server.exitCode !== null) throw Error()
    try { owned(); break } catch { await sleep(100) }
  }
  async function request(path,options) {
    owned()
    const res = await fetch(host+path,{redirect:'error',signal:AbortSignal.timeout(30000),...options})
    assert(res.ok)
    return res
  }
  stage = 'create disposable destination'
  const {token} = await (await request('/identity',{method:'POST',headers:{accept:'application/json'}})).json()
  assert(token)
  const headers = {authorization:'Bearer '+token}
  const result = await request('/database/hall-pass-test-drill-'+randomUUID(),{
    method:'PUT',headers:{...headers,'content-type':'application/wasm'},body:readFileSync(wasm)})
  const {Success:{database_identity:id,op}} = await result.json()
  assert(op==='created' && /^[a-f0-9]{64}$/.test(id) && id!==source)
  const call = (method,args) => request('/database/'+id+'/call/'+method+'?confirmed=true',{
    method:'POST',headers:{...headers,'content-type':'application/json'},body:JSON.stringify(args)})
  stage = 'import'
  await call('hp_restore_study',[source,id,JSON.stringify(rows),JSON.stringify(journal.rows)])
  stage = 'verify readback'
  for (const summary of [true,false]) {
    const result = await call('hp_study_snapshot',[summary])
    const [database,,actual] = JSON.parse(await result.json())
    assert.equal(database,id)
    assert.deepEqual(actual,summary?journal.rows:{...rows})
  }
  console.log(JSON.stringify({verified:true,rows:Object.keys(rows).length,
    snapshotAt:new Date(snapshot.at/1000).toISOString(),journalAt:new Date(journal.at/1000).toISOString(),
    elapsedMs:Math.round(performance.now()-start)}))
} catch {
  console.error('Rehearsal stopped at '+stage+'. No live writes were attempted.')
  process.exitCode = 1
} finally {
  if (server?.pid && server.exitCode === null && !server.signalCode) {
    const done = once(server,'exit')
    server.kill('SIGTERM')
    const timer = setTimeout(()=>server.kill('SIGKILL'),3000)
    try { await done } finally { clearTimeout(timer) }
  }
  rmSync(temp,{recursive:true,force:true})
}
