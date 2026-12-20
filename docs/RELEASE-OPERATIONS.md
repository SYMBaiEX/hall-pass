# Hall Pass release operations

## Release checks

Use the [desktop release procedure](MAC-RELEASE.md) for a coordinated Mac, Windows and Linux release. The [session-aware gateway](CLOUD.md#production) and the strict SpacetimeDB module share the v2 study contract with Mac and the browser. The Windows and Linux previews store progress locally.

Run `npm run check:release` on macOS with Chrome, the pinned database host on 3700, available test ports 17402 and 7411, and the [cutover prerequisites](../.planning/quick/20261217-p0/NATIVE.md). The script compares both rebuilt Wasm artifacts and the catalog, runs the Mac, gateway and browser suites, rolls the web client back and forward, then checks two fresh databases.

The [0.1.23 verification record](../.planning/quick/20261217-ship23/SUMMARY.md) covers weekly quest actions and companion guidance. For a new candidate, read the worker version from [offline-worker.js](../website/offline-worker.js) and run the checks against the new code.

For the hosted rehearsal, use an authenticated SpacetimeDB publisher with permission to create temporary databases. Keep the same ports free and run `node scripts/check-maincloud.mjs --maincloud --cutover`. This adds Mac SQLite and Chrome replay in both orders to the hosted recovery and idle expiration checks. Only two newly created test databases are eligible. Confirm both are removed at the end. Local synthetic sign-in keeps the production gateway and user accounts outside this rehearsal. Separately check the signed app and production web client on two physical devices.

## Unattended local cutover

Use a disposable macOS checkout with commit `9c3d3c6` in Git history, Chrome, Playwright, website dependencies, cached Rust dependencies and the Wasm target. The local `marketplace/` catalog and packages must match `marketplace.lock`. Use a separate `.build/cloud` with the pinned SpacetimeDB binaries and no existing database or account data. Leave ports 3700, 17402 and 7411 free.

Start `sh scripts/spacetime-local.sh start` in one terminal. Once it listens on loopback, run this from the same checkout in another terminal.

```sh
CARGO_NET_OFFLINE=true node scripts/test-cloud-cutover.cjs --synthetic
```

Look for both `Mac first passed` and `Browser first passed`. Each order uses a fresh database. The drill pauses writes, replays SQLite and Chrome queues across a web rollback, resolves competing drafts and checks that repeat submissions preserve progress and rewards. Both clients use the current gateway. The previous client keeps its original packager. The candidate checks the locked local catalog and runs the current delivery checks. Stop the database with Ctrl+C and discard the fixture afterward.

This optional check uses a local test identity, disposable Chrome and an in-memory native credential store. The standard release drill (`node scripts/test-cloud-cutover.cjs`) still requires system browser handoff and macOS Keychain. Hosted recovery, signed app interaction and physical device checks remain separate.

## Browser dashboard

[Sync GPUI dashboard](../.github/workflows/web-dashboard.yml) checks the files Cargo actually compiled into the browser workspace and Guide worker. See the [Mac and Cloud parity map](APP-PARITY.md) for view ownership. A change to a shared Rust component, embedded asset, build script or dependency triggers a rebuild with Rust 1.100.1 and wasm-bindgen 0.2.130. Mac-only changes skip compilation. Pull requests test the bundle with read-only permissions.

On main a separate job commits only the generated JS, Wasm and `web-gpui/assets.sha256` using the built-in Actions token. A newer push supersedes an older build. Vercel copies the tracked bundle during `website/sync.sh`. Wait for the generated commit to deploy before checking the live dashboard.

Run `sh scripts/build-web-gpui.sh --check` and `node scripts/test-web-bindings.mjs` locally to verify freshness and run the shared grader without a browser. Run `node --test scripts/test-guide-speech.cjs scripts/test-cloud-offline.cjs` for all six voices and interrupted offline upgrades. For a forced rebuild, dispatch the workflow on main. If branch rules block the bot's push, use the [manual rebuild](../web-gpui/README.md#rebuild-from-the-repository-root) and include all four generated files in the release PR.

## Study record cutover

The one-time v1 conversion is complete. All writers including the publisher must supply v2 records. Publish with `--delete-data=never`. When adding a database operation, expose it first, promote its callers, verify authenticated requests and then remove the old access path. The production schema must include `hp_actor_get` and `hp_actor_cas` and exclude the retired migration.

Keep the session-aware gateway in place for a client rollback. A pre-change gateway uses generic reads and will fail with the restricted portal grant. Never grant it the publisher identity. Build the previous compatible frontend against the current gateway as in [the recovery rehearsal](../scripts/test-cloud-cutover.cjs). Check receipts, conflicts, drafts and reward totals before reopening writes.

## Gateway identity rotation

The module grants one delegate at a time. The release check exercises replacement against an isolated database, then verifies that the old identity cannot read or update the study record. Use a fresh portal identity separate from the publisher. Prepare the replacement deployment with the new protected value, change the grant with the publisher, promote promptly and verify a profile read and queued write. If promotion fails, restore the previous grant only if that identity is still trusted. Otherwise issue another fresh delegate. Retire stale deployments and credentials after verifying the transition. Never record identity secrets in the release notes.

## Service interruption

Check [monitor and watchdog status](OPERATION-CHECKS.md) and the [external availability runs](https://github.com/SYMBaiEX/hall-pass/actions/workflows/availability.yml). A green signal covers the monitored gateway window and public probes. The [offsite writer](../services/recovery/README.md) is installed and requireBackup is enabled on the release Mac. The [drill](../.planning/quick/20261217-offsite/ALERTS.md) reached GitHub and the operator inbox. Verify a scheduled run and human acknowledgement separately.

For a suspected loss of drafts or repeated server errors, preserve local queues and deploy the current gateway with `HP_PAUSE_STUDY_WRITES=1`. Confirm a nonempty batch and assessment writes receive 503 with a 60-second retry interval. Reads, account deletion and sign-out remain available. Other authentication writes continue. This switch does not freeze the database.

Enable `HP_OPERATIONS=1` on gateway deployments. Supply one five-minute window of just the structured event messages to `node scripts/operation-report.mjs`. Exit 2 means missing samples. Exit 1 flags a pause, three or more server errors affecting at least 5% of a group, or sync p95 at least five seconds over 20 or more requests. The age column measures submitted work only. Offline devices are invisible until they return. Avoid collecting raw URLs, identities, source, tokens or full request logs.

Proposed first responder for this solo deployment is Austin Hamilton. Check affected groups, retries, queued ages, denials and conflicts. Keep an incident record with times, aggregate counts, build and actions. Repair the current schema or promote a deployment proven with the restricted grant. Remove the pause, confirm one queued write reaches both clients once, then check a second reporting window. For a supervised release run `node scripts/operation-monitor.mjs --watch` on a signed-in Mac with the Vercel CLI. Keep it in the foreground. It checks five-minute production windows and sends macOS notifications on transitions. Use `--check` for a single report, `--notify` for one notification cycle or `--drill` for synthetic rejection and recovery. The local report keeps aggregate counters, alert names, timestamps and acknowledgement state. See [incident checks](OPERATION-CHECKS.md) for acknowledgement and escalation.

Sync responses with HTTP 400 or 413, throttling, database retries and rejected edits each use a threshold of at least three affected requests and 5% of the window. HTTP 200 can still include rejected edits. Check the deployed worker and client contract first. Preserve the queue, reload and verify successful sync before clearing. Incomplete log windows trigger monitor failure. Quiet periods cannot resolve a study incident. After a second failing window, pause affected writes if integrity is uncertain and escalate provider failures to the hosting operator. Unattended paging and human acknowledgement remain unverified.

## Restore and deletion

The [checkpoint and restore procedure](BACKUP.md) needs the recovery-capable module. Rehearse it with the release candidate and use independent destinations for the study archive, deletion journal and receipts. See [operation checks](OPERATION-CHECKS.md) for alert thresholds and recovery verification.

Proposed targets are at most one hour of lost acknowledged work and four hours to restore access. The [isolated hosted drill](../.planning/quick/20261217-p0/DATA.md) exercised logical recovery only. Production objectives remain unproven. The service operator must confirm the provider's backup schedule, encryption, restoration rights, retention and purge intervals. Keep the deletion generation journal newer than the backup and independent of its restore point. Without that journal, hold recovery for reconciliation.

Restore into an isolated database, restrict access, invalidate old grants and apply subsequent deletions before opening it. Compare per-profile cursors and draft counts, recover later acknowledged writes, and verify unsent replay and account isolation. A newer device cursor must never be silently reset. Check counts and integrity before reconnecting production. Record timings, loss window and cleanup of test copies. The [two-database drill](../.planning/quick/20261217-readiness/DATA.md) covers synthetic logical records. It does not test provider backups.

## Private support

Route access, deletion, lost work and security reports through [Help](https://hallpasslabs.com/help). The proposed maintainer should check incoming mail daily, prioritize active loss or security reports, acknowledge receipt and confirm resolution privately. Request only platform, release, time, lesson and a brief description. Never request codes, passwords or complete exports. For a missing draft, preserve the device and confirm the sign-in method before any removal. Validate delivery, ownership and closure with a fictional ticket before promising response times.
