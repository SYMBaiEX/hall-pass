---
phase: quick
plan: continuity
type: execute
wave: 1
autonomous: true
depends_on: [ship22]
requirements: [OPS-01, OPS-02, DATA-01, SYNC-03]
files_modified: [scripts, services/recovery, docs, .github/workflows, src, website, tests]
must_haves:
  artifacts:
    - path: "scripts/backup.mjs"
      contains: "verify-latest"
    - path: "services/recovery/archive.mjs"
      contains: "verify-latest"
    - path: "scripts/operation-probe.mjs"
      contains: "checkPulse"
    - path: "scripts/operation-agent.mjs"
      contains: "launchctl"
    - path: "scripts/test-cloud-cutover.cjs"
      contains: "Browser"
---
# Independent recovery, unattended checks and replay

<task type="auto">
  <name>OPS-01 and DATA-01</name>
  <files>scripts/backup.mjs, services/recovery, scripts/check-maincloud.mjs, docs/BACKUP.md</files>
  <action>Verify a fresh encrypted snapshot and later deletion journal on separate stores. Restore an isolated copy and refuse stale, incomplete, corrupt or mismatched evidence. Preserve later writes and never recreate a deleted learner.</action>
  <verify><automated>node --test scripts/test-backup.mjs services/recovery/*.test.mjs</automated></verify>
  <done>Check the hosted synthetic drill, read-back and retention separately from provider guarantees and key custody.</done>
</task>
<task type="auto">
  <name>OPS-02</name>
  <files>scripts/operation-agent.mjs, scripts/operation-monitor.mjs, docs/OPERATION-CHECKS.md</files>
  <action>Supervise gateway windows without an open terminal. Exercise a late or hung run, callback failure, acknowledgement, retry, escalation and recovery. Check the public site from outside the Mac.</action>
  <verify><automated>node --test website/server/operations.test.js</automated></verify>
  <done>Prove scheduled execution and distinguish off-device checks from human acknowledgement.</done>
</task>
<task type="auto">
  <name>SYNC-03</name>
  <files>src, website, tests, scripts/test-cloud-cutover.cjs</files>
  <action>Reconnect offline learners in both orders, preserve progress and competing edits and ensure awards do not replay after a restart or profile switch.</action>
  <verify><automated>node scripts/test-cloud-cutover.cjs</automated></verify>
  <done>Report browser and native results separately from physical device coverage.</done>
</task>
