import assert from 'node:assert/strict'
import {createCipheriv, createHash, randomBytes} from 'node:crypto'
import {existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {test} from 'node:test'
import {prepare} from './agent.mjs'
import {privatePath} from './archive.mjs'
import {run} from './worker.mjs'
import {incidentCheckpoint, verifiedCheckpoint} from '../../scripts/backup.mjs'

const source = 'a'.repeat(64)
const actor = 'b'.repeat(64)
const name = day => '2026-01-0'+day+'T00-00-00.000Z-'+'c'.repeat(24)
const digest = bytes => createHash('sha256').update(bytes).digest('hex')

// A read-only second host. There is no publisher CLI, write API or live database.
function fixture(t, age = 3600000) {
  const base = mkdtempSync(join(tmpdir(),'hp-delayed-'))
  t.after(()=>{
    try { assert.equal(readFileSync(status,'utf8'),'{"verified":false}') }
    finally { rmSync(base,{recursive:true,force:true}) }
  })
  prepare(base)
  const dest = join(base,'copy')
  const receiptMirror = join(base,'mirror')
  mkdirSync(receiptMirror,{mode:0o700})
  const configuration = bucket => ({bucket,accessKeyId:bucket})
  writeFileSync(join(base,'config.json'),JSON.stringify({source,receiptMirror,
    study:configuration('study'),journal:configuration('journal')}),{mode:0o600})
  const status = join(base,'backup-status.json')
  writeFileSync(status,'{"verified":false}',{mode:0o600})
  const key = privatePath(join(base,'data.key'))
  function seal(kind, at, rows) {
    const nonce = randomBytes(12)
    const cipher = createCipheriv('aes-256-gcm',key,nonce)
    cipher.setAAD(Buffer.from('hall-pass/study/v1/'+kind+'/'+source))
    return Buffer.concat([nonce,cipher.update(JSON.stringify([source,at,rows,2])),
      cipher.final(),cipher.getAuthTag()])
  }
  const journalAt = (Date.now()-age)*1000
  const snapshotAt = journalAt-60000000
  const owner = JSON.stringify({recoveryRequired:true,verifiedAt:1000})
  const snapshot = seal('capture',snapshotAt,{['password:'+actor]:[1,owner]})
  const delta = seal('journal',journalAt,{['deleted:'+actor]:[1,'{}']})
  const pin = {source,schema:2,snapshot:name(1),checkpoint:name(2),snapshotAt,journalAt,
    snapshotReceipt:digest(snapshot),journalReceipt:digest(delta)}
  const receipts = [join(base,'pins'),receiptMirror].map(dir=>join(dir,pin.checkpoint+'.json'))
  function save() {
    for (const path of receipts) writeFileSync(path,JSON.stringify(pin),{mode:0o600})
  }
  save()
  const heads = {study:pin.snapshot,journal:pin.checkpoint}
  const connect = ({bucket}) => ({
    bucket,
    newest: async () => heads[bucket],
    read: async path => {
      const study = bucket === 'study'
      assert.equal(path,'hall-pass/'+source+'/'+(study ? pin.snapshot : pin.checkpoint)+'.'+bucket)
      return study ? snapshot : delta
    },
    close: () => {},
  })
  const check = (mode,expected) => run(mode,mode==='verify'?undefined:dest,base,base,connect,expected)
  const salvage = () => check('salvage',pin.checkpoint)
  return {check,salvage,heads,pin,receipts,save,dest,snapshot,delta,key}
}

test('explicit salvage verifies an aged encrypted pair and newer deletion without clearing alarms',async t=>{
  const {check,salvage,pin,dest,snapshot,delta,key} = fixture(t)
  for (const mode of ['verify','fetch'])
    await assert.rejects(check(mode),error=>error.stderr.trim()==='Stale checkpoint')
  await assert.rejects(check('salvage'))
  await assert.rejects(check('salvage',pin.snapshot),/does not match/)
  assert(!existsSync(dest))
  assert.deepEqual(await salvage(),{integrityVerified:true,coverage:'unconfirmed',
    snapshotAt:pin.snapshotAt,journalAt:pin.journalAt})
  assert(privatePath(join(dest,'study',pin.snapshot+'.study')).equals(snapshot))
  assert(privatePath(join(dest,'journal',pin.checkpoint+'.journal')).equals(delta))
  const paths = ['study','journal','pins'].map(dir=>join(dest,dir))
  assert.throws(()=>verifiedCheckpoint(source,...paths,key), /Stale checkpoint/)
  assert.throws(()=>incidentCheckpoint(source,...paths,key,pin.snapshot), /does not match/)
  const copy = incidentCheckpoint(source,...paths,key,pin.checkpoint)
  assert.equal(copy.coverage,'unconfirmed')
  assert.deepEqual(Object.keys(copy.rows),['deleted:'+actor])
  assert.deepEqual(JSON.parse(privatePath(join(dest,'pins',pin.checkpoint+'.json'))),pin)
  await assert.rejects(salvage(),{code:'EEXIST'})
})

test('salvage refuses inconsistent heads, downgraded receipts and mismatched authenticated times',async t=>{
  const {salvage,heads,pin,receipts,save,dest,snapshot} = fixture(t)
  writeFileSync(receipts[1],'{}')
  await assert.rejects(salvage(),/disagree/)
  save()
  for (const bucket of ['study','journal']) {
    const old = heads[bucket]
    heads[bucket] = name(3)
    await assert.rejects(salvage(),/unpinned/)
    heads[bucket] = old
  }
  pin.schema = 1
  save()
  await assert.rejects(salvage(),/coverage/)
  pin.schema = 2
  pin.snapshotAt++
  save()
  await assert.rejects(salvage(),/timestamps differ/)
  pin.snapshotAt--
  snapshot[12] ^= 1
  pin.snapshotReceipt = digest(snapshot)
  save()
  await assert.rejects(salvage(),error=>error.stderr.includes('Recovery failed'))
  assert(!existsSync(dest))
})

test('salvage rejects even authenticated records from the future',async t=>{
  const {salvage,dest} = fixture(t,-600000)
  await assert.rejects(salvage(),/Future checkpoint/)
  assert(!existsSync(dest))
})

test('a new offsite journal during verification blocks delayed recovery',async t=>{
  const {salvage,heads,pin,dest} = fixture(t)
  let reads = 0
  Object.defineProperty(heads,'journal',{get:()=>reads++ ? name(3) : pin.checkpoint})
  await assert.rejects(salvage(),/inventory changed/)
  assert(!existsSync(dest))
})
