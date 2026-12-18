import assert from 'node:assert/strict'
import {mkdirSync, renameSync, rmdirSync, writeFileSync} from 'node:fs'
import {homedir} from 'node:os'
import {isAbsolute, join} from 'node:path'
import {pathToFileURL} from 'node:url'
import {archive, privatePath, storage} from './archive.mjs'

const support = join(homedir(),'Library','Application Support')
export const root = join(support,'Hall Pass Recovery')
const monitor = join(support,'Hall Pass Operations')

// Only persist fixed labels. Child errors can contain paths and private rows.
function failedCheck(error) {
  switch (String(error?.stderr ?? '').trim()) {
    case 'Invalid study record (profile)': return 'profile-schema'
    case 'Invalid study record (sync)': return 'sync-schema'
    case 'Invalid study record (assessment)': return 'assessment-schema'
    case 'Invalid study record (password)': return 'password-schema'
    case 'Require an account-aware recovery module and checkpoint': return 'coverage'
  }
}

export function report(dir, verified, error) {
  mkdirSync(dir,{recursive:true,mode:0o700})
  privatePath(dir,true)
  const path = join(dir,'backup-status.json')
  const temp = path + '.' + process.pid
  writeFileSync(temp,JSON.stringify({verified,checkedAt:new Date().toISOString(), failedCheck:failedCheck(error)}),
    {mode:0o600,flag:'wx',flush:true})
  renameSync(temp,path)
}

export async function run(mode, dest, base = root, status = monitor, connect = storage, expectedCheckpoint) {
  const scheduled = mode === 'refresh' || mode === 'initialize'
  const lock = join(base,'capture.lock')
  let study, journal, failure, locked = false, verified = false
  try {
    assert(mode === 'fetch' || mode === 'salvage' ? dest && isAbsolute(dest) : dest === undefined)
    privatePath(base,true)
    // Refuse a concurrent run or an interrupted writer until inspected.
    mkdirSync(lock,{mode:0o700})
    locked = true
    const config = JSON.parse(privatePath(join(base,'config.json')))
    assert(isAbsolute(config.receiptMirror))
    assert(config.study.accessKeyId !== config.journal.accessKeyId)
    study = connect(config.study)
    journal = connect(config.journal)
    const receipts = [join(base,'pins'),config.receiptMirror]
    const result = await archive({source:config.source,study,journal,receipts,expectedCheckpoint,
      keyFile:join(base,'data.key')},mode,dest)
    verified = result.verified
    return result
  } catch (error) {
    failure = error
    throw error
  } finally {
    study?.close()
    journal?.close()
    if (locked) rmdirSync(lock)
    if (scheduled) report(status,verified,failure)
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.umask(0o077)
  try {
    const [mode,dest,expectedCheckpoint] = process.argv.slice(2)
    assert(mode === 'salvage' ? process.argv.length === 5 : process.argv.length <= 4)
    const result = await run(mode,dest,root,monitor,storage,expectedCheckpoint)
    if (mode === 'salvage') console.error('Coverage unconfirmed. Keep the copy isolated until later writes and deletions are reconciled through the incident cutoff.')
    console.log(JSON.stringify(result))
  } catch {
    console.error('Recovery operation failed. Inspect private configuration, storage, publisher access and checkpoint consistency.')
    process.exitCode = 1
  }
}
