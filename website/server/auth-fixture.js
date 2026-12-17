import { randomUUID, scryptSync } from 'node:crypto'

// Exact record format from before mailbox verification was required.
export function legacyPassword(password) {
  const salt = randomUUID()
  const hash = scryptSync(password, salt, 64, { N: 32768, r: 8, p: 3, maxmem: 64 * 1024 * 1024 })
  return { salt, hash: hash.toString('hex') }
}

// Local test double for gateway and browser contract tests.
export function memoryStore() {
  const records = new Map()
  return {
    unchanged: Symbol('unchanged'),
    get: key => records.get(key),
    cas(key, version, value) {
      if ((records.get(key)?.version || 0) !== version) return false
      if (value === null) records.delete(key)
      else records.set(key, { version: version + 1, value })
      return true
    },
    update(key, fn) {
      const next = fn(records.get(key)?.value)
      if (next === this.unchanged) return records.get(key)?.value ?? null
      this.cas(key, records.get(key)?.version || 0, next)
      return next
    },
  }
}
