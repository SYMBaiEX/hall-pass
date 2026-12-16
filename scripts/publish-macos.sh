#!/bin/bash
# Publish the already signed, notarized, and tested release for the pushed tag.
set -euo pipefail
cd "$(dirname "$0")/.."
notes=${1:?Supply a Markdown release notes file}
test -s "$notes"
repo=SYMBaiEX/hall-pass
base=Hall-Pass-macOS-arm64
assets=dist/notarized
team=$(git config --local --get hallpass.signingTeam)
sdk=$(./scripts/sparkle.sh)
python=.build/python/bin/python3.15
"$python" -ISB scripts/appcast.py "$sdk" verify
./scripts/verify-dmg.sh "$assets/$base.dmg" "$team"
version=$("$python" -ISB -c 'import tomllib; print(tomllib.load(open("Cargo.toml","rb"))["package"]["version"])')
tag=v$version
if [[ $(gh api "repos/$repo/commits/$tag" --jq .sha) != "$(git rev-parse HEAD)" ]]; then
  echo "Push the release tag for the current commit before publishing" >&2
  exit 1
fi
previous=$(gh api "repos/$repo/releases/latest" --jq .tag_name)
if [[ $previous != v0.1.16 ]]; then
  old=$(mktemp -d "$PWD/.build/previous-feed.XXXXXX")
  trap 'rm -rf "$old"' EXIT
  gh release download "$previous" --repo "$repo" -p appcast.xml -D "$old"
  "$sdk/bin/sign_update" --account org.hallpass.desktop --verify "$old/appcast.xml"
  "$python" -ISB - "$old/appcast.xml" "$assets/appcast.xml" <<'PY'
import sys
import xml.etree.ElementTree as ET

def number(file):
    return int(ET.parse(file).findtext('./channel/item/{http://www.andymatuschak.org/xml-namespaces/sparkle}version'))

if number(sys.argv[2]) <= number(sys.argv[1]):
    raise SystemExit("Increase CFBundleVersion before publishing")
PY
fi
gh release create "$tag" --repo "$repo" --verify-tag --latest --title "Hall Pass $version" \
  --notes-file "$notes" "$assets/$base.dmg" "$assets/$base.dmg.sha256" \
  "$assets/$base.zip" "$assets/$base.zip.sha256" "$assets/appcast.xml"
