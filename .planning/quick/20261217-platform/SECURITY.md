# SEC-01 · Delivery and service boundaries

17 December 2026 · [Release controls](../../../docs/SECURITY-DELIVERY.md) · [Readiness](../../../docs/PRODUCTION-READINESS.md#sec-01)

## Evidence

- An isolated build using `npm test --prefix website` passed 68 tests. The nine opt-in database checks require the separate database gate. No production sign-in was used.
- A separate production-mode build with synthetic configuration indexed 919 lessons and passed the distribution check for 1,052 private entries. The archive builder now classifies workspace files before packaging, checks the protected routes and rejects unchanged public copies even under a renamed asset.
- Seven Python tests covered public and private output, Mac binaries, synthetic credential canaries, key material, nested archive content, missing protected files, symlinks and route policy. The checked Mac bundle at `/Applications/Hall Pass.app` passed across 2,506 files. This run checked the installed binary. Future Mac packaging invokes the check before signing.
- Four new JavaScript tests covered the deployment targets, service origin restrictions, runner redirect policy and private response headers. The eight runner tests also passed. Local runner tests do not establish production sandbox isolation.
- Website tests and the synthetic artifact tests run in the GitHub workflow. No live credentials, grants or deployments were changed in this task.

## Remaining release evidence

Confirm signing and provider administrators, the actual delegated production identity and publisher custody, and recovery access. The artifact checks cover literal material available at build time. No live values were pulled for the isolated build. An operator must still confirm the deployed configuration and distribution results. Keep SEC-01 open until these operational checks and the remaining independent controls are reviewed.
