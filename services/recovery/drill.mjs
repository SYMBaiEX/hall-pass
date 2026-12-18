import assert from 'node:assert/strict'
import {join} from 'node:path'
import {incidentCheckpoint, verifiedCheckpoint} from '../../scripts/backup.mjs'
import {privatePath} from './archive.mjs'
import {root, run} from './worker.mjs'

// Both drills read the same authenticated rows. A delayed drill must never
// report current coverage or change the writer's monitoring status.
export async function drillCopy(dir, args = process.argv.slice(2)) {
  const delayed = args.length === 2 && args[0] === '--salvage'
  assert(!args.length || delayed)
  const expected = args[1]
  const receipt = delayed
    ? await run('salvage',dir,root,undefined,undefined,expected)
    : await run('fetch',dir)
  const {source} = JSON.parse(privatePath(join(root,'config.json')))
  const key = privatePath(join(root,'data.key'))
  const paths = ['study','journal','pins'].map(n=>join(dir,n))
  const pair = delayed
    ? incidentCheckpoint(source,...paths,key,expected)
    : verifiedCheckpoint(source,...paths,key)
  async function confirm() {
    if (delayed) return {coverage:'unconfirmed'}
    assert.equal((await run('verify')).checkpoint,receipt.checkpoint,'Recovery point changed')
    return {}
  }
  return {...pair,source,confirm}
}
