# Hall Pass browser workspace

Hosted sign-in opens the [study dashboard](https://hallpasslabs.com/dashboard) by default and returns learners to a requested lesson or other protected page when specified. The [GPUI preview](https://hallpasslabs.com/workspace) is available by direct link only. The standard web study shell and practice editor do not load the GPUI bundle.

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

The browser tests use Playwright and Chrome with isolated fixtures. Set SMOKE=1 for one reference solution per type. Commit generated JS and Wasm together under website/gpui. Vercel copies those assets during sync without requiring a Rust installation.

The release profile optimizes for size across crates. Remove debug names with wasm-bindgen after linking so it can still inspect the target features. Compare both raw and compressed bytes when changing build flags. The browser test checks rendered token colors and rejects a reintroduced name section. Syntax definition notices in website/gpui/syntax-notices.txt come from the Syntect and two-face license files and two_face::acknowledgement::listing().for_syntaxes().

## Execution and limits

Each code run uses a disposable worker inside an opaque sandboxed frame. A restrictive content security policy blocks network requests. The page loads the requested runtime assets from /runtime on demand, then passes them into the frame along with the current exercise files, tests and learner input. Python uses Pyodide, SQL uses sql.js, JavaScript uses the browser engine and TypeScript uses the same compiler and strict checker as desktop. The browser limits run time and output. Local practice results do not confer verified credit.

The reader displays formula and diagram source. Audio recordings, native subprocesses, Keychain, music services and local package installation stay on desktop. Browser progress stays on that device.
