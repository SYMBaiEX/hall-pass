import {test} from 'node:test'
import assert from 'node:assert/strict'
import {createServer} from 'node:http'
import {once} from 'node:events'
import {join} from 'node:path'
import {tmpdir} from 'node:os'
import {mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from 'node:fs'
import {S3Client} from '@aws-sdk/client-s3'
import {verifiedCheckpoint} from '../../scripts/backup.mjs'
import {objectStore,privatePath} from './archive.mjs'
import {prepare,spec,stage} from './agent.mjs'
import {report,run} from './worker.mjs'
import {backupStatus} from '../../scripts/operation-monitor.mjs'
import {execFileSync} from 'node:child_process'

test('a failed backup reports only recognized schema labels and clears them on success', t => {
  const dir = mkdtempSync(join(tmpdir(),'hp-status-'))
  t.after(()=>rmSync(dir,{force:true,recursive:true}))
  for (const kind of ['profile','sync']) {
    report(dir,false,{stderr:'Invalid study record ('+kind+')\n'})
    assert.equal(backupStatus(dir).failedCheck,kind+'-schema')
    assert.equal(backupStatus(dir).healthy,false)
  }
  report(dir,false,{stderr:'Invalid study record (profile)\nsensitive data'})
  assert.equal(backupStatus(dir).failedCheck,undefined)
  assert(!privatePath(join(dir,'backup-status.json')).includes('sensitive'))
  report(dir,true)
  assert.equal(backupStatus(dir).failedCheck,undefined)
  assert.equal(backupStatus(dir).healthy,true)
})

// Use the SDK's real XML parser and HTTP transfer against two local services.
async function local(t,bucket,days) {
  const objects = new Map()
  const service = createServer(async (req,res) => {
    const {pathname,searchParams} = new URL(req.url,'http://localhost')
    const key = pathname.slice(bucket.length+2)
    if (searchParams.has('lifecycle')) {
      res.end('<LifecycleConfiguration><Rule><Filter><Prefix/></Filter><Status>Enabled</Status><Expiration><Days>'+days+'</Days></Expiration></Rule></LifecycleConfiguration>')
    } else if (searchParams.has('list-type')) {
      const keys = [...objects.keys()].sort()
      const start = Number(searchParams.get('continuation-token') || 0)
      const next = start+1 < keys.length
      res.end('<ListBucketResult><IsTruncated>'+next+'</IsTruncated>'+
        (next?'<NextContinuationToken>'+(start+1)+'</NextContinuationToken>':'')+
        (keys[start]?'<Contents><Key>'+keys[start]+'</Key></Contents>':'')+'</ListBucketResult>')
    } else if (req.method === 'PUT' && req.headers['if-none-match'] === '*' && !objects.has(key)) {
      const chunks = []
      for await (const chunk of req) chunks.push(chunk)
      objects.set(key,Buffer.concat(chunks))
      res.end()
    } else if (req.method === 'GET' && objects.has(key)) {
      res.writeHead(200,{'Content-Length':objects.get(key).length})
      res.end(objects.get(key))
    } else {
      res.writeHead(404)
      res.end('<Error><Code>NoSuchKey</Code></Error>')
    }
  })
  service.listen(0,'127.0.0.1')
  await once(service,'listening')
  t.after(()=>service.close())
  return {objects,config:{bucket,accessKeyId:bucket,endpoint:'http://127.0.0.1:'+service.address().port}}
}

const source = 'c'.repeat(64)
const actor = 'a'.repeat(64)
const publisher = `#!/usr/bin/env node
const {createHash} = require('node:crypto')
const [db,method,summary] = process.argv.slice(-3)
if(db !== '${source}' || method !== 'hp_study_snapshot') process.exit(1)
const v = Number(require('node:fs').readFileSync(__dirname+'/version'))
const value = JSON.stringify(v===2 ? {billing:{customer:'cus_Synthetic2',lock:null}} :
  v===3 ? {billing:{}} : {name:'Synthetic-private-'+v})
const data = summary==='true'?createHash('sha3-256').update(value).digest('hex'):value
const rows = v ? {'profile:${actor}':[v,data]} : {'deleted:${actor}':[1,'{}']}
console.log(JSON.stringify(JSON.stringify([db,Date.now()*1000,rows])))`

test('fresh recovery from separate stores, changed writes, erasure and failed reads',async t=>{
  const base = mkdtempSync(join(tmpdir(),'hp-synthetic-'))
  const status = join(base,'status')
  const receiptMirror = join(base,'mirror')
  const path = process.env.PATH
  t.after(()=>{ process.env.PATH = path; rmSync(base,{force:true,recursive:true}) })
  process.env.PATH = base+':'+path
  mkdirSync(receiptMirror,{mode:0o700})
  prepare(base)
  const key = privatePath(join(base,'data.key'))
  assert.throws(()=>prepare(base))
  const study = await local(t,'study',30)
  const journal = await local(t,'journal',31)
  writeFileSync(join(base,'config.json'),JSON.stringify({source,study:study.config,
    journal:journal.config,receiptMirror}),{mode:0o600})
  writeFileSync(join(base,'spacetime'),publisher,{mode:0o700})
  const version = v => writeFileSync(join(base,'version'),String(v))
  const connect = ({bucket,endpoint}) => objectStore(new S3Client({endpoint,region:'auto',
    maxAttempts:1,forcePathStyle:true,credentials:{accessKeyId:'dummy',secretAccessKey:'dummy'}}),bucket)
  const check = (mode,dest) => run(mode,dest,base,status,connect)
  const healthy = () => backupStatus(status).healthy
  const restore = async dir => {
    const dest = join(base,dir)
    await check('fetch',dest)
    return verifiedCheckpoint(source,...['study','journal','pins'].map(d=>join(dest,d)),key).rows
  }
  version(1)
  await assert.rejects(check('refresh'))
  assert.equal(healthy(),false)
  const mismatch = config => ({...connect(config),retention:async()=>1})
  await assert.rejects(run('initialize',undefined,base,status,mismatch),/retention/)
  assert.equal(study.objects.size,0)
  await check('initialize')
  assert.equal(healthy(),true)
  const timestamp = Date.parse(backupStatus(status).checkedAt)
  assert.equal(backupStatus(status,timestamp - 1).healthy,false)
  assert.equal(backupStatus(status,timestamp + 599999).healthy,true)
  assert.equal(backupStatus(status,timestamp + 600000).healthy,false)
  await assert.rejects(check('initialize'))
  mkdirSync(join(base,'capture.lock'))
  await assert.rejects(check('refresh'),{code:'EEXIST'})
  rmSync(join(base,'capture.lock'),{recursive:true})
  assert.equal((await check('refresh')).reused,true)
  version(3)
  await assert.rejects(check('refresh'))
  assert.equal(backupStatus(status).failedCheck,'profile-schema')
  assert.equal(healthy(),false)
  version(2)
  assert.equal((await check('refresh')).reused,false)
  assert.equal(backupStatus(status).failedCheck,undefined)
  assert.equal(healthy(),true)
  assert.deepEqual((await restore('before'))['profile:'+actor],
    [2,JSON.stringify({billing:{customer:'cus_Synthetic2',lock:null}})])
  version(0)
  const latest = await check('refresh')
  assert.equal(latest.reused,true)
  assert.equal(study.objects.size,2)
  assert.equal(journal.objects.size,4)
  for (const bytes of [...study.objects.values(),...journal.objects.values()]) {
    assert(!bytes.includes('Synthetic-private') && !bytes.includes('cus_Synthetic2') && !bytes.includes(actor))
  }
  assert.deepEqual(Object.keys(await restore('after')),['deleted:'+actor])
  const journalKey = [...journal.objects.keys()].at(-1)
  const bytes = journal.objects.get(journalKey)
  journal.objects.delete(journalKey)
  await assert.rejects(check('verify'))
  journal.objects.set(journalKey,Buffer.alloc(bytes.length))
  await assert.rejects(check('refresh'))
  assert.equal(healthy(),false)
  assert.equal(readdirSync(receiptMirror).length,4)
  journal.objects.set(journalKey,bytes)
  const unpinned = journalKey.replace(/\d{4}-/,'2099-')
  journal.objects.set(unpinned,bytes)
  await assert.rejects(check('verify'),/unpinned/)
  journal.objects.delete(unpinned)
  await check('verify')
  rmSync(join(receiptMirror,latest.checkpoint+'.json'))
  await assert.rejects(check('verify'),/disagree/)
})

test('standalone launch package loads outside the repository with no secrets in arguments',t=>{
  const base = mkdtempSync(join(tmpdir(),'hp-runtime-'))
  t.after(()=>rmSync(base,{force:true,recursive:true}))
  const runtime = stage(base)
  const job = spec(runtime,'/test/bin/spacetime')
  assert.equal(job.StartInterval,300)
  assert.equal(job.ProgramArguments.at(-1),'refresh')
  assert.deepEqual(Object.keys(job.EnvironmentVariables),['PATH'])
  execFileSync(process.execPath,['--input-type=module','-e',"import './services/recovery/worker.mjs'; import './scripts/backup.mjs'"],{cwd:runtime})
})
