# OPS-01 and DATA-01 · Production study recovery

[Plan](PLAN.md) · [Operator instructions](../../../services/recovery/README.md) · [Incident verification](ALERTS.md) · [Mac and Chrome](SYNC.md)

## December 17, 2026 · Chicago time

The Hall Pass production publisher created a checkpoint at 18:42. Snapshots and deletion journals were sealed on the Mac and stored under separate credentials in two private Railway buckets. The writer checked each expiration rule by reading it back from storage. Study objects expire after 30 days and journals after 31. Actual expiration remains to be observed. The service shares one Railway workspace across regions.

The first background attempt waited on iCloud Drive access. The operator allowed access, the interrupted launch was stopped and the existing checkpoint was verified before refresh. The writer reused the original study file with a fresh journal. The reinstalled job completed at 18:46:11 and succeeded again when explicitly triggered at 18:46:30. The Mac reported the first four receipt files uploaded without conflicts. No backup key or Railway credentials are in the repository or receipt files.

At 18:51:32 the job completed automatically. The fifth receipt matched its local copy and iCloud reported a successful upload. A fresh rehearsal from that checkpoint restored and compared all seven rows in 1.225 seconds. This verifies the first scheduled interval on the original Mac.

The Mac monitor now requires a verified round trip in the last ten minutes. It checks the local receipt status, not iCloud upload completion. The [external runner](https://github.com/SYMBaiEX/hall-pass/actions/runs/50195431259) accepted its new signal. Check replication separately with `swift services/recovery/check-receipts.swift`.

## Recovery evidence

The operator ran `node services/recovery/rehearse.mjs` against the live archive. The first harness attempt stopped before import because the disposable database required a different private key format for its ephemeral identity. The next two runs completed in 1.37 and 1.04 seconds on this Mac. Each fetched the latest independently pinned encrypted pair from Railway, imported seven rows into a new in-memory loopback database and compared the entire study export and deletion manifest. Both passed. These times cover a small logical restore. They exclude account recovery, replacement hardware and cutover. No production import or change of portal grants occurred.

Sixteen storage, signal and incident checks passed twice. The [synthetic hosted exercise](SYNC.md) separately confirmed that later deletions survived restore and both reconnect orders preserved queued edits.

## Open items

Record a tested copy of the key outside the writer Mac. Verify recovery from a clean operator host, identity-provider recovery, actual expiration and a representative recovery time. Stop source mutations and reconcile changes through the loss boundary before any live cutover. Keep the target isolated whenever receipt coverage cannot be confirmed.
