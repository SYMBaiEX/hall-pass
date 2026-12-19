import { AsyncLocalStorage } from 'node:async_hooks'

const scope = new AsyncLocalStorage()
const writes = new Set(['/api/run', '/api/assess/start', '/api/assess/submit'])
const groups = new Map([
  ['/api/billing/status', 'plan'], ['/api/billing/checkout', 'checkout'], ['/api/billing/portal', 'billing'],
  ['/api/sync', 'sync'], ['/api/me', 'session'], ['/api/auth/delete-user', 'delete'],
  ['/api/assess/status', 'assessment'], ['/workspace', 'workspace'], ['/dashboard', 'workspace'], ['/learn', 'workspace'],
])

export function pauseResponse(path, count = 0) {
  if (process.env.HP_PAUSE_STUDY_WRITES !== '1') return
  if (!writes.has(path) && !(path === '/api/sync' && count > 0)) return
  const sample = scope.getStore()
  if (sample) sample.paused = true
  return Response.json({ok:false, error:'study_writes_paused'}, {status:503, headers:{'Retry-After':'60'}})
}

export function recordRetry() {
  const sample = scope.getStore()
  if (sample) sample.retries++
}

export function recordBatch(ops, result) {
  const sample = scope.getStore()
  if (!sample) return
  sample.accepted = result.acked.length
  sample.rejected = result.rejected.length
  sample.conflicts = result.changes.filter(change => change.kind === 'conflict').length
  const now = Date.now()
  sample.oldestBatchSeconds = Math.max(0, ...ops.map(op =>
    Number.isSafeInteger(op?.at) && op.at > 0 ? Math.floor((now - op.at) / 1000) : 0))
}

// Request-local counters. Never record raw paths, query strings, identities or errors.
export async function observe(request, handle) {
  if (process.env.HP_OPERATIONS !== '1') return handle(request)
  const url = new URL(request.url)
  const group = groups.get(url.pathname) || (writes.has(url.pathname) ? 'assessment' :
    url.pathname.startsWith('/api/auth/') ? 'auth' : null)
  if (!group) return handle(request)
  const sample = {event:'hp.operation', group, retries:0}
  if (group === 'workspace') sample.reader = url.pathname === '/learn'
  const start = performance.now()
  return scope.run(sample, async () => {
    const response = await handle(request)
    console.info(JSON.stringify({...sample, status:response.status, ms:Math.round(performance.now() - start)}))
    return response
  })
}
