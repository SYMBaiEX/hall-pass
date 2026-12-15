# Independent engineering curriculum review

15 December 2026 · Source snapshots of Vibe Coding 1.0.0 and Agentic Engineering 1.0.0

I read all 62 lessons, the 12 diagrams, the task and answer fields, the starter code, the helper files and the supplied checks. The source hashes below identify the versions under review. These findings describe those snapshots. Later changes need a fresh check.

| Module | Lessons | SHA-256 |
| --- | ---: | --- |
| org.hallpass.vibe-coding | 22 | `ac1310a89ee6f355f12a0472596024b7d99fea3201ed004d15bd0f38b5b63233` |
| org.hallpass.agentic-engineering | 40 | `24444e0f0e5a3ae39cb610361f0e3678e911cae78f5b72fbc0abce5b7ac9c7be` |

I ran each of the 20 JavaScript exercises locally using Node 26.13.1 and the SQL exercise in a fresh SQLite 3.54.0 in-memory database. All 21 reference answers matched their expected output. Each starter produced a mismatch. I also checked choice and ordering keys against their available options, read the short answers and recomputed the numerical examples. This independent check did not run GPUI, QuickJS or the packaged app. I used the [dated protocol and inference notes](../../Courses/agentic-sources.md) for source context. No remote service or model was involved.

## Resolution in 1.0.1

The first pass was independent of the original implementation. I then applied the fixes below in both modules. All 62 lessons received changes. The lesson and exercise IDs, kinds, XP, starters, answer keys and counts are unchanged. No edits were made to the app or its native tests.

| Module | Checked output lines | SHA-256 of 1.0.1 |
| --- | ---: | --- |
| org.hallpass.vibe-coding | 33 | `b7c6c397047c2cca36df9362eb3ef82a3aec258d80ded8a98c52f695e11f4a6d` |
| org.hallpass.agentic-engineering | 129 | `8ab73a717087c1d885c344d09dfca437ad98aab0a75208d364fba01c90383805` |

**Resolved.** I reran all 21 code exercises after the changes. Each reference answer matched the expanded outputs and every starter differed. All nine faulty code variants listed below now fail their previously passing suites. The replay helper records every attempted transition, and the policy test compares sorted keys so equivalent property orders still work. The SQL fixture includes two failures by the same tool in the same run. The booking tests cover more seat limits. The release handoff identifies N12 as an archived report with eleven cases.

**Deliberately retained.** The tenth variant is a phrase-matching demonstration. It still accepts a negated sentence because the exercise intentionally checks literal phrases. The text now invites learners to try this counterexample and explains the need for behavioral checks. The offline simulator cannot assess prompt meaning or live model reliability.

**Remaining limits.** Passing these finite cases cannot establish every possible behavior. I checked JavaScript with Node and SQL with SQLite. Native execution, UI accessibility and profile migration were outside this independent review. The policy’s history is synthetic and the controller does not invoke a remote service.

## Original review of 1.0.0

The sections below record the findings before the revisions. The fixes in 1.0.1 address these teaching and fixture recommendations.

The highest priority was the final project. A learner could discard previous evidence or spend two tool calls in one turn and still pass.

### Reproduced passing variants

For each row I changed only the listed behavior in a local copy of the reference answer. The supplied tests still passed. The last column gives a focused way to distinguish the variant from the intended behavior.

| Lesson ID | What passed | Suggested check or clarification |
| --- | --- | --- |
| `atlas-transition` | Clearing `seen` before appending every successful read. | Start with P18 = 7 and read P19 = 0. Require both rows in order. Try reading unverified P20 with that same history. Expect `blocked` and no changes. |
| `atlas-replay` | Calling `advance` a second time on every permitted proposal. | Count calls inside a test-only wrapper. For read, draft, extra action and limit 3, demand review after exactly two calls. With limit 0 expect no calls. |
| `atlas-policy` | Inspecting only the first history entry. | Supply an unrelated row, an unverified target row and a verified target with count zero. Require a draft based on the last row. Compare sorted keys too. The current inspection maps both a missing count and an explicit null to null. |
| `atlas-grounding` | Searching only the first two observations. | Put the only verified match third. Add an empty history and a case with an earlier unverified match and a later verified row. |
| `validate-call` | Allowing P18 alone. | Add a positive lookup for P19 with the two keys in reverse order. Add a primitive string as a top-level input. |
| `mcp-outcome` | Treating every legacy completion as successful. | A legacy `result` containing `isError: true` without a result type should yield `failed`. Also test an unknown result type on a modern peer and an outer error with a result present. |
| `stop-rule` | Stopping only at exactly two stalled turns. | Try `next(4, 3, false)` and require `stop`. Try a completed draft with budget left. State explicitly that the stall limit means at least two. |
| `retry` | Stopping only at exactly three retries. | Try a timed-out read with four retries used. Require `stop`. Also try an invalid read and a timed-out write at the limit to test precedence. |
| `patch-compare` | Booking every group of seven and otherwise using the old strict rule. | Add an exact fit at 2 and an overflow of 7 against 6 free seats. The current sole exact fit is 7. |
| `prompt-card` | A sentence negating all three required phrases. | Keep the deliberately literal simulator. Make this a worked counterexample and ask which acceptance test would establish the intended meaning. The phrase check measures text inclusion only. |

## Teaching and prerequisite review

The following entries cover the remaining lessons and cross-lesson dependencies. Where the task already has a single defensible answer, suggestions focus on transfer to another input or clearer reading.

### Vibe Coding from Scratch

| Lesson IDs | Finding and next edit |
| --- | --- |
| `loose-request`, `scope` | The trace leaves a real policy decision open. Move the unrelated late-entry example after the desk scenario or label it as a separate comparison. Name the selected constraint in feedback instead of relying on “third brief.” |
| `acceptance`, `examples` | The equality test distinguishes the rules correctly. Ask learners to save a second exact fit for the later test suite. A prompt example and a held-out check serve different purposes. |
| `select-files`, `budget`, `privacy` | The file map, token reservations and synthetic fixture work together. Give one concrete combined example with a code file and test file whose token counts fit the remaining 900 tokens. |
| `prompt-sequence`, `read-js` | The template makes a unique ordering possible. Define “diff” when it first appears. Explain the strict comparison in the lesson before novice readers need the hint. |
| `read-diff`, `test-the-test` | Both expose lost test coverage. Define staging in one sentence. Add a worked invocation that passes a named function to `check` so beginners can see how a function becomes an argument. |
| `debug-followup`, `checkpoint`, `ready` | Clarify that the two-attempt pause is a Night Desk policy. Label the desired recovery order as the team’s procedure. Replace check marks and question marks in the readiness table with “passed” and “untested.” |

### Build a Booking Preview

| Lesson IDs | Finding and next edit |
| --- | --- |
| `preview-plan`, `preview-scope`, `preview-logic` | The preview diagram calls every input a whole number but the checks supply a negative request. Specify integer requests, including negative values, and nonnegative capacity and bookings with booked ≤ capacity. Explain the policy for zero separately from an oversized positive request. |
| `free-seats`, `run-queue` | State the capacity constraint in the standalone task. Explain that `const` binds a result for one loop iteration and `booked` is a local parameter. A full show followed by an invalid request and then a positive request should still return zero free seats. |
| `preview-ship` | Six preview and five queue cases do total eleven. If fixtures grow, update both the candidate report and the matching answer. Keep concurrent kiosk operation explicitly outside the evidence. |

### Engineer an Agent Harness

| Lesson IDs | Finding and next edit |
| --- | --- |
| `workflow`, `turn`, `instructions` | The host and model responsibilities are clear. Label the workflow definition as a convention for this course. Show one rejected turn where the host records the rejection without invoking the proposed tool. |
| `evidence`, `pack`, `memory` | P19 is the unique qualifying field card. An updated atlas may also change zone or season. Recheck all three fields and the survey manifest before reusing a total. Explain pair destructuring and the difference between `continue` and `break` before the packing repair. |
| `shape`, `proposal` | Shape, support and approval are different checks. Demonstrate one syntactically valid citation to a retrieved but irrelevant source. Retain the approval example showing that changing the destination requires review. |
| `mcp-change`, `mcp-methods`, `mcp-cache` | Preserve the distinction between the 2025 handshake and the published July 2026 revision. Define URI and TTL on first use. Identify the expiration threshold as the local policy. A fresh private listing still requires the same authorization context. |
| `dependencies`, `ownership` | The critical path is 16 seconds. Ask for the sum of the two worker durations as a contrast to elapsed time. Make the target snapshot explicit when selecting which worker reruns. |

### Inference, Cost and Evaluation

| Lesson IDs | Finding and next edit |
| --- | --- |
| `prefill`, `kv-bytes`, `gqa-heads`, `cache-capacity` | The supplied payload arithmetic, 4,096 bytes and 25% scaling are consistent. Define “head” as one attention computation and “width” as the number of values per head before introducing tensor dimensions. Show that 16,384 bytes × 512 tokens = 8 MiB. |
| `shared-prefix`, `prefix-lab`, `cache-layout` | Matching blocks imply eligibility under the stated assumptions. Add a first-token mismatch with a long shared suffix, a reversed shorter input and a block size of three. |
| `cache-trade`, `route-model` | The fictional measurements select Quantized and Lime correctly. Clarify that the memory column measures accelerator-resident KV state. Explain that p95 approximates a response-time threshold below which about 95% of observations fall, with rounding for small samples. |
| `price`, `latency`, `span` | The examples consistently separate overlapping billed tokens, non-overlapping elapsed intervals and nested spans. Add a disjoint span example using a lower bound of zero for overlap. |
| `trace-sql` | SQL is absent from the prerequisite list. The starter and worked query supply most of the syntax. Explain that `COUNT(*)` counts filtered rows and trace one failed row through grouping and summation. Put two failed attempts on the same run and tool so counting distinct runs would differ from counting attempts. |
| `consistency`, `judge`, `release` | The trial task correctly counts observed groups of three. Show the denominator needed to report rates. Preserve direct citation checks, then ask for a concrete reason to roll back even when average quality rises. |

### Build a Field Note Review Agent

| Lesson IDs | Finding and next edit |
| --- | --- |
| `atlas-brief`, `atlas-replay` | The shared machine diagram implies every allowed read records evidence. P20 is in scope but unverified. Explicitly split a verified in-scope read from a missing, unverified or disallowed read. Explain that this replay uses a turn cap without the earlier consecutive-stall policy. |
| `atlas-lookup`, `atlas-transition` | Explain how `find` returns either a matching object or `undefined`. Show the transition from a returned numeric count to the verified history object. P19’s zero must survive that conversion. |
| `atlas-limits` | The closing claim correctly stays within the fixture evidence. Ask for one proposed new trace and the expected status before discussing model performance. The checks above supply realistic next cases. |

The original review used the two 1.0.0 snapshots. The preceding resolution section records the separate correction pass on 1.0.1.
