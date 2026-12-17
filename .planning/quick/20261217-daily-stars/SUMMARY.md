# Daily stars and synchronized practice

A learner can pass or review three different lessons in one local day. The dashboard and recorded results show progress. Additional reviews earn no extra XP. A successful review on a second day now travels with the account, including when the learner works offline and reconnects later.

## Changes

- 45fb8c2 adds dated reviews in `website/server/sync.js`, `website/cloud.js` and `src/cloud/bridge.rs`. It reuses the portal's private SpacetimeDB record, version checks, cursor and bounded replay history. Practice stays separate from assessed credit.
- 0bc28f6 adds a shared GPUI component in `src/ui/components.rs`, integrates the Mac and browser dashboards and results, updates the classic web view, and rebuilds the browser Wasm.

## Acceptance evidence

| Scenario | Verification |
| --- | --- |
| Earn stars on different lessons, reset on the next date, reject stale versions | Native profile tests and Chrome dashboard tests |
| Keep original credit, preserve a pending retry and recover a missed study date | Native bridge and SQLite restart tests, browser offline client tests |
| Two devices submit concurrent reviews and resend a lost reply | Isolated local SpacetimeDB portal tests confirmed one cursor entry per lesson and day and no write on exact replay |
| Restore from a long-inactive account | Gateway tests covered the 366-day read and compaction boundary |
| Show feedback without overlapping the guide | Native visual smoke run, browser Wasm lesson suite and classic responsive checks from 320 through 1920 pixels |

## Release notes

Deploy the gateway before the clients. No database schema change is needed. The review history exchanged between devices is capped at three different review lessons per day. Local Mac history can contain additional attempts. Production and hosted login were outside this local run. The web crate's standalone formatter resolves the shared native panel module at the wrong path. Formatting was checked on the changed web Rust files directly.

## Self-Check

Passed. The native unit suites ran 118 tests, the cloud command ran 74 Node and 14 Rust checks, and the isolated database and sync suite ran 18 checks. The standard site suite passed 45 checks with its two database checks exercised separately. Counts overlap across commands.
