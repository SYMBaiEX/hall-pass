# Hall Pass

**Your hall pass to knowledge.** From Python to poetry, choose a learning path with Wisp or one of five other study companions. Create your own course around a question you want to answer.

[![Watch Learn with Wisp, the one-minute Hall Pass launch film](website/films/learn-with-wisp.jpg)](https://hallpasslabs.com/#watch)

[Watch on YouTube](https://www.youtube.com/watch?v=E3wgwAXLH1A) · [Watch with transcript](https://hallpasslabs.com/#watch) · [Try the lesson without an account](https://hallpasslabs.com/sample-lesson) · [Explore the paths](https://hallpasslabs.com/paths) · [Film credits](website/orbit/credits.txt)

Try a question before you choose a course. Pump water out of a tank, compare weather forecasts, draw a flower or work out a search strategy. Choose from nine paths and 927 lessons in [Hall Pass Marketplace](https://github.com/SYMBaiEX/hall-pass-marketplace). Install just the paths you want, then study offline without an account or API key.

**[Get Hall Pass for Mac, Windows or Linux](https://hallpasslabs.com/install)** · [Release files and checksums](https://github.com/SYMBaiEX/hall-pass/releases/tag/v0.1.34)

**iPhone and iPad** · [Build the native app from source](ios/README.md) for iOS or iPadOS 17 or later. It shares the desktop GPUI workspace and includes the Marketplace for offline study from the first launch. [Compare desktop, mobile and browser features](docs/APP-PARITY.md).

![The current lesson and chapter list on Mac](docs/experience/evidence/after-home.png)

[Explore the redesign and test evidence](docs/experience/README.md) · [Rehearse an assignment with fictional learners](classroom/README.md)

[Browser dashboard](docs/DESIGN.md#study-in-a-browser) · [Visit Hall Pass](https://hallpasslabs.com/) · [Run the web pilot](platform/README.md) · [Watch a study session](docs/screens/interactions.mp4) · [Explore the workspace](docs/screens/code.png) · [Customize Hall Pass](docs/DESIGN.md) · [Before and after](docs/GALLERY.md)

[Production readiness and prioritized work](docs/PRODUCTION-READINESS.md) · [Performance measurements and release evidence](docs/PRODUCTION-EVIDENCE.md)

## Start learning

| Platform | Download | First session |
| --- | --- | --- |
| Mac with Apple silicon | [Notarized DMG](https://github.com/SYMBaiEX/hall-pass/releases/latest/download/Hall-Pass-macOS-arm64.dmg) | Open a sample immediately. Go online to install a path, then work offline. |
| Windows x64 with Direct3D 11 | [Portable ZIP](https://github.com/SYMBaiEX/hall-pass/releases/download/v0.1.34/Hall-Pass-0.1.34-windows-x86_64.zip) | Extract the whole folder and open `Hall Pass.exe`. |
| Linux x86_64 with Vulkan, targeting Ubuntu 24.04 | [Portable archive](https://github.com/SYMBaiEX/hall-pass/releases/download/v0.1.34/Hall-Pass-0.1.34-linux-x86_64.tar.gz) | Extract the whole folder, open `Hall-Pass` and run `./hall-pass`. |

Windows and Linux are **unsigned previews**. Follow the [verification and setup steps](https://hallpasslabs.com/install), keep the bundled folders together and download updates manually. Start offline on a fresh setup to install any of the nine bundled paths. If Explore has already found a newer version, reconnect to install it. Installed lessons work offline. Work stays on your device. For cross-device study, optional [Hall Pass Cloud](https://hallpasslabs.com/pricing) syncs eligible progress and compatible drafts between the Mac and browser.

On Mac, open the DMG in Downloads and drag **Hall Pass** onto **Applications**. Eject the disk in Finder, then launch Hall Pass from Applications. If you’re updating, quit Hall Pass first and choose **Replace** when prompted. Your installed modules, drafts and progress stay on your Mac. If you used a bundled path in a previous version, install that path from Explore to reopen your work.

![Hall Pass installer in Finder](docs/screens/installer.png)

**Updates.** If you have 0.1.16 or earlier, install the new DMG once. Starting with 0.1.17, the official build checks GitHub daily on macOS 12 or later and installs downloaded updates on quit. Use **Hall Pass → Check for Updates…** or change your preferences in **Settings → Workspace**. On macOS 11, use the DMG for future versions. Source builds and `HALL_PASS_OFFLINE=1` skip Sparkle.

### Your first lesson

In Hall Pass 0.1.34, **Explore** opens the Marketplace. Older releases may call this **Marketplace**.

On Mac, open a lesson with a guided question, read its explanation and step through the worked example. Check your answer privately, then submit when ready to record practice. Explore the local [Course workshop](docs/experience/MAC-STUDIO.md) to author and preview a lesson.

1. Open **Explore** and try a question, or scroll to **All paths**, choose a path and select **Install**. Try **Field Notes** for a short course or **Computer Science** for a longer sequence. Each install includes the courses and projects in that path. The [self-study guide](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/STUDY.md) suggests starting points and a five-hour week.
2. Start a subject in **My paths** or follow the combined **Study plan**. Each passing submission unlocks the next lesson. You can browse future syllabi and revisit completed work. Checking an answer alone does not unlock the next lesson. Select the **gear** to adjust reading size. Save a bookmark or write a private note.
3. Read the example, then try the assignment. **Check answer** or **Run** checks the current draft. **Submit** checks it again and saves the attempt. The first passing submission earns XP. You can retry freely. To check, press **⌘ Return** on Mac or **Ctrl+Enter** on Windows and Linux. Hold **Shift** with the same shortcut to submit.
4. Open **[Guide](docs/screens/guide-page.png)** to ask what to study next or take a quick quiz. On your first Mac visit, select **Start with Wisp** or choose and name another companion. On Mac, you can enable [ChatGPT replies](docs/GUIDE-INTEGRATION.md) in **Settings → Chat → ChatGPT via Codex**. The initial chat model is GPT-6 Luna. Search for **Practice** with the magnifying glass to revisit missed exercises, review work due today or filter by topic. Your avatar opens **Profile** with the activity calendar, completed courses and projects. In **Achievements**, select a medal to [keep its requirements open](docs/screens/pinned.png). Choose [Certificates](docs/screens/certificates.png) to save a PDF or open an unfinished path.
5. Return to **Explore** to add, update or remove paths. Removing a path preserves your work. **New module** saves a starter to edit. **Import module** checks a local JSON package. **Modules folder** opens the watched directory.

[Paths](docs/screens/paths.png) · [Courses](docs/screens/courses.png) · [Practice](docs/screens/practice.png) · [Settings](docs/screens/settings.png) · [Results](docs/screens/results.png) · [Level up](docs/screens/level-up.png) · [Profile](docs/screens/profile.png) · [Achievements](docs/screens/awards.png) · [Marketplace](docs/screens/market.png)

## Study in your chat

[Connect Hall Pass via MCP](https://hallpasslabs.com/connect-mcp) to search the public curriculum, try an exercise or explore the paths. For example, ask “Use Hall Pass to try 24 circles at 14 degrees. Give me a hint and a link to my drawing.” Open [the same worksheet](https://hallpasslabs.com/sample-lesson?circles=24&angle=14#demo) to experiment.

The read-only Streamable HTTP endpoint is `https://hallpasslabs.com/mcp`. No sign-in or API key is needed. The tools cannot read or change your account or progress. See the [local server instructions](website/mcp/README.md) for offline use.

## Find your next lesson

Use the upper-left panel button or **⌥⌘S** (**Ctrl+Alt+S** elsewhere) to hide the entire sidebar. The [wider workspace](docs/screens/sidebar-collapsed.png) keeps the reopen button and magnifying glass together. Hall Pass remembers your choice. In a small window, the same button opens a [temporary drawer](docs/screens/sidebar-drawer.png). Press **Escape** to close it.

Press **⌘K** (**Ctrl+K** elsewhere) or use the magnifying glass in the header. Type a topic such as `binary search` in [Find](docs/screens/finder.png). Use ↑ and ↓ to choose a result, **Return** to open it or **Escape** to return to your work. The finder also opens pages such as Practice and Profile.

- [Paths](docs/screens/paths.png) shows each subject’s starting point or your progress. Choose a path to follow its sequence. **CS & AI study plan** combines subjects into a guided route.
- [Courses](docs/screens/courses.png) starts with the first course from each installed path. Narrow the list by path, progress or project type. Choose the course title to read the syllabus, or **Start** or **Continue** to go straight to work. A [lesson match](docs/screens/course-search.png) has its own **Open lesson** button.
- [Practice](docs/screens/practice.png) keeps the full filtered queue available to **Next**. The page menu jumps to any group of eight. Use **⌘F** (**Ctrl+F**) to focus the current list’s search field and **⌘[** (**Alt+Left**) to go back.

## Plan your week

On the dashboard, select **Set goal** and choose one to seven study days. Every submitted attempt counts toward that goal. A streak still requires a passing submission. The [profile](docs/screens/profile.png) also lets you save a private practice file and import missing notes, bookmarks and drafts. Imported work never changes your grades or awards.

The optional [local study desk](platform/README.md) brings a practice file into a browser, lets you compare selected records across sessions and rehearses teacher feedback with fictional accounts. The [public sample lesson](https://hallpasslabs.com/sample-lesson) needs no account. The hosted browser library uses Hall Pass Cloud sign-in. The local desk has separate rehearsal accounts. Mac, iPhone and iPad support offline study without an account. Open the [interactive roadmap](docs/roadmap.html) locally or read the [storage measurements](docs/STORAGE.md) for the pilot boundaries.

## Track your progress

![Achievements showing the next goal for each of nine medal families](docs/screens/awards.png)

Each row of five medals goes from Bronze to Master. Read the next goal above the medals, then point to or select any tier to see how much remains. Checks mark earned medals. You can also open **Certificates** directly from **Find**.

Pass every exercise in an eligible path to earn a certificate. Check your display name before you share it. On Mac, choose **Preview** and **Save PDF**. On iPhone and iPad, use the share sheet to save or send the PDF. In the browser, open [Certificates](https://hallpasslabs.com/certificates), choose your completed path and select **Print / Save PDF**. The single-page record shows your name, the path edition and completion date. It documents self-reported practice and carries no academic credit.

[See all 45 designs](docs/screens/medals.png) · [Compare the old and new collection](docs/GALLERY.md#the-latest-changes)

**Daily stars.** Pass three different lessons in a day to fill all three stars on your dashboard. Reviewing a lesson you passed earlier counts, even if you have already earned its XP. Running code or repeating the same lesson on the same day adds no extra stars. You can earn stars offline. When you sign in, [cloud sync](docs/CLOUD.md) carries eligible review dates to your other devices.

**Companions and weekly quests.** Open Achievements on Mac or in the web workspace. Select any of the eight crests to see how many different lessons you need for that rank. Switch guides whenever you like. All six share your progress.

Each Monday starts a new set of goals. Study on three days, earn six daily stars, and return to a lesson you passed on an earlier day. One successful review can advance all three goals. Select a medal to see its requirements and what you have left to do.

[Watch a lesson earn medals and XP](docs/screens/rewards.mp4). The study bar shows each new medal, its tier and what you did to earn it. You can keep working while it plays. Look in the lesson results to read the details again. **Settings → Workspace → Reduce motion** keeps the feedback still.

## Listen while you study

The bottom bar shows today’s XP and your streak. Wider windows also show lessons passed today and how much XP you need for the next level.

On Windows and Linux, choose a web player to open it in your browser. On iPhone and iPad, links open the music app or its web player. The following playback controls are for Mac.

1. On macOS, open [Study music](docs/screens/music.png) at the lower left and choose **Spotify** or **Apple Music**. Choosing Spotify or starting a song from its library remembers that player on this Mac. Next launch, the study bar reads the current song without opening Spotify or starting playback. Choosing Apple Music, disconnecting or removing Study music clears that preference. If the app is closed, choose **Start in background**.
2. Allow Hall Pass to control that app if macOS asks. You can change this later under **System Settings → Privacy & Security → Automation**.
3. Select the song in the bottom bar to open the [mini player](docs/screens/music-player.png). Hover over the cover or Tab to the controls to pause, resume or skip. When paused, the controls stay visible. Select the service name to switch players or **Disconnect**. Disconnecting leaves your music running.

### Browse playlists

Select the disc icon for [Study playlists](docs/screens/narrow-moods.png). Choose Flow State, Peaceful Piano, Deep Focus or Intense Studying. The Flow State row opens inside Hall Pass. Only **Add our playlist in Spotify** opens [Hall Pass: Flow State](https://open.spotify.com/playlist/5DFfo2cy4jdgz6F6RZuOJy) in Spotify for you to save. **Pin from clipboard** adds a public playlist to this Mac.

Choose **Spotify library** or expand the mini player to open the [music library](docs/screens/music-library.png). **Sign in with Spotify** opens Spotify’s authorization page. Approved accounts can browse saved playlists, search for tracks, create a private playlist, add search results to the latest playlist they created and copy links. Spotify controls access to shared links. Starting a new selection requires Spotify Premium and playback permission. Hall Pass targets Spotify on this Mac only. Pause, resume and skip use the running Mac app without a separate library sign-in. The registered app currently uses [Spotify’s limited Personal tier](https://developer.spotify.com/personal/documentation/web-api/concepts/access-tiers).

**View current playlist** shows [Apple Music tracks](docs/screens/music-playlist.png) or asks Spotify to identify the playlist. Open [a Spotify playlist](docs/screens/spotify-tracks.png) and sign in to see available tracks. Select a song to play it in context or use **Play playlist**. Select the current song again to pause or resume. The track list, mini player and study bar control one Spotify for Mac session. One Spotify library sign-in works across these views and survives restarts on this Mac. If Spotify withholds a list, you can still try playing the playlist. **Up next** only appears for a recent queue matching the current song. See [Spotify sign-in and privacy](docs/ARCHITECTURE.md#optional-spotify-lookup).

To remove or restore the built-in music plugin, open [Settings → Workspace → Interface plugins](docs/screens/workspace-settings.png). Removing it disconnects the player and keeps your pinned links and study stats.

Hall Pass stores only the Spotify refresh token in the local macOS Keychain. **Disconnect player** stops the remote and keeps your sign-in. Choose **Spotify library → Sign out** or remove the plugin to delete the saved sign-in. If Keychain access is denied, the app can only keep a new sign-in until you quit. Hall Pass never writes music credentials or listening history into your profile. Music services may need a subscription or internet access. Lessons still work offline.

## Set up your workspace

Hall Pass adapts to [small windows and wide screens](docs/LAYOUT.md) down to 480 × 440. Below 900 pixels wide, switch between the lesson and your work using the tabs. Open **Results** after a run to compare expected and actual values.

Hall Pass opens in **Default** on a fresh install. The [lesson dial](docs/screens/progress.png) tracks your place in the current course. Each arc represents one lesson. The ring marks your current lesson and thicker arcs show what you’ve completed. Switch between **Chapters**, **Path overview** and **Rewards** below the current lesson. The numbered shortcuts open nearby lessons. In a coding exercise, switch between your file, the tests and the results without losing your draft.

![A Python exercise with the lesson, formula, source file and Run and Submit controls](docs/screens/code.png)

The default background uses fine grain and slowly moving silver light. [Watch the 20-second recording](docs/screens/ambient.mp4) or open **Settings → [Ambient](docs/screens/ambient.png)**. Choose a color, including Bronze, adjust brightness and speed, or turn off the animation while keeping the texture. Each theme remembers its own choices.

To use the original navy and gold interface, open the **gear** or press **⌘,** and choose **Colors → [Blue](docs/screens/blue.png)**. Hall Pass keeps your saved theme when you upgrade. All seven themes support custom accents, typography, spacing, corner shape and motion preferences. [Settings](docs/DESIGN.md) also control pane order and dashboard details. **Reset defaults** returns to **Default** and keeps your work.

If you’re new to programming, open the [warm-up](docs/screens/warmup.png) under the first lesson on the dashboard. Try the question, then reveal the answer. Each stage has one. The [beginner review](docs/audit/access.md) covers all 751 lessons in order. It added 465 optional **First principles** explanations. Use **Settings → Workspace** to choose whether they open automatically.

## Curriculum

The eight official paths below are each a separate install. **Field Notes** adds one community course, one project and eight lessons. The [Marketplace guide](docs/MARKETPLACE.md) explains how the two repositories work together.

| Path | Courses | Projects | Lessons |
| --- | ---: | ---: | ---: |
| [Blockchain Engineering](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/Courses/ledger-sources.md) | 7 | 3 | 117 |
| [Artificial Intelligence](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/Courses/science-sources.md) | 5 | 4 | 72 |
| [Quantum Computing](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/Courses/science-sources.md) | 4 | 3 | 51 |
| [Full-Stack Development](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/Courses/stack-sources.md) | 13 | 4 | 151 |
| [Vibe Coding](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/Courses/agentic-sources.md#vibe-coding) | 1 | 1 | 22 |
| [Agentic Engineering](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/Courses/agentic-sources.md#agentic-engineering) | 2 | 1 | 40 |
| [Computer Science](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/README.md#computer-science) | 20 | 19 | 304 |
| [General Education](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/README.md#general-education) | 12 | 11 | 162 |
| **Total** | **64** | **46** | **919** |

The eight paths contain 919 lessons, including 315 coding assignments, 31 written assessments and 23 interactive simulations. There are 29 guided and 17 independent projects. All examples, tasks, tests, hints and solutions work locally. Source links are optional. The dated reading notes separate proposals, experiments, client releases and protocol activations. The [roadmap used for the Python and TypeScript sequence](https://github.com/bootdotdev/curriculum/blob/main/paths/backend.md) is optional background. Hall Pass has its own lessons, projects, exercises and illustrations.

**Computer Science** begins with early calculating tools and basic programs. Learn to prove an algorithm correct, simulate a machine, repair a storage system and check a gradient by hand. The final project, Dawn Dispatch, asks you to build a small bike-share application, compare it with a simple rule on unseen days and defend your release decision.

**General Education** starts with ratios and interpreting evidence. Test an oscillator model, quantify watershed uncertainty, compare historical accounts, revise a literary argument, defend a public budget and design a performance. Sources and data for each assignment are included. The native reader displays Markdown, mathematical notation and Mermaid diagrams. The search video, interval exercise and rhythm study open in a local media player and include written equivalents.

**Python lab** gives each course or project a private scratch file. **Writing studio** checks draft structure and asks you to assess each rubric item against your evidence. The app cannot judge the correctness of a proof or the strength of an essay. **Profile → Export portfolio** saves a Markdown file of your first and latest successful programs and self-reviewed writing. Hall Pass certificates record personal completion and carry no academic credit.

[Study plan](docs/screens/plan.png) · [Python lab](docs/screens/notebook.png) · [Writing](docs/screens/writing.png) · [Self-review](docs/screens/rubric.png)

[Curriculum map and depth gaps](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/README.md) · [Lesson inventory](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/inventory.tsv) · [Beginner audit](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/beginner-audit.tsv) · [Depth audit](docs/audit/depth.md) · [Test evidence](docs/VERIFICATION.md)

**Vibe Coding** starts with a planetarium booking request. Edit a prompt, check a proposed patch and build a booking preview. **Agentic Engineering** follows a field observation from a tool call through a controller to human review. It assumes familiarity with JavaScript and attention. Both paths use scripted responses and local data so learners can reproduce every step without a model or API key. They appear in **Paths** and in the **AI** filter under **Courses** and **Practice**.

## Keep your work

On macOS, quit Hall Pass and copy `~/Library/Application Support/Hall Pass` to back up or move your profile. Restore this folder before reopening the app. This preserves display preferences, community modules, portfolio submissions, lab files, drafts, notes, bookmarks, XP, review history, medals and certificate records. The folder contains plain local files. Keep private notes out of shared module packages.

Mac refreshes the Marketplace index over HTTPS. Installations belong to the local Hall Pass data folder. In a browser, choose paths separately for each signed-in account and download them for offline use when needed. Cloud sync keeps your progress independent of those choices. `HALL_PASS_OFFLINE=1` disables catalog HTTP requests and copies citation links for later use. See [architecture and data storage](docs/ARCHITECTURE.md).

## Build from source

On ARM64 macOS, install a current stable Rust toolchain, Python 3.10+, Git and Apple Command Line Tools. This build was tested with Rust 1.100.1. The first build needs the Cargo dependencies and the pinned Python archive. After the build cache is populated, `CARGO_NET_OFFLINE=true` can be used for rebuilds.

```sh
python3 -B scripts/marketplace.py setup
./scripts/package.sh
open "dist/Hall Pass.app"
```

The script checks the Python archive digest, builds the desktop client, verifies the linked Marketplace, signs the app locally, checks that the library starts empty and tests the reference solutions against the external packages. Use the [Mac release guide](docs/MAC-RELEASE.md) for Developer ID signing and notarization with `npm run mac:release`. See [verification](docs/VERIFICATION.md) for separate release and GPUI tests.

For iPhone and iPad, follow the [native iOS build guide](ios/README.md). The Xcode project builds the shared Rust and GPUI workspace with an offline Marketplace and Python runtime.

## Author a course

In the Mac source build, press **⌘K** and search for **Course workshop**. Start with a working example, preview it as a learner and save an unfinished draft or export an installable module. See the [Mac walkthrough](docs/experience/MAC-STUDIO.md).

Use the [authoring guide](docs/AUTHORING.md), [starter](templates/starter.json), [schema](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/schemas/module.schema.json) and [complete example](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/packages/edu.fieldnotes.json). Drop a valid file into the Modules folder while Hall Pass is running. The same parser and grader handle community and official paths. For online curriculum research, use the optional [Exa source discovery command](docs/AUTHORING.md#discover-sources-with-exa).

The executable doubles as a CLI. To build only the CLI with no GPUI dependency, use the commands below. That build shares the same output filename as the desktop binary. Re-run the packaging script to build the app again.

```sh
cargo build --release --locked --no-default-features
target/release/hall-pass validate templates/starter.json
target/release/hall-pass check-registry marketplace/catalog.json
```

Open course and lesson pull requests in [Hall Pass Marketplace](https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/CONTRIBUTING.md). To preview local edits, run `python3 -B scripts/marketplace.py link ../hall-pass-marketplace` and launch with `HALL_PASS_MARKETPLACE_DIR="$PWD/marketplace" cargo run --release`. See [build and publication](docs/MARKETPLACE.md) for the checkout, release and verification steps.

## Contribute

- [Architecture and platform limits](docs/ARCHITECTURE.md)
- [Try the local classroom pilot](classroom/README.md) with a teacher and two fictional learners. Run `python3 -B -m classroom.server` from this checkout to assign an existing task, preview work, return feedback and compare revisions.
- [Academic experience audit and roadmap](docs/ACADEMIC-EXPERIENCE.md)
- [Design tokens and components](docs/DESIGN.md)
- [Test procedure and learning-loop audit](docs/VERIFICATION.md)
- [MIT license](LICENSE) and [third-party notices](THIRD_PARTY.md)
