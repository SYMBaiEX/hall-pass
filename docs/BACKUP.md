# Recover Hall Pass study data

Use [the operator CLI](../scripts/backup.mjs) with [the matching database module](../services/spacetime/src/recovery.rs). Run `node --test scripts/test-backup.mjs` with the loopback host on port 3700 to rehearse recovery without reading any production data. The release check includes this rehearsal.

## Scope and limits

A capture reads one consistent transaction. It includes v2 study rows with cursors, draft history and receipts, saved profile names, and deletion generations. A later journal records cumulative deletion generations plus the version and SHA3-256 digest of every live study and profile row. The journal contains no draft text. Both artifacts contain private identifiers.

Passwords, access tokens, sessions, provider state, reset challenges, assessment attempts and marketing preferences are excluded. A recovered service needs a separate identity recovery and verification plan. Preserve existing verified account ownership before allowing new signups against restored data. Never restore old access grants.

The module refuses oversized captures rather than truncating them. It allows up to 16,384 rows and 8 MiB of serialized data per capture, subject to transport and host limits. Test representative volumes before setting recovery objectives. Use provider recovery when a full snapshot cannot fit or a current journal indicates that acknowledged updates are missing.

## Operator preparation

1. Use a publisher-controlled environment outside the web runtime. The portal identity cannot take a snapshot or run the import. Identify the exact source database by its 64-character lowercase hexadecimal identity. The CLI targets Maincloud. The optional first flag `--loopback` selects only the test host on 127.0.0.1 port 3700.
2. Prepare two separate operator-owned directories with mode 0700. Keep the journal on independent durable storage with retention protection. Use fresh paths per capture. Files are created exclusively with mode 0600, and the CLI flushes file and directory writes. Store the SHA-256 journal receipt in an independently administered append-only record associated with the source identity and capture time. Keep old receipts when advancing the current one.
3. Supply a uniformly random 32-byte binary key via descriptor 3 and the authorized publisher token via descriptor 4. The examples reference protected file paths supplied by an operator secret manager. Do not put secret values in arguments, command history, logs or the repository. Escrow the data key separately and retain a key reference until both artifacts expire. Both use AES-256-GCM, fresh random nonces and authenticated context bound to source, role and format.
4. Keep monitoring for generation changes after each capture. A point-in-time journal cannot establish that no later deletion occurred. Before cutover, stop mutations on the source, including account deletion, and capture the final journal. The study pause alone leaves deletion enabled. If the source has been lost, independently reconcile deletions and accepted writes through the loss boundary. Hold the target offline if receipt freshness or coverage cannot be established.

## Scheduled checkpoint

Mount three separately administered private directories. Run the following command once per scheduler invocation. The proposed half-hour interval leaves one retry within the one-hour target. Alert on any failure, missed run or receipt age of one hour. Confirm mount health and retention independently. A check for distinct real paths cannot establish separate failure domains.

```sh
node scripts/backup.mjs checkpoint "$SOURCE_ID" "$SNAPSHOT_DIR" "$JOURNAL_DIR" "$RECEIPT_DIR" 3<"$KEY_FILE" 4<"$SOURCE_PUBLISHER_FILE"
```

Each run creates uniquely named `.study` and `.journal` files. It reads both back, checks the encryption and reconciles the records. Only then does it write the matching `.json` receipt. Accept a checkpoint only after a successful exit and a complete receipt in the independent record. Track the newest verified journal timestamp for the correct source. An incomplete run leaves its artifacts for investigation. Retry with a fresh checkpoint if a concurrent edit prevented reconciliation.

Keep a separate, current deletion journal for the interval after the checkpoint. Before recovery, account for later deletions and writes through the incident cutoff. A scheduled pair alone cannot establish what happened after its timestamp. No scheduler or storage location is provisioned by the CLI.

## Offline health check

Run this read-only check after each scheduled checkpoint exits and from a separate watchdog every five minutes. Use dedicated private directories per source. Serialize the writer and watchdog so the watchdog never reads a partial run. The watchdog needs neither the data key nor a publisher token.

```sh
node scripts/backup.mjs health "$SOURCE_ID" "$SNAPSHOT_DIR" "$JOURNAL_DIR" "$RECEIPT_DIR"
```

The newest checkpoint ID must agree across all three directories. Both encrypted files must match the independent receipt. The watchdog measures age using database timestamps in that receipt. Recopying files cannot refresh their age. Keep the watchdog clock synchronized.

| Result | Operator action |
| --- | --- |
| Exit 0, JSON status `current` | Record `snapshotAgeSeconds` and `journalAgeSeconds`. |
| Exit 1, JSON status `stale` | The snapshot is at least one hour old. Alert the operator, check the last scheduled job and run a fresh checkpoint. |
| Exit 1 with a diagnostic on stderr, or no watchdog result | Alert the operator. Check the scheduler, storage mounts, receipt store and clocks. Keep suspect files for investigation. Never use an older successful pair to silence a missing receipt. |

This check trusts the independently administered receipt store. It cannot detect removal of a complete run from all three stores within the age window. Monitor the scheduler separately and retain the latest receipt outside the backup system. Continue to rehearse decryption, later deletion coverage and restore.

## Capture and verify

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

The database checks publisher, target identity, emptiness, row types, versions and journal hashes in one transaction. The CLI then reads back the target manifest. A transport or readback error can occur after commit. Isolate and inspect that target before retrying. The reducer refuses to overwrite existing records.

Before granting access, independently confirm the latest deletion receipt, restored account ownership, active cursors, draft counts, queued-edit replay and removed-account isolation. Rehearse on both clients. Record aggregate timings and outcomes. Follow [release operations](RELEASE-OPERATIONS.md) to switch the gateway. This tooling does not configure continuous replication, key custody, remote retention, automatic scheduling or provider backups.
