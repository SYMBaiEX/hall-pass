# Programming languages, systems and graphics review

15 December 2026

I inspected all 66 lessons, their examples, exercises, feedback and linked local illustrations. Compared the edited files to the review snapshots. The same 66 lesson IDs remain, with the same exercise IDs, exercise kinds and XP. The existing display math and Mermaid sequences remain intact.

| Source | Lessons | Python labs | Other exercises |
| --- | ---: | ---: | ---: |
| [CS06](../../curriculum/cs06.json) | 23 | 11 | 12 |
| [CS07](../../curriculum/cs07.json) | 23 | 9 | 14 |
| [CS09](../../curriculum/cs09.json) | 20 | 9 | 11 |

## CS06 · Languages and the Tally interpreter

- `cs06-paradigms-values`, `cs06-closures-capture` and `cs06-types-invariants` connect values to behavior, test independent counters and distinguish operand checking from runtime failures.
- `cs06-dfa-recording` distinguishes the example from the exercise. `cs06-regular-expressions` had no correct option. The old answer excluded strings such as `baa`. The new one accepts any run of trailing a letters. Checked all four options against the odd-b predicate on all 2,047 binary words of lengths 0 through 10. The new answer agreed on every word. Each distractor disagreed on at least 968.
- `cs06-regular-limits`, `cs06-grammars-derivations`, `cs06-pda-stack`, `cs06-computability` and `cs06-undecidability` explain finite-state collisions, derivation steps, the input alphabet, the abstract machine and self-application.
- `cs06-project-overview` distinguishes multiplication from repetition. `cs06-project-lexer`, `cs06-project-parser`, `cs06-project-evaluator` and `cs06-project-environments` cover whitespace, parentheses, association, negative floor division, zero values and empty scopes.
- `cs06-project-typecheck`, `cs06-project-codegen` and `cs06-project-runtime` test nested operand checks and correct order for division. `cs06-project-final-pipeline` supplies the earlier stages in two readable helper tabs and asks for the integration logic. Checks include invalid referenced types, an unused binding of a different type, a bare Boolean name, an identifier containing a digit and repeated binary operations.

## CS07 · Operating systems and distributed services

- `cs07-process-anatomy` and `cs07-context-switch-cost` introduce execution state and blocking. `cs07-round-robin-scheduler` defines a burst, requires positive slices and checks several rotations. `cs07-priority-aging` names its fairness assumptions. `cs07-race-interleaving` tests independent registers and stale writes. `cs07-deadlock-lock-order` requires unique ranks. `cs07-bounded-buffer` distinguishes semaphore reservations from condition waits.
- `cs07-page-translation` explains the remainder. `cs07-lru-replacement` checks recency after a hit and repeated zero-capacity references. `cs07-file-journal` specifies redo and durability order.
- `cs07-packet-layers` distinguishes TCP sequence numbers from UDP datagrams. `cs07-longest-prefix-routing` teaches the shift operation and tests /12 boundaries, missing matches and unsorted routes. `cs07-tcp-reliability` gives a delayed acknowledgement example. `cs07-dns-internet-infrastructure` places the fictional .test delegation in a private lab.
- `cs07-replication-quorum` now draws the actual shared replica. `cs07-partition-choice` illustrates linearizability with a completed write followed by a remote read. `cs07-end-to-end-trace` tests unknown events at both ends of the time span.
- `cs07-project-cpu`, `cs07-project-memory`, `cs07-project-network` and `cs07-project-integration` check consecutive slices, recency-sensitive faults, repeated losses and an integrated scenario. Each later stage gets a read-only copy of the prior functions. The transfer exercise models a payload limit without packet overhead.

## CS09 · Graphics, interaction and Echo Garden

All lesson suffixes here have prefix `cs09-lesson-`.

- `coordinate-grids`, `transform-translate-scale`, `rotation-transform` and `inverse-picking` distinguish panel edges from indices, test half-even rounding and explain the lost precision of picking. `rasterization` now gives actual triangle bounds and separates sample position from edge ownership.
- `color-luminance` provides the complete offline conversion and tests channels 10 and 11 across the transfer threshold, gray 128 and mixed midtones. Verified against [WCAG 2.2 relative luminance](https://www.w3.org/TR/2024/REC-WCAG22-20241212/#dfn-relative-luminance), W3C Recommendation dated 12 December 2024. The old fixtures allowed omission of the whole transfer curve.
- `interpolation` checks a descending off-center value. `visualization-encoding` compares temperature intervals. `time-steps` now draws repeated accumulator consumption. `semi-implicit-integration` distinguishes replay from numerical stability and retains the corrected negative acceleration example.
- `original-mechanics` identifies the maze as a discarded prototype. `hci-evaluation` makes pilot timing explicit. `accessible-sparkline-application` provides the resampling formula and tests singleton input, omitted extrema and tie rounding.
- `project-contract`, `pulse-cell-rules`, `accessible-rendering`, `input-feedback` and `one-tick-application` cover physical neighbor counts, punctuation limitations, exact line endings, all movement directions and snapshot updates. The final lab supplies cell and rendering helpers and checks that the original grid stays intact.

## Verification limits

Ran the 29 starters and 29 solutions with the bundled Python 3.15 interpreter and the macOS sandbox policy from the runner, loading helpers in sorted order. All 29 solutions matched the expected output. All 29 starters executed and disagreed with their targets. Six deliberately incorrect variants failed as intended, covering Tally Boolean typing, FIFO replacing LRU, a loss pattern restarting each chunk, skipping nonlinear color conversion, using old velocity and missing vertical neighbors.

These checks sample behavior. They cannot establish how a learner produced the output or the correctness of all possible programs. No new app build, UI rendering check, hardware test or assistive-technology study was performed in this review.

## Review B dispositions · 15 December 2026

Review B inspected an earlier snapshot. I checked each finding against the current source and closed all eleven in CS06, CS07 and CS09.

| Finding | Disposition |
| --- | --- |
| RB-CS06-01 | Corrected the odd-b expression and added positive and negative witnesses including `ba` and `abbaa`. Repeated the exhaustive short-word check after editing. |
| RB-CS06-02 | Separated eager evaluation from binding by assignment in `cs06-evaluation-strategies`. Ran the new example to verify that list mutation reaches the caller and local rebinding leaves the caller’s binding intact. Checked the Python 3.15.3 [call rules](https://docs.python.org/3.15/reference/expressions.html#calls) and [programming FAQ](https://docs.python.org/3.15/faq/programming.html#how-do-i-write-a-function-with-output-parameters-call-by-reference) on 15 December 2026. |
| RB-CS06-03 | Replaced the Boolean and equality extension in `cs06-project-typecheck` with the exact arithmetic checker used by the final interpreter. Eleven checks cover bare names, missing bindings, noninteger values, nested failures, error order and the distinction between type checking and evaluation. The original final-pipeline tests for Boolean and text inputs remain. |
| RB-CS07-01 | Made positive integer bursts, quantum and payload limit explicit, including the integration contract. Transfer length can be zero. Repeated loss patterns must contain a success. |
| RB-CS07-02 | Required valid decimal octets and normalized network prefixes. Worked through a /12 match and miss with the 20-bit shift. Independently checked all three hexadecimal values. |
| RB-CS07-03 | Marked the .test hierarchy as a private lab with a fictional delegation. |
| RB-CS07-04 | Defined the two-character schedule tokens and contrasted `aa` with `ba` using actor and operation positions. |
| RB-CS09-01 | Defined continuous positions before rounding. The prompt distinguishes the lower-right edge (320, 240) from the last pixel index (319, 239). |
| RB-CS09-02 | Added the sRGB rule and midtone checks, including both sides of the transfer threshold. |
| RB-CS09-03 | Specified repetition of a single value, half-even rounding and the constant-range fallback. Tests include `[7]` at count 4 and `[0,5,14]` at count 3. |
| RB-CS09-04 | The task, steps and answer now distinguish a separate pilot group from recruitment for the main study. |

Reran all 29 paired Python checks after these revisions. All solutions matched and every starter ran with a different result. Four further incorrect variants failed, covering unchecked variable types, reversed operand traversal, octet-only prefix matching and rounding ties up. Rechecked the original IDs, kinds, XP, math and Mermaid blocks against the review snapshots. The other subjects belong to their respective reviewers.
