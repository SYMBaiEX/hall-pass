# Full-Stack Development independent review

Reviewed December 15, 2026. I read all 151 lessons in the 17 courses and projects of version 1.0.1, including their examples, tasks, expected answers, hints and feedback. The [current package](../../modules/4-org.hallpass.web.json) is version 1.0.2. I revised 61 lessons, including 25 sets of fixtures or tests. The lesson and exercise IDs, kinds, sequence, starter code, reference solutions and 3,440 XP remain unchanged. The [initial review](stack.md) records the preceding 1.0.1 pass.

## Most important corrections

- The night-shift project now uses one event ID per night consistently. Across SQL, Python replay and JSON, and the TypeScript heading, night 7 totals 20 minutes, night 8 is empty and night 9 totals 10. A composite key allows the same ID on two nights. The deployment example now adds a field to an existing response object.
- An alphabetical-only dashboard query previously gave the expected order. The revised data place Mars and Vega first with 14 minutes each. Io has 12 and sorts last. The serializer, renderer and final JavaScript client use those same rows.
- Several concepts appeared for the first time in solution code or tests. The learner now sees examples of tuple indexing, object identity, callback syntax, JavaScript branching and JSON before needing them. The SQL fixture instructions now match the native editor.

## Evidence and remaining limits

I ran all 95 starters and all 95 reference solutions locally. Each starter failed its exercise and each solution matched. The checks covered 62 Python exercises with the bundled Python 3.15.3 interpreter and the application’s macOS sandbox policy, 11 SQLite queries in fresh in-memory databases using SQLite 3.54.0, and 11 JavaScript and 11 TypeScript exercises with Node 26.13.1. TypeScript used the shipped 6.0.3 compiler, ES5 declarations and application compiler script. These local probes did not exercise the native QuickJS runtime, packaged app, keyboard controls or VoiceOver.

I also tested 20 deliberately incorrect implementations. Each ran and produced mismatched output. The table marks these as **negative case**. Separate checks compared the three shared nights across four stages and the dashboard rows across SQL and both application languages. I checked choice and ordering coverage for all 30 selections and 10 sequences, and checked the 15 short responses and the replica control against their scenarios.

Output-based checks cannot enforce every implementation detail. For example, `python-make-an-assumption-executable` leaves assertion writing to self-review and `nightshift-build-a-consistent-summary` leaves the output alias to self-review. The short-answer checker ignores case in `linux-orient-yourself`, `javascript-name-the-control` and `docker-separate-build-tools`. Each now discloses that limit. Browser, shell, Git and deployment scenarios remain offline models. The dashboard and capstone use independent snapshots, so passing one step does not pass a previous draft into another runtime.

This review used the [dated source register](../../Courses/stack-sources.md) and the references already present in the module. It made no new release or deployment claims.

## Resolved findings by course

The reviewed count includes lessons that did not need edits. The rows list every changed lesson.

### Python from Scratch

30 reviewed · 10 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `python-defaults-and-composition` | The tests accepted a second copy of the multiplication. Replacing the helper in the final check makes calling it observable. | Fixture and negative case |
| `python-shared-configuration` | The feedback counted two calls even though a third uses a different conversion factor. Walked through both configurations. | Content review |
| `python-read-a-failed-test` | Replaced a price reference with the actual unit, minutes per scan. | Content review |
| `python-pack-a-storage-card` | Introduced tuple indexing before the Linux exercise needs it. | Content review |
| `python-binary-status-lights` | Replaced a position-dependent diagram with explicitly labeled binary and decimal values. | Content review |
| `python-draw-a-boundary` | The feedback described one equality test despite two cases. Named both. | Content review |
| `python-filter-observations` | Added an unchanged-input check with repeated values and stated the preservation requirement. | Fixture and negative case |
| `python-count-by-target` | The fixture distinguishes A from a. Made case sensitivity explicit. | Content review |
| `python-find-the-missing-visits` | Specified uniqueness and default Python sort order. | Content review |
| `python-optional-measurements` | Explained sum and len before the first learner-written average. | Content review |

### The Linux Command Line

6 reviewed · 2 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `linux-a-filename-with-spaces` | Specified the newline convention for all three files. | Content review |
| `linux-adjacent-runs` | Explained chained indexing and short-circuiting before the first adjacent-run loop. Labeled the inputs and outputs explicitly. | Content review |

### Build a Night Log

4 reviewed · 1 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `nightlog-deliver-the-shift-report` | Added mixed capitalization and clarified default sorting. Explained the generator expression in the solution and the list alternative. | Fixture and negative case |

### Git and Version History

5 reviewed · 1 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `git-compare-snapshots` | Introduced inequality before comparing snapshots. Each example now labels all three file versions and both results without relying on aligned columns. | Content review |

### Object-Oriented Python

6 reviewed · 2 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `objects-share-one-budget` | Explained how the local editor exposes the helper to the learner’s class. | Content review |
| `objects-replace-one-behavior` | Introduced upper() before asking for an override. | Content review |

### Functional Programming

5 reviewed · 2 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `functional-preserve-the-original` | Distinguished equality from identity before testing whether a returned list is fresh. | Content review |
| `functional-pass-a-transformation` | Added an identity check for an empty input. Returning the original empty list previously passed. | Fixture and negative case |

### Data Structures and Algorithms

8 reviewed · 3 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `algorithms-insert-a-reading` | Stated sorted input and introduced list concatenation. Existing nonempty checks examined names alone, so one new case checks complete pairs. | Fixture and negative case |
| `algorithms-halve-the-search-space` | Stated ascending order and the insertion contract. Illustrated logarithmic search by counting remaining candidates. | Content review |
| `algorithms-recursive-count` | Specified a rooted tree for the recursion exercise. | Content review |

### Build a Route Finder

3 reviewed · 1 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `skyroute-queue-the-frontier` | Defined iterable before constructing the search queue. | Content review |

### JavaScript for the Web

11 reviewed · 7 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `javascript-convert-a-form-value` | Defined the form input and bounded the integer conversion to small, exactly represented values. | Content review |
| `javascript-read-a-record` | Explained array access, length and missing properties. A record containing a literal key property distinguishes static and dynamic lookup. | Fixture |
| `javascript-filter-then-sum` | Introduced lowercase Booleans and two-argument arrow syntax. | Content review |
| `javascript-check-labels` | Introduced strict inequality and conjunction. Added an unrelated duplicate to catch implementations that reject the whole form. | Fixture and negative case |
| `javascript-plan-grid-columns` | Showed JavaScript branch syntax before the first required if statement. | Content review |
| `javascript-follow-an-interaction` | Supplied callback pseudocode in JavaScript so the order of reading, advancing and rendering follows from the example. | Content review |
| `javascript-test-a-button-without-a-browser` | Connected the remainder operation to its Python counterpart and explained why zero must be handled separately. | Content review |

### TypeScript in Practice

8 reviewed · 2 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `typescript-handle-a-union` | Bounded numeric IDs so ordinary decimal output is unambiguous. | Content review |
| `typescript-model-a-request` | Introduced logical negation and disjunction before the integrated client validation task. | Content review |

### HTTP Clients and Servers

8 reviewed · 4 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `http-decode-in-order` | Introduced JSON and a small object example before ordering a fetch and decode. | Content review |
| `http-parse-a-json-response` | A non-array object with a length field and a Boolean payload now test the top-level array requirement. | Fixture and negative case |
| `http-classify-a-response` | Explained helper scope. Added a 201 with a valid body and a 200 with JSON null. | Fixture and negative case |
| `http-create-a-record` | Specified text input and tested tab-only whitespace, an empty initial list, and a name with internal spaces. | Fixture and negative case |

### SQL with SQLite

13 reviewed · 5 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `sql-a-row-needs-an-identity` | Clarified that ordinary SQLite declarations guide conversions without guaranteeing the storage type of every value. | Content review |
| `sql-project-two-columns` | The SQL editor labels the fixture tab Setup. Corrected the instruction that directed learners to Tests. | Content review |
| `sql-count-rows-and-readings` | A repeated nonzero duration now catches SUM(DISTINCT minutes). Updated all three aggregates. | Fixture and negative case |
| `sql-join-names-to-events` | Repeated a legitimate name and duration pair so DISTINCT loses a real visit. | Fixture and negative case |
| `sql-include-unvisited-targets` | Both IDs 1 and 4 are named Io. Feedback now distinguishes the rows by ID. | Content review |

### Build a Visit Dashboard

6 reviewed · 6 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `dashboard-produce-the-summary-rows` | The old totals were already in name order. Placing Io last makes an alphabetical-only query fail while retaining a tie for first. | Fixture and negative case |
| `dashboard-serialize-the-result` | Used the new SQL order and a consistent zero-total record in the serializer tests. | Fixture |
| `dashboard-check-each-incoming-row` | Specified any string as a valid target. Tested the empty string and nonfinite numbers independently. | Fixture and negative case |
| `dashboard-render-a-concise-summary` | Specified preserving input order. The example now detects a renderer that sorts alphabetically. | Fixture and negative case |
| `dashboard-connect-the-client` | Provided the serializer’s exact payloads, explained the return to JavaScript and checked invalid items after valid rows, a numeric item and a fraction. | Fixture |
| `dashboard-locate-a-broken-contract` | Linked the boundary diagnosis to the project’s Python serializer explicitly. | Content review |

### Caching and Message Delivery

7 reviewed · 2 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `services-a-missed-event` | Defined broker and worker before choosing a delivery mechanism. | Content review |
| `services-deduplicate-a-batch` | Specified integer and string identifiers and tested 7 separately from "7". | Fixture and negative case |

### Docker from Image to Service

11 reviewed · 4 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `docker-identify-the-exact-artifact` | Separated a fresh registry lookup from reuse of a local image. | Content review |
| `docker-separate-build-tools` | Explained what the two stages do and disclosed that the path answer ignores case. | Content review |
| `docker-translate-a-port-mapping` | Explained port, loopback and listening addresses before interpreting the mapping. | Content review |
| `docker-resolve-preview` | Replaced a misleading HTTP URL for a database port with an internal metrics endpoint. Tested another unpublished service reachable by peers. | Fixture and negative case |

### Kubernetes and Reconciliation

13 reviewed · 3 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `kubernetes-choose-a-unit-of-scheduling` | Defined the shared namespace and specified that the helper listens on interfaces reachable by the other process. | Content review |
| `kubernetes-follow-the-controllers` | Defined controller and node in the startup sequence. | Content review |
| `kubernetes-list-endpoints` | Added an explicit empty-string value and an absent key in the same selector check. | Fixture and negative case |

### Capstone · The Night Shift

7 reviewed · 6 revised

| Lesson ID | Correction | Verification |
| --- | --- | --- |
| `nightshift-build-a-consistent-summary` | Aligned the SQL identity with the per-night event ID. The composite key permits ID reuse on another night. Night 8 is empty and the event IDs and totals on night 9 match the replay. | Fixture and negative case |
| `nightshift-make-ingestion-retry-safe` | Scoped each dictionary to one night and checked the last accepted visit from night 7. | Fixture |
| `nightshift-publish-the-contract` | Aligned night 9 with the shared snapshot and put the separate zero-minute case on night 11. Specified the JSON key order. | Fixture and negative case |
| `nightshift-detect-partial-results` | Tested the night 9 heading and moved an unrelated case off night 6. A mismatch calls for checking both inputs because the declared total itself could be wrong. | Fixture |
| `nightshift-replay-the-shift` | Explained the per-night store and dictionary traversal. Added a zero-ID replay with a conflict and two zero-minute observations. | Fixture and negative case |
| `nightshift-verify-the-release-order` | Showed old and new response objects and the safe rollback order. The earlier array dashboard is a separate endpoint. | Content review |

## Short-form follow-up · December 15, 2026

Read the 49 flagged lessons in the web module alongside their examples, prompts, starter code, hints, solutions and feedback. The 61 revisions listed above belong to the preceding review. This pass changed 44 of the flagged lessons, some of which also appear above. The new edits affect 36 explanations, three worked examples and five question wordings. Compared all 151 lesson records with the copy immediately before this pass. Exercise fields other than the five prompts were identical, including every test, starter, solution, expected output, choice, ID and XP value. I reran the inventory screen in memory. No code execution or new application build was needed for that comparison.

### Five short outputs retained

| Lesson | Why the existing observation count fits |
| --- | --- |
| `python-hello-night-shift` | The first exercise asks for one exact operator signal. |
| `python-let-python-calculate` | One setup and four scans produce one total. |
| `python-a-name-for-a-measurement` | The learner varies one input in Run and restores it for the single submitted value. |
| `python-a-numeric-string` | Two observations check the parsed value and its actual type. |
| `python-read-a-failed-test` | Two calls isolate the constant gap between zero scans and three scans. |

These are the five remaining flags. Their records are unchanged.

### Clarified prompts and examples

- `python-two-names-two-scopes`, `python-optional-measurements` and `python-read-a-shared-list` name the exact bindings, input cases and final expression to trace. `git-a-movable-pointer` identifies the branch and observation point. `docker-separate-the-template-from-the-process` asks for the running count at the end of the three successful starts.
- `linux-compose-a-data-pipeline` shows the separate runs left by counting too early. `javascript-pass-a-callback` traces the two calls and compares both arrays. `sql-allow-or-reject-missing-values` traces NULL, zero and repeated positive inputs.

### Explanation changes by topic

| Lessons | Added reasoning |
| --- | --- |
| `python-return-a-duration`, `python-draw-a-boundary`, `python-a-running-total`, `python-stop-on-a-condition` | How a caller consumes a return value, how an equality case distinguishes comparisons, where to return and how a partial batch can overspend. |
| `python-select-a-window`, `python-filter-observations`, `python-find-the-missing-visits`, `python-recover-from-bad-input`, `python-average-only-valid-readings`, `python-keep-first-appearances` | Short lists, duplicates, directional subtraction, the exception path, the filtered divisor and encounter order. |
| `linux-read-a-permission-string`, `objects-separate-two-queues`, `algorithms-graph-neighbors`, `skyroute-avoid-cycles` | Triplet selection, shared mutable state, a two-edge walk with a shorter alternative and duplicate queue entries. |
| `typescript-check-a-list`, `typescript-handle-a-union`, `typescript-keep-the-element-type` | Structural compatibility, branch narrowing and legitimate false-like final elements. |
| `http-choose-a-method`, `http-dispatch-a-route`, `http-create-a-record` | A lost response, competing path and method errors, and validation before mutation. |
| `sql-filter-whole-groups`, `sql-join-names-to-events`, `sql-include-unvisited-targets` | When a count exists, why a join repeats an author and how grouping names can hide a person. |
| `dashboard-serialize-the-result`, `dashboard-check-each-incoming-row`, `dashboard-render-a-concise-summary` | Named fields, missing or fractional numbers and the difference between zero data and no data. |
| `services-expire-a-lookup`, `services-deduplicate-a-batch`, `docker-assemble-the-build`, `docker-connect-neighboring-services` | Source changes versus expiry, conflicting duplicate payloads, COPY paths and the origin of a request. |
| `kubernetes-separate-configuration`, `kubernetes-choose-the-right-probe`, `kubernetes-budget-cpu-requests`, `kubernetes-estimate-an-autoscale-decision`, `kubernetes-a-workload-that-should-finish`, `nightshift-size-a-rolling-release` | Mixed configuration during rollout, recovery choices, CPU reservations, the utilization denominator, retry-safe reports and rounding before allowing for outages. |

For the deployment examples, I checked the Kubernetes documentation on [ConfigMaps](https://kubernetes.io/docs/concepts/configuration/configmap/), [resource management](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/) and [horizontal autoscaling](https://kubernetes.io/docs/concepts/workloads/autoscaling/horizontal-pod-autoscale/) on December 15, 2026. The examples use offline scenarios. No changes to release claims or runtime dependencies were made.
