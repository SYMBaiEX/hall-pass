import { AsyncLocalStorage } from 'node:async_hooks'

const activeSession = new AsyncLocalStorage()

export function withSession(key, callback) {
  return activeSession.run(key, callback)
}

export async function deleteAccountData() {
  const key = activeSession.getStore()
  if (!key) throw Error('Missing session')
  await dbRequest('call/hp_delete_account?confirmed=true', 'application/json', JSON.stringify([key, Date.now()]))
}

const keyPattern = /^[a-z0-9:_-]{1,180}$/i
const maxAttempts = 64
const conflict = 'cas version mismatch'

function checkKey(key) {
  if (typeof key !== 'string' || !keyPattern.test(key)) throw TypeError('Invalid database key')
}

function checkVersion(version) {
  if (!Number.isSafeInteger(version) || version < 0) throw TypeError('Invalid database version')
}

function encodeValue(value) {
  const encoded = JSON.stringify(value)
  if (encoded === undefined) throw TypeError('Database values must be JSON-serializable')
  return encoded
}

async function dbRequest(path, contentType, body) {
  const token = process.env.HP_DB_TOKEN
  if (!token) throw Error('HP_DB_TOKEN is not configured')
  const base = (process.env.HP_DB_URL || 'http://127.0.0.1:3700').replace(/\/+$/, '')
  const database = encodeURIComponent(process.env.HP_DB_NAME || 'hall-pass-local')
  const response = await fetch(`${base}/v1/database/${database}/${path}`, {
    method: 'POST',
    redirect: 'error',
    headers: {
      authorization: `Bearer ${token}`,
      'content-type': contentType,
    },
    body,
    signal: AbortSignal.timeout(8000),
  })
  const text = await response.text()
  if (!response.ok) {
    const error = Error(`SpacetimeDB request failed with HTTP ${response.status}`)
    error.status = response.status
    error.body = text
    throw error
  }
  return text
}

async function sql(statement) {
  const text = await dbRequest('sql', 'text/plain', statement)
  try {
    return JSON.parse(text)
  } catch {
    throw Error('Unexpected SpacetimeDB SQL response')
  }
}

function rowField(row, index, name) {
  if (Array.isArray(row)) return row[index]
  if (row && typeof row === 'object' && name in row) return row[name]
  throw Error('Unexpected SpacetimeDB record')
}

export async function get(key) {
  checkKey(key)
  if (process.env.HP_DB_MODE === 'portal') {
    const result = JSON.parse(await dbRequest('call/hp_get?confirmed=true', 'application/json', JSON.stringify([key])))
    if (result === 'denied') throw Error('Portal identity is not authorized')
    const row = JSON.parse(result)
    if (row === null) return null
    if (!Array.isArray(row) || row.length !== 2 || !Number.isSafeInteger(row[0]) || row[0] < 1)
      throw Error('Invalid database row')
    return { version: row[0], value: row[1] }
  }
  const escaped = key.replaceAll("'", "''")
  const results = await sql(`SELECT version, value FROM cas_record WHERE record_key = '${escaped}'`)
  if (!Array.isArray(results) || results.length !== 1 || !Array.isArray(results[0]?.rows))
    throw Error('Unexpected SpacetimeDB SQL result')
  const rows = results[0].rows
  if (rows.length === 0) return null
  if (rows.length !== 1) throw Error('Unexpected duplicate SpacetimeDB record')
  const row = rows[0]
  const version = rowField(row, 0, 'version')
  const encoded = rowField(row, 1, 'value')
  if (!Number.isSafeInteger(version) || version < 1 || typeof encoded !== 'string')
    throw Error('Unexpected SpacetimeDB record')
  return { version, value: JSON.parse(encoded) }
}

export async function cas(key, expectedVersion, value) {
  checkKey(key)
  checkVersion(expectedVersion)
  const deleting = value === null
  const encoded = deleting ? '' : encodeValue(value)
  const session = activeSession.getStore()
  if (session && deleting) throw Error('Use atomic account deletion')
  try {
    await dbRequest(
      session ? 'call/hp_actor_cas?confirmed=true' : 'call/hp_cas?confirmed=true',
      'application/json',
      JSON.stringify(session ? [session, key, expectedVersion, encoded] : [key, expectedVersion, encoded, deleting]),
    )
    return true
  } catch (error) {
    if (error?.body?.includes(conflict)) return false
    throw error
  }
}

export const unchanged = Symbol('unchanged')

export async function update(key, fn) {
  checkKey(key)
  for (let attempt = 0; attempt < maxAttempts; attempt++) {
    const current = await get(key)
    const next = await fn(current === null ? null : current.value)
    if (next === unchanged) return current?.value ?? null
    if (await cas(key, current === null ? 0 : current.version, next)) return next
  }
  throw Error('Database update did not converge')
}
