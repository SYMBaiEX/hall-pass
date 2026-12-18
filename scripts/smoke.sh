#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v cargo >/dev/null; then source "$HOME/.cargo/env"; fi
mkdir -p .build
export HALL_PASS_HOME="$(mktemp -d "$PWD/.build/visual.XXXXXX")"
export HALL_PASS_MARKETPLACE_DIR="$PWD/marketplace"
export HALL_PASS_REGISTRY="" HALL_PASS_SMOKE="${1:-standard}" HALL_PASS_OFFLINE=1
case "$HALL_PASS_SMOKE" in
  marketplace|cloud|cloud-reveal|quests|wisp|standard|engineering|academy|appearance|ambient|music|navigation|resize|all) ;;
  *) echo "Usage: $0 [marketplace|cloud|cloud-reveal|quests|wisp|standard|engineering|academy|appearance|ambient|music|navigation|resize|all]" >&2; exit 1 ;;
esac
echo "$HALL_PASS_HOME"
touch "$HALL_PASS_HOME/.test-profile"
sed -e 's/example.readings/org.demo.intervals/' -e 's/"certificate": false/"certificate": true/' templates/starter.json > "$HALL_PASS_HOME/demo.json"
cargo build --release --locked --features visual-tests
run="$PWD/target/release/hall-pass"
if [ -n "${HALL_PASS_BUNDLE:-}" ]; then
  # Replace only the binary of this private copy with the instrumented build.
  dest="$HALL_PASS_HOME/QA.app"
  ditto "$HALL_PASS_BUNDLE" "$dest"
  run="$dest/Contents/MacOS/Hall Pass"
  cp "$PWD/target/release/hall-pass" "$run"
  # Avoid inheriting the installed app’s window restoration and crash prompts.
  plutil -replace CFBundleIdentifier -string "org.hallpass.qa.$(basename "$HALL_PASS_HOME")" "$dest/Contents/Info.plist"
  codesign --sign - --force --deep "$dest"
  cd "$HALL_PASS_HOME"
fi
passes=(first restart)
case "$HALL_PASS_SMOKE" in marketplace|cloud|cloud-reveal|quests|wisp|resize|ambient|navigation) passes=(first);; music) if [[ "$(uname -s)" != Darwin ]]; then passes=(first); fi;; esac
for pass in "${passes[@]}"; do
  PATH=/usr/bin:/bin "$run"
done
test -f "$HALL_PASS_HOME/complete"
