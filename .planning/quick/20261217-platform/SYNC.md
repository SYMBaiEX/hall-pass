# Cross-device recovery · 17 December 2026

## Changes

Both clients now honor the gateway’s integer `Retry-After` delay on sync responses with status 429 or 503. Valid delays range from one second through one hour. The account-specific deadline survives restart in the Mac’s cloud preferences and the browser’s IndexedDB partition. Local saves continue while uploads are paused. A different profile does not inherit that delay. Invalid delays fall back to the normal retry behavior.

An HTTP 400 or 413 leaves the batch intact. Mac pauses automated sync and prompts the learner to update and retry. Web requests a reload. A new edit or a tab becoming visible can no longer trigger another incompatible request.

A browser edit made during an in-flight request is scanned again after that request settles. If the session has expired, subsequent saves enter the original actor’s outbox without repeatedly probing the active identity. Explicit retry checks identity before replay. Account switching cannot redirect pending work.

## Verification

| Check | Result |
| --- | --- |
| `cargo test --release --locked cloud::` | 41 library and 10 desktop UI tests passed. Two opt-in checks were skipped by the filter run. |
| `cargo clippy --release --locked --all-targets -- -D warnings` | Passed |
| `node --test scripts/test-cloud-client.cjs scripts/test-cloud-recovery.cjs scripts/test-cloud-offline.cjs` | 56 passed, including edit during 401, pause across reopen, separate actors, preserved operation IDs and malformed retry headers. |
| `node scripts/test-cloud-cutover.cjs` | Both reconnect orders passed against fresh local SpacetimeDB databases with a real Chrome offline download, restarted tab and native Rust profile, SQLite and transport. |
| `node scripts/test-cloud-handoff.cjs` | Chrome offline edit, simulated consent cancellation, reauthentication, Mac Keychain and SQLite replay and return to Chrome passed against a throwaway local identity provider. |

The cutover used the [isolated prerequisites](../20261217-p0/NATIVE.md). Chrome received a 60-second pause and retained the same queued IDs. The test advanced the browser clock beyond that deadline. Mac transport received a typed 60-second hold. Desktop restart and scheduling were exercised separately with serialized preferences and controlled timestamps. Both reconnect orders settled on draft 901, weekly goal 6, next lesson `ge01-units-and-conversions`, 10 XP, one star, rank index 1, quest counts [1, 1, 0] and matching levels and counts across all nine medal tracks. Fresh profiles agreed and the queues emptied.

## Remaining evidence

SYNC-03 still requires two physical devices using the packaged Mac and web UIs, including visible celebrations. AUTH-02 still needs real provider consent cancellation, packaged timeout and retry, and an explicit merge with queued work. All identities and profiles in these checks were synthetic. There were no production account changes or outbound emails.
