import { getMigrations } from 'better-auth/db/migration'
import { db, auth } from './accounts.js'
if (!process.env.DATABASE_URL || !process.env.BETTER_AUTH_SECRET)
  throw Error('Missing authentication configuration')
try {
  const plan = await getMigrations(auth.options)
  await plan.runMigrations()
  await db.query(`CREATE TABLE IF NOT EXISTS access_requests (
    email text PRIMARY KEY, interest text NOT NULL, created_at timestamptz NOT NULL DEFAULT now()
  );
  CREATE TABLE IF NOT EXISTS access_limits (
    bucket text PRIMARY KEY, attempts integer NOT NULL, expires_at timestamptz NOT NULL
  )`)
} finally {
  await db.end()
}
