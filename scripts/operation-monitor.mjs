// Mac release monitor. Keep only fixed alert labels and aggregate counts on disk.
import { execFileSync } from 'node:child_process'
import { closeSync, constants, fstatSync, openSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs'
import { randomUUID } from 'node:crypto'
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
    if (prior === 'monitor unavailable' || prior === 'backup unavailable' || alerts.includes(prior)) continue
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

export const monitorRoot = join(homedir(), 'Library', 'Application Support', 'Hall Pass Operations')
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
      encoding:'utf8', maxBuffer:16*1024*1024, killSignal:'SIGKILL', timeout:45000, stdio:['ignore','pipe','pipe'],
    }))
  } catch { return {alerts:['monitor unavailable'], rows:[]} }
}

function notify(message) {
  execFileSync('/usr/bin/osascript', ['-e', 'on run argv', '-e',
    'display notification (item 1 of argv) with title "Hall Pass operations"', '-e', 'end run', message],
    {timeout:10000,killSignal:'SIGKILL',stdio:'ignore'})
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

// Endpoints can contain routing credentials. Keep them out of plists, logs and state.
export function readDelivery(root) {
  let fd
  try {
    fd = openSync(join(root, 'delivery.json'), constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK)
    const file = fstatSync(fd)
    if (!file.isFile() || file.uid !== process.getuid() || (file.mode & 0o077) || file.size > 8192) throw Error()
    const config = JSON.parse(readFileSync(fd, 'utf8'))
    if (!Object.keys(config).length) throw Error()
    for (const [name, address] of Object.entries(config)) {
      const url = new URL(address)
      if (!['incidents','heartbeat'].includes(name) || typeof address !== 'string' ||
          url.protocol !== 'https:' || url.username || url.password || url.hash) throw Error()
    }
    return config
  } catch (error) {
    if (error.code === 'ENOENT') return {}
    throw Error('Expected a private delivery.json with valid HTTPS endpoints')
  } finally { if (fd !== undefined) closeSync(fd) }
}

async function post(url, payload) {
  const response = await fetch(url, {
    method:'POST', redirect:'error', signal:AbortSignal.timeout(8000),
    headers:{'Content-Type':'application/json', 'Idempotency-Key':payload.id},
    body:JSON.stringify(payload),
  })
  await response.body?.cancel()
  if (!response.ok) throw Error('Delivery failed')
}

const staleMs = 10 * 60 * 1000
function fresh(timestamp, now) {
  const age = now - Date.parse(timestamp)
  return age >= 0 && age < staleMs
}

export function backupStatus(root, now = Date.now()) {
  try {
    const receipt = load(join(root,'backup-status.json'), {})
    const time = Date.parse(receipt.checkedAt)
    const checkedAt = Number.isFinite(time) ? new Date(time).toISOString() : null
    const verified = receipt.verified === true
    const result = {checkedAt, verified, healthy:verified && fresh(checkedAt,now)}
    if (!verified && ['profile-schema','sync-schema','assessment-schema','password-schema','coverage'].includes(receipt.failedCheck))
      result.failedCheck = receipt.failedCheck
    return result
  } catch { return {checkedAt:null, verified:false, healthy:false} }
}

function backupUnavailable(root, now) {
  try {
    return !!load(join(root,'external.json'), {})?.requireBackup && !backupStatus(root,now).healthy
  } catch { return true }
}

export function monitorStatus(root, now = Date.now()) {
  const state = load(join(root, 'window.json'), {})
  const watchdog = load(join(root,'watchdog.json'), {})
  const recent = fresh(state.checkedAt, now)
  const watching = fresh(watchdog.checkedAt, now)
  const alerts = state.alerts ?? []
  if (backupUnavailable(root,now) && !alerts.includes('backup unavailable')) alerts.push('backup unavailable')
  const pending = (state.outbox?.length ?? 0) + (watchdog.outbox?.length ?? 0)
  const healthy = recent && watching && !pending && !alerts.length && !watchdog.stale &&
    !state.deliveryError && !watchdog.deliveryError
  return {healthy, recent, watching, pending, alerts, checkedAt:state.checkedAt, watchdogAt:watchdog.checkedAt}
}

// Save each transition before delivering. Retry the two channels independently
// so a failed local notification cannot prevent an off-device alert.
export async function poll({root, watchdog = false, now = Date.now(), sample = production,
                            local = notify, send = post}) {
  mkdirSync(root, {recursive:true, mode:0o700})
  const path = join(root, watchdog ? 'watchdog.json' : 'window.json')
  const previous = load(path, {})
  const checkedAt = new Date(now).toISOString()
  let state, messages
  if (watchdog) {
    let stale = true
    try { stale = !fresh(load(join(root, 'window.json'), {}).checkedAt, now) } catch {}
    state = {checkedAt, stale}
    messages = stale === !!previous.stale ? [] :
      [stale ? 'Investigate missing monitor heartbeat' : 'Recovered · monitor heartbeat']
  } else {
    const receipt = load(join(root, 'acknowledged.json'), [])
    const window = sample()
    if (backupUnavailable(root,now)) window.alerts = [...window.alerts,'backup unavailable']
    ;({state, messages} = incidentWindow(previous, window, receipt, now))
    if (previous.checkedAt && !fresh(previous.checkedAt, now))
      messages.unshift('Review missed gateway checks')
  }
  let delivery = {}
  try { delivery = readDelivery(root) }
  catch {
    state.deliveryError = true
    if (!previous.deliveryError) messages.push('Check monitor delivery settings')
  }
  const pending = previous.outbox ?? []
  if (messages.length) pending.push({
    id:randomUUID(), checkedAt, messages, local:true, remote:!!delivery.incidents || !!state.deliveryError,
  })
  // Bound a long outage. Preserve the first incident and the most recent transitions.
  if (pending.length > 64) pending.splice(1, pending.length - 64)
  state.outbox = pending
  save(path, state)
  for (const channel of ['local','remote']) {
    // Limit the total runtime even if a receiver times out repeatedly.
    for (const event of pending.filter(item => item[channel]).slice(0, 4)) {
      const {id, checkedAt, messages} = event
      try {
        if (channel === 'local') await local(messages.join(' · '))
        else if (delivery.incidents) await send(delivery.incidents, {id, checkedAt, messages})
        else break
      } catch { break }
      event[channel] = false
      save(path, state)
    }
  }
  state.outbox = pending.filter(item => item.local || item.remote)
  if (state.outbox.length) state.deliveryError = true
  if (!watchdog && delivery.heartbeat && !state.deliveryError &&
      !state.alerts.includes('monitor unavailable')) {
    try { await send(delivery.heartbeat, {id:randomUUID(), checkedAt, alerts:state.alerts.length}) }
    catch { state.deliveryError = true }
  }
  save(path, state)
  return state
}

// The external check receives a timestamp or a fixed incident marker, never logs.
export function pulse(root, now = Date.now()) {
  const config = load(join(root, 'external.json'), null)
  if (!config?.enabled) return
  const ready = monitorStatus(root, now).healthy
  execFileSync('gh', ['variable','set','HP_MONITOR_PULSE','--repo','SYMBaiEX/hall-pass',
    '--body', ready ? String(now) : 'incident'], {timeout:20000,stdio:'ignore'})
}

async function check(mode) {
  const root = monitorRoot
  const path = join(root, 'window.json')
  const receipt = join(root, 'acknowledged.json')
  if (mode === '--ack') {
    const {incidents = []} = load(path, {})
    if (!incidents.length) throw Error('No active incidents to acknowledge')
    save(receipt, incidents.map(({alert, openedAt}) => ({alert, openedAt})))
    console.log('Acknowledged locally · ' + incidents.map(i => i.alert).join(', '))
    return
  }
  if (mode === '--check') {
    const sample = production()
    console.table(sample.rows)
    if (sample.alerts.length) console.error(sample.alerts.join(', '))
    process.exitCode = sample.alerts.length ? 1 : 0
    return
  }
  const state = await poll({root, watchdog:mode === '--watchdog'})
  if (mode === '--notify') pulse(root)
  if (mode !== '--watch' && (state.deliveryError || state.stale || state.alerts?.includes('monitor unavailable')))
    process.exitCode = 1
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const mode = process.argv[2] || '--check'
  if (!['--check', '--notify', '--watch', '--drill', '--ack', '--watchdog'].includes(mode)) throw Error('Expected --check, --notify, --watch, --drill, --ack or --watchdog')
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
    await check(mode)
    if (mode === '--watch') setInterval(() => check(mode), windowMs)
  }
}
