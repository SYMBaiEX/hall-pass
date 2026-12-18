#!/bin/bash
# Check the last bundled Mac release against an isolated, disconnected library.
set -euo pipefail
cd "$(dirname "$0")/.."
hp=${1:-"$PWD/target/release/hall-pass"}
home=$(mktemp -d "$PWD/.build/market-upgrade.XXXXXX")
trap 'rm -rf "$home"' EXIT
export HALL_PASS_HOME="$home" HALL_PASS_OFFLINE=1 HALL_PASS_MARKETPLACE_DIR="$PWD/marketplace"
mkdir "$home/Modules"
file="$home/Modules/edu.fieldnotes.json"
git show v0.1.26:registry/packages/edu.fieldnotes.json > "$file"
"$hp" list | grep -F 'edu.fieldnotes v1.0.0'
# The old release distributed these exact bytes. Private edits must use a new ID.
printf ' ' >> "$file"
if "$hp" list 2>/dev/null | grep -q 'edu.fieldnotes'; then
  echo "Unverified edits entered the synced library" >&2
  exit 1
fi
git show v0.1.26:registry/packages/edu.fieldnotes.json > "$file"
"$hp" marketplace install edu.fieldnotes
cmp "$file" marketplace/packages/edu.fieldnotes.json
"$hp" list | grep -F 'edu.fieldnotes'
