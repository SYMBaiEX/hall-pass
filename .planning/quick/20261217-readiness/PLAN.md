---
phase: quick
plan: readiness
type: execute
wave: 1
autonomous: true
depends_on: [auth-followthrough]
requirements: [AUTH-02, DATA-01, DATA-02, HELP-01, SYNC-01, SYNC-02, SYNC-03, SYNC-04, OPS-01, OPS-02, OPS-03, BUILD-01, SEC-01, A11Y-01]
files_modified: [website, src, services/spacetime, scripts, docs, .github/workflows/checks.yml]
must_haves:
  artifacts:
    - path: "website/server/operations.js"
      contains: "recordRetry"
    - path: "website/pages/help.html"
      contains: "hallpass@symbaiex.com"
    - path: "scripts/check-release.sh"
      contains: "clippy"
---
# Prelaunch migration

A learner can change devices, recover edits and delete a profile without confusing another profile. Ship one current contract for both clients. Keep deployment and physical-device evidence separate from automated tests.

<task type="auto">
  <name>Align persistence and recovery</name>
  <files>website/cloud.js, src/cloud, services/spacetime, website/api/portal.js</files>
  <action>Replace version negotiation with one response shape. Make settlement, deletion and conflict recovery durable.</action>
  <verify><automated>npm run cloud:test</automated></verify>
  <done>Web, native and database contracts pass, including restart and re-registration.</done>
</task>
<task type="auto">
  <name>Give learners control and a support route</name>
  <files>website/pages/help.html, website/settings.html, website/delete-account.js</files>
  <action>Explain storage, support private export and actor-scoped deletion, and test keyboard navigation.</action>
  <verify><automated>npm test --prefix website</automated></verify>
  <done>The affected user sees pending work and can cancel or save it before deletion.</done>
</task>
<task type="auto">
  <name>Exercise release operations</name>
  <files>website/server/operations.js, scripts/check-release.sh</files>
  <action>Test reversible write pause, aggregate reporting and isolated build checks.</action>
  <verify><automated>node --test website/server/operations.test.js</automated></verify>
  <done>Record verified scenarios and outstanding operator evidence.</done>
</task>
