# Independent review of blockchain, AI and quantum

15 December 2026 · Local revisions 1.0.1 to 1.0.2

I read all 240 lessons in order, including the explanations, examples, prompts, hints and feedback. I checked the 52 Python labs against their helpers, reference implementations and expected output. This pass edited 25 lessons and preserved IDs, XP, exercise types, starter code and progression. The [blockchain](chain.md) and [science](science.md) reviews describe the preceding author revisions.

| Module | Courses including projects | Lessons | Python | Labs introduced in 1.0.1 |
| --- | ---: | ---: | ---: | ---: |
| [Blockchain](../../modules/1-org.hallpass.chain.json) | 10 | 117 | 27 | 12 |
| [AI](../../modules/2-org.hallpass.ai.json) | 9 | 72 | 18 | 7 |
| [Quantum](../../modules/3-org.hallpass.quantum.json) | 7 | 51 | 7 | 7 |

## Resolved findings

| Lesson | Problem and change |
| --- | --- |
| `bitcoin-check-a-spend` | The first lab using an outpoint dictionary and set assumed their syntax. Explained membership, retrieval and insertion. Tests now include a later negative output, later unknown label, nonadjacent duplicate and valid unequal inputs. |
| `chain-receipt-compare-a-trusted-commitment` | A verifier could accept an intermediate match. Added a valid two-level path and a false claim using its partial root. |
| `ethereum-constrain-the-tip` | Stated the priority cap validity rule before asking learners to apply the tip formula. |
| `ethereum-split-execution-fees` | A strict inequality rejected a priority cap equal to the fee cap. Added equality with headroom and an all-zero price. |
| `chain-waves-extract-a-strict-wave` | Explained zero-based enumeration, intersection and cumulative set updates where the learner first repairs that loop. |
| `chain-waves-dispatch-readers` | The examples deferred their only mixed job. Now a selected mixed job must retain both access sets across a later independent job. A second case checks that a waiting writer has no effect. |
| `chain-state-read-tlv-stream` | Tested a third record and a final short payload after a valid record. This separates complete scanning from partial success. |
| `chain-state-compare-session-views` | A pending score of zero could be mistaken for no request. Added a repeated request and valid confirmation cycle at zero. |
| `chain-reader-read-linked-snapshot` | Tested a multi-byte offset of 320 and a misaligned link to offset 81 with a valid block at 80. Dropping a high byte or rounding down a link changes the outcome. |
| `transformers-mask-an-attention-row` | A two-term average could pass all rows. Added a third visible value that changes the result, followed by a hidden value. |
| `rl-update-action-values` | An implementation could use half the gap at any interior rate. Explained fractional rates and added one-quarter and one-eighth updates. |
| `bandit-run-the-telescope` | A constant previous count of one passed. Added histories that distinguish the actual visit count and separate means. |
| `quantum-noise-diagnose-bit-flips` | Added a leading space and a trailing newline to check the exact two-character contract. |
| `readout-study-audit-a-batch` | The original reference returned `None` for 93 ones in 100 shots at p = 0.07 because the computed complement rounded down. Compare both measured fractions directly with p. Explained input precision and tested 6, 7, 93 and 94 ones to cover both endpoints and both invalid neighbors. |

The text grader also distinguished `-0.0` from `0.0`. The following exercise checks now add zero after the existing conversion or rounding step, preserving all nonzero results. Three overlap the findings above.

- AI · `storm-watch-choose-a-cutoff`, `neural-implement-a-forward-pass`, `neural-train-a-hidden-unit`, `transformers-mask-an-attention-row`, `rl-handle-the-end-of-an-episode`, `rl-update-action-values`, `bandit-update-a-running-mean`, `frontier-compare-groups`
- Quantum · `qubits-calculate-a-probability`, `phase-lab-model-a-detector`, `entangle-read-a-wire`, `bell-lab-compute-decoder-outputs`, `q-algorithms-reflect-a-search-state`, `readout-study-audit-a-batch`

## Verification and limits

- Executed the on-disk files under the bundled Python 3.15.3 interpreter with the macOS sandbox policy and helper order from [the runner](../../src/grade/runner.rs). All 52 solutions matched. All 52 starters ran and failed their output checks without an exception.
- Sampled 35 incorrect implementations covering every new lab plus the receipt verifier. The earlier checks accepted 19 of these probes, including the old readout solution. The revised checks rejected all 35. Injected negative zero at formatting time in each of the 14 floating-point checks. Each accepted it, whereas the earlier formatter rejected it.
- Compared readout recovery with exact rational arithmetic for all one-counts at 1–60 shots and all whole-percent flip rates from 0 through 50%. All 96,390 cases agreed on withholding, endpoints and numerical results within 1e-10.
- Checked solution membership for all 77 choice questions and the option multiset for all 14 order questions. Read the local grading rules for other interactions. The circuit workspace grades final amplitudes up to overall sign. In `q-algorithms-try-a-balanced-oracle` it cannot certify the learner actually made one query. The prompt already spells this out.
- No unresolved reference-answer discrepancy was found in this pass. Finite public checks cannot establish algorithm choice, prevent answer hard-coding or cover every input. This was a source and isolated Python review. It did not test rendering, learner comprehension, other operating systems or upstream release status. The original source reviews remain the record for external claims.
