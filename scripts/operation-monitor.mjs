// Mac release monitor. Keep only fixed alert labels and aggregate counts on disk.
import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { operation, report } from './operation-report.mjs'

export function windowReport(lines) {
  const records = lines.trim().split('\n')
  const last = JSON.parse(records.pop())
  if (last?.type !== 'summary' || last.pagination?.hasMore !== false ||
      last.recordsReturned !== records.length || last.excludedIntervals?.length)
    throw Error('Incomplete monitoring window')
  const samples = records.map(operation)
  if (samples.some(s => !s)) throw Error('Invalid gateway samples')
  const window = report(samples)
  if (window.rows.reduce((n, row) => n + row.requests, 0) !== samples.length)
    throw Error('Invalid gateway samples')
  return window
}

export function advance(previous, current) {
  const alerts = [...current.alerts]
  // Quiet periods and an unrelated successful request cannot clear open incidents.
  for (const prior of previous) {
    const group = prior.split(' ')[0]
    if (prior === 'monitor unavailable' || alerts.includes(prior)) continue
    const row = current.rows.find(r => r.group === group)
    if (!row || row.failed || row.paused || row.invalid || row.requests <= row.denied ||
        (prior === 'sync latency' && row.requests < 20)) alerts.push(prior)
  }
  const opened = alerts.filter(a => !previous.includes(a))
  const closed = previous.filter(a => !alerts.includes(a))
  const messages = []
  if (opened.length) messages.push('Investigate ' + opened.join(', '))
  if (closed.length) messages.push('Recovered · ' + closed.join(', '))
  return { alerts, messages }
}

function production() {
  const args = ['logs', '--project', 'hall-pass', '--scope', 'symbiexs-projects',
    '--environment', 'production', '--since', '5m', '--limit', '5000', '--query', 'hp.operation', '--json']
  try {
    return windowReport(execFileSync('vercel', args, {
      encoding:'utf8', maxBuffer:16*1024*1024, timeout:45000, stdio:['ignore','pipe','pipe'],
    }))
  } catch { return {alerts:['monitor unavailable'], rows:[]} }
}

function notify(message) {
  execFileSync('/usr/bin/osascript', ['-e', 'on run argv', '-e',
    'display notification (item 1 of argv) with title "Hall Pass operations"', '-e', 'end run', message],
    {timeout:10000,stdio:'ignore'})
}

function check(mode) {
  const sample = production()
  if (mode === '--check') {
    console.table(sample.rows)
    if (sample.alerts.length) console.error(sample.alerts.join(', '))
    process.exitCode = sample.alerts.length ? 1 : 0
    return
  }
  const root = join(homedir(), 'Library', 'Application Support', 'Hall Pass Operations')
  mkdirSync(root, { recursive:true, mode:0o700 })
  const path = join(root, 'window.json')
  let previous = []
  try { previous = JSON.parse(readFileSync(path, 'utf8')).alerts }
  catch (error) { if (error.code !== 'ENOENT') throw error }
  const {alerts, messages} = advance(previous, sample)
  for (const message of messages) notify(message)
  const state = { checkedAt:new Date().toISOString(), alerts, rows:sample.rows }
  const tmp = path + '.' + process.pid
  writeFileSync(tmp, JSON.stringify(state) + '\n', { mode:0o600 })
  renameSync(tmp, path)
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const mode = process.argv[2] || '--check'
  if (!['--check', '--notify', '--watch', '--drill'].includes(mode)) throw Error('Expected --check, --notify, --watch or --drill')
  if (mode === '--drill') {
    const rejection = {event:'hp.operation', status:400, group:'sync', ms:30}
    let previous = []
    for (const status of [400,400,200]) {
      const result = advance(previous, report(Array(5).fill({...rejection,status})))
      for (const message of result.messages) {
        notify('Test · ' + message)
        console.log('Test · ' + message)
      }
      previous = result.alerts
    }
  } else {
    check(mode)
    if (mode === '--watch') setInterval(() => check(mode), 5 * 60 * 1000)
  }
}
