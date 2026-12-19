#!/bin/bash
# Developer release check on a provisioned Apple Silicon Mac with a window session.
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v cargo >/dev/null; then source "$HOME/.cargo/env"; fi
if [ ! -f .build/cpython.tgz ] || [ ! -x .build/python/bin/python3.15 ]; then
  echo "Prepare the build cache once with scripts/package.sh before offline verification." >&2
  exit 1
fi
export HALL_PASS_OFFLINE=1 HALL_PASS_REGISTRY="" CARGO_NET_OFFLINE=true
unset HALL_PASS_COMPACT HALL_PASS_SIZES HALL_PASS_PAGES HALL_PASS_STRESS
log=$(mktemp -d "$PWD/.build/evidence.XXXXXX")
echo "Saving developer output in $log"
python="$PWD/.build/python/bin/python3.15"
"$python" -B scripts/marketplace.py verify
cargo fmt --check
cargo clippy --release --locked --offline --all-targets --features visual-tests -- -D warnings
# Cargo remains offline. The transport tests use a disposable loopback server
# to exercise 401 and 429 responses. Keep the app offline for packaging below.
HALL_PASS_OFFLINE=0 cargo test --release --locked --offline --no-fail-fast | tee "$log/tests"
cargo run --release --locked --offline --no-default-features -- schema > "$log/module.schema.json"
cmp "$log/module.schema.json" marketplace/schemas/module.schema.json
"$python" -B marketplace/catalog.py check
(cd marketplace && "$python" -B -m unittest -q)
scripts/package.sh
scripts/offline.sh | tee "$log/packaged"
export HALL_PASS_BUNDLE="$PWD/dist/Hall Pass.app"
scripts/smoke.sh marketplace | tee "$log/marketplace"
scripts/smoke.sh navigation | tee "$log/navigation"
scripts/smoke.sh cloud | tee "$log/cloud"
scripts/smoke.sh wisp | tee "$log/wisp"
scripts/smoke.sh music | tee "$log/music"
scripts/smoke.sh appearance | tee "$log/appearance"
HALL_PASS_COMPACT=1 scripts/smoke.sh appearance | tee "$log/appearance-compact"
HALL_PASS_SIZES=480x440,840x540,1030x640 HALL_PASS_STRESS=1 scripts/smoke.sh resize | tee "$log/resize"
scripts/smoke.sh all | tee "$log/all"
scripts/smoke.sh engineering | tee "$log/engineering"
scripts/smoke.sh | tee "$log/standard"
HALL_PASS_COMPACT=1 scripts/smoke.sh | tee "$log/compact"
"$python" -B scripts/record_verification.py "$(head -1 "$log/all")"
"$python" -B marketplace/scripts/inventory.py --check
# Restore the non-instrumented build.
scripts/package.sh
scripts/offline.sh
"$python" -B scripts/source_archive.py
(cd dist && shasum -a 256 -c Hall-Pass-source.zip.sha256 Hall-Pass-macOS-arm64.zip.sha256)
