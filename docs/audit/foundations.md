# Independent review of Computer Science foundations

Reviewed December 15, 2026. I read the explanations, examples, instructions, hints, feedback and grading material in all 82 lessons. The four source files keep the same sequence, lesson IDs, exercise IDs, kinds and 1,370 XP. I revised 71 lesson bodies, 22 examples and 52 exercises. All 82 lessons now carry dated references, with 119 source entries including repeated citations. Each lesson contains the material required for its exercises offline.

| Source | Course or guided project | Lessons | XP |
| --- | --- | ---: | ---: |
| [CS01](../../curriculum/cs01.json) | From Calculation to Programs | 16 | 240 |
| CS01 | Computing-History Exhibit | 4 | 100 |
| [CS02](../../curriculum/cs02.json) | Discrete Structures and Proof | 20 | 370 |
| [CS03](../../curriculum/cs03.json) | Mathematics of Computation | 21 | 285 |
| [CS04](../../curriculum/cs04.json) | Circuits, Numbers, and the Tiny-8 Machine | 14 | 200 |
| CS04 | Build a Tiny-8 Emulator | 7 | 175 |

## Changes to the learning sequence

- **From Calculation to Programs.** `cs01-variables-and-values` now walks through a function call before asking for a repair. It explains where inputs come from, what the colon and four spaces do, and why the tests print the returned value. `cs01-data-text-and-binary` uses a four-character string to introduce zero-based indexing and conversion before asking for a nibble value. `cs01-conditionals-branching` explains the second indentation level. `cs01-accumulating-with-conditions` traces halving, parity and doubling. The last test in `cs01-functions-reusable-instructions` changes the helper's result to detect a duplicated calculation. See the [Python introduction](https://docs.python.org/3.15/tutorial/introduction.html) and [control flow tutorial](https://docs.python.org/3.15/tutorial/controlflow.html), checked against Python 3.15.3.
- **Computing-History Exhibit.** `cs01-exhibit-data-model`, `cs01-exhibit-search-filter` and `cs01-exhibit-order-testing` separate malformed entries, exclusive date cutoffs and the index of a chronological decrease. `cs01-final-computing-history-exhibit` requires an independent combined report. Its instructions identify which functions must accept malformed data and how to count distinct valid categories. The history lessons link to the [Computer History Museum timeline](https://www.computerhistory.org/timeline/computers/) and relevant MacTutor pages, including [Chinese numerals](https://mathshistory.st-andrews.ac.uk/HistTopics/Chinese_numerals/).
- **Discrete Structures and Proof.** `cs02-set-operations` and `cs02-relations` bridge the move from lists to sets, tuples, pair unpacking and membership. `cs02-graph-representations` explains why each vertex needs its own neighbor set. `cs02-breadth-first-search` supplies graph setup and asks learners to implement queue traversal. `cs02-network-audit-application` requires separate reachability and graph-wide counts. The mathematical reference is MIT's [Mathematics for Computer Science](https://ocw.mit.edu/courses/6-042j-mathematics-for-computer-science-spring-2015/), spring 2015.
- **Mathematics of Computation.** `cs03-lesson-functions-inputs-outputs` connects algebraic notation with Python calls, multiplication and powers. `cs03-lesson-integration-accumulation` states the rectangle index range and equal-endpoint case. `cs03-lesson-conditional-probability-bayes` uses meteor observations and counts. `cs03-lesson-cumulative-data-analysis` asks learners to implement a four-part summary. Tests cover empty samples, the inclusive threshold, equal timestamps and unequal sampling intervals. The checks round the four results to six places after calculation. See MIT's [Multivariable Calculus](https://ocw.mit.edu/courses/18-02sc-multivariable-calculus-fall-2010/), fall 2010, and [Information Theory](https://ocw.mit.edu/courses/6-441-information-theory-spring-2016/), spring 2016.
- **Circuits, Numbers, and the Tiny-8 Machine.** `cs04-hex-byte-lanes` explains digit selection and fixed width. `cs04-python-logic-prerequisite` separates Boolean expressions from integer bit operations. `cs04-application-packet-decode` specifies packet length, required prefix, checksum behavior, signed field conversion and units. MIT's [Computation Structures](https://ocw.mit.edu/courses/6-004-computation-structures-spring-2017/), spring 2017, provides background. Tiny-8's instruction encodings are local teaching rules.
- **Build a Tiny-8 Emulator.** `cs04-project-alu-flags` now uses legal four-bit immediate operands. `cs04-project-control-flow` isolates wraparound, negative flags, jump behavior and step limits. `cs04-project-assembler` and `cs04-project-disassembler` state label, comment and data-byte conventions. `cs04-project-control-program` provides memory setup and leaves the execution loop to the learner. The zero-start countdown wraps to 255 on its first subtraction. Step 769 stores zero and leaves PC at 6. Step 770 fetches HLT and advances PC to 7.

## Cross-check of independent findings

All 11 review findings in these files were valid. Their resolutions are below. The separate CS05 review is outside this scope.

| Finding | Lesson | Resolution |
| --- | --- | --- |
| R-CS01-01 | `cs01-exhibit-data-model`, `cs01-final-computing-history-exhibit` | Require a plain integer year and reject Booleans. Include zero as a valid year. See [Python built-in types](https://docs.python.org/3.15/builtins/stdtypes.html). |
| R-CS02-01 | `cs02-modular-arithmetic` | Explain that reduction bounds stored residues. The loop still performs one multiplication per exponent unit. |
| R-CS02-02 | `cs02-predicates-quantifiers` | Replaced the ambiguous distractor with “No cage is clean.” |
| R-CS02-03 | `cs02-relations` | Require two-element tuples and give an example in the prompt. |
| R-CS02-04 | `cs02-graph-representations`, `cs02-network-audit-application` | Both sets of tests include an edge listed in both directions. |
| R-CS03-01 | `cs03-lesson-compression-tradeoffs` | The task specifies a binary prefix code for one symbol at a time. Two one-bit words win, averaging one bit. The explanation distinguishes block coding. |
| R-CS03-02 | `cs03-lesson-gradient-direction` | Use ∂f/∂x and ∂f/∂y in both rule and example. Explain that the other variable stays fixed. |
| R-CS03-03 | `cs03-lesson-functions-inputs-outputs` | Distinguish the allowed codomain from the attained image or range using doubling. |
| R-CS04-01 | `cs04-fetch-decode-execute` | Introduce the high and low nibble roles and the three operations before tracing LDI, ADD and HLT. |
| R-CS04-02 | `cs04-signed-wraparound` | Trace inversion and increment of −128 and show why +128 overflows the signed byte. |
| R-CS04-03 | `cs04-project-control-flow`, `cs04-project-control-program` | Define the list, zero-filled memory, dictionary overlay and byte wrapping. Only opcodes 0–8 can be fetched. The contract excludes fetching data bytes 9–15 in the high nibble. |

## Verification and limits

I ran all 36 Python starters and all 36 reference solutions using the bundled Python interpreter, the application's macOS sandbox policy and its runner script. Every starter failed its exercise and all solutions matched the 279 total expected output lines. All 14 choice answers occur exactly once in their options. All seven ordering keys are permutations of their options. I reviewed the remaining 25 short answers against the given examples and requirements.

Additional local checks passed for the reference implementations.

- All 16 nibbles, all 4,096 multiplication pairs in 0–63 and invalid year types.
- 4,095 modular powers against Python's three-argument `pow`. For all 75 labeled simple undirected graphs with one to four vertices, I added duplicate and reversed records and compared against an independent distance matrix. This covered 1,105 source-target distances and 1,390 network audits.
- Left sums for 1–99 rectangles against the sum-of-squares formula, empty vectors, empty variance input and 600 paired sensor cases.
- All 256 bytes through hex conversion, instruction decoding and disassembly. Valid instruction round trips allow HLT to canonicalize to zero. All 8,192 legal ALU combinations, five signed packet temperatures with good and bad checksums and all 256 possible starting countdown bytes passed.

The added lesson tests ship in the JSON. The exhaustive checks above were separate local probes. Output comparison alone cannot prove a learner used a particular algorithm. The indexing and doubling prompts ask for self-review of the method. This audit did not run the native interface, packaged app, screen reader or progress migration. The citation check date records the review date. Historical sources and course terms retain their own dates where available.
