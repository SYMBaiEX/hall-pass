import {test} from 'node:test'
import assert from 'node:assert/strict'
import {createServer} from 'node:http'
import {createCipheriv, createHash, randomBytes} from 'node:crypto'
import {once} from 'node:events'
import {join} from 'node:path'
import {tmpdir} from 'node:os'
import {fileURLToPath} from 'node:url'
import {closeSync,mkdirSync,mkdtempSync,openSync,readdirSync,rmSync,writeFileSync} from 'node:fs'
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
  for (const kind of ['profile','sync','password','assessment']) {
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
if(v === 5) rows['password:${actor}'] = [1,summary==='true'?'c'.repeat(64):'{"hash":"sensitive"}']
const envelope = [db,Date.now()*1000,rows]
if(v !== 4) envelope.push(2)
console.log(JSON.stringify(JSON.stringify(envelope)))`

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
  // A rolled-back source or a leaked verifier must not produce a new pin.
  version(4)
  await assert.rejects(check('refresh'))
  assert.equal(backupStatus(status).failedCheck,'coverage')
  version(5)
  await assert.rejects(check('refresh'))
  assert.equal(backupStatus(status).failedCheck,'password-schema')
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

test('a study-only receipt must be upgraded by fresh capture even if no accounts exist', t => {
  const dir = mkdtempSync(join(tmpdir(),'hp-upgrade-'))
  t.after(()=>rmSync(dir,{recursive:true,force:true}))
  const [study,journal,pins] = ['study','journal','pins'].map(name=>{
    const path = join(dir,name)
    mkdirSync(path,{mode:0o700})
    return path
  })
  const checkpoint = new Date(Date.now()-10000).toISOString().replaceAll(':','-')+'-'+'0'.repeat(24)
  const key = randomBytes(32)
  const save = (path,data) => writeFileSync(path,data,{mode:0o600})
  const at = (Date.now()-9000)*1000
  const raw = JSON.stringify({name:'Synthetic-private-1'})
  function legacy(kind,path,value,time) {
    const nonce = randomBytes(12)
    const cipher = createCipheriv('aes-256-gcm',key,nonce)
    cipher.setAAD(Buffer.from('hall-pass/study/v1/'+kind+'/'+source))
    const text = JSON.stringify([source,time,{['profile:'+actor]:[1,value]}])
    const bytes = Buffer.concat([nonce,cipher.update(text),cipher.final(),cipher.getAuthTag()])
    save(path,bytes)
    return createHash('sha256').update(bytes).digest('hex')
  }
  const pin = {source,checkpoint,snapshot:checkpoint,snapshotAt:at,journalAt:at+100,
    snapshotReceipt:legacy('capture',join(study,checkpoint+'.study'),raw,at),
    journalReceipt:legacy('journal',join(journal,checkpoint+'.journal'),createHash('sha3-256').update(raw).digest('hex'),at+100)}
  save(join(pins,checkpoint+'.json'),JSON.stringify(pin))
  const open = () => verifiedCheckpoint(source,study,journal,pins,key)
  assert.throws(open,/account-aware/)
  save(join(dir,'data.key'),key)
  save(join(dir,'version'),'1')
  writeFileSync(join(dir,'spacetime'),publisher,{mode:0o700})
  const fd = openSync(join(dir,'data.key'),'r')
  try {
    const output = execFileSync(process.execPath,[fileURLToPath(new URL('../../scripts/backup.mjs',import.meta.url)),
      '--publisher-cli','refresh',source,study,journal,pins],
      {env:{PATH:dir+':'+process.env.PATH},stdio:['ignore','pipe','pipe',fd]})
    assert.notEqual(JSON.parse(output).snapshot,checkpoint)
    assert.equal(open().snapshot.schema,2)
    assert.equal(open().journal.schema,2)
    assert.deepEqual(open().rows['profile:'+actor],[1,raw])
  } finally { closeSync(fd) }
})
