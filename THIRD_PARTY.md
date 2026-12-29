# Hall Pass distribution notes

Hall Pass source, curriculum and original artwork are offered under the [MIT license](LICENSE). Individual imported modules state their own licenses. The [art notes](Art/Prompts.md) describe the Default artwork and the original item sheet. Hall Pass draws the stone texture, theme icons, medal designs and reward sparks locally.

The Apple Silicon app includes the following components. Review date December 15, 2026.

- [Geist and Geist Mono](https://github.com/vercel/geist-font) supply the Default interface and code fonts. The static weights from release 1.10.0 ship locally with their [sans](Vendor/Geist/OFL.txt) and [monospace](Vendor/GeistMono/OFL.txt) SIL Open Font Licenses.
- [Alegreya](https://github.com/google/fonts/tree/main/ofl/alegreya) supplies Classic headings, optional serif lesson text and PDF type. Its [SIL Open Font License](Vendor/Alegreya/OFL.txt) travels with the font.
- [svg2pdf](https://github.com/typst/svg2pdf) converts the [Hall Pass certificate](Art/Brand/Certificate.svg) to a vector PDF with embedded font subsets. The app includes its MIT and Apache 2.0 license texts in the Cargo notices.
- [MathJax 3.2.2](https://www.npmjs.com/package/mathjax-full/v/3.2.2) is pinned for its synchronous TeX to SVG renderer under QuickJS. See its [Apache license](Vendor/MathJax/LICENSE), [local entry point](Vendor/MathJax/entry.js) and [build instructions](docs/AUTHORING.md#figures-and-recordings). This compatibility pin is independent of the current major release. Rust Mermaid rendering and SVG conversion use mermaid-rs-renderer and resvg as pinned in Cargo.lock.
- [TypeScript 6.0.3](https://www.npmjs.com/package/typescript/v/6.0.3) supplies the JavaScript compiler API and ES5 declarations. Hall Pass uses this pinned compiler inside QuickJS. See the [Apache license](Vendor/TypeScript/LICENSE.txt) and [additional notices](Vendor/TypeScript/ThirdPartyNoticeText.txt).
- [Python Build Standalone, December 11, 2026](https://github.com/astral-sh/python-build-standalone/releases/tag/20261211) supplies CPython 3.15.3 for ARM64 macOS. The packaging script records the archive name and SHA-256. The app includes the distribution's license files under `Contents/Resources/python`, including `lib/python3.15/LICENSE.txt`.
- [Rune Motion and Rune Alloc](https://github.com/anomalyco/rune/tree/606e2929d50ceca64c73b6f724b960524c2c131c/crates) provide spring animation math on macOS. The Cargo notices include their shared MIT license.
- [GPUI](https://gpui.rs/), GPUI Platform, GPUI Component and GPUI Kit Assets provide native rendering, controls and general interface symbols. The Lucide notice is included with the Cargo dependency notices. SQLite and QuickJS come through the Rust dependency graph. Versions and checksums are in [Cargo.lock](Cargo.lock).

The packaging step collects license declarations, crate source links and available root license and notice files for the selected Cargo target in `Contents/Resources/Cargo-notices.txt`. Check upstream notices and distribution terms again when updating dependencies or preparing a public release.

## iPhone and iPad

Hall Pass uses a [modified copy of gpui_platform_apple 0.3.0](Vendor/gpui_platform_apple/README.md), copyright 2022–2025 Zed Industries, Inc. The Metal renderer supports transparent Guide surfaces. The [Apache 2.0 license](Vendor/gpui_platform_apple/LICENSE-APACHE) ships in the Mac app’s Vendor directory and in the iOS notices.

Hall Pass uses a [modified copy of gpui_platform_ios 0.3.0](Vendor/gpui_platform_ios/README.md), copyright 2022–2025 Zed Industries, Inc. The patch connects UIKit accessibility, updates the layout when the keyboard changes, supports the Done key and preserves literal code input. The [Apache 2.0 license](Vendor/gpui_platform_ios/LICENSE-APACHE) ships in `Notices/GPUI-iOS.txt`.

Hall Pass runs Python lessons and the notebook offline in a disposable WebKit worker. The app bundles five files from [Pyodide 0.27.7](https://github.com/pyodide/pyodide/tree/0.27.7), pinned in [package-lock.json](package-lock.json). Its WebAssembly runtime includes [CPython 3.12.7](https://github.com/python/cpython/tree/v3.12.7) and uses [Emscripten 3.1.58](https://github.com/emscripten-core/emscripten/tree/3.1.58). The bundled `Python/pyodide-lock.json` records those versions. The [runtime notices](ios/Notices/Python-runtime.txt) and license texts ship in `Notices/` at the root of the app bundle.

## Public site and browser workspace

The orbital scenes use [Earth, cloud and lunar maps](website/orbit/credits.txt). The WebAssembly editor uses [Syntect and the two-face syntax definitions](website/gpui/syntax-notices.txt). The notices ship as separate text files with the public assets.

## Sparkle

Developer ID builds include [Sparkle 2.11.0](https://github.com/sparkle-project/Sparkle/releases/tag/2.11.0) for macOS updates. The distribution includes Sparkle's MIT license and third-party notices in `Contents/Resources/Sparkle-LICENSE.txt`.

The iOS build registers [Noto Sans Regular](ios/Fonts/NotoSans-Regular.ttf) from cosmic-text 0.19.0 as a GPUI startup fallback under the [SIL Open Font License](ios/Notices/NotoSans.txt). The interface uses Hall Pass's existing Geist and Alegreya families.
