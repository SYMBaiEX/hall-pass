# From practice to classroom evidence

> **Connected rehearsal** — The [local Rust study desk](../platform/README.md) now connects fictional accounts to browser practice, teacher feedback, revocable summaries and signed demo records. See the [dependency graph](roadmap.html) and [database decision](STORAGE.md). The service is loopback only. No real school enrollment, verified awards or paid plans are live.

> **Implementation update** — The [local classroom pilot](../classroom/README.md) now covers assignment snapshots, private deadlines, delivery receipts, teacher feedback and linked revisions for fictional learners. The audit below describes the original baseline. Live school deployment remains a separate decision.

**Decision for the first school pilot** — Let a teacher assign one existing lesson, receive a work sample, return feedback and see a revision. Keep personal practice free and usable without an account. Defer verified awards until a distinct assessment service can substantiate them.

This is a design review of the 0.1.13 checkout. The classroom service, integrations and release checks below are proposals. No student records were used.

## What a learner can trust today

| Surface | Evidence in this checkout | Consequence |
| --- | --- | --- |
| Desktop | [Profile](../src/progress.rs) stores notes, drafts, XP, history and credentials together. [WorkSample](../src/portfolio.rs) freezes work with a lesson version. [Storage](ARCHITECTURE.md#local-data-and-offline-operation) is local and unencrypted. | Share a preview of a selected sample. Uploading the profile would disclose unrelated private work. A shared OS login currently shares the default profile. |
| Browser | [Practice](../website/learn.js) fetches static data and saves the last lesson and completion IDs in browser storage. [Privacy](../website/privacy.html) documents loss of unsaved answers on reload. | A checked lesson can mean self-reported completion. It does not establish a passing grade. Show a save warning before a learner navigates away from unfinished work. |
| Hosting | [Site build](../website/README.md) publishes static lessons. The separate [music callback](../music-auth/return.js) returns a code to the desktop client. The [registry](../src/registry.rs) distributes modules. | None owns enrollment, authorization or marks. Keep school identity entirely independent of music identity. A browser UI alone cannot supply those services. |
| Grading | [Native execution](../src/grade/runner.rs) depends on local runtimes. [Evaluation](../src/grade.rs) can accept another runner. Public materials include solutions. | Preserve immediate formative feedback. A local result, certificate PDF or browser completion must never authorize a verified award. |

## What other systems make explicit

| Reference behavior | Missing decision for Hall Pass | Pilot acceptance check |
| --- | --- | --- |
| [Moodle activity completion](https://docs.moodle.org/en/Activity_completion) distinguishes viewing, meeting a score and learner confirmation. | State the criterion before work begins. | A learner can distinguish “I finished reading” from “Your teacher reviewed this.” Opening a page never satisfies a score requirement. |
| [Google Classroom submissions](https://developers.google.com/workspace/classroom/reference/rest/v1/courses.courseWork.studentSubmissions) track turn-in, return, reclaim and grade history. | Preserve who holds the next action, the reviewed version and when feedback becomes visible. | A student revises returned work. The teacher can compare both versions. A draft mark stays private until released. |
| [Canvas assignment overrides](https://developerdocs.instructure.com/services/canvas/resources/assignments) target individuals, groups or sections. | Give each student an effective deadline, attempt allowance and accessible alternative. | The accommodated student sees the correct date in local time. Other students see neither the adjustment nor its reason. |
| [OneRoster](https://www.1edtech.org/standards/oneroster) exchanges enrollments and grades. [LTI](https://www.1edtech.org/standards/lti) connects learning tools to an LMS. | Choose an enrollment authority and one owner for each published grade. | Start with a fixture roster, then a partner sandbox. Reimporting keeps one enrollment. A removed learner loses access. Replaying a grade delivery produces one grade. |
| [Open Badges](https://www.1edtech.org/standards/open-badges) describes issuer, recipient, achievement criteria and evidence. | Define what the issuer examined and what a verifier may see. | An award can be checked without exposing drafts or a public student directory. Withdrawn awards cannot appear valid. |

## Prototype and choice

Option A would extend the profile with a single per-lesson status and reconcile by last write. Option B keeps local practice independent and projects school status from teacher decisions and server receipts keyed to a particular attempt.

A disposable SQLite model replayed all six arrival orders of a self-marked completion, a delayed submission retry and a teacher return for the **same** attempt. Last-write status displayed the return in only two orders. A separate decision table displayed it in six. The difference follows from ownership. Only a teacher decision can change the review. This tests one conflict in a model, not network performance, deployed software or learning outcomes.

Run `python3 -B scripts/classroom_probe.py` from the checkout root. To repeat manually, permute the three events. For A, overwrite status on each event. For B, keep self marks local, insert retries with a unique attempt key and read the latest teacher decision ordered by server sequence. Assert the final state is returned. Add a second attempt as a separate row to test a genuine revision.

**Choose B.** A student can practice while disconnected, then explicitly hand in a version. A hosted classroom can be introduced behind the same hand-in contract on both clients. Do not port the entire desktop UI to establish this boundary.

## Proposed client and server contract

Keep the pilot in one service with a relational database and private artifact storage. Store immutable versions of handed-in work and record changes as ordered decisions. Keep code evaluation outside the request process.

| Owner | Minimal record or operation | Invariant |
| --- | --- | --- |
| Client | `Draft(lessonKey, moduleVersion, contentDigest, body, savedAt)` and `Outbox(attemptId, assignmentId, revision, digest, payload)` | Generate an attempt ID once per intended hand-in. Persist pending work before transfer. Only send fields displayed in the hand-in preview. |
| School directory | `Enrollment(schoolId, sectionId, subjectId, role, active)` | Derive the actor from the school session on each request. Match school and section membership for assignments, files, feedback and exports. |
| Instructor | `Assignment(id, sectionId, lessonKey, contentDigest, revision, criterion, opensAt, dueAt, attemptLimit, rubricVersion)` | Pin the version. Resolve overrides on the server. Return only the current learner’s effective settings. |
| Submission service | `PUT /assignments/{id}/attempts/{attemptId}` returns `Receipt(attemptId, digest, receivedAt, sequence)` | Recompute the digest. Same actor, assignment, ID and bytes return the original receipt. Changed bytes for an existing ID produce a conflict. Preserve the draft. |
| Review service | `Decision(attemptId, sequence, reviewerId, rubricVersion, scores, nextStep, releasedAt)` | Check reviewer scope and expected prior sequence. Return one concrete next step. A revision links to the prior attempt and gets a fresh ID. |
| Assessment worker, later | `Evaluation(attemptId, taskVersion, evaluatorVersion, result, evidenceDigest)` | Use fresh equivalent tasks and isolated, resource-limited workers. Worker failures produce a retryable pending state with no penalty. |
| Issuer, later | `Award(id, subjectRef, criteriaVersion, decisionIds, issuedAt, status)` | Only eligible reviewed evidence can trigger issuance. Sign on the service. A verifier checks issuer, signature and current status. |

### P0 · Before any school data

- Offer personal practice by default. Make school entry explicit. A school session should exclude plugin activity, music identifiers, personal notes, private drafts, XP and streaks from submissions and reports.
- Prototype the whole loop with fictional users in two sections. Test a shared computer, logout and restart. A second learner must not see the first learner's work, names, recent searches or notifications. Until protected profiles exist, limit desktop pilots to individual OS accounts.
- Define who authorizes participation, who can view records, how long each record is kept and how a school requests correction, export or deletion. Validate applicable obligations with the pilot school before enrolling minors. Do not collect birth dates to choose easier explanations.
- Use plain status text with keyboard and screen-reader announcements. “Saved here”, “Waiting to send”, “Received by teacher” and “Feedback ready” mean different things. Only a server receipt permits the received state.

### P1 · Before graded classroom use

- Disconnect during upload, restart, resend twice and exercise a deadline crossing. Expect one receipt. Preserve work and offer teacher review of lateness. Never silently mark a local save as submitted.
- Change the module while a draft is open. Show the assigned version and offer a new copy. Never regrade an old response against new criteria without a recorded decision.
- Confirm teacher views distinguish missing, pending, returned and revised. Show the relevant criterion and an accessible retry action. Test feedback release, correction history and an appeal with a second reviewer.
- Verify that one class cannot read another class's submissions. A student cannot publish marks. An inactive enrollment cannot retrieve files. No feedback text or student answers appear in operational logs.

### P2 · Before verified credentials

Test fresh tasks, accommodations, human review and appeals separately from the practice loop. Public answers and local passes should yield zero verified awards in test fixtures. Test signing, correction, revocation and unavailable verification. Display “Unable to verify” when the issuer is unreachable. State precisely whether the award attests to reviewed work, demonstrated skill or independently established identity. Automated checking alone cannot prove authorship.

**Decisions for the pilot partner** — Choose the first grade range, shared-device policy, deadline exceptions, evidence retention and required LMS. Test comprehension and hand-in recovery with representative learners before expanding. No subscription, identity check or curriculum rewrite is needed to run the fictional pilot.
