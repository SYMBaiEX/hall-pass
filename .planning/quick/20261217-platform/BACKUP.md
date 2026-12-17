# OPS-01 and DATA-01 · 17 December 2026

[Operator procedure](../../../docs/BACKUP.md) · [Database boundary](../../../services/spacetime/src/recovery.rs) · [CLI](../../../scripts/backup.mjs) · [Release fixture](../../../scripts/test-backup.mjs)

The release gate now exercises a publisher-only encrypted study capture, independently captured deletion journal, offline verification and atomic restore. The rehearsal created and removed two fresh loopback databases on port 3700. It used temporary identities, a synthetic Unicode draft and ephemeral keys. It never connected to production.

- The scheduler command wrote two encrypted artifacts and a third, separate receipt after verifying both files. The receipt matched the stored bytes and offline verification passed. The same-directory journal and receipt configuration failed.
- A deletion generation advanced from one to three after capture. The restored database retained the final marker, excluded the deleted actor and restored the other learner's exact profile, study record version, cursor and receipts. A simulated offline retry acknowledged the original edit and advanced the cursor once for the unsent draft.
- The portal could not capture or restore. Wrong source, wrong key, changed ciphertext, wrong receipt, an older journal, missing journal, insufficient file privacy, active portal, same destination and nonempty destination all refused recovery. An unsupported row rolled the preceding insert back. The reducer also rejected a manifest hash mismatch.
- A later accepted edit blocked stale restoration. A malformed cursor failed the same state validator used by normal sync.
- `node --test scripts/test-backup.mjs`, all 18 sync tests, and strict Wasm Clippy passed. The local run time includes provisioning and failure cases and does not establish a production recovery objective.

Keep both gates open. Production still needs independent durable storage, scheduled capture, continuous or independently reconciled deletion coverage, a trusted latest receipt, key escrow, identity recovery, provider backup and retention confirmation, and a timed production-equivalent drill. A study-only capture cannot recover login credentials. Older paired files and their older receipt cannot prove freshness.
