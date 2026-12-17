# Hall Pass release operations

## Supported build

Mac 0.1.21 (24), the web client and catalog from the same tag, worker 2026.12.17-cloud.2, the direct gateway and strict SpacetimeDB module form one release. Run `npm run check:release` with the local database host on port 3700 before distribution. Update the Mac app and reload existing tabs before editing. Retain each device's work through the change.

## Study record cutover

A fresh database starts at v2. Publish the default module. Only a populated v1 database requires the following one-time procedure.

1. Stage the site and check help, account options, reader and installer version. Count the private study rows with the publisher identity. This transaction has a hard prelaunch limit of 16 profiles. Stop writes during a populated rollout.
2. Build the module with `--features prelaunch-migration`. Save it separately from the default build. Publish with `--delete-data=never`. Call `migrate_study_records` as publisher with the observed row count. Any count or schema mismatch aborts the transaction. Calling it twice must preserve versions. Draft parents, seen IDs, event sequences and cursors survive the conversion.
3. Replace the migration module with the default build and promote the matching gateway and site. Run `hp_cleanup` and verify `SELECT done FROM retention_cursor` and the original study row count. Confirm the deployed module no longer exposes the migration. Check login, draft receipts, sign-out and cross-device replay before expanding access. The [rehearsal](../scripts/check-release.sh) exercises both builds on the same database.
4. Roll forward with the v2 schema. A v1 deployment cannot read the current state. No publisher token belongs on a device or in the portal.

## Gateway identity rotation

The module grants one delegate at a time. The release check exercises replacement against an isolated database, then verifies that the old identity cannot read or update the study record. Use a fresh portal identity separate from the publisher. Prepare the replacement deployment with the new protected value, change the grant with the publisher, promote promptly and verify a profile read and queued write. If promotion fails, restore the previous grant only if that identity is still trusted. Otherwise issue another fresh delegate. Retire stale deployments and credentials after verifying the transition. Never record identity secrets in the release notes.

## Service interruption

For a suspected loss of drafts or repeated server errors, preserve local queues and deploy the current gateway with `HP_PAUSE_STUDY_WRITES=1`. Confirm a nonempty batch and assessment writes receive 503 with a 60-second retry interval. Reads, account deletion and sign-out remain available. Other authentication writes continue. This switch does not freeze the database.

Enable `HP_OPERATIONS=1` on gateway deployments. Supply one five-minute window of just the structured event messages to `node scripts/operation-report.mjs`. Exit 2 means missing samples. Exit 1 flags a pause, three or more server errors affecting at least 5% of a group, or sync p95 at least five seconds over 20 or more requests. The age column measures submitted work only. Offline devices are invisible until they return. Avoid collecting raw URLs, identities, source, tokens or full request logs.

Proposed first responder for this solo deployment is Austin Hamilton. Check affected groups, retries, queued ages, denials and conflicts. Keep an incident record with times, aggregate counts, build and actions. Repair the current schema or promote a previously proven v2 deployment. Remove the pause, confirm one queued write reaches both clients once, then check a second reporting window. External paging and a live incident drill remain open.

## Restore and deletion

Proposed targets are at most one hour of lost acknowledged work and four hours to restore access. These are goals pending a hosted drill. The service operator must confirm the provider's backup schedule, encryption, restoration rights, retention and purge intervals. Keep the deletion generation journal newer than the backup and independent of its restore point. Without that journal, hold recovery for reconciliation.

Restore into an isolated database, restrict access, invalidate old grants and apply subsequent deletions before opening it. Compare per-profile cursors and draft counts, recover later acknowledged writes, and verify unsent replay and account isolation. A newer device cursor must never be silently reset. Check counts and integrity before reconnecting production. Record timings, loss window and cleanup of test copies. The [two-database drill](../.planning/quick/20261217-readiness/DATA.md) covers synthetic logical records. It does not test provider backups.

## Private support

Route access, deletion, lost work and security reports through [Help](https://hallpasslabs.com/help). The proposed maintainer should check incoming mail daily, prioritize active loss or security reports, acknowledge receipt and confirm resolution privately. Request only platform, release, time, lesson and a brief description. Never request codes, passwords or complete exports. For a missing draft, preserve the device and confirm the sign-in method before any removal. Validate delivery, ownership and closure with a fictional ticket before promising response times.
