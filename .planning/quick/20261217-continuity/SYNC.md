# SYNC-03 · Offline replay and milestone receipts

On December 17, 2026, the Chrome lesson reader announced the full daily star set on every successful practice after the third star. The reader now compares progress before and after a save using the same time. Further practice shows the count without repeating the announcement. The offline worker version is `2026.12.17-cloud.5`. Native and Wasm workspaces already derive milestone events from progress changes.

## Verification on one Mac

| Check | Observed result |
| --- | --- |
| `node scripts/test-cloud-cutover.cjs` twice | Four fresh loopback SpacetimeDB databases. Both runs passed Mac first and Chrome first with native SQLite and sync transport, a downloaded Chrome lesson, an offline tab restart, a server pause and a client rollback and upgrade. |
| Chrome receipt and recovery | A successful offline submission showed Scout and Scholar Bronze once each. Reopening the draft offline showed neither. After conflict resolution a fresh signed-in browser repeated the lesson, showed no duplicate awards and retained the same progress. |
| Convergence | Both clients retained draft 901 after a choice between 901 and 902. Goal 6, next lesson ge01-units-and-conversions, 10 XP, one star, Scout, quest counts 1/1/0 and all nine medal tracks matched with empty queues. |
| `node scripts/test-dashboard.cjs` and `node scripts/test-cloud-offline.cjs` twice | Third-star announcement once, ordinary count after reload and repeat. All 11 offline checks passed on both runs. Generate the study assets first using `VERCEL=1 sh website/sync.sh`. |
| `HALL_PASS_BUNDLE="/path/to/Hall Pass.app" scripts/smoke.sh cloud` twice | In a private copy of 0.1.22 with an instrumented binary, GPUI rendered Scholar 10 after a synthetic remote refresh with one sync event. A separate profile earned 10 XP, Scholar Bronze, Field journal Bronze and Wisp Scout. Switching profiles cleared the celebration. Reopening its SQLite profile and submitting again yielded zero additional XP and no new receipt. Inspect `first-receipt.png` and `repeat-receipt.png` in the printed test directory. |

The Chrome and native transport drill and the GPUI rendering check are separate. No production accounts were used. Physical acceptance still requires two devices, the signed release app and the hosted gateway. Disconnect both, edit the same draft and complete a lesson, then reconnect in each order on fresh profiles. Verify a single local celebration, no replay after restarts, both draft choices before resolution, matching progress and empty queues.

## Hosted database replay

The optional `node scripts/check-maincloud.mjs --maincloud --cutover` run exercises the same reconnect matrix against two temporary hosted databases after the isolated restore checks. The synthetic user signs in through a loopback identity provider and local gateway. The native transport and Chrome run in separate processes. The gateway alone receives the short-lived delegate for its test database.

Mac first and browser first both converged on the values above. Fresh clients recovered the chosen draft and repeat practice showed no duplicate receipt. Both test databases were removed and their absence confirmed. The hosted database adds real network latency. The signed production client and two separate devices remain a distinct acceptance check.
