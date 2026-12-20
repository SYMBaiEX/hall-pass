#!/bin/bash
# Mac candidate check. Requires the pinned loopback SpacetimeDB host and the
# matching wasm-bindgen binary. Never republish a developer's working database.
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v cargo >/dev/null; then source "$HOME/.cargo/env"; fi
mkdir -p .build
temp=$(mktemp -d "$PWD/.build/verify-release.XXXXXX")
trap 'rm -rf "$temp"' EXIT
if [[ -z ${WASM_BINDGEN:-} ]]; then
  pinned="$PWD/.build/wasm-bindgen-0.2.130-aarch64-apple-darwin/wasm-bindgen"
  if [[ -x $pinned ]]; then export WASM_BINDGEN="$pinned"; fi
fi
# The tracked Wasm may come from Linux CI. Verify source and asset hashes,
# then exercise both JS/Wasm pairs without assuming identical host toolchains.
sh scripts/build-web-gpui.sh --check
python3 -B scripts/test-web-gpui-assets.py
python3 -B scripts/test-smoke-worktrees.py
# The publisher parses Cargo.toml with the standard library's tomllib. On a
# fresh checkout macOS may still resolve python3 to Apple's older interpreter.
publisher_python=""
for python in .build/python/bin/python3.15 python3 python3.15 python3.14 python3.13 python3.12 python3.11; do
  if "$python" -ISB -c 'import tomllib' 2>/dev/null; then
    publisher_python="$python"
    break
  fi
done
if [[ -z $publisher_python ]]; then
  echo 'Install Python 3.11 or newer, or prepare the Mac package first.' >&2
  exit 1
fi
"$publisher_python" -ISB scripts/test-publish-desktop.py
"$publisher_python" -ISB scripts/test-verify-public-release.py
node scripts/test-web-bindings.mjs
HP_RELEASE_WASM=1 HP_GPUI_OUT="$temp" sh scripts/build-web-gpui.sh
node scripts/test-web-bindings.mjs "$temp"
HP_GUIDE_OUT="$temp/guide.wasm" sh scripts/build-web-guide.sh
cmp "$temp/guide.wasm" website/orbit/guide.wasm
cargo fmt --check
cargo test --release --locked
bash scripts/test-marketplace-upgrade.sh
cargo clippy --release --locked --all-targets -- -D warnings
cargo clippy --manifest-path services/spacetime/Cargo.toml --locked --target wasm32-unknown-unknown -- -D warnings
npm test --prefix website
python3 -B scripts/test-security.py
python3 -B scripts/test-marketplace.py
# The full Rust and website runs above already include cloud_portability,
# runner_limits and the four website/server suites from cloud:test.
npm run cloud:test:fixtures
node scripts/test-account.cjs
node --test scripts/test-device-data.cjs scripts/test-reader-access.cjs scripts/test-web-marketplace.cjs scripts/test-path-trials.cjs scripts/test-guide-speech.cjs
# Run real Chrome journeys serially before the local Cloud cutover.
# The canvas checks require WebGPU and must fail if the renderer is unavailable.
node --test scripts/test-first-study.cjs
node --test scripts/test-dashboard-theme.cjs
node scripts/test-learn.cjs
node scripts/test-classroom.cjs
HP_BROWSER=chrome node scripts/test-public-accessibility.cjs
node scripts/test-public-shell.cjs
node scripts/test-drawing-demo.cjs
node scripts/test-cloud-cutover.cjs
node --test scripts/test-backup.mjs
node scripts/test-orbit.cjs
id="$(date +%s)-$$"
export HP_LOCAL_DATABASE="hall-pass-test-check-$id" HP_TEST_RESTORE_DATABASE="hall-pass-test-restore-$id"
sh scripts/spacetime-local.sh publish
HP_LOCAL_DATABASE="$HP_TEST_RESTORE_DATABASE" sh scripts/spacetime-local.sh publish
HP_TEST_ROTATION=1 sh scripts/spacetime-local.sh test
