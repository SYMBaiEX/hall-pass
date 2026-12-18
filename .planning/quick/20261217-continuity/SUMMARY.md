# Hall Pass continuity checks · December 17, 2026

[Plan](PLAN.md) · [Readiness backlog](../../../docs/PRODUCTION-READINESS.md) · [Release operations](../../../docs/RELEASE-OPERATIONS.md)

## Running in production

The [web deployment](https://vercel.com/symbiexs-projects/hall-pass/4LfgMCsCz6LFUHFZpo5NKjoVM8oz) uses worker `2026.12.17-cloud.5`. The staged gateway advertised hosted, direct and SpacetimeDB support. The production worker matched the candidate byte for byte. Chrome checks at 1440 and 390 pixels passed for the homepage, lessons, navigation, pricing and sign-in and recovery entry. The signed Mac release remains 0.1.22 (25). Native changes in this pass are QA instrumentation. The production database module is unchanged.

The Mac production monitor and watchdog run under launchd at four-minute and one-minute intervals. Repeat checks advanced their timestamps with no outstanding alerts. The external workflow checks the public gateway configuration, home page, offline worker, Wasm module and an aggregate signal from the monitor. [Initial dispatch](https://github.com/SYMBaiEX/hall-pass/actions/runs/50189843678) and [post-deployment dispatch](https://github.com/SYMBaiEX/hall-pass/actions/runs/50191485934) passed. GitHub has a 15-minute schedule. Operator receipt and acknowledgement outside the release Mac remain open. The external signal currently excludes production backup health.

## Recovery and sync evidence

- Hosted synthetic recovery exercised encrypted capture, independent journal refresh, subsequent edits, generation checks, isolated import and readback. Two full hosted recovery runs passed. The isolated restore and replay check retained the later write and excluded the deleted learner. The timed synthetic imports do not establish production recovery objectives.
- The [archive worker](../../../services/recovery/README.md) passed HTTP tests against two loopback object services. Changed records forced a fresh capture. Deletion reused the sealed study file with a later journal. A fresh destination excluded the deleted record. Missing or corrupt files, incorrect retention rules, overlapping writers, divergent receipts and unpinned later uploads failed closed. Two automated runs using launchd and the staged runtime passed outside the checkout with synthetic data.
- [Mac and Chrome replay](SYNC.md) passed locally and in two hosted runs, each with two disposable Maincloud databases and both reconnect orders. The combined run passed all seven checks in 176 seconds, including idle expiry and confirmed removal of both databases. After conflict resolution both clients retained the selected draft, 10 XP, one star and matching quests and medals. Separate instrumented native UI runs verified profile switches and restart. Two physical devices with the signed production app remain open.
- The Mac release check passed, including Wasm comparisons, strict Clippy, offline recovery and nine isolated database checks. Fourteen monitor and probe tests passed twice. [CI](https://github.com/SYMBaiEX/hall-pass/actions/runs/50191411295) includes synthetic storage and probe tests. GSD validated all three tasks and five artifacts.

## Remaining production acceptance

Independent live storage is pending approval. No live learner records were exported. The proposed 30-day study and 31-day journal expiration rules are implementation defaults. Confirm storage configuration, actual purge, independent receipts, separate key custody, verified scheduled readback and recovery from a clean operator host. Confirm provider recovery for identities and other records excluded from study snapshots. Measure loss and recovery time on representative data before committing to a service objective. Complete the physical replay matrix and confirm an off-device incident reaches an operator before closing the related P0s.
