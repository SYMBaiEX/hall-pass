# Hall Pass Labs

Run `sh website/sync.sh` at the repository root, then follow the [local pilot instructions](../platform/README.md). Use [port 7401](http://127.0.0.1:7401/) for both the signed-out homepage and the study desk.

- `website/public/` contains the [landing page](../docs/screens/web-home.png), standalone signal demo, pricing and privacy pages, and selected screenshots. The build replaces this directory to remove stale course files.
- `website/.study/` contains the lesson index, individual exercises, desktop tour, screenshots and test fixtures. Keep it outside any public file server. The local Rust service checks the session before sending study pages or data. The standalone dashboard fixture supports browser regression tests.
- The Vercel build generates `server/content.js` for the Node function in `api/portal.js`. Keep this bundle private. The function checks the database session on each protected request. Signed-out readers see the demo and sign-in dialog. The public repository and offline Mac edition remain open.

## Production

The Vercel project `hall-pass` serves [Hall Pass Labs](https://hallpasslabs.com) with root directory `website/`, access to shared files outside that directory, and production branch `main`. Run the deployment from the repository root. The separate `hall-pass-music` project serves the Spotify callback. Keep all credentials in Vercel.

The production build requires `DATABASE_URL` for Neon Postgres and a stable random `BETTER_AUTH_SECRET`. It runs `server/migrate.js` to apply Better Auth migrations and create the access request tables. Social buttons appear when both `HALL_PASS_<PROVIDER>_CLIENT_ID` and `HALL_PASS_<PROVIDER>_CLIENT_SECRET` exist. Use GOOGLE or GITHUB, with callbacks at `https://hallpasslabs.com/api/auth/callback/<lowercase-provider>`. Use [account deletion](https://hallpasslabs.com/delete-account) as the public data deletion instructions URL. Deletion requires a session less than 10 minutes old and explicit confirmation. It removes linked accounts, sessions, the user record and any access request matching the verified email. Email registration uses passwords. It does not verify inbox ownership, provide password recovery or establish eligibility for a future student plan.

Access requests are expressions of interest. The production database stores one row per normalized email in `access_requests` with the first plan interest and request time. Review them in the private Neon SQL editor. There is no public read route, email automation, subscription billing or approval requirement for study. The local classroom server saves a test digest only.

Run `npm ci && npm test` from `website/` for signed-out checks. For the full test use a disposable local Postgres database. Set both `HALL_PASS_TEST_DATABASE_URL` and `DATABASE_URL` to its connection string, use a temporary random `BETTER_AUTH_SECRET`, then run `node server/migrate.js && npm test`.

The hosted sidebar account menu opens `/profile` and `/settings`. The display name is part of the signed-in account. Custom photos, weekly goals, focus duration and reading size use the same per-account browser storage as practice. Run `node scripts/test-account.cjs` after building the site to check the menu and preferences with a local fixture.

Browser practice stores local practice marks and optional retries. A learner can save a draft or turn on automatic saving. On shared devices leave that option off and clear browser practice when finished. Drafts and retries are tied to the exercise revision. Checked responses and self-reviews are labeled separately. To test the mobile controls and the retry flow after generating the site, run `node scripts/test-dashboard.cjs`, `node scripts/test-pickers.cjs`, `node scripts/test-learn.cjs` and `node scripts/test-retries.cjs` with Playwright and Chrome installed. Run `node scripts/test-platform.cjs` after building the debug server to check the public demo, access controls, sign-in, lesson return and logout.

The [local classroom rehearsal](../classroom/README.md) runs separately from this public site. All solutions are public. A future verified track would require a separate service with user accounts, fresh assessment tasks, server-side evaluation in isolated workers, independent review and signed, revocable credentials. Local completions must never confer verified credit. A potential subscription could cover assessment and hosted services while leaving the desktop app and curriculum free.
