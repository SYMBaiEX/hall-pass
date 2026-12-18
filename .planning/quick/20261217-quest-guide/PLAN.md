---
phase: quick
plan: quest-guide
type: execute
wave: 1
autonomous: true
depends_on: [companion]
files_modified: [src/learning.rs, src/ui/journey.rs, web-gpui/src/shell.rs, website/shell.js, website/dashboard.js, scripts/test-dashboard.cjs]
must_haves:
  artifacts:
    - path: "src/learning.rs"
      contains: "Profile"
    - path: "src/ui/journey.rs"
      contains: "Weekly quests"
    - path: "website/shell.js"
      contains: "hpRewardFacts"
    - path: "website/dashboard.js"
      contains: "hpJourney"
---
# A next lesson for every weekly quest

<task type="auto">
  <name>Choose eligible lessons</name>
  <files>src/learning.rs, website/shell.js</files>
  <action>Use existing pass dates, current revisions and prerequisites to select a lesson for each open quest. Keep reward accounting unchanged.</action>
  <verify><automated>cargo test --release --locked learning::tests</automated></verify>
  <done>A same-day repeat cannot earn an extra star or study day. Second look requires an earlier pass.</done>
</task>
<task type="auto">
  <name>Guide the learner</name>
  <files>src/ui/journey.rs, web-gpui/src/shell.rs, website/dashboard.js, scripts/test-dashboard.cjs</files>
  <action>Show the selected companion’s recommendation and reason on Mac, Wasm and classic web. Open the suggested lesson directly. Explain when to return.</action>
  <verify><automated>sh scripts/build-web-gpui.sh &amp;&amp; sh website/sync.sh &amp;&amp; node scripts/test-dashboard.cjs</automated></verify>
  <done>Each available action opens the named lesson. Completed quests stop prompting.</done>
</task>

## BMAD acceptance cases

- On the first pass today, Show up counts the day and Star collector suggests a different lesson.
- At three stars today, explain the daily limit. Keep eligible Second look reviews available.
- With all goals met, the companion acknowledges completion. On Monday, recompute suggestions from the new week.
