# Storage decision for the academic pilot

**Use Rust, Axum and SQLite WAL on one machine.** Keep the current native profile and browser storage for disconnected learning. The new service handles opt-in exchange and review. No PostgreSQL database or migration was found in this checkout. No external database was inspected, changed or retired.

## Why this boundary

| Option | Fit | Revisit when |
| --- | --- | --- |
| SQLite with rusqlite | Fits the existing Rust toolchain and local classroom rehearsal. One file on a persistent local disk, one writer, concurrent readers. A fair queue orders practice and school writes. | The write backlog exceeds a classroom latency budget, independent application hosts must write, or operations require automatic failover. |
| PostgreSQL or a managed client/server database | A production option when the operational requirements justify another service. Keep SQL and authorization behind the Rust API. | Run a migration and restore rehearsal against the same workload before deciding. Preserve any existing external data until a verified cutover. |
| SpacetimeDB | Rust modules and live subscriptions suit shared classroom presence and collaborative sessions. Offline edits still need a durable client record, reconciliation and explicit sharing. | Prototype one live room with fictional learners. Compare subscription fan-out, disconnect recovery, memory, authorization, operating cost and exportability before moving durable records. |

See [SQLite WAL concurrency](https://www.sqlite.org/wal.html), [when to choose client/server storage](https://www.sqlite.org/whentouse.html), [SpacetimeDB architecture](https://spacetimedb.com/docs/intro/key-architecture/) and [subscription semantics](https://spacetimedb.com/docs/clients/subscriptions). Only SQLite was benchmarked. There is no comparative speed claim.

## Local measurements, December 15, 2026

One release-mode run on the development Mac. Synthetic data only. The first workload invoked the actual Axum handlers, account hashing, session checks and database operations in process. It created 5,000 distinct accounts, then saved one 512-byte note per learner and fetched each learner's records. Every request returned success.

| Operation | Requests | In flight | p50 | p95 | p99 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Register | 5,000 | 16 | 32.45 ms | 36.50 ms | 39.94 ms |
| Save | 5,000 | 100 per batch | 29.66 ms | 56.51 ms | 63.38 ms |
| Read | 5,000 | 100 per batch | 11.22 ms | 20.19 ms | 21.51 ms |

A second workload seeded 250,000 notes across 5,000 synthetic owners. Thirty-two threads used one warm connection each with WAL and synchronous FULL. Each run performed 180,000 reads of 50 notes and 20,000 versioned updates with receipts. Setup time is excluded. There were zero errors in both runs.

| Write scheduling | Write p50 | Write p95 | Write p99 | Slowest write | Mixed ops/s |
| --- | ---: | ---: | ---: | ---: | ---: |
| Direct contention | 0.13 ms | 4.66 ms | 91.10 ms | 3,181.71 ms | 45,017 |
| Ordered queue | 7.79 ms | 9.08 ms | 27.14 ms | 78.68 ms | 28,825 |

Queueing cost throughput and median latency. It substantially reduced long waits during bursts, which matters when a class submits together. The service queues mutations before using its blocking worker slots. Registration uses bounded workers separately.

These short tests exclude network, TLS, real school data, high availability, simultaneous logins by thousands, live subscriptions and long-running maintenance. The measurements support a local pilot. Production sizing requires a sustained test on the intended host with realistic payloads, conflicting edits, interrupted transfers, classroom deadlines, backups and recovery. Keep the database on the same machine as the service. A static deployment or ephemeral function filesystem cannot own this file.

## Reproduce

Run at the repository root. The load rehearsal uses a temporary database and no live endpoint.

```sh
cargo test --release --locked --manifest-path platform/Cargo.toml --bin hall-pass-platform school_day -- --ignored --nocapture
cargo run --release --locked --manifest-path platform/Cargo.toml --bin measure -- --direct
cargo run --release --locked --manifest-path platform/Cargo.toml --bin measure
```
