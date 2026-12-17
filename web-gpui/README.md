# Hall Pass browser workspace

Hosted sign-in opens the GPUI dashboard at `/dashboard` unless the learner requested another protected page. The same workspace is available at `/workspace`. Without WebGPU, `/dashboard` redirects to the HTML edition at `/dashboard?classic=1`. A link on the loading screen also opens it if graphics initialization fails. The public site and HTML edition load independently of WebAssembly.

One GPUI window owns navigation. Browser history stores the page, path, course and lesson in the URL. Back and Forward read the current learner’s progress again. The phone layout uses a drawer. Both layouts use the desktop dashboard components and study plan calculations. Settings saves the theme, reading size, weekly goal, companion and colors in this browser for the current account.

The Rust crate targets a single GPUI window using the single-threaded browser backend. It imports desktop layout, artwork, palette, progress dial, lesson heading, Markdown reader, exercise model and grading logic directly from src. The browser loads the authenticated catalog, lessons and attached materials on demand. No lesson content is embedded in the static bundle.

GPUI owns navigation, lesson rendering and practice state. The WebAssembly build shares the desktop GPUI editor, inputs, simulation controls, keyboard bindings and portfolio rubric. The same language identifiers and GPUI theme drive highlighting for Python, JavaScript, TypeScript and SQL. The browser uses GPUI Component’s Syntect backend. Desktop uses Tree-sitter. Syntect colors tokens and uses brace folding without desktop’s syntax tree for structural editing. All 20 exercise kinds stay within the workspace. The Rust grader compares actual output, evaluates simulations, and checks draft structure. Portfolio completion requires affirming every rubric item and is recorded as self-review. Progress and revision-specific drafts use the same per-account local storage as the standard dashboard.

## Rebuild from the repository root

```sh
npm ci --prefix website
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
scripts/build-web-gpui.sh
sh website/sync.sh
node scripts/test-workspace-entry.cjs
node scripts/test-gpui-web.cjs
node scripts/test-workspace-exercises.cjs
```

For an authenticated test, follow [cloud setup](../docs/CLOUD.md). With the loopback identity provider and a fresh test database, run `node scripts/test-gpui-shell.cjs` from the repository root. It exercises history, guide preferences, lesson locks, phone navigation and the HTML fallback.

The browser tests use Playwright and Chrome with isolated fixtures. Set SMOKE=1 for one reference solution per type. Commit generated JS and Wasm together under website/gpui. Vercel copies those assets during sync without requiring a Rust installation.

The release profile optimizes for size across crates. Remove debug names with wasm-bindgen after linking so it can still inspect the target features. Compare both raw and compressed bytes when changing build flags. The browser test checks rendered token colors and rejects a reintroduced name section. Syntax definition notices in website/gpui/syntax-notices.txt come from the Syntect and two-face license files and two_face::acknowledgement::listing().for_syntaxes().

## Execution and limits

Each code run uses a disposable worker inside an opaque sandboxed frame. A restrictive content security policy blocks network requests. The page loads the requested runtime assets from /runtime on demand, then passes them into the frame along with the current exercise files, tests and learner input. Python uses Pyodide, SQL uses sql.js, JavaScript uses the browser engine and TypeScript uses the same compiler and strict checker as desktop. The browser limits run time and output. Local practice results do not confer verified credit.

The reader displays formula and diagram source. Audio recordings, native subprocesses, Keychain, music services and local package installation stay on desktop. Practice progress, compatible drafts, reading size and the weekly goal sync through the [cloud portal](../docs/CLOUD.md) when signed in. For offline study, download the workspace on a trusted device before disconnecting.

The browser Guide uses local recommendations and the desktop character rig. It caches a pose until the topic, character or color changes. Continuous animation and ChatGPT conversations use the Mac app. Marketplace lists the bundled paths. Achievements and certificates reflect browser progress, with a handoff to the Mac for desktop features. Account editing and the focus timer still use the HTML interface.
