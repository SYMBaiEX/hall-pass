# Browser sync and recovery · 2026-12-17

## Scope

- **SYNC-01** — Each actor’s local scan saves new operations, snapshot and import state in one IndexedDB transaction. Before projecting a gateway reply to localStorage, the client saves the reply and submitted IDs in a durable journal. A second transaction checks the writer revision, projects against live text, and commits the snapshot, parents, draft heads, conflicts, cursor, queue removals and journal clearance together. A failed projection leaves the old cursor and outbox intact. Recovery runs before another scan, including after reopening a different tab. New typing during a download keeps the parent the learner actually saw.
- **SYNC-02** — The web client consumes mandatory draft receipts and resolved IDs. The account menu and settings use one dialog. It shows the lesson, reason, cloud and competing text, plus local text when distinct. It supports copying a version, exporting all conflicts to JSON, and choosing a version against the current head. The chosen operation can wait offline. Changes while the dialog was open require another review. Pending conflicts keep the status out of Synced.
- **SYNC-04 integration** — IndexedDB version 1 remains partitioned by full actor ID. The client closes on version changes and exposes `hpStopCloud()` for sign-out and local removal. Account export should include ops, snapshots and meta, including any pending journal or conflicts.

## Evidence

- `node --test scripts/test-cloud-client.cjs` — 33 passed. Includes both reconnect orders using the gateway’s actual catalog validation, batch, paging and compaction functions. Six competing versions survive locally across restart while the gateway retains four for that lesson. Also covers edits during downloads, lease takeover, identity changes, offline resolution and the 50-page status limit.
- `node --test scripts/test-cloud-recovery.cjs` — 8 passed in headless Chrome. Real browser IndexedDB, localStorage and Web Locks with intercepted network responses. Injected aborts at scan, journal and cursor writes, failures at each of three localStorage writes, and a clean committed baseline. Each case reopened two tabs with newer text, checked parent IDs, nondecreasing cursors, one completion and one study day, no echoed credit, empty queue and cleared journal. The narrow-screen dialog case verified paging, restart, version display, stubbed clipboard, real JSON download and explicit resolution.
- `node --test website/server/sync.test.js scripts/test-cloud-offline.cjs` — 29 passed.

## Remaining release evidence

These tests use synthetic profiles and local processes. They do not establish hosted device parity, app-level XP or celebration behavior, a physical power-loss guarantee, or production profile deletion. Server retention is bounded. A fresh profile can recover the versions the gateway still retains. Additional losing versions stay on the originating device until reviewed or that device’s storage is removed.
