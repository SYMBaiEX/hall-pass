---
phase: quick
plan: offsite
type: execute
wave: 1
autonomous: true
depends_on: [continuity]
requirements: [OPS-01, OPS-02, DATA-01, SYNC-03]
files_modified: [services/recovery, docs, .github/workflows, .planning]
must_haves:
  artifacts:
    - path: "services/recovery/rehearse.mjs"
      contains: "hp_restore_study"
    - path: ".github/workflows/availability.yml"
      contains: "stale_drill"
    - path: ".planning/quick/20261217-offsite/SYNC.md"
      contains: "Chrome"
---
# Hosted continuity acceptance

<task type="auto">
  <name>Independent storage</name>
  <files>services/recovery, docs/BACKUP.md</files>
  <action>Provision private buckets, verify expiration rules, capture live study data and rehearse a separate in-memory restore.</action>
  <verify><automated>node services/recovery/rehearse.mjs</automated></verify>
  <done>Compare the full readback and observe background refresh.</done>
</task>
<task type="auto">
  <name>Off-device incident delivery</name>
  <files>.github/workflows/availability.yml, docs/OPERATION-CHECKS.md</files>
  <action>Simulate a missed heartbeat in an isolated workflow and check notification delivery and recovery.</action>
  <verify><automated>node --test scripts/test-operation-probe.mjs website/server/operations.test.js</automated></verify>
  <done>Record receipt and normal status separately.</done>
</task>
<task type="auto">
  <name>Mac and browser convergence</name>
  <files>scripts/check-maincloud.mjs, scripts/test-cloud-cutover.cjs</files>
  <action>Use this Mac and a separate Chrome profile with disposable hosted data.</action>
  <verify><automated>node scripts/check-maincloud.mjs --maincloud --cutover</automated></verify>
  <done>Compare both reconnect orders and confirm cleanup.</done>
</task>
