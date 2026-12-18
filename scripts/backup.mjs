// Publisher tool. Data and credentials never travel in arguments, URLs or output.
import { execFileSync } from 'node:child_process'
import { createCipheriv, createDecipheriv, createHash, randomBytes } from 'node:crypto'
import { closeSync, constants, fstatSync, fsyncSync, openSync, readdirSync, readFileSync, realpathSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { isDeepStrictEqual } from 'node:util'
import { normalizeState } from '../website/server/sync.js'

const hex = /^[a-f0-9]{64}$/
const record = /^(deleted|profile|sync|assessment|password):[a-f0-9]{64}$/
const recoverySchema = 2
const digest = bytes => createHash('sha256').update(bytes).digest('hex')
const studyHash = value => createHash('sha3-256').update(value).digest('hex')
const limit = 8 * 1024 * 1024
class RecoveryError extends Error {}
class ChangedStudy extends RecoveryError {}

function requireCheck(condition, message) {
  if (!condition) throw new RecoveryError(message)
}

function privateFile(fd, directory) {
  const stat = fstatSync(fd)
  requireCheck(stat.uid === process.getuid() && (stat.mode & 0o077) === 0 &&
    (directory ? stat.isDirectory() : stat.isFile() && stat.size <= limit + 28),
    'Use a private operator-owned directory and regular files')
}

function save(path, bytes) {
  const dir = openSync(dirname(path), constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW)
  try {
    privateFile(dir, true)
    const fd = openSync(path, 'wx', 0o600)
    try {
      writeFileSync(fd, bytes)
      fsyncSync(fd)
    } finally { closeSync(fd) }
    fsyncSync(dir)
  } finally { closeSync(dir) }
}

function load(path) {
  const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK)
  try {
    privateFile(fd, false)
    return readFileSync(fd)
  } finally { closeSync(fd) }
}

// A monitor with read-only access checks the independent pins and ciphertext.
// It never receives a publisher credential or decryption key.
function latestCheckpoint(source, snapshotDir, journalDir, receiptDir) {
  const files = [
    [snapshotDir, '.study', 'snapshot'],
    [journalDir, '.journal', 'journal'],
    [receiptDir, '.json', 'receipt'],
  ]
  const latest = files.map(([dir, suffix]) => {
    const fd = openSync(dir, constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW)
    try { privateFile(fd, true) } finally { closeSync(fd) }
    let newest = ''
    for (const file of readdirSync(dir)) {
      if (!file.endsWith(suffix)) continue
      const id = file.slice(0, -suffix.length)
      requireCheck(/^\d{4}-\d\d-\d\dT\d\d-\d\d-\d\d\.\d{3}Z-[a-f0-9]{24}$/.test(id),
        'Unexpected checkpoint filename')
      if (id > newest) newest = id
    }
    return newest
  })
  // A newer journal can supersede a receipt while keeping the immutable study
  // file. Never silently skip an interrupted or newer run in any of the stores.
  const [snapshot, journal, receipt] = latest
  requireCheck(snapshot || journal || receipt, 'No checkpoint found')
  requireCheck(snapshot, 'Latest checkpoint missing snapshot')
  requireCheck(snapshot <= journal, 'Latest checkpoint missing journal')
  requireCheck(journal === receipt, 'Latest checkpoint missing receipt or journal')
  const pin = JSON.parse(load(join(receiptDir, receipt + '.json')))
  requireCheck(pin.source === source && pin.checkpoint === receipt, 'Unexpected source or checkpoint')
  requireCheck(snapshot === pin.snapshot, 'Latest checkpoint missing snapshot')
  const {snapshotAt, journalAt} = pin
  requireCheck(Number.isSafeInteger(snapshotAt) && Number.isSafeInteger(journalAt) &&
    snapshotAt > 0 && snapshotAt < journalAt, 'Invalid receipt timestamps')
  const artifacts = {}
  for (const [i, [dir, suffix, label]] of files.slice(0, 2).entries()) {
    const bytes = load(join(dir, latest[i] + suffix))
    requireCheck(bytes.length > 28 && digest(bytes) === pin[label + 'Receipt'],
      'Receipt mismatch for ' + label)
    artifacts[label] = bytes
  }
  return {pin, artifacts}
}

function checkpointHealth({pin:{snapshotAt, journalAt}}) {
  const now = Date.now()
  const snapshotAgeSeconds = Math.floor((now - Math.floor(snapshotAt / 1000)) / 1000)
  const journalAgeSeconds = Math.floor((now - Math.floor(journalAt / 1000)) / 1000)
  requireCheck(journalAgeSeconds >= 0, 'Receipt timestamp is in the future')
  const status = snapshotAgeSeconds >= 3600 || journalAgeSeconds >= 900 ? 'stale' : 'current'
  return {kind:'health', status, snapshotAgeSeconds, journalAgeSeconds}
}

function context(kind, source) {
  return Buffer.from('hall-pass/study/v1/' + kind + '/' + source)
}

function seal(value, key, kind, source) {
  const nonce = randomBytes(12)
  const cipher = createCipheriv('aes-256-gcm', key, nonce)
  cipher.setAAD(context(kind, source))
  return Buffer.concat([nonce, cipher.update(value), cipher.final(), cipher.getAuthTag()])
}

function unseal(bytes, key, kind, source, upgrading = false) {
  requireCheck(bytes.length > 28, 'Truncated envelope')
  const decipher = createDecipheriv('aes-256-gcm', key, bytes.subarray(0, 12))
  decipher.setAAD(context(kind, source))
  decipher.setAuthTag(bytes.subarray(-16))
  const text = Buffer.concat([decipher.update(bytes.subarray(12, -16)), decipher.final()])
  return decode(text, source, kind, upgrading)
}

// Checkout can run before the learner sets a display name. Preserve the
// original billing state, including partial writes and released leases, so
// retries after recovery still use the same Stripe idempotency keys.
const uuid = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/
const matches = (value, pattern) => typeof value === 'string' && pattern.test(value)
const object = value => value !== null && typeof value === 'object' && !Array.isArray(value)

function validBilling(billing) {
  if (!object(billing) || !Object.keys(billing).length) return false
  return Object.entries(billing).every(([key, value]) => {
    switch (key) {
      case 'customer': return matches(value, /^cus_[a-zA-Z0-9]+$/)
      case 'session': return matches(value, /^cs_[a-zA-Z0-9_]+$/)
      case 'binding': return matches(value, uuid)
      case 'attempt': return value === null || matches(value, uuid)
      case 'lock': return value === null || (object(value) && Object.keys(value).length === 2 &&
        matches(value.token, uuid) && Number.isSafeInteger(value.until) && value.until > 0)
      default: return false
    }
  })
}

// Keep in sync with the restore reducer in services/spacetime/src/recovery.rs.
function validProfile(profile) {
  return object(profile) && Object.keys(profile).length > 0 &&
    Object.keys(profile).every(key => key === 'name' || key === 'billing') &&
    (!Object.hasOwn(profile, 'name') || typeof profile.name === 'string') &&
    (!Object.hasOwn(profile, 'billing') || validBilling(profile.billing))
}

// Match the module's projections exactly. No credential, challenge, running
// assessment or limiter state may cross the backup boundary.
function validProjection(type, value, raw) {
  const timestamp = n => Number.isSafeInteger(n) && n > 0
  if (type === 'password') {
    const verifiedAt = value.verifiedAt
    return timestamp(verifiedAt) && raw === JSON.stringify({recoveryRequired:true, verifiedAt})
  }
  const {at, challengeId} = value.verified ?? {}
  return timestamp(at) && matches(challengeId, /^[a-f0-9]{32}$/) && raw === JSON.stringify({
    current:null, rates:{run:[], start:[], submit:[]},
    verified:{assessment:'python-core', at, challengeId, key:'assessment:python-core'}, version:1,
  })
}

function decode(raw, source, kind, upgrading = false) {
  const envelope = JSON.parse(raw)
  const [id, at, rows, schema] = envelope
  // Only refresh can open the prior study-only pair, to reconcile it against
  // a new full capture. A downgraded source cannot claim account coverage.
  requireCheck(Array.isArray(envelope) && ((envelope.length === 4 && schema === recoverySchema) ||
    (upgrading && envelope.length === 3)), 'Require an account-aware recovery module and checkpoint')
  requireCheck(id === source && Number.isSafeInteger(at) && at > 0 && rows && typeof rows === 'object'
    && !Array.isArray(rows), 'Invalid source or capture time')
  for (const [name, row] of Object.entries(rows)) {
    requireCheck(record.test(name) && Array.isArray(row) && row.length === 2 && Number.isSafeInteger(row[0])
      && row[0] > 0 && typeof row[1] === 'string', 'Unsupported recovery row')
    const type = name.split(':',1)[0]
    if (type === 'password' || type === 'assessment')
      requireCheck(schema === recoverySchema, 'Unsupported recovery row')
    if (name.startsWith('deleted:')) requireCheck(row[1] === '{}', 'Invalid generation')
    else if (kind === 'journal') requireCheck(hex.test(row[1]), 'Invalid journal entry')
    else {
      try {
        const data = JSON.parse(row[1])
        if (!data) throw new Error()
        if (type === 'sync') normalizeState(data)
        else if (type === 'profile' ? !validProfile(data) : !validProjection(type, data, row[1])) throw new Error()
      } catch {
        throw new RecoveryError('Invalid study record (' + type + ')')
      }
    }
  }
  return {at, rows, schema}
}

function survivingRows(snapshot, journal, digestsOnly = false) {
  requireCheck(snapshot.at < journal.at, 'Require a later deletion journal')
  const rows = Object.create(null)
  const deleted = new Set()
  for (const [name, [generation]] of Object.entries(journal.rows)) {
    if (!name.startsWith('deleted:')) continue
    const principal = name.slice('deleted:'.length)
    const before = snapshot.rows[name]?.[0] ?? 0
    requireCheck(generation >= before, 'Deletion generation regressed')
    if (generation > before) {
      // Only the actor current at snapshot time can have rows in that snapshot.
      deleted.add(before ? studyHash('hall-pass/account:' + principal + ':' + before) : principal)
    }
    rows[name] = [generation, '{}']
  }
  for (const [name, row] of Object.entries(snapshot.rows)) {
    if (name.startsWith('deleted:')) requireCheck(rows[name], 'Deletion marker missing')
    else if (!deleted.has(name.split(':')[1])) {
      const live = journal.rows[name]
      requireCheck(live && live[0] >= row[0] && (live[0] > row[0] || live[1] === (digestsOnly ? row[1] : studyHash(row[1]))),
        'Record missing or regressed without deletion')
      rows[name] = row
    }
  }
  return rows
}

function reconcile(snapshot, journal) {
  requireCheck(snapshot.schema === journal.schema, 'Mismatched archive coverage')
  const rows = survivingRows(snapshot, journal)
  const manifest = Object.fromEntries(Object.entries(rows).map(([name, [version, data]]) =>
    [name, [version, name.startsWith('deleted:') ? '{}' : studyHash(data)]]))
  if (!isDeepStrictEqual(manifest, journal.rows))
    throw new ChangedStudy('Live records diverged. Recover newer acknowledged writes before restoring')
  return rows
}

function openCheckpoint({pin, artifacts}, key, source, mode = 'verify') {
  const refresh = mode === 'refresh'
  if (!refresh) requireCheck(checkpointHealth({pin}).status === 'current' || mode === 'salvage', 'Stale checkpoint')
  const snapshot = unseal(artifacts.snapshot, key, 'capture', source, refresh)
  const journal = unseal(artifacts.journal, key, 'journal', source, refresh)
  requireCheck(pin.schema === snapshot.schema, 'Receipt coverage differs')
  requireCheck(pin.snapshotAt === snapshot.at && pin.journalAt === journal.at, 'Receipt timestamps differ')
  return {snapshot, journal, rows:reconcile(snapshot, journal)}
}

// Programmatic recovery for an operator that supplies its own transport.
export function verifiedCheckpoint(source, snapshotDir, journalDir, receiptDir, key) {
  return openCheckpoint(latestCheckpoint(source, snapshotDir, journalDir, receiptDir), key, source)
}

// For isolated incident drills only. Matching an external pin proves integrity,
// never that later registrations, writes or deletions have been accounted for.
export function incidentCheckpoint(source, snapshotDir, journalDir, receiptDir, key, expectedCheckpoint) {
  const pair = latestCheckpoint(source, snapshotDir, journalDir, receiptDir)
  requireCheck(pair.pin.checkpoint === expectedCheckpoint, 'Independent checkpoint does not match')
  return {...openCheckpoint(pair, key, source, 'salvage'), coverage:'unconfirmed'}
}

async function run() {
  const args = process.argv.slice(2)
  const test = args[0] === '--loopback'
  const publisherCLI = args[0] === '--publisher-cli'
  if (test || publisherCLI) args.shift()
  const [kind, source, path, journalPath, head, target] = args
  const arity = {capture:3, journal:3, checkpoint:5, refresh:5, health:5,
    verify:5, restore:6, 'verify-latest':5, 'restore-latest':6}
  requireCheck(args.length === arity[kind] && hex.test(source), 'See docs/BACKUP.md for arguments')
  const scheduled = kind === 'checkpoint' || kind === 'refresh'
  const restoring = kind === 'restore' || kind === 'restore-latest'
  const verifying = kind === 'verify' || kind === 'verify-latest'
  requireCheck(!publisherCLI || scheduled || kind === 'capture' || kind === 'journal',
    'CLI publisher access is for capture only')
  let latest
  if (scheduled || kind === 'health' || kind.endsWith('-latest')) {
    const roots = [path, journalPath, head].map(dir => realpathSync(dir))
    requireCheck(new Set(roots).size === 3, 'Use separate snapshot, journal and receipt directories')
    if (kind !== 'checkpoint') latest = latestCheckpoint(source, path, journalPath, head)
    if (kind === 'health') {
      requireCheck(latest.pin.schema === recoverySchema, 'Missing account coverage')
      const report = checkpointHealth(latest)
      if (report.status === 'stale') process.exitCode = 1
      return report
    }
  }
  const key = readFileSync(3)
  requireCheck(key.length === 32, 'Descriptor 3 must supply a 32-byte data key')
  const host = test ? 'http://127.0.0.1:3700' : 'https://maincloud.spacetimedb.com'
  const token = verifying || publisherCLI ? null : readFileSync(4, 'utf8').trim()
  async function call(database, method, data) {
    const response = await fetch(host + '/v1/database/' + database + '/call/' + method + '?confirmed=true', {
      method:'POST', redirect:'error', signal:AbortSignal.timeout(60000),
      headers:{authorization:'Bearer ' + token, 'content-type':'application/json'},
      body:JSON.stringify(data),
    })
    requireCheck(response.ok, 'Database refused ' + method + ' (HTTP ' + response.status + ')')
    return response
  }
  async function read(database, mode) {
    // Publisher credentials stay in the authenticated CLI. Its arguments never
    // include the private response, any study rows or a restore payload.
    const raw = publisherCLI
      ? JSON.parse(execFileSync('spacetime', ['call', '--server', host, '--no-config',
          database, 'hp_study_snapshot', String(mode === 'journal')], {
          encoding:'utf8', timeout:60000, stdio:['ignore','pipe','pipe'], maxBuffer:limit * 6 + 16,
        }))
      : await (await call(database, 'hp_study_snapshot', [mode === 'journal'])).json()
    requireCheck(typeof raw === 'string' && raw.startsWith('[') && Buffer.byteLength(raw) <= limit,
      'Snapshot refused. Check publisher rights, record format and size')
    return {raw, ...decode(raw, database, mode)}
  }
  async function capture(mode, file) {
    const {raw, at, rows} = await read(source, mode)
    const bytes = seal(raw, key, mode, source)
    save(file, bytes)
    return {kind:mode, at, records:Object.keys(rows).length, receipt:digest(bytes)}
  }
  if (kind === 'capture' || kind === 'journal') return capture(kind, path)

  const opened = latest && openCheckpoint(latest, key, source, kind)
  if (scheduled) {
    const checkpoint = new Date().toISOString().replaceAll(':','-') + '-' + randomBytes(12).toString('hex')
    const journalFile = join(journalPath, checkpoint + '.journal')
    let snapshotId = checkpoint, snapshotReceipt, next
    if (opened) {
      requireCheck(checkpoint > latest.pin.checkpoint, 'Clock did not advance')
      next = await read(source, 'journal')
      survivingRows(opened.journal, next, true)
      // A journal proves which acknowledged versions still exist. A changed
      // learner requires fresh data, even if the previous archive is recent.
      try {
        if (opened.snapshot.schema !== recoverySchema) throw new ChangedStudy('Upgrading archive coverage')
        reconcile(opened.snapshot, next)
        if (next.at - opened.snapshot.at < 1800_000_000) {
          snapshotId = latest.pin.snapshot
          snapshotReceipt = latest.pin.snapshotReceipt
        }
      } catch (error) {
        if (!(error instanceof ChangedStudy)) throw error
      }
    }
    const snapshotFile = join(path, snapshotId + '.study')
    if (snapshotId === checkpoint) {
      snapshotReceipt = (await capture('capture', snapshotFile)).receipt
      const finalJournal = await read(source, 'journal')
      // A recapture must still cover the acknowledged versions and deletions
      // observed in the read that triggered it.
      if (next) survivingRows(next, finalJournal, true)
      next = finalJournal
    }
    const sealedJournal = seal(next.raw, key, 'journal', source)
    save(journalFile, sealedJournal)
    const artifacts = {snapshot:load(snapshotFile), journal:load(journalFile)}
    const journalReceipt = digest(sealedJournal)
    requireCheck(digest(artifacts.snapshot) === snapshotReceipt, 'Snapshot receipt mismatch')
    requireCheck(digest(artifacts.journal) === journalReceipt, 'Journal receipt mismatch')
    const snapshot = unseal(artifacts.snapshot, key, 'capture', source)
    const journal = unseal(artifacts.journal, key, 'journal', source)
    const rows = reconcile(snapshot, journal)
    const pin = {source, checkpoint, snapshot:snapshotId, schema:recoverySchema,
      snapshotAt:snapshot.at, journalAt:journal.at, snapshotReceipt, journalReceipt}
    // Publish the append-only pin last, after both artifacts pass readback.
    save(join(head, checkpoint + '.json'), JSON.stringify(pin) + '\n')
    return {kind, checkpoint, snapshot:snapshotId, snapshotAt:snapshot.at,
      journalAt:journal.at, records:Object.keys(rows).length}
  }

  let pair = opened
  if (!pair) {
    requireCheck(realpathSync(dirname(path)) !== realpathSync(dirname(journalPath)), 'Independent journal required')
    const bytes = load(journalPath)
    requireCheck(hex.test(head) && digest(bytes) === head, 'Journal receipt mismatch')
    const journal = unseal(bytes, key, 'journal', source)
    const snapshot = unseal(load(path), key, 'capture', source)
    pair = {snapshot, journal, rows:reconcile(snapshot, journal)}
  }
  const {snapshot,journal,rows} = pair
  if (restoring) {
    requireCheck(hex.test(target) && source !== target, 'Separate destination identity required')
    await call(target, 'hp_restore_study', [source, target, JSON.stringify(rows), JSON.stringify(journal.rows)])
    const actual = await read(target, 'journal')
    const restored = await read(target, 'capture')
    requireCheck(isDeepStrictEqual(actual.rows, journal.rows) && isDeepStrictEqual(restored.rows, {...rows}),
      'Keep target isolated. Readback differs')
  }
  return {kind, snapshotAt:snapshot.at, journalAt:journal.at, records:Object.keys(rows).length}
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try { console.log(JSON.stringify(await run())) }
  catch (error) {
    // JSON parse errors, fetch details and paths can expose private data.
    console.error(error instanceof RecoveryError ? error.message : 'Recovery failed. Check operator access, files and integrity.')
    process.exitCode = 1
  }
}
