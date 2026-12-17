# Mac and Chrome recovery · December 17, 2026

Release-mode Rust on macOS, macOS Keychain, temporary SQLite profiles, Chrome with real offline storage and a loopback test identity on local SpacetimeDB. Each run published the current module to a new disposable database. No production accounts or hosted deployments were changed.

## OPS-03 · Compatible rollback passed locally

`node scripts/test-cloud-cutover.cjs` built the candidate and previous compatible client (`9c3d3c6f9f402cdca1f7ddb36c7121356da580de`) in separate directories, each with the current session-aware gateway. The candidate paused writes with a queued Mac edit and an offline Chrome tab. Both clients received HTTP 503, Chrome saw a 60-second Retry-After and both retained their outboxes. We rolled the web client back and resumed the current gateway with the same database, synced both clients, resolved the conflict, then rolled forward. A clean browser running the previous build and fresh profiles on the candidate all agreed.

## SYNC-03 · Both replay orders passed locally

Chrome downloaded the course, failed the exercise, retried, recorded the correct answer and saved draft 901 by keyboard. Reopening the lesson offline restored the draft and queued operation IDs. Native Rust recorded the same exercise through the profile model and persisted goal 6 and draft 902 through the real SQLite bridge. Chrome-first and Mac-first each produced one competing draft, with the first writer as head. Keyboard resolution in Chrome selected 901 in both cases.

Reopening SQLite, reloading Chrome, restoring both fresh profiles and repeating sync agreed on draft 901, goal 6, next lesson `ge01-units-and-conversions`, 10 XP, one star, rank index 1, quest counts `[1,1,0]` and all nine medal counts and levels. Queues and conflicts cleared. Idle native replay triggered no new milestone.

The release test drives native data and transport directly. Two independent physical devices, packaged Mac UI interaction and visible celebration behavior remain open.

## AUTH-02 · Interrupted reauthentication passed locally

`node scripts/test-cloud-handoff.cjs` forced expiry with an offline goal pending, simulated an OIDC consent denial at the provider boundary and verified Chrome’s cancellation notice and account continuity. Keyboard retry, Mac Keychain reauthentication, SQLite replay and Chrome readback passed. The cutover test separately cancelled a native login attempt before launch and retained the original identity and queued changes. Live provider cancellation, packaged Mac timeout and retry, and the explicit profile merge choice with pending work remain open. Draft resolution and profile merge are separate flows.

## Reproduction

Use macOS with the repository build dependencies, Chrome, Playwright, the previous commit in Git history, local SpacetimeDB on port 3700, free ports 17402 and 7411 and an empty development Keychain account. Run the cutover standalone. For the handoff use a different fresh local database and start the test gateway after building the web client.

```sh
node scripts/test-cloud-cutover.cjs
VERCEL=1 sh website/sync.sh
export HP_TEST_ALT_PORT=1 HP_LOCAL_DATABASE=hall-pass-test-handoff-$(date +%s) HP_ORIGIN=http://127.0.0.1:17402
sh scripts/spacetime-local.sh publish
sh scripts/spacetime-local.sh dev --test-idp
# In a second terminal with the same HP_ORIGIN and HP_TEST_ALT_PORT
node scripts/test-cloud-handoff.cjs
```

Focused release checks passed 40 library and 8 UI tests with two opt-in tests ignored in that run. The cutover integration test ran explicitly twice. Rust formatting, Clippy with warnings denied for the new test, both script syntax checks and 21 gateway tests passed.
