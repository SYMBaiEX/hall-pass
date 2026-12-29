# Hall Pass architecture

An installed module is a document. The app owns the controls, persistence, allowed exercise families and runners. Authors can add a single assignment, a project or a full path by installing one file. A new executable capability requires a reviewed client change.

## Dependency boundaries

| Owner | Responsibility |
| --- | --- |
| [content](../src/content.rs) and [schema](../src/schema.rs) | Parse UTF-8 JSON, validate field paths, IDs, SemVer requirements, dates, assets, references and exercises. Export editor schemas from the Rust contract. |
| [store](../src/store.rs) | Resolve resources and the installed directory, track changes, resolve dependencies, install atomically and retain compatible snapshots. |
| [registry](../src/registry.rs) and [marketplace](../src/marketplace.rs) | Fetch and validate catalogs, check package hashes and metadata, join listings with local content, and filter available updates. |
| [grade](../src/grade.rs) and [runner](../src/grade/runner.rs) | Normalize results, simulate circuits and other labs, compare output and provide a replaceable code execution boundary. |
| [progress](../src/progress.rs), [practice](../src/practice.rs) and [achievements](../src/achievements.rs) | Store history, schedule reviews, award credit and derive levels, milestones, activity and medals. |
| [main](../src/main.rs) | Author CLI, resource audits and native Mac and iOS entry points. |
| [ui](../src/ui/mod.rs) | GPUI windows, actions, input state, navigation and the screens. [Tokens](DESIGN.md) own visual decisions. |

The [material helpers](../src/ui/material.rs) give the same visual roles to navigation, the current lesson, controls, recessed fields and floating panels in every palette. The [lesson dial](../src/ui/orbit.rs) caches its globe and paints a segment for each lesson from the current profile. [Medal artwork](../src/ui/insignia.rs) is cached by motif, tier and finish. The [collection and certificates](../src/ui/awards.rs) use the existing achievement and credential records. Opening or pinning a badge only changes the view.

The library has no GPUI imports. `--no-default-features` builds a standalone native CLI. File operations and native runtimes are still native dependencies. The interactive layer dispatches actions to the same module and grading code used by the CLI. A new edit or navigation invalidates an outstanding grade by generation number. A result from an earlier draft cannot grant XP to another lesson.

## Marketplace and client builds

[Hall Pass Marketplace](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/README.md) owns the source sections, package files and generated catalog. The initial nine paths include eight official subjects and Field Notes. A new Mac installation contains no course packages or bundled catalog. Its first launch opens Marketplace with an empty library.

For reproducible builds, `python3 -B scripts/marketplace.py setup` checks out the revision in [marketplace.lock](../marketplace.lock) under `.build/marketplace/` and sets the `marketplace` symlink. Treat this checkout as read-only. CI and the website build verify the pinned catalog and package hashes. The [Cloud projection](../scripts/marketplace.py) retains stable IDs, versions, exercise kinds, grading revisions, credit values and award labels so sync can process activity for uninstalled paths without embedding lessons in the Mac app.

To develop against a trusted editable checkout, run `python3 -B scripts/marketplace.py link ../hall-pass-marketplace`. Set `HALL_PASS_MARKETPLACE_DIR="$PWD/marketplace"` when launching a development client to select that source explicitly. The symlink alone leaves the running app on its normal feed. Learners need no checkout.

## Discovery and installation

1. The desktop client refreshes the [published index](https://raw.githubusercontent.com/SYMBaiEX/hall-pass-marketplace/published/catalog.github.json) at startup, every 15 minutes and on demand. A failed refresh leaves the last accepted listing for that source available. Browsing and refresh fetch metadata only.
2. **Install** and **Update** fetch the selected package. Published URLs pin one full Git commit. A local listing resolves to `packages/<id>.json` within the trusted checkout. The installer checks the size limit of 16 MiB, SHA-256, listing metadata, format, media, app compatibility and dependencies. Updates also check SemVer, stable IDs, project flags, exercise kinds and dependents.
3. Only the public Marketplace and an explicitly selected developer checkout can supply `org.hallpass.*` packages. Direct imports and custom remote feeds are restricted to community IDs. The client saves a receipt keyed by digest before atomically replacing the package. Imports using a synced community ID must match the pinned bytes or a trusted Marketplace receipt. Use a new ID for private forks. Reopening requires a matching receipt even after the catalog advances. Receipts detect file drift. They are unsigned and rely on a trusted publisher and local data directory.
4. The Mac client watches `Modules/` every two seconds for filename, size or modification changes. Invalid files appear in Marketplace. A broken direct replacement can keep its last working community snapshot while the source filename exists.
5. **Remove** deletes a verified official file and its receipt, or archives a community package. Progress, drafts and the sync queue survive removal. Reinstalling the same IDs restores access to that work.

A v1 single-file package borrows the manifest idea from the [VS Code extension format](https://code.visualstudio.com/api/references/extension-manifest) and self-contained content from [H5P](https://h5p.org/documentation/developers/h5p-specification). [Semantic Versioning](https://semver.org/) and [JSON Schema 2020-12](https://json-schema.org/draft/2020-12) keep authoring accessible. These are design references reviewed December 15, 2026. V1 has no package hooks, external media loads or arbitrary UI extensions.

## Local data and offline operation

Default storage is the platform's local data directory under `Hall Pass`. On macOS this is `~/Library/Application Support/Hall Pass`. `HALL_PASS_HOME` overrides it. Use one running app per profile. Local files are unencrypted.

| Path | Contents |
| --- | --- |
| `Modules/` | Installed packages. Community JSON files can also be imported or dropped here. |
| `LastGood/` | Validated community snapshots for direct replacements. |
| `Media/` | Local copies of recordings opened in the default player, named by content digest. |
| `Removed/` | Timestamped archives of removed community packages. |
| `appearance.json` | Atomic device preferences for the [theme, ambient light, typography, layout and dashboard](DESIGN.md). Existing large-text and motion choices stay in the profile. |
| `progress.json` | Atomically replaced local learner record. Saving pauses if loading fails. Back up the original before attempting recovery. |
| `cloud/cloud.sqlite3` | Cloud snapshots and pending changes partitioned by learner. |
| `MarketplaceReceipts/<sha256>.json` | Listing metadata for offline verification of official package bytes. |
| `registry/<digest>/catalog.json` | Last accepted catalog, scoped by URL or local checkout. |
| `registry-url.txt` | Optional community feed. `HALL_PASS_REGISTRY` overrides this file. An empty override selects the public Marketplace. |

`HALL_PASS_OFFLINE=1` blocks registry HTTP requests. You can still browse cached metadata, install from an explicitly linked local catalog, import community files and study installed paths. The Mac library belongs to the device’s `HALL_PASS_HOME`. Switching Cloud profiles shares the installed files while keeping learner state and pending changes separate. Installed packages carry examples, fixtures and media. MP4 and WAV attachments can be saved or opened in the default local player. Grading runs locally.

## Desktop presentation

The [Settings controller](../src/ui/appearance.rs) resolves the saved appearance into [semantic tokens](../src/ui/tokens.rs). The first palette, **Default**, uses the serialized key `default`. **Blue** keeps the original `hall` key, including in settings files saved before the redesign. Missing fields inherit the [appearance defaults](DESIGN.md). The GPUI component theme and the lesson renderer use the same palette. The [connected tab panel](../src/ui/surfaces.rs) derives its outline from the active tab’s measured bounds. The [artwork cache](../src/ui/artwork.rs) holds locally rendered subject illustrations by motif and texture setting. Changing settings leaves the lesson session mounted. Focus returns to the editor when Settings closes. A preference write failure reports a preview-only change without replacing progress. Course files have no access to appearance preferences.

The [window stage](../src/ui/ambient.rs) composites a cached foreground over two 320 px light textures. A stationary 384 px grain tile attenuates the fields at device pixel scale. Color and canvas changes release stale textures. The clock uses elapsed time, pauses in inactive or hidden windows and ignores long gaps. The app checks macOS Reduce Motion at launch and during its two-second file watch. Each theme stores only its ambient overrides under `backgrounds` in `appearance.json`.

The [sidebar](../src/ui/sidebar.rs) stores `sidebar_collapsed` with device preferences. Its width is deducted from the page viewport during the transition. The header and study bar use the whole window. Compact windows have their own temporary drawer state. The desktop dock collapses to a 62 px icon rail. The compact drawer leaves the tree after closing.

On macOS, [GPUI Kit controls](../src/ui/mac/kit.rs) dispatch existing Hall actions for the Home tabs, weekly goal and preferences. The window stage combines the learner’s Reduce Motion preference with macOS accessibility settings and passes the result to GPUI. The Settings panel reads the system value separately so it can explain when macOS keeps animations off.

[Mac motion](../src/ui/mac/motion.rs) samples the pinned Rune Motion springs in GPUI frames. Interrupting a sidebar transition carries the current position and velocity into the next movement. Panel reveals, Guide lettering and rewards use the same display clock. GPUI owns the window, renderer and input. The desktop feature enables Rune Motion only on macOS. A fresh Mac build needs access to the pinned Git revision before offline builds work.

On Mac, the [companion renderer](../src/ui/wisp/metal.m) writes moving portraits into pooled, transparent BGRA surfaces. The [Apple GPUI backend](../Vendor/gpui_platform_apple/README.md) holds each buffer until the window’s GPU read finishes. A pose usually changes the vertices alone, so Metal reuses the index buffer while the ordered mesh dimensions match. Still portraits can request pixels directly. If a surface cannot be shared, the renderer keeps the same Metal resolution by copying the image. A software retry uses the smaller live portrait budget.

On Home and Guide, the [portrait layer](../src/ui/wisp/overlay.rs) uses GPUI’s display callback and Metal renderer for just the expanded companion and its chart. The GPUI window retains layout, input and accessibility. Dragging, writing, reduced motion or a failed layer returns the portrait to the main scene. The [cape solver](../src/ui/wisp/rig.rs) groups independent stitches once, preserving the original order at each vertex across all three passes.

The [study bar](../src/ui/music.rs) saves a Spotify remote preference in `interface-plugins.json`. Playback state and track metadata stay in memory. On macOS the restored remote only requests local status. Keychain access waits for the music panel or library. On macOS an explicit selection starts a [JavaScript for Automation bridge](../src/ui/player.js) with a fixed bundle identifier and command. Native playback notifications wake a fresh status read even when the window is inactive. A slower timer backs up missed notifications. Play and Pause set explicit states. The player reflects the requested state immediately, serializes commands and reconciles the result with the selected Mac app. Switching clients or disconnecting invalidates outstanding responses. Transport uses the selected app’s own login. The [mini player](../src/ui/music/mini.rs) displays sampled times and stops advancing a stale position. Only the expanded player requests [artwork](../src/ui/music/cover.rs). Spotify artwork comes from approved image hosts over HTTPS. Apple Music supplies artwork through Apple Events. The image is discarded on track change or dismissal.

The [native playlist browser](../src/ui/music/playlist.rs) reads Apple Music library tracks and Spotify playlist items in pages of 20. Browsing and polling never launch the player. **Start in background** explicitly launches the selected app without asking macOS to activate it. Spotify’s native playTrack command can take focus, so new selections use the Spotify playback API targeted to one unrestricted computer matching the local Mac name. Ambiguous or missing devices stop the request. Selecting a row supplies the track offset and playlist context. Library search results send the track URI alone. The study bar, mini player and track list share the same playback state and only highlight a matching track ID. Clipboard access is limited to explicit paste and pin actions.

[Celebrations](../src/ui/celebration.rs) compare earned tiers immediately before and after a graded submission. They draw from the same medal artwork as the collection. Timers advance a list of new medals while the result keeps the full receipt. Progress and reward eligibility remain independent of animation and player state.

The [discovery index](../src/ui/discovery.rs) normalizes installed content at load and rebuilds when the library changes. [Find](../src/ui/finder.rs), Paths and Courses share the index. The [navigation controller](../src/ui/actions.rs) remembers page filters, result ranges and scroll offsets in memory. It keeps a maximum of 64 visits. Lesson steps share a history entry. Returning to a practice or study-plan lesson restores its queue.

[Practice](../tests/practice.rs) records the original study cursor before the first queue item. Leaving practice or reopening the app restores that route while keeping work and credit earned in practice. The dashboard then resolves the next unfinished lesson. Search and filter state stay with the corresponding browser page during the session. Resetting a draft to the starter clears its Started marker without clearing prior submissions.

## Lesson rendering

[The reader](../src/ui/lesson.rs) sends supported Markdown events to GPUI text runs or [the figure renderer](../src/ui/figure.rs). TeX is a string argument to a bundled MathJax function in a separate QuickJS context. The Rust Mermaid renderer handles a small subset of diagrams. Both produce SVG internally. Image resolution is disabled and rasterization uses local resources. The reader retains up to 24 figures and shows source text on failure. Figures and exercises use separate execution contexts. The lesson remains readable if the OS has no media player.

The optional `primer` travels with each lesson. The [study plan warm-up](../src/ui/dashboard.rs) presents an installed lesson’s worked example, exercise and hint. Opening a warm-up or revealing a hint leaves submission and credit records untouched.

The [section assembler](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/scripts/assemble.py) builds the Computer Science and General Education packages from their source sections. The client reads the same single-file v1 format for all paths. A contributor can review the [beginner audit](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/beginner-audit.tsv) alongside that source.

## Grading and credit

The editor offers one writable main file and read-only helper and test tabs. Helpers run in filename order in the same scope as the main program and tests. SQL creates a fresh database per dataset and runs the same query against each. Each additional result has a named separator. **Run** and **Submit** both evaluate the current draft and show its output. Comparisons indicate which output lines matched. They do not infer the number of logical test cases from line breaks.

Only submissions enter history. Failed submissions return to the review queue. Passing submissions earn XP once per namespaced exercise ID. Reviews advance through 1, 2, 4, 8, 16 and 30 days. Levels advance every 150 XP. The profile calendar counts submissions, while streaks use days with a pass. Course and project credit requires every lesson. Eligible modules grant a personal PDF certificate on completion. Results, solutions and certificates are available locally and are unsuitable for proctored assessment.

- **Python on iOS** runs in a disposable WebKit worker with bundled Pyodide. The [Rust bridge](../src/grade/ios_python.rs) passes source, tests and helper files to the shared web executor as data.
- **Python on Mac** uses bundled CPython in a separate macOS process under a deny-by-default profile via `sandbox-exec`. The process receives a cleared environment, restricted runtime reads, no network, CPU and wall-time budgets and bounded output. There is no hard Python memory quota. If isolation is unavailable, the runner fails closed.
- **JavaScript and TypeScript** run in a fresh QuickJS runtime with time and memory budgets and no Node, browser or file bindings. TypeScript uses the pinned compiler and ES5 declarations. No npm downloads occur.
- **SQLite** uses a fresh in-memory database with query limits, an authorizer and a time budget. Schema and learner query run locally.
- **Labs** model small systems with fixed rules and data. Their simplifications are part of each assignment. They never submit live transactions or connect to a cluster.

Validation never runs an imported program. Running or submitting a code lesson executes its authored helpers and tests. These resource controls are for local learning. Hosted, adversarial workloads would need separately isolated workers and enforceable resource quotas.

## Study plans, experiments and evidence

[The study plan](../src/study.rs) is an ordered view over stable sections, courses and module IDs. It filters its stages to installed content and uses the same lesson objects as path navigation. They have no separate copy of XP or review history. An empty library opens Marketplace. A named path or prior submission takes precedence. As long as the learner remains in the plan, resume can cross a boundary between installed modules. Choosing a lesson through the course catalog restores ordinary path navigation. [Coverage tests](../tests/study.rs) check membership, uniqueness, selected prerequisite edges and a restart at a boundary.

The [lab](../src/ui/notebook.rs) keeps one local source buffer per module and course. It copies helper file contents and learner code on request. Each run has a fresh interpreter, no assignment tests, no history event and no XP. The generation guard discards output from an earlier edit. Only the source persists. Outputs can be regenerated. These files stay separate from the assignment editor.

[Portfolio exercises](PORTFOLIO.md) run a deterministic length, paragraph and repetition check. Authors can tighten the word count for each assignment. The portable review API checks every rubric choice before allowing a submission. [The studio](../src/ui/portfolio.rs) clears rubric decisions on edits, requires a fresh review on return and leaves the learner draft intact when showing the model. Structural failures and incomplete reviews remain drafts. A reviewer cannot grant a second reward by revising a completed response.

[WorkSample](../src/portfolio.rs) freezes the task, module version, date, learner text and any rubric or helper files on a successful code or writing submission. The profile stores at most two versions for each credit key. Identical resubmissions are idempotent. If the latest matches the first again, only the first remains. These records are local and unencrypted. The Markdown export treats authored content as literal text and omits draft buffers, private notes and lab files. No answer is inferred from old credit. Re-submit a prior program to include it in an export.

## Portability and remaining publication work

The [GPUI site](https://gpui.rs/) reviewed December 15, 2026 lists native macOS, Linux and Windows, a WebAssembly demo and experimental iOS. This checkout pins [gpui_platform 0.3.0](https://docs.rs/gpui_platform/0.3.0/gpui_platform/). Hall Pass has a tested Apple Silicon macOS bundle. Linux and Windows require platform packaging, an isolated Python runner and native testing. The [browser workspace](../web-gpui/README.md) shares GPUI views and grading logic with the desktop application through WebAssembly.

The [iPhone and iPad target](../ios/README.md) starts the shared Rust workspace in a UIKit scene. A [local GPUI patch](../Vendor/gpui_platform_ios/README.md) connects AccessKit updates to the UIKit accessibility adapter. The [build phase](../ios/build.sh) packages the locked Marketplace alongside the executable. The iOS registry reads this catalog directly and installs selected paths in the app container.

The [browser workspace](../website/shell.js) keeps the installed ID list in browser storage scoped to the signed-in learner. The [offline worker](../website/offline-worker.js) handles selected material. Both clients can replay progress for paths outside the current library. Signing in or receiving a submission from another device never installs a course.

After a [Marketplace contribution](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/CONTRIBUTING.md) lands and the public index points to the new commit, link that revision and run `python3 -B scripts/marketplace.py update` in the client. This checks the published index against the linked catalog before advancing the lock. Review the lock change in a client PR to roll hosted content and the Cloud projection forward together.

## Optional Spotify lookup

The [native client](../src/ui/music/spotify.rs) opens Spotify authorization with a public client ID, a random state and a PKCE challenge. The [static callback](../music-auth/return.js) at `https://auth.hallpasslabs.com/spotify/callback` receives a short-lived authorization code and state in the request URL. Hosting infrastructure can see those parameters. The page removes the query from browser history and forwards only the expected fields to the waiting app on `127.0.0.1:51763`. There are no analytics or third-party scripts. The verifier stays in the app, which exchanges the code directly with Spotify. The [Keychain adapter](../src/ui/music/keychain.rs) saves only the refresh token in a non-synchronizing macOS Keychain item scoped to the public client ID and app data directory. Access tokens stay in memory. Selecting Spotify or opening its library or tracks reads the item in the background. Starting Hall Pass, studying offline and using Apple Music leave Keychain alone. Disconnecting the player drops the in-memory session and retains the saved sign-in. The first authenticated request renews access directly with Spotify. Concurrent requests share the renewal. A replacement refresh token updates the item. A temporary network failure leaves it intact. Sign-out, plugin removal or a rejected refresh grant removes the item. If Keychain storage fails, the app warns the learner and keeps the session in memory.

**Sign in with Spotify** requests `user-read-playback-state`, `user-modify-playback-state`, `playlist-read-private`, `playlist-read-collaborative` and `playlist-modify-private` for playlist browsing and private playlist editing. When the Mac app confirms a selected song, the browser can reopen its source playlist even if Spotify’s Web API reports another edition. The queue requires matching identifiers. Queue results expire after a minute or a song change. The public shelf requests Spotify metadata and thumbnails when the library opens. Local pins live in `study-playlists.json` and the plugin choice in `interface-plugins.json`.

Forks can supply their own public ID through `HALL_PASS_SPOTIFY_CLIENT_ID` or `spotify-client-id.txt` in the app data directory. Those builds use a direct loopback callback with a dynamic port. Follow [Spotify’s redirect rules](https://developer.spotify.com/personal/documentation/web-api/concepts/redirect_uri) and check [access tiers](https://developer.spotify.com/personal/documentation/web-api/concepts/access-tiers) before distribution. Never supply a client secret.
