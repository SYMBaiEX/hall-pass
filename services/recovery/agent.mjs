import {execFileSync} from 'node:child_process'
import {randomBytes} from 'node:crypto'
import {cpSync, mkdirSync, mkdtempSync, realpathSync, renameSync, rmSync, writeFileSync} from 'node:fs'
import {homedir} from 'node:os'
import {dirname,join} from 'node:path'
import {fileURLToPath,pathToFileURL} from 'node:url'
import {backupStatus,monitorRoot} from '../../scripts/operation-monitor.mjs'
import {privatePath} from './archive.mjs'
import {root,run} from './worker.mjs'

const label = 'org.hallpass.recovery'
const domain = 'gui/' + process.getuid()
const file = join(homedir(),'Library','LaunchAgents',label + '.plist')
const repo = fileURLToPath(new URL('../../',import.meta.url))
const control = (...args) => execFileSync('/bin/launchctl',args,{stdio:'pipe',timeout:15000})

export function prepare(base) {
  mkdirSync(base,{mode:0o700,recursive:true})
  privatePath(base,true)
  mkdirSync(join(base,'pins'),{mode:0o700})
  writeFileSync(join(base,'data.key'),randomBytes(32),{mode:0o600,flag:'wx',flush:true})
}

// A new version is staged independently so a failed copy cannot break an active job.
export function stage(base) {
  const runtime = mkdtempSync(join(base,'runtime-'))
  try {
    for (const path of ['scripts/backup.mjs','website/package.json','website/server/sync.js',
      'services/recovery/node_modules','services/recovery/worker.mjs','services/recovery/archive.mjs']) {
      cpSync(join(repo,path),join(runtime,path),{recursive:true,verbatimSymlinks:true})
    }
    return runtime
  } catch (err) {
    rmSync(runtime,{recursive:true,force:true})
    throw err
  }
}

export function spec(runtime,cli) {
  const node = realpathSync(process.execPath)
  return {Label:label,WorkingDirectory:runtime,RunAtLoad:true,StartInterval:300,Umask:0o077,
    ProgramArguments:[node,join(runtime,'services/recovery/worker.mjs'),'refresh'],
    EnvironmentVariables:{PATH:[dirname(node),dirname(cli),'/usr/bin','/bin'].join(':')}}
}

function active() {
  try { control('print',domain+'/'+label); return true }
  catch (err) { if ([3,113].includes(err.status)) return false; throw err }
}

async function main(cmd) {
  if (cmd === 'prepare') return prepare(root)
  if (cmd === 'status') {
    const registered = active()
    const status = backupStatus(monitorRoot)
    const healthy = registered && status.healthy
    console.log(JSON.stringify({...status,registered,healthy}))
    if (!healthy) process.exitCode = 1
    return
  }
  if (cmd === 'uninstall') {
    if (active()) control('bootout',domain+'/'+label)
    rmSync(file,{force:true})
    return
  }
  if (cmd !== 'install') throw Error()
  await run('verify')
  const cli = execFileSync('/usr/bin/which',['spacetime'],{encoding:'utf8'}).trim()
  const runtime = stage(root)
  const input = JSON.stringify(spec(runtime,cli))
  const xml = execFileSync('/usr/bin/plutil',['-convert','xml1','-o','-','-'],{input})
  mkdirSync(dirname(file),{recursive:true,mode:0o700})
  const temp = file+'.'+process.pid
  writeFileSync(temp,xml,{mode:0o600,flag:'wx'})
  if (active()) control('bootout',domain+'/'+label)
  renameSync(temp,file)
  control('bootstrap',domain,file)
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.umask(0o077)
  try { await main(process.argv[2]) }
  catch {
    console.error('Recovery job setup failed. Check the initial checkpoint, CLI and launch agent.')
    process.exitCode = 1
  }
}
