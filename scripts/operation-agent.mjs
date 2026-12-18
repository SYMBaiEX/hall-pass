// Per-user macOS jobs. Keep the runtime independent of a checkout or interactive PATH.
import { execFileSync } from 'node:child_process'
import { accessSync, constants, mkdirSync, readFileSync, realpathSync, renameSync, rmSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { dirname, join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { monitorRoot, monitorStatus, readDelivery } from './operation-monitor.mjs'

export const jobs = [
  { label:'org.hallpass.monitor', mode:'--notify', interval:240 },
  { label:'org.hallpass.watchdog', mode:'--watchdog', interval:60 },
]

function executableDirectory(name) {
  for (const dir of process.env.PATH.split(':')) {
    if (!dir.startsWith('/')) continue
    try {
      accessSync(join(dir, name), constants.X_OK)
      return realpathSync(dir)
    } catch {}
  }
  if (name === 'vercel') throw Error('Install the Vercel CLI before installing the monitor')
}

export function jobSpec(job, root, paths) {
  const node = realpathSync(process.execPath)
  return {
    Label: job.label,
    ProgramArguments: [node, join(root,'operation-monitor.mjs'), job.mode],
    WorkingDirectory: root,
    EnvironmentVariables: {PATH:[...new Set([dirname(node),...paths,'/usr/bin','/bin','/usr/sbin','/sbin'])].join(':')},
    RunAtLoad: job.mode === '--notify',
    StartInterval: job.interval,
    Umask: 0o077,
  }
}

function writePrivate(path, bytes) {
  const tmp = path + '.' + process.pid
  writeFileSync(tmp, bytes, {flag:'wx', mode:0o600})
  renameSync(tmp, path)
}

function launch(...args) {
  execFileSync('/bin/launchctl', args, {stdio:'pipe',timeout:15000})
}

export function manage(command, root, directory, control = launch) {
  const domain = 'gui/' + process.getuid()
  const files = jobs.map(job => join(directory, job.label + '.plist'))
  function loaded(job) {
    try {
      control('print', domain + '/' + job.label)
      return true
    } catch (error) {
      if (error.status === 113 || error.status === 3) return false
      throw error
    }
  }
  if (command === 'status') {
    const registered = jobs.filter(loaded).map(job => job.label)
    const status = monitorStatus(root)
    return {registered, ...status, healthy:status.healthy && registered.length === jobs.length}
  }
  if (!['plan','install','uninstall'].includes(command)) throw Error('Expected plan, install, status or uninstall')
  const plists = []
  if (command !== 'uninstall') {
    readDelivery(root)
    const paths = ['vercel','gh'].map(executableDirectory).filter(Boolean)
    for (const job of jobs) {
      const input = JSON.stringify(jobSpec(job, root, paths))
      plists.push(execFileSync('/usr/bin/plutil', ['-convert','xml1','-o','-','-'], {input}))
    }
    if (command === 'plan') return {jobs,files}
    mkdirSync(root, {recursive:true, mode:0o700})
    mkdirSync(directory, {recursive:true, mode:0o700})
  }

  for (const job of jobs) {
    const target = domain + '/' + job.label
    if (loaded(job)) control('bootout', target)
  }
  if (command === 'uninstall') {
    for (const file of files) rmSync(file, {force:true})
    return {uninstalled:true}
  }
  for (const script of ['operation-monitor.mjs','operation-report.mjs']) {
    writePrivate(join(root, script), readFileSync(new URL(script, import.meta.url)))
  }
  for (const [i, file] of files.entries()) {
    writePrivate(file, plists[i])
    control('bootstrap', domain, file)
  }
  return {installed:jobs.map(job => job.label)}
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const result = manage(process.argv[2], monitorRoot, join(homedir(), 'Library', 'LaunchAgents'))
  console.log(JSON.stringify(result))
  if (result.registered && (result.registered.length !== jobs.length || !result.healthy)) process.exitCode = 1
}
