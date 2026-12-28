# Hall Pass Labs

Hosted learners enter the [GPUI study desk](../web-gpui/README.md) at `/dashboard`. It uses the checked-in WebAssembly build under `website/gpui/`. Both `/dashboard` and `/workspace` serve the same authenticated document. With no installed paths, learners open Marketplace. Without WebGPU, learners with installed paths go to `/curriculum` or the current lesson in the standard reader. The reader is also reachable by keyboard from the workspace.

For SpacetimeAuth and cross-device sync, follow the [cloud setup guide](../docs/CLOUD.md). Run `npm run cloud:dev` from the repository root and open [the portal](http://127.0.0.1:7402/). The [classroom pilot](../platform/README.md) on port 7401 uses separate accounts.

- `website/public/` contains the [landing page](../docs/screens/web-home.png), interactive flower exercise, pricing and privacy pages, and selected screenshots. The build replaces this directory to remove stale course files.
- `website/.study/` contains the lesson index, individual exercises, desktop tour, screenshots and test fixtures. Keep it outside any public file server. The local Rust service checks the session before sending study pages or data.
- The Vercel build generates a private `server/content.bin` archive and its `server/content.js` index for the Node function in `api/portal.js`. Keep this bundle private. The function checks the database session on each protected request. Signed-out readers see the demo and sign-in dialog. The public repository and offline Mac edition remain open.

## Deployments

The website and the static music callback are separate npm workspaces. Run `npm ci` at the repository root to install both with the browser test tools. The website reads the pinned packages and fonts from its own `node_modules` and shared files outside this folder. Keep the workspace lock at the repository root and check the asset build after dependency updates.

Vercel can skip the music callback on website-only changes. Keep the callback independent of other packages. Its production project also compares `music-auth/` against the last production revision before installing anything. Run `node scripts/check-callback.mjs` to verify the return flow locally.

## Public site

Install the website dependencies with `npm ci --workspace hall-pass-web` and run `sh website/sync.sh` from the repo root before previewing. The build inserts the shared navigation and footer from `frame.html` and `frame.py` into the marketing pages and generated journal. Edit the source pages, then rebuild. Run `node scripts/test-public-shell.cjs`, `node scripts/test-orbit.cjs` and `node scripts/test-workspace-entry.cjs` with Playwright and Chrome installed.

Run `CHECK=1 node scripts/benchmark-public.cjs website/public` for cold-load budgets, idle layout counts and GPU resource checks. See the [website benchmarks](PERFORMANCE.md) for the scenarios and before/after results. The build compresses the public preview gallery and fonts without changing the offline app assets.

The pricing and guide artwork comes from the same renderer. After building the site, run `node scripts/render-orbit.cjs local-pass cloud-pass dawn daybreak` to regenerate these stills. Rebuild to preview them.

The homepage plays [Learn with Wisp](../launch-film/README.md) on demand. Render the 60 fps web edition from `launch-film/` with `target/release/launch-film --web render -o ../website/films/learn-with-wisp.mp4`. The site build turns `launch-film/Hall-Pass-Launch.en.srt` into both English captions and the HTML transcript. Update the subtitle file and the `website/films/learn-with-wisp.jpg` poster when replacing the cut.

The hero and film share daylight, city light and cloud maps. The site build appends [the film shader](orbit/earthrise.sksl) to the WebGL program in `orbit/planet.frag`. Keep the corresponding [WebGPU shader](orbit/sky.wgsl) in sync. After changing the lighting or camera, run `sh website/sync.sh`, then `node scripts/render-orbit.cjs earthrise earthrise-mobile` to regenerate the reduced-motion and WebGL fallback frames. Run the site build again to preview both stills.

The closing Moon uses the [film's sky-only export](../launch-film/README.md#play-and-render). The homepage animates the camera and starlight over this image. Reduced motion and browsers without either GPU renderer use the same still. Keep the lower edge anchored when changing the crop so the horizon stays below the lesson buttons.

The public shell in `orbit/shell.js` keeps the header, footer and guide running between public pages. One worker keeps the rig alive across navigation and the page stores the chosen character in `localStorage` under `hallpass.guide`. Full loads restore that choice. Auth callbacks, workspace routes and downloads keep normal browser navigation.

Register page scripts with `PublicSite.register('/path.js', mount)` and add their paths to the shell’s controller list. Use the signal passed to `mount` to release listeners, observers and pending work on navigation. Shared scripts can use `PublicSite.onPage(mount)` to attach to each new page.

For a new public guide, add a fragment under `website/pages/` with one plain `<h1>` and a `<p class="lead">`. The filename gives the route. The build uses `page.html` for metadata and layout. The header dropdowns and reading sidebar share the menu definitions in `frame.py`. Use `<!-- include:guides -->` or another fragment from `website/components/` to reuse a section. Register its CSS and scripts in `component_assets`. Keep public copy, controls and navigation in the source files. The build replaces `public/` on every run.

The homepage and Paths page use the [pinned Marketplace](../docs/MARKETPLACE.md). Run `python3 -B scripts/marketplace.py setup` from the client root before building locally. Vercel downloads and verifies the pinned data during the build. Rebuild their artwork after changing the app’s path illustrations with `cargo test --release --locked --bin hall-pass export_path_plates -- --ignored`. The sample drawing exercise previews a fixed loop without executing arbitrary code. The teacher review uses a fictional record.

The three silent group films in `films/` use the Mac captures from `docs/screens/`. Run `sh scripts/build-guide-films.sh` to composite the two ensemble clips and posters against the dark studio background. Each individual guide in `films/guides/` has a 640 × 640 H.264 reel, a poster and a smaller selector image. The renderer puts the greeting, celebration and fold at 0, 3 and 6 seconds. To rebuild all six from the native rigs, run `cargo test --release --locked --bin hall-pass export_guide_reels -- --ignored` from the repository root with FFmpeg on PATH or set `HALL_PASS_FFMPEG` to its executable. The picker uses a reel when the browser cannot start the live renderer. Reduced motion and data saving start with posters and allow a single reaction on request.

The public pages share the same native models, cloth simulation and expressions as the Mac app. After changing those Rust sources, run `rustup target add wasm32-unknown-unknown` once and `sh scripts/build-web-guide.sh` from the repository root. Include the rebuilt `website/orbit/guide.wasm` with the change. The isolated `web-guide` crate only imports the crew, rig and portable renderer. The worker draws to a transparent canvas and acknowledges each frame before another is queued. The main thread handles pointer input, scroll, springs and the camera.

On supported browsers, [the orbit renderer](orbit/shared-gpu.js) keeps one WebGPU device in the guide worker. Wisp and the visible planet render into separate, independently positioned canvases using a single command encoder and submission per frame. Earth and the Moon reuse a single sky canvas. Only the current map set stays on the GPU. A new map replaces it immediately and leaving the sky out of view releases it after 2.2 seconds.

Wisp sends positions from Rust and reuses the GPU mesh between topology changes. The other companions use the existing WebGL guide renderer. The first software pose, the other five companions and recovery from a lost device all use the bitmap canvas. The stage switches to the direct canvas after the first WebGPU pose. Adapter refusal, setup failure or a stalled queue falls back to the animated WebGL paths. See [performance checks](PERFORMANCE.md) for the benchmark and parity tests.

## Production

The Vercel project `hall-pass` serves [Hall Pass Labs](https://hallpasslabs.com) with root directory `website/`, access to shared files outside that directory, and production branch `main`. Run the deployment from the repository root. The separate `hall-pass-music` project serves the Spotify callback. Keep all credentials in Vercel.

See [Cloud setup](../docs/CLOUD.md) for the SpacetimeDB server, SpacetimeAuth client, and separate assessment runner. The hosted portal checks its own session against the private database before delivering study data. It does not read the old Neon tables. The local classroom pilot has its own fictional records and login flow.

Registration is open through Google, GitHub and verified email on web and Mac. The optional plan updates form uses /api/request-access to store a normalized email and plan interest separately. It never creates a learner, changes access or starts billing.

Run `npm ci && npm test` from `website/` for signed-out checks. Run the authenticated tests using the disposable local identity provider in the cloud setup guide.

The standard reader’s sidebar account menu opens `/profile` and `/settings`. The display name is part of the signed-in account. Weekly goals and reading size sync with the Mac app. Custom photos and focus duration stay in per-account browser storage. Run `node scripts/test-account.cjs` after building the site to check the menu and preferences with a local fixture.

Browser practice stores local marks and optional retries. Each subject opens through its first unfinished lesson. A changed exercise revision reopens that step. Record the check to unlock the next lesson. Code runs in the sandboxed browser worker. Simulations and writing structure use the shared Rust grader, and writing also requires a self-review against each criterion. A learner can save a draft or turn on automatic saving. On shared devices leave that option off and clear browser practice when finished. Drafts and retries are tied to the exercise revision. Checked responses and self-reviews are labeled separately. To test the mobile controls and the retry flow after generating the site, run `node scripts/test-dashboard.cjs`, `node scripts/test-pickers.cjs`, `node scripts/test-learn.cjs` and `node scripts/test-retries.cjs` with Playwright and Chrome installed. Run `node scripts/test-platform.cjs` after building the debug server to check the public demo, access controls, sign-in, lesson return and logout.

The [local classroom rehearsal](../classroom/README.md) runs separately from this public site. All solutions are public. The cloud lab checks a separate randomized Python milestone in an isolated runner. Local completions never confer verified credit. Hall Pass does not issue independently verified credentials.
