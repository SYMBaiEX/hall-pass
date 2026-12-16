import { betterAuth } from 'better-auth'
import { Pool } from 'pg'

export const origin = 'https://hallpasslabs.com'
export const db = new Pool({
  connectionString: process.env.DATABASE_URL?.replace('sslmode=require', 'sslmode=verify-full'),
  max: 4,
  connectionTimeoutMillis: 8000,
  idleTimeoutMillis: 10000,
})
const socialProviders = {}
for (const name of ['google', 'github', 'facebook']) {
  const key = 'HALL_PASS_' + name.toUpperCase()
  const clientId = process.env[key + '_CLIENT_ID']?.trim()
  const clientSecret = process.env[key + '_CLIENT_SECRET']?.trim()
  if (clientId && clientSecret) socialProviders[name] = { clientId, clientSecret }
}
export const providers = Object.keys(socialProviders)
export const auth = betterAuth({
  appName: 'Hall Pass Labs',
  baseURL: origin,
  database: db,
  secret: process.env.BETTER_AUTH_SECRET,
  socialProviders,
  emailAndPassword: { enabled: true, minPasswordLength: 12, maxPasswordLength: 128 },
  account: {
    accountLinking: { enabled: true, requireLocalEmailVerified: true, trustedProviders: [] },
    encryptOAuthTokens: true,
  },
  user: {
    deleteUser: {
      enabled: true,
      async beforeDelete(user) {
        if (user.emailVerified)
          await db.query('DELETE FROM access_requests WHERE email=$1', [user.email.toLowerCase()])
      },
    },
  },
  session: { freshAge: 600, expiresIn: 60 * 60 * 8, disableSessionRefresh: true },
  advanced: {
    useSecureCookies: true,
    ipAddress: { ipAddressHeaders: ['x-vercel-forwarded-for', 'x-real-ip'] },
  },
  rateLimit: { enabled: true, storage: 'database' },
  onAPIError: { errorURL: origin + '/?signin=error' },
})
