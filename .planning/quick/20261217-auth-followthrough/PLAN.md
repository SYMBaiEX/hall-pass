---
phase: quick
plan: auth-followthrough
type: execute
wave: 1
autonomous: true
depends_on: [mac20-auth-acceptance]
requirements: [AUTH-01, AUTH-02, ACCESS-01]
files_modified: [scripts/test-email-flow.cjs, scripts/test-public-shell.cjs, scripts/test-orbit.cjs, services/spacetime/src/lib.rs, website/server/email.js, website/server/auth-fixture.js, website/server/direct.test.js, website/server/db.test.js, website/server/portal.test.js, website/sign-in.html, website/sign-in.js, website/frame.html, website/index.html, website/pricing.html, website/privacy.html, website/components/questions.html, website/access.js, website/README.md, docs/CLOUD.md, docs/CLOUD-PRIVACY.md, docs/PRODUCTION-READINESS.md, .planning/STATE.md]
must_haves:
  artifacts:
    - path: "scripts/test-email-flow.cjs"
      contains: "Reset password"
    - path: "docs/PRODUCTION-READINESS.md"
      contains: "AUTH-02"
---
# Finish account acceptance

## BMAD scenarios

Use the existing [email](../261217-i5f-auth-01-email-verification-and-recovery/PLAN.md) and [profile](../261217-ing-auth-02-provider-continuity-and-offline-reauth/PLAN.md) stories.

- AUTH-01. Per the owner there are no pre-verification learners to migrate. Retire the upgrade flow. A hash alone cannot authorize sign-in, reset or protected writes. Preserve verified and provider profiles.
- AUTH-01. A verified test learner submits the production reset button and sees the sign-in screen with empty secrets. Fresh login restores the existing profile. The earlier production exercise covered the API.
- AUTH-02. Switch Google and GitHub profiles, return to the original, and verify method and ID without merging or changing another profile. Record the boundary between fixture and provider evidence.
- ACCESS-01. Make the registration policy clear to a new learner and distinguish it from subscribing to plan announcements.

## GSD checks

<task type="auto">
  <name>Verify recovery and identity continuity</name>
  <files>scripts/test-email-flow.cjs, website/server/direct.test.js</files>
  <action>Use isolated fixtures for unverified records and regression tests for current profiles. Keep live accounts and temporary test data out of the repository.</action>
  <verify><automated>npm run test:email &amp;&amp; node --test website/server/direct.test.js</automated></verify>
  <done>Record the outcome and environment for each path.</done>
</task>
<task type="auto">
  <name>Check approved provider profiles and recovery</name>
  <files>docs/PRODUCTION-READINESS.md</files>
  <action>Use approved profiles only. Exercise both live providers. Record successful outcomes separately from remaining dependencies.</action>
  <verify><manual>Check profile history, identity after switching and fresh reads after reset.</manual></verify>
  <done>Document what was exercised without storing credentials or identities.</done>
</task>

<task type="auto">
  <name>Align public entry with open registration</name>
  <files>website/index.html, website/pricing.html, website/access.js, website/frame.html, website/server/db.test.js</files>
  <action>Route learners to sign-in or their dashboard. Keep optional plan updates independent of account creation and study records. Verify the hosted site after rollout.</action>
  <verify><automated>npm test --prefix website &amp;&amp; node scripts/test-public-shell.cjs &amp;&amp; node scripts/test-orbit.cjs</automated></verify>
  <done>Guests can register immediately. Both entry points return signed-in learners to their dashboard. Updates leave account and sync records unchanged.</done>
</task>
