# Hall Pass release evidence

17 December 2026 · Source baseline `162e3b8` plus local changes in this audit · [Decision and backlog](PRODUCTION-READINESS.md)

## What was tested

| Surface | Result | Boundary |
| --- | --- | --- |
| Mac Rust release suite | 202 passed, 12 ignored including the new opt-in benchmark. Strict Clippy passed with all targets and visual tests. Regular release binary rebuilt. | Ignored tests are outside the pass count. The new binary is local. |
| Mac GPUI | Standard smoke logged 38 visual checkpoints including restart, code, failed submission, achievements and pinned medal. Cloud smoke applied a ten-lesson batch, replayed it and processed an empty poll with one change event. A second SQLite connection saw no commit on the idle response. | Isolated profiles and synthetic replies. Repeated cloud smoke after adding the database assertion. |
| Website and cloud | 45 site tests passed, two database tests skipped by default. Cloud suite passed 78 Node checks plus 4 portability and 10 runtime tests, one portability check ignored. | The Node suites overlap. Do not add these counts or double-count Rust integration tests. |
| Local SpacetimeDB | Both opt-in checks passed on a fresh local module with direct reads and again with portal procedure reads. Includes 12 concurrent increments and two logical devices submitting progress. | Local owner identity in both modes. No delegated identity rotation, hosted load or restore test. |
| Browser workflows | Public navigation and guide continuity passed at 1440, 390 and 320 CSS px including reduced motion at 320. Entry, dashboard, account, retry, 12 standard reader cases and GPUI workspace checks passed. | Automated browser fixtures. No independent Safari, physical phone or assistive technology sign-off. |
| Learning content | Assembly, inventory and registry checks passed. 919 previous credit keys retained. All 919 reference solutions passed the browser workspace grader across 20 exercise kinds. | Reference solutions exercise the grading path, including local code execution. This cannot establish that plausible wrong work fails or a beginner can finish. |
| Separate prototypes | 12 classroom tests, two roadmap tests, roadmap consistency and the local Rust platform suite passed with its ignored case excluded. | Fictional records and local services only. |

**Prior production evidence.** The [Mac release record](../.planning/quick/20261217-mac-release/SUMMARY.md) identifies the published build, signing, notarization, public checksums and Sparkle discovery. The [hosted sync run](../.planning/quick/20261217-mac-sync/SUMMARY.md) used temporary identities and separate client profiles on one computer. After offline overlap and reconnect, both restored 10 lessons, 131 XP, Explorer, three stars, three completed quests and six medals. The last poll stayed at cursor 14. That run injected successful grading outcomes and predates these optimizations. This audit made no production changes.

## What changed in the idle path

The Mac previously saved the profile before every poll and committed another snapshot after an empty reply. [Native sync](../src/ui/cloud.rs) now compares the typed profile directly, borrows the saved baseline for diffing, and avoids both snapshot transactions on clean unchanged polls. Initial account adoption, edits and failed writes still trigger persistence. Generation checks protect account switches. A draft edited during the request is saved before the idle decision. The pending queue read and network request remain.

The [browser](../website/cloud.js) still scans before and after the request. It writes the semantic snapshot only for initial import, differences or removals. The client skips acknowledgement metadata on a fully idle reply. The [regression test](../scripts/test-cloud-client.cjs) observed four IndexedDB read-write transactions before the change and zero afterward. It also checks cursor-only progress, in-flight typing and removal from the local snapshot. This counts transaction requests in a fake IndexedDB implementation, not physical disk writes.

Both paths require an empty outgoing batch, unchanged cursor, no additional page, no incoming changes, no acknowledgements and no rejections for the idle shortcut. Expired reviews can advance a cursor without returning a visible change. No new server fields, database migration or polling interval change.

### Native local work per poll

Release mode on Apple M5 Pro, arm64 macOS. [Benchmark source](../src/ui/cloud/idle_bench.rs). One warm-up pair per profile, then seven alternating pairs of 20 iterations. Median of batch means, range in parentheses. Each batch reloads and checks the durable profile, cursor and queue outside the timer. The reference branch models the former serialization, cloning, store and replay calls in the same executable. It is a microbenchmark, not timing two installed releases.

| Profile | Reference, ms | New path, ms |
| --- | ---: | ---: |
| Fresh, 347 bytes | 2.064 (1.915–2.273) | 0.343 (0.325–0.368) |
| 919 passes, 301,397 bytes | 3.787 (3.681–4.024) | 0.398 (0.363–0.427) |

The main benefit is avoiding repeat writes during a study session. The nominal interval is 15 seconds. These numbers exclude authentication, network, database service, rendering and actual edits. They do not predict app launch time, battery life or the delay before another device sees an edit.

### Remaining work worth measuring

* **Gateway reads.** [Sync](../website/server/sync.js) avoids a write for an empty batch but still reads a whole account record, validates each event and selects a page. [Local Node benchmark](../scripts/bench-sync.mjs) used Node 26.13.1, one warm-up and seven batches of 25 calls to normalize and page an already decoded record at its current cursor. With one synthetic 1 KiB draft per selected lesson, 100 drafts occupied 124,676 bytes and took 0.0325 ms median. 919 drafts occupied 1,144,249 bytes and took 0.3226 ms. Both returned zero changes. This isolates scaling of local processing. Storage reads, wire encoding, JSON parsing, network, retry contention and real account distributions are excluded. Measure those before choosing a cursor index or partitioning the record.
* **Cold web start.** [Startup](../website/workspace.js) loads the authenticated catalog in parallel with the GPUI module. Local artifact sizes were 14,893,494 bytes for Wasm, 164,116 for its JS loader and 235,307 for the catalog. Independently gzipped at level 6 these were 5,797,740, 24,964 and 64,563 bytes. These are modeled sizes. Check deployed compression, cache hits, decode and first usable frame on the slowest supported device. Optional language runtimes occupy another 23,971,107 bytes in the generated tree. Do not count the whole tree as startup transfer.
* **Active editing.** The current change leaves active saves and nonempty replay on the Mac UI path. Web draft saving parses and serializes browser practice state in [workspace.js](../website/workspace.js). Profile typing latency with large drafts and a full history. Verify final text across navigation and quit before changing scheduling.
* **Visual review.** The Mac dashboard makes the next lesson prominent. The floating guide overlaps the far-right chapter card in the captured desktop layout. The editor separates Run and Submit. In the 390 px workspace the offline pill sits beside the bottom action area. The 320 px HTML settings fixture keeps the photo and name controls stacked. These are specific reasons to test occlusion, keyboard focus and long values. No blocked click was proven.

## Repeat locally

Run at the repository root on a provisioned Mac with the locked dependencies, browser runtimes and [web build](../web-gpui/README.md). The site test regenerates private study assets. The script below uses browser fixtures. Leave SMOKE unset to check every solution.

```sh
cargo fmt --check
cargo test --release --locked --offline
cargo clippy --release --locked --offline --all-targets --features visual-tests -- -D warnings
cargo test --release --locked --offline --bin hall-pass idle_sync_cost -- --ignored --nocapture
bash scripts/smoke.sh standard
bash scripts/smoke.sh cloud
cargo build --release --locked --offline --bin hall-pass
npm --prefix website test
npm run cloud:test
node scripts/bench-sync.mjs
unset SMOKE
for suite in public-shell workspace-entry dashboard account retries learn gpui-web workspace-exercises
do
  node "scripts/test-$suite.cjs" || exit 1
done
python3 -B scripts/assemble.py --check
python3 -B scripts/inventory.py --check
python3 -B registry/catalog.py check
python3 -B -m unittest discover -s classroom -t .
python3 -B scripts/test_roadmap.py
python3 -B scripts/roadmap.py --check
cargo test --offline --manifest-path platform/Cargo.toml --locked
```

**Database drift observed.** The existing local development database passed both direct tests. In portal mode its read returned HTTP 404, “No such procedure” for `hp_get`. The current module passed both routes on a separate loopback database. This shows how direct-only checks can miss a deployed module mismatch. The original development database was not upgraded. Two synthetic session rows from that failed run may remain there because cleanup used the same missing read procedure. The test now verifies the read route before seeding either row. A new test database persists locally until retired. With the [local server](CLOUD.md#bootstrap-a-fresh-development-host) running, use a fresh local name for the current module.

```sh
export HP_LOCAL_DATABASE="hall-pass-test-launch-$(date +%s)"
sh scripts/spacetime-local.sh publish
HP_DB_MODE=direct sh scripts/spacetime-local.sh test
HP_DB_MODE=portal sh scripts/spacetime-local.sh test
unset HP_LOCAL_DATABASE
```

The [local wrapper](../scripts/spacetime-local.sh) targets loopback, restricts database names and keeps local authentication inside the test process. The tests create synthetic records and attempt cleanup. For an actual release, append the candidate hashes, environment, results, date and named reviewer to the release record. Keep raw profiles, drafts and credentials out of evidence.
