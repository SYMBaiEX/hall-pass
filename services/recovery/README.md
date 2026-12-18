# Independent account and study archive

Run the writer on an operator Mac with a signed-in SpacetimeDB publisher CLI. The job encrypts a consistent [account and study snapshot](../../docs/BACKUP.md#scope-and-limits) and a later deletion and version journal before upload. Recovery keys stay outside object storage. The writer cannot automatically promote a restore.

## Setup

1. Install dependencies with `npm ci --prefix services/recovery --ignore-scripts` and run `npm test --prefix services/recovery`. The tests use synthetic records and two loopback HTTP services.
2. Prepare two dedicated private [Railway buckets](https://docs.railway.com/storage-buckets) with separate credentials. Use different regions where available. Configure a single enabled whole-bucket expiration rule of 30 days for study and 31 days for the journal. The writer checks these proposed limits before every upload. Confirm actual deletion with the provider. A shared control plane is still a common failure domain. Lifecycle rules do not ensure immutability.
3. Run `node services/recovery/agent.mjs prepare` once for a **new** source. This creates a private directory in `~/Library/Application Support/Hall Pass Recovery`, an empty pins directory and a random 32-byte data.key. Escrow and test the key independently before relying on the archive. Never regenerate it as a repair.
4. In that directory install config.json as an operator-owned 0600 file using a secret manager. Set source to the exact lowercase 64-hex database identity. Set study and journal to separate objects, each with endpoint, bucket, region, accessKeyId and secretAccessKey. Use the virtual-hosted base endpoint and the actual bucket ID. Set receiptMirror to the absolute path of another private, empty 0700 directory on independently retained storage. Keep files downloaded locally. For a synchronized directory, verify replication from another device. A local write receipt cannot prove replication.
5. From the checkout run the following commands with a single writer. Initialization requires an empty prefix in both stores and no previous pins.

```sh
node services/recovery/worker.mjs initialize
node services/recovery/worker.mjs verify
node services/recovery/agent.mjs install
node services/recovery/agent.mjs status
```

The status command exits successfully when the job is registered and its latest receipt reports verified readback in the last ten minutes. Check the current time against checkedAt and inspect the mirror separately. Kickstarting a job tests its launch context. Only an unprompted run tests the interval.

Installation stages the runtime outside the checkout. It registers org.hallpass.recovery at login and every five minutes while the user session is active. Reinstall after changing code or upgrading Node or the publisher CLI. Once two scheduled round trips have succeeded, enable requireBackup in the [monitor settings](../../docs/OPERATION-CHECKS.md). The private backup-status.json in Hall Pass Operations records success only after ciphertext readback, authenticated reconciliation and local readback of both receipts. A failed writer or a lapse of ten minutes must prevent a healthy external signal. The monitor and archive share the Mac's availability. Check the independent workflow after sleep or logout.

## Test a live archive on the operator Mac

Run the following from the checkout with the pinned standalone host installed and no concurrent capture. The receipt command applies to an iCloud Drive mirror. It requires the newest file to be uploaded, conflict-free and identical to the local copy. A local write alone cannot establish this.

```sh
cargo build --manifest-path services/spacetime/Cargo.toml --release --locked --target wasm32-unknown-unknown
swift services/recovery/check-receipts.swift
node services/recovery/rehearse.mjs
```

The rehearsal downloads and authenticates the latest pair into new private directories. It starts an in-memory SpacetimeDB host on a random loopback port with ephemeral keys. It checks the port owner before each request and imports into a newly created database without a portal. Both the full export and the version and deletion journal must match. The report includes the row count, UTC snapshot and journal times, and elapsed time. The host terminates and the temporary files are removed. A rehearsal has no destination argument and cannot promote its result.

For a first launch with an iCloud mirror, check that the background job can open the selected folder. If macOS asks for permission, verify the requester before allowing access. If it stalls, inspect `launchctl print gui/$(id -u)/org.hallpass.recovery` and the last verification time. A lock left by an interrupted job must be inspected as described below.

## Investigate a failed verification

Run `node services/recovery/agent.mjs status`. A `failedCheck` ending in `-schema` identifies a rejected record type. A `coverage` failure means the recovery format does not cover accounts. Compare the product writer, backup validator and restore reducer using synthetic records. Keep raw records and child process errors out of logs. Never drop a rejected row or reinitialize the archive to clear an alert.

After repairing validation, run `node services/recovery/worker.mjs refresh` between scheduled runs with the existing keys and receipts. Once verified, run `node services/recovery/agent.mjs install` to replace the staged code. Confirm a later unattended refresh, check the mirrored receipt and rehearse the latest restore as above. Check `node scripts/operation-agent.mjs status` and the Hall Pass availability workflow for recovery.

## Recover onto another Mac

Stop the writer and preserve evidence. On a clean host restore the private configuration with read-only bucket access, separately escrowed key and both receipt directories. If the writer was lost, first establish the newest receipt from independent records and reconcile both bucket inventories with it. Reconstruct local pins only after that check. Do not initialize a new archive. Use a new absolute destination.

```sh
node services/recovery/worker.mjs fetch "$EMPTY_DESTINATION"
```

The new directory contains study, journal and pins. Follow [verified restore](../../docs/BACKUP.md#recover-from-the-latest-receipt) into a separate empty database. The destination publisher is supplied separately. Reconcile writes and erasures through the incident, verify account ownership and check both clients before reopening access.

If the writer fails, check the two bucket listings, replication state, CLI access, clocks, lifecycle rules and the latest independently held receipt. An interrupted writer can leave capture.lock. Confirm there is no active job and investigate partial uploads before removing an empty lock. A missing latest artifact, an unpinned upload or divergent pins blocks recovery. Never select an older journal to clear an alert. Use `node services/recovery/agent.mjs uninstall` to stop scheduling without deleting recovery material.

## Prolonged outages

Ordinary verification stops when the journal is 15 minutes old or the snapshot is one hour old. If production cannot create another checkpoint, set `INDEPENDENT_CHECKPOINT` to the exact checkpoint field from the latest independently retained receipt. Both stores and both receipts must agree with it. Use a new absolute path for the copy.

```sh
node services/recovery/worker.mjs salvage "$EMPTY_DESTINATION" "$INDEPENDENT_CHECKPOINT"
node services/recovery/rehearse.mjs --salvage "$INDEPENDENT_CHECKPOINT"
node services/recovery/billing.mjs --salvage "$INDEPENDENT_CHECKPOINT"
```

Salvage checks integrity and leaves monitoring unchanged. Even a successful drill reports unconfirmed coverage. Use the receipt's snapshot field for the .study filename, checkpoint field for the .journal filename and journalReceipt field for the expected digest. Follow [explicit verification](../../docs/BACKUP.md#capture-and-verify-explicit-files) and [incident reconciliation](../../docs/BACKUP.md#if-production-spacetimedb-is-lost) before restoring service.

## Reconcile subscriptions

Run `node services/recovery/billing.mjs` from the checkout against the same independently pinned checkpoint. Supply `VERCEL_ENV=production`, the production `HP_STRIPE_PRICE` and `HP_STRIPE_PORTAL`, and a restricted live `HP_STRIPE_KEY` via a private operator environment. Use read access to prices, subscriptions, customers and Checkout Sessions only. Keep Stripe credentials out of the backup job.

The check reads all subscription pages for the configured Hall Pass price, checks customer and checkout ownership, and uses the gateway's current access rules. A missing or shared customer, inconsistent checkout, overlapping subscriptions or incomplete response blocks a clean result. A canceled subscription is historical. An account needing payment attention does not regain paid access through the restore. Compare the reported journal time with the database rehearsal. Never reassign a customer by email or replay a checkout request to repair a gap.
