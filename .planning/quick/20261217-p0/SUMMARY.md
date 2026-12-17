# Hall Pass platform and recovery · 17 December 2026

[Plan](PLAN.md) · [Data and rotation](DATA.md) · [Mac and web](NATIVE.md) · [Accessibility and disclosures](WEB.md) · [Readiness](../../../docs/PRODUCTION-READINESS.md) · [Operator procedures](../../../docs/RELEASE-OPERATIONS.md)

## Production

Published the session-scoped read procedure to hall-pass-labs-prod, promoted Vercel deployment `dpl_7DGWwR96h6hD8dSkcobSkXq7UYPj` and verified successful sync. At 22:37 UTC the final module removed generic portal access to learner rows. Both publishes used `--delete-data=never`. Schema inspection confirmed scoped reads and writes and no migration entry point. The final Wasm SHA-256 was `13e70b2717e6c9a946be5c5e1aa74b5234b6396614788edad001264af73fa0fc`.

The gateway still issues sessions. Inside the transaction, the database checks session expiry, deletion and credential generation and matches profile, sync and assessment keys to the authenticated actor. The generic path cannot change deletion markers. Account removal uses the authenticated transaction. If an otherwise valid request loses its session before the protected operation, the portal returns 401. The publisher retains administrative powers. No production keys were rotated.

An open client repeatedly submitted incompatible requests. Reloading restored sync. The updated web client stops timed retries on HTTP 400 and retains the original operation ID for replay. A signed-in sync request returned 200 after the strict publish. At 22:38 UTC the preceding five-minute production window had 19 sync requests, p95 138 ms, zero failures, invalid requests or denials. This window spans the rollout. No private payload was needed. The monitor reported the earlier incident and a synthetic macOS drill submitted one alert and one recovery. It runs on demand and does not establish unattended paging.

Public desktop and mobile checks passed for homepage, pricing, registration and recovery entry. The deployed worker reported `2026.12.17-cloud.3`, help and study guidelines loaded, and guest account options reported hosted, Spacetime and direct login enabled with no active session. Mac 0.1.21 (24) remains the supported native binary. Deep strict code signature verification passed and Gatekeeper accepted the installed notarized app. The package path check found the Python certifi CA bundle and no environment files, private key filenames, gateway implementation or source maps in either distribution. Filename checks alone cannot prove absence of embedded credentials.

## Verification

- `npm run check:release` passed on Mac. The initial Rust run passed 212 tests. Both Wasm comparisons, catalog comparison and strict Clippy passed. The website passed 64 tests, the cloud Node suite 112 and the release browser group five. Database contracts passed nine of nine on loopback. The focused portal and monitor checks also passed with the additional revoked-read and malformed-window assertions.
- `node scripts/check-maincloud.mjs --maincloud` passed all five checks on the final module and removed both disposable databases. Rotation, account deletion, cleanup and logical restore used synthetic records. The 2.14 s restore excludes provisioning and does not establish a provider recovery objective.
- The rollback test restored both reconnect orders against the session-aware gateway. The independent Chrome → Mac → Chrome test exercised cancellation, retry, Keychain, SQLite and replay. Neither check establishes a two-machine packaged UI run.
- BMAD scenarios are recorded in the linked reports. GSD plan structure and the three required artifacts passed verification.

## Remaining evidence

OPS-03 meets the local compatible-build rehearsal criterion. The backlog separates the remaining identity and accessibility journeys from provider recovery, access administration, human support and escalation. Keep broad hosted reliance on hold pending those checks. No legacy account recovery path is planned.
