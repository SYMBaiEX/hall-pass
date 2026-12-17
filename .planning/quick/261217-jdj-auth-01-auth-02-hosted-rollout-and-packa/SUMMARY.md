# AUTH-01 and AUTH-02 rollout · December 17, 2026

[BMAD scenarios and GSD tasks](PLAN.md) · [Readiness backlog](../../../docs/PRODUCTION-READINESS.md) · [Operating notes](../../../docs/CLOUD.md#release-order)

## Production

The release used a staged copy of the working tree based on 162e3b8, including uncommitted changes. The live deployment is [dpl_DMqWuCNW1FjaiJUjpKPtrtXJULDE](https://vercel.com/symbiexs-projects/hall-pass/DMqWuCNW1FjaiJUjpKPtrtXJULDE). The previous deployment lacks credential rotation checks. Keep those checks during any rollback.

- Updated hall-pass-labs-prod in place on Maincloud with deletion disabled. The migration plan had no table changes. The same Wasm passed in the isolated database. SHA-256 `b813c6854d3f58eb59fd1c2737150ac7652b2ce2f2c6a42998e4f8089b655a89`.
- Switched the mailer and privacy notice to Cloudflare Email Service. The credential is restricted to Email Sending Write on the sending account. The code proof key is independent. No DNS or inbound routing changes. A staged production signup returned 202 and a message reached the authorized Gmail alias in the inbox.
- Promoted at 20:15 UTC. The production sign-in JS, identity helper, offline worker and workspace Wasm were byte-identical to the staged sources. The public sign-in page returned 200, private dashboard and workspace redirected to sign-in, and unauthenticated identity and sync requests returned 401. Google and GitHub returned redirects with the expected callback URLs. Both temporary Vercel CLI automation credentials were revoked.
- The Gmail connector redacted the signup code. Inbox receipt was verified, but the production sign-up was not completed. Production password reset, authenticated writes and fresh cross-client reads remain unverified. The isolated results below use a different database.

## Isolated acceptance

The QA gateway ran on loopback with a dedicated delegated identity against a separate Maincloud database. No production identities were used in these checks. Mail delivery was simulated in memory. The private 0.1.19 build 21 package passed strict signature validation and scripts/offline.sh. Its UI copy used a separate bundle ID, ad hoc signature, home directory and Keychain origin. The public Mac download was unchanged.

- AUTH-01 · Registration and legacy verification preserved identity. Resend superseded the previous proof. Reuse of registration and reset proofs failed. The old password, browser session, Mac session and pending exchange were rejected after reset. Fresh login retained the actor. Recovery of an unverified legacy account returned the same generic acceptance with no mail.
- AUTH-02 · scripts/test-cloud-handoff.cjs and tests/cloud_portability.rs passed against hosted storage. Chrome recovered its offline goal from 5 to 3 after revocation. Native Keychain reauthentication replayed 4 from SQLite and Chrome read 4. The packaged app read 4, saved 6 while disconnected and relaunched offline with one pending operation. Reconnection acknowledged it once. A new server read showed goal 6 at cursor 4. Confirmed sign-out retained the original provider and profile hint.
- AUTH-01 and AUTH-02 · The QA package signed in to a second, email-based profile through its system browser. A password reset with simulated delivery revoked its previous session while the QA gateway was disconnected. Changing the weekly goal to 7 queued one edit. On reconnect the package prompted for sign-in and the browser pinned the email method and matching ID. Changing the goal to 6 while signing in and cancelling left both operations pending. The shared test rate limit returned 429. After the window expired, normal reauthentication with the new password acknowledged both unique operations. Repeated sync left cursor 2 unchanged and no pending edits. A fresh web login showed 6 days selected and the matching provider and ID on settings and the deletion screen. No deletion was submitted. Mac sign-out offered both saved profiles. The disposable database was removed after the check.

## Regression and remaining work

- `npm test --prefix website` passed 57 cases, including the Cloudflare delivery contract in website/server/direct.test.js. Five database cases were opt-in. They passed separately on localhost in direct and portal modes, including same-mailbox isolation and duplicate draft replay in website/server/db.test.js.
- `npm run cloud:test` passed both scripts/test-email-flow.cjs simulations, 95 Node cases and 14 Rust checks. The separate handoff exercised the opt-in native test.
- `node scripts/test-account.cjs` passed responsive settings, identity-bound retry, expiry and scoped sign-out. `node scripts/test-gpui-web.cjs` passed after the fixture waited for the first cloud attempt to settle before restoring the simulated session. This covered catalog expiry, in-place retry, exercise completion and draft persistence.
- `scripts/test-cloud-download.cjs` passed on the local test gateway at port 17402 with a disposable Chrome profile and the portal adapter. The browser opened the downloaded Wasm dashboard and catalog offline, reconnected and evicted the account cache on sign-out.
- Keep both items open. Remaining checks include real Google and GitHub consent and cancellation, a lost callback through the full Mac timeout, explicit merge choice, wrong-profile draft replay on the production reader and Wasm workspace, and production email recovery on the installed release. Decide on private support for unverified legacy learners who lost their password.
