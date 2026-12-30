# Hall Pass verification

## A short development pass

Group edits to one learning journey before running the browser checks. With the pinned Marketplace, root and website dependencies, Chrome and Playwright Chromium installed, run `npm run test:learning` from the client root. It checks the tracked browser assets and assembles the site once. The checks cover drawing a pattern, trying subjects, opening the first lesson, recovering from a mistake and recording practice explicitly.

For a change confined to subject exploration and installation, use `npm run test:learning -- paths`. It assembles once and runs just the public directory and signed-in catalog journeys, including the teacher handoff, switching subjects, sharing a fresh question and installing the chosen path.

For a Rust or art change that makes the tracked dashboard stale, rebuild it once with `HP_RELEASE_WASM=1 sh scripts/build-web-gpui.sh` using the pinned wasm-bindgen. HTML, CSS and browser test edits can reuse a current dashboard. After a browser assertion fails, rerun its file against that same site while fixing the test. Reassemble when the site source changes.

For native changes, filter the UI tests to the affected modules. For example, `cargo test --locked --release --bin hall-pass -- ui::sampler ui::lesson ui::dashboard` exercises exploration, feedback and resuming. The Mac journeys use `bash scripts/smoke.sh marketplace`, `HALL_PASS_PAGES=choice-feedback bash scripts/smoke.sh resize` and `HALL_PASS_PAGES=home-retry bash scripts/smoke.sh resize`. On the simulator, `bash scripts/ios-ui-test.sh --sampler-small` and `bash scripts/ios-ui-test.sh --compare` cover the phone and iPad.

Keep `npm run check:release` for a release candidate. Its full Rust and website suites supply the shared Cloud checks. It then runs the remaining Cloud fixtures once. Standalone `npm run cloud:test` still includes both sets.

## Marketplace checks

From the client root, prepare the [pinned checkout](../marketplace.lock) once while connected. The setup command points the local `marketplace` symlink at that revision. If you were using an editable fork, restore it afterward with `python3 -B scripts/marketplace.py link ../hall-pass-marketplace`.

```sh
python3 -B scripts/marketplace.py setup
python3 -B scripts/marketplace.py verify
cargo test --locked --no-default-features --test registry --test modules
```

On a development Mac, run `cargo test --locked --test registry --test modules` to include Cloud profile isolation and pending work. Run `bash scripts/smoke.sh marketplace` in a desktop session to exercise the empty library, install and removal through GPUI. For the browser check, provision Node dependencies with `npm ci --ignore-scripts`, then run `sh website/sync.sh`, `python3 -B scripts/test-marketplace.py` and `node --test scripts/test-web-marketplace.cjs` with Chrome installed. [The browser test](../scripts/test-web-marketplace.cjs) uses isolated local data and intercepts network requests.

### Live public catalog and offline restart

This smoke test uses the public index in a temporary home. Only the listing and install commands need connectivity. Each subsequent command starts a new process.

```sh
cargo build --locked --no-default-features --bin hall-pass
(
  set -eu
  unset HALL_PASS_MARKETPLACE_DIR HALL_PASS_REGISTRY HALL_PASS_OFFLINE
  export HALL_PASS_HOME="$(mktemp -d)"
  hp="$PWD/target/debug/hall-pass"
  "$hp" list
  "$hp" marketplace list
  "$hp" list
  "$hp" marketplace install org.hallpass.general
  export HALL_PASS_OFFLINE=1
  "$hp" list
  "$hp" marketplace remove org.hallpass.general
  "$hp" list
)
```

Both initial library listings should be empty, even after viewing the catalog. The offline launch should list only General Education. After removal, the library should be empty again. The [registry tests](../tests/registry.rs) cover digest verification, reserved IDs, incompatible updates and restoration of saved work.

## Academic pilot checks

Run `sh website/sync.sh` before the browser checks. These use Node, Playwright and Chrome. The classroom test starts its own Python server with fictional roles and a temporary database.

| Command | Coverage |
| --- | --- |
| `node scripts/test-pickers.cjs` | Path selectors from 320 to 1280 pixels, focus, label space and chevron placement |
| `node scripts/test-learn.cjs` | Task navigation, answer formatting, explicit practice, draft recovery, simulated local speech and unavailable storage |
| `node scripts/test-retries.cjs` | Version-specific retries, shared-browser draft protection and clearing |
| `node scripts/test-classroom.cjs` | Private due dates, lost response, feedback, linked revision comparison and learner separation |
| `python3 -B -m unittest discover -s classroom -t .` | Local HTTP and SQLite behavior including concurrent delivery |
| `bash scripts/smoke.sh navigation` | Compact desktop task, reset cancellation with Escape, exact answer recovery and practice queue |
| `bash scripts/smoke.sh mac-studio` | Mac chapter openings, pump controls, example predictions, keyboard navigation, course workshop, wrong answer, correction, credit and continuation at 1320 × 870 and 560 × 610 |

These checks use synthetic work. Assistive technology and first-time learner studies still need human review.

## Learning loop

| Step | What to look for | Evidence |
| --- | --- | --- |
| Read and navigate | A worked example and a separate task. Chapter and lesson menus, progress dots and previous/next controls support revisiting a step. | [Workspace](screens/failed-submission.png), long-chapter navigation test |
| Practice | Search across installed content, filter by difficulty or topic, open a missed step and resume a draft. | [Practice model](../src/practice.rs), discovery and review tests |
| Run | A failed Python starter shows expected and actual output. Correcting it and running again leaves the XP and submission count unchanged. | [Native scenario](../src/ui/smoke.rs), [grader tests](../tests/grading.rs) |
| Submit and retry | Failed submissions enter history. The first pass shows XP and any unlocked medals. An immediate retry earns zero with no repeat celebration. A later review can unlock a medal without granting XP. | [Level up](screens/level-up.png), [progress tests](../tests/profile.rs) |
| Return later | On a second process launch the profile includes saved credit, activity, course and project completions, a certificate, bookmarks, notes and drafts. | [Profile](screens/profile.png), [storage](../src/progress.rs) |
| Inspect a tier | Hovering the Scholar gold medal at ten lessons shows a goal of 50 and 40 remaining. Clicking pins the details after the pointer leaves. | [Medal tooltip](screens/hover.png), [achievement tests](../tests/achievements.rs) |
| Extend offline | Install Field Notes from the linked Marketplace, import a starter variant, drop a file into Modules, detect a malformed neighbor and recognize removal. | [Marketplace](screens/market.png), [module tests](../tests/modules.rs) |

## Reproduce

Run `scripts/verify.sh` for the offline release suite on a provisioned development machine. [The packaged-app check](../scripts/offline.sh) launches outside the checkout, checks for a bare bundle, explicitly installs every linked listing into a temporary library, disconnects that source and runs the installed exercises. Verification records current package hashes in the test profile and checks the Marketplace inventory. The commands below show individual steps.

Use an Apple Silicon Mac with a window session for the GPUI tests. Provision the build dependencies once using [the build instructions](../README.md#build-from-source). Run `python3 -B scripts/marketplace.py setup` before disconnecting. The packaged app includes its runtimes and starts with zero courses. Cargo and the Python command below are developer tools.

```sh
export CARGO_NET_OFFLINE=true HALL_PASS_OFFLINE=1
python3 -B scripts/marketplace.py verify
python3 -B marketplace/scripts/assemble.py --check
python3 -B marketplace/scripts/inventory.py --check
cargo fmt --check
cargo clippy --release --locked --all-targets --features visual-tests -- -D warnings
cargo test --release --locked
python3 -B marketplace/catalog.py check
(cd marketplace && python3 -B -m unittest -q)
./scripts/package.sh
./scripts/offline.sh
./scripts/smoke.sh marketplace
export HALL_PASS_BUNDLE="$PWD/dist/Hall Pass.app"
./scripts/smoke.sh cloud
./scripts/smoke.sh navigation
./scripts/smoke.sh music
./scripts/smoke.sh appearance
HALL_PASS_COMPACT=1 ./scripts/smoke.sh appearance
HALL_PASS_SIZES=480x440,840x540,1030x640 HALL_PASS_STRESS=1 ./scripts/smoke.sh resize
./scripts/smoke.sh all
./scripts/smoke.sh
HALL_PASS_COMPACT=1 ./scripts/smoke.sh
./scripts/smoke.sh engineering
HALL_PASS_COMPACT=1 ./scripts/smoke.sh engineering
(cd dist && shasum -a 256 -c Hall-Pass-macOS-arm64.zip.sha256)
```

## Historical results from Hall Pass 0.1.14

December 15, 2026 · Hall Pass 0.1.14 (16) · Apple Silicon macOS · Rust 1.100.1 · GPUI 0.3.0

These measurements and screenshots predate the Marketplace split. They describe the original release and its test profiles. Use the checks above for current install and removal behavior.

- Formatting, Clippy, 85 Rust tests and eight catalog tests passed. The grader suite exercises a wrong answer, a correction, a repeated pass and profile restoration across all eight paths, Field Notes and the starter. The CLI-only and desktop builds export the same v1 module schema.
- The release check ran all 919 reference solutions in a signed app copied outside the checkout. It verified official discovery, validated the catalog, installed two local modules and found them from a new process. A fixture with a pinned remote package failed with the expected offline error.
- The native GPUI scenario ran at normal and compact (1030 × 640) sizes. Each run used a clean profile and two launches. The first Python pass crossed from 145 to 175 XP and level 2. The repeated pass left the total at 175. The final profile had 13 submissions, 10 distinct passes, two completed courses, one project, two certificates and nine of 45 medals. Screenshots show this test profile. A new learner starts with no XP.

### Responsive desktop layouts

The [layout guide](LAYOUT.md) shows the adaptive controls. The [native resize scenario](../src/ui/smoke/resize.rs) checks 43 views per size, including the eleven top-level and detail views outside Study, the five Settings sections, lesson and submission states, and an example for each of 20 exercise types. End-of-page captures check those eleven pages and the study views that fit one pane at a time. The harness records the actual window size, detects shared row and column children extending beyond the viewport and clicks the final path card after scrolling.

At 480 × 440 the macOS scenario selects Courses, filters Practice to AI, opens a named JavaScript helper and edits the main file. It runs the draft, then checks keyboard focus, the report and editor content as the window changes to 1030 × 640, 480 × 440 and 930 × 540. [Grid tests](../src/ui/viewport.rs) exercise each integer width from 480 through 4096. These geometry tests are separate from rendering a window.

The December 15 macOS pass measured these logical window sizes on the native desktop build.

| Profile or configuration | Windows checked |
| --- | --- |
| [Default](DESIGN.md), 43 views at each size | 480 × 440, 520 × 940, 740 × 740, 899 × 535, 900 × 440, 1030 × 640, 1171 × 780, 1320 × 890, 1600 × 550, 1920 × 980, 2560 × 720 |
| Large text, Terminal style, Parchment, reversed panes | 480 × 440, 840 × 540, 1030 × 640 |

The [before-and-after gallery](GALLERY.md) pairs native captures at the same window size. The status banner can place controls below the fold at minimum height. Scrolling the lesson or exercise gutter reaches the remaining content.

### Finding a lesson

The [navigation scenario](../src/ui/smoke/flow.rs) opens [Find](screens/finder.png) by keyboard and checks Escape, arrow keys and Return. It searches for a specific topic, narrows Computer Science to 19 projects, opens a syllabus and checks that Back restores the second results page. It exercises an empty result, clearing filters, local search focus and bookmark lookup. It also opens Certificates from Find and checks that Back restores the practice queue page. It uses real GPUI windows at 1320 × 890 and 480 × 440. The test combines keystrokes and app actions. It does not establish screen reader compatibility.

The same scenario hides the [wide sidebar](screens/sidebar-collapsed.png) by keyboard, clicks the magnifying glass, dismisses Find and clicks the panel button to reopen the sidebar. At minimum size it checks the [drawer](screens/sidebar-drawer.png), dismissal and selecting a destination. The appearance check also saves and reloads a collapsed preference.

### Study music

On macOS, run `cargo test --release --locked --bin hall-pass keychain -- --ignored` to exercise isolated disposable Keychain items. The tests cover creation, replacement, recovery without a cached access token, refresh with and without rotation, deletion and a late renewal after logout. They use synthetic values and make no Spotify requests.

On macOS the first process selects a simulated Spotify client. The next verifies that the collapsed bar receives the current track. Choosing Apple Music, disconnecting and removing the plugin all clear the preference.

The [music scenario](../src/ui/smoke/player.rs) captures the expanded and collapsed controls at 1320 × 890, 840 × 540 and 480 × 440 in all seven themes. It exercises hover, keyboard focus, Enter, Space, clicking pause and dismissing the panel. Frames include [playing](screens/music-player.png), paused, disconnected, long text, [missing artwork](screens/narrow-music.png), missing metadata and a [matching queue](screens/music-queue.png). The navigation scenario tests both simulated clients, skip controls, [Apple playlist browsing](screens/music-playlist.png), Spotify’s offline state, Back and disconnect.

The [bridge tests](../src/ui/music.rs) execute the JavaScript against local test players. They check command dispatch, optional fields, time units and playlist paging. A separate check compiles the Apple Music artwork script. The [Spotify tests](../src/ui/music/spotify.rs) cover playlist link parsing, callback validation and matching the active song to a queue.

A separate network test fetched and decoded all four public study covers. The native matrix checked library navigation, the study shelf, plugin removal and installation, and selecting a sample track and returning to the mini player. In an opt-in live check, Spotify returned through the hosted callback and both the native PKCE exchange and in-memory session renewal succeeded. Library and track search each returned ten results. The first page of Flow State returned twenty tracks. That check issued no playback or playlist modification requests. A separate live test on 0.1.10 started a full Flow State track and confirmed the same ID after pausing. Spotify’s Web API reported a different edition. The 0.1.11 bridge tests use a test player for repeated explicit Play and Pause commands. The native music scenario taps the active row three times in rapid succession and checks that the mini player remains paused.

An authorized focus test reproduced the window switch with Spotify’s native playTrack command. With the targeted Web API request, Hall Pass stayed in front across six samples and Spotify for Mac reported the selected Flow State track playing. A test double verifies that polling and playback commands leave a closed app alone.

### Mac idle energy and animation

Run `bash scripts/smoke.sh energy` on a Mac with the display awake. Leave the isolated test window in front and keep the pointer still. The benchmark samples each screen for three seconds after a 1.3-second warmup. It uses a 1320 × 890 window, with a 1030 × 640 Home case to exercise the parked Guide and live resize.

```sh
# Compare both renderers in the same release build.
export HALL_PASS_ENERGY_CASES=courses,lesson,ambient,compact,home,guide,still
HALL_PASS_NATIVE_LIGHT=0 HALL_PASS_PORTRAIT_LAYER=0 bash scripts/smoke.sh energy
HALL_PASS_NATIVE_LIGHT=1 HALL_PASS_PORTRAIT_LAYER=0 bash scripts/smoke.sh energy
HALL_PASS_NATIVE_LIGHT=1 bash scripts/smoke.sh energy
```

Clear `HALL_PASS_ENERGY_CASES` to include Practice, Achievements, Settings, Paths, Study plan, Explore, Certificates and Profile. Repeat interrupted cases. The script flags any focus or visibility change with `active=false` and exits unsuccessfully for an incomplete run. Compare runs with the same system motion preference, power source and display refresh rate.

CPU is a percentage of one core. The mW estimate comes from the change in the process energy counter. Interrupt wakeups, millions of instructions, animated GPUI stage draws, workspace rebuilds and new portraits are reported per second. These counters exclude work attributed to WindowServer, the display and other processes. Use a separate battery rundown for whole-device runtime.

With native composition active, a settled orb should need no new portraits or continuous stage draws. The benchmark checks the live presentation layers for movement, correct scale after resize and a frozen position under Reduce Motion. On Home and Guide, it verifies that exactly one visible portrait layer matches the display scale, that the portrait keeps animating without driving full-window redraws, and that the layer disappears under Reduce Motion. Set `HALL_PASS_PORTRAIT_LAYER=0` to compare the same animation drawn in the main window. Portrait counts measure generated images, not physical screen refreshes. The image-based smoke tests normally use GPUI lighting because GPUI snapshots omit native views. Use `HALL_PASS_NATIVE_LIGHT=1 HALL_PASS_PORTRAIT_LAYER=1 bash scripts/smoke.sh wisp` for interaction checks with the native layer present.

### Mac lessons and Guide streaming

The active workloads are opt-in. Run them together and in this order to compare the same conversation history across builds.

```sh
HALL_PASS_ENERGY_CASES=scroll,typing,stream,rich bash scripts/smoke.sh energy
```

- **Scroll** sends 180 wheel events to the reading pane, reverses direction every 30 events and checks that the reader moved.
- **Typing** focuses the Python exercise editor, dispatches 30 keystrokes and verifies the edit.
- **Stream** and **rich** send requests through the Guide composer to a local test provider. It sends one word every 44 ms, first as plain text and then with Markdown and inline code. Each sample must receive new text and finish its turn. This isolates client rendering from network and model latency.

For a foreground run with motion enabled, check the portrait and ink rates alongside the stage redraw count. The native path checks both surfaces at backing resolution and verifies that the ink layer leaves when the turn ends. Repeat with `HALL_PASS_NATIVE_LIGHT=0 HALL_PASS_PORTRAIT_LAYER=0` to exercise the GPUI fallback. Inspect a native window capture during a line wrap for scaling or clipped letters. Count submitted ink frames separately from displayed frames.

For GPU comparisons, sample the app’s Metal GPU time over the same active interval. Include all its device clients, including any additional renderers used by the Guide, and discard intervals where the set of counters changes or resets. Report milliseconds of GPU work per wall-clock second separately from process CPU and energy.

### Ambient background

Run `CARGO_NET_OFFLINE=true scripts/smoke.sh ambient` separately with an active, unobscured window. The [appearance test](../src/ui/smoke/display.rs) clicks [Bronze](screens/bronze.png) and checks that **Reset background** restores Silver. The [ambient scenario](../src/ui/smoke/lighting.rs) samples movement before any recording. It tests static texture, the off switch, reduced motion and resuming, then captures all seven themes with high intensity enabled.

With Wisp visible on the idle dashboard, the release build reported an 8.33 ms display interval. Each sample lasted about two seconds. The counters record GPUI scene renders and newly drawn Wisp images, so they cannot establish how many frames reached the display.

| Window | Previous scene renders/s | Display-paced scene renders/s | Wisp images/s | Foreground rebuilds |
| --- | ---: | ---: | ---: | ---: |
| 480 × 440 | 37.9 | 120 | 120 | 0 |
| 1030 × 640 | 36.4 | 120 | 120 | 0 |
| 1320 × 890 | 30.9 | 120 | 120 | 0 |

On other displays, compare rates with the reported refresh interval. The scenario also checks that Wisp continues moving on a static background and stops generating frames under Reduce motion. It leaves the system preference unchanged.

### Companion rendering

Run these commands separately on an active Mac display. The software override and counters are limited to visual-test builds.

```sh
HALL_PASS_SOFTWARE_GUIDE=1 bash scripts/smoke.sh ambient
HALL_PASS_CREW_BENCH=1 bash scripts/smoke.sh ambient
HALL_PASS_CREW_BENCH=1 HALL_PASS_GUIDE_PAGE_BENCH=1 bash scripts/smoke.sh ambient
HALL_PASS_PAGES=guide bash scripts/smoke.sh resize
bash scripts/smoke.sh wisp
```

Matched release samples on the same Mac measured the whole process CPU time divided by elapsed time. A value of 100% corresponds to one fully occupied core. The frame column measures CPU-side elapsed time in the guide image path including the handoff from Metal. It excludes the rest of GPUI and GPU work still in flight.

| Wisp dashboard | Software CPU | Metal CPU | Software ms/frame | Metal ms/frame |
| --- | ---: | ---: | ---: | ---: |
| 480 × 440 | 21.6% | 23.9% | 1.39 | 0.47 |
| 1030 × 640 | 28.5% | 29.9% | 1.87 | 0.59 |
| 1320 × 890 | 29.0% | 32.3% | 1.88 | 0.60 |

The Metal path used a little more total process CPU for Wisp in this run while reducing the time spent on the guide image path. The native dashboard generated 118.3–120.0 guide frames per second across the six models at 1320 × 890. The larger [Guide page](screens/guide-page.png) was measured separately at the same size. Both used Metal on every sampled frame and recorded zero foreground rebuilds.

| Guide page | Images/s | Process CPU | Guide ms/frame |
| --- | ---: | ---: | ---: |
| Wisp | 120.0 | 28.7% | 0.75 |
| Kip | 120.0 | 33.5% | 1.14 |
| Luma | 119.4 | 29.8% | 1.05 |
| Byte | 120.0 | 30.1% | 0.96 |
| Puff | 120.0 | 28.0% | 1.05 |
| Sol | 120.0 | 30.6% | 0.97 |

Each sample lasted about two seconds on a display reporting an 8.33 ms refresh interval. These counters measure draw and image production rates. They cannot confirm physical presentation of every frame or sustained performance during lessons. The [eight-second preview](screens/companions.mp4) uses scripted poses rendered at 60 frames per second.

Run `cargo test --release --locked --bin hall-pass movement_envelope -- --ignored` after changing a model. This test sweeps 400 poses per guide under opposing drag and gaze directions and checks that the outermost pixels stay transparent. To generate the [comparison sheet](screens/companions.png), set `HALL_PASS_SHEET="$PWD/.build/companions.png"` when running the `contact_sheet` test.

To measure the Guide page with 50 saved exchanges per character, run `HALL_PASS_CHAT_BENCH=1 HALL_PASS_GUIDE_PAGE_BENCH=1 HALL_PASS_CREW_BENCH=1 bash scripts/smoke.sh ambient`. At 1320 × 890 the six moving Metal guides produced 119.5–120.0 images/s. The guide renderer took 0.95–1.23 ms per image and the process used 39.3–40.3% of one CPU core. The two-second samples began after the scripted reply finished and included 49–62 foreground draws. This measures generated images. It does not measure display presentation or sustained performance while typing.

On a Mac, run `cargo test --release --locked --bin hall-pass shared_surfaces_match_readback` to compare the live Metal surfaces with the readback path. It checks all six companions at 1,152 pixels, a resize to a non-aligned width, a paused pose and an earlier frame held across pool reuse. Run `HALL_PASS_TEST_BGRA_COPY=1 bash scripts/smoke.sh wisp` to exercise the GPUI copy fallback. For CPU comparisons, use the same profile setup, window sizes and display refresh interval on both revisions. Exclude inactive windows and compare CPU per draw alongside process CPU and draw rate.

The Wisp scenario sets up a guide, checks pickup and release without sending a message, uses Return and Send, switches characters during a reply and checks conversation restoration. It exercises new chats, search by reply, rename, pin, cancellation and confirmed deletion. It answers a quiz, opens Practice, starts a recommended lesson and checks that the floating chat and Guide share the lesson hint and assignment. It also checks reduced motion at minimum size, the picker, dyes, tour, shrinking, search and themes. The appearance scenario checks that the selection and dye persist after relaunch.

The [20-second recording](screens/ambient.mp4) contains 240 frames read from the native app at 12 samples per second. [Recording instructions](GALLERY.md#refresh-the-current-captures) include an optional developer tool for encoding. Theme tests verify the neutral default and sample text contrast at 101 points between the base and maximum light across all seven palettes, the preset colors, black and white.

### Progress and achievements

The [interaction recording](screens/interactions.mp4) uses scripted Find input, a four-lesson sequence, tab changes and a medal hover. The four passes update a temporary profile directly to show the dial, level bar and chapter states. The full study run below exercises the grader separately.

The [reward recording](screens/rewards.mp4) submits two reference solutions through the app on a fresh profile. The test checks that the first pass unlocks three medals, the second earns only XP and the music chooser opens. It leaves the desktop players disconnected.

The [medal test](../src/ui/insignia.rs) checks that all 45 [earned designs](screens/medals.png) are distinct and render. A [promotion test](../tests/profile.rs) checks the name and shield at each league boundary. The [native check](../src/ui/smoke.rs) opens an earned collection after restart, hovers a locked tier, pins the [details](screens/pinned.png) and opens [Certificates](screens/certificates.png). A separate unit test generates a PDF with the bundled font. The automated check does not operate the system save dialog. The [theme replay](../scripts/medals.sh) repeats the collection, hover and pin checks on separate copies of that test profile. Compare [all seven renders](GALLERY.md#achievement-details).

### Display and beginner support

- The [appearance scenario](../src/ui/smoke/display.rs) ran at normal and compact window sizes. It used window-local keystrokes for Settings and Escape, pointer clicks for [Blue](screens/blue.png) and Done, and app actions for the remaining combinations. It captured all seven themes in each of the three styles, visited all five Settings panes and the three dashboard tabs, exercised invalid and valid accent and glow colors and checked the editor kept its draft, focus, prior output and full study queue. A submit shortcut in Settings did not run a submission.
- A fresh process restored the [custom dashboard](screens/restored-theme.png), font sizes, reduced motion, reversed layout, theme-specific light settings and code. Reset defaults restored Default and preserved the draft. A compatibility test loads the original `hall` preference as Blue. Unit tests check representative contrast pairs and handling of malformed settings. The [settings guide](DESIGN.md) links the five panel previews.
- The scenario opened all 12 warm-ups and toggled the first [extra explanation](screens/first-principles.png). Tests cross-check all 751 reviewed lessons with the actual ordered route. The [beginner audit](audit/access.md) distinguishes content review from testing with students. The [0.1.2 baseline](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/baseline-0.1.2.tsv) guards 919 stable lesson and exercise keys, types and point values.

### Original eight official paths

The [desktop scenario](../src/ui/smoke/engineering.rs) drove the app from a fresh test profile and relaunched it using the same directory. The [original evidence file](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/verified.json) identifies the module bytes, XP and program counts. For a new run, pass the profile directory printed by `scripts/smoke.sh all` to `python3 -B scripts/record_verification.py` after both launches succeed. [The recorder](../scripts/record_verification.py) checks the installed official packages against the linked checkout, submission sequence, draft text, submitted program and essay snapshots, self-review criteria, points, unique credit and module certificates. It saves `verified.json` inside the temporary profile.

| Evidence | Result |
| --- | --- |
| [Native workspace](screens/binary-search.png) | 919 lessons opened. All 315 code starters failed as intended. Run and unsuccessful Submit each added zero XP. The solution viewer preserved the draft. Editing and running reference programs matched 2,404 output lines across Python, QuickJS, TypeScript and SQLite. |
| [Grading](../tests/grading.rs) | 303 starters produced mismatched results, including two empty outputs. Twelve produced Python or TypeScript diagnostics. The desktop check allows diagnostics for failed programs only and requires expected output to remain visible. The native grader exercises representative wrong answers and alternatives. [Transfer tests](../tests/depth.rs) include independent programs and five near misses. |
| [Restored profile](screens/all-paths.png) | 2,153 submissions included 315 failed starters, 919 first passes and 919 repeated passes. Only first passes triggered celebrations and XP. Reopening restored 919 drafts, 20,040 XP, level 134, 304 chapters, 64 courses, 46 projects, eight certificate records and 31 medals. |
| [Study plan](screens/plan.png) and [first hour](screens/guide.png) | A clean profile starts with quantitative reasoning. Opening the guide, selecting the first stage and returning to the plan preserved the recommended sequence. [Tests](../tests/study.rs) cover the 751-lesson route, selected prerequisites, a cross-path resume with prior credit and a private lab independent of grading. |
| [Writing studio](screens/writing.png), [rubric](screens/rubric.png) and [receipt](screens/writing-pass.png) | For all 31 written exercises the application refused a short draft, an unmet criterion and an incomplete review. Reset required confirmation. Editing cleared earlier reviews. The model passed the structural check. Marking all criteria allowed a first submission and a zero-XP repeat. [Word count tests](../tests/portfolio.rs) check inclusive bounds, duplicates, alternate arguments and oversize drafts. |
| [Python lab](screens/notebook.png) and [portable work](../src/portfolio.rs) | The native scenario ran a private experiment, copied task files, checked for zero credit and recovered the lab source on restart. The reloaded profile contained 315 code submissions and 31 self-reviewed written pieces. Tests also checked distinct revisions, stable Markdown export and exclusion of draft notes. The automated client does not drive the system save dialog. |
| [Display math](screens/code.png) and [Mermaid](screens/pipeline.png) | Raster checks covered 135 formulas and ten diagrams. Course packages also contain 60 fixed-width diagrams, 28 text assets, one MP4 and two WAV files. The release script compares each recording with its original bytes and confirms the video or audio track can play using macOS AVFoundation. |
| [Curriculum review](audit/depth.md) | The release preserves 774 earlier credit keys, including all 411 original exercises. The 145 new lessons include 49 Python programs and 31 written assessments. All 919 have a review link. Five one-line warmups remain deliberate exceptions to the six mechanical screening signals. |

Line counts include SQL dataset separators. A passing result demonstrates compatibility with these tests. It cannot prove general correctness, comprehension, accessibility for every user or independent completion of open-ended projects.

### Upgrade from 0.1.2

The [upgrade replay](../tests/study.rs) loaded a completed 0.1.2 QA profile with 2,153 attempts, 919 drafts, 346 portfolio records, one lab notebook and eight certificates. All 919 completions remained recognized after the lesson edits. Submitting each again awarded zero new points. Saving and reloading a temporary copy preserved each draft, completion date, point value, portfolio record, notebook and certificate. The source profile checksum was unchanged.

The default test reconstructs credit from the 0.1.2 snapshot. To repeat the extra check against a real prior test run, set `HALL_PASS_012_TEST_PROFILE` to the completed 0.1.2 all-path smoke directory and run `cargo test --release --offline --locked --test study display_upgrade`. It checks for the test and completion markers. Keep personal accounts out of this check.

### Upgrade from 0.1.1

The [upgrade test](../tests/study.rs) reconstructs a profile from the 774-lesson baseline without the new profile fields. The 0.1.2 release check also ran this test against a completed temporary GPUI profile saved by 0.1.1 (3), with 1,814 attempts. It loaded 774 completed keys, 774 drafts, eight certificates and 14,255 XP. All 774 replays earned zero. Resume selected GE00 after the prior last lesson in General Education. Submitting the new lesson twice credited its reward once. A fresh save and reload in a temporary folder preserved every previous draft and certificate. The original test fixture was read only.

To run the additional replay, set `HALL_PASS_011_TEST_PROFILE` to a completed all-path test directory created by 0.1.1 and run `cargo test --release --offline --locked --test study previous_release`. The marker checks reject ordinary learner directories. Without that variable the same test uses the reconstructed baseline.

### Vibe Coding and Agentic Engineering

The [engineering scenario](../src/ui/smoke/engineering.rs) starts with its own empty profile. It checks that both official modules appear once, and that all 12 diagrams are present and referenced. The two offline paths preserve the authoring drafts’ lesson and exercise IDs. Their official module IDs are `org.hallpass.vibe-coding` and `org.hallpass.agentic-engineering`. Standalone drafts under `local.hallpass.*` have separate progress keys and are excluded from distribution.

| Check | Result |
| --- | --- |
| [Failure and retry](screens/vibe-retry.png) | All 20 JavaScript starters and the SQLite starter produced an output mismatch. Neither Run nor a failed submission granted credit. |
| [Correct submission](screens/vibe-success.png) | Embedded QuickJS and in-memory SQLite matched 166 expected lines across 21 programs. Each first success started a celebration. Repeating each of the 62 lessons awarded zero extra XP. |
| [Project](screens/agent-project.png) | The read-only helper tab opened alongside the assignment. A controller with reordered object keys passed. Separate [regressions](../tests/engineering.rs) rejected invalid group sizes, unverified history, and missing scope checks. |
| [Profile after restart](screens/engineering-profile.png) | All 62 drafts reopened. The profile retained 145 submissions, 1,095 XP, level 8, 17 chapters, three courses, two guided projects, two certificates and 16 medals. |

### Scope of the checks

`scripts/offline.sh` uses the unmodified release executable, a temporary `HALL_PASS_HOME`, a system-only `PATH` and `HALL_PASS_OFFLINE=1`. This simulates offline operation by rejecting remote requests in the application transport before opening a socket. The Python process still uses its own macOS sandbox. These checks leave the machine’s networking and security settings unchanged. They do not measure system-wide traffic.

`scripts/smoke.sh` instruments a temporary copy with the `visual-tests` build, re-signs that copy locally and saves GPUI frames under the test directory printed at startup. It dispatches app actions, edits the actual editor state and sends window-local pointer events for the medal check. It does not automate the default external media player, Finder dialogs, system permissions, live GitHub publication or Gatekeeper on another machine. See [platform and runtime limits](ARCHITECTURE.md#portability-and-remaining-publication-work).
