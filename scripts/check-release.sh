#!/bin/bash
# Mac candidate check. Requires the pinned loopback SpacetimeDB host and the
# matching wasm-bindgen binary. Never republish a developer's working database.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p .build
temp=$(mktemp -d "$PWD/.build/verify-release.XXXXXX")
trap 'rm -rf "$temp"' EXIT
if [[ -z ${WASM_BINDGEN:-} ]]; then
  pinned="$PWD/.build/wasm-bindgen-0.2.130-aarch64-apple-darwin/wasm-bindgen"
  if [[ -x $pinned ]]; then export WASM_BINDGEN="$pinned"; fi
fi
HP_GPUI_OUT="$temp" sh scripts/build-web-gpui.sh
HP_GUIDE_OUT="$temp/guide.wasm" sh scripts/build-web-guide.sh
cmp "$temp/hall.js" website/gpui/hall.js
cmp "$temp/hall_bg.wasm" website/gpui/hall_bg.wasm
cmp "$temp/guide.wasm" website/orbit/guide.wasm
cargo fmt --check
cargo test --release --locked
bash scripts/test-marketplace-upgrade.sh
cargo clippy --release --locked --all-targets -- -D warnings
cargo clippy --manifest-path services/spacetime/Cargo.toml --locked --target wasm32-unknown-unknown -- -D warnings
npm test --prefix website
python3 -B scripts/test-security.py
python3 -B scripts/test-marketplace.py
npm run cloud:test
node scripts/test-account.cjs
node --test scripts/test-device-data.cjs scripts/test-reader-access.cjs scripts/test-web-marketplace.cjs scripts/test-guide-speech.cjs
node scripts/test-cloud-cutover.cjs
node --test scripts/test-backup.mjs
node scripts/test-public-shell.cjs
node scripts/test-orbit.cjs
id="$(date +%s)-$$"
export HP_LOCAL_DATABASE="hall-pass-test-check-$id" HP_TEST_RESTORE_DATABASE="hall-pass-test-restore-$id"
sh scripts/spacetime-local.sh publish
HP_LOCAL_DATABASE="$HP_TEST_RESTORE_DATABASE" sh scripts/spacetime-local.sh publish
HP_TEST_ROTATION=1 sh scripts/spacetime-local.sh test
