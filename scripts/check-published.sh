#!/bin/bash
# Run from the signed release checkout. Never publish, install or launch the learner app.
set -euo pipefail
if [[ $# -lt 1 || $# -gt 2 || ! $1 =~ ^[1-9][0-9]*$ ]]; then
  echo 'Usage: npm run mac:check-live -- RUN_ID ["/path/to/previous/Hall Pass.app"]' >&2
  exit 2
fi

tools=$(cd "$(dirname "$0")" && pwd -P)
cd "$(git rev-parse --show-toplevel)"
python=.build/python/bin/python3.15
if [[ ! -x $python ]]; then
  echo "Use the signing checkout with its packaged Python at $python." >&2
  exit 1
fi
for file in dist/notarized/{appcast.xml,Hall-Pass-macOS-arm64.{dmg,zip}{,.sha256}}; do
  [[ -s $file ]] || { echo "Missing signed release file: $file" >&2; exit 1; }
done
team=$(git config --local --get hallpass.signingTeam)
if [[ $# == 2 ]]; then
  previous=$(cd "$2" && pwd -P)
  [[ -f "$previous/Contents/Info.plist" ]] || { echo 'Choose an earlier Hall Pass.app.' >&2; exit 1; }
fi
sdk=$(./scripts/sparkle.sh)
"$python" -ISB scripts/appcast.py "$sdk" verify
./scripts/verify-dmg.sh dist/notarized/Hall-Pass-macOS-arm64.dmg "$team"
"$python" -ISB "$tools/verify-public-release.py" "$1"
[[ $# == 2 ]] || exit 0

# Only load Sparkle from a trusted earlier distribution. Keep any updater
# preferences, cache and process state in this check's temporary directory.
"$python" -ISB scripts/sign_macos.py verify "$team" "$previous"
xcrun stapler validate "$previous"
if [[ $(plutil -extract SUPublicEDKey raw "$previous/Contents/Info.plist") != "$(cat scripts/sparkle-public-key.txt)" ]]; then
  echo 'The previous app uses a different update key.' >&2
  exit 1
fi
# The appcast has already passed appcast.py verification, including its
# version, build number, bundle identifier, ZIP URL and both signatures.
target=$("$python" -ISB - <<'PY'
from xml.etree import ElementTree as ET
item = ET.parse("dist/notarized/appcast.xml").find("./channel/item")
ns = "{http://www.andymatuschak.org/xml-namespaces/sparkle}"
print(item.findtext(ns + "shortVersionString"), item.findtext(ns + "version"))
PY
)
read -r version build <<< "$target"

work=$(mktemp -d "$PWD/.build/update-probe.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir "$work/home" "$work/temp"
frameworks="$previous/Contents/Frameworks"
xcrun clang -fobjc-arc -framework Foundation -framework AppKit \
  -F"$frameworks" -framework Sparkle -Xlinker -rpath -Xlinker "$frameworks" \
  -o "$work/probe" "$tools/probe-mac-update.m"
env -i PATH=/usr/bin:/bin HOME="$work/home" CFFIXED_USER_HOME="$work/home" \
  TMPDIR="$work/temp" "$work/probe" "$previous" "$version" "$build"
