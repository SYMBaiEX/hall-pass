---
phase: quick
plan: ship23
type: execute
wave: 1
autonomous: true
depends_on: [quest-guide]
files_modified: [Cargo.toml, Cargo.lock, scripts/package.sh, scripts/test-cloud-offline.cjs, website/offline.js, website/offline-worker.js, website/index.html, website/desktop.html, website/pages/releases.html, src/ui/lesson.rs, web-gpui/src/practice.rs, website/learn.js, scripts/test-dashboard.cjs]
must_haves:
  artifacts:
    - path: "scripts/package.sh"
      contains: "0.1.23"
    - path: "website/offline-worker.js"
      contains: "2026.12.17-cloud.7"
    - path: "src/learning.rs"
      contains: "quest_plan"
    - path: "website/shell.js"
      contains: "questPlan"
---
# Ship guided quests and suggest the next lesson

<task type="auto">
  <name>Publish the tested quest build</name>
  <files>Cargo.toml, Cargo.lock, scripts/package.sh, scripts/test-cloud-offline.cjs, website/offline.js, website/offline-worker.js, website/index.html, website/desktop.html, website/pages/releases.html</files>
  <action>Freeze Mac 0.1.23 (26) and worker 2026.12.17-cloud.7 at the release commit. Rebuild and compare the Wasm bundle. Follow docs/MAC-RELEASE.md for signing, notarization, tag and publication. Stage the matching web client for Hall Pass and promote after the release checks pass.</action>
  <verify><automated>npm run check:release</automated></verify>
  <done>The public release has matching DMG and ZIP checksums and a signed Sparkle feed for build 26. The production host serves the matching client and worker.</done>
</task>

<task type="auto">
  <name>Verify the released learner experience</name>
  <files>scripts/test-dashboard.cjs, scripts/test-gpui-web.cjs, src/learning.rs, docs/RELEASE-OPERATIONS.md</files>
  <action>Open the released Mac app with isolated learner data and the production client in a separate browser. Check each quest and companion action against the named lesson. Compare available, capped and completed states with the dated fixtures. Record the app version, deployed worker, surfaces exercised and any missing live coverage separately from local results.</action>
  <verify><automated>cargo test --release --locked learning::tests &amp;&amp; node scripts/test-dashboard.cjs</automated></verify>
  <done>Evidence distinguishes verified behavior on each shipped client from fixture coverage and identifies any unresolved differences.</done>
</task>

<task type="auto">
  <name>Carry companion guidance into the success receipt</name>
  <files>src/ui/lesson.rs, web-gpui/src/practice.rs, website/learn.js, scripts/test-dashboard.cjs</files>
  <action>In a separate follow-up change, derive one concise suggestion from the existing quest plan after recording a successful submission. Use the selected guide and explain the next eligible lesson or when to return. Keep the learner in control of navigation. Use the existing reward ledger without additional grants.</action>
  <verify><automated>cargo test --release --locked &amp;&amp; sh scripts/build-web-gpui.sh &amp;&amp; sh website/sync.sh &amp;&amp; node scripts/test-dashboard.cjs</automated></verify>
  <done>Mac, Wasm and classic receipts use updated quest progress and preserve normal lesson navigation. Document the follow-up release status separately.</done>
</task>

## BMAD acceptance cases

- When a learner opens Show up, the named lesson opens. After the first pass today, the quest shows that today counts.
- When a learner takes Star collector’s suggestion, the target differs from a lesson already passed today. The third daily star pauses the prompt.
- When a previous pass qualifies for Second look, the selected companion recommends that review. A successful review closes the quest without duplicate XP.
- When all three quests are complete, the companion acknowledges completion. Monday restores eligible actions.
- After a successful local submission, the follow-up receipt reflects the updated plan. A failed check retains retry feedback, and a sync replay cannot trigger a second celebration.
