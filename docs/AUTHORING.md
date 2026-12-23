# Author a Hall Pass module

A v1 module is one UTF-8 JSON file containing the courses, lessons, exercises, worked solutions and optional assets for a learning path. A learner can import the file and study offline. You can work in a text editor without changing the Rust app.

- [Reading Intervals](../templates/starter.json) is a working one-lesson template. Its answer is `25`.
- [Field Notes](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/packages/edu.fieldnotes.json) is a complete example with eight lessons, a guided project, two assets, dated citations, a calibration lab and two code challenges.
- The [module schema](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/schemas/module.schema.json) and [catalog schema](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/schemas/catalog.schema.json) support editor validation.
- [The parser](../src/content.rs), [grader](../src/grade.rs) and [library](../src/store.rs) define the v1 rules.

## Start with the Mac course workshop

From the Mac source build, press **⌘K** and search for **Course workshop**, or choose **Explore → Module tools → Course workshop**. On narrow windows the menu is **Tools**. Pick **Use example lesson** for an editable copy of Reading Intervals, **Blank draft** to start from scratch, or **Open draft or module** to work from a local JSON file.

1. In **Path details**, describe what the learner will do and why. Name the course and first chapter. Fill in the attribution, license and estimated time.
2. In **Lesson editor**, give the learner a situation to picture. Explain the first idea in plain language. Use **First principles** to introduce unfamiliar terms or the origin of a method. Put supporting sources in the module when making historical claims.
3. Break a worked example at the points where a learner could predict the next step. Separate those steps with blank lines. Keep a diagram, formula or code block inside its matching fences. Pick a different input for the exercise, give a hint about the next decision, and explain the answer in feedback.
4. Use **Add lesson** to write a short answer, add a multiple-choice question or copy the current lesson. Set the correct choice explicitly. Move lessons within a chapter. In a compact window, use **Show sequence** first. A copy gets new lesson and exercise IDs. Removing the only lesson in a chapter also removes that chapter, and an empty course is removed with it.
5. Use **Learner preview** to check the opening, reading, example and exercise. Preview is private. It never runs code, grades an answer or awards credit. Imported code, lab and portfolio exercises retain their original files, tests and rubrics. Use the module JSON to edit those details.
6. **Save draft** keeps incomplete work and the current lesson. Save before quitting or switching accounts. Reopen the draft to continue with the same identity. Opening an installable module creates an independent copy with a new local module ID.
7. **File → Validate module** checks whether the draft can be imported. **Export module** validates again and writes a separate JSON file. Both saves require a new filename. Keep drafts outside the installed Modules folder. Install the exported file with **Explore → Module tools → Import module** and run the exercise before sharing.

The [Mac walkthrough](experience/MAC-STUDIO.md) shows what the learner sees at each step.

## Try it in a fresh profile

Run these commands from the client root on a development Mac. The first setup fetches the [pinned Marketplace](../marketplace.lock). The app then uses a temporary library and the linked source with networking disabled. The first `list` should print nothing. `marketplace list` should show available paths without installing them.

```sh
python3 -B scripts/marketplace.py setup
cargo build --release --locked --bin hall-pass
hp="$PWD/target/release/hall-pass"
export HALL_PASS_HOME="$(mktemp -d)" HALL_PASS_OFFLINE=1
export HALL_PASS_MARKETPLACE_DIR="$PWD/marketplace"
"$hp" list
"$hp" marketplace list
"$hp" marketplace install edu.fieldnotes
cp templates/starter.json "$HALL_PASS_HOME/my-lesson.json"
"$hp" validate "$HALL_PASS_HOME/my-lesson.json"
"$hp" install "$HALL_PASS_HOME/my-lesson.json"
"$hp" list
"$hp"
```

In **Paths**, open Reading Intervals. Run `30`, then `25`. Submit the passing answer to earn 10 XP. Submit again to verify that the total stays the same. In Field Notes, the starter for **Keep the zero days** drops zeros. Fix it, then check that its three output lines agree with the expected values. Try **Summarize both gardens** with `COUNT(mm)`. Quit and relaunch in the same shell to verify your drafts and progress. Run `unset HALL_PASS_HOME HALL_PASS_MARKETPLACE_DIR HALL_PASS_OFFLINE` before launching with your usual profile.

To edit raw JSON on Mac, choose **Explore → Module tools → Save starter JSON…** and save your starter in Documents. On earlier builds this action is **New module**. Edit your ID, attribution and lesson. Use **Import module** to bring the JSON file into your library. **Modules folder** opens the install directory. The default on macOS is `~/Library/Application Support/Hall Pass/Modules`. Keep working copies outside this directory. Import checks compatibility and replaces an installed copy atomically. Use a newer compatible version for any changes to an installed file. A last-known-good copy protects an existing module if a direct replacement is malformed or incompatible. The Marketplace shows the file and cause. Removing the original from the watched directory unloads it and retires its cached copy on the next scan. Progress remains keyed to stable IDs.

## Discover sources with Exa

The Hall Pass authoring CLI includes optional [Exa web search](https://exa.ai/docs/search).
Set `EXA_API_KEY` in your shell to enable it. A research request sends only
the query you type and returns up to five HTTPS source candidates with titles and
relevant highlights as JSON.

```sh
"$hp" research "official documentation of Python list comprehensions"
```

Review the original pages, confirm that they support the lesson, and record the
URL and the date you actually checked it in the lesson's `sources` array.
Search results are candidates for editorial review. The command does not install
or edit a lesson, share learner progress, or create a citation automatically.
It is disabled when `HALL_PASS_OFFLINE=1`. Existing lessons continue to work
offline without an Exa key.

## Build your own path

Start from the template and choose a fresh module ID before distributing your work. Teach one skill per lesson. Show a worked example with different inputs from the test. Make the task self-contained, specify units and include enough information to solve it offline. Give a hint that moves the learner forward and feedback explaining why the answer works.

### Metadata

| Fields | What to provide |
| --- | --- |
| `format`, `id` | Integer `1` and a reverse-domain name such as `edu.example.orchard`. Use a namespace you control. `org.hallpass.*` is reserved. Give private forks a new ID. Community IDs participating in Cloud sync are reserved for the published files. |
| `version`, `requires` | A SemVer release such as `1.0.0` and a compatible Hall Pass version range such as `^0.1`. These describe the module and the app respectively. |
| `title`, `description`, `author`, `license`, `category` | Nonempty strings. Name the author and the license covering redistribution of the lessons, tests and media. |
| `difficulty`, `minutes` | One of `Beginner`, `Intermediate`, `Advanced` or `Mixed`, plus a positive integer time estimate. |
| `tags`, `objectives`, `prerequisites` | Arrays of strings. Include at least one learning objective. Empty tags and prerequisites are fine. |
| `published`, `revised` | Calendar dates in `YYYY-MM-DD`. Revision must be on or after publication. |
| `certificate` | Boolean. Set to `true` for a local completion certificate when every exercise passes. |
| `dependencies` | Optional object mapping required module IDs to SemVer ranges. For example, `{"edu.fieldnotes":"^1.0"}`. Install dependencies first. Avoid cycles and self-references. |
| `assets`, `courses` | Optional asset array and a required ordered array of 1–50 courses. The whole module may contain at most 2,000 lessons. |

Use a regular file up to 16 MiB including encoded assets. The parser rejects unknown fields, comments and trailing commas. Generate a schema with `"$hp" schema > "$HALL_PASS_HOME/module.schema.json"`. Associate it through your editor settings. Adding a `$schema` key to a module triggers the unknown-field check. The executable also checks cross-references and grading rules beyond the schema.

### Courses and chapters

Each course has `id`, `title`, `section`, `description`, `project` and a nonempty `chapters` array. Set `project` to `true` for a guided project. A project can bring skills together with the same exercise types as a course. Each chapter needs `id`, `title` and a nonempty `lessons` array. Array order determines progression. The first course also introduces the path in the catalog. Use distinct course and lesson titles so learners can recognize them in search results.

Each lesson needs `id`, `title`, `body` and exactly one `exercise`. Optional fields are `example` for a monospaced block, `assets` for a list of asset IDs and `sources` for citations. Basic Markdown in the body and task supports headings, emphasis, lists and code. Put links in citations. The renderer does not execute HTML or download external images.

Use an optional `primer` string when the assignment assumes a skill that a new learner may be missing. The desktop reader shows it in **First principles** above the lesson. It supports the same Markdown as `body` and can be collapsed. Explain one sticking point with different inputs. Keep the task understandable with the section closed. Modules using this field need `"requires": "^0.1.3"` or a later compatible minimum. Existing v1 lessons without the field continue to load. Adding it does not change exercise identity or XP.

For example, a lesson comparing line lengths might include the following field.

```json
{
  "primer": "A space takes one place in a line of text. Count the letters of `red fox` and you get six. Count every character, including the space between the words, and you get seven."
}
```

Cite the checked revision for claims that may change. Give each citation a complete HTTPS `url`, the date you verified it in `checked` and optionally a short `revision` naming a version, commit or dated section. Distinguish a proposal from a documented release in the lesson. Include the necessary concepts locally so following a citation is optional.

```json
{
  "url": "https://www.sqlite.org/lang_aggfunc.html",
  "checked": "2026-12-15",
  "revision": "SQLite, built-in aggregate functions"
}
```

Define each asset once in the top-level array with `id`, `kind`, `caption` and `data`. The `text` kind renders basic Markdown. A `diagram` preserves spacing in a monospaced block. For `png`, `wav` and `mp4` store standard base64 without a data-URL prefix. PNGs must be static with each dimension at most 2,048 pixels. MP4 validation checks the `ftyp` header only. Learners can open recordings in a local player or save a copy. Test playback and provide a text equivalent for visual or audio material.

### Figures and recordings

Use `"requires": "^0.1.2"` for [written portfolio assessments](PORTFOLIO.md) such as proofs, reports and essays. Include the problem, necessary evidence, an original model, and three to five rubric criteria. Technical checks cover structure. The learner reviews subject-matter quality. See [the proof workshop](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/cs11.json) for a complete example.

Use `"requires": "^0.1.1"` when a course relies on rendered formulas, Mermaid, WAV, the two-oracle check or multiple SQL datasets. In the Markdown body, task or a text asset, delimit math with dollar signs or use a fenced `tex`, `latex` or `math` block. Escape literal dollar signs in currency ranges. The reader places math on its own row. It supports base and AMS TeX math, without document preambles, HTML, package downloads or external macros. Backslashes in a JSON string must be doubled.

The following examples are Markdown before JSON escaping.

````markdown
**Mean travel time** divides total time by the number of trips.

```latex
\bar{t} = \frac{1}{n} \sum_{i=1}^{n} t_i
```

Each observation enters the accumulator before the final division.

```mermaid
flowchart LR
  A[Trips] --> B[Sum durations]
  B --> C[Divide by trip count]
```
````

For Mermaid, choose `graph`, `flowchart` or `sequenceDiagram`. Use simple labels and one edge per line. Avoid directives, clicks, URLs, HTML, semicolons, ampersands and more than 40 arrowheads. Keep each figure under 2,048 bytes and at most 32 lines. Unsupported or oversized figures can fall back to code. Explain the pattern or comparison in nearby text and include a nonvisual way to solve the exercise.

Audio uses a 44-byte canonical RIFF/WAVE header, signed little-endian 16-bit PCM, one or two channels, 8,000–48,000 Hz and complete frames. Prefer short, captioned MP4 clips. Keep the whole module under 16 MiB after base64 encoding. [CS05](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/cs05.json) and [GE05](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/ge05.json) refer to assets in the respective path manifests. [make_media.py](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/scripts/make_media.py) creates both recordings. Run [assemble.py](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/scripts/assemble.py) to embed them. Neither tool runs on the learner’s machine.

To reproduce the checked-in math bundle as a contributor, use a project-local directory with its own package manifest. This is optional and needs npm access once.

```sh
mkdir -p .build/math
printf '%s\n' '{"private":true}' > .build/math/package.json
npm --prefix "$PWD/.build/math" install --ignore-scripts --no-audit --no-fund mathjax-full@3.2.2 esbuild@0.28.2
NODE_PATH="$PWD/.build/math/node_modules" .build/math/node_modules/.bin/esbuild Vendor/MathJax/entry.js --bundle --minify --platform=browser --outfile=Vendor/MathJax/math.js
```

### Stable IDs and safe updates

Use lowercase ASCII letters, digits and interior hyphens. Each slug is 1–86 characters. A module ID joins at least two slugs with dots, up to 100 characters total. Course, chapter, lesson, exercise and asset IDs must each be unique **within their kind across the entire module**. Avoid IDs tied to a sequence number or a version.

| Key | Associated records |
| --- | --- |
| `module/lesson` | Current position, bookmarks, notes and submission history |
| `module/exercise/exercise-id` | Draft, completion, XP, coding credit and review schedule |
| `module/chapter/chapter-id`, `module/course/course-id` | Chapter rewards and completed courses or projects |
| Module ID | Completion certificate and its original award date |

Keep IDs stable through title changes and reordering. An in-place update needs a newer version within the installed release’s caret range. For example, `1.0.0 → 1.1.0` and `0.1.0 → 0.1.1` qualify. `0.1.0 → 0.2.0` requires a new ID for a parallel installation. Build metadata alone does not advance precedence.

Retain all old courses with their original project flags, all chapter IDs, and every lesson ID with its original exercise ID and kind. Keep all installed dependents compatible. Give a new task a fresh lesson and exercise to avoid attaching old progress to a different skill. For an incompatible redesign, publish under a fresh module ID and leave the earlier edition available. The installer reserves `org.hallpass.*` for official listings.

## Exercise reference

Every exercise needs `id`, `kind`, `task`, `solution`, `hint`, `feedback` and an integer `xp` from 1 to 100. Write the solution as a **string**, even for numbers. Omit unused optional fields. The lesson workspace and practice queue share the grader. **Run** checks the current input. **Submit** records the attempt, updates reviews and awards XP on the first pass. Solutions and tests are visible locally. Treat the results as practice and self-assessment.

| Kind | Grading contract |
| --- | --- |
| `answer` | Trimmed, case-insensitive text or a numeric value with absolute difference below 0.00000001. Use a bare decimal solution for numeric checks. |
| `pick` | `options` contains 2–12 distinct nonempty strings. `solution` is exactly one of them. |
| `order` | Same options rule. Join all the options once in correct order with `~`. Supply the options in a different display order. |

Avoid `~` in either set of options and avoid spaces at the ends of options. For instance, a valid sequence exercise is

```json
{
  "id": "interval-method",
  "kind": "order",
  "task": "Starting with six timestamps, find the duration in hours. Each gap is five minutes.",
  "options": ["Divide the minutes by 60", "Count the gaps", "Multiply the gap count by 5"],
  "solution": "Count the gaps~Multiply the gap count by 5~Divide the minutes by 60",
  "hint": "First decide what to multiply by the minutes per gap.",
  "feedback": "Five gaps span 25 minutes. Divide by 60 to express that duration in hours.",
  "xp": 10
}
```

### Code editors

For `js`, `ts`, `py` and `sql`, add a nonempty `starter` and `expected`. The solution is the complete replacement for the editable main file. The grader compares output with `expected` exactly, ignoring only final carriage returns and line feeds. Represent line breaks in JSON with `\n`. Use deterministic data, specify precision and avoid trailing spaces.

```json
{
  "id": "sample-window",
  "kind": "js",
  "task": "Return elapsed minutes for n readings taken every five minutes. Assume n is at least one.",
  "files": {"settings": "const minutes = 5"},
  "starter": "function span(n) { return n * minutes }",
  "tests": "console.log(span(1))\nconsole.log(span(6))",
  "expected": "0\n25",
  "solution": "function span(n) { return (n - 1) * minutes }",
  "hint": "The first measurement starts the clock.",
  "feedback": "Subtract one to count the intervals, then multiply by five.",
  "xp": 15
}
```

For JS, TS and Python, `files` is an optional object mapping up to six slug names to read-only helper source. Omit file extensions. The runner joins helpers **in key order**, then the learner’s main file, then `tests` as one script. All tabs share one namespace. Helpers cannot be imported by filename. Keep starter, solution, tests and helpers together below 96,000 UTF-8 bytes. Keep learner input below that limit too. Aim for output far below 32 KiB.

| Kind | Runtime and limits |
| --- | --- |
| `js` | Embedded QuickJS with `console.log`. No Node APIs or browser DOM. Use synchronous code. The interrupt budget is 3 seconds. |
| `ts` | Strict checking with ES2020 target, the bundled ES5 declarations and `console`. Extra type libraries are unavailable. Compilation and evaluation share a 12-second interrupt budget. |
| `py` | Bundled isolated Python 3.15 runner on macOS. Use supported standard-library functionality with in-memory inputs. Allow 3 CPU seconds and 5 elapsed seconds. Other targets need a packaged isolated runner. |
| `sql` | Fresh SQLite database in memory. Put schema and inserts in `tests` and use `files` for optional extra datasets. Supply a single result-producing query. The progress handler checks a 2-second budget. |

A SQL `files` value holds the entire setup for another fresh database. Setup scripts do not share tables. Hall Pass runs the learner query first against `tests`, then on each additional database in key order. Precede each additional result in `expected` with a line containing `--- name ---`. The combined output must fit in 32 KiB. Change row order, ties, nulls and missing groups to catch hardcoded answers.

```json
{
  "tests": "CREATE TABLE visits(n); INSERT INTO visits VALUES (2),(4);",
  "files": {"second": "CREATE TABLE visits(n); INSERT INTO visits VALUES (7);"},
  "starter": "SELECT 6",
  "solution": "SELECT SUM(n) FROM visits",
  "expected": "6\n--- second ---\n7"
}
```

SQL prints columns separated by commas and rows separated by newlines, without headers or quoting. Null values render as `NULL`. Use `ORDER BY` for multiple rows and avoid embedded commas and line breaks. Attach, detach, pragma and virtual-table creation are unavailable. See **Summarize both gardens** in Field Notes for a runnable example.

### Interactive labs

These exercise kinds invoke built-in controls and grading. Write a task matching the simulation and provide one passing solution. Only the two circuit kinds use the solution to define a new target state. Other lab parameters are fixed in the app.

| Kind | Example solution | Task to teach |
| --- | --- | --- |
| `line` | `2,1` | Fit integer weight and bias from −5 to 5 to the points (0,1), (1,3), (2,5). |
| `rate` | `0.5` | Choose α in tenths so the update 2 + 4α reaches 4. |
| `circuit` | `H Z` | From zero, apply space-separated H, X or Z gates. |
| `pair` | `H0 CX` | Start at 00. H, X and Z take suffix 0 for left or 1 for right. CX uses the left control. |
| `hash` | `Hall PasS` | Uppercase one lowercase letter of `Hall Pass` and observe the digest. |
| `sig` | `Pay 5` | Restore the exact bytes of the signed teaching message. |
| `mine` | `52` | Find an unsigned 32-bit decimal nonce for which SHA-256 of `block:7:<nonce>` starts with hex 00. |
| `votes` | `65,60` | Simulate the two-round route using 5-point steps. Round one needs 60% to below 80%, round two at least 60%. |
| `pods` | `5` | Meet 350 requests per second with 100 per replica, one unavailable, using the fewest replicas. |
| `tlv` | `7` | Select the zero-based offset of the second header in the fixed byte grid. |
| `locks` | `A+C` | A writes X, B reads X and writes Y, C reads Y and writes Z. Choose the compatible pair in either order. |
| `utxo` | `5+8` | Select two inputs from 3, 5, 8 and 11 totaling 13, in either order. |

For a `pair` lab, optional `"compare_oracle": true` requires exactly one `CX` in the solution and submission. The grader compares final states twice, first with the gate and then with it removed in both sequences. Explain the two target states before the exercise.

Circuit solutions compare real amplitudes up to a global sign with a tolerance of 0.000001. Keep sequences short enough for the buttons, under 177 ASCII characters. These labs model specific teaching cases. A new control, new dataset for a fixed lab or new grader requires app code. A module cannot add native plugins.

## Validate before sharing

Validate the exact bytes you plan to distribute. The validator checks non-code solutions, syntax, asset references, version constraints and structural limits. It does **not** execute code solutions. Install locally, run both starters and solutions, and try at least one wrong answer per task. Check that the hint is useful, the examples agree with the tests, and the module still works with networking disabled.

Exercise the error messages on disposable copies of the template. For instance, edit `my-lesson.json`, run `"$hp" validate "$HALL_PASS_HOME/my-lesson.json"`, then revert the edit and retry.

| Change or symptom | Diagnosis and repair |
| --- | --- |
| Set `xp` to `0` | The validator identifies the exercise and range. Restore a value from 1 to 100. |
| Add `"assets": ["chart"]` to a lesson without defining the chart | Supply an asset with ID `chart` at module level or remove the reference. |
| Duplicate a lesson into another chapter | Choose fresh lesson and exercise IDs. IDs span all chapters. |
| A correct-looking submission fails | Compare the Expected and Actual lines. Check whitespace, output ordering, strict type errors and helper order. |
| A module validates but install fails | Run `"$hp" list`. Check installed dependencies, duplicate files and the version of the installed copy. A second import of the same version is rejected. |
| New starter text seems missing after an update | A saved draft takes precedence. Copy work you need to keep before using **Reset**. |
| A registry checksum differs | Compare the exact package bytes, including the final newline, with the reviewed file. Regenerate the listing only after reviewing the change. |

To test an update, install the template at `1.0.0`, complete its exercise, edit the description and change the version to `1.0.1`. Import again and check that your completion remains. On a fresh copy with version `1.0.2`, rename the existing exercise. Validation can still pass, but installation over `1.0.1` should reject that change.

## Contribute a lesson or path

Fork [Hall Pass Marketplace](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/README.md) and follow the [contribution guide](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/CONTRIBUTING.md). Clone your fork beside the client as `../hall-pass-marketplace`. Keep authored material there. The pinned checkout created by `setup` is for read-only use.

From the fork, copy [the template](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/templates/module.json) to `packages/<your.id>.json`, then set the matching module ID, attribution and content. Choose unique lesson IDs and a unique final component of the module ID across the catalog. When updating a published path, preserve existing keys and increase the compatible version. Computer Science and General Education use source sections under `curriculum/`. Edit those sections and run `python3 -B scripts/assemble.py` to regenerate their packages. After editing an official subject, run `python3 -B scripts/inventory.py` and review the inventory.

Build and check the catalog in the fork after every package change.

```sh
python3 -B scripts/assemble.py --check
python3 -B scripts/inventory.py --check
python3 -B catalog.py build
python3 -B catalog.py check
python3 -B -m unittest -q
```

Back in the client repository, link the editable checkout. This example tests Field Notes. Substitute your module ID to exercise its installation.

```sh
python3 -B scripts/marketplace.py link ../hall-pass-marketplace
(
  export HALL_PASS_HOME="$(mktemp -d)" HALL_PASS_OFFLINE=1
  export HALL_PASS_MARKETPLACE_DIR="$PWD/marketplace"
  hp="$PWD/target/release/hall-pass"
  "$hp" check-registry marketplace/catalog.json
  "$hp" marketplace install edu.fieldnotes
  "$hp" list
  "$hp"
)
```

Run the lessons offline and inspect the feedback, media and saved work. Submit the changed source, package and generated `catalog.json` in a Marketplace pull request. After review and merge, publication generates the remote catalog with commit-pinned URLs. Mac learners can install or update from that feed. The website and Cloud projection advance through a reviewed [client lock update](ARCHITECTURE.md#marketplace-and-client-builds). Run `python3 -B scripts/marketplace.py setup` to restore the client’s pinned symlink.

## Catalog contract

Direct JSON sharing works offline without a registry. For a catalog, follow [the listing contract](../src/registry.rs). Generate its schema with `"$hp" registry-schema`. Use a format-1 object with an `entries` array of up to 2,000 unique module IDs. Each entry copies `id`, `version`, `title`, `description`, `category`, `difficulty`, `author`, `license`, `prerequisites`, `tags` and `minutes` exactly. Add `package` and the lowercase `sha256` of the raw file.

Local paths must match `packages/<id>.json` relative to the catalog. Set `HALL_PASS_MARKETPLACE_DIR` only for a trusted local checkout. This overrides remote settings and allows official IDs. A symlink on its own does not change the app’s catalog.

For a community-only feed, unset `HALL_PASS_MARKETPLACE_DIR` and set `HALL_PASS_REGISTRY` or write the feed URL to `registry-url.txt` in the app data directory. Choose **Refresh** in Marketplace. Use direct HTTPS URLs on `raw.githubusercontent.com` with a full 40-character Git commit for every remote package. The registry checker retrieves each listed package, so checking remote listings requires a connection. Digests verify consistency with the publisher’s listing. Inspect the publisher, license, exercises and citations before distributing or running community material.
