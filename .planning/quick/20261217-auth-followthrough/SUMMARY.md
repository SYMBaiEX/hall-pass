# Account acceptance and open registration · 17 December 2026

[BMAD scenarios and GSD plan](PLAN.md) · [Readiness backlog](../../../docs/PRODUCTION-READINESS.md) · [Build 23 recovery and distribution](../20261217-mac20-auth-acceptance/SUMMARY.md)

## ACCESS-01 · Shipped

The owner chose open self-study registration. **Start studying** on the [homepage](https://hallpasslabs.com/) and [pricing page](https://hallpasslabs.com/pricing) leads to the shared [sign-in page](https://hallpasslabs.com/sign-in). It offers Google, GitHub and verified email. Signed-in learners see **Dashboard**, including after navigating within the public site. Mac still offers local study.

The optional **Get plan updates** form records an email and plan preference separately. Submitting it during an isolated SpacetimeDB session preserved the actor, profile, password and sync records. Invalid plan input returned 400. Public browser tests exercised a simulated student preference and signed-in navigation. Live smoke checks at 1440 and 390 pixels reached email registration and recovery from the public entry points and inspected all three plan choices without subscribing anyone.

## AUTH-02 · Live provider switching passed

Before the registration rollout, the production web app switched Google → GitHub → Google → GitHub using the owner's approved browser accounts. Both profiles showed synced status, distinct short IDs and the same IDs upon return. Browser history retained both methods.

An isolated copy of the packaged 0.1.20 build 23 executable used a separate bundle identity, home and Keychain origin. Google → GitHub → Resume Google returned through the browser and three real Mac exchanges. Both saved Mac method and ID pairs matched the web. The loopback QA adapter rejected sync requests with operations. All three exchanges, read-only syncs and sign-outs returned 200, with zero acknowledged study operations. This used two clients on one Mac.

Local checks cover same-mailbox isolation, queued replay, cancellation, the fifteen-minute callback deadline and the merge consent rule. The [earlier production run](../20261217-mac20-auth-acceptance/SUMMARY.md) exercised real email recovery with offline changes and simulated provider denial. Outstanding live evidence includes a provider consent cancellation, the visible Mac timeout and retry, and a merge decision with disposable queued changes. No personal study data was used for merge testing.

## AUTH-01 · Verified email only

The owner reported no pre-verification learners. The upgrade screen and action were retired. A hash-only record cannot log in, accept a mailbox reset, be overwritten by registration, or authorize a protected reducer write. No production learner data was deleted, rewritten or marked verified as part of this migration.

The earlier live reset verified delivery, the API, revocation and preservation of the profile. A fresh production request reached the disposable inbox, but its code was redacted and the form expired. The successful final button submission with production mail remains unverified.

After promotion the deployed sign-in HTML, sign-in script, identity script and access script matched the generated files byte for byte. Chrome exercised that markup and code locally with a synthetic mailbox, the gateway and isolated SpacetimeDB in portal mode. Web and Mac callback both passed registration, resend, **Reset password**, cleared secrets, revoked session and fresh sign-in to the same learner. This replay used no live email proof.

## Rollout and verification

- Staged [the Vercel build](https://vercel.com/symbiexs-projects/hall-pass/HHpx9WuWkbc1w5oStDxaTmHYPpah) and checked the public copy, sign-in script and hosted direct-auth options. Published the locally tested module to the existing Maincloud database with deletion disabled and an empty migration plan. Promoted the web build and verified the canonical domain resolved to that deployment.
- Module SHA-256 `891dc2495bc5a84b9fcf85e8b041623c5866545ebf2e010a4427d26d26deb913`. The Mac executable was unchanged. For rollback, retain the verified credential checks in both gateway and reducer.
- `npm test --prefix website` passed 57 tests. The five database tests skipped by default passed separately with `HP_DB_MODE=portal sh scripts/spacetime-local.sh test` on a fresh local test database.
- `npm run cloud:test` passed both browser paths, 95 Node checks, four portability tests and ten runner tests. The development identity-provider test remained opt-in.
- The native cloud suites passed 40 library and six UI tests. The Keychain round-trip and idle benchmark remained opt-in. The public shell passed at 1440, 390 and 320 pixels. Orbit passed desktop, mobile, WebGL fallback and reduced motion.
