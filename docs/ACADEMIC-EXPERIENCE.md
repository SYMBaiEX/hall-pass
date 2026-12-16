# A first lesson someone can finish on their own

> **Implementation update** — The [local classroom pilot](../classroom/README.md) now covers assignment snapshots, private deadlines, delivery receipts, teacher feedback and linked revisions for fictional learners. The audit below describes the original baseline. Live school deployment remains a separate decision.

**Build the recovery path first.** A learner should be able to make a mistake, ask for help, edit the same draft, leave, come back and explain what counted. A teacher should be able to return that specific attempt for revision. Both journeys can be tested with the existing lessons. No new course, student account or subscription is needed for the prototype.

## Which problem are we solving?

| Possible problem | Signal that distinguishes it | First experiment |
| --- | --- | --- |
| Discoverability | A new learner can solve a task after someone points to it but cannot choose a starting point. | Compare the existing dashboard with a direct first-task preview and one suggested next step. |
| Error recovery | The learner finds the task but loses work, submits accidentally or cannot act on feedback. | Compare the current form with a reversible reset, a nearby hint and an explicit retry. |
| Assessment validity | A learner can obtain the displayed outcome without demonstrating the intended skill. | Try unchanged starter text, a practice pass and a revised submission. Identify the evidence each state actually has. |

Start with recovery because the same interruption can cost a draft on either client. Treat the claims made about practice as a separate immediate issue. The audit found 315 unchanged starter responses that meet the browser's input requirement. That lets users record practice after comparing a solution. It does not grant a verified award.

## Read the evidence

- [Learner walkthrough](LEARNER-AUDIT.md) covers entry, mistakes, keyboard use, practice, visual alternatives and a repeatable inventory of 919 exercises.
- [Six learning products](LEARNING-BENCHMARK.md) compares retry, narration, exploration, simulation, tracing and delayed review.
- [School platform review](ACADEMIC-PLATFORM.md) covers Moodle, Google Classroom, Canvas, school integrations, evidence contracts, privacy boundaries and the limits of local grading.

These are feature and source comparisons. They do not estimate learning gains or establish suitability for an age group. The baseline is the checkout at 2f0b86f. No coursework changed during this review.

## A more precise brief

An experienced learning designer would observe the first wrong answer and the next independent action. Begin with raw prompts, actual controls, recorded attempt fields, versioned work samples and a fresh local profile. Compare the same task on the desktop and web. Use a keyboard walkthrough, screen reader, a disconnected restart and a counterbalanced task test. Independent evidence comes from work surviving intact, a learner describing what happened without coaching and a teacher retrieving the exact version they reviewed.

The following terms are ranked by how much they change the first implementation.

| Rank and term | What it means here | Ask an agent to demonstrate |
| --- | --- | --- |
| 1 · [Activity completion](https://docs.moodle.org/en/Activity_completion) | A defined event satisfies a specific learning activity. A practice mark needs a different label from a grade. | Show the criterion before a learner starts and identify exactly which event met it. |
| 2 · [Error suggestion](https://www.w3.org/WAI/WCAG22/Understanding/error-suggestion.html) | A known correction can help someone recover from a mistake. | On the numeric pump task, explain units for “900 L” without calling the arithmetic wrong or giving away an unknown answer. |
| 3 · [Attempt](https://docs.moodle.org/en/Using_Quiz) | One try has its own answers and lifecycle. | Restore an interrupted attempt and distinguish a retry of delivery from revised work. |
| 4 · [Status messages](https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html) | A result can be announced to assistive technology while the learner keeps editing. | Announce the result once and preserve the insertion point. |
| 5 · [Focus order](https://www.w3.org/WAI/WCAG22/Understanding/focus-order.html) | Keyboard navigation must preserve meaning and operability. | Go from answer to hint and back, then cancel reset, without a pointer. |
| 6 · [Competency](https://docs.moodle.org/en/Competencies) | Proficiency describes a demonstrable skill, distinct from time spent. | Compare immediate success with performance on a later, equivalent problem. |
| 7 · [Access restrictions](https://docs.moodle.org/en/Restrict_access) | A school can decide when a task becomes available. | Explain prerequisites and offer a route to meet them while preserving independent offline practice. |
| 8 · [OneRoster](https://www.1edtech.org/standards/oneroster) | Schools exchange classes, enrollments and grades in a shared format. | Import a fictional section twice and show that withdrawal removes access. |
| 9 · [LTI](https://www.1edtech.org/standards/lti) | A learning platform can launch an external tool in context. | Open the assigned task from a partner sandbox and restore the correct section. |
| 10 · [Open Badges](https://www.1edtech.org/standards/open-badges) | A signed achievement binds an issuer, recipient and criteria to a claim. | Verify a sample award and its current status without exposing a learner's draft. |

**Borrow from accessible form design.** Error suggestions, focus order and status messages transfer directly. An assessment sometimes must withhold a correction until the attempt ends. **Borrow from parcel delivery.** A receipt distinguishes a saved draft from work the server received. A receipt says nothing about quality or authorship. **Borrow from publishing.** A decision refers to an immutable edition. A revised answer needs its own review, while personal notes stay private.

## Proposed experience and release gates

| Order | Client behavior | Server boundary | Evidence required |
| --- | --- | --- | --- |
| 1 · Start and recover | One starting point, optional plain-language help, reversible reset and a clear distinction between checking and submitting. Offer a local voice only when available. | None. Keep the personal path usable offline. | A novel user can find the task, retry and resume. Zero lost edits or accidental submissions in the pilot. |
| 2 · Practice | Show unresolved misses separately from scheduled reviews. Preserve filters, drafts, context and prior credit. | No automatic uploads. Show what is retained on shared devices and how to clear it. | Replaying a pass clears the miss exactly once. A changed exercise version cannot inherit an unsupported claim. |
| 3 · Hand in | Preview a single work sample. Distinguish saved, sending, received and returned. Show whose turn it is. | Pin the assignment revision, authenticate section membership, deduplicate delivery and keep teacher decisions independent. | Lose a reply, restart offline and resend. The original receipt and feedback survive. |
| 4 · Teach | Offer a section view by next action, accessible alternatives, private individual deadlines, feedback and revision comparison. | Record role, release decision, criterion, correction and effective deadline. Exclude plugin use and personal notes. | An instructor can find missing work without marking it wrong. An adjustment is invisible to classmates. |
| 5 · Integrate and attest | Give the learner a portable record with the exact claim, correction route and verification state. | Pick a grade authority with a school partner. Separate practice content from assessed tasks, review and issuance. | A local flag, public answer or PDF cannot mint an award. Unavailable verification stays unknown. |

**Prototype result.** Run `python3 -B scripts/classroom_probe.py` in the checkout. Across six orders of a local practice mark, a repeated delivery and returned feedback, one mutable status retained the return twice. Separate decisions retained it six times. The [SQLite experiment](../scripts/classroom_probe.py) also rejects replacement of reviewed work under the same ID. Use separate records for the pilot. This is a model with synthetic data, not a hosted gradebook.

**Decisions to leave open.** Choose a first age range with an educator, decide whether shared computers are in scope, name the authority for school records and set retention, assessment and appeals policies before a live pilot. Avoid age inference, mandatory accounts, surveillance and promises of cheat-proof assessment.

## Implementation prompt for the next team

> Use the current arithmetic and code exercises to prototype one complete recovery flow on desktop and web. Start from a clean profile. Let a first-time learner discover a starting point, make a mistake, find a hint, revise, cancel a reset and resume after interruption. Keep local practice available without an account. Demonstrate the difference between a check, self-review, submission and instructor decision. Model a teacher returning one work sample while a disconnected client retries the same delivery. Protect drafts and unrelated personal data. Compare the existing flow with the smallest changed version. Prototype every disputed choice that a test can settle, report observed results and recommend the option that preserves work and improves unaided recovery. Include keyboard, assistive technology, compact layout and offline cases. Report untested assumptions. Leave age range, school policy and paid access to the product owner. Do not write new lessons or enroll real students.
