---
phase: quick
plan: p0
type: execute
wave: 1
autonomous: true
depends_on: [readiness]
requirements: [AUTH-01, AUTH-02, SEC-01, DATA-01, DATA-02, HELP-01, SYNC-03, OPS-01, OPS-02, OPS-03, A11Y-01]
files_modified: [website, scripts, tests, docs, .github/workflows/checks.yml]
must_haves:
  artifacts:
    - path: "scripts/operation-monitor.mjs"
      contains: "hp.operation"
    - path: "scripts/check-maincloud.mjs"
      contains: "maincloud"
    - path: "scripts/test-reader-access.cjs"
      contains: "chromium"
---
# P0 verification

<task type="auto">
  <name>Recover and operate the shared gateway</name>
  <files>scripts, website/cloud.js, website/shell.js</files>
  <action>Exercise isolated hosted rotation and restore. Surface rejected client requests and alert on sustained failures with a recovery signal.</action>
  <verify><automated>node --test website/server/operations.test.js scripts/test-cloud-client.cjs</automated></verify>
  <done>Queues survive incompatible requests, replaced grants lose access, and a restored profile cannot revive deleted data.</done>
</task>
<task type="auto">
  <name>Compare both clients during a deployment</name>
  <files>tests, scripts, website</files>
  <action>Test interruption, account recovery, cancellation, offline replay and a compatible deployment change.</action>
  <verify><automated>npm run cloud:test</automated></verify>
  <done>Record exact environments, unresolved device checks and live account results.</done>
</task>
<task type="auto">
  <name>Verify accessible learning and support</name>
  <files>website, scripts/test-reader-access.cjs</files>
  <action>Exercise keyboard and screen reader semantics and reconcile support and Guide disclosures with behavior.</action>
  <verify><automated>node --test scripts/test-reader-access.cjs</automated></verify>
  <done>Record tested workflows independently of mailbox and VoiceOver evidence.</done>
</task>
