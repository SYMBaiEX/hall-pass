---
phase: quick
plan: 261217-i5f
date: 2026-12-17
requirements: [AUTH-01]
status: local-verification-passed
---

# AUTH-01 · Email verification and password recovery

**Local checks passed.** [AUTH-01](../../../docs/PRODUCTION-READINESS.md#auth-01) stays open pending hosted acceptance. No production deployment or real email delivery took place.

## Behavior

- New password accounts require a mailbox code before the gateway installs a password or issues a session. The private SpacetimeDB record stores a keyed proof.
- Existing password users verify with their original password and a code. Their account identifier stays stable. A previously unverified account with a forgotten password needs a separate support decision. Google and GitHub remain separate.
- Recovery uses eight-digit, ten-minute codes for verified password accounts. The hosted response does not wait for email delivery. A successful resend replaces the old proof. On provider failure the gateway conditionally restores the previous record.
- A reset consumes the proof, changes the password and rotates the credential ID in one conditional write. Existing sessions and pending Mac exchanges become unusable. The module checks the ID again before committing protected writes or account deletion.
- Mac continues to use the shared browser form. A new build allows fifteen minutes for the callback and handles partial HTTP requests. A rejected sync explains how to sign in again. The web form preserves the requested destination.

## Evidence

| Check | Observed result |
| --- | --- |
| Website suite | 52 passed, four database cases run separately |
| Disposable local SpacetimeDB | All four cases passed in both portal and direct modes. The local owner called the portal procedure. Hosted delegation remains untested. |
| Existing learner | A synthetic legacy profile retained goal 7 after verification. The earlier session could no longer delete the account. |
| New learner | Two concurrent resets produced one success. The old browser could not commit a profile change and the old Mac grant could not delete the account. Fresh browser and Mac exchanges returned the original actor. The Mac read goal 5. |
| Browser and gateway | Playwright drove both callback modes with the gateway, an in-memory store and captured mail. Legacy form transitions and transient errors used simulated responses. The Mac callback URL and PKCE exchange were checked separately from the native listener. |
| Cloud verification | 87 Node checks passed, 14 Rust checks passed and one opt-in Rust case was ignored. Includes overlap with other suites. |
| Rust release suite | 204 passed and 12 ignored. Strict release Clippy with visual tests and formatting passed. The split HTTP callback test passed five further runs. |
| Public site and entry | Navigation, sign-in and refresh passed at 1440, 390 and 320 pixels, including reduced motion at 320. Workspace entry passed. |
| Mail setup | Stubbed provider request and rejection passed. A production-mode build with the proof key omitted stopped before replacing public files. |
| Process | GSD validated three tasks and four artifacts. BMAD automatic build halted at its clean-tree check due to earlier audit changes. The scoped [story and review](PLAN.md) recorded 17 follow-ups, addressed locally. |

## Release evidence still required

Follow the [release order](../../../docs/CLOUD.md#release-order). Configure Resend and the independent code key. Confirm delivery and resend with an authorized inbox. Exercise the installed Mac app, Keychain, hosted gateway and delegated database together. Verify a queued offline edit survives reset and fresh login on both clients. Confirm operational handling of unverified accounts with lost passwords. DATA-01 tracks physical cleanup of abandoned challenges, counters and delivery records.
