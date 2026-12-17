---
phase: quick
plan: companion
type: execute
must_haves:
  artifacts:
    - path: "src/achievements.rs"
      contains: "pub struct Journey"
    - path: "src/ui/journey.rs"
      contains: "Weekly quests"
    - path: "web-gpui/src/shell.rs"
      contains: "medals::"
    - path: "website/server/db.test.js"
      contains: "quest"
---
# Study together

As a learner I want my guide to grow with me, a short list of goals for the week and a clear explanation when I reach a milestone on either device.

1. Build one set of rank, quest and medal definitions. Changing guides keeps the rank. Existing history counts immediately. Use local Monday–Sunday dates. A repeated success on the same day cannot increase quest progress.
2. Show the selected guide and next rank, three weekly objectives and medal details in the app. Preserve the Mac medal artwork and unlock instructions. Provide an accessible classic browser view.
3. Celebrate only changes caused by a recorded practice success. Preserve XP and verified credit boundaries. Keep quiet on navigation, replay, failed checks and sync.
4. Verify the same study sequences in Rust and browser code, inspect desktop and narrow layouts, and exercise concurrent writes, missed replies, account isolation and restoration against a local SpacetimeDB portal.

## Data decision

Use existing pass and review evidence. Compute rewards locally, without a second writable balance or device-owned unlock commands. Keep guide choice and dyes in the current appearance preferences.

## Code Review

### 2026-12-17

Code review complete. 0 decision-needed, 16 patch, 1 defer, 1 rejected.

- [x] [Review][Patch] Snapshot practice before recording to avoid celebrating remote work [web-gpui/src/practice.rs:235]
- [x] [Review][Patch] Check calendar dates before awarding permanent Recall [website/server/sync.js:435]
- [x] [Review][Patch] Preserve Recall when dated reviews expire [website/server/sync.js:430]
- [x] [Review][Patch] Derive repeat credit independently of arrival order [website/shell.js:314]
- [x] [Review][Patch] Count recorded study days in Show up [website/shell.js:319]
- [x] [Review][Patch] Restore path progress alongside web medals [web-gpui/src/shell.rs:1157]
- [x] [Review][Patch] Retain personal best streak on web after date trimming [website/shell.js:355]
- [x] [Review][Patch] Refresh open quest views on date changes [website/workspace.js:145]
- [x] [Review][Patch] Reject impossible calendar days [website/shell.js:306]
- [x] [Review][Patch] Schedule celebrations only on successful saves [src/ui/actions.rs:138]
- [x] [Review][Patch] Limit desktop insignia tests to native builds [src/ui/insignia.rs:226]
- [x] [Review][Patch] Keep lifetime Recall independent of clock changes [src/achievements.rs:206]
- [x] [Review][Patch] Test fourth review through recording [scripts/test-dashboard.cjs:94]
- [x] [Review][Patch] Check Recall after browser normalization and reload [scripts/test-dashboard.cjs:87]
- [x] [Review][Patch] Assert the first promotion and silent repeat in classic web [scripts/test-dashboard.cjs:78]
- [x] [Review][Patch] Compare medal counts in the shared history fixture [tests/achievements.rs:117]
- [x] [Review][Defer] Full signed-in two-device UI automation [website/server/db.test.js:96] — deferred because existing platform tests use separate harnesses. A paired interactive account session is not demonstrated.

#### Rejected

- Classic failed save announcement — false. The handler already returns before showing a celebration when saving fails.
