#!/bin/bash
# Verify both the signed update and the previous update before staging or publishing.
set -euo pipefail
cd "$(dirname "$0")/.."
previous=${1:?Supply the previous release tag}
repo=SYMBaiEX/hall-pass
base=Hall-Pass-macOS-arm64
assets=dist/notarized
team=$(git config --local --get hallpass.signingTeam)
sdk=$(./scripts/sparkle.sh)
python=.build/python/bin/python3.15
"$python" -ISB scripts/appcast.py "$sdk" verify
./scripts/verify-dmg.sh "$assets/$base.dmg" "$team"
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
