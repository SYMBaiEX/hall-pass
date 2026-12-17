# Hall Pass Labs

Hosted learners enter the [GPUI study desk](../web-gpui/README.md) at `/dashboard`. It uses the checked-in WebAssembly build under `website/gpui/`. The public landing page, sign-in, and HTML fallback at `/dashboard?classic=1` work without the GPUI runtime.

For SpacetimeAuth and cross-device sync, follow the [cloud setup guide](../docs/CLOUD.md). Run `npm run cloud:dev` from the repository root and open [the portal](http://127.0.0.1:7402/). The [classroom pilot](../platform/README.md) on port 7401 uses separate accounts.

- `website/public/` contains the [landing page](../docs/screens/web-home.png), standalone signal demo, pricing and privacy pages, and selected screenshots. The build replaces this directory to remove stale course files.
- `website/.study/` contains the lesson index, individual exercises, desktop tour, screenshots and test fixtures. Keep it outside any public file server. The local Rust service checks the session before sending study pages or data. The standalone dashboard fixture supports browser regression tests.
- The Vercel build generates a private `server/content.bin` archive and its `server/content.js` index for the Node function in `api/portal.js`. Keep this bundle private. The function checks the database session on each protected request. Signed-out readers see the demo and sign-in dialog. The public repository and offline Mac edition remain open.

## Public site

Run `sh website/sync.sh` from the repo root before previewing. The build inserts the shared navigation and footer from `frame.html` and `frame.py` into the marketing pages and generated journal. Edit the source pages, then rebuild. Run `node scripts/test-orbit.cjs` and `node scripts/test-workspace-entry.cjs` with Playwright and Chrome installed.

The silent H.264 clips in `films/` are web versions of the corresponding Mac captures in `docs/screens/`. They use 30 fps, CRF 20 and fast start. The Wisp hero is scaled to 560 × 350. Each poster comes from the one-second mark. The browser loads movies as they enter view and uses the posters until playback starts.

## Production

The Vercel project `hall-pass` serves [Hall Pass Labs](https://hallpasslabs.com) with root directory `website/`, access to shared files outside that directory, and production branch `main`. Run the deployment from the repository root. The separate `hall-pass-music` project serves the Spotify callback. Keep all credentials in Vercel.

See [Cloud setup](../docs/CLOUD.md) for the SpacetimeDB server, SpacetimeAuth client, and separate assessment runner. The hosted portal checks its own session against the private database before delivering study data. It does not read the old Neon tables. The local classroom pilot has its own fictional records and login flow.

Access requests record a normalized email and plan interest. They do not start a subscription or require manual approval for study.

Run `npm ci && npm test` from `website/` for signed-out checks. Run the authenticated tests using the disposable local identity provider in the cloud setup guide.

The HTML dashboard’s sidebar account menu opens `/profile` and `/settings`. The display name is part of the signed-in account. Weekly goals and reading size sync with the Mac app. Custom photos and focus duration stay in per-account browser storage. Run `node scripts/test-account.cjs` after building the site to check the menu and preferences with a local fixture.

Browser practice stores local marks and optional retries. Each subject opens through its first unfinished lesson. A changed exercise revision reopens that step. Record the check to unlock the next lesson. Code runs in the sandboxed browser worker. Simulations and writing structure use the shared Rust grader, and writing also requires a self-review against each criterion. A learner can save a draft or turn on automatic saving. On shared devices leave that option off and clear browser practice when finished. Drafts and retries are tied to the exercise revision. Checked responses and self-reviews are labeled separately. To test the mobile controls and the retry flow after generating the site, run `node scripts/test-dashboard.cjs`, `node scripts/test-pickers.cjs`, `node scripts/test-learn.cjs` and `node scripts/test-retries.cjs` with Playwright and Chrome installed. Run `node scripts/test-platform.cjs` after building the debug server to check the public demo, access controls, sign-in, lesson return and logout.

The [local classroom rehearsal](../classroom/README.md) runs separately from this public site. All solutions are public. The cloud lab checks a separate randomized Python milestone in an isolated runner. Local completions never confer verified credit. Hall Pass does not issue independently verified credentials.
