# Systems studios and independent projects

15 December 2026

Reviewed all 38 lessons in the five source files. The review covered each lesson, worked example, prompt, exercise data, solution, hint, feedback and rubric. The original lesson and exercise IDs, kinds and XP remain unchanged. The examples use fictional systems, deterministic inputs and local Python. They do not require a network, operating system services or access to student records.

| Source | Lessons | Python labs | Expected output lines | XP |
| --- | ---: | ---: | ---: | ---: |
| [CS14](../../curriculum/cs14.json) | 7 | 3 | 29 | 305 |
| [CS15](../../curriculum/cs15.json) | 8 | 4 | 42 | 330 |
| [CS16](../../curriculum/cs16.json) | 8 | 4 | 68 | 310 |
| [CS17](../../curriculum/cs17.json) | 7 | 3 | 36 | 260 |
| [CS18](../../curriculum/cs18.json) | 8 | 4 | 56 | 330 |

Learners should already know Python functions, lists, tuples, dictionaries, exceptions, byte arithmetic, basic complexity and coordinate geometry. These five courses use neither calculus nor probability. CS14 builds on the tiny machine and memory studies in CS04 and CS07. CS15 uses the scheduling and replication models from CS07. CS16 reuses CS05 search and CS15 replay principles. CS17 connects the validation and ordering rules from CS08 and CS16. CS18 assumes vectors from CS03 plus the canvas and interaction work in CS09.

Five local Mermaid diagrams trace nested calls, a scheduling tie, an interrupted commit, clock-field migration and display layering. Each has a prose explanation. Their source passed the renderer's syntax and size prechecks. The separate app test exercises rasterization after assembly.

## CS14 · Byte machines and allocation

- `cs14-byte-addressed-machine` now teaches a return stack. The task defines every operand, initial register state, instruction cost and fault. Tests check nested CALL and RET, byte wrap, a load after a store, invalid addresses and a bounded loop. The nested program executes ten steps at cost 12 and finishes with registers [0, 253, 253].
- `cs14-first-fit-arena` derives four-byte alignment and accounts for a tail too short to allocate. Tests include invalid interior and repeated frees, failed requests, zero capacity and merging on both sides. `cs14-ownership-invariants` scopes the ordering task to a single lifecycle. `cs14-locality-trace-cost` uses independent reads. Four misses and four hits cost 24.
- `cs14-project-trace-simulator` defines every event result and violation, including reused names, failed reads and fragmented free space. A mutation using 64-byte lines failed. `cs14-project-design-evidence` introduces next fit and size classes and separates failed fits from ownership errors.
- `cs14-project-allocator-report` had described correct retirement as a breach. The pool now releases a block before retiring its handle. The model chooses first fit under explicit constraints, rejects the largest-gap hypothesis using the trace that actually measures gaps and gives a test for a proposed repair.

## CS15 · Distributed events

- `cs15-event-loop-ordering` teaches heap keys and input-order ties. `cs15-competing-worker-scheduling` distinguishes the order in which equal-time completion events were created from the lowest idle worker number. Tests include zero-duration jobs, delayed arrivals and a worker 1 completion that must precede worker 0.
- `cs15-replication-delay-visibility` states the primary acknowledgement and no-new-write assumptions. `cs15-retries-and-duplicate-records` tests the same operation ID across accounts and different IDs with equal payloads. `cs15-failure-recovery-replay` gives the forward-scan rule that fixes the interrupted tail's position in the ordering exercise.
- `cs15-integrated-crash-simulator` limits the modeled failure to the period after original execution and defines the fresh retry pool. The tests cover inclusive durability, more retries than workers and ties. `cs15-latency-budget-accounting` names the serial stages. Their costs sum to 171 ms, leaving 49 ms.
- `cs15-independent-design-report` originally kept a write durable at tick 9 across a crash at 8. The revised model executes a new workload. The interpreter confirmed two retries, original serial and parallel makespans of 14 and 8 and a final durable time of 15. Moving the crash to tick 9 leaves one retry but delays final durability to 16.

## CS16 · Pages and recovery

- `cs16-encoding-sorted-pages` corrects the example count, expected hex for S011 and binary search comparison bound. It teaches offsets and byte order and tests malformed headers, lengths, identifiers, Boolean minutes and invalid decoded times. `cs16-range-lookup-over-pages` identifies its one-page scope. A metered list exposes linear scans and copying the full suffix. Reversed bounds produce an empty result.
- `cs16-splitting-a-full-leaf` scopes its steps to an in-memory split with distinct composite keys. `cs16-transaction-log-recovery` distinguishes replay of surviving bytes from durable storage. `cs16-retention-privacy-report` considers logs and backups alongside the live data. Its fictional export occupies 4 + 6 × 5 = 34 bytes.
- `cs16-project-core-engine` spells out in-place updates, copies, tie order and placement between leaves. `cs16-project-crash-safe-overlap` specifies pending state and replay across complete-entry boundaries. The old solution skipped duplicates only across calls. The revised check also skips a repeated sequence number within one batch. Tests cover interleaved transactions, later commits and a query starting inside an active interval.
- `cs16-project-portfolio-revision` fixes the log order and query window. The tool library packet yielded three committed rows across two leaves, an uncommitted T109 and a watermark of 5. Peak activity first occurred at 615 with three active records. One remained active at 629.

## CS17 · Timetable maintenance

- `cs17-time-contracts` distinguishes ASCII clock digits and Boolean inputs, validates rows even with a zero limit and tests sorting at ties. `cs17-boundary-evidence` covers both endpoints, empty input and invalid text.
- `cs17-version-migration` and `cs17-service-span-feature` previously accepted invalid minute fields such as 1260. Both validate the two clock components separately. Tests include mixed representations, migration a second time, malformed and missing fields, duplicates, inverted windows and errors outside a query window.
- `cs17-flawed-patch-review` teaches a different counterexample before the learner inspects the actual patch. `cs17-integrated-release-lab` makes the migration comparison consume the clean reference to establish a unique sequence.
- `cs17-evidence-based-revision` distinguishes the next calendar day from the service period. The revised campus example compares two departures from the same stop at service coordinates 1430 and 1460.

## CS18 · Graphics and inclusive interaction

- `cs18-homogeneous-transforms` specifies the affine domain and rounding. Fractional scaling and reversed composition are tested. `cs18-clipping-lines` specifies rectangle order, direction and point contacts. Checks now exercise the outcode itself, corner contacts, a rejected line without a shared outside bit and rounding.
- `cs18-raster-compositing` derives the sign convention for the edge function. It tests zero area, opposite winding, exact gray thresholds and both opacity extremes. `cs18-text-alternatives` uses different data for the example and task. `cs18-keyboard-model` retains the state transition sequence.
- `cs18-studio-renderer` expected a coordinate tuple from a Boolean comparison. This now expects True. The calibration grid is checked in full, including shading and layer order. The project also builds a period chart and textual comparison from the same data. Navigation, tied counts, blank cells and narrow screens have checks.
- `cs18-usability-simulation` has a numeric-only result of 38 / 4 = 9.5 keys. `cs18-accessibility-critique` separates the practice packet from the transfer assignment. The worked response uses the scripted trials to revise reset behavior. Its three successes yield a 75% completion rate and a successful-trial mean of 10 keys.

## Independent review follow-up

The revised probes rejected 12 faulty variants across these five courses. Two new Python examples run independently of the graded solutions.

- `cs14-first-fit-arena` introduces `__init__`, `self`, instance methods and separate state with two counters that print `5 3`. This lab and `cs14-project-trace-simulator` now leave gaps of eight bytes at address 0 and four bytes at address 12. A four-byte allocation must use 0. This catches best fit in both programs. The trace also rejects a negative allocation.
- `cs15-retries-and-duplicate-records` checks two duplicates for three identical transmissions and zero for a single zero-delta record. `cs15-integrated-crash-simulator` schedules three jobs of durations 3, 1 and 1 on two workers. With replication delay 3, crash at 3 and repair duration 1, retrying in completion order makes b and c durable at 8 and a at 11. Retrying in input order fails.
- `cs16-encoding-sorted-pages` builds a 16-byte immutable page from a six-byte header using `bytearray` and `to_bytes`. Minute 480 ends in hex `01e0`. In `cs16-project-crash-safe-overlap`, an earlier record A099 belongs before A101 in the first leaf after a split. Committing clears pending state and repeating the commit inserts zero rows while moving the watermark to 9. Two records are active during [487, 490] but neither starts there, so a start-time query must return an empty list.
- `cs17-service-span-feature` supplies Z before A with Z departures at minutes 60, 61 and 91. The result must list A first and report a maximum gap of 30 for Z. Returning the first gap or preserving input order fails.
- `cs18-clipping-lines` and `cs18-studio-renderer` previously lost an exact corner on the segment from (−1, 5) to (2, −10). A second intersection computed from the shortened segment produced a tiny negative x. Both solutions now compute intersections from the original endpoints and snap calculated coordinates within 10⁻¹² of an edge. Tests check the point (0, 0) in both directions and reject a nearby miss ending at (2, −10.001). In `cs18-raster-compositing` a numeric edge comparison accepts both −4 and −4.0. A floating-point implementation passed.

## Second review and disposition

The second review used a snapshot from before some of the edits above. Each finding was checked against the current lesson and exercise.

- `cs14-project-trace-simulator` now labels its last trace I, distinct from H.
- `cs16-encoding-sorted-pages` already rejected minute 1440 during decoding and tested malformed pages. Added a count-field mutation to a complete, correctly encoded page so count mismatch is tested independently of truncation.
- `cs16-range-lookup-over-pages` now names the one-page scope in its title. In `cs16-project-core-engine` and `cs16-project-crash-safe-overlap`, learners first binary search leaf endpoints, then binary search the first candidate leaf. Tests span a duplicate start across a page boundary and meter two workloads with 1,024 rows each. One uses 128 pages and the other uses one large page. Each allows 48 total reads. In both projects the previous full scan and two variants omitting one search each failed the new checks.
- `cs16-transaction-log-recovery` and `cs16-project-crash-safe-overlap` state the gap-free sequence assumption and explain the hazard of a missing middle record. A fresh replay of three adds produces zero visible rows at watermark 3. The next call commits all three at watermark 4. Repeating that commit adds zero rows. Tests now resend the exact record that was interrupted and supply capacity on every replay call.
- `cs17-boundary-evidence` tests a midnight departure with a lower bound of zero. This exercises equality and the numeric minimum at once.
- `cs18-studio-renderer` specifies clamping both before and after movement. A Tab key outside the grid now returns a valid position. A directional key moves from the clamped position. The previous implementation failed this exercise.

## Verification and limits

Executed the 18 starter programs and 18 reference implementations with the bundled Python 3.15.3 interpreter using the [macOS runner policy](../../src/grade/runner.rs). All starters ran and differed from their targets. All solutions matched their 231 expected lines. A deliberately incorrect variant of each lab produced a mismatch. Additional checks included the following.

- Compared first fit to a separate byte occupancy model on 16,848 sequences of four requests or releases over capacities 0 through 12.
- Replayed the tool library packet at each of 86 possible byte split positions. The sender repeated an interrupted record from its beginning. A second complete replay added no rows.
- Compared each of the two page-based lookups with a direct scan on 13,690 queries. Ten page sizes and 37 choices for each bound cover equal starts, empty ranges, reversed bounds and matches across multiple pages.
- Evaluated both timetable migrations on all 10,000 four-digit ASCII strings. Each accepted the 1,440 valid times with the correct minute and rejected 8,560 invalid inputs.
- The initial 6,561 clipping probes used coordinates from −2 through 6 and missed the reported corner case at −10. The expanded comparison used 15 coordinates per axis spanning −10 through 12 against an inclusive [0, 4] square. Both corrected solutions agreed with an independent segment-interval calculation on all 50,625 directed segments each.

These are finite probes. They do not prove arbitrary solutions correct, certify production durability or establish accessibility for real users. The five portfolio models are examples for local self-assessment. The app checks basic structure and requires the learner to mark the rubric. The software cannot assess the reasoning in a written submission. No native app build or external deployment was part of this editorial pass.
