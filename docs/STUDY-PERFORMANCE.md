# Study progression and performance

## What unlocks

The combined study plan follows 751 lessons across 12 stages. Each subject also has its own entry point in Paths. A learner can start another subject at lesson one. Within a subject, course and chapter boundaries follow the order in the module. In the combined plan, the interleaved plan order also applies.

- Browse future course outlines. The first gap sets the limit for opening a task, even with an old bookmark, search result, saved position or Guide action.
- A successful submitted check unlocks the following step. Practice runs, failed submissions and drafts give no new access. Completed lessons can be repeated without another XP award. Earlier credits beyond a gap stay on the record.
- The browser checks short answers and sequences directly, executes code in the existing isolated worker and uses the Rust grader for simulations and writing structure. Written work requires a rubric self-review. Record the result to continue. A changed exercise revision reopens that step.
- Local records and published curriculum are learner-controlled. A signed-in browser can still request raw study data. This is sequencing for self-study. It provides no independent verification of authorship or mastery.

## Measurements

Apple M5 Pro, arm64 macOS, Rust 1.100.1 release profile, Node 26.13.1. Seven paired trials alternated execution order. Values are medians with observed ranges. The benchmark uses the eight shipped catalogs and disposable learner profiles. It never reads a personal profile.

| Workload | Before | After |
| --- | ---: | ---: |
| Find the first unearned plan lesson, fresh profile | 77.945 µs (72.257–78.905) | 0.066 µs (0.061–0.072) |
| Completed practice list plus recommendation | 878.6 µs (848.9–885.5) | 144.4 µs (142.8–153.6) |
| Read and validate the library, then resume | 4.79 ms (4.76–5.25) | 4.71 ms (4.67–4.79) |
| Atomic save with filesystem sync | 4.03 ms (3.99–4.08) | 4.00 ms (3.99–4.04) |
| Native benchmark process CPU | 0.75 s (0.72–0.75) | 0.22 s (0.21–0.22) |
| Native benchmark peak RSS | 21.00 MB (20.89–21.15) | 21.05 MB (20.99–21.17) |
| Fresh Node process, import and read catalog | 34.78 ms (31.98–36.84) | 3.99 ms (3.88–6.36) |
| Node process CPU including startup | 54.53 ms (53.01–56.52) | 23.84 ms (23.30–24.54) |
| Node peak RSS | 124,432 KiB (124,384–124,496) | 57,680 KiB (57,600–57,744) |

Native CPU includes 4,000 fresh lookups, 250 queue builds with all 919 lessons completed, 22 saves, 10 library loads, setup, warmups and assertions. The queue comparison uses the original unrestricted queue versus the new learner-visible queue, with all 919 keys eligible and no outstanding recommendation in both runs. Desktop drawing, GPU load, app launch, hosted database latency and network round trips are outside these timings.

The first iteration reduced fresh resume to 194 ns and the completed queue to 330 µs. The second removed repeated ID formatting and avoided building a recommendation index when all work is complete and no reviews are due. Repeated runs showed little further difference in loading or synced saves. To reduce writes, notes and drafts now share a 500 ms save window. Navigation, a submission and normal shutdown flush pending edits. Abrupt termination can lose the last unsaved interval.

| Storage or transfer workload | Before | After |
| --- | ---: | ---: |
| Fully completed profile, bytes | 368,428 | 301,397 |
| Private generated bundle, bytes including index | 17,711,105 | 10,006,190 |
| Material bodies alone, simulated gzip bytes | 27,692,132 | 373,330 |
| Lesson JSON plus material bodies, simulated gzip bytes | 27,995,609 | 676,807 |

Transfer totals model one cold open of each of the 200 lessons with materials. The old client fetched a subject-wide file. The new client fetches only referenced items, up to four parallel requests in this catalog. The model compresses each body separately with gzip level 6. It excludes headers, application assets, the initial catalog, WASM and optional language runtimes. Real network savings depend on hosting and caching.

## Repeat locally

Use the same machine and catalogs. Save the original release benchmark executable, private generated content module and generated data before switching versions. For older source, use the same example with `practice::queue` in place of `practice::available`. Keep those snapshots outside public output. The original snapshots for this run are in the ignored `.build/earned` directory on the development machine.

```sh
(cd website && npm test)
cargo build --release --locked --example study_bench
python3 scripts/bench-study.py .build/earned/before target/release/examples/study_bench \
  --web .build/earned/before.mjs website/server/read.js \
  --data .build/earned/before-data website/.study/data --check
```

For a single run without historical snapshots use `cargo run --release --locked --example study_bench`. The comparator's optional `--check` budgets compare against the original implementation. For future side-by-side comparisons omit that flag. Regenerate the archive and its index together before serving locally. The hosted function must include `server/content.bin` as specified by the Vercel configuration.
