import { AsyncLocalStorage } from 'node:async_hooks'
import { recordRetry } from './operations.js'

export class InactiveSession extends Error {}

const activeSession = new AsyncLocalStorage()

export function withSession(key, callback) {
  return activeSession.run(key, callback)
}

export async function deleteAccountData() {
  const key = activeSession.getStore()
  if (!key) throw Error('Missing session')
  await call('hp_delete_account', [key])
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

async function call(procedure, args) {
  const token = process.env.HP_DB_TOKEN
  if (!token) throw Error('HP_DB_TOKEN is not configured')
  const base = (process.env.HP_DB_URL || 'http://127.0.0.1:3700').replace(/\/+$/, '')
  const database = encodeURIComponent(process.env.HP_DB_NAME || 'hall-pass-local')
  const response = await fetch(`${base}/v1/database/${database}/call/${procedure}?confirmed=true`, {
    method: 'POST',
    redirect: 'error',
    headers: {
      authorization: `Bearer ${token}`,
      'content-type': 'application/json',
    },
    body: JSON.stringify(args),
    signal: AbortSignal.timeout(8000),
  })
  const text = await response.text()
  if (!response.ok) {
    const error = text.includes('inactive session') ? new InactiveSession('inactive session') : Error(`SpacetimeDB request failed with HTTP ${response.status}`)
    error.status = response.status
    error.body = text
    throw error
  }
  return text
}

export async function get(key) {
  checkKey(key)
  const session = activeSession.getStore()
  const result = JSON.parse(session
    ? await call('hp_actor_get', [session, key])
    : await call('hp_get', [key]))
  if (result === 'inactive session') throw new InactiveSession(result)
  if (result === 'actor mismatch') throw Error(result)
  if (result === 'denied') throw Error('Portal identity is not authorized')
  const row = JSON.parse(result)
  if (row === null) return null
  if (!Array.isArray(row) || row.length !== 2 || !Number.isSafeInteger(row[0]) || row[0] < 1)
    throw Error('Invalid database row')
  return { version: row[0], value: row[1] }
}

export async function cas(key, expectedVersion, value) {
  checkKey(key)
  checkVersion(expectedVersion)
  const deleting = value === null
  const encoded = deleting ? '' : encodeValue(value)
  const session = activeSession.getStore()
  if (session && deleting) throw Error('Use atomic account deletion')
  try {
    if (session) await call('hp_actor_cas', [session, key, expectedVersion, encoded])
    else await call('hp_cas', [key, expectedVersion, encoded, deleting])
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
    recordRetry()
  }
  throw Error('Database update did not converge')
}
