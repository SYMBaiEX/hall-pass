// Only sealed objects go to storage. Publish the two matching receipts last.
import {S3Client, PutObjectCommand, GetObjectCommand, ListObjectsV2Command,
  GetBucketLifecycleConfigurationCommand} from '@aws-sdk/client-s3'
import {createHash} from 'node:crypto'
import {execFileSync} from 'node:child_process'
import {closeSync, constants, fstatSync, mkdirSync, mkdtempSync, openSync,
  readFileSync, readdirSync, realpathSync, rmSync, writeFileSync} from 'node:fs'
import {isAbsolute, join} from 'node:path'
import {fileURLToPath} from 'node:url'
import {tmpdir} from 'node:os'
import assert from 'node:assert/strict'

const id = /^\d{4}-\d\d-\d\dT\d\d-\d\d-\d\d\.\d{3}Z-[a-f0-9]{24}$/
const limit = 8 * 1024 * 1024 + 28
const tool = fileURLToPath(new URL('../../scripts/backup.mjs', import.meta.url))
const digest = bytes => createHash('sha256').update(bytes).digest('hex')

export function privatePath(path, dir = false) {
  const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK)
  try {
    const stat = fstatSync(fd)
    assert(stat.uid === process.getuid() && !(stat.mode & 0o077))
    assert(dir ? stat.isDirectory() : stat.isFile() && stat.size <= 16384)
    return dir ? realpathSync(path) : readFileSync(fd)
  } finally { closeSync(fd) }
}

export function storage({endpoint, bucket, region, accessKeyId, secretAccessKey}) {
  assert(/^https:\/\/[a-z0-9-]+\.storageapi\.dev$/.test(endpoint))
  assert(/^[a-z0-9-]{3,63}$/.test(bucket) && accessKeyId && secretAccessKey && region)
  const client = new S3Client({
    credentials:{accessKeyId, secretAccessKey}, region, endpoint, maxAttempts:2,
    requestChecksumCalculation:'WHEN_REQUIRED', responseChecksumValidation:'WHEN_REQUIRED',
  })
  return objectStore(client, bucket)
}

export function objectStore(client, bucket) {
  const send = (Command, args) => client.send(new Command({Bucket:bucket, ...args}),
    {abortSignal:AbortSignal.timeout(30000)})
  return {
    bucket,
    async read(Key) {
      const {Body,ContentLength} = await send(GetObjectCommand,{Key})
      try {
        assert(ContentLength > 28 && ContentLength <= limit)
        const bytes = Buffer.from(await Body.transformToByteArray())
        assert.equal(bytes.length,ContentLength)
        return bytes
      } finally { Body.destroy?.() }
    },
    async put(Key, Body) {
      await send(PutObjectCommand,{Key,Body,IfNoneMatch:'*',ContentType:'application/octet-stream'})
    },
    async newest(Prefix, suffix) {
      let token, last
      const seen = new Set()
      do {
        const page = await send(ListObjectsV2Command,{Prefix,ContinuationToken:token})
        for (const {Key} of page.Contents || []) {
          const name = Key.slice(Prefix.length, -suffix.length)
          assert(Key.endsWith(suffix) && id.test(name))
          if (!last || name > last) last = name
        }
        token = page.NextContinuationToken
        assert(!page.IsTruncated || token)
        if (token) {
          assert(!seen.has(token),'Storage listing did not advance')
          seen.add(token)
        }
      } while (token)
      return last
    },
    async retention() {
      const {Rules} = await send(GetBucketLifecycleConfigurationCommand,{})
      assert.equal(Rules.length,1)
      const rule = Rules[0]
      assert(rule.Status === 'Enabled' && !rule.Prefix && (!rule.Filter ||
        Object.keys(rule.Filter).every(key => key === 'Prefix' && !rule.Filter[key])))
      return rule.Expiration?.Days
    },
    close: () => client.destroy(),
  }
}

function receipt(root) {
  const entries = readdirSync(root)
  assert(!entries.some(name => name.endsWith('.icloud')), 'Receipt unavailable locally')
  const files = entries.filter(f=>f.endsWith('.json'))
  for (const file of files) assert(id.test(file.slice(0,-5)))
  const file = files.sort().at(-1)
  if (file) return {file,bytes:privatePath(join(root,file))}
}

function parsePin(bytes, source, file) {
  const pin = JSON.parse(bytes)
  assert(id.test(pin.checkpoint) && id.test(pin.snapshot) && pin.source === source)
  assert(pin.snapshot <= pin.checkpoint && file === pin.checkpoint + '.json')
  return pin
}

function save(file, bytes) {
  writeFileSync(file,bytes,{flag:'wx',mode:0o600,flush:true})
}

function invoke(mode, source, directories, keyFile) {
  const fd = openSync(keyFile, constants.O_RDONLY | constants.O_NOFOLLOW)
  try {
    const flags = mode === 'verify-latest' || mode === 'verify' ? [] : ['--publisher-cli']
    return JSON.parse(execFileSync(process.execPath, [tool,...flags,mode,source,...directories],
      {stdio:['ignore','pipe','pipe',fd],encoding:'utf8',timeout:145000,env:flags.length ? process.env : {}}))
  } finally { closeSync(fd) }
}

// Only explicit salvage may waive the age check. Verify the complete pair
// offline and bind its authenticated timestamps to both independent receipts.
function verifyDelayed(pin, paths, keyFile) {
  assert(pin.schema === 2,'Expected account coverage')
  const verified = invoke('verify',pin.source,[
    join(paths[0],pin.snapshot+'.study'),
    join(paths[1],pin.checkpoint+'.journal'),
    pin.journalReceipt,
  ],keyFile)
  assert(verified.snapshotAt === pin.snapshotAt && verified.journalAt === pin.journalAt,
    'Receipt timestamps differ')
  assert(verified.journalAt <= Date.now()*1000,'Future checkpoint')
}

// An incomplete upload blocks restore. A new, verified write may supersede it
// using the current publisher's deletion generations and the last trusted pin.
export async function archive({source,study,journal,receipts,keyFile,expectedCheckpoint}, mode, destination,
  capture = invoke) {
  assert(/^[a-f0-9]{64}$/.test(source))
  assert(['initialize','refresh','verify','fetch','salvage'].includes(mode))
  const salvage = mode === 'salvage'
  assert(salvage ? isAbsolute(destination) && id.test(expectedCheckpoint) : expectedCheckpoint === undefined)
  assert(study.bucket !== journal.bucket && receipts.length === 2)
  assert(new Set(receipts.map(p => privatePath(p,true))).size === 2)
  assert(privatePath(keyFile).length === 32)
  if (mode === 'initialize' || mode === 'refresh') {
    const days = await Promise.all([study.retention(),journal.retention()])
    assert.deepEqual(days,[30,31],'Unexpected retention rules')
  }
  const prefix = 'hall-pass/' + source + '/'
  const [a,b] = receipts.map(receipt)
  assert(a?.file === b?.file && (!a || a.bytes.equals(b.bytes)), 'Independent receipts disagree')
  const newest = () => Promise.all([
    study.newest(prefix,'.study'),journal.newest(prefix,'.journal'),
  ])
  const [lastStudy,lastJournal] = await newest()
  if (mode === 'initialize') assert(!a && !lastStudy && !lastJournal,'Store is not empty')
  else assert(a,'Missing prior receipt')
  const old = a && parsePin(a.bytes, source, a.file)
  if (salvage) assert(old.checkpoint === expectedCheckpoint,'Independent checkpoint does not match')
  const temp = mkdtempSync(join(tmpdir(),'hp-recovery-'))
  const dirs = root => ['study','journal','pins'].map(name => {
    const path = join(root,name)
    mkdirSync(path,{mode:0o700})
    return path
  })
  async function download(pin, bytes, paths) {
    const [snapshot, delta] = await Promise.all([
      study.read(prefix + pin.snapshot + '.study'),
      journal.read(prefix + pin.checkpoint + '.journal'),
    ])
    assert(digest(snapshot) === pin.snapshotReceipt && digest(delta) === pin.journalReceipt,
      'Offsite readback failed')
    save(join(paths[0],pin.snapshot+'.study'),snapshot)
    save(join(paths[1],pin.checkpoint+'.journal'),delta)
    save(join(paths[2],pin.checkpoint+'.json'),bytes)
  }
  try {
    const draft = dirs(temp)
    if (old) await download(old, a.bytes, draft)
    if (mode === 'fetch' || mode === 'verify' || salvage) {
      assert(lastStudy === old.snapshot && lastJournal === old.checkpoint,'Newer unpinned upload')
      if (salvage) {
        verifyDelayed(old,draft,keyFile)
        // A surviving writer on another host could still be running.
        const [snapshot,checkpoint] = await newest()
        assert(snapshot === old.snapshot && checkpoint === old.checkpoint,'Offsite inventory changed')
        for (const dir of receipts) {
          const current = receipt(dir)
          assert(current?.file === a.file && current.bytes.equals(a.bytes),'Independent receipt changed')
        }
      } else invoke('verify-latest',source,draft,keyFile)
      if (mode === 'fetch' || salvage) {
        mkdirSync(destination,{mode:0o700})
        const out = dirs(destination)
        for (const [i,path] of draft.entries()) {
          const [name] = readdirSync(path)
          save(join(out[i],name),readFileSync(join(path,name)))
        }
      }
      if (salvage) return {integrityVerified:true,coverage:'unconfirmed',
        snapshotAt:old.snapshotAt,journalAt:old.journalAt}
      return {verified:true, checkpoint:old.checkpoint}
    }
    const result = capture(old ? 'refresh' : 'checkpoint', source,draft,keyFile)
    assert(id.test(result.checkpoint))
    const name = result.checkpoint + '.json'
    const pinBytes = privatePath(join(draft[2],name))
    const pin = parsePin(pinBytes, source, name)
    assert(!lastJournal || pin.checkpoint > lastJournal)
    assert(!lastStudy || pin.snapshot >= lastStudy,'Newer unpinned study file')
    if (pin.snapshot !== old?.snapshot) {
      assert(pin.snapshot === pin.checkpoint)
      const file = pin.snapshot + '.study'
      await study.put(prefix + file,readFileSync(join(draft[0],file)))
    }
    const file = pin.checkpoint + '.journal'
    await journal.put(prefix + file,readFileSync(join(draft[1],file)))
    const clean = join(temp,'readback')
    mkdirSync(clean,{mode:0o700})
    const copy = dirs(clean)
    await download(pin,pinBytes,copy)
    invoke('verify-latest',source,copy,keyFile)
    for (const root of receipts) {
      const path = join(root,name)
      save(path,pinBytes)
      assert(privatePath(path).equals(pinBytes),'Receipt readback failed')
    }
    return {verified:true, checkpoint:pin.checkpoint, reused:pin.snapshot !== pin.checkpoint}
  } finally { rmSync(temp,{recursive:true,force:true}) }
}
