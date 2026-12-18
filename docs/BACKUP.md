# Recover Hall Pass accounts, subscriptions and study data

Use [the operator CLI](../scripts/backup.mjs) with [the matching database module](../services/spacetime/src/recovery.rs). Run `node --test scripts/test-backup.mjs` with the loopback host on port 3700 to rehearse recovery without reading any production data. The release check includes this rehearsal. With an authenticated SpacetimeDB publisher, `node scripts/check-maincloud.mjs --maincloud` also rehearses capture, a later deletion, a newer write, isolated import and readback on temporary Maincloud databases with synthetic records.

## Active backup

The December 17 rollout uses the private [Hall Pass recovery project](https://railway.com/project/a6782be1-cbef-4ea2-b42b-b7b533cc566b). The production environment has two dedicated stores with independent credentials.

| Store | Region | Verified expiration rule |
| --- | --- | --- |
| hall-pass-study | San Jose | 30 days |
| hall-pass-deletions | Virginia | 31 days |

Both share the same Railway workspace. The operator Mac keeps a separate copy of each receipt in iCloud Drive. The background job uses the signed-in publisher and checks the latest pinned pair before refreshing. A sleeping or logged-out Mac interrupts the schedule. The external monitor requires a recent report. Check the [runbook](../services/recovery/README.md) for live recovery tests and the [evidence](../.planning/quick/20261217-offsite/RECOVERY.md) for limits.

## Scope and limits

Recovery format 2 captures durable learner records in one transaction. A later journal records deletion generations plus the version and SHA3-256 digest of each surviving record. Both artifacts contain private identifiers. The journal contains no draft text. A study-only archive can seed a fresh capture during upgrade. It cannot pass verification as a complete account backup.

| Recovered state | How access returns |
| --- | --- |
| Verified email ownership | The actor and original verification timestamp reserve the account. Use **Forgot password?** on Mac or web. A new proof to that same inbox creates a new password and credential ID. Registration cannot claim an existing reservation. |
| Google, GitHub or OIDC | Sign in again with the same provider and stable subject. Keep the provider configuration and issuer unchanged. Provider names and emails refresh at sign-in. Never join accounts by matching email. |
| Profiles and subscriptions | Preserve each actor's Stripe customer and checkout references. Reconcile with Stripe before reopening. The gateway checks current access again at sign-in. |
| Learning history | Restore v2 sync records, cursors, progress, achievements, drafts, conflict history, replay receipts and verified Python assessment credit. Reconnect the original profile to replay queued edits. |
| Deletions | Apply the latest deletion generations before import. A new signup after deletion gets a different actor. |

Checkout can create a profile before the learner chooses a display name. Profiles can contain a name, billing state, or both. Billing state includes Stripe customer and checkout references, retry identifiers and temporary locks. Use a matching restore module that accepts these profiles. The archive does not contain card details or Stripe's subscription ledger.

The module excludes password verifiers, one-time proofs, incomplete registrations, sessions, OAuth grants, in-progress assessment attempts, rate counters and plan-update requests. Device-only notes, Guide conversations and unsynced edits require the original device or its backup. Keep provider application credentials, email delivery configuration, Stripe access and the archive key in separately recoverable operator storage. Losing those dependencies requires separate recovery.

## If production SpacetimeDB is lost

1. Take the gateway offline for all account, billing and study mutations. A study-only pause still permits deletions. Stop the writer, preserve the receipts and record the last possible write time. Keep local queues intact.
2. Fetch the latest pinned pair using the [offsite runbook](../services/recovery/README.md#recover-onto-another-mac). Compare the newest independent receipt, both store inventories and the last verified monitor time. If stale, use the explicit salvage procedure. Do not select an earlier journal.
3. Reconcile the interval between the journal and loss using independent records of accepted writes, registrations, resets and deletions. Check payment changes with Stripe. A five-minute schedule does not guarantee that the last five minutes survived. If coverage is uncertain, keep the recovered target isolated.
4. Publish the tested module to a **new empty Maincloud database** without a portal grant. Follow [restore and check](#restore-and-check). Run the read-only [billing check](../services/recovery/README.md#reconcile-subscriptions) against that same checkpoint. Investigate any missing customer before enabling checkout. Do not create customers or subscriptions as a repair.
5. Verify the destination identity and name. The production gateway pins `hall-pass-labs-prod`. Only after isolating the old source and confirming the name is free, use [SpacetimeDB rename](https://spacetimedb.com/docs/reference/cli-reference/) to assign that name to the verified destination. Confirm the name resolves to its exact identity. Issue a fresh portal grant and redeploy the isolated gateway with the new delegate, keeping the existing OAuth configuration, Cloudflare delivery and Stripe account. Follow [gateway rotation](RELEASE-OPERATIONS.md#gateway-identity-rotation).
6. Check fresh sign-in on both clients, subscription status, assessment credit, a queued edit replay and a deleted account. Preserve the old recovery directory, keys and receipt mirror. Configure a **new** backup source for the new database identity with separate empty receipt directories. Initialize and verify its first backup, then enable scheduling and check the independent monitor before reopening. Never initialize over an existing archive.

The module refuses oversized captures rather than truncating them. It allows up to 16,384 rows and 8 MiB of serialized data per capture, subject to transport and host limits. Test representative volumes before setting recovery objectives. Use provider recovery when a full snapshot cannot fit or a current journal indicates that acknowledged updates are missing.

## Operator preparation

1. Use a publisher-controlled environment outside the web runtime. The portal identity cannot take a snapshot or run the import. Identify the exact source database by its 64-character lowercase hexadecimal identity. The CLI targets Maincloud. The optional first flag `--loopback` selects only the test host on 127.0.0.1 port 3700.
2. Prepare two separate operator-owned directories with mode 0700. Keep the journal on independent durable storage with retention protection. Use fresh paths per capture. Files are created exclusively with mode 0600, and the CLI flushes file and directory writes. Store the SHA-256 journal receipt in an independently administered append-only record associated with the source identity and capture time. Keep old receipts when advancing the current one.
3. Supply a uniformly random 32-byte binary key via descriptor 3 and the authorized publisher token via descriptor 4. The examples reference protected file paths supplied by an operator secret manager. Do not put secret values in arguments, command history, logs or the repository. Escrow the data key separately and retain a key reference until both artifacts expire. Both use AES-256-GCM, fresh random nonces and authenticated context bound to source, role and format.
4. Keep monitoring for generation changes after each capture. A point-in-time journal cannot establish that no later deletion occurred. Before cutover, stop mutations on the source, including account deletion, and capture the final journal. The study pause alone leaves deletion enabled. If the source has been lost, independently reconcile deletions and accepted writes through the loss boundary. Hold the target offline if receipt freshness or coverage cannot be established.

## Scheduled checkpoint

For the [offsite writer](../services/recovery/README.md), configure separate private object stores and independently retained receipts. It performs the CLI steps below in private temporary directories, downloads fresh copies and verifies both before publishing the receipts. The following examples also work with independently managed mounted stores.

Mount three separately administered private directories per source. Initialize with a full checkpoint, then run `refresh` every five minutes. Use a single writer per source. Alert on failures or missed runs. Confirm mount health and retention independently. Distinct paths alone cannot establish separate failure domains.

```sh
node scripts/backup.mjs checkpoint "$SOURCE_ID" "$SNAPSHOT_DIR" "$JOURNAL_DIR" "$RECEIPT_DIR" 3<"$KEY_FILE" 4<"$SOURCE_PUBLISHER_FILE"
node scripts/backup.mjs refresh "$SOURCE_ID" "$SNAPSHOT_DIR" "$JOURNAL_DIR" "$RECEIPT_DIR" 3<"$KEY_FILE" 4<"$SOURCE_PUBLISHER_FILE"
```

For capture commands on a host already authenticated as the publisher, put `--publisher-cli` before the command and omit descriptor 4. This keeps publisher access inside the SpacetimeDB CLI. Restore still requires descriptor 4 for the destination.

```sh
node scripts/backup.mjs --publisher-cli refresh "$SOURCE_ID" "$SNAPSHOT_DIR" "$JOURNAL_DIR" "$RECEIPT_DIR" 3<"$KEY_FILE"
```

Every successful run writes a new encrypted journal. A refresh first authenticates the previous pair, then checks the source for newer deletions and study changes. It reuses the immutable study file for deletion-only or unchanged data until its age reaches 30 minutes. Newer live records require a full capture immediately. A failed reconciliation stops publication. Investigate incomplete artifacts and concurrent edits before taking a fresh checkpoint. A delayed refresh can repair a stale but intact pair.

The CLI reads back and reconciles both encrypted files before writing the independent JSON receipt. Retain `<checkpoint>.json`, `<checkpoint>.journal` and **`<snapshot>.study`** using the IDs in the receipt. Multiple receipts can reference the same study file. Preserve all three objects for the entire retention period of each receipt. Only count a job as successful after its independent copies have been read back and verified. Check the latest receipt against the incident cutoff before opening a restored database.

## Offline health check

Run this read-only check after each scheduled checkpoint exits and from a separate watchdog every five minutes. Use dedicated private directories per source. Serialize the writer and watchdog so the watchdog never reads a partial run. The watchdog needs neither the data key nor a publisher token.

```sh
node scripts/backup.mjs health "$SOURCE_ID" "$SNAPSHOT_DIR" "$JOURNAL_DIR" "$RECEIPT_DIR"
```

The newest journal and receipt must share a checkpoint ID. The receipt must name the newest study file. Both encrypted files must match the independent receipt. The watchdog measures age using database timestamps in that receipt. Recopying files cannot refresh their age. Keep the watchdog clock synchronized.

| Result | Operator action |
| --- | --- |
| Exit 0, JSON status `current` | Record `snapshotAgeSeconds` and `journalAgeSeconds`. |
| Exit 1, JSON status `stale` | The snapshot is at least one hour old or the journal is at least 15 minutes old. Alert the operator, check the last scheduled job and run a fresh checkpoint. |
| Exit 1 with a diagnostic on stderr, or no watchdog result | Alert the operator. Check the scheduler, storage mounts, receipt store and clocks. Keep suspect files for investigation. Never use an older successful pair to silence a missing receipt. |

This check trusts the independently administered receipt store. It cannot detect removal of a complete run from all three stores within the age window. Monitor the scheduler separately and retain the latest receipt outside the backup system. Continue to rehearse decryption, later deletion coverage and restore.

## Recover from the latest receipt

Fetch the newest trusted receipt and its two referenced files into three private directories. Verify the source and receipt against the independent record. Run the first command offline with the data key. Only after checking coverage through the incident cutoff, use the second command with a separate empty database as described under Restore and check.

```sh
node scripts/backup.mjs verify-latest "$SOURCE_ID" "$SNAPSHOT_DIR" "$JOURNAL_DIR" "$RECEIPT_DIR" 3<"$KEY_FILE"
node scripts/backup.mjs restore-latest "$SOURCE_ID" "$SNAPSHOT_DIR" "$JOURNAL_DIR" "$RECEIPT_DIR" "$TARGET_ID" 3<"$KEY_FILE" 4<"$TARGET_PUBLISHER_FILE"
```

Both commands authenticate the artifacts and their timestamps. They reject stale, incomplete or divergent heads and never fall back to an earlier receipt. For a delayed recovery, establish final coverage independently and use the explicit file commands below. Those commands do not enforce a wall-clock age limit.

## Capture and verify explicit files

Run from the repository root. `SOURCE_ID`, `SNAPSHOT` and `JOURNAL` are the source identity and two fresh file paths. The commands report counts, database timestamps in microseconds and encrypted artifact receipts. A failed write may leave a partial file. Use a new filename on retry.

```sh
node scripts/backup.mjs capture "$SOURCE_ID" "$SNAPSHOT" 3<"$KEY_FILE" 4<"$SOURCE_PUBLISHER_FILE"
node scripts/backup.mjs journal "$SOURCE_ID" "$JOURNAL" 3<"$KEY_FILE" 4<"$SOURCE_PUBLISHER_FILE"
```

Obtain `HEAD_RECEIPT` from the independent record of the latest journal covering the incident. Never compute it from the file being recovered. The offline check needs only the data key.

```sh
node scripts/backup.mjs verify "$SOURCE_ID" "$SNAPSHOT" "$JOURNAL" "$HEAD_RECEIPT" 3<"$KEY_FILE"
```

Verification requires a later source timestamp. A newer generation removes the corresponding actor in the older capture, including a learner who had registered again before the snapshot. Missing or regressed deletion generations fail verification. Every remaining row must match the later journal exactly. Any concurrent edit, registration with new study data, unexplained removal or version mismatch stops the import. Recover the missing writes from a newer capture or a provider restore and reconcile again. Never bypass this by selecting an earlier receipt.

## Restore and check

Provision a separate empty database with the current module and no portal grant. Use its exact identity as `TARGET_ID`. The destination publisher may differ from the source.

```sh
node scripts/backup.mjs restore "$SOURCE_ID" "$SNAPSHOT" "$JOURNAL" "$HEAD_RECEIPT" "$TARGET_ID" 3<"$KEY_FILE" 4<"$TARGET_PUBLISHER_FILE"
```

The database checks publisher, target identity, emptiness, row types, versions and journal hashes in one transaction. The CLI then compares the target manifest and full projected records. A transport or readback error can occur after commit. Isolate and inspect that target before retrying. The reducer refuses to overwrite existing records.

Before granting access, independently confirm the latest deletion receipt, restored account ownership, active cursors, draft counts, queued-edit replay and removed-account isolation. Rehearse on both clients. Record aggregate timings and outcomes. Follow [release operations](RELEASE-OPERATIONS.md) to switch the gateway. This tooling does not configure continuous replication, key custody, remote retention, automatic scheduling or provider backups.
