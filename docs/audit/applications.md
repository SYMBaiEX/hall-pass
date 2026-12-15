# Applied computer science review

15 December 2026 · Fragments CS05, CS08 and CS10

Read every lesson, worked example, question, hint, feedback item, starter, test and solution in these three files. The original set contained 64 lessons. The integration pass added `cs05-probe-film`. I read and tested that lesson too, preserving its content. The existing lesson and exercise IDs, kinds, XP and sequence are unchanged.

| Fragment | Lessons reviewed | Python | SQLite | Other |
| --- | ---: | ---: | ---: | ---: |
| [CS05](../../curriculum/cs05.json) | 24 | 14 | 0 | 10 |
| [CS08](../../curriculum/cs08.json) | 19 | 9 | 1 | 9 |
| [CS10](../../curriculum/cs10.json) | 22 | 9 | 0 | 13 |

## CS05 · Algorithms and the route planner

- `cs05-lesson-complexity-growth` now distinguishes successful and unsuccessful search and defines Big O with a bound before using it. `cs05-lesson-binary-search` separates the half-open range of elements left to inspect from the inclusive range of possible insertion points. `cs05-probe-film` separately checks the trace of exact-match search.
- `cs05-lesson-recursion-progress` limits starting values to 1–100 and explicitly separates the conjecture from the finite computation. The maximum of 118 transitions is checked across the full domain. The [Barina verification project](https://pcbarina.fit.vutbr.cz/) records a 15 January 2025 milestone for a larger finite range.
- `cs05-lesson-stacks-lifo` previously accepted bracket counting alone. Crossed and reversed pairs now fail that shortcut. `cs05-lesson-hash-tables` tests false-like keys. `cs05-lesson-linked-lists-pointers` specifies what references are available. `cs05-lesson-heaps-priority` specifies upward swaps, checks copying and distinguishes the copy cost from restoring the heap. Removed the unrelated heap picture from `cs05-lesson-binary-search-trees`.
- `cs05-lesson-sorting-merge` corrects the stopping condition. `cs05-lesson-dynamic-programming` shows that four coins cannot tie three. `cs05-lesson-greedy-choice` adds the actual exchange argument. `cs05-lesson-p-and-np` specifies the verifier’s obligation on no instances.
- `cs05-project-map-model` checks unordered road input without requiring a specific dictionary insertion order. `cs05-project-unweighted-route`, `cs05-project-dijkstra-times` and `cs05-project-complete-planner` now specify outgoing edges and test one-way routes. The first map builder still inserts both directions. The weighted starter previously passed by keeping the first cost discovered. New cases require a later improvement, propagation to another destination and a deterministic tie rule. The project map now agrees with the route fixture.

Those changes cover independent findings R-CS05-01 through R-CS05-04 on termination, directionality, tied routes and notation.

## CS08 · Data and the lending service

- `cs08-relational-shape` qualifies [SQLite foreign key enforcement](https://www.sqlite.org/foreignkeys.html) (5 December 2026). `cs08-sql-pipeline` corrects the explanation of [outer joins](https://www.sqlite.org/lang_select.html) (5 December 2026) and [COUNT](https://www.sqlite.org/lang_aggfunc.html) (13 November 2025). A null-extended row passes an IS NULL filter. A member with only returned loans can disappear when filtering after a join on ID. Tests cover that case, a member with no loans, two members with the same name and comma-separated result columns.
- `cs08-pages-indexes` now requires a partial last page and shows four child ranges for three separators. `cs08-isolation-anomalies` corrects a write-skew example in which both transactions read both rows. `cs08-wal-recovery` states its simplified checkpoint and recovery model.
- `cs08-acid-transactions` corrects the target balance from 130 to 80 for a transfer of 30 to an account holding 50. The starter no longer throws an uncaught missing-key error. Tests check exact integer amounts, balance conservation, copied state and failure behavior. `cs08-pipeline-idempotency` corrects the first balance from 125 to 85 and distinguishes sorted history from application order.
- `cs08-testing-invariants` checks day zero and simultaneous violations. `cs08-crypto-boundaries` explains the role of the salt and cost factor with [NIST SP 800-63B-4](https://pages.nist.gov/800-63-4/sp800-63b.html) (page dated 26 August 2025). `cs08-least-privilege` checks exact grants across multiple roles. `cs08-consent-retention-capstone` explicitly uses a fictional policy.
- `cs08-project-service-contract` now handles blank lines in the starter and tests field count, case, digit syntax and day limits. `cs08-project-checkout-state` isolates unknown members from duplicate IDs and verifies nested copies. `cs08-project-event-log` catches the formerly passing starter by replaying an old checkout after return. `cs08-project-privacy-snapshot` tests withheld contact for missing or empty values and consent that is merely a truthy string.

## CS10 · Intelligence and Research Trail Scout

- `cs10-lesson-state-space-search` fixes the queue trace, respects unsorted neighbor priority and checks cycles. `cs10-lesson-heuristics` separates admissibility from consistency. `cs10-lesson-adversarial-search` walks through an actual pruning decision.
- `cs10-lesson-learning-as-optimization` tests fractional results. `cs10-lesson-gradient-descent` now checks crossing the target and increasing error. `cs10-lesson-classification-metrics` introduces the confusion counts before F1. `cs10-lesson-backpropagation` differentiates the continuous score. `cs10-lesson-embeddings` adds opposite, empty and second-zero vectors. `cs10-lesson-attention-mechanism` includes extreme scores in ascending order.
- `cs10-lesson-transformer-flow` explains causal attention. `cs10-lesson-agent-loop` provides an explicit budget stop. `cs10-lesson-emerging-paradigms` tests the sign of an amplitude with a new example.
- `cs10-capstone-lesson-data-contract` checks accented letters and repeated separators. `cs10-capstone-lesson-retrieval-ranker` now has a winner out of input order and a tie in reverse ID order. `cs10-capstone-lesson-slice-validation` uses the previous two reference functions to generate a live local evaluation, including an abstention. `cs10-capstone-lesson-release-review` names the review procedure so the middle steps have a definite order.

## Assurance and limits

The bundled Python 3.15.3 interpreter used the [runner’s](../../src/grade/runner.rs) macOS sandbox policy and helper order. All 32 Python reference solutions matched. Every starter ran without an exception and missed the expected output. One deliberately incorrect variant per lab was rejected. Of those 32 variants, 31 gave different output and the unstable attention calculation overflowed. In-memory SQLite 3.54.0 matched the v1 comma-separated result for the reference and rejected the starter plus four alternatives using an inner join, COUNT(*), late filtering or grouping by name alone. Checked membership of all 12 choice keys and option permutations for all eight order exercises.

These are source-level checks with sampled incorrect implementations. They do not demonstrate all valid or invalid algorithms, actual understanding, runtime complexity or UI accessibility. Shared media, including the `cs05-halves` asset referenced by the probe film, requires checking in the assembled module. Native packaging and rendering are outside this fragment review.

## Review B follow-up on CS08 and CS10

15 December 2026. Four findings checked against the latest fragments.

- **RB-CS08-01** closed in `cs08-project-service-contract`. Names, titles and identifiers each occupy a single whitespace-free token. Tests reject extra name and title fields, accept a tab separator and an underscore inside a title, and reject a non-ASCII decimal day.
- **RB-CS08-02** closed in `cs08-project-checkout-state` and `cs08-project-event-log`. The checkout exercise precedes the first return. Replay now keeps issued loan IDs after closure, as required by `cs08-testing-invariants`. It skips repeated events before validating each new checkout. Reissuing an ID or borrowing an active item raises `ValueError`. A returned item can be borrowed under a fresh ID. The replay lab now checks 11 histories. An implementation that silently overwrites a loan will need revision.
- **RB-CS10-01** already corrected in `cs10-lesson-state-space-search`. The queue shows C waiting with parent A when B is expanded. A new test reproduces that exact route and requires the first parent to survive.
- **RB-CS10-02** closed in `cs10-exercise-bfs-paths`. The task states that a missing adjacency key has no outgoing edges. Tests cover a dead end before an alternative route, an empty graph and identical endpoints missing from the graph.

All 18 Python solutions across CS08 and CS10 matched in the bundled sandbox. All 18 starters ran and missed the expected output. Five incorrect variants were rejected, including the previous replay solution and direct indexing of a missing graph key. Both SQL datasets remained unchanged. With separate in-memory SQLite databases, the reference query matched both sets of expected rows and the starter missed both. This pass preserved IDs, exercise types and XP. It did not run application assembly or native integration tests.
