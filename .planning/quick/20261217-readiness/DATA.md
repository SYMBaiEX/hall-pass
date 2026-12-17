# Data lifecycle and isolated recovery · 2026-12-17

## DATA-01 and AUTH-02

The gateway resolves the provider subject to a learner ID. First registration keeps the existing ID. Deletion advances the version of one private record keyed by a digest of the provider subject. The new marker value is an empty object. The digest and counter must remain for as long as a device could return with an old queue, currently indefinitely. The same sign-in method subsequently produces a different learner ID. Do not clear the marker when removing sessions or restoring a backup.

The database checks the current learner ID inside the transaction that issues a session or direct handoff, writes progress or deletes an account. Protected writes also require a live session and the current credential for email accounts. Provider is mandatory for exchange and sync. Password recovery rotates credentials while retaining the learner ID.

Deletion removes the four study, profile, assessment and password records for that ID and the initiating session. All other grants for that ID immediately become unusable. The same transaction removes up to 128 additional indexed sessions or pending grants. Excess grants and any rows awaiting index migration expire through the retention sweep. The server cannot erase offline device data or separately held provider records.

| Record | Eligibility for physical cleanup |
| --- | --- |
| Sessions | Seven days from issue, earlier on revocation or deletion |
| OAuth state and pending grants | Stored deadline, at most ten minutes. Direct desktop handoffs last one minute. |
| Verification and reset challenges | Ten minutes. An expired signup is removed. Reset expiry removes only the challenge. |
| Login, code, delivery and plan update rate counters | Ten minutes |
| Optional plan updates | 90 days after the original request, independent of account registration |
| Provider delivery traces, external logs and backup media | Require operator confirmation of actual retention, deletion and access controls before rollout |

Every successful CAS and the gated `hp_cleanup` reducer scan up to 16 existing rows for index migration and clean up to 16 due rows. A private one-minute schedule continues while work or timed records remain. Deadlines reject grants before physical cleanup. On upgrade, invoke `hp_cleanup` once to start migration even if all writers are paused. The scheduled job is best effort. Measure backlog in the private retention index. Rehearse upgrade with production-scale record sizes and check for subjects that already have both a previous deletion marker and active data before rollout.

## SYNC-02

Each sync reply includes draft receipts and up to 128 recent explicit resolution IDs. The current head and each losing operation's conflict ID survive paging in the receipt. The gateway retains four conflicts per lesson, 32 per learner and a 512-operation deduplication window. A resolution names conflict IDs for the same lesson and must match the current draft head. A raced choice becomes another conflict. Clients must preserve their own unresolved copies beyond those server windows.

## OPS-01 recovery drill

Proposed launch objectives are zero lost acknowledged edits or deletions and restoration within 60 minutes. These are targets for operator review. Provider backup capability, protected off-host journal coverage and recovery at production size remain unverified.

1. The operator pauses every writer, including credential and deletion mutations, preserves client queues and records the last acknowledged sequence and deletion watermark. The provider restores an encrypted backup to an isolated database with no public client traffic. Keep the original environment intact.
2. Reconcile deletions recorded after the snapshot before admitting any recovered learner. Preserve exact marker versions across repeated deletions, discard obsolete generations and issue fresh sessions. Stop if any journal segment, high-water mark or identity mapping is unavailable.
3. Replay confirmed commits by original ID in order. A client cursor ahead of the recovered snapshot must fail closed. Preserve the device queue and catch the server up to the acknowledged cursor before allowing that device to submit its pending edits.
4. The operator compares counts, actual draft contents and account isolation, verifies replay idempotence and checks a fresh client. Resume writes only after all high-water marks, deletions and integrity checks match. Retain the old source read-only until cutover is verified. Reconcile subsequent commits before any failback.

The synthetic test wrote two actor records to a private temporary logical snapshot on disk, then recorded an acknowledged edit, a later deletion and an unsent draft separately. It restored into a second loopback database. One actor remained. The deleted account could not obtain a grant. The newer client cursor was rejected with its queue intact. Journal replay advanced the restored cursor from 1 to 2 and the unsent edit advanced it to 3. Replaying that operation did not change the stored version. A fresh session returned exactly one matching draft including its Unicode text. The temporary files were removed. The recovery segment took 120 ms on the final local run, excluding provisioning and setup. This measured a fixture with an explicit synthetic journal. Production journal capture and a hosted provider restore were outside the drill.

## Local evidence

- Seven SpacetimeDB integration tests passed in portal mode, including two consecutive same-email deletions and re-registrations, GitHub re-entry with a fixture provider, stale grants, delayed sync, expiry and the two-database restore.
- 44 targeted gateway tests passed across auth, direct providers, portal and sync. The Wasm module passed Clippy with warnings denied.
- A separate local upgrade from the prior module seeded 36 expired counters plus an unrelated sentinel. Three writes reduced expired counts to 20, 4 and zero. The sentinel was unchanged. A scheduled idle sweep also removed a short-lived test counter without another write.

With the loopback development host already running, repeat the isolated drill with two new names.

```sh
stamp=$(date +%s)
export HP_LOCAL_DATABASE=hall-pass-test-delete-$stamp
export HP_TEST_RESTORE_DATABASE=hall-pass-test-restore-$stamp
sh scripts/spacetime-local.sh publish
HP_LOCAL_DATABASE=$HP_TEST_RESTORE_DATABASE sh scripts/spacetime-local.sh publish
sh scripts/spacetime-local.sh test
```

Only disposable loopback databases were used. They remain available locally for inspection. No hosted database, email delivery, user profile or deployed client participated.
