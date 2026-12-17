// Publisher tool. Data and credentials never travel in arguments, URLs or output.
import { createCipheriv, createDecipheriv, createHash, randomBytes } from 'node:crypto'
import { closeSync, constants, fstatSync, fsyncSync, openSync, readdirSync, readFileSync, realpathSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { isDeepStrictEqual } from 'node:util'
import { normalizeState } from '../website/server/sync.js'

const hex = /^[a-f0-9]{64}$/
const record = /^(deleted|profile|sync):[a-f0-9]{64}$/
const digest = bytes => createHash('sha256').update(bytes).digest('hex')
const studyHash = value => createHash('sha3-256').update(value).digest('hex')
const limit = 8 * 1024 * 1024
class RecoveryError extends Error {}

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
function checkpointHealth(source, snapshotDir, journalDir, receiptDir) {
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
  // Compare all three stores, including partial runs newer than the last pin.
  const newest = [...latest].sort().at(-1)
  requireCheck(newest, 'No checkpoint found')
  for (const [i, [, , label]] of files.entries())
    requireCheck(latest[i] === newest, 'Latest checkpoint missing ' + label)
  const pin = JSON.parse(load(join(receiptDir, newest + '.json')))
  requireCheck(pin.source === source && pin.checkpoint === newest, 'Unexpected source or checkpoint')
  const {snapshotAt, journalAt} = pin
  requireCheck(Number.isSafeInteger(snapshotAt) && Number.isSafeInteger(journalAt) &&
    snapshotAt > 0 && snapshotAt < journalAt, 'Invalid receipt timestamps')
  for (const [dir, suffix, label] of files.slice(0, 2)) {
    const bytes = load(join(dir, newest + suffix))
    requireCheck(bytes.length > 28 && digest(bytes) === pin[label + 'Receipt'],
      'Receipt mismatch for ' + label)
  }
  const now = Date.now()
  const snapshotAgeSeconds = Math.floor((now - Math.floor(snapshotAt / 1000)) / 1000)
  const journalAgeSeconds = Math.floor((now - Math.floor(journalAt / 1000)) / 1000)
  requireCheck(journalAgeSeconds >= 0, 'Receipt timestamp is in the future')
  const status = snapshotAgeSeconds >= 3600 ? 'stale' : 'current'
  if (status === 'stale') process.exitCode = 1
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

function unseal(bytes, key, kind, source) {
  requireCheck(bytes.length > 28, 'Truncated envelope')
  const decipher = createDecipheriv('aes-256-gcm', key, bytes.subarray(0, 12))
  decipher.setAAD(context(kind, source))
  decipher.setAuthTag(bytes.subarray(-16))
  const text = Buffer.concat([decipher.update(bytes.subarray(12, -16)), decipher.final()])
  return decode(text, source, kind)
}

function decode(raw, source, kind) {
  const [id, at, rows] = JSON.parse(raw)
  requireCheck(id === source && Number.isSafeInteger(at) && at > 0 && rows && typeof rows === 'object'
    && !Array.isArray(rows), 'Invalid source or capture time')
  for (const [name, row] of Object.entries(rows)) {
    requireCheck(record.test(name) && Array.isArray(row) && row.length === 2 && Number.isSafeInteger(row[0])
      && row[0] > 0 && typeof row[1] === 'string', 'Unsupported recovery row')
    if (name.startsWith('deleted:')) requireCheck(row[1] === '{}', 'Invalid generation')
    else if (kind === 'journal') requireCheck(hex.test(row[1]), 'Invalid journal entry')
    else {
      try {
        const data = JSON.parse(row[1])
        if (!data) throw new Error()
        if (name.startsWith('sync:')) normalizeState(data)
        else if (typeof data.name !== 'string') throw new Error()
      } catch { throw new RecoveryError('Invalid study record') }
    }
  }
  return {at, rows}
}

function reconcile(snapshot, journal) {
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
    else if (!deleted.has(name.split(':')[1])) rows[name] = row
  }
  const manifest = Object.fromEntries(Object.entries(rows).map(([name, [version, data]]) =>
    [name, [version, name.startsWith('deleted:') ? '{}' : studyHash(data)]]))
  requireCheck(isDeepStrictEqual(manifest, journal.rows),
    'Live records diverged. Recover newer acknowledged writes before restoring')
  return rows
}

async function run() {
  const args = process.argv.slice(2)
  const test = args[0] === '--loopback'
  if (test) args.shift()
  const [kind, source, path, journalPath, head, target] = args
  const arity = {capture:3, journal:3, checkpoint:5, health:5, verify:5, restore:6}
  requireCheck(args.length === arity[kind] && hex.test(source), 'See docs/BACKUP.md for arguments')
  if (kind === 'checkpoint' || kind === 'health') {
    const roots = [path, journalPath, head].map(dir => realpathSync(dir))
    requireCheck(new Set(roots).size === 3, 'Use separate snapshot, journal and receipt directories')
    if (kind === 'health') return checkpointHealth(source, path, journalPath, head)
  }
  const key = readFileSync(3)
  requireCheck(key.length === 32, 'Descriptor 3 must supply a 32-byte data key')
  const host = test ? 'http://127.0.0.1:3700' : 'https://maincloud.spacetimedb.com'
  const token = kind === 'verify' ? null : readFileSync(4, 'utf8').trim()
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
    const raw = await (await call(database, 'hp_study_snapshot', [mode === 'journal'])).json()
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

  // In a scheduled checkpoint the three arguments are distinct storage roots.
  // Write the receipt last. A failed or interrupted run cannot signal success.
  const scheduled = kind === 'checkpoint'
  let snapshotFile = path, journalFile = journalPath, expected = head
  let checkpoint, archive
  if (scheduled) {
    checkpoint = new Date().toISOString().replaceAll(':','-') + '-' + randomBytes(12).toString('hex')
    snapshotFile = join(path, checkpoint + '.study')
    journalFile = join(journalPath, checkpoint + '.journal')
    archive = await capture('capture', snapshotFile)
    expected = (await capture('journal', journalFile)).receipt
  }
  requireCheck(realpathSync(dirname(snapshotFile)) !== realpathSync(dirname(journalFile)), 'Independent journal required')
  const bytes = load(journalFile)
  requireCheck(hex.test(expected) && digest(bytes) === expected, 'Journal receipt mismatch')
  const journal = unseal(bytes, key, 'journal', source)
  const snapshotBytes = load(snapshotFile)
  const snapshot = unseal(snapshotBytes, key, 'capture', source)
  const rows = reconcile(snapshot, journal)
  if (scheduled) {
    requireCheck(digest(snapshotBytes) === archive.receipt, 'Snapshot receipt mismatch')
    save(join(head, checkpoint + '.json'), JSON.stringify({
      source, checkpoint, snapshotAt:snapshot.at, journalAt:journal.at,
      snapshotReceipt:archive.receipt, journalReceipt:expected,
    }) + '\n')
  }
  if (kind === 'restore') {
    requireCheck(hex.test(target) && source !== target, 'Separate destination identity required')
    await call(target, 'hp_restore_study', [source, target, JSON.stringify(rows), JSON.stringify(journal.rows)])
    const actual = await read(target, 'journal')
    requireCheck(isDeepStrictEqual(actual.rows, journal.rows), 'Keep target isolated. Readback differs')
  }
  return {kind, checkpoint, snapshotAt:snapshot.at, journalAt:journal.at, records:Object.keys(rows).length}
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try { console.log(JSON.stringify(await run())) }
  catch (error) {
    // JSON parse errors, fetch details and paths can expose private data.
    console.error(error instanceof RecoveryError ? error.message : 'Recovery failed. Check operator access, files and integrity.')
    process.exitCode = 1
  }
}
