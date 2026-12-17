---
phase: quick
plan: 261217-jdj
type: execute
wave: 1
depends_on: [261217-i5f, 261217-ing]
autonomous: true
files_modified:
  - .planning/quick/261217-jdj-auth-01-auth-02-hosted-rollout-and-packa/SUMMARY.md
  - .planning/STATE.md
  - docs/PRODUCTION-READINESS.md
must_haves:
  artifacts:
    - path: ".planning/quick/261217-jdj-auth-01-auth-02-hosted-rollout-and-packa/SUMMARY.md"
      contains: "AUTH-01"
    - path: ".planning/quick/261217-jdj-auth-01-auth-02-hosted-rollout-and-packa/SUMMARY.md"
      contains: "AUTH-02"
    - path: ".planning/STATE.md"
      contains: "261217-jdj"
requirements: [AUTH-01, AUTH-02]
---

# AUTH-01 and AUTH-02 · Hosted rollout and packaged Mac recovery

## BMAD user story

As a learner using Hall Pass on the web and Mac, I want to recover access after losing my password or connection and see each offline edit once on the original profile.

## Starting evidence and dependencies

- [AUTH-01](../261217-i5f-auth-01-email-verification-and-recovery/SUMMARY.md) and [AUTH-02](../261217-ing-auth-02-provider-continuity-and-offline-reauth/SUMMARY.md) passed locally. The native integration binary and simulated delivery leave the installed app and real inbox unverified.
- Follow the [release order](../../../docs/CLOUD.md#release-order). Production mail configuration is missing at intake. Verify a dedicated Cloudflare Email Sending credential, enabled sender and shared independent code key of at least 32 bytes before production rollout. Keep the build guard intact. Continue independent checks while any dependency is unavailable.
- Use authorized disposable learners, an isolated browser profile, and an isolated Mac account or empty test storage and Keychain slot. Preserve existing local data, publisher and portal identities, and hosted records. Keep inboxes, codes, credentials, callback URLs and learner data out of evidence.

## BMAD acceptance scenarios

1. **Hosted candidate.** Given a compatible module on Maincloud and configured server secrets, deploy the matching gateway and web assets. Confirm the canonical site serves this revision, a delegated portal write survives a fresh read, and clients without provider opt-in retain the legacy response shape.
2. **AUTH-01.** Given new and legacy test learners, verify actual delivery, resend invalidation, expiry, attempt limits and single use. Require the original password for legacy verification. Check generic recovery responses for ineligible accounts. After reset, reject the old password, browser and Mac sessions and pending exchange. Fresh sign-in restores the same account, goal, progress and queued work. Record the support decision or open question for a lost unverified password.
3. **AUTH-02.** Given distinct email, Google and GitHub profiles sharing a mailbox, compare sign-in methods and ID hints on both clients. Check the original profile remains discoverable after switching. Cancel consent, lose a browser return and exercise Mac timeout. Confirm sign-out, deletion confirmation and explicit local merge choice identify the active profile. Stop before deletion.
4. **Offline recovery.** Download the browser workspace, disconnect one client, edit a distinct draft and restart offline. Expire or revoke the session from the other client, reconnect and attempt the wrong profile. Confirm the queue survives and that profile remains unchanged. Retry with the original account, edit during sign-in, and verify one committed change per queued operation after retry and reload. Repeat from the other client. Cover the reader, Wasm workspace and packaged Mac UI.

## GSD work sequence

<task type="auto">
  <name>Check production dependencies and candidate provenance</name>
  <files>docs/CLOUD.md, services/spacetime/src/lib.rs, website/api/portal.js, scripts/package.sh</files>
  <action>Record the source revision, existing deployments and compatible recovery target. Check production variable presence without revealing values, direct OAuth callbacks, delegated portal access and mail readiness. Prepare and verify a matching signed Mac candidate separately from public distribution. Use disposable fixtures for local checks.</action>
  <verify><automated>npm test --prefix website &amp;&amp; npm run cloud:test</automated></verify>
  <done>Record test outcomes, package identity, signature status and the rollout decision. If a prerequisite fails, identify the blocked steps and continue independent verification.</done>
</task>
<task type="auto">
  <name>Roll out the module, gateway and web client in order</name>
  <files>services/spacetime/src/lib.rs, website/api/portal.js, website/sign-in.js, website/identity.js, website/offline-worker.js</files>
  <action>After preflight, verify or publish the matching module on hall-pass-labs-prod without clearing data. Deploy the gateway and matching site together. Verify hallpasslabs.com, direct sign-in, worker upgrade, workspace Wasm and hosted persistence via the portal. Preserve credential rotation checks in any recovery deployment.</action>
  <verify><manual>Compare deployed revision and asset hashes with the candidate. Check a test learner write and fresh read through the canonical origin and confirm legacy client compatibility.</manual></verify>
  <done>Record module and deployment identifiers, origin and observed results or the precise blocker. Never infer hosted acceptance from a build.</done>
</task>
<task type="auto">
  <name>Verify hosted recovery on both clients and review the evidence</name>
  <files>.planning/quick/261217-jdj-auth-01-auth-02-hosted-rollout-and-packa/SUMMARY.md, .planning/STATE.md, docs/PRODUCTION-READINESS.md</files>
  <action>Run the BMAD scenarios on the hosted candidate and installed app with real authorized inboxes and consent. Record version, build, timestamps, queue counts, fresh reads and redacted outcomes by client. Separate local, hosted and packaged evidence. Review gaps against the production backlog.</action>
  <verify><manual>Check the same learner recovers work in both directions, the other learner remains unchanged and no acknowledged operation replays. Mark each scenario passed, failed or blocked with supporting evidence.</manual></verify>
  <done>Link the evidence and keep each requirement open until all its hosted, packaged and support criteria are met. Document any untested paths and the next dependency.</done>
</task>
