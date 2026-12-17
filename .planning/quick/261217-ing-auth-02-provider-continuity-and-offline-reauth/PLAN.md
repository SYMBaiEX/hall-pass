---
phase: quick
plan: 261217-ing
type: execute
wave: 1
depends_on: []
autonomous: true
files_modified:
  - website/server/auth.js
  - website/server/providers.js
  - website/server/email.js
  - website/api/portal.js
  - website/server/auth.test.js
  - website/server/direct.test.js
  - website/server/db.test.js
  - website/sign-in.js
  - website/shell.js
  - website/cloud.js
  - website/workspace.js
  - website/delete-account.js
  - scripts/test-cloud-client.cjs
  - src/cloud/transport.rs
  - src/ui/cloud.rs
  - docs/CLOUD.md
  - docs/PRODUCTION-READINESS.md
  - .planning/STATE.md
requirements: [AUTH-02]
must_haves:
  artifacts:
    - path: "website/server/auth.js"
      contains: "resume"
    - path: "website/api/portal.js"
      contains: "provider"
    - path: "website/sign-in.js"
      contains: "resume"
    - path: "src/cloud/transport.rs"
      contains: "provider"
---

# AUTH-02 · Account identity, provider continuity and offline reauthentication

## BMAD user story

As a learner who uses Mac and the browser, I want to see which account holds my work and reconnect to it after a session ends so that I can finish offline edits without sending them to the wrong profile.

## Starting evidence

- The [production backlog](../../../docs/PRODUCTION-READINESS.md#auth-02) requires separate identities even when two methods share an email address. AUTH-01 introduced credential rotation without changing actor IDs.
- The gateway returns actor, display name, email and expiry. The initial signed-in page and native exchange need the same sign-in method information. Older grants can lack this field.
- The browser stores operations in actor-specific IndexedDB databases. A failed sign-in can stop polling. Returning to a tab can redirect to the homepage. The WebGPU workspace calls the same sign-out function as the HTML reader but skips its profile markup.
- The Mac stores drafts and outbox operations by actor. Expiry can clear the Keychain item. Sign-in loads an account snapshot while the current editor can still be changing. A same-actor return must preserve those edits.

## Acceptance criteria

1. Derive the sign-in method from authenticated identity. Propagate `provider` consistently through private sessions, account details, hosted page metadata and Mac exchange. Support Google, GitHub, email and OIDC. Represent legacy or unrecognized methods honestly when the original method cannot be determined.
2. Identify the active account and method before merging local progress, signing out or deleting an account. Give learners a way to find and return to the original profile. A matching email alone must never link providers or transfer edits. A deliberate switch keeps separate progress, drafts and queues.
3. Resume through `/api/auth/login` with the expected actor in `resume` and the method in `method`. Preserve browser destinations and native loopback state and PKCE. The gateway must verify the authenticated actor before issuing a resumed session or handoff. Client-side checks must also protect the active partition. An ordinary sign-in remains available for intentional switches.
4. Expiry, revocation, a different account, cancelled consent and a lost callback must leave the previous work recoverable. Keep the retry action reachable. A successful same-actor return resumes pending edits, including work saved during sign-in, without replaying acknowledged work or silently importing device-local data.
5. Exercise both browser entry points, native transport and profile state, and the SpacetimeDB boundary. Record the difference between local evidence and any outstanding hosted or installed-client checks.

## GSD work sequence

<task type="auto">
  <name>Bind resumed sessions to the original learner</name>
  <files>website/server/auth.js, website/server/providers.js, website/server/email.js, website/api/portal.js, website/server/direct.test.js, website/server/auth.test.js, website/server/db.test.js</files>
  <action>Preserve actor derivation and private session storage. Carry validated provider metadata and expected identity through browser callbacks and native handoff. Retain revocation and account deletion checks. Compare two methods sharing an email and two different accounts using one method.</action>
  <verify><automated>npm test --prefix website</automated></verify>
  <done>Wrong-account resume issues no replacement grant. New and legacy sessions retain stable identity. A disposable local SpacetimeDB check verifies actor isolation and recovery.</done>
</task>
<task type="auto">
  <name>Reconnect the reader and workspace without crossing partitions</name>
  <files>website/sign-in.js, website/shell.js, website/cloud.js, website/workspace.js, website/delete-account.js, scripts/test-cloud-client.cjs</files>
  <action>Show the current method and provide a same-account retry. Preserve return paths through cancellation and retry. Keep pending work in actor-scoped storage through expiration, a tab switching accounts and an explicit sign-out. Confirm account identity at destructive actions.</action>
  <verify><automated>npm run cloud:test</automated></verify>
  <done>A browser can recover a queued change after interrupted sign-in. Selecting a different method cannot apply that change to another actor. Confirm browser flow and destination handling with local fixtures.</done>
</task>
<task type="auto">
  <name>Resume Mac sync in place and record parity evidence</name>
  <files>src/cloud/transport.rs, src/ui/cloud.rs, docs/CLOUD.md, docs/PRODUCTION-READINESS.md, .planning/STATE.md</files>
  <action>Maintain account context through Keychain expiry and rejected sync. Verify the expected actor before replacing credentials. Preserve drafts, queued operations and edits made during sign-in. Require an explicit merge choice and handle a lost browser return. Record remaining rollout checks.</action>
  <verify><automated>cargo test --release --offline --locked</automated></verify>
  <done>Mac retries preserve the original profile and queue. Tests distinguish same-account reauthentication from a fresh account switch. Record local verification and any untested release paths in SUMMARY.md.</done>
</task>

## Code Review

### 2026-12-17

BMAD reviewed the scoped change against AUTH-02. 0 decisions, 20 patches, 0 deferred findings, 2 rejections.

- [x] [Review][Patch] F1 Preserve the editor on expired OIDC navigation and exercise the redirect in a browser. Full navigation loses unsaved input. [`website/shell.js:893`]
- [x] [Review][Patch] F2 Scan before a forced identity check. Edits made while paused otherwise stay outside the queue until sign-in. [`website/cloud.js:702`]
- [x] [Review][Patch] F3 Let one client check the account on visibility. Two responses can disagree and restore a stale prompt. [`website/shell.js:303`]
- [x] [Review][Patch] F4 Provide a resume URL while the identity module is unavailable. Without one the learner can only retry sync. [`website/shell.js:237`]
- [x] [Review][Patch] F5 Propagate the remembered method to the page so the workspace and account menu agree. [`website/shell.js:238`]
- [x] [Review][Patch] F6 Restart the interrupted catalog read after reauthentication. Otherwise the workspace can stay on its error screen. [`website/workspace.js:240`]
- [x] [Review][Patch] F7 Distinguish confirmation errors from account changes to show the right next step. [`website/delete-account.js:64`]
- [x] [Review][Patch] F8 Separate declined consent from provider errors. A failed service should not be described as cancellation. [`website/server/auth.js:348`]
- [x] [Review][Patch] F9 Retry a failed legacy method lookup on a later poll. A temporary failure can otherwise hide the method for the session. [`src/ui/cloud.rs:481`]
- [x] [Review][Patch] F10 Guard pending sign-out and clear confirmation. A repeated click can hide resume controls after sign-out. [`src/ui/cloud.rs:1195`]
- [x] [Review][Patch] F11 Keep hints for profiles with queued work when more than four accounts have signed in. An older draft can be hard to locate. [`website/identity.js:40`]
- [x] [Review][Patch] F12 Cache the new dependency on worker upgrade. An older download may otherwise lose workspace startup offline. [`website/offline-worker.js:474`]
- [x] [Review][Patch] F13 Keep a forced retry after tab contention and test automatic recovery on reconnect. The retry can otherwise exit while paused. [`website/cloud.js:691`]
- [x] [Review][Patch] F14 Show restart guidance when callback binding is lost. A new unbound sign-in cannot complete the original request. [`website/server/auth.js:345`]
- [x] [Review][Patch] F15 Identify the active local editor when a failed save delays switching. Showing just the destination is misleading. [`src/ui/cloud.rs:1195`]
- [x] [Review][Patch] F16 Test typed expiry through the Mac pause transition. Matching an error string alone misses failures to enter reauthentication. [`src/ui/cloud.rs:785`]
- [x] [Review][Patch] F17 Cover actor-scoped sign-out across tabs. A broadcast to the wrong tab could interrupt another learner. [`scripts/test-account.cjs:172`]
- [x] [Review][Patch] F18 Follow a queued catalog draft through web and native gateway sessions on local SpacetimeDB. Separate tests do not prove shared persistence. Record outstanding app and hosted checks. [`website/server/db.test.js:243`]
- [x] [Review][Patch] F19 Avoid reopening SQLite on the UI thread at sign-out. A queue recount can block the interface. [`src/ui/cloud.rs:631`]
- [x] [Review][Patch] F20 Use neutral browser handoff copy. Mac still needs to verify the exchange before reporting success. [`src/cloud/transport.rs:603`]

#### Rejected

- low · Reject a new inactive Mac hint manager. It adds settings and persistence for a rare case and removes a way to rediscover separate saved profiles.
- false · The workflow artifacts are present under .planning/quick. The scoped source diff intentionally omitted them.
