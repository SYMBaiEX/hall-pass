# Can a beginner start here?

December 15, 2026 · Hall Pass 0.1.3 · [Study guide](../../curriculum/STUDY.md) · [Review records](../../curriculum/beginner-audit.tsv)

Try the [first warm-up](../screens/warmup.png) with pencil and paper. Cross out marks for each group of crayons and draw one mark for a return. Check your work. The first assignment applies the same idea to a pump that runs for twelve minutes and a tank that gets one refill. The numbers are larger, so the [extra explanation](../screens/first-principles.png) uses pencils, bundles and boxes to introduce place value.

## What changed

- [Starting from zero](access-start.md) describes the revisions to arithmetic, units, reading a table, basic probability, Python and early computing. The first programming task lets the learner see a mismatch, change a quoted message and retry. The 30 Python course examples now run individually and produce visible results.
- [Stage transitions](access-transitions.md) describe twelve short, ungraded activities. Each [warm-up](../../curriculum/bridges.json) has a demonstration, a new case and a check the learner can reveal. A learner can practice separating a repeated event from a new record before studying retries, or work through one row operation before implementing a rank calculation.
- **First principles** opens above the lesson by default. It can explain a symbol, trace a program, unpack a unit or work a smaller case. **Settings → Workspace** changes the default. These explanations carry no grade or XP. Some lessons needed changes in the core example itself, including a household cost comparison with ambiguous wording and an exhibit example that revealed a solution.
- **Study plan → First hour & study tips** includes the complete offline guide. Each section opens separately. The first session teaches the controls alongside the arithmetic. The guide also covers choosing a starting point, using the lab, evaluating your own work and defending a capstone.

## Coverage

| Stage | Lessons | Extra explanations | Already covered in the lesson |
| --- | ---: | ---: | ---: |
| 1 · First evidence and programs | 73 | 23 | 50 |
| 2 · Explaining results | 91 | 56 | 35 |
| 3 · Programming tools | 67 | 40 | 27 |
| 4 · Physical science | 16 | 15 | 1 |
| 5 · Proof and algorithms | 87 | 68 | 19 |
| 6 · Public decisions | 32 | 23 | 9 |
| 7 · Reliable applications | 126 | 78 | 48 |
| 8 · Systems design | 58 | 40 | 18 |
| 9 · Measurement | 39 | 27 | 12 |
| 10 · Machine learning | 90 | 55 | 35 |
| 11 · AI tools | 62 | 31 | 31 |
| 12 · Application defense | 10 | 9 | 1 |
| **Total** | **751** | **465** | **286** |

The review covers the six paths selected by the [study plan](../../src/study.rs). The 117 Blockchain Engineering and 51 Quantum Computing electives were included in the regression tests and excluded from the beginner review. “Already covered” reflects the final text, including inline revisions. Relative to the [0.1.2 snapshot](../../curriculum/baseline-0.1.2.tsv), 505 distinct lessons changed. Of the 52 with edits outside the new explanation field, 12 also have a new explanation. All 919 lesson and exercise IDs and XP values stayed the same.

## How to inspect the decisions

We assumed everyday English, basic counting and access to a laptop. We did not assume previous coursework in mathematics, software development or AI. The question for each assignment was what a learner would have to understand before they could even attempt it. Reviewers looked for a missing operation, symbol, convention or reasoning step, then checked the teaching and proposed another worked example where needed.

The [work plan](../../curriculum/access-plan.json) split the route into 20 ordered groups. The initial workers saw the current lessons, assignments and examples, plus earlier titles. Eighteen workers returned a first pass. Three additional agents reviewed the full sequence in ranges 1–225, 226–488 and 489–751. They wrote the two stalled groups independently, covering 376–413 and 489–525. The final decisions include edited examples, corrected arithmetic, removed answer cues and explicit choices to leave adequate explanations alone.

Each review row names a skill, where it is taught and the exact lesson revision. [Study tests](../../tests/study.rs) compare the order against the app, check warm-up fields and catch repeated examples and some solution leaks. [Inventory checks](../../scripts/inventory.py) flag changed lesson fingerprints and protect earlier credit keys and XP. [Release checks](../VERIFICATION.md) cover actual offline grading, Settings and persistence.

This is an agent-led content review. A single skill label cannot capture every possible misconception. The checks cannot establish whether a first-time learner can transfer the skill unaided. The next useful test is to observe a new learner attempt the tank problem, recover from a Python error and explain a new example after a delay. Record where they first need help and revise the teaching there.
