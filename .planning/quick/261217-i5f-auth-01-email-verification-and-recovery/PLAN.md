---
phase: quick
plan: 261217-i5f
type: execute
wave: 1
depends_on: []
autonomous: true
files_modified:
  - website/server/email.js
  - website/server/auth.js
  - website/server/providers.js
  - website/server/direct.test.js
  - website/server/auth-fixture.js
  - website/server/db.test.js
  - website/api/portal.js
  - website/sign-in.html
  - website/sign-in.js
  - website/orbit/chrome.css
  - website/privacy.html
  - website/sync.sh
  - website/package.json
  - website/package-lock.json
  - services/spacetime/src/lib.rs
  - src/cloud/transport.rs
  - scripts/test-email-flow.cjs
  - package.json
  - .github/workflows/checks.yml
  - docs/CLOUD.md
  - docs/CLOUD-PRIVACY.md
  - docs/PRODUCTION-READINESS.md
  - .planning/STATE.md
requirements: [AUTH-01]
must_haves:
  artifacts:
    - path: "website/sign-in.js"
      contains: "reset"
    - path: "website/server/auth.js"
      contains: "credentialCurrent"
    - path: "website/server/email.js"
      contains: "credentialId"
    - path: "services/spacetime/src/lib.rs"
      contains: "credentialId"
---

# AUTH-01 · Email verification and password recovery

## BMAD user story

As a learner using a Hall Pass password, I want to verify my email and recover my account from Mac or the web so I can continue studying with my original progress.

## Acceptance criteria

- A new registration creates no password account or session until the learner supplies a valid emailed code. An existing unverified learner must prove both the current password and mailbox ownership. Verification preserves the actor and saved progress.
- Recovery requests give the same public response for unknown, unverified and verified addresses. Only verified password accounts receive reset codes. Wrong, expired, reused and wrong-purpose codes fail. Limit sends and guesses.
- One reset wins concurrent attempts. It replaces the password and rotates the credential ID in one SpacetimeDB compare-and-swap. Require fresh sign-in. Old passwords, cookies, Mac bearer tokens and pending Mac exchanges fail. Writes authorized before reset cannot commit afterward with stale credentials.
- Both clients use `/sign-in`. Preserve the web return path and Mac port, state and PKCE challenge through verification, recovery and fresh login. Both return to the same actor with the same progress. Keep provider accounts separate.

## GSD work sequence

<task type="auto">
  <name>Verify ownership and reset passwords</name>
  <files>website/server/email.js, website/server/auth.js, website/server/direct.test.js</files>
  <action>Test direct email flows with mocked delivery. Implement single-use codes, legacy verification and atomic reset against private records.</action>
  <verify><automated>node --test website/server/direct.test.js</automated></verify>
  <done>Prove verification, expiry, delivery failure, replay rejection and reset.</done>
</task>
<task type="auto">
  <name>Fence stale sessions during protected writes</name>
  <files>services/spacetime/src/lib.rs, website/server/db.test.js</files>
  <action>Check credential IDs in gateway sessions and Mac exchanges, then in the SpacetimeDB transaction that authorizes each protected write. Test a reset between authorization and commit.</action>
  <verify><automated>HP_DB_MODE=portal sh scripts/spacetime-local.sh test</automated></verify>
  <done>Prove one reset wins and the original actor retains progress.</done>
</task>
<task type="auto">
  <name>Verify shared sign-in and Mac callback</name>
  <files>website/sign-in.js, src/cloud/transport.rs, scripts/test-email-flow.cjs</files>
  <action>Exercise the shared form in web and Mac callback modes. Run focused gateway tests and a disposable local SpacetimeDB integration with seeded progress. Record results and any untested paths. Keep production and real mail delivery untouched.</action>
  <verify><automated>npm run cloud:test</automated></verify>
  <done>Both callback modes finish sign-in. Record the hosted acceptance gates.</done>
</task>

## Code Review

### 2026-12-17

BMAD reviewed the scoped change against AUTH-01. 0 decisions, 17 patches, 0 deferred findings, 0 rejections.

- [x] [Review][Patch] F1 Restore a usable previous proof on failed delivery. A failed resend otherwise strands the learner. [`website/server/email.js:103`]
- [x] [Review][Patch] F2 Handle competing sends explicitly. A lost conditional write can claim delivery. [`website/server/email.js:100`]
- [x] [Review][Patch] F3 Replace the delivery promise with conditional guidance and missing-mail steps. [`website/sign-in.js:41`]
- [x] [Review][Patch] F4 Give the retry window when throttled. A generic wait gives no useful duration. [`website/sign-in.js:156`]
- [x] [Review][Patch] F5 Explain the unverified account limit and how to keep existing work. An unknown password cannot be used for first verification. [`website/sign-in.js:39`]
- [x] [Review][Patch] F6 Discard expired proofs on use. Record unattended cleanup under DATA-01 because abandoned records have no further requests. [`website/server/email.js:114`]
- [x] [Review][Patch] F7 Exercise live code replacement independently of expiry. The old test used only expired or exhausted codes. [`website/server/direct.test.js:139`]
- [x] [Review][Patch] F8 Add a deployment preflight and sender configuration. Missing settings disable verification. [`docs/CLOUD.md:86`]
- [x] [Review][Patch] F9 Run the browser through the gateway with valid Mac code and state in CI. Simulated handoffs can mask incompatibility. [`scripts/test-email-flow.cjs:19`]
- [x] [Review][Patch] F10 Check credential freshness after derivation. A reset during password hashing can otherwise hand out an unusable grant. [`website/server/email.js:86`]
- [x] [Review][Patch] F11 Offer sign-in after an account was verified but the session write failed. Replaying the code cannot recover it. [`website/server/auth.js:273`]
- [x] [Review][Patch] F12 Bound the email request so a stalled response releases the form. [`website/sign-in.js:115`]
- [x] [Review][Patch] F13 Test delayed loopback return and expiry and provide restart guidance. Resending cannot extend the native deadline. [`src/cloud/transport.rs:554`]
- [x] [Review][Patch] F14 Test failed delivery, retry, and original sign-in continuity. The original fixtures never rejected mail. [`website/server/direct.test.js:139`]
- [x] [Review][Patch] F15 Verify Mac session guidance with a loopback 401 response. Only the server rejection was tested. [`src/cloud/transport.rs:381`]
- [x] [Review][Patch] F16 Exercise Mac PKCE and web sessions with local SpacetimeDB and link scope and release evidence. Live delivery, installed Mac, and hosted rollout are separate checks. [`website/server/db.test.js:147`]
- [x] [Review][Patch] F17 Shared networks have a finite request budget. Separate the code entry and password budgets to avoid double charging each registration. [`website/server/email.js:38`]

#### Rejected

None.
