#!/bin/bash
# Replay the standard smoke test's second launch in each alternative palette.
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v cargo >/dev/null; then source "$HOME/.cargo/env"; fi
seed=$(head -1 "${1:?Pass the evidence directory from scripts/verify.sh}/standard")
for marker in .test-profile restart complete; do test -f "$seed/$marker"; done
export HALL_PASS_REGISTRY="" HALL_PASS_SMOKE=standard HALL_PASS_OFFLINE=1
unset HALL_PASS_COMPACT
cargo build --release --locked --offline --features visual-tests
stage=$(mktemp -d "$PWD/.build/medals.XXXXXX")
echo "$stage"
capture() {
  export HALL_PASS_HOME="$stage/$1"
  mkdir "$HALL_PASS_HOME"
  cp -R "$seed"/{.test-profile,restart,LastGood,Modules,progress.json,demo.json} "$HALL_PASS_HOME/"
  printf '{"scheme":"%s"}\n' "$1" > "$HALL_PASS_HOME/appearance.json"
  PATH=/usr/bin:/bin target/release/hall-pass
  test -f "$HALL_PASS_HOME/complete"
  sips -Z 1320 "$HALL_PASS_HOME/awards.png" --out "$stage/awards-$2.png" >/dev/null
}
capture hall blue
capture paper parchment
capture grove evergreen
capture glacier glacier
capture iris iris
capture midnight contrast
cp "$stage"/awards-*.png docs/screens/
