#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v cargo >/dev/null; then source "$HOME/.cargo/env"; fi
mkdir -p .build
export HALL_PASS_HOME="$(mktemp -d "$PWD/.build/visual.XXXXXX")"
export HALL_PASS_MARKETPLACE_DIR="$PWD/marketplace"
export HALL_PASS_REGISTRY="" HALL_PASS_SMOKE="${1:-standard}" HALL_PASS_OFFLINE=1
case "$HALL_PASS_SMOKE" in
  mac-studio|energy) [[ "$(uname -s)" == Darwin ]] || { echo "$HALL_PASS_SMOKE needs macOS." >&2; exit 1; } ;;
  marketplace|cloud|cloud-reveal|quests|wisp|standard|engineering|academy|appearance|ambient|music|navigation|resize|all) ;;
  *) echo "Usage: $0 [mac-studio|energy|marketplace|cloud|cloud-reveal|quests|wisp|standard|engineering|academy|appearance|ambient|music|navigation|resize|all]" >&2; exit 1 ;;
esac
echo "$HALL_PASS_HOME"
touch "$HALL_PASS_HOME/.test-profile"
sed -e 's/example.readings/org.demo.intervals/' -e 's/"certificate": false/"certificate": true/' templates/starter.json > "$HALL_PASS_HOME/demo.json"
# Reuse the configured dependency cache, but distinguish same-name workspace
# crates by checkout. Cargo publishes the executable to our private target
# under its build lock, so another build cannot replace it between launches.
# Within one checkout Cargo still relies on normal source mtimes. Restoring
# older timestamps in place requires a fresh cache.
cache=$(cargo metadata --locked --no-deps --format-version 1 |
  python3 -c 'import json, sys; print(json.load(sys.stdin)["build_directory"])')
target="$HALL_PASS_HOME/target"
run=$(
  HALL_PASS_PARENT_WRAPPER="${RUSTC_WORKSPACE_WRAPPER-${CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:-}}" \
  RUSTC_WORKSPACE_WRAPPER="$PWD/scripts/smoke-rustc.sh" CARGO_BUILD_BUILD_DIR="$cache" \
    cargo build --release --locked --features visual-tests --bin hall-pass \
      --target-dir "$target" --message-format=json-render-diagnostics |
    python3 -c '
import json, sys
from pathlib import Path
paths = [Path(msg["executable"]).resolve() for msg in map(json.loads, sys.stdin)
         if msg.get("reason") == "compiler-artifact" and msg.get("executable")
         and msg["target"]["name"] == "hall-pass" and "bin" in msg["target"]["kind"]]
if len(paths) != 1 or not paths[0].is_relative_to(Path(sys.argv[1]).resolve()):
    sys.exit("Expected one private hall-pass executable from Cargo")
print(paths[0])' "$target"
)
if [ -n "${HALL_PASS_BUNDLE:-}" ]; then
  # Replace only the binary of this private copy with the instrumented build.
  dest="$HALL_PASS_HOME/QA.app"
  ditto "$HALL_PASS_BUNDLE" "$dest"
  cp "$run" "$dest/Contents/MacOS/Hall Pass"
  run="$dest/Contents/MacOS/Hall Pass"
  # Avoid inheriting the installed app’s window restoration and crash prompts.
  plutil -replace CFBundleIdentifier -string "org.hallpass.qa.$(basename "$HALL_PASS_HOME")" "$dest/Contents/Info.plist"
  codesign --sign - --force --deep "$dest"
  cd "$HALL_PASS_HOME"
fi
if [[ "$HALL_PASS_SMOKE" == energy ]]; then
  # LaunchServices gives the benchmark a real foreground window even when
  # launched by a task runner without terminal focus.
  if [[ -z "${HALL_PASS_BUNDLE:-}" ]]; then
    dest="$HALL_PASS_HOME/QA.app"
    mkdir -p "$dest/Contents/MacOS"
    cp "$run" "$dest/Contents/MacOS/Hall Pass"
    plist="$dest/Contents/Info.plist"
    plutil -create xml1 "$plist"
    plutil -insert CFBundleExecutable -string "Hall Pass" "$plist"
    plutil -insert CFBundleIdentifier -string "org.hallpass.qa.$(basename "$HALL_PASS_HOME")" "$plist"
    plutil -insert CFBundlePackageType -string APPL "$plist"
    plutil -insert NSHighResolutionCapable -bool true "$plist"
    codesign --sign - --force "$dest"
  fi
  log="$HALL_PASS_HOME/energy.log"
  open -n -W --stdout "$log" --stderr "$HALL_PASS_HOME/energy.err" \
    --env PATH=/usr/bin:/bin --env "HALL_PASS_HOME=$HALL_PASS_HOME" \
    --env "HALL_PASS_MARKETPLACE_DIR=$HALL_PASS_MARKETPLACE_DIR" \
    --env HALL_PASS_OFFLINE=1 --env HALL_PASS_REGISTRY= --env HALL_PASS_SMOKE=energy \
    --env "HALL_PASS_NATIVE_LIGHT=${HALL_PASS_NATIVE_LIGHT:-1}" \
    --env "HALL_PASS_PORTRAIT_LAYER=${HALL_PASS_PORTRAIT_LAYER:-1}" \
    --env "HALL_PASS_ENERGY_CASES=${HALL_PASS_ENERGY_CASES:-}" "$dest"
  cat "$log" "$HALL_PASS_HOME/energy.err"
  test -f "$HALL_PASS_HOME/complete"
  exit
fi
passes=(first restart)
case "$HALL_PASS_SMOKE" in mac-studio|marketplace|cloud|cloud-reveal|quests|wisp|resize|ambient|navigation) passes=(first);; music) if [[ "$(uname -s)" != Darwin ]]; then passes=(first); fi;; esac
for pass in "${passes[@]}"; do
  PATH=/usr/bin:/bin "$run"
done
test -f "$HALL_PASS_HOME/complete"
