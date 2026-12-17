import { createRemoteJWKSet, jwtVerify } from 'jose'
import { createHash, randomBytes, scrypt, timingSafeEqual } from 'node:crypto'
import { promisify } from 'node:util'

const derive = promisify(scrypt)
const googleKeys = createRemoteJWKSet(new URL('https://www.googleapis.com/oauth2/v3/certs'))
const providers = {
  google: ['https://accounts.google.com/o/oauth2/v2/auth', 'https://oauth2.googleapis.com/token', 'openid email profile'],
  github: ['https://github.com/login/oauth/authorize', 'https://github.com/login/oauth/access_token', 'read:user user:email'],
}
const digest = value => createHash('sha256').update(value).digest('hex')

function client(provider, origin) {
  if (!Object.hasOwn(providers, provider)) throw Error('Unknown provider')
  const prefix = 'HALL_PASS_' + provider.toUpperCase()
  const client_id = process.env[prefix + '_CLIENT_ID']?.trim()
  const client_secret = process.env[prefix + '_CLIENT_SECRET']?.trim()
  if (!client_id || !client_secret) throw Error('Provider unavailable')
  return { client_id, client_secret, redirect_uri: origin + '/api/auth/callback/' + provider }
}

export function authorize(provider, origin, state, nonce, challenge) {
  const { client_id, redirect_uri } = client(provider, origin)
  const [url, , scope] = providers[provider]
  const params = new URLSearchParams({ client_id, redirect_uri, scope, state, response_type: 'code',
    code_challenge: challenge, code_challenge_method: 'S256' })
  if (provider === 'google') {
    params.set('nonce', nonce)
    params.set('prompt', 'select_account')
  }
  return url + '?' + params
}

export async function identify(flow, code, origin, request = fetch) {
  const provider = flow.provider
  const settings = client(provider, origin)
  const res = await request(providers[provider][1], {
    method: 'POST', redirect: 'error', signal: AbortSignal.timeout(8000),
    headers: { accept: 'application/json' },
    body: new URLSearchParams({ ...settings, grant_type: 'authorization_code', code, code_verifier: flow.verifier }),
  })
  if (!res.ok) throw Error('Provider rejected code')
  const tokens = await res.json()
  if (provider === 'google') {
    const { payload } = await jwtVerify(tokens.id_token, googleKeys, {
      issuer: ['https://accounts.google.com', 'accounts.google.com'], audience: settings.client_id,
      algorithms: ['RS256'], requiredClaims: ['exp', 'sub', 'iat'],
    })
    if (payload.nonce !== flow.nonce || payload.email_verified !== true || !payload.sub ||
        (payload.azp && payload.azp !== settings.client_id)) throw Error('Invalid Google account')
    return { actor: digest('google:' + payload.sub), email: payload.email, name: payload.name }
  }
  if (!tokens.access_token) throw Error('GitHub authorization failed')
  async function github(path) {
    const response = await request('https://api.github.com/user' + path, {
      redirect: 'error', signal: AbortSignal.timeout(8000),
      headers: { authorization: 'Bearer ' + tokens.access_token, accept: 'application/vnd.github+json', 'user-agent': 'Hall-Pass-Labs' },
    })
    if (!response.ok) throw Error('GitHub account unavailable')
    return response.json()
  }
  const [user, addresses] = await Promise.all([github(''), github('/emails')])
  const email = addresses.find(a => a.primary && a.verified)?.email
  if (!email || !Number.isSafeInteger(user.id)) throw Error('Invalid GitHub account')
  return { actor: digest('github:' + user.id), email, name: user.name || user.login }
}

// Distinct namespaces prevent unverified addresses from claiming provider accounts.
export async function passwordIdentity(db, req, email, password, register) {
  const actor = digest('password:' + email)
  const ip = req.headers.get('x-vercel-forwarded-for')?.split(',')[0]?.trim() || 'local'
  const now = Date.now()
  const allowed = await Promise.all([digest('ip:' + ip), actor].map(async id => {
    const bucket = await db.update('login-limit:' + id, old =>
      old?.until > now ? { ...old, attempts: old.attempts + 1 } : { until: now + 600000, attempts: 1 })
    return bucket.attempts <= 12
  }))
  if (!allowed.every(Boolean)) return { limited: true }
  const key = 'password:' + actor
  const prior = (await db.get(key))?.value
  const salt = prior?.salt || randomBytes(24).toString('hex')
  const hash = await derive(password, salt, 64, { N: 32768, r: 8, p: 3, maxmem: 64 * 1024 * 1024 })
  if (register) {
    if (prior || !await db.cas(key, 0, { salt, hash: hash.toString('hex') })) return null
  } else if (!prior || !timingSafeEqual(hash, Buffer.from(prior.hash, 'hex'))) return null
  return { actor, email, name: email.split('@')[0].slice(0, 64) }
}
