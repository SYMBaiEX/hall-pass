# Hall Pass browser workspace

Hosted sign-in opens the GPUI dashboard at `/dashboard` unless the learner requested another protected page. `/workspace` opens the same view. Browsers without WebGPU go directly to the keyboard-accessible library at `/curriculum` or the requested lesson at `/learn?id=…`. The loading screen also offers this route if graphics initialization fails.

One GPUI window owns navigation. Browser history stores the page, path, course and lesson in the URL. Back and Forward read the current learner’s progress again. The phone layout uses a drawer. Both layouts use the desktop dashboard components and study plan calculations. Settings saves the theme, reading size, weekly goal, companion and colors in this browser for the current account.

The Rust crate targets a single GPUI window using the single-threaded browser backend. It imports desktop layout, artwork, palette, progress dial, lesson heading, Markdown reader, exercise model and grading logic directly from src. The browser loads the authenticated catalog, lessons and attached materials on demand. No lesson content is embedded in the static bundle.

GPUI owns navigation, lesson rendering and practice state. The WebAssembly build shares the desktop GPUI editor, inputs, simulation controls, keyboard bindings and portfolio rubric. The same language identifiers and GPUI theme drive highlighting for Python, JavaScript, TypeScript and SQL. The browser uses GPUI Component’s Syntect backend. Desktop uses Tree-sitter. Syntect colors tokens and uses brace folding without desktop’s syntax tree for structural editing. All 20 exercise kinds stay within the workspace. The Rust grader compares actual output, evaluates simulations, and checks draft structure. Portfolio completion requires affirming every rubric item and is recorded as self-review. Progress and revision-specific drafts use the same per-account local storage as the HTML lesson reader.

## Where to change the shared app

The [parity map](../docs/APP-PARITY.md) lists shared components, adapters and remaining gaps. The build expects each new top-level module declared in `src/ui/mod.rs` to be compiled into the browser. For a platform-specific adapter, document the difference and list the module in `NATIVE_MODULES` in [the dependency check](../scripts/web-gpui-assets.py).

Make visual and interaction changes in [dashboard.rs](../src/ui/dashboard.rs). Both targets compile that file. The [header](../src/ui/header.rs), [navigation](../src/ui/desk.rs), [weekly progress](../src/ui/dashboard_week.rs) and [companion rewards](../src/ui/journey.rs) follow the same rule. The navigation list determines the order of the icons, active states and keyboard destinations.

The [Mac adapter](../src/ui/dashboard_native.rs) reads installed packages and local progress with optional sync. The [Cloud adapter](src/shell.rs) reads the authenticated catalog, browser installs and study snapshot. Keep storage, platform controls and URL history in those adapters. When a new control needs a capability, add it to the shared view and supply it from both adapters. Exercise both hosts before merging. A Cloud deployment can update the browser immediately. Desktop users receive compiled changes through the next signed Mac release.

The build records dependencies from Cargo for the workspace and Guide worker. It fails if a shared view or the companion voice renderer leaves the browser build. A new dashboard bundle gets one revision across its entry scripts, bindings and WebAssembly. The service worker can finish an offline upgrade without clearing a learner’s downloaded paths or queued changes.

## Rebuild from the repository root

```sh
npm ci --prefix website
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
HP_RELEASE_WASM=1 sh scripts/build-web-gpui.sh
sh scripts/build-web-gpui.sh --check
node scripts/test-web-bindings.mjs
node --test scripts/test-guide-speech.cjs scripts/test-cloud-offline.cjs
sh website/sync.sh
node scripts/test-reader-access.cjs
node scripts/test-workspace-entry.cjs
node scripts/test-gpui-web.cjs
node scripts/test-workspace-exercises.cjs
```

For an authenticated test, follow [cloud setup](../docs/CLOUD.md). With the loopback identity provider and a fresh test database, run `node scripts/test-gpui-shell.cjs` from the repository root. It exercises history, guide preferences, lesson locks, phone navigation and the HTML fallback.

The browser tests use Playwright and Chrome with isolated fixtures. Set SMOKE=1 for one reference solution per type. The [dashboard workflow](../docs/RELEASE-OPERATIONS.md#browser-dashboard) updates the generated files on main. For a manual release, include `web-gpui/assets.sha256`, `website/gpui/hall.js` `website/gpui/hall_bg.wasm` and `website/orbit/guide.wasm` in the same commit.

The release profile optimizes for size across crates. Remove debug names with wasm-bindgen after linking so it can still inspect the target features. Compare both raw and compressed bytes when changing build flags. The browser test checks rendered token colors and rejects a reintroduced name section. Syntax definition notices in website/gpui/syntax-notices.txt come from the Syntect and two-face license files and two_face::acknowledgement::listing().for_syntaxes().

## Execution and limits

Each code run uses a disposable worker inside an opaque sandboxed frame. A restrictive content security policy blocks network requests. The page loads the requested runtime assets from /runtime on demand, then passes them into the frame along with the current exercise files, tests and learner input. Python uses Pyodide, SQL uses sql.js, JavaScript uses the browser engine and TypeScript uses the same compiler and strict checker as desktop. The browser limits run time and output. Local practice results do not confer verified credit.

The reader displays formula and diagram source. The WebGPU workspace plays lesson recordings, including recordings from paths downloaded for offline study. Native subprocesses, Keychain, music services and local package installation stay on desktop. Practice progress, compatible drafts, reading size and the weekly goal sync through the [cloud portal](../docs/CLOUD.md) when signed in. For offline study, download the workspace on a trusted device before disconnecting.

The browser Guide shares typed local conversations, the animated desktop character rig, lip sync and all six voices. History stays scoped to the learner and companion in that browser. ChatGPT conversations use the Mac app. Marketplace lists the paths available to install. Achievements and certificates use Cloud progress. Certificate preview and printing open the browser record page. Account editing and the focus timer still use the HTML interface.
