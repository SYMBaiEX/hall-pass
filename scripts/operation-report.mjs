// Read one monitoring window of gateway JSON lines. Ignore unrelated messages.
import { createInterface } from 'node:readline'
import { pathToFileURL } from 'node:url'

export function report(samples) {
  const rows = []
  const alerts = []
  const count = n => Number.isSafeInteger(n) && n > 0 ? n : 0
  for (const group of ['auth', 'session', 'sync', 'workspace', 'assessment', 'delete']) {
    const items = samples.filter(s => s?.event === 'hp.operation' && s.group === group &&
      Number.isInteger(s.status) && s.status >= 100 && s.status < 600)
    if (!items.length) continue
    const sum = key => items.reduce((total, item) => total + count(item[key]), 0)
    const times = items.map(s => count(s.ms)).sort((a,b) => a-b)
    const row = {
      group, requests: items.length, p95ms: times[Math.ceil(times.length * .95)-1],
      failed: items.filter(s => s.status >= 500 && s.paused !== true).length,
      invalid: items.filter(s => s.status === 400 || s.status === 413).length,
      throttled: items.filter(s => s.status === 429).length,
      retriedRequests: items.filter(s => count(s.retries)).length,
      rejectedRequests: items.filter(s => count(s.rejected)).length,
      paused: items.filter(s => s.paused === true).length,
      denied: items.filter(s => s.status >= 400 && s.status < 500).length,
      retries:sum('retries'), accepted:sum('accepted'), rejected:sum('rejected'),
      conflicts:sum('conflicts'), reader:items.filter(s => s.reader === true).length,
      oldestBatchSeconds:items.reduce((max,s) => Math.max(max, count(s.oldestBatchSeconds)), 0),
    }
    rows.push(row)
    // Measure affected requests. One large batch or one long retry loop counts once.
    const sustained = n => n >= 3 && n / row.requests >= .05
    if (sustained(row.failed)) alerts.push(group + ' errors')
    if (group === 'sync') {
      if (sustained(row.invalid)) alerts.push('sync requests invalid')
      if (sustained(row.throttled)) alerts.push('sync throttled')
      if (sustained(row.retriedRequests)) alerts.push('sync database retries')
      if (sustained(row.rejectedRequests)) alerts.push('sync writes rejected')
      if (row.requests >= 20 && row.p95ms >= 5000) alerts.push('sync latency')
    }
    if (row.paused) alerts.push(group + ' paused')
  }
  return {rows, alerts}
}

// Accept raw operation events or Vercel CLI envelopes. Never persist the envelope.
export function operation(line) {
  try {
    const row = JSON.parse(line)
    const sample = row?.type === 'log' ? JSON.parse(row.data.message) : row
    return sample?.event === 'hp.operation' ? sample : null
  } catch { return null }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const samples = []
  for await (const line of createInterface({input:process.stdin})) {
    const sample = operation(line)
    if (sample) samples.push(sample)
  }
  const {rows, alerts} = report(samples)
  console.table(rows)
  if (!rows.length) {
    console.error('No gateway samples')
    process.exitCode = 2
  } else if (alerts.length) {
    console.error('Notify release owner — ' + alerts.join(', '))
    process.exitCode = 1
  }
}
