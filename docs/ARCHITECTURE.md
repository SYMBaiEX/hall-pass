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
| [main](../src/main.rs) | Author CLI, resource audits and feature-gated desktop entry point. |
| [ui](../src/ui/mod.rs) | GPUI windows, actions, input state, navigation and the screens. [Tokens](DESIGN.md) own visual decisions. |

The [material helpers](../src/ui/material.rs) give the same visual roles to navigation, the current lesson, controls, recessed fields and floating panels in every palette. The [lesson dial](../src/ui/orbit.rs) caches its globe and paints a segment for each lesson from the current profile. [Medal artwork](../src/ui/insignia.rs) is cached by motif, tier and finish. The [collection and certificates](../src/ui/awards.rs) use the existing achievement and credential records. Opening or pinning a badge only changes the view.

The library has no GPUI imports. `--no-default-features` builds a standalone native CLI. File operations and native runtimes are still native dependencies. The interactive layer dispatches actions to the same module and grading code used by the CLI. A new edit or navigation invalidates an outstanding grade by generation number. A result from an earlier draft cannot grant XP to another lesson.

## Import and refresh

1. Scan bundled `modules/` and user `Modules/`, with a two-second background check for filenames, sizes and modification times. An unchanged file set needs no reparse. Reopen or re-import if an external copy preserved all three attributes.
2. Reject symlinks, files larger than 16 MiB, malformed input, incompatible format or app version and reserved community IDs. Validate embedded media before rendering. Isolate errors with their filenames in Marketplace.
3. Resolve module dependencies before exposing a module. Check dependents, stable IDs, project flags and exercise kinds on upgrades. A broken direct replacement can keep using the cached working version while its source filename exists. A deliberate removal unloads the module. Open work on a changed module returns to the dashboard.
4. Run the same validation for explicit installs and atomically persist accepted bytes. The app can archive a community module without deleting the learner record.
5. Use bundled catalog data by default. A configured GitHub source refreshes at startup, every 15 minutes and on demand. Store each source's last accepted catalog separately. A failed refresh keeps the previous listing available. Browsing never installs code. Installation checks a pinned GitHub commit, SHA-256, listing metadata and the module contract. A registry operator controls the listings and hashes. Install only from sources you trust.

A v1 single-file package borrows the manifest idea from the [VS Code extension format](https://code.visualstudio.com/api/references/extension-manifest) and self-contained content from [H5P](https://h5p.org/documentation/developers/h5p-specification). [Semantic Versioning](https://semver.org/) and [JSON Schema 2020-12](https://json-schema.org/draft/2020-12) keep authoring accessible. These are design references reviewed December 15, 2026. V1 has no package hooks, external media loads or arbitrary UI extensions.

## Local data and offline operation

Default storage is the platform's local data directory under `Hall Pass`. On macOS this is `~/Library/Application Support/Hall Pass`. `HALL_PASS_HOME` overrides it. Use one running app per profile. Local files are unencrypted.

| Path | Contents |
| --- | --- |
| `Modules/` | Live user packages. Drop JSON files here or use Import. |
| `LastGood/` | Validated snapshots for direct replacements. |
| `Media/` | Local copies of recordings opened in the default player, named by content digest. |
| `Removed/` | Timestamped packages removed through the UI. |
| `appearance.json` | Atomic device preferences for the [theme, ambient light, typography, layout and dashboard](DESIGN.md). Existing large-text and motion choices stay in the profile. |
| `progress.json` | Atomically replaced learner record. Saving pauses if loading fails. Back up the original before attempting recovery. |
| `catalog.json` | Cache of the local example catalog. |
| `registry/<digest>/catalog.json` | Validated metadata scoped by the configured URL. |
| `registry-url.txt` | Optional raw GitHub listing URL. `HALL_PASS_REGISTRY` takes precedence. An empty override selects bundled content. |

`HALL_PASS_OFFLINE=1` blocks registry downloads before HTTP client creation, skips automatic refresh and makes source clicks copy the link. With no configuration, the default library and marketplace are local. Opening an external reading or acquiring a previously uninstalled remote package requires connectivity. An installed package contains its lessons, examples, fixtures and media. MP4 and WAV attachments can be saved or opened on demand in the default local player. No online model, validator, RPC service, container daemon or cloud subscription participates in grading.

## Desktop presentation

The [Settings controller](../src/ui/appearance.rs) resolves the saved appearance into [semantic tokens](../src/ui/tokens.rs). The first palette, **Default**, uses the serialized key `default`. **Blue** keeps the original `hall` key, including in settings files saved before the redesign. Missing fields inherit the [appearance defaults](DESIGN.md). The GPUI component theme and the lesson renderer use the same palette. The [connected tab panel](../src/ui/surfaces.rs) derives its outline from the active tab’s measured bounds. The [artwork cache](../src/ui/artwork.rs) holds locally rendered subject illustrations by motif and texture setting. Changing settings leaves the lesson session mounted. Focus returns to the editor when Settings closes. A preference write failure reports a preview-only change without replacing progress. Course files have no access to appearance preferences.

The [window stage](../src/ui/ambient.rs) composites a cached foreground over two 320 px light textures. A stationary 384 px grain tile attenuates the fields at device pixel scale. Color and canvas changes release stale textures. The clock uses elapsed time, pauses in inactive or hidden windows and ignores long gaps. The app checks macOS Reduce Motion at launch and during its two-second file watch. Each theme stores only its ambient overrides under `backgrounds` in `appearance.json`.

The [sidebar](../src/ui/sidebar.rs) stores `sidebar_collapsed` with device preferences. Its width is deducted from the page viewport during the transition. The header and study bar use the whole window. Compact windows have their own temporary drawer state. At zero width the navigation elements leave the tree.

The [study bar](../src/ui/music.rs) saves a Spotify remote preference in `interface-plugins.json`. Playback state and track metadata stay in memory. On macOS the restored remote only requests local status. Keychain access waits for the music panel or library. On macOS an explicit selection starts a [JavaScript for Automation bridge](../src/ui/player.js) with a fixed bundle identifier and command. Native playback notifications wake a fresh status read even when the window is inactive. A slower timer backs up missed notifications. Play and Pause set explicit states. The player reflects the requested state immediately, serializes commands and reconciles the result with the selected Mac app. Switching clients or disconnecting invalidates outstanding responses. Transport uses the selected app’s own login. The [mini player](../src/ui/music/mini.rs) displays sampled times and stops advancing a stale position. Only the expanded player requests [artwork](../src/ui/music/cover.rs). Spotify artwork comes from approved image hosts over HTTPS. Apple Music supplies artwork through Apple Events. The image is discarded on track change or dismissal.

The [native playlist browser](../src/ui/music/playlist.rs) reads Apple Music library tracks and Spotify playlist items in pages of 20. Browsing and polling never launch the player. **Start in background** explicitly launches the selected app without asking macOS to activate it. Spotify’s native playTrack command can take focus, so new selections use the Spotify playback API targeted to one unrestricted computer matching the local Mac name. Ambiguous or missing devices stop the request. Selecting a row supplies the track offset and playlist context. Library search results send the track URI alone. The study bar, mini player and track list share the same playback state and only highlight a matching track ID. Clipboard access is limited to explicit paste and pin actions.

[Celebrations](../src/ui/celebration.rs) compare earned tiers immediately before and after a graded submission. They draw from the same medal artwork as the collection. Timers advance a list of new medals while the result keeps the full receipt. Progress and reward eligibility remain independent of animation and player state.

The [discovery index](../src/ui/discovery.rs) normalizes installed content at load and rebuilds when the library changes. [Find](../src/ui/finder.rs), Paths and Courses share the index. The [navigation controller](../src/ui/actions.rs) remembers page filters, result ranges and scroll offsets in memory. It keeps a maximum of 64 visits. Lesson steps share a history entry. Returning to a practice or study-plan lesson restores its queue.

[Practice](../tests/practice.rs) records the original study cursor before the first queue item. Leaving practice or reopening the app restores that route while keeping work and credit earned in practice. The dashboard then resolves the next unfinished lesson. Search and filter state stay with the corresponding browser page during the session. Resetting a draft to the starter clears its Started marker without clearing prior submissions.

## Lesson rendering

[The reader](../src/ui/lesson.rs) sends supported Markdown events to GPUI text runs or [the figure renderer](../src/ui/figure.rs). TeX is a string argument to a bundled MathJax function in a separate QuickJS context. The Rust Mermaid renderer handles a small subset of diagrams. Both produce SVG internally. Image resolution is disabled and rasterization uses local resources. The reader retains up to 24 figures and shows source text on failure. Figures and exercises use separate execution contexts. The lesson remains readable if the OS has no media player.

The lesson’s optional `primer` is part of its offline v1 package. The study plan’s [ungraded warm-ups](../curriculum/bridges.json) and [guide](../curriculum/STUDY.md) are compiled into the desktop client. Their controls change display state only. These activities have no submission or credit keys. Tests compare the ordered study route with the [beginner audit](../curriculum/beginner-audit.tsv).

The section assembler is a contributor tool. It emits the same v1 packages accepted by local import. Raw fragments and the curriculum inventory do not participate in learner discovery.

## Grading and credit

The editor offers one writable main file and read-only helper and test tabs. Helpers run in filename order in the same scope as the main program and tests. SQL creates a fresh database per dataset and runs the same query against each. Each additional result has a named separator. **Run** and **Submit** both evaluate the current draft and show its output. Comparisons indicate which output lines matched. They do not infer the number of logical test cases from line breaks.

Only submissions enter history. Failed submissions return to the review queue. Passing submissions earn XP once per namespaced exercise ID. Reviews advance through 1, 2, 4, 8, 16 and 30 days. Levels advance every 150 XP. The profile calendar counts submissions, while streaks use days with a pass. Course and project credit requires every lesson. Eligible modules grant a personal PDF certificate on completion. Results, solutions and certificates are available locally and are unsuitable for proctored assessment.

- **Python** uses bundled CPython in a separate macOS process under a deny-by-default profile via `sandbox-exec`. The process receives a cleared environment, restricted runtime reads, no network, CPU and wall-time budgets and bounded output. There is no hard Python memory quota. If isolation is unavailable, the runner fails closed.
- **JavaScript and TypeScript** run in a fresh QuickJS runtime with time and memory budgets and no Node, browser or file bindings. TypeScript uses the pinned compiler and ES5 declarations. No npm downloads occur.
- **SQLite** uses a fresh in-memory database with query limits, an authorizer and a time budget. Schema and learner query run locally.
- **Labs** model small systems with fixed rules and data. Their simplifications are part of each assignment. They never submit live transactions or connect to a cluster.

Validation never runs an imported program. Running or submitting a code lesson executes its authored helpers and tests. These resource controls are for local learning. Hosted, adversarial workloads would need separately isolated workers and enforceable resource quotas.

## Study plans, experiments and evidence

[The study plan](../src/study.rs) is an ordered view over stable sections, courses and module IDs. Its 12 stages point at the same lesson objects used by path navigation. They have no separate copy of XP or review history. Fresh learners start with quantitative reasoning. A named path or prior submission takes precedence. As long as the learner remains in the plan, resume can cross a module boundary. Choosing a lesson through the course catalog restores ordinary path navigation. [Coverage tests](../tests/study.rs) check membership, uniqueness, selected prerequisite edges and a restart at a boundary.

The [lab](../src/ui/notebook.rs) keeps one local source buffer per module and course. It copies helper file contents and learner code on request. Each run has a fresh interpreter, no assignment tests, no history event and no XP. The generation guard discards output from an earlier edit. Only the source persists. Outputs can be regenerated. These files stay separate from the assignment editor.

[Portfolio exercises](PORTFOLIO.md) run a deterministic length, paragraph and repetition check. Authors can tighten the word count for each assignment. The portable review API checks every rubric choice before allowing a submission. [The studio](../src/ui/portfolio.rs) clears rubric decisions on edits, requires a fresh review on return and leaves the learner draft intact when showing the model. Structural failures and incomplete reviews remain drafts. A reviewer cannot grant a second reward by revising a completed response.

[WorkSample](../src/portfolio.rs) freezes the task, module version, date, learner text and any rubric or helper files on a successful code or writing submission. The profile stores at most two versions for each credit key. Identical resubmissions are idempotent. If the latest matches the first again, only the first remains. These records are local and unencrypted. The Markdown export treats authored content as literal text and omits draft buffers, private notes and lab files. No answer is inferred from old credit. Re-submit a prior program to include it in an export.

## Portability and remaining publication work

The [GPUI site](https://gpui.rs/) reviewed December 15, 2026 lists native macOS, Linux and Windows, a WebAssembly demo and experimental iOS. This checkout pins [gpui_platform 0.3.0](https://docs.rs/gpui_platform/0.3.0/gpui_platform/). Hall Pass has a tested Apple Silicon macOS bundle. Linux and Windows require platform packaging, an isolated Python runner and native testing. The [browser workspace](../web-gpui/README.md) shares GPUI views and grading logic with the desktop application through WebAssembly. The iOS application has not been delivered.

For a browser client, reuse the schema, stable keys, practice and scoring rules. Provide IndexedDB storage, browser fetch and asset handling, and a worker or isolated service through `grade::evaluate_with`. A hosted account system would need opt-in sync and conflict resolution for submissions, notes and drafts. Keep local progress usable independently of login.

Follow the [registry release guide](../registry/README.md) to put the registry folder in its own repo, configure required PR reviews, validate changes, generate a commit-pinned release catalog and test live downloads. The local example and validators run today. Public hosting, reviewed release automation, identity, code signing for distribution and notarization remain separate release tasks.

## Optional Spotify lookup

The [native client](../src/ui/music/spotify.rs) opens Spotify authorization with a public client ID, a random state and a PKCE challenge. The [static callback](../music-auth/return.js) at `https://auth.hallpasslabs.com/spotify/callback` receives a short-lived authorization code and state in the request URL. Hosting infrastructure can see those parameters. The page removes the query from browser history and forwards only the expected fields to the waiting app on `127.0.0.1:51763`. There are no analytics or third-party scripts. The verifier stays in the app, which exchanges the code directly with Spotify. The [Keychain adapter](../src/ui/music/keychain.rs) saves only the refresh token in a non-synchronizing macOS Keychain item scoped to the public client ID and app data directory. Access tokens stay in memory. Selecting Spotify or opening its library or tracks reads the item in the background. Starting Hall Pass, studying offline and using Apple Music leave Keychain alone. Disconnecting the player drops the in-memory session and retains the saved sign-in. The first authenticated request renews access directly with Spotify. Concurrent requests share the renewal. A replacement refresh token updates the item. A temporary network failure leaves it intact. Sign-out, plugin removal or a rejected refresh grant removes the item. If Keychain storage fails, the app warns the learner and keeps the session in memory.

**Sign in with Spotify** requests `user-read-playback-state`, `user-modify-playback-state`, `playlist-read-private`, `playlist-read-collaborative` and `playlist-modify-private` for playlist browsing and private playlist editing. When the Mac app confirms a selected song, the browser can reopen its source playlist even if Spotify’s Web API reports another edition. The queue requires matching identifiers. Queue results expire after a minute or a song change. The public shelf requests Spotify metadata and thumbnails when the library opens. Local pins live in `study-playlists.json` and the plugin choice in `interface-plugins.json`.

Forks can supply their own public ID through `HALL_PASS_SPOTIFY_CLIENT_ID` or `spotify-client-id.txt` in the app data directory. Those builds use a direct loopback callback with a dynamic port. Follow [Spotify’s redirect rules](https://developer.spotify.com/personal/documentation/web-api/concepts/redirect_uri) and check [access tiers](https://developer.spotify.com/personal/documentation/web-api/concepts/access-tiers) before distribution. Never supply a client secret.
