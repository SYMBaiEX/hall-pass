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
    const unhealthySync = group === 'sync' && row && (row.throttled || row.rejected || row.retries ||
      (prior !== 'sync latency' && !row.accepted))
    if (!row || row.failed || row.paused || row.invalid || unhealthySync || row.requests <= row.denied ||
        (prior === 'sync latency' && row.requests < 20)) alerts.push(prior)
  }
  const opened = alerts.filter(a => !previous.includes(a))
  const closed = previous.filter(a => !alerts.includes(a))
  const messages = []
  if (opened.length) messages.push('Investigate ' + opened.join(', '))
  if (closed.length) messages.push('Recovered · ' + closed.join(', '))
  return { alerts, messages }
}

const windowMs = 5 * 60 * 1000

// A separate receipt lets an operator acknowledge a notification without
// overwriting a monitor update. A recurrence has a new opening timestamp.
export function incidentWindow(previous, current, receipt, now = Date.now()) {
  const { alerts, messages } = advance(previous.alerts ?? [], current)
  const incidents = alerts.map(alert => {
    const prior = previous.incidents?.find(item => item.alert === alert)
    const openedAt = prior?.openedAt ?? now
    const acknowledged = receipt.some(item => item.alert === alert && item.openedAt === openedAt)
    let escalatedAt = prior?.escalatedAt
    // Only a second failing window can escalate. Do not count a carried alert
    // in a quiet period or a second poll of the same five-minute interval.
    if (current.alerts.includes(alert) && now - openedAt >= windowMs &&
        (!escalatedAt || (!acknowledged && now - escalatedAt >= 3 * windowMs))) {
      messages.push('Escalate ' + alert + (acknowledged ? ' · acknowledged' : ' · unacknowledged'))
      escalatedAt = now
    }
    return {alert, openedAt, acknowledged, escalatedAt}
  })
  return {messages, state:{checkedAt:new Date(now).toISOString(), alerts, incidents, rows:current.rows}}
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

function load(path, fallback) {
  try { return JSON.parse(readFileSync(path, 'utf8')) }
  catch (error) { if (error.code !== 'ENOENT') throw error }
  return fallback
}

function save(path, state) {
  const tmp = path + '.' + process.pid
  writeFileSync(tmp, JSON.stringify(state) + '\n', {mode:0o600, flag:'wx'})
  renameSync(tmp, path)
}

function check(mode) {
  const root = join(homedir(), 'Library', 'Application Support', 'Hall Pass Operations')
  const path = join(root, 'window.json')
  const receipt = join(root, 'acknowledged.json')
  if (mode === '--ack') {
    const {incidents = []} = load(path, {})
    if (!incidents.length) throw Error('No active incidents to acknowledge')
    save(receipt, incidents.map(({alert, openedAt}) => ({alert, openedAt})))
    console.log('Acknowledged locally · ' + incidents.map(i => i.alert).join(', '))
    return
  }
  const sample = production()
  if (mode === '--check') {
    console.table(sample.rows)
    if (sample.alerts.length) console.error(sample.alerts.join(', '))
    process.exitCode = sample.alerts.length ? 1 : 0
    return
  }
  mkdirSync(root, { recursive:true, mode:0o700 })
  const {state, messages} = incidentWindow(load(path, {}), sample, load(receipt, []))
  for (const message of messages) notify(message)
  save(path, state)
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const mode = process.argv[2] || '--check'
  if (!['--check', '--notify', '--watch', '--drill', '--ack'].includes(mode)) throw Error('Expected --check, --notify, --watch, --drill or --ack')
  if (mode === '--drill') {
    const rejection = {event:'hp.operation', group:'sync', ms:30}
    let previous = {}
    let now = Date.now()
    for (const status of [400,400,200]) {
      const sample = {...rejection,status,accepted:status === 200 ? 1 : 0}
      const result = incidentWindow(previous, report(Array(5).fill(sample)), [], now)
      for (const message of result.messages) {
        notify('Test · ' + message)
        console.log('Test · ' + message)
      }
      previous = result.state
      now += windowMs
    }
  } else {
    check(mode)
    if (mode === '--watch') setInterval(() => check(mode), windowMs)
  }
}
