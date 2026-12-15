# Cross-path review and decisions

15 December 2026 · Desktop 0.1.1 · [Inventory](../../curriculum/inventory.tsv)

The original six paths now have 453 lessons. Two additional paths contribute 321. A first pass covered the complete lesson records in each subject. Each subject then had a separate reader. The [work plan](../../curriculum/plan.json) lists the assignments. Every row of the inventory points to the corresponding review.

Twenty local Devin SWE-2.1 workers contributed 15 independent subject drafts, a separate 62-lesson AI engineering review and four cross-checks. The coordinator controlled task leases in `symbiexs-projects` / `work/hall-pass`. Authors wrote to isolated staging directories. Integrators accepted individual edits and kept the canonical files separate from later staging changes. Codex agents rotated subjects for editorial review. The reviewers were software agents. There was no faculty sign-off or learner study.

## Independent cross-checks

A, B and C inspected ordered snapshots during drafting. Long records were sometimes truncated by the review tool. Treat the visible tails of tests and explanations from these three checks as samples. The separate full-file reviews and native execution cover the integrated lessons. D read the compressed checkpoint fields for all 453 earlier lessons. Omitted paragraphs matter, as the mint example shows.

- **A** reported 15 items across CS01–05. See [foundations](foundations.md) and [algorithms](applications.md). Corrections include defining the machine first, checking the minimum signed integer, specifying route tie behavior and bounding an open termination problem.
- **B** reported 15 items across CS06–10. See [systems](systems.md) and [applications](applications.md). These include a corrected regular language, a consistent type checker, valid service replay, interpolation ties and a corrected BFS trace.
- **C** compared the original General Education sections and their projects. See [reasoning, humanities and history](general-arts.md) and [science and decisions](general-science.md). Two new history lessons add explicit treatment of Atlantic slavery and decolonization.
- **D** raised seven questions. The decisions appear below. Earlier reviews are in [STEM](review-stem.md), [full stack](review-stack.md) and [engineering](review-engineering.md).

| Checkpoint | Decision and evidence |
| --- | --- |
| `chain-state-find-the-first-extension` | Keep 166. The [6 October interface revision](https://github.com/solana-program/token-2022/blob/b5b7511e5d4f19a6a118b858d83a7fe3b0017b1e/interface/src/extension/mod.rs#L291-L328) starts the marker after the common 165-byte area. A mint adds 83 bytes of padding to 82 base bytes. The marker takes one more byte. Rechecked 15 December. |
| `model-audit-enforce-the-release-rule` | Count comparisons and veto priority losses. Added counterexamples where the score difference and win count have opposite signs. |
| `q-algorithms-try-a-balanced-oracle` | Require one CX. Compare the candidate with the target under both the balanced operation and the identity. A fixed-state preparation fails. Other pair labs retain equivalence up to global sign. |
| `javascript-convert-a-form-value` | Restated the small integer domain in the task. Leading zeroes and numeric type matter. |
| `mcp-outcome` | The projection supplied to the learner explicitly guarantees either a truthy outer error or a result object. Malformed raw protocol parsing is outside that adapter. Retain the conflicting-fields priority check. |
| `storm-watch-write-the-cost-function` | Restated the paired-list precondition next to the cost rule. |
| `cache-capacity` | Restated the positive token-count requirement. Zero memory is a tested case. |

## Grading decisions

Each of the 13 SQLite tasks now reuses the learner query against a second, independent database. The separate inputs expose constant answers and some accidental assumptions about row counts, missing records and ties. [Regression tests](../../tests/grading.rs) also exercise an alternative query and the two-oracle case. Expected output is visible to learners. These checks cannot certify arbitrary implementations or prevent printing known answers.

The short-form screen identified 91 rows. The subject owners inspected each, revised 86 and kept five early Python lessons with one output each. See [web](review-stack.md), [AI and quantum](science.md) and [ledger and assisted work](chain.md). Numeric thresholds serve as review prompts. A longer explanation alone cannot establish accuracy or teachability.

The [release verification](../VERIFICATION.md) records the separate runtime results. Keep these distinct from the coverage judgments above.
