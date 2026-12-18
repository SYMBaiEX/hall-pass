import { createHash, createHmac, randomBytes, randomInt, scrypt, timingSafeEqual } from 'node:crypto'
import { promisify } from 'node:util'

const derive = promisify(scrypt)
const digest = value => createHash('sha256').update(value).digest('hex')
export const passwordActor = email => digest('password:' + email)
const lifetime = 10 * 60 * 1000
const invalid = { status: 401 }
const limited = { status: 429 }
const unavailable = { status: 503 }

export function delivery(sendRequest = fetch) {
  const key = process.env.HP_EMAIL_CODE_KEY
  const from = process.env.HP_EMAIL_FROM?.trim()
  const account = process.env.HP_EMAIL_ACCOUNT_ID?.trim()
  const apiKey = process.env.HP_EMAIL_API_TOKEN?.trim()
  if (!key || Buffer.byteLength(key.trim()) < 32 || !apiKey || key.trim() === apiKey ||
      !/^[a-f0-9]{32}$/.test(account ?? '') || !/^[^\s@<>,]+@[^\s@<>,]+$/.test(from ?? '')) return null
  const endpoint = `https://api.cloudflare.com/client/v4/accounts/${account}/email/sending/send`
  return {
    key,
    async send({ email, purpose, code }) {
      const action = purpose === 'reset' ? 'reset your Hall Pass password' : 'verify your Hall Pass email'
      const response = await sendRequest(endpoint, {
        method: 'POST', redirect: 'error', signal: AbortSignal.timeout(8000),
        headers: { 'content-type': 'application/json', authorization: 'Bearer ' + apiKey },
        body: JSON.stringify({
          from, to: email,
          subject: purpose === 'reset' ? 'Reset your Hall Pass password' : 'Verify your Hall Pass email',
          text: 'Enter ' + code + ' on the sign-in page to ' + action +
            '. This code expires in 10 minutes. Never share it. If you didn’t request this, ignore this email.',
        }),
      })
      // Cloudflare can return HTTP 200 for suppressed or bounced recipients.
      const receipt = response.ok ? await response.json().catch(() => null) : null
      const accepted = list => Array.isArray(list) && list.includes(email)
      if (receipt?.success !== true ||
          !(accepted(receipt.result?.delivered) || accepted(receipt.result?.queued)))
        throw Error('Email delivery unavailable')
    },
  }
}

async function allowed(db, actor, req, purpose) {
  const ip = req.headers.get('x-vercel-forwarded-for')?.split(',')[0]?.trim() || 'local'
  const now = Date.now()
  const mail = purpose && purpose !== 'code'
  const prefix = mail ? 'mail-limit:' + purpose + ':' : purpose ? 'code-limit:' : 'login-limit:'
  const counts = await Promise.all([digest('ip:' + ip), actor].map(async id => {
    const bucket = await db.update(prefix + id, old =>
      old?.until > now ? { ...old, attempts: old.attempts + 1 } : { until: now + lifetime, attempts: 1 })
    return bucket.attempts
  }))
  return counts[0] <= 12 && counts[1] <= (mail ? 3 : 12)
}

function hashPassword(password, salt) {
  return derive(password, salt, 64, { N: 32768, r: 8, p: 3, maxmem: 64 * 1024 * 1024 })
}

// Bind verification to the original password entry. A reset explicitly replaces it.
function proof(key, actor, purpose, nonce, code, password) {
  return createHmac('sha256', key)
    .update(JSON.stringify([actor, purpose, nonce, code, purpose === 'reset' ? null : password]))
    .digest()
}

export async function credentialCurrent(db, identity) {
  if (identity.provider !== 'email') return !identity.credentialId
  if ((identity.principal ?? identity.actor) !== passwordActor(identity.email)) return false
  const password = (await db.get('password:' + identity.actor))?.value
  return verified(password) && identity.credentialId === password.credentialId
}

function verifiedMailbox(password) {
  return Number.isSafeInteger(password?.verifiedAt) && password.verifiedAt > 0
}

function verified(password) {
  return verifiedMailbox(password) && !Object.hasOwn(password, 'recoveryRequired') && !!password.hash &&
    typeof password.credentialId === 'string' && password.credentialId.length > 0
}

export async function emailLogin(db, req, identity, data, mail = delivery(), waitUntil) {
  const { password, code } = data
  const action = data.action ?? (data.register === true ? 'create' : data.register === false ? 'login' : '')
  const completing = ['register', 'reset'].includes(action)
  if (!completing && !['login', 'create', 'recover'].includes(action)) return { status: 400 }
  if (action !== 'recover' && (typeof password !== 'string' || password.length < 12 || password.length > 256))
    return { status: 400 }
  if (completing && (typeof code !== 'string' || !/^[0-9]{8}$/.test(code))) return { status: 400 }

  const { actor, email } = identity
  const key = 'password:' + actor
  // A successful two-step sign-up consumes one request from each budget.
  // Code checks share a budget across purposes, in addition to the per-code cap.
  if (!await allowed(db, actor, req, completing ? 'code' : null)) return limited
  const record = await db.get(key)
  const prior = record?.value
  const success = credentialId => ({ identity: { ...identity, name: email.split('@')[0].slice(0, 64), credentialId } })

  if (action === 'login') {
    const hash = await hashPassword(password, prior?.salt || randomBytes(24).toString('hex'))
    if (!verified(prior) || !timingSafeEqual(hash, Buffer.from(prior.hash, 'hex'))) return invalid
    const result = success(prior.credentialId)
    return await credentialCurrent(db, result.identity) ? result : invalid
  }
  if (!mail) return unavailable
  if (!completing) {
    const purpose = action === 'recover' ? 'reset' : 'register'
    if (!await allowed(db, actor, req, purpose)) return limited
    const accepted = { status: 202, step: purpose }
    // Hosted recovery has the same synchronous work for every address. The
    // response never waits for a provider request or reveals its result.
    const issue = () => issueCode(db, key, record, mail, { actor, email, password, purpose })
    if (purpose === 'reset' && waitUntil) {
      waitUntil(issue().catch(() => console.error('Hall Pass recovery unavailable')))
      return accepted
    }
    return issue()
  }

  const challenge = prior?.challenge
  if (!challenge || challenge.purpose !== action || !eligible(action, prior)) return invalid
  if (challenge.expiresAt <= Date.now() || challenge.attempts >= 5) {
    const credential = { ...prior }
    delete credential.challenge
    // A reset retains the existing credential or restored mailbox reservation.
    await db.cas(key, record.version, action === 'reset' ? credential : null)
    return invalid
  }
  const expected = proof(mail.key, actor, action, challenge.nonce, code, password)
  if (!timingSafeEqual(expected, Buffer.from(challenge.proof, 'hex'))) {
    // Concurrent mistakes count independently, but never against a resend.
    await db.update(key, value => {
      const active = value?.challenge
      if (active?.nonce !== challenge.nonce || active.attempts >= 5) return db.unchanged
      return { ...value, challenge: { ...active, attempts: active.attempts + 1 } }
    })
    return invalid
  }

  // Consume the proof, install the password and rotate grants in a single
  // versioned write. Never retry with the version of a different challenge.
  const salt = randomBytes(24).toString('hex')
  const hash = (await hashPassword(password, salt)).toString('hex')
  const credentialId = randomBytes(24).toString('hex')
  if (challenge.expiresAt <= Date.now() ||
      !await db.cas(key, record.version, { salt, hash, credentialId, verifiedAt: prior.verifiedAt || Date.now() }))
    return invalid
  return action === 'reset' ? { status: 200, reset: true } : success(credentialId)
}

function eligible(purpose, prior) {
  // Only a pending registration may be replaced by another signup request.
  // Restored accounts have a verified mailbox but no usable password or grant.
  if (purpose === 'register')
    return !prior || (prior.challenge?.purpose === 'register' && Object.keys(prior).length === 1)
  return verified(prior) || (verifiedMailbox(prior) && prior.recoveryRequired === true &&
    Object.keys(prior).every(key => ['verifiedAt', 'recoveryRequired', 'challenge'].includes(key)))
}

async function issueCode(db, key, record, mail, { actor, email, password, purpose }) {
  const prior = record?.value
  const accepted = { status: 202, step: purpose }
  if (!eligible(purpose, prior)) return accepted
  const digits = String(randomInt(100000000)).padStart(8, '0')
  const nonce = randomBytes(16).toString('hex')
  const challenge = {
    purpose, nonce, attempts: 0, expiresAt: Date.now() + lifetime,
    proof: proof(mail.key, actor, purpose, nonce, digits, password).toString('hex'),
  }
  if (!await db.cas(key, record?.version ?? 0, { ...prior, challenge })) {
    // Another request won. Keep reset responses uniform, and never replace
    // a credential using a password checked against an older version.
    return purpose === 'reset' ? accepted : { status: 409 }
  }
  try {
    await mail.send({email, purpose, code: digits})
  } catch {
    // Never undo a newer request, or disclose mailbox eligibility on recovery.
    await db.cas(key, (record?.version ?? 0) + 1, prior ?? null)
    console.error('Hall Pass email delivery failed')
    if (purpose !== 'reset') return unavailable
  }
  return accepted
}
