// Use identical target checks for promotion and for every credentialed call.
const maincloud = 'https://maincloud.spacetimedb.com'
const productionDatabase = 'hall-pass-labs-prod'

function serviceOrigin(value, env) {
  let url
  try { url = new URL(value) } catch { throw Error('Missing or invalid service origin') }
  const local = !env.VERCEL && !env.VERCEL_ENV && url.hostname === '127.0.0.1' && url.port
  if ((url.protocol !== 'https:' && !(local && url.protocol === 'http:')) ||
      url.username || url.password || url.pathname !== '/' || url.search || url.hash)
    throw Error('Expected HTTPS service origin or local development host')
  return url.origin
}

export function databaseTarget(env = process.env) {
  const base = serviceOrigin(env.HP_DB_URL || 'http://127.0.0.1:3700', env)
  const name = env.HP_DB_NAME || 'hall-pass-local'
  if (!/^[a-z0-9][a-z0-9-]*$/.test(name)) throw Error('Invalid database name')
  if (env.VERCEL_ENV === 'production' && (base !== maincloud || name !== productionDatabase))
    throw Error('Expected the production Hall Pass database')
  if (env.VERCEL_ENV === 'preview' && name === productionDatabase)
    throw Error('Preview deployments require an isolated database')
  return base + '/v1/database/' + name
}

export function runnerTarget(env = process.env) {
  return new URL('/run', serviceOrigin(env.HP_RUNNER_URL, env))
}

export function verifyDeployment(env = process.env) {
  if (env.VERCEL_ENV !== 'production') return
  if (env.HP_AUTH_MODE !== 'direct' || (env.HP_ORIGIN && env.HP_ORIGIN !== 'https://hallpasslabs.com'))
    throw Error('Expected direct sign-in on the canonical Hall Pass origin')
  databaseTarget(env)
  for (const key of ['HP_DB_TOKEN', 'HALL_PASS_GOOGLE_CLIENT_ID', 'HALL_PASS_GOOGLE_CLIENT_SECRET',
    'HALL_PASS_GITHUB_CLIENT_ID', 'HALL_PASS_GITHUB_CLIENT_SECRET']) {
    if (!env[key]?.trim()) throw Error('Missing production configuration: ' + key)
  }
  if (env.HP_RUNNER_URL || env.HP_RUNNER_TOKEN) {
    runnerTarget(env)
    if (Buffer.byteLength(env.HP_RUNNER_TOKEN || '') < 32 || env.HP_RUNNER_TOKEN === env.HP_DB_TOKEN)
      throw Error('Runner requires a dedicated token')
  }
}
