#!/bin/bash
# Build a signed Finder installer from the same stapled app that Sparkle receives.
set -euo pipefail
cd "$(dirname "$0")/.."
team=${1:?Expected a team ID}
[[ $team =~ ^[A-Z0-9]{10}$ ]]
python=.build/python/bin/python3.15
tools=.build/dmg-tools
if [ ! -x "$tools/bin/dmgbuild" ]; then
  /usr/bin/python3 -m venv "$tools"
fi
"$tools/bin/python" -c 'from importlib.metadata import version; assert [version(p) for p in ("dmgbuild","ds-store","mac-alias")] == ["1.6.5","1.3.1","2.2.2"]' 2>/dev/null ||
  "$tools/bin/python" -m pip install dmgbuild==1.6.5 ds-store==1.3.1 mac-alias==2.2.2
stage=$(mktemp -d "$PWD/.build/installer.XXXXXX")
trap 'rm -rf "$stage"' EXIT
base=Hall-Pass-macOS-arm64
(cd dist/notarized && shasum -a 256 -c "$base.zip.sha256")
ditto -x -k "dist/notarized/$base.zip" "$stage"
app="$stage/Hall Pass.app"
xcrun stapler validate "$app"
"$python" -ISB scripts/sign_macos.py verify "$team" "$app"
swift scripts/dmg-background.swift "$stage"
"$tools/bin/dmgbuild" -s scripts/dmg-settings.py -D "stage=$stage" "Hall Pass" "$stage/$base.dmg"
signer=$("$python" -ISB -c 'import runpy, sys; print(runpy.run_path("scripts/sign_macos.py")["identity"](sys.argv[1]))' "$team")
codesign --sign "$signer" --timestamp "$stage/$base.dmg"
codesign --verify --strict "$stage/$base.dmg"
mv "$stage/$base.dmg" dist/developer-id/
