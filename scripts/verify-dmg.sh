#!/bin/bash
# Check the actual read-only volume and compare it with the Sparkle download.
set -euo pipefail
cd "$(dirname "$0")/.."
dmg=${1:?Expected installer path}
team=${2:?Expected team ID}
stage=$(mktemp -d "$PWD/.build/dmg-test.XXXXXX")
volume="$stage/volume"
mkdir "$volume"
hdiutil verify "$dmg" >/dev/null
codesign --verify --strict "$dmg"
if [ "${3:-}" != before-notarization ]; then
  xcrun stapler validate "$dmg"
  spctl --assess --type open --context context:primary-signature --verbose=4 "$dmg"
fi
hdiutil attach "$dmg" -nobrowse -readonly -mountpoint "$volume" >/dev/null
trap 'hdiutil detach "$volume" >/dev/null && rm -rf "$stage"' EXIT
test "$(readlink "$volume/Applications")" = /Applications
test -s "$volume/.DS_Store"
app="$volume/Hall Pass.app"
xcrun stapler validate "$app"
.build/python/bin/python3.15 -ISB scripts/sign_macos.py verify "$team" "$app"
ditto -x -k dist/notarized/Hall-Pass-macOS-arm64.zip "$stage/unpacked"
.build/python/bin/python3.15 -ISB - "$stage/unpacked/Hall Pass.app" "$app" <<'PY'
from pathlib import Path
import filecmp
import sys

def files(root):
    return {p.relative_to(root): p.readlink() if p.is_symlink() else None
            for p in root.rglob('*') if p.is_symlink() or p.is_file()}

zip_app, disk_app = map(Path, sys.argv[1:])
contents = files(zip_app)
if contents != files(disk_app):
    raise SystemExit('Installer and update have different files or symlinks')
for name, link in contents.items():
    if link is None and not filecmp.cmp(zip_app / name, disk_app / name, shallow=False):
        raise SystemExit(f'Installer file differs from update: {name}')
PY
echo "Verified the Applications shortcut and matching Hall Pass app on the installer"
