# Full-Stack Development review

Reviewed December 15, 2026 · [org.hallpass.web 1.0.1](../../modules/4-org.hallpass.web.json)

## What changed

I read the explanations, examples, prompts, answers, hints, feedback and tests for all 135 lessons in the 17 original courses. The revision adds 16 coding lessons and keeps every existing course, project flag, chapter, lesson, exercise ID, exercise kind, starter, reference answer and XP value. The original lessons retain their relative order. New work adds 500 XP for a total of 3,440. Previously earned credit stays attached to the same exercises. Completing the expanded path requires the additional exercises.

Across the original lessons, 100 had explanation or example edits, 24 had prompt, hint or feedback edits, 70 had changed tests or fixtures, and 64 had citation changes. These groups overlap. The lists below identify each original lesson and the parts actually changed. A source-only change indicates the lesson was reviewed and kept as written.

Each new exercise uses skills already introduced, with helper code when learners would otherwise need an earlier solution. The new prompts use concrete inputs and outputs. Text examples are at most 49 characters per line. The review covered content accessibility, including naming controls, preserving keyboard interaction in the explanation and providing textual labels for distinctions that could otherwise depend on spacing. Native window layout, assistive technology and keyboard traversal require separate testing.

## Checks and scope

- All 95 reference implementations produced the expected output and all 95 starters failed. The 440 expected lines include SQL result rows and diagnostic values. Several lines can describe a single test case.
- The local content checks ran 62 Python pairs with bundled Python 3.15.3, 11 SQL pairs in fresh SQLite 3.54.0 databases, 11 JavaScript pairs and 11 TypeScript pairs in Node 26.13.1. TypeScript used the app’s own strict compiler script, bundled compiler 6.0.3 and ES5 declarations. These checks leave native sandbox and QuickJS verification to the application tests.
- All 30 choices include their solution. All 10 ordering solutions are permutations of their displayed steps and differ from the displayed order. I checked the intended answers for 15 short responses and the one capacity simulation against their prompts. No GUI run is claimed here.
- All instruction and fixtures are in the module. The [dated source notes](../../Courses/stack-sources.md) record the primary manuals and release context used for this edition. Dates on live manuals indicate the review date. No new release or deployment status was inferred in this pass.
- The grader compares observable results. Visible fixtures allow hardcoded answers. Trace questions and models of infrastructure are marked below. A passing grade cannot certify production readiness.

## Course findings

Each entry lists the specific changes and open limits. Expand the lesson record to see the full coverage. **Lesson** means body or example, **prompt** includes hints and feedback, and **checks** includes fixture and expected-output changes.

### Python from Scratch

`python-let-python-calculate` now shows precedence in a worked expression before the first arithmetic edit. `python-a-name-for-a-measurement` tells learners why changing the input makes the fixed expected value disagree. `python-shared-configuration` now varies the constant during a test. `python-count-by-target` compares sorted entries so equivalent dictionaries can pass. `python-final-check-the-night-budget` distinguishes processing requests in order from sorting for maximum count.

`python-make-an-assumption-executable` explicitly leaves the extra assertion to self-review. The grader checks printed values and raised errors. A single literal can still pass the first print and arithmetic exercises.

<details>
<summary>30 lessons · 0 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `python-hello-night-shift` | lesson, prompt, sources |
| `python-let-python-calculate` | lesson, sources |
| `python-a-name-for-a-measurement` | lesson, prompt, sources |
| `python-a-numeric-string` | lesson, sources |
| `python-return-a-duration` | prompt, checks, sources |
| `python-defaults-and-composition` | lesson, checks, sources |
| `python-two-names-two-scopes` | lesson, sources |
| `python-shared-configuration` | lesson, checks, sources |
| `python-read-a-failed-test` | lesson, sources |
| `python-make-an-assumption-executable` | lesson, prompt, checks, sources |
| `python-pack-a-storage-card` | lesson, checks, sources |
| `python-binary-status-lights` | lesson, sources |
| `python-draw-a-boundary` | checks, sources |
| `python-choose-the-first-matching-rule` | lesson, checks, sources |
| `python-a-running-total` | lesson, sources |
| `python-stop-on-a-condition` | checks, sources |
| `python-select-a-window` | checks, sources |
| `python-filter-observations` | checks, sources |
| `python-look-up-a-target` | lesson, checks, sources |
| `python-count-by-target` | lesson, prompt, checks, sources |
| `python-distinct-targets` | lesson, checks, sources |
| `python-find-the-missing-visits` | checks, sources |
| `python-recover-from-bad-input` | prompt, checks, sources |
| `python-reject-impossible-durations` | lesson, checks, sources |
| `python-describe-a-function` | lesson, sources |
| `python-optional-measurements` | lesson, sources |
| `python-average-only-valid-readings` | prompt, checks, sources |
| `python-keep-first-appearances` | checks, sources |
| `python-read-a-shared-list` | lesson, sources |
| `python-final-check-the-night-budget` | lesson, checks, sources |

</details>

### The Linux Command Line

`linux-orient-yourself` now explains the prompt and cd before interpreting the transcript. `linux-compose-a-data-pipeline` explains the pipe character and the source command. The new `linux-adjacent-runs` asks for a Python model of the middle operation with duplicate, empty and case-sensitive lines. `linux-read-a-permission-string` labels each triplet in text.

`linux-orient-yourself` uses case-insensitive answer checking. The Linux exercises never run shell commands or change real permissions.

<details>
<summary>6 lessons · 1 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `linux-orient-yourself` | lesson |
| `linux-a-filename-with-spaces` | lesson |
| `linux-compose-a-data-pipeline` | lesson, sources |
| `linux-adjacent-runs` | new py |
| `linux-save-the-report` | lesson |
| `linux-read-a-permission-string` | lesson |

</details>

### Build a Night Log

`nightlog-skip-malformed-records` now checks extra fields, negative numbers and empty durations. `nightlog-sum-by-target` accepts either insertion order by comparing sorted items. `nightlog-deliver-the-shift-report` shows an explicit formatting loop before learners combine stages.

`nightlog-separate-the-fields` assumes exactly one delimiter. Quoted CSV fields and streaming files remain outside this project.

<details>
<summary>4 lessons · 0 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `nightlog-separate-the-fields` | lesson, checks, sources |
| `nightlog-skip-malformed-records` | lesson, checks, sources |
| `nightlog-sum-by-target` | lesson, prompt, checks, sources |
| `nightlog-deliver-the-shift-report` | lesson, checks, sources |

</details>

### Git and Version History

`git-prepare-a-commit` introduces status and staged-diff behavior before the ordering exercise. `git-compare-snapshots` turns the three versions in `git-the-second-edit` into independent Boolean checks. A reverted working file can still have two pending differences. `git-bring-the-change-home` explains why fast-forwarding needs a descendant.

`git-compare-snapshots` models a single tracked file. There is no live repository, merge-conflict exercise or remote synchronization.

<details>
<summary>5 lessons · 1 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `git-prepare-a-commit` | lesson |
| `git-the-second-edit` | lesson |
| `git-compare-snapshots` | new py |
| `git-a-movable-pointer` | lesson |
| `git-bring-the-change-home` | lesson |

</details>

### Object-Oriented Python

`objects-protect-the-budget` checks zero and exhausted balances. The new `objects-share-one-budget` gives two observers one shared Budget and independent visit lists, with the reserve helper visible. `objects-separate-two-queues` then checks that both queues can mutate independently. `objects-replace-one-behavior` now checks the required inheritance relationship.

`objects-compose-a-report` checks two renderer implementations and empty input. It cannot establish whether a design will support arbitrary future renderers.

<details>
<summary>6 lessons · 1 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `objects-construct-a-visit` | lesson, checks, sources |
| `objects-protect-the-budget` | lesson, checks, sources |
| `objects-share-one-budget` | new py |
| `objects-separate-two-queues` | prompt, checks, sources |
| `objects-replace-one-behavior` | checks, sources |
| `objects-compose-a-report` | lesson, checks, sources |

</details>

### Functional Programming

`functional-pass-a-transformation` explains lambda before `functional-remember-a-threshold`. A third transformation avoids relying on the coincidentally identical first two outputs. `functional-build-a-pipeline` checks the returned type. The new `functional-decorate-a-reader` checks actual calls and distinguishes missing values from zero.

`functional-decorate-a-reader` handles one argument. It does not cover keyword forwarding or wrapper metadata.

<details>
<summary>5 lessons · 1 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `functional-preserve-the-original` | prompt, checks, sources |
| `functional-pass-a-transformation` | lesson, prompt, checks, sources |
| `functional-remember-a-threshold` | lesson, checks, sources |
| `functional-build-a-pipeline` | lesson, checks, sources |
| `functional-decorate-a-reader` | new py |

</details>

### Data Structures and Algorithms

`algorithms-count-comparisons` separates exact calls from asymptotic growth. New `algorithms-insert-a-reading` teaches stable ties before binary search. `algorithms-undo-edits` implements a stack. `algorithms-recursive-count` teaches base cases on a finite tree after graph neighbors. `algorithms-graph-neighbors` now explicitly requests sorted results and checks missing intermediate vertices.

`algorithms-recursive-count` accepts an equivalent iterative implementation. Exercises test outputs without measuring complexity, recursion depth or timing.

<details>
<summary>8 lessons · 3 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `algorithms-count-comparisons` | lesson, sources |
| `algorithms-insert-a-reading` | new py |
| `algorithms-halve-the-search-space` | lesson, checks, sources |
| `algorithms-match-the-operation` | lesson, sources |
| `algorithms-undo-edits` | new py |
| `algorithms-graph-neighbors` | prompt, checks, sources |
| `algorithms-recursive-count` | new py |
| `algorithms-breadth-first-traversal` | lesson, sources |

</details>

### Build a Route Finder

`skyroute-queue-the-frontier` explains imports and list copying. `skyroute-avoid-cycles` exercises the same seen set across calls. `skyroute-find-the-shortest-route` uses a nonalphabetical tied route, a self-loop and a missing start to distinguish traversal order and termination.

`skyroute-find-the-shortest-route` copies paths and assumes unweighted edges. There is no weighted route search or memory benchmark.

<details>
<summary>3 lessons · 0 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `skyroute-queue-the-frontier` | lesson, checks, sources |
| `skyroute-avoid-cycles` | checks, sources |
| `skyroute-find-the-shortest-route` | lesson, checks, sources |

</details>

### JavaScript for the Web

`javascript-move-a-formula-to-javascript` explains local execution before browser topics. `javascript-name-the-control` calls out the text grader’s case tolerance. The new `javascript-check-labels` checks actual ID case, missing associations and duplicates. `javascript-plan-grid-columns` checks an exact fit and a one-pixel miss. `javascript-follow-an-interaction` connects keyboard activation to the handler.

`javascript-check-labels` enforces this project’s one-label convention. HTML supports other valid labeling patterns. Neither it nor `javascript-plan-grid-columns` exercises a real DOM, layout engine, keyboard or screen reader.

<details>
<summary>11 lessons · 2 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `javascript-move-a-formula-to-javascript` | lesson, prompt, checks |
| `javascript-convert-a-form-value` | prompt, checks |
| `javascript-read-a-record` | checks |
| `javascript-pass-a-callback` | lesson, checks |
| `javascript-filter-then-sum` | prompt, checks |
| `javascript-name-the-control` | lesson, prompt |
| `javascript-check-labels` | new js |
| `javascript-divide-the-workspace` | lesson |
| `javascript-plan-grid-columns` | new js |
| `javascript-follow-an-interaction` | lesson |
| `javascript-test-a-button-without-a-browser` | checks |

</details>

### TypeScript in Practice

`typescript-annotate-a-function` identifies the compiler and declaration limits before the first diagnostic. `typescript-validate-external-input` now exercises negative, Boolean and nonfinite values. `typescript-model-a-request` checks a positive count as text. `typescript-preserve-a-common-field` explains optional chaining before testing a second record shape.

`typescript-keep-the-element-type` and related tasks compile under strict settings, but the checks do not prohibit type assertions or explicit any. These exercises use the bundled declarations.

<details>
<summary>8 lessons · 0 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `typescript-annotate-a-function` | lesson, checks |
| `typescript-shape-a-visit` | lesson, checks |
| `typescript-check-a-list` | lesson, checks |
| `typescript-handle-a-union` | checks |
| `typescript-validate-external-input` | lesson, checks |
| `typescript-model-a-request` | lesson, checks |
| `typescript-keep-the-element-type` | checks |
| `typescript-preserve-a-common-field` | lesson, checks |

</details>

### HTTP Clients and Servers

`http-reach-the-endpoint` expands DNS, TCP and TLS roles. `http-decode-in-order` introduces promises and successful status codes. The new `http-classify-a-response` checks no connection, non-200 responses, invalid JSON, empty and populated arrays. `http-create-a-record` now shows Python strip in the Python task and exercises sequential creation.

`http-dispatch-a-route` intentionally returns only status numbers. There is no live transport or header verification. `http-classify-a-response` models an endpoint with a specific success status.

<details>
<summary>8 lessons · 1 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `http-dissect-a-url` | lesson, sources |
| `http-reach-the-endpoint` | lesson, sources |
| `http-choose-a-method` | lesson, sources |
| `http-decode-in-order` | lesson |
| `http-parse-a-json-response` | lesson, checks |
| `http-classify-a-response` | new js |
| `http-dispatch-a-route` | checks, sources |
| `http-create-a-record` | lesson, checks, sources |

</details>

### SQL with SQLite

`sql-project-two-columns` now inserts non-rowid keys out of order so a plain table scan misses the requested order. `sql-compare-with-the-mean` now includes a row exactly at the mean and a missing value. `sql-join-names-to-events` adds unmatched rows and `sql-include-unvisited-targets` includes repeat names. New `sql-preserve-empty-nights` checks absent visits, cancellation, NULL and zero separately.

`sql-choose-an-index` is conceptual. Result comparisons cannot verify a query plan, mandatory alias or specific SQL syntax. One database fixture per query still permits overly specific answers.

<details>
<summary>13 lessons · 1 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `sql-a-row-needs-an-identity` | lesson |
| `sql-allow-or-reject-missing-values` | lesson |
| `sql-project-two-columns` | lesson, checks |
| `sql-filter-before-limiting` | checks |
| `sql-recognize-missing-data` | prompt |
| `sql-count-rows-and-readings` | lesson |
| `sql-filter-whole-groups` | checks |
| `sql-join-names-to-events` | prompt, checks |
| `sql-include-unvisited-targets` | prompt, checks |
| `sql-preserve-empty-nights` | new sql |
| `sql-compare-with-the-mean` | lesson, checks |
| `sql-keep-a-booking-consistent` | lesson |
| `sql-choose-an-index` | lesson |

</details>

### Build a Visit Dashboard

`dashboard-produce-the-summary-rows` scrambles tied input order. `dashboard-check-each-incoming-row` adds missing and mistyped fields, and `dashboard-render-a-concise-summary` distinguishes zero from empty. New `dashboard-connect-the-client` decodes and checks an entire JSON response before rendering. One bad item must invalidate the report.

`dashboard-connect-the-client` uses fixed JavaScript helpers mirroring the typed contracts. Each exercise is independent. Editing the earlier SQL or Python does not modify a later exercise.

<details>
<summary>6 lessons · 1 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `dashboard-produce-the-summary-rows` | lesson, checks |
| `dashboard-serialize-the-result` | checks, sources |
| `dashboard-check-each-incoming-row` | checks |
| `dashboard-render-a-concise-summary` | lesson, checks |
| `dashboard-connect-the-client` | new js |
| `dashboard-locate-a-broken-contract` | lesson, sources |

</details>

### Caching and Message Delivery

`services-a-changing-sky-map` defines the exact freshness boundary. `services-validate-a-cached-copy` explains 304 and 204 before the choice. The new `services-cache-aside` records load calls and checks expiry, cache hits, zero and isolated keys. `services-deduplicate-a-batch` now covers a zero ID and conflicting payload.

`services-cache-aside` uses a local clock and no concurrent writers. `services-deduplicate-a-batch` keeps a batch in memory. There is no broker, durable store or failure-injection environment.

<details>
<summary>7 lessons · 1 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `services-a-changing-sky-map` | lesson, prompt, sources |
| `services-validate-a-cached-copy` | lesson, sources |
| `services-expire-a-lookup` | prompt |
| `services-cache-aside` | new py |
| `services-a-missed-event` | lesson |
| `services-acknowledge-after-work` | lesson |
| `services-deduplicate-a-batch` | checks |

</details>

### Docker from Image to Service

`docker-assemble-the-build` separates build and launch. `docker-separate-build-tools` shows dependencies installed before the build. `docker-connect-neighboring-services` introduces a bridge network before `docker-resolve-preview`, which exercises host and peer destinations, unpublished ports and unknown services. `docker-wait-for-readiness` labels the intentionally incomplete Compose fragment.

`docker-resolve-preview` constructs URL strings. The exercises do not pull images, build them, open ports or test real network reachability. Example images and tags are illustrative.

<details>
<summary>11 lessons · 1 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `docker-separate-the-template-from-the-process` | lesson |
| `docker-identify-the-exact-artifact` | lesson |
| `docker-assemble-the-build` | lesson |
| `docker-keep-dependencies-reusable` | lesson |
| `docker-separate-build-tools` | lesson |
| `docker-persist-an-observation` | lesson |
| `docker-translate-a-port-mapping` | lesson, prompt |
| `docker-connect-neighboring-services` | lesson, sources |
| `docker-resolve-preview` | new py |
| `docker-wait-for-readiness` | lesson |
| `docker-trace-the-failing-startup` | lesson |

</details>

### Kubernetes and Reconciliation

`kubernetes-list-endpoints` follows `kubernetes-select-the-right-pods` and tests missing labels, additional labels, readiness and ordering. `kubernetes-map-service-ports` now shows a Service selector. `kubernetes-survive-one-unavailable-pod` explains the minimum test numerically. `kubernetes-constrain-a-rollout` separates rollout bounds from availability guarantees.

`kubernetes-list-endpoints` models a narrow selector and readiness rule. The built-in replica simulator uses fixed throughput and failure assumptions. No control plane, metrics service or cluster runs.

<details>
<summary>13 lessons · 1 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `kubernetes-choose-a-unit-of-scheduling` | lesson |
| `kubernetes-follow-the-controllers` | lesson |
| `kubernetes-recover-from-drift` | prompt |
| `kubernetes-select-the-right-pods` | lesson |
| `kubernetes-list-endpoints` | new py |
| `kubernetes-map-service-ports` | lesson |
| `kubernetes-separate-configuration` | lesson |
| `kubernetes-choose-the-right-probe` | lesson |
| `kubernetes-budget-cpu-requests` | lesson |
| `kubernetes-survive-one-unavailable-pod` | lesson |
| `kubernetes-constrain-a-rollout` | lesson |
| `kubernetes-estimate-an-autoscale-decision` | lesson |
| `kubernetes-a-workload-that-should-finish` | lesson |

</details>

### Capstone · The Night Shift

`nightshift-make-ingestion-retry-safe` now detects conflicts where only the target changed. `nightshift-detect-partial-results` checks both over- and under-reported totals. New `nightshift-replay-the-shift` connects ingestion, grouping, JSON serialization and a decoded report using shared helpers, retries, invalid replays and an empty night. `nightshift-size-a-rolling-release` clarifies the zero-demand reserve.

`nightshift-replay-the-shift` uses a fresh in-memory store for one night. `nightshift-verify-the-release-order` is a plan. The project does not supply a production server, concurrent transaction handling or a live rollout.

<details>
<summary>7 lessons · 1 added</summary>

| Lesson ID | Changes |
| --- | --- |
| `nightshift-build-a-consistent-summary` | lesson, checks |
| `nightshift-make-ingestion-retry-safe` | checks, sources |
| `nightshift-publish-the-contract` | checks, sources |
| `nightshift-detect-partial-results` | checks |
| `nightshift-replay-the-shift` | new py |
| `nightshift-size-a-rolling-release` | prompt, checks |
| `nightshift-verify-the-release-order` | lesson |

</details>
