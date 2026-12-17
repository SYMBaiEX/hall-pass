---
phase: quick
plan: 261217-ing
date: 2026-12-17
requirements: [AUTH-02]
status: local-verification-passed
---

# AUTH-02 · Account identity and offline reauthentication

**Local verification passed.** [AUTH-02](../../../docs/PRODUCTION-READINESS.md#auth-02) stays open until the [hosted and installed-client checks](../../../docs/CLOUD.md#auth-02-rollout-and-acceptance) pass. No production deployment, real OAuth consent or real mail delivery took place.

## What changed

- The gateway records the verified method in private SpacetimeDB sessions. A resume request must match the original full account ID before the browser session or native grant is issued. Google, GitHub, email and SpacetimeAuth retain distinct identities. No linking by mailbox, schema migration or rewrite of stored study data is involved.
- Web and Mac show the method and the same eight-character ID. Old grants with insufficient information show “Original sign-in method” until a known method is available. The exchange and sync opt-in preserves compatibility with released Mac builds.
- Mac pauses on revoked or expired sessions, keeps the live draft through same-account login and offers remembered profiles after sign-out. Pending changes remain in the original SQLite partition. Switching from local study requires a choice before importing progress.
- Web keeps the original tab during sign-in, retries interrupted study reads and checks the account before resuming queued uploads. Profile changes and sign-out events stay scoped to the matching account. The classic reader and graphics workspace share the recovery flow. [Storage notes](../../../docs/CLOUD-PRIVACY.md#local-first-storage) describe the account hints that remain on a device.

## Verification

| Check | Result |
| --- | --- |
| Chrome and native Rust handoff | Passed with the local OIDC test provider and SpacetimeDB portal mode on an isolated development origin. Chrome changed the goal from 5 to 3 offline, lost its session, signed back in and synced. Mac read 3, queued 4 in SQLite, received a 401 after revocation, signed back in using the system browser and Keychain, drained the original operation and signed out. Chrome read 4. |
| Local SpacetimeDB | All five cases passed in both portal and direct modes. Synthetic GitHub and password accounts shared an email. The wrong session could neither sync the original draft nor sign out the other account. Uploading the same draft twice through the native exchange produced one change visible to a fresh browser session. The local owner exercised the portal procedure. |
| Website and cloud suites | 57 website tests passed with five database cases run separately. Both browser email flows, 95 cloud tests and 14 Rust integration checks passed. Provider tests included locally signed Google responses, GitHub fixtures and a loopback OIDC issuer. |
| Browser UI | Account settings, expired OIDC navigation, two-profile logout broadcasts, deletion confirmation, public navigation, workspace entry and the Wasm workspace passed. The workspace recovered from a 401 during catalog startup. An offline worker test upgraded an existing download. |
| Native checks | 209 release tests passed and 12 opt-in tests were ignored by default. The native session test was also run explicitly through the handoff. Formatting and strict release Clippy passed with visual tests enabled. |
| Workflow | [Story, acceptance criteria and review](PLAN.md) cover three GSD tasks. All four required artifacts passed verification. The BMAD review recorded 20 applied fixes, two rejections and no unresolved decisions. |

Run the handoff with the [local cloud setup](../../../docs/CLOUD.md#verification) on macOS. The script uses an isolated Chrome context, the Rust integration binary, a temporary SQLite directory and an empty Keychain slot for the loopback origin. It does not launch the packaged Mac UI. A hosted portal with delegated permissions, production OAuth clients, and the signed app remain separate release checks.
