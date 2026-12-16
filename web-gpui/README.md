# Hall Pass browser workspace

Open **GPUI workspace** in the signed-in sidebar or follow [/workspace](https://hallpasslabs.com/workspace). The standard dashboard and practice editor remain available for keyboard and screen reader access and for exercises that need the full editor.

The Rust crate targets a single GPUI window using the single-threaded browser backend. It imports the desktop layout, artwork, palette, progress dial, lesson heading, Markdown reader and answer comparisons directly from src. The browser supplies the authenticated catalog, lazy lesson requests, short-answer dialog, and per-account local practice records. Only the renderer and fonts ship in the static bundle. Neither the catalog nor lesson content belongs in the Wasm binary.

## Rebuild from the repository root

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
scripts/build-web-gpui.sh
sh website/sync.sh
node scripts/test-gpui-web.cjs
```

The browser smoke test uses Playwright and Chrome with an isolated fixture. Commit the generated JS and Wasm together under website/gpui when changing the renderer or its shared dependencies. Vercel copies those assets during sync without requiring a Rust installation.

The reader displays formula and diagram source. Multiple choice, sequencing and short answers use shared checks. Other activities open the existing web editor. Native subprocesses, Keychain, music services and local package installation stay on desktop. Browser progress stays on that device.
