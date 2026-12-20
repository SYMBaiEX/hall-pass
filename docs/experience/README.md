# A first question worth answering

The [Mac walkthrough](MAC-STUDIO.md) shows how an opening question develops into a worked example, independent practice and a reusable course draft.

Hall Pass is a free, open-source place to try a subject and keep learning on your own device. Start with something you can work out. Show why it worked. Keep a place to return to. A teenager exploring a field and an adult changing careers share that need. Teachers and families need a safe way to evaluate it. Experienced learners need direct access to the editor, notebooks, search and review.

## Try a question, then change one thing

Visit [Learning paths](https://hallpasslabs.com/paths) to try [Math](https://hallpasslabs.com/paths#try-math), [AI](https://hallpasslabs.com/paths#try-ai), [Coding](https://hallpasslabs.com/paths#try-coding) or [Logic](https://hallpasslabs.com/paths#try-logic). The illustrations respond to your choices. Use **Compare paths** to change subjects and come back. **Copy question link** shares just the starting question for that subject. Answers stay on the current page and disappear on reload.

To try this with a group, open [the teacher activity](https://hallpasslabs.com/teachers). Ask everyone to make a prediction before switching on the pump. Try changing the order of the refill and the pump. Ask what changed in the calculation.

Follow the subject into its course list. Choose **Study free on desktop** for the download and the name of the first course, or **View in Hall Pass Cloud** to open the same path with a Cloud account.

Open [the public drawing lesson](https://hallpasslabs.com/sample-lesson) without an account. Keep 24 circles and change the turn to 15 degrees. The gap closes. Try 45 circles and work out the new angle, then return to the first flower or find the Python course.

In the app, open **Explore** to try the same four subjects. None of these experiments records practice.

In a single-choice lesson, select an answer to get feedback. Change your choice to try again. Only submit when ready to record practice. A restored draft waits for your input. The first four featured lessons offer an extra question after a correct submission. It earns no additional credit. Home shows the next lesson alongside a reminder of what you practiced.

[See the screen review](DESIGN-REVIEW.md#cd-14--a-picture-that-responds-to-the-answer) or [run the focused checks](../VERIFICATION.md#a-short-development-pass). The screenshots show what the software does. Observe new learners separately to learn whether they can find and explain each step.

## What to prioritize

| Decision | Test it against a real learner |
| --- | --- |
| 1 · Promise | Someone who has never taken a programming class can try several subjects, then follow one as far as they want. |
| 2 · Difference | A working example leads straight into a lesson the learner can install, keep offline, revise and extend. They can leave the platform with their work. |
| 3 · Audience | Design first for self-directed beginners, from secondary school students to adults changing careers. Teachers, families and experienced practitioners need ways to evaluate, extend and share that same experience. |
| 4 · First ten seconds | A newcomer can point to the question and what they can change. On desktop they can try it before selecting a level, installing a path or signing in. |
| 5 · First five minutes | Try a prediction, see what happened, explain a correction and find the related lesson. These time targets still need human observation. |
| 6 · Tomorrow | Name a question worth coming back to. Home opens the unfinished lesson in one action. Practice brings a difficult idea back later. |
| 7 · Exploration | Show four questions with a way to compare and return. Keep each experiment intact while switching. Make all nine paths reachable beyond the examples. |
| 8 · Depth | A beginner can use the example and retry advice. A practitioner can go straight to search, editing, notes or review with the keyboard. |
| 9 · Relevance | Follow an interest in weather into a prediction project and data analysis, or use drawing to try programming. Never infer aptitude, age or occupation from a click. |
| 10 · Funding | Keep local practice, feedback, authoring and export free. Charge for operating services. Use [measured workload and support costs](RESEARCH.md) to decide what a managed pilot would need. |
| 11 · Emphasize | Keep the current question, draft state, specific feedback and next lesson in view. Show what changed and why. |
| 12 · Simplify | Keep advanced package management inside Explore, detailed rewards under Achievements and school setup outside the everyday study flow. Make sound optional and respect reduced motion. |
| 13 · Avoid | Skip mandatory placement tests, countdowns, public rankings, lost-streak warnings and rewards for clicking. Never turn a self-reported attempt into evidence of independently verified mastery. |

## Baseline on 7b7418a

Mac 0.1.30, matching Marketplace d2130d1, nine paths and 927 lessons from local site assembly. The learner audit at 2f0b86f and the production checklist predate selective installation. Fresh profiles open Marketplace. The local fixture uses a linked checkout, so it does not measure network installation or first download. Native screenshots come from the app's isolated visual builds. Browser fixtures use generated pages, synthetic identities and blocked external requests. No participant studies.

| Impact and learner | Observation and cause | Decision, dependency and measure |
| --- | --- | --- |
| High · newcomer | [First launch](evidence/before-start.png) gives equal weight to advanced agent engineering and a beginner path requiring JavaScript and SQL. Alphabetical listings and package controls answer an install question first. | Let learners answer a question before installing. Share examples and path IDs across the two app hosts and standard reader. Measure actions to first feedback and whether a trial creates records. |
| High · career changer | AI requires no prior study to begin but Python matters later. Difficulty labels and hours describe the whole path. Prerequisites sit behind Details. | Show a concrete project, adjacent skill and where to start. Retain exact course conditions. Handle partial catalogs without suggesting unavailable installs. |
| High · returning learner | [Home](evidence/before-home.png) already has a good one-click resume. Five metrics repeat in the footer. A zero streak, league, stars, locked nodes and empty progress bars compete with the lesson. | Preserve the launch action and the course map. Keep the dashboard controls, show counts for untouched chapters and make the goal of daily stars explicit. Honor saved display choices. |
| High · first mistake | [Practice](evidence/before-retry.png) reports transaction state before explaining recovery. The reader and grader already provide hints, comparisons and feedback. | Lead with the next useful action and explain what counted. Reuse the shared result panel and keep screen reader status, report and retry together. |
| High · interrupted work | Accepted drafts can precede their own history page. A stalled catalog or identity request can occupy the account writer lock. | Record the accepted local head transactionally and bound browser requests through body parsing. Verify lost replies, restart and edits before the next page. |
| High · teacher | In the rehearsal, a teacher can assign a task before seeing the exact materials or a clear shared-device boundary. | Preview before creating. Rehearse assignment, revision, return and recovery using fictional work. Keep school authorization separate. |
| Medium · public visitor | [Public home](evidence/before-public.png) has distinctive characters and a working flower exercise. The prominent study link routes to sign-in ahead of the no-account sample. | Put the sample first. Distinguish the free app from paid hosted access before sign-in. Check narrow screens and keyboard access. |
| Medium · regular learner | Paths, Courses, Study plan and Practice are separate indexes. Notes, writing, bookmarks and Guide already exist. Music, achievements, account and theme controls can compete for space. | Keep power-user entry points, use task names and preserve keyboard ordering. Defer deeper consolidation until navigation tasks have been observed. |

Use [host ownership](../APP-PARITY.md) for the implementation map and [release gates](../PRODUCTION-READINESS.md) for operational prerequisites. The open settings and delayed-credit work in #138 is separate. Keep the existing marketplace revision, licenses, exercise schema, profile files, billing configuration and deployment boundaries.

## Which experience to build

[Competitive evidence and funding options](RESEARCH.md) cover direct walkthroughs, published references and proposed experiments. The interactive music grid showed the value of hearing or seeing the result of a change. Scratch made a project a starting point. Boot.dev made the path tangible, but choosing a technical identity first would narrow this audience. The [educator evaluation](../../classroom/EVALUATION.md) adds the case for worked examples, revision, keyboard access and teacher preview. [Service boundaries](SYSTEMS.md) trace what survives a lost reply and which data needs its own backup.

We compared independently rendered sequences from arrival through home, discovery, reading, exercise, completion and progress. These are design judgments from agent walkthroughs. The three proposals were sketches of behavior, with no claim about measured performance or learning outcomes.

| Criterion | [Field Guide](evidence/concept-field.png) | [Workshop](evidence/concept-workshop.png) | [Observatory](evidence/concept-sky.png) |
| --- | --- | --- | --- |
| Intuitiveness | Familiar question but an extra Try step | Turn on the pump immediately | Two answers from launch |
| Hierarchy | One main action per spread | Pump and reset compete slightly | Highlighting one answer suggests a guess |
| Educational identity | Worked example continues into a new problem | Physical apparatus explains rates | Orbit is unrelated to the weather model |
| Emotional quality | Illustrated pages leave room to pause | Neutral workbench suits a long exercise | Dark sky is calm but repetitive |
| Engagement | Tank connects explanation and result | Visible water level responds immediately | Choice changes text only |
| Discovery | Switch subjects from concrete questions | Three prompts stay close to the apparatus | Two fields with little context |
| Accessibility | Text mirrors quantities | Needs an equivalent to manipulating a control | Concise labels but contextual picture adds little |
| Consistency | Same question across light and dark pages | Repeatable controls, one medium | Predictable layout, weak distinction between states |
| Efficiency | One return action, redundant first step | Several pumps teach equal groups | Fastest path to a guess |
| Trust | Shows units, method and next task | Notebook preserves intermediate reasoning | Praise appears before much evidence |
| Originality | Distinct subject illustrations and book typography | Strong instrument but hard to transfer to writing | Recognizable orbital motif already used elsewhere |
| Engineering | Four reusable drawings and a small state model | Bespoke simulation for every subject would be costly | Cheap static frame with little instructional value |

**Use the Field Guide interaction.** The prototypes above explored several visual directions. Keep the existing Hall Pass themes, type and controls. Green surfaces with mint controls belong to Evergreen. Start directly on the question, make the tank operable and let people answer without pressing the pump. Give both guesses equal visual weight. Reserve Wisp and the orbital scene for the welcome, companion and progress dial. Use subject artwork when it explains the lesson. See the [shared design system](../DESIGN.md). Keep advanced editing, authoring and keyboard access intact. Avoid a compulsory quiz, inferred career profiles, a new points economy, a second course engine or a paid hint wall.

## Evidence from the running product

| Task | Earlier | Current and reason |
| --- | --- | --- |
| Try something | [Library](evidence/before-start.png) | [Question](evidence/after-start.png) → [retry](evidence/sample-retry.png) → [explanation and path](evidence/sample-success.png). The example works without installing. |
| Return | [Original](evidence/before-home.png) · [first iteration](evidence/earlier-home.png) | [Current](evidence/after-home.png). Keep the progress dial, lesson shortcuts and rewards on the dashboard. Use counts for untouched chapters and show task diagrams inside the activity. Respect saved display choices. |
| Recover and finish | [Submission](evidence/before-retry.png) | [Edit and hint](evidence/after-retry.png) · [standard reader](evidence/reader-retry.png) · [milestone](evidence/milestone.png). Distinguish checked, recorded and unsaved. Keep daily stars separate from lessons remaining. |
| Explore AI on a phone | [Catalog](evidence/before-web-narrow.png) | [Weather prediction](evidence/narrow-right.png) → [lesson](evidence/narrow-open.png). After critique, wrap the title, keep the choice stable on success and require Start over to reset it. |
| Evaluate as a guest | [Home](evidence/before-public.png) · [lesson](evidence/before-flower.png) | [Free lesson first](evidence/after-public.png) · [desktop](evidence/after-flower.png) · [phone](evidence/phone-flower.png). Keep sign-in separate. |
| Prepare a class | [Teacher](evidence/before-class-select.png) · [learner](evidence/before-class-learner.png) | [Preview](evidence/after-class-select.png) · [write](evidence/after-class-learner.png). Bring Create and the first response into the tested viewport. |

### A clear place to stop

After the tank exercise, the [saved result](evidence/submitted.png) shows the arithmetic, the submitted answer and what the learner earned. The learner can recognize the mistake they corrected and see that the next lesson is *Units Are Part of the Number*. [Home](evidence/home/browser-return.png) shows that today's practice is complete and keeps the new lesson one action away. [Hiding rewards](evidence/home/browser-rewards-off.png) leaves the lesson and return action intact. Practice remains available for review.

Use these two views as the end of a study session. A learner can stop after understanding an answer. Avoid an extra exit prompt, an inferred session timer or a demand to reach the daily star limit. In a classroom trial, ask learners to name the idea they practiced, where their work was saved and what they would try after a break. If they need the teacher to reconstruct the session, test an optional recap of the problems they worked on.

## Integration order

1. [#139](https://github.com/SYMBaiEX/hall-pass/pull/139) merged. Bound browser requests and preserve the parent of an acknowledged Mac draft before advancing the history cursor. No migration. Keep the current gateway with draft receipts.
2. [#140](https://github.com/SYMBaiEX/hall-pass/pull/140) merged. Add teacher preview, filtering, fictional sample, handoff and revision. Keep the separate local pilot.
3. [#141](https://github.com/SYMBaiEX/hall-pass/pull/141) merged. Surface the free lesson, distinguish Cloud, explain teacher rehearsal. Pricing, account policy and eligibility stay unchanged.
4. [#142](https://github.com/SYMBaiEX/hall-pass/pull/142) merged. Combine the design foundations, navigation, exploration and lesson changes. The Mac and WebGPU hosts compile the same Rust views. The checked-in browser build and its input index must change together. The standard reader packages the same [four examples](../../src/samples.json) and drawings during site assembly. No sample writes to a profile. Install and open use each host’s existing library. Keep internal route names for history and old links. Roll back code and generated assets together, preserving profiles and queues.
5. [#143](https://github.com/SYMBaiEX/hall-pass/pull/143) merged. Restore the graphite public header, controls and classroom surfaces while keeping the guest lesson and teacher entry points.
6. [#144](https://github.com/SYMBaiEX/hall-pass/pull/144) merged. Restore the built-in themes, settings and reader. Compare [Default](evidence/default-web.png) with [Evergreen](evidence/evergreen-web.png) on the same browser activity. Applying the current theme’s own accent must leave the next theme free to use its own color. Saved custom overrides remain in effect until the learner resets the accent. The [compact Mac layout](evidence/compact-start.png) places the diagram beside the subject tabs so the answers remain visible.
7. [#145](https://github.com/SYMBaiEX/hall-pass/pull/145) merged. Give the teacher and learner the same [readable lesson brief](../../classroom/EVALUATION.md#rehearsal-evidence). Preserve the pinned task and code indentation, distinguish the teacher’s request and remove the sample’s conflicting desktop submission directions.
8. [#146](https://github.com/SYMBaiEX/hall-pass/pull/146) merged. Resume the right path in the standard reader. [Before](evidence/resume-before.png), a learner returning from AI saw a General Education start button. [After](evidence/resume-next.png), the action opens the next available AI lesson. These phone-width Chrome captures use the same synthetic two-path profile. Keep explicit path links, previews, active search and keyboard focus intact when progress arrives late.
9. [#147](https://github.com/SYMBaiEX/hall-pass/pull/147) merged. Keep conflicting edits and handle retried uploads after another device gets ahead. [Recovery details](SYSTEMS.md) include cleanup scope and the limits of local fixtures.
10. [#148](https://github.com/SYMBaiEX/hall-pass/pull/148) merged. Let learners [compare four examples](evidence/compare-browser.png), then [open an installed lesson](evidence/compare-installed.png) without losing their place. Keep answers in this session and out of recorded progress. Match short subjects such as AI as whole words and put the named subject first.
11. On the [old syllabus](evidence/locked-before.png), a locked row did nothing. The [revised row](evidence/locked-expanded.png) names the prerequisite and waits for the learner to open it. At 1030 × 640, a failed code submission previously [hid retry controls](evidence/retry-before.png). [Results now shows both actions](evidence/retry-results.png) and Edit returns to the same buffer. The comparisons use synthetic GPUI browser profiles and Mac windows. The sync warning comes from the offline browser fixture.
12. [#149](https://github.com/SYMBaiEX/hall-pass/pull/149) merged independently. Use the key format expected by the pinned local database on first launch. A second boot kept the existing keys. Production credentials are unchanged.
13. [#150](https://github.com/SYMBaiEX/hall-pass/pull/150) merged. The standard reader now uses the same short subject rules as the shared app. Searching for AI at 320 px used to put [General Education first](evidence/reader-search-before.png). Now the learner can [try a prediction](evidence/reader-search.png), [compare subjects and open an installed lesson](evidence/reader-compare.png). Short language names with punctuation such as C# still match. The guest directory combines the subject and course title, so “AI storm” finds Build a Storm Alert without requesting lesson text. The teacher page links to the corresponding Cloud exercise, explains number-only answers and offers [a second problem to project](evidence/teacher-transfer.png) without an account. Tab, Enter and Space revealed and hid the equation without leaving the page at 320, 390 and 1440 px.
14. [#151](https://github.com/SYMBaiEX/hall-pass/pull/151) merged. Recheck the account when the browser returns to the foreground during an interrupted sync. Replay queued practice only for the same account. A different account or another authorization failure leaves the work queued. Tests used local fixtures and intercepted browser requests.
15. [#152](https://github.com/SYMBaiEX/hall-pass/pull/152) merged. Keep a classroom response until a matching receipt arrives. Retrying reuses the submission ID and preserves edits on other assignments. Rejection or an expired role link pauses retries. These checks cover the local rehearsal with fictional work.
16. [#153](https://github.com/SYMBaiEX/hall-pass/pull/153) merged. Keep public navigation and the flower exercise reachable with larger text and keyboard focus. Connect [the reader accessibility checks](../../scripts/test-reader-access.cjs) to the updated controls.
17. [#154](https://github.com/SYMBaiEX/hall-pass/pull/154) merged. Keep lesson identity, course orientation and saved milestones visible in the standard reader. Render lesson formulas using the bundled MathJax asset, including offline study.
18. [#155](https://github.com/SYMBaiEX/hall-pass/pull/155) merged. Isolate native smoke executables by worktree and profile. Add browser Dashboard theme regression checks. The local test tools guard against starting an executable from another checkout.
19. [#156](https://github.com/SYMBaiEX/hall-pass/pull/156) merged. Keep learning actions and keyboard focus visible in compact windows, including Home, comparison, practice and the navigation drawer.
20. [#157](https://github.com/SYMBaiEX/hall-pass/pull/157) merged. Run the shared learning workspace natively on iPhone and iPad. The documented simulator journeys exercise Guide, intentional keyboard use, retry and relaunch, path comparison, themes and saved progress. See [iOS UI regression tests](../../ios/UITests/README.md) and [the design review](DESIGN-REVIEW.md). Physical device use and managed classroom operation require separate evaluation.
21. [#158](https://github.com/SYMBaiEX/hall-pass/pull/158) merged. Retire draft recovery controls and listeners with their Cloud client on account handoff. Exercise the lifecycle with local browser fixtures.
22. [#159](https://github.com/SYMBaiEX/hall-pass/pull/159) merged. Preserve export feedback when local writes fail and slow automatic retries. Keep pending work available for explicit recovery.
23. [#160](https://github.com/SYMBaiEX/hall-pass/pull/160) merged. Keep the reader stylesheet at a stable `/learn.css` URL while stamping the worker for CSS changes. Actual Chrome replaced the worker after an explicit update against a synthetic earlier stylesheet, with the GPUI revision unchanged. The installed course, 115 completions and an exact Unicode draft survived restart, offline restore, reload and lesson navigation. Browser update scheduling against a live deployment remains unverified.
24. [#161](https://github.com/SYMBaiEX/hall-pass/pull/161) merged. Add native Windows and Linux packages, pinned runtime resources and offline exercise checks. Both runners started a real GPUI window from the extracted package and exercised lesson grading.
25. [#162](https://github.com/SYMBaiEX/hall-pass/pull/162) merged. Add an unattended local cutover drill and release checks. The integrated revision passed both Mac-first and browser-first delivery against a rollback web client using disposable Chrome, SQLite and loopback SpacetimeDB. Both orders preserved draft 901, the next lesson, the six-day weekly goal, 10 XP, one star, rank 1, quests and medals through retry and repeat submission. The genuine system browser and Keychain, hosted restoration and public delivery require separate verification.
26. [#163](https://github.com/SYMBaiEX/hall-pass/pull/163) merged. Stage the signed Mac installers and update feed alongside the two portable packages, then verify the complete draft and source revision before publication. The [release guide](../MAC-RELEASE.md) explains the checks.
27. [#164](https://github.com/SYMBaiEX/hall-pass/pull/164) merged. Lead with Start or Continue on Home and show the weekly goal before rewards. Keep the current lesson title legible on a phone and the Submit disclosure visible above its keyboard. The shared browser editor now replaces the whole answer with either Command+A or Ctrl+A. See [the design reviews](DESIGN-REVIEW.md) and [the Wisp recording comparison](evidence/ios/evidence.md).
28. [#165](https://github.com/SYMBaiEX/hall-pass/pull/165) merged. Let the Windows and Linux previews install a path from the bundled catalog without an internet connection. Explicitly selected sources stay separate. Both [native package jobs](https://github.com/SYMBaiEX/hall-pass/actions/runs/50550103893) passed.
29. [#166](https://github.com/SYMBaiEX/hall-pass/pull/166) merged. Verify the release with isolated profiles and the exact marketplace snapshot. Version 0.1.31 corresponds to Mac build 34 and internal TestFlight build 2. The Mac installer and update passed Apple notarization. All eight iOS simulator UI cases passed before TestFlight distribution.
30. [#167](https://github.com/SYMBaiEX/hall-pass/pull/167) merged. Show the platform selector on the public [download page](https://hallpasslabs.com/install) and keep the selected platform after a keyboard skip and reload. All 18 production Chrome checks passed at 320 and 1366 px. Separate tests simulated four operating systems to check defaults, selection, reload and Back.
31. [#168](https://github.com/SYMBaiEX/hall-pass/pull/168) merged. Add a [read-only release check](../MAC-RELEASE.md) for the published files and previous Mac client. All 11 public verification tests and 21 publisher tests passed locally. We ran the live check against the signed 0.1.30 app and the published 0.1.31 release.
32. [#169](https://github.com/SYMBaiEX/hall-pass/pull/169) documented the newcomer journeys and desktop release evidence.
33. [#170](https://github.com/SYMBaiEX/hall-pass/pull/170) restored keyboard recovery on the active path and clarified review and playback controls.
34. [#138](https://github.com/SYMBaiEX/hall-pass/pull/138) brought browser and Mac settings closer together, preserved earlier credit and improved offline recordings.
35. [#171](https://github.com/SYMBaiEX/hall-pass/pull/171) let Home distinguish a fresh subject, a retry and a continuation. A compatible draft can reopen in its own subject.
36. [#172](https://github.com/SYMBaiEX/hall-pass/pull/172) made the illustrations respond to choices, added optional follow-up questions and separated immediate feedback from recording a single-choice attempt.

## Distribution checks

The [0.1.31 release](https://github.com/SYMBaiEX/hall-pass/releases/tag/v0.1.31) combines the signed Mac installer, update ZIP and appcast with unsigned Windows and Linux local previews. In the [tag builds](https://github.com/SYMBaiEX/hall-pass/actions/runs/50554425549), 44 Windows tests and 45 Linux tests passed, with one ignored on each platform. Both opened an extracted GPUI app, verified all nine bundled paths and tested offline installation, restart and JavaScript, TypeScript, Python and SQL grading. The Ubuntu 24.04 runner used Xvfb. Physical Windows and Linux hardware and Wayland need separate coverage.

Windows and Linux keep progress locally and require manual updates. Their [packaging script](../../scripts/install-desktop-python.py) pins Wasmtime 48.0.12 and an [archived CPython 3.12.0 WASI build](https://github.com/vmware-archive/webassembly-language-runtimes/releases/tag/python%2F3.12.0%2B20231211-040d5a6). That interpreter predates later Python fixes. Update the interpreter and rerun the course and timeout checks before recommending a managed rollout.

The release matched commit [1e6b8e8](https://github.com/SYMBaiEX/hall-pass/commit/1e6b8e875de03debf9a9f8f0a86c4f2dd00805a4). All nine versioned files and the latest DMG and appcast passed anonymous download and checksum checks. The previous signed app's Sparkle framework found the correct build 34 ZIP by querying the live feed. This verified discovery only. The installer contains the same signed app and an Applications shortcut. We checked its layout metadata and artwork, without completing a Finder drag or an in-place update.

## Acceptance record

Local, synthetic and automated except where marked as visual inspection. Counts refer to the tested fixtures with the app already open. They include explicit install and open, and exclude typing and scrolling. Screenshots show actual product states except the three concept sheets.

| Journey | Exercise and evidence | Remaining question |
| --- | --- | --- |
| A · Curious student | [First study](../../scripts/test-first-study.cjs) pumps three times, guesses 2, corrects to 3, installs and opens. One action to change the tank, three to open directly with a correct answer, seven with pumping and retry. Checking creates a draft. [Submission](evidence/submitted.png) creates one completion and Next opens the second lesson. | Can a learner find the refill and explain the reasoning unaided? |
| B · Career change | At 390 × 844 choose AI, compare logging with learning, retry, read the data analyst connection, install and open in five actions. Check a prediction example, submit and advance. Python comes later. | Test whether a beginner understands the difference between trying a field and a job qualification. |
| C · Returning learner | Mac standard smoke restarts the profile, reopens work, reviews results and checks progress. Authenticated Chrome opens the current lesson from Home in one action. Explore, choose AI, answer, install, open takes five actions from the sidebar. | Observe a real multi-day absence and a learner switching among several paths. |
| D · Teacher | Public no-account demonstration and separate fictional teacher/learner revision pass. 13 Python tests plus Chrome. The Create button bottom moved from 1229 to 736 px at 1240 × 800. Response starts at 738 instead of 1200 px at 375 × 800. | Real enrollment, shared-device policy, privacy review, rosters, managed hosting and school operations remain outside this pilot. |
| E · Offline | Isolated Mac installs, removes and restores a path offline with a local catalog. Browser offline, staged reply interruption, new edits after reopen and duplicate replay covered in [systems tests](SYSTEMS.md). | Test extended outages and physical device reconnection against a release environment. |
| F · Accessible study | Keyboard retry and focus, standard reader, [Parchment](evidence/parchment.png), [high contrast](evidence/contrast.png), seven schemes × three styles, larger type, reduced motion, restart and representative contrast tests. Mac resize covered 11 destinations at 480 × 440, 840 × 540, 1030 × 640 and 1320 × 890. | Physical screen readers, touch, zoom, full contrast coverage and classroom hardware still need evaluation. |
| G · Existing learner | The signed Mac 0.1.30 and 0.1.31 command-line clients both listed a custom two-lesson module in a temporary home. Synthetic progress, drafts, notes and preferences stayed byte-identical. The separate [upgrade test](../../scripts/test-marketplace-upgrade.sh) read a v0.1.26 installation and upgraded Field Notes from 1.0.0 to 1.0.1. | Check an in-place Sparkle update and longer-lived profiles with consent. The command-line test establishes file retention only. No live billing used. |

### Reproduce

- Mac with the pinned Marketplace and project dependencies. Run `cargo test --release --locked --offline --no-fail-fast` with local loopback available (323 passed, 18 opt-in or ignored) and `cargo clippy --release --locked --offline --all-targets --features visual-tests -- -D warnings`. Run `bash scripts/test-marketplace-upgrade.sh` with the release binary. Run `bash scripts/smoke.sh` for marketplace, standard, appearance and resize using temporary profiles. The appearance check deliberately exercises a Python diagnostic.
- Build the release web pair per [web instructions](../../web-gpui/README.md), check asset hashes and run `node scripts/test-web-bindings.mjs`. Run `npm test --prefix website` to rebuild the private archive too (94 passed on the release tag, 95 after #167, nine skipped in each run). Run `HP_BROWSER=chrome node --test --test-concurrency=1 scripts/test-{dashboard-theme,first-study,public-shell,public-accessibility,learn,reader-access,web-marketplace,cloud-client,cloud-offline,cloud-recovery,device-data,classroom}.cjs` in a shell with brace expansion and local Chrome (122 passed). Run `node scripts/test-email-flow.cjs` for registration and recovery in the browser and the Mac callback. Use [the local identity fixture](../CLOUD.md#verification) for `node scripts/test-gpui-shell.cjs`.
- In six fresh Chrome launches with the 0.1.31 local site, we timed the first sampled frame that showed both a usable Pump button and eight litres of water. A single click showed six litres in all six runs. These times include screenshot transfer and are upper bounds on when the action and response became visible. Both viewport sizes used the same Mac while simulator tests ran. We used a synthetic account, local assets, no installed paths and a blocked service worker. This measures neither public network performance nor time to comprehension.

| Viewport | Runs | Navigation to usable example | Click to visible change |
| --- | --- | --- | --- |
| 1400 × 880 | 3 | 836–884 ms | 69–82 ms |
| 390 × 844 | 3 | 340–406 ms | 45–60 ms |

### Running a longer session

In Chrome 159 we repeated the arithmetic exercise 60 times in 12 minutes 21 seconds on the 0.1.31 browser build. Each cycle went from Home to the lesson, changed the draft, checked the feedback and returned via Back. The run alternated 30 incorrect and 30 correct answers, with 20 visits to the study plan. A single final Submit earned 10 XP and one star, cleared the missed item and offered the next lesson. Every draft and response matched. Chrome recorded no uncaught page errors or failed local network requests. The fixture deliberately returned HTTP 503 for Cloud API calls to exercise local study without sync.

On a 48 GB M5 Pro Mac the median time from opening the lesson to the first painted view was 41.5 ms. From observed draft persistence to the feedback pixel check it was 60 ms. The main WebAssembly memory grew from 17 MiB to 18.06 MiB and stayed there from the fifth cycle. Renderer process memory started at 400 MiB, peaked at 415 MiB and ended at 362 MiB after 20 seconds idle. This local fixture excludes live network, Cloud and GPU measurements. Neither a short peak nor the end value establishes long-term memory behavior.

For comparison over time, six automated Mac runs used the native 0.1.31 visual test binary with warm system caches, offline data and separate profiles. Timing starts at launch and includes settling, rendering and observing the first screenshot file. Sampling a process every 50–60 ms can miss peaks. The launch numbers include different setup steps from the browser run.

| First native screen | Two runs through first capture | Peak resident process memory over the short journey |
| --- | --- | --- |
| Explore, no paths installed | 627–642 ms | 306–323 MiB including path installation |
| Home, fixture installs all paths | 921–931 ms | 202–212 MiB |
| Home, previously installed library | 868–874 ms | 209–210 MiB |

The signed Mac 0.1.31 app also opened a copy of a synthetic 0.1.30 profile offline. **Continue learning** opened the second of two lessons with the previous answer of 24. **My notes** showed the saved note and Settings retained graphite Default. The floating Wisp opened the full Guide. This exercise used the signed update contents in isolation and did not replace an installed application.

### Instructor trials

Use these [research-informed tasks](RESEARCH.md#where-a-learner-can-get-stuck) with a test profile. Let the learner choose the controls. Record where they pause and what they can explain unaided.

- **Predict a change.** Open `/sample-lesson` with 24 circles at 12°. Ask what happens to the gap at 13°. Change only the angle. Can the learner explain why the gap shrinks by 24°?
- **Apply a rule.** Compare Alex’s drafts on `/teachers`, then project **Try a different tank**. Ask for an equation before revealing the worked example. Listen for why the four-litre loss counts six times and the refill counts once.
- **Resume after a break.** On Mac, open **Arithmetic as a Model of Change**. Enter `740`, choose **Check answer** and close the app before submitting. Reopen it and ask the learner to continue. Count actions to recover the draft and ask what they would try next.

### Next decisions

Include beginners, returning learners and a teacher. Obtain appropriate approval before involving minors. Revisit secondary navigation with those observations. Evaluate larger drafts, offline storage limits, assistive technology and long-session resource use before a managed pilot. Test demand for operated services and curriculum support before expanding the paid offer.

For future course work, prioritize short reversible demonstrations with a text equivalent, a worked example, a fresh transfer task, common wrong answers and their explanations. Author examples alongside path metadata after validating the approach. Move legacy button directions out of course prose. Avoid duplicating a simulation for each lesson. Teacher-authored paths need preview, review and versioned distribution before bulk or agent-generated assignments.
