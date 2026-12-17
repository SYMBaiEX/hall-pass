---
phase: quick
plan: daily-stars
type: execute
must_haves:
  artifacts:
    - path: "src/progress.rs"
      contains: "pub fn daily_stars"
    - path: "src/ui/components.rs"
      contains: "Daily stars"
    - path: "website/server/sync.js"
      contains: "review needs an existing pass"
    - path: "website/server/db.test.js"
      contains: "two devices converge"
    - path: "scripts/test-dashboard.cjs"
      contains: "daily-stars"
---

# Daily stars

As a learner, I want another reason to revisit older lessons, even on days when I cannot start a new one. A successful review on one device should count toward today's practice on my other device.

## Acceptance criteria

- Show three stars on the Mac and web dashboards and give immediate progress feedback after recording a successful lesson. Count distinct lessons by local calendar date, including reviews. Failed attempts, previews and same-day repetitions earn no additional stars.
- Preserve first-pass XP, original completion dates and the boundary between practice and verified credit. Keep working offline and across restarts.
- Carry official review dates across devices with the existing account-scoped SpacetimeDB sync cursor, private records and atomic writes. Restrict data to lesson identity, revision and date. Bound retention and handle concurrent submissions, stale catalog data and retries.
- Verify the shared UI on narrow and wide screens, the native profile calculations, cloud replay and an isolated database. Record limitations.

## Work sequence

1. Extend the sync contract and test replay and compaction.
2. Implement native progress and daily feedback, then connect both web clients.
3. Rebuild the browser application and run cross-device and layout checks.
