# Submit a Hall Pass module

A contribution is a self-contained learning path and the generated catalog change. A learner should be able to finish it on a laptop with networking disabled.

## Start a module

Copy [the one-lesson template](templates/module.json) to `packages/<your.id>.json`. The [Field Notes package](packages/edu.fieldnotes.json) demonstrates an eight-lesson path with a guided project, embedded data, citations, code and a model-fitting exercise. Configure your JSON editor to use [the module schema](schemas/module.schema.json) externally. The module format rejects unknown fields.

- Choose a unique reverse-domain ID such as `edu.river-lab`. Match the file name to the ID exactly. Hall Pass reserves `org.hallpass.*` for built-ins. IDs use lowercase ASCII letters, digits and interior hyphens. A slug has up to 86 characters and the full module ID has up to 100.
- Set `format` to 1. Supply a [semantic version](https://semver.org/), compatible Hall Pass requirement, author, redistribution license, level, category, tags, measurable goals, prerequisites and a positive time estimate in minutes. Use `YYYY-MM-DD` for publication and revision dates. List required modules separately in `dependencies` using module IDs and version requirements. Learners install dependencies first.
- Order courses, chapters and lessons as learners should study them. Set `project` to true for guided builds. Each lesson needs a self-contained explanation, one exercise, a useful hint and feedback describing why the solution works. Give the learner a worked example with different inputs.
- Use original or properly licensed media, examples and datasets. Embed each resource with a caption. Text and diagrams are plain strings. Static PNGs up to 2,048 pixels per side and MP4s use standard Base64. Summarize audiovisual content in text too. Include sources with HTTPS URLs, review dates and release numbers or commit hashes for changing claims. Distinguish proposed behavior from shipped features.
- Keep a module at or below 16 MiB, 50 courses and 2,000 lessons. Keep it to one regular UTF-8 JSON file with LF line endings. Registry submissions do not need installers, post-install scripts, downloaded assets or credentials.

## Write an exercise

Choose an ID unique among exercises in the module. Use 1–100 XP, a concrete task and a solution the app can evaluate locally.

| Kind | What to supply |
| --- | --- |
| `answer` | A short text or numeric solution. State units and rounding in the task. |
| `pick` | Two to twelve distinct options. Set the solution to the exact correct option. |
| `order` | Two to twelve distinct options. Join them in the correct sequence with `~` in the solution. Leave `~` out of option labels. |
| `py`, `js`, `ts` | Starter and solution source, checks in `tests` and exact expected stdout in `expected`. Up to six helper files with slug keys run first in key order, then the learner's code and checks in one script. Keep the combined starter, solution, helpers and checks under 96,000 bytes. Verify Python runner availability on the target platform. |
| `sql` | Use `tests` to prepare an in-memory SQLite database. Give a starter query and a solution query. Supply expected rows separated by newlines and columns separated by commas. Specify the order. |
| Built-in lab | Follow an existing lab's task and simulation rules. For example, `line` fits observations with an integer slope and intercept. Use the app to check that the solution works. |

## Preserve progress in updates

Keep existing course IDs and project flags, chapter IDs, lesson IDs, exercise IDs and exercise kinds. Learners' answers, notes and credit depend on these identities. Create new IDs for new tasks. Leave the original publication date and update the revision date.

Every package byte change needs a higher version within the previous version's [caret requirement](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#caret-requirements). For example, 1.0.0 can advance to 1.2.0, while 0.2.0 can advance to 0.2.1. A breaking redesign gets a new module ID. Check existing dependents before changing requirements or withdrawing a package.

## Run checks and open a pull request

From this directory, replace `edu.river-lab` with the actual module ID. Use Python 3.10 or later.

```sh
python3 catalog.py build
python3 catalog.py check
python3 -B -m unittest -v test_catalog
hall-pass validate packages/edu.river-lab.json
hall-pass check-registry catalog.json
```

In a standalone checkout with the target branch fetched, `python3 catalog.py check --base "$(git rev-parse origin/main)"` also checks version changes and progress compatibility. The Python checks cover package shape, IDs, limits, exercise fields and exact catalog bytes. They never execute lesson code. The app additionally verifies version requirements, image decoding and lab solutions. Try installation in a fresh profile to check dependencies. Set `HALL_PASS_HOME` to an empty temporary directory when launching the app for that test.

Import the file and work through the lessons offline. Inspect every runnable example and helper before executing it. For code, test that the starter produces useful feedback and the reference solution passes. Try an incorrect answer and a boundary case. Reopen the app to confirm saved progress. For updates, install the previous version first and confirm that completed work survives the update.

Submit the package and `catalog.json` together using the [pull request checklist](.github/PULL_REQUEST_TEMPLATE.md). Leave `catalog.github.json` for a maintainer release. Reviewers should inspect each source, license, test fixture and answer key alongside the automated report. Changes to registry tooling belong in a separate PR.
