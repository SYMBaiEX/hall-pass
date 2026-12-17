---
phase: quick
plan: platform
type: execute
wave: 1
autonomous: true
depends_on: [p0]
requirements: [SEC-01, OPS-01, DATA-01, SYNC-03, AUTH-02, WEB-GUIDE, WEB-NAV]
files_modified: [website, web-guide, web-gpui, scripts, services, docs, src]
must_haves:
  artifacts:
    - path: "website/orbit/workspace-guide.js"
      contains: "Worker"
    - path: "website/frame.py"
      contains: "reading_layout"
    - path: "services/spacetime/src/recovery.rs"
      contains: "publisher"
---
# Platform and web
<task type="auto">
  <name>Protect data and distributions</name>
  <files>services, website/server, scripts</files>
  <action>Separate publisher-only recovery, independent deletion evidence and release boundary checks.</action>
  <verify><automated>npm run check:release</automated></verify>
  <done>Rehearse isolated recovery, deny unsafe inputs, and document operator prerequisites.</done>
</task>
<task type="auto">
  <name>Keep client state durable</name>
  <files>src, website/cloud.js, tests</files>
  <action>Align Mac and browser pause and rejection semantics and exercise both replay orders.</action>
  <verify><automated>node scripts/test-cloud-cutover.cjs</automated></verify>
  <done>Preserve queued edits across interruption and converge after retry.</done>
</task>
<task type="auto">
  <name>Bring live guides and consistent navigation to the web</name>
  <files>web-guide, web-gpui, website</files>
  <action>Use worker rendering in the app, recompose the public opening and learning sequence, and share one route and sidebar system.</action>
  <verify><automated>node scripts/test-public-shell.cjs &amp;&amp; node scripts/test-orbit.cjs</automated></verify>
  <done>Check all six guide choices, fallback, browser history, direct links, small screens and the signed-in workspace.</done>
</task>
