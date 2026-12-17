# Hall Pass 0.1.22 · 17 December 2026

[Release plan](PLAN.md) · [Expansion checks](../../../docs/PRODUCTION-READINESS.md#expansion) · [Runbook](../../../docs/RELEASE-OPERATIONS.md)

## Release scope

The [release commit](https://github.com/SYMBaiEX/hall-pass/commit/5607c47cbba487fd895ce73b02f907416bc52090) includes the [platform changes](../20261217-platform/SUMMARY.md). The final navigation rules below supersede the earlier candidate. Maincloud updated hall-pass-labs-prod with deletion disabled. The live schema includes hp_study_snapshot, hp_restore_study, hp_actor_get and hp_actor_cas. No production restore was attempted.

## Production verification

The [release suite](../../../scripts/check-release.sh) and [GitHub checks](https://github.com/SYMBaiEX/hall-pass/actions/runs/50185915273) passed. Both Wasm comparisons and strict Clippy passed. The local run included 70 site checks, seven distribution tests, 115 cloud checks, six device and reader checks, an encrypted recovery drill, and nine isolated database checks. GSD verified the three tasks and artifacts in the plan.

- GitHub marked [v0.1.22](https://github.com/SYMBaiEX/hall-pass/releases/tag/v0.1.22) latest. All five asset digests matched the local files. The downloaded latest Sparkle feed matched byte for byte and verified with the pinned key.
- Promoted deployment `dpl_AeeZndRmv6JjfTVvUqiLqL9Ws2JN` to [hallpasslabs.com](https://hallpasslabs.com). The production host served matching HTML, script, shader, worker, guide Wasm and style assets. The gateway reported hosted direct authentication and SpacetimeDB enabled. The five-minute monitor reported no alerts after promotion.
- Live Chrome checks at 1440 and 390 pixels covered all six companions, continuity between routes, menu directories, standalone product pages, previews, both interactive examples, sign-in and recovery entry points. No live user credentials or email requests were needed.
- The two timing fixes after signing changed only tests. The signed application uses the same runtime code. Its bundled source reference predates those fixture changes and final operator documentation.

## Acceptance scenarios

- **Resume work offline.** Mac-first and browser-first tests used a local identity provider, SQLite, Chrome and a disposable SpacetimeDB host on one Mac. Both orders ended with the same draft, next lesson, goal, XP, star, rank, quest and medal state. The transport fixtures now read the entire request before closing the connection. The 401 and sync-hold cases passed 50 consecutive paired runs.
- **Recover a learner.** The Maincloud test passed five checks, including an isolated logical restore with two synthetic actors, a later deletion and a pending replay. Integrity validation finished in 2.254 seconds for this fixture. Both temporary databases were removed. The separate local encrypted restore test covered trusted receipts, missing or stale files and deletion reconciliation.
- **Choose a companion.** The desktop toolbar aligns the six companions with four controls. Narrow layouts use two rows. Chrome covered live animation, a fallback without WebGL, and reduced motion. History checks wait for the new main element before asserting the sidebar and the persistent guide.
- **Navigate public pages.** Learn and Resources have separate directories. Nested posts retain Field notes. Product pages, including Companions, Mac app and Pricing, remain standalone. 23 routes at eight widths passed 184 layout checks.
- **Try a lesson.** Changing 12° to 15° with the steppers closes the 24-circle drawing and unlocks the orbit action. The teacher sample compares a first answer to explanations with units or steps. Mac previews loop while visible and respect the page motion setting. Each of the three scroll panels eased to zero tilt at a constant perspective across five sampled positions. One horizon extends beneath the footer.
- **Install on Apple silicon.** Apple accepted the ZIP and DMG. Gatekeeper accepted the extracted build 25. Its built-in course checks ran across all eight paths. The installer check mounted the DMG, verified the Applications shortcut and checked signatures, timestamps and hardened runtime for the app and 76 nested binaries.

## Remaining evidence

Keep the expansion gates open for independent backup storage and ongoing deletion receipts, operator access and custody, external paging, policy review, and two physical devices. A hosted synthetic restore does not establish a provider recovery objective. The supervised monitor can now distinguish retries, throttling and rejected edits, require acknowledged writes for recovery and escalate persistent incidents. Its local tests cannot prove unattended response.
