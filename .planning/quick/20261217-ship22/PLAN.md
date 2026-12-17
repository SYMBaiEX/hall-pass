---
phase: quick
plan: ship22
type: execute
wave: 1
autonomous: true
depends_on: [platform]
requirements: [OPS-01, OPS-02, DATA-01, SEC-01, SYNC-03, WEB-GUIDE, WEB-NAV, BUILD-01]
files_modified: [website, scripts, docs, Cargo.toml, Cargo.lock]
must_haves:
  artifacts:
    - path: "website/components/guides.html"
      contains: "Pause"
    - path: "scripts/package.sh"
      contains: "0.1.22"
    - path: "scripts/backup.mjs"
      contains: "health"
---
# Release Hall Pass 0.1.22
<task type="auto">
  <name>Prepare the release and P0 checks</name>
  <files>scripts, docs, Cargo.toml, Cargo.lock</files>
  <action>Test backup health and incident detection. Sign, notarize and verify both installers.</action>
  <verify><automated>npm run check:release</automated></verify>
  <done>Verified distribution and repeatable operational checks.</done>
</task>
<task type="auto">
  <name>Revise the public navigation and companion controls</name>
  <files>website, scripts</files>
  <action>Share the compact controls and scope the directory to the two header menus. Smooth the card landings, rebuild the Python and feedback examples, color the path illustrations, loop Mac previews and share one horizon across the closing section and footer.</action>
  <verify><automated>node scripts/test-public-shell.cjs &amp;&amp; node scripts/test-orbit.cjs</automated></verify>
  <done>Verify the controls, direct links and history across desktop and mobile.</done>
</task>
<task type="auto">
  <name>Ship the database, clients and gateway</name>
  <files>website, services, docs</files>
  <action>Publish the module without deleting data, release the notarized app and promote the web build.</action>
  <verify><automated>gh release view v0.1.22</automated></verify>
  <done>Confirm the live domain, gateway, deployed module, artifact hashes and signed update feed.</done>
</task>
