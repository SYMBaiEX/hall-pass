#!/bin/bash
# Run only after Apple accepts the exact Developer ID ZIP. No submission or upload.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# != 1 || ! ${1:-} =~ ^[A-Z0-9]{10}$ ]]; then
  echo "Usage: $0 TEAM_ID" >&2
  exit 2
fi

zipname=Hall-Pass-macOS-arm64.zip
(cd dist/developer-id && shasum -a 256 -c "$zipname.sha256")
stage=$(mktemp -d "$PWD/.build/staple.XXXXXX")
trap 'rm -rf "$stage"' EXIT
ditto -x -k "dist/developer-id/$zipname" "$stage"
app="$stage/Hall Pass.app"
.build/python/bin/python3.15 -ISB scripts/sign_macos.py verify "$1" "$app"
xcrun stapler staple "$app"
ditto -c -k --sequesterRsrc --keepParent "$app" "$stage/$zipname"
ditto -x -k "$stage/$zipname" "$stage/unpacked"
final="$stage/unpacked/Hall Pass.app"
xcrun stapler validate "$final"
.build/python/bin/python3.15 -ISB scripts/sign_macos.py verify "$1" "$final"
spctl --assess --type execute --verbose=4 "$final"
(cd "$stage" && shasum -a 256 "$zipname" > "$zipname.sha256")
mkdir -p dist/notarized
mv "$stage/$zipname" "$stage/$zipname.sha256" dist/notarized/
echo "Verified $PWD/dist/notarized/$zipname"
