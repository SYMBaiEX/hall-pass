---
phase: quick
plan: mac20-auth-acceptance
type: execute
wave: 1
depends_on: [261217-jdj]
autonomous: false
requirements: [AUTH-01, AUTH-02]
files_modified: [Cargo.toml, Cargo.lock, scripts/package.sh, website/index.html, website/desktop.html, website/pages/releases.html]
must_haves:
  artifacts:
    - path: "Cargo.toml"
      contains: "0.1.20"
    - path: "scripts/package.sh"
      contains: "CFBundleVersion</key><string>23"
    - path: "website/pages/releases.html"
      contains: "v0.1.20"
---
# Production account recovery and Mac build 23

## BMAD story

As a learner I want to sign back in with the right method after a reset and recover offline changes exactly once on my Mac and in the browser.

Use the [acceptance scenarios](../261217-jdj-auth-01-auth-02-hosted-rollout-and-packa/PLAN.md) and the [Mac release workflow](../../../docs/MAC-RELEASE.md). Keep production evidence separate from simulated results. Keep addresses, passwords, proofs, session data and personal profiles out of evidence.

## GSD tasks

<task type="auto">
  <name>Validate the Mac release candidate</name>
  <files>Cargo.toml, Cargo.lock, scripts/package.sh</files>
  <action>Run release tests and strict Clippy. Sign and notarize the app and disk image. Compare the ZIP and DMG and inspect the update menu.</action>
  <verify><automated>npm run mac:release</automated></verify>
  <done>Build 23 passes offline, signature, archive, feed and Gatekeeper checks.</done>
</task>
<task type="checkpoint:human-verify">
  <name>Confirm the disposable learner on the live service</name>
  <files>docs/PRODUCTION-READINESS.md</files>
  <action>Complete inbox verification, exercise the actual hosted gateway and packaged app, queue offline work, reset the test password and resume the original account. Record queue counts and fresh reads.</action>
  <verify><manual>Confirm delivery, provider, account continuity, reauthentication, fresh reads and stable cursor after retry. Record any consent or device path still unverified.</manual></verify>
  <done>Record separate production and isolated results before publishing.</done>
</task>
<task type="auto">
  <name>Publish and check the update</name>
  <files>website/index.html, website/desktop.html, website/pages/releases.html</files>
  <action>Publish the tested tag and five release artifacts, then update the public release pages.</action>
  <verify><manual>Download and compare the assets and confirm the signed update is discoverable from 0.1.19.</manual></verify>
  <done>Record the public release link, hashes and deployment evidence.</done>
</task>
