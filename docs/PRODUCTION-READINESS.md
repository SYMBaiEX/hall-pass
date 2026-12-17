# Hall Pass production readiness

17 December 2026 · Baseline audit of Mac 0.1.19 build 21 and hosted self-study · [0.1.20 release checks](../.planning/quick/20261217-mac20-auth-acceptance/SUMMARY.md) · [Tests, measurements and repeatable commands](PRODUCTION-EVIDENCE.md)

**Recommendation.** Share the signed Apple silicon app with a small group of independent learners who can use it locally. Explain how to back up work and where to get help. Hold a broad invitation to rely on cloud sync until the recovery, identity and operational checks below pass. Self-study registration is open. Plan updates are optional and have no effect on access.

The working launch assumption is self-directed practice on a personal device, without payment, school records or claims of verified mastery. These are proposed release criteria. A missing rehearsal means evidence is open. It does not mean the service has failed. Security coverage here is a review of defensive controls, data flows, release practices and regression evidence. Independent assurance, production configuration review and policy approval remain open.

[16 expansion gates](#expansion) · [25 cohort improvements](#cohort) · [6 optional capabilities](#optional) · [Client comparison](#what-exists-on-each-client)

[Session isolation and recovery results](../.planning/quick/20261217-p0/SUMMARY.md) · [0.1.21 rollout and test evidence](../.planning/quick/20261217-readiness/SUMMARY.md) · [Operator runbook](RELEASE-OPERATIONS.md)

[0.1.22 production verification](../.planning/quick/20261217-ship22/SUMMARY.md) · [Platform candidate and verification](../.planning/quick/20261217-platform/SUMMARY.md) · [Delivery controls](SECURITY-DELIVERY.md) · [Backup and restore](BACKUP.md)

## Start here

| Order | First deliverable | Why now | Lead |
| --- | --- | --- | --- |
| 1 | Confirm independent backups, the deletion journal and operator access. See [SEC-01](#sec-01), [DATA-01](#data-01) and [OPS-01](#ops-01). | A clean restore of synthetic data cannot prove recoverability of the live service. | Release and cloud |
| 2 | Rehearse offline edits on two physical devices with the packaged app. See [SYNC-03](#sync-03) and [AUTH-02](#auth-02). | Both replay orders passed with Mac data and transport code on one machine. | Client QA |
| 3 | Observe edit, retry and sign-out with VoiceOver. See [A11Y-01](#a11y-01). | Keyboard tests leave spoken feedback unverified. | Design |
| 4 | Establish paging coverage, provider retention and independent policy review. See [OPS-02](#ops-02) and [DATA-02](#data-02). | Automated monitors need an operator. | Operations |
| 5 | Close the live recovery and support checks. See [AUTH-01](#auth-01) and [HELP-01](#help-01). | Keep mailbox work separate from platform implementation. | Identity and support |

Use each ID as a ticket key. Each unchecked line names a suggested owner, the evidence or uncertainty and the result required to close it. Attach the tested build, dated evidence and reviewer before checking a box. If a feature is excluded, document the decision and verify that unsupported entry points are hidden or accurately described.

## What exists on each client

The two browser experiences share account-scoped practice storage. The standard HTML reader is a supported recovery route when the GPU workspace cannot start. Test it independently. See [web architecture](../web-gpui/README.md), [browser storage](../website/README.md), [Mac storage](ARCHITECTURE.md#local-data-and-offline-operation) and [sync scope](CLOUD.md#study-on-more-than-one-device).

| Learner task | Mac | Web GPUI / standard HTML | Product decision or acceptance gap |
| --- | --- | --- | --- |
| Start without an account | Bundled library and runtimes | Public sample only before hosted sign-in. Optional trusted-device download after sign-in. | Intentional. Explain it before download and sign-in. |
| Choose a path and resume | Library, plan, courses, practice search | Dashboard, plan, paths and reader. Progress informs access. | Test the same next eligible lesson. Exact open tab, position and history are device state. |
| Edit, run and submit | Native editor, bundled tools and Rust grader | Wasm workspace and standard reader with browser execution. 20 kinds exercised in the workspace. | Compare wrong, partial and interrupted submissions across all three surfaces. |
| Return to a draft | SQLite for signed-in snapshots, local file for unsigned work | Account-scoped localStorage plus IndexedDB queue | Compatible official lesson IDs and revisions sync. Both clients retain conflicting drafts for review. Independent device acceptance remains open. |
| Study offline | Available from first launch | Requires prepared cache. Account and lab pages have different availability. | Show readiness, device ownership, available paths, removal and recovery. |
| Track progress | XP, day stars, streak, reviews, ranks, quests, medals | Shared rules and views plus classic calculations | Derived from accepted evidence. A failed attempt, custom content or local history can differ. Compare across day and week boundaries. |
| Customize | Themes, reading size, study goal, motion and guide settings | Browser settings, account profile and guide controls | Sync protocol carries goal and large text. Names, photos, guide selection, chat and other settings need explicit scope. |
| Ask a companion | Local guidance and optional Codex chat, local conversations | Guide and rank UI, Mac chat referral | All six share rank. Decide whether companion identity should travel independently of chat. |
| Keep notes, evidence and certificates | Notes, samples, local certificates and PDF | Browser practice, self-review and Mac certificate referral | Preserve evidence during a device move. Define read-only web record scope. No verified credential promise. |
| Extend the app | Import, marketplace, music integrations | Public authoring information, browser focus tools and desktop referrals | Intentional platform differences. Give a clear destination and availability label. |
| Manage identity and deletion | Browser handoff, local merge or separate partition, sign-out | Direct sign-in, account settings and deletion | Each provider has a different profile. Make consequences clear on both devices. |
| Teach, grade remotely or charge | Local pilots and optional lab link | Classroom demonstrations, separately configured lab and pricing interest forms | Separate launch decisions. Keep real school data, assessed credit and billing out of the self-study offer. |

## Architecture and data boundaries

1. **Device first.** [Mac saves](../src/ui/mod.rs) use an atomic local file plus a SQLite mirror for local study. The signed-in [store](../src/cloud/store.rs) commits snapshot and operations together. The [web client](../website/cloud.js) extracts a sync subset from localStorage and queues it in IndexedDB. [Cache Storage](../website/offline-worker.js) holds opt-in materials. A cloud restore alone cannot recreate every local record.
2. **Identity and authority.** [Portal routes](../website/api/portal.js) use the session to select an actor. [Provider logic](../website/server/providers.js) gives each method a distinct namespace. Mac uses a browser handoff with a one-use code and Keychain storage. The [database adapter](../website/server/db.js) calls private [SpacetimeDB procedures and reducers](../services/spacetime/src/lib.rs). Keep the publisher separate from the portal. Preserve local study if the portal is unavailable.
3. **Ordering and cost.** [Gateway sync](../website/server/sync.js) validates IDs, revisions and prerequisites and compacts one versioned record per actor. A request permits 32 operations, 256 KiB total and 96 KiB per value. A page stops at 32 changes or 192 KiB. Even an empty poll reads the actor record. The current compare-and-swap loop can retry up to 64 times. Measure record size, retries and latency together before changing storage.
4. **Learning and trust.** [Shared rules](../src/rewards.json) define the journey. A practice pass is self-reported, portfolio work includes learner self-review and server assessments are separate. The [academic storage decision](STORAGE.md) concerns a local pilot. Keep its records and credentials separate from the hosted self-study contract.

<a id="expansion"></a>

## P0 · Before expanding hosted self-study

### Access, privacy and security

- [x] <a id="access-01"></a>**ACCESS-01 · Product + identity.** [Open registration shipped](../.planning/quick/20261217-auth-followthrough/SUMMARY.md). Web and Mac share Google, GitHub and verified email entry. The homepage and pricing page lead to registration or the dashboard. Optional plan updates never grant access or change a learner’s progress.
- [ ] <a id="auth-01"></a>**AUTH-01 · Identity.** [Build 23](../.planning/quick/20261217-mac20-auth-acceptance/SUMMARY.md) verified production signup, email delivery, API reset, revocation and offline recovery. [Follow-up](../.planning/quick/20261217-auth-followthrough/SUMMARY.md) retired pre-verification upgrades and tested the deployed reset form on isolated SpacetimeDB. A successful final button submission with a live inbox remains unverified.
- [ ] <a id="auth-02"></a>**AUTH-02 · Identity + UX.** [Hosted switching](../.planning/quick/20261217-auth-followthrough/SUMMARY.md) passed for Google and GitHub. [Local interruption and retry](../.planning/quick/20261217-p0/NATIVE.md) passed from browser to Keychain and SQLite. Confirm real consent cancellation, packaged Mac timeout and retry, and the queued profile merge choice.
- [ ] <a id="sec-01"></a>**SEC-01 · Security + release.** [Scoped SpacetimeDB access shipped](../.planning/quick/20261217-p0/SUMMARY.md). Hosted rotation and denial checks passed in isolation. [Release checks](../.planning/quick/20261217-platform/SECURITY.md) now validate service destinations, the protected study bundle and Mac distribution. Confirm responsible operators for signing, OAuth, portal and publisher access and finish the [control review](CLOUD-PRIVACY.md#safe-rollout-checklist).
- [ ] <a id="data-01"></a>**DATA-01 · Privacy + backend.** [Hosted removal, repeated registration, grant revocation, idle expiry and plan preference cleanup](../.planning/quick/20261217-p0/DATA.md) passed on temporary databases. The [recovery drill](../.planning/quick/20261217-platform/BACKUP.md) excluded erased records using later deletion generations. Confirm actual provider logging, mail retention and backup purge settings.
- [ ] <a id="data-02"></a>**DATA-02 · Product + privacy.** [Guide context and usage guidelines](../.planning/quick/20261217-p0/WEB.md) now cover independent practice, on-device controls, synced copies and the limits of credit. Independent audience, provider and terms review remains open.
- [ ] <a id="help-01"></a>**HELP-01 · Support.** [Keyboard routing](../.planning/quick/20261217-p0/WEB.md) passed. A fictional request appeared in Sent. Inbound delivery, triage, response, closure and coverage remain unconfirmed.

### Sync and recoverability

- [x] <a id="sync-01"></a>**SYNC-01 · Web storage.** [Atomic settlement](../.planning/quick/20261217-readiness/WEB.md) and a durable projection journal protect pending operations and cursors. Eight Chrome interruption checks passed alongside the client suite.
- [x] <a id="sync-02"></a>**SYNC-02 · Both clients.** [Mac](../.planning/quick/20261217-readiness/MAC.md) and [web](../.planning/quick/20261217-readiness/WEB.md) retain competing drafts, show both copies and support explicit resolution with checked parents. Local tests cover restarts, paging, races and retention. Physical device acceptance is tracked under SYNC-03.
- [ ] <a id="sync-03"></a>**SYNC-03 · Client QA.** [Mac-first and Chrome-first replay](../.planning/quick/20261217-p0/NATIVE.md) passed with a queued draft, conflicting edits, incorrect and correct submissions, goal, next lesson, XP, stars, quests, medals, restart, empty queues and fresh restore. [The new replay tests](../.planning/quick/20261217-platform/SYNC.md) also cover server-directed pauses, interrupted requests and stale batches. Repeat on two physical devices with the packaged UI and verify visible celebrations occur once.
- [x] <a id="sync-04"></a>**SYNC-04 · Client storage.** Both clients expose scoped recovery and removal. Pending work blocks Mac erasure. Chrome export, cancel, deletion, profile isolation and download eviction passed. See the [evidence](../.planning/quick/20261217-readiness/SUMMARY.md).
- [ ] <a id="ops-01"></a>**OPS-01 · Database operations.** [Two-database Maincloud recovery](../.planning/quick/20261217-p0/DATA.md) preserved acknowledged changes and replayed pending work without resurrecting the deleted learner. An [encrypted checkpoint, receipt check and atomic restore](BACKUP.md) passed locally. The production module exposes the snapshot and restore operations. A monitor can check all three stores for missing, stale or mismatched artifacts without the key. Confirm provider backups, production journal independence, retention and actual recovery objectives.

### Operating the release

- [x] <a id="build-01"></a>**BUILD-01 · Release engineering.** [Mac release checks](../scripts/check-release.sh) rebuild Wasm, compare shipped assets and catalog, run strict Clippy, release tests, browser workflows and database contracts. [CI](../.github/workflows/checks.yml) also runs browser recovery. See [local gate evidence](../.planning/quick/20261217-readiness/SUMMARY.md).
- [ ] <a id="ops-02"></a>**OPS-02 · Reliability.** [Production monitoring](RELEASE-OPERATIONS.md#service-interruption) detected repeated invalid sync requests. Live requests recovered and a macOS drill exercised alert and recovery. [Local incident checks](OPERATION-CHECKS.md) cover throttling, retries, rejected writes, acknowledgement and escalation. Confirm unattended delivery and an operator response outside the release Mac.
- [x] <a id="ops-03"></a>**OPS-03 · Release + backend.** [Rollback and recovery](../.planning/quick/20261217-p0/NATIVE.md) passed on the current module and gateway with two separately rebuilt clients, a queued native edit, offline tab, write pause, explicit resolution, clean restores and both reconnect orders. Retain the session-aware gateway during client rollback.
- [ ] <a id="a11y-01"></a>**A11Y-01 · Design + QA.** [Keyboard, accessibility tree and focus checks](../.planning/quick/20261217-p0/WEB.md) passed through edit, retry, submission, failed sign-out, recovery and WebGPU handoff to the standard reader. Verify spoken states and navigation with VoiceOver in both packaged Mac and web UIs.

<a id="cohort"></a>

## P1 · Before growing beyond the first cohort

### Product, design and accessibility

- [ ] <a id="ux-01"></a>**UX-01 · Product research.** The [first-hour guide](../curriculum/STUDY.md) describes a plan. Observe independent beginners choosing a path, finding the first task, failing once, getting a hint, earning credit and returning the next day. Record time, confusion and help required per step. Prioritize any recurring abandonment point and repeat the task after the fix.
- [ ] <a id="ux-02"></a>**UX-02 · Design systems.** Reuse [desktop primitives](DESIGN.md) and the [GPUI shell](../web-gpui/src/shell.rs). Define common wording and interactive states for Save, Run, Submit, Retry, local-only, pending, rejected, conflict and expired sign-in. Test one forced instance of each on all clients. Every unsuccessful state should explain whether work is safe and give one actionable next step.
- [ ] <a id="ux-03"></a>**UX-03 · Layout.** The [visual review](PRODUCTION-EVIDENCE.md#remaining-work-worth-measuring) found guide and status overlays close to content. Reserve space or reposition them around focused controls. Test 320 and 390 px widths, a compact Mac window, 200% zoom, large text, long names and an open software keyboard. Last lines, submit buttons and errors must remain reachable.
- [ ] <a id="a11y-02"></a>**A11Y-02 · Design.** Review contrast in the default monochrome theme and every supported alternative, especially inactive lesson nodes, metadata, progress marks, code syntax and focus rings. Check that motion reduction covers the companion, ambient effects and celebrations. Test task speech off, unavailable and interrupted. Record screen captures and measured contrast for each fixed state.
- [ ] <a id="ux-04"></a>**UX-04 · Web.** [Workspace startup](../website/workspace.js) checks GPU availability and has a 30-second fallback. Preserve a deep-linked lesson and draft when initialization fails, the catalog expires or the user chooses the standard reader. Verify Back, reload, sign-in return and manual retry. Explain whether the failure was graphics, connectivity or authentication.
- [ ] <a id="ux-05"></a>**UX-05 · Onboarding.** Take a person from the [sample](../website/pages/sample-lesson.html) into the equivalent practice task. Explain why public work does not grant credit, what needs sign-in and what stays local. Verify accessible navigation back to the matched lesson from the Mac install and web sign-up journeys.

### Feature parity and learning outcomes

- [ ] <a id="parity-01"></a>**PARITY-01 · Learning engine.** Create one dated fixture replayed by [native progress](../src/progress.rs), [Wasm workspace](../website/workspace.js) and [HTML dashboard](../website/dashboard.js). Cover first pass, duplicate, retry, later review, Recall, three-star cap, Monday rollover, timezone travel, long absence, revision change and restored credit. Compare XP, streak, all eight ranks, three quests and 45 medals. Only local crossings should celebrate.
- [ ] <a id="parity-02"></a>**PARITY-02 · Learning QA.** Supplement the [919 successful reference solutions](../scripts/test-workspace-exercises.cjs) with independently written wrong, incomplete, equivalent and boundary cases per kind. Include numeric units, ordering, invalid code, timeout, cancelled work, non-ASCII input and unchecked rubrics. Compare outcomes, feedback, focus, XP and unlock state across both readers and Mac.
- [ ] <a id="parity-03"></a>**PARITY-03 · Product.** Decide the cross-device contract for selected guide, nickname, plan location, bookmarks, notes and reduced motion. Keep chat history, private text and device preferences local by default unless explicitly approved. Label the boundary in Settings and test it after a fresh sign-in. Never conflate the public website guide with account data.
- [ ] <a id="learn-01"></a>**LEARN-01 · Curriculum.** The [inventory](../scripts/inventory.py) preserves credit keys. Test a real upgrade with changed exercises, retired lessons, renamed paths and pre-existing notes. Preserve earned records, explain when a new attempt is needed and keep obsolete drafts recoverable. Verify prerequisite and next-lesson consistency at every course boundary.
- [ ] <a id="learn-02"></a>**LEARN-02 · Curriculum + design.** Review a stratified sample of worked examples, hints and retries across all eight catalogs. Revisit the [historical beginner audit](LEARNER-AUDIT.md) against current builds. Confirm a wrong answer explains the next action without giving the solution, diagrams have equivalent text, and practice returns to the intended lesson. Avoid re-opening already fixed reset and draft behavior without a current reproduction.
- [ ] <a id="learn-03"></a>**LEARN-03 · Records.** The [portfolio checker](PORTFOLIO.md) evaluates structure and learner review. Verify that certificates, PDFs, screenshots, exported work and the website identify practice or self-review accurately. Separate any future server assessment from self-reported completion. Make scoring criteria visible before submission.

### Architecture, availability and performance

- [ ] <a id="arch-01"></a>**ARCH-01 · Platform.** Maintain shared contract fixtures for [native bridge](../src/cloud/bridge.rs), [browser diff](../website/cloud.js) and [gateway validation](../website/server/sync.js). Version the actor record and catalog together. Run older Mac and cached browser clients against the new gateway and the reverse. Check unknown fields, pagination, stale revisions and rollback with edits.
- [ ] <a id="arch-02"></a>**ARCH-02 · Client engineering.** Keep the [single GPUI workspace](../web-gpui/README.md) and standard reader on one contract for storage keys, calendar logic and reward definitions. Consolidate duplicated transformations only after comparison tests exist. Require one feature change to pass the same fixtures on all three surfaces.
- [ ] <a id="perf-01"></a>**PERF-01 · Backend.** Use the [record-size baseline](PRODUCTION-EVIDENCE.md#remaining-work-worth-measuring) to design a staging workload with new, active and draft-heavy accounts, reconnect bursts and multiple writers per account. Record p50, p95 and p99 latency, bytes per poll, retries, storage growth and cost per active learner. Set cohort and cost limits before ramping. If reads dominate, benchmark a cursor-only read before splitting records.
- [ ] <a id="perf-02"></a>**PERF-02 · Web.** Measure navigation to first usable lesson on a cold and warm cache, throttled network and low-memory phone. Break out the 14.9 MB raw Wasm, loader, catalog, editor and first language startup. Set budgets on the slowest supported device. Compare standard HTML with GPUI. Keep language runtimes and marketing films off the critical path unless needed.
- [ ] <a id="perf-03"></a>**PERF-03 · Mac + web.** Trace typing, running, long chat, dashboard scrolling, guide animation and background idle with a full profile. Record dropped frames, input latency, memory growth and energy use with motion on and reduced. Verify background suspension and last-edit durability before relocating active writes or changing debounce times.
- [ ] <a id="offline-01"></a>**OFFLINE-01 · Web.** [Offline code](../website/offline-worker.js) separates shared assets from actor pages and refreshes cached resources. Test quota denial, interrupted download, partial eviction, old caches after deploy, expiry and sign-out during download. Provide size, cancel, repair and remove controls. “Ready” must survive an offline cold start and a real exercise submission.
- [ ] <a id="ops-04"></a>**OPS-04 · Support engineering.** Offer an opt-in diagnostic summary containing build, schema, coarse last sync time, unsent count, cache readiness and reason category. Preview it before sharing. Test that names, source, chat, account identifiers and credentials are excluded. Link it to HELP-01.

### Distribution and maintenance

- [ ] <a id="mac-01"></a>**MAC-01 · Release.** The [0.1.20 release record](../.planning/quick/20261217-mac20-auth-acceptance/SUMMARY.md) proves update discovery from build 21. Rehearse an installed upgrade with an older real-format profile, custom course, pending queue and unsaved work. Verify interrupted download recovery, restart, data compatibility and manual install on supported systems without automatic updates.
- [ ] <a id="plat-01"></a>**PLAT-01 · QA.** Publish a supported matrix for Apple silicon, minimum macOS, Chrome, Safari, Firefox, mobile browsers, private storage restrictions and hardware GPU availability. Prove each advertised route through sign-in, first pass, resume and sign-out, or clearly direct the learner to a supported alternative.
- [ ] <a id="sec-02"></a>**SEC-02 · Release.** Inventory the actual shipped Rust, npm, Wasm, embedded interpreters, fonts, music integrations and update components against [notices](../THIRD_PARTY.md). Record provenance, license, versions, responsible maintainer and patch procedure. Validate the update package, notices and artifact hashes on each release.
- [ ] <a id="sec-03"></a>**SEC-03 · Marketplace.** [Registry validation](../src/registry.rs) checks origin, size and digests. Define publisher review, content rights, local-import warnings, withdrawal and last-known-good recovery. Demonstrate installing, updating and withdrawing an example package without losing local work or granting official credit.
- [ ] <a id="data-03"></a>**DATA-03 · Portability.** [Manual Mac transfer](../website/pages/sync.html) and cloud sync cover different data. Provide a versioned learner export with an inclusion list, separated from sign-in material. Verify restore into a fresh profile, collision preview and cancellation. Document recovery for corrupt local storage and distinguish a portable backup from a certificate.
- [ ] <a id="doc-01"></a>**DOC-01 · Product operations.** The [academic roadmap](roadmap.json) still uses pilot statuses for hosted sign-in and sync. Label which product each status describes. Generate public version, counts, supported features and availability from release inputs. Verify documentation, public claims, FAQ and download URLs in the release job.

<a id="optional"></a>

## P2 · Separate decisions with their own gates

These are optional expansions. Complete the relevant item before offering that capability, regardless of self-study launch status.

- [ ] <a id="school-01"></a>**SCHOOL-01 · Education + privacy.** Keep [classroom](../classroom/README.md) and [academic platform](ACADEMIC-PLATFORM.md) on fictional data until participation, permissions, shared-device handling, correction, withdrawal, retention and institutional responsibilities are reviewed. Demonstrate two isolated classes from assignment through feedback and revision.
- [ ] <a id="lab-01"></a>**LAB-01 · Infrastructure.** Keep the [remote runner](../services/runner/README.md) unavailable on production until deployment isolation, resource controls, availability, retention, costs and incident procedures have independent evidence. Rehearse an unavailable runner without losing a draft or recording a failing grade.
- [ ] <a id="credit-01"></a>**CREDIT-01 · Assessment.** Require assessment versioning, identity policy, server-owned results, review and appeals, revocation and verification after deletion decisions before offering verified awards. Demonstrate that a practice completion alone cannot issue one.
- [ ] <a id="bill-01"></a>**BILL-01 · Commercial.** [Plan requests](../website/pricing.html) collect interest. Decide entitlements and the free boundary before implementing checkout, invoices, cancellations, refunds, school eligibility or self-host support. Test plan changes without deleting or stranding existing progress.
- [ ] <a id="guide-01"></a>**GUIDE-01 · Product + privacy.** Decide whether web needs provider-backed chat, cross-device conversations or only local guidance. Before enabling remote context, provide preview, consent, cancellation, deletion, provider limits and a local fallback. Reuse the [Mac guide boundary](GUIDE-INTEGRATION.md).
- [ ] <a id="records-01"></a>**RECORDS-01 · Product.** Evaluate read-only web certificates, portfolio transfer and cross-device private notes after DATA-03. Test permissions and provenance for each record type. Keep local work private until the learner chooses to share it.

## Release decision record

For each cohort, record the build and deployment IDs, audience, enabled capabilities, open item IDs, named owners, evidence and date of the next decision. Start with a small invite group. Review support cases, first successful submissions, failed saves, unresolved drafts, startup failures and restore results before expanding. Pause expansion on confirmed lost work, unexpected cross-account visibility, incorrect credit or an unrecoverable update. Preserve local editing, communicate the affected scope and verify recovery before reopening.
