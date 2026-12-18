#!/bin/bash
# Test the distributable outside the checkout. No system preferences are changed.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p .build
session=$(mktemp -d "${TMPDIR:-/tmp}/hall-pass-offline.XXXXXX")
echo "Checking in $session"
ditto "${1:-dist/Hall Pass.app}" "$session/Hall Pass.app"
market="$PWD/marketplace"
cd "$session"
codesign --verify --deep --strict "Hall Pass.app"
hp="$session/Hall Pass.app/Contents/MacOS/Hall Pass"
res="$session/Hall Pass.app/Contents/Resources"
export HALL_PASS_HOME="$session/learner" HALL_PASS_OFFLINE=1 HALL_PASS_REGISTRY=""
export PATH=/usr/bin:/bin
unset HALL_PASS_MARKETPLACE_DIR
for content in modules marketplace registry curriculum Courses; do test ! -e "$res/$content"; done
"$hp" list > "$session/bare"
test ! -s "$session/bare"
export HALL_PASS_MARKETPLACE_DIR="$market"
"$hp" check-registry "$market/catalog.json"
"$hp" marketplace list
"$res/python/bin/python3.15" -ISB -c 'import json,sys;print(*[e["id"] for e in json.load(open(sys.argv[1]))["entries"]],sep="\n")' "$market/catalog.json" > "$session/listings"
while read -r id; do
  "$hp" marketplace install "$id"
done < "$session/listings"
unset HALL_PASS_MARKETPLACE_DIR
"$hp" list | tee "$session/installed"
cut -d' ' -f1 "$session/installed" | sort > "$session/ids"
sort "$session/listings" | cmp - "$session/ids"
"$hp" test-marketplace "$HALL_PASS_HOME/Modules"
# Decode the bytes in the actual installed lessons. Ask AVFoundation to check
# playability without launching another app or changing volume or preferences.
"$res/python/bin/python3.15" -ISB - "$HALL_PASS_HOME/Modules" "$market" <<'PY'
import base64, json, sys
from pathlib import Path
modules, market = map(Path, sys.argv[1:])
for mod, asset, name in [('org.hallpass.cs', 'cs05-halves', 'halves.mp4'),
                         ('org.hallpass.general', 'ge05-intervals', 'intervals.wav'),
                         ('org.hallpass.general', 'ge11-motif', 'motif.wav')]:
    m = json.loads((modules / (mod + '.json')).read_bytes())
    a = next(a for a in m['assets'] if a['id'] == asset)
    data = base64.b64decode(a['data'], validate=True)
    if not a['caption'] or data != (market / 'curriculum/media' / name).read_bytes():
        raise SystemExit('Missing caption or incorrect media for ' + asset)
    Path(name).write_bytes(data)
PY
osascript -l JavaScript <<'JXA'
ObjC.import('Foundation')
$.NSBundle.bundleWithPath('/System/Library/Frameworks/AVFoundation.framework').load
const asset = $.NSClassFromString('AVURLAsset')
for (const [file, kind] of [['halves.mp4', 'vide'], ['intervals.wav', 'soun'], ['motif.wav', 'soun']]) {
    const path = $.NSFileManager.defaultManager.currentDirectoryPath.stringByAppendingPathComponent(file)
    const item = asset.alloc.initWithURLOptions($.NSURL.fileURLWithPath(path), $())
    if (!item.isPlayable || Number(item.tracks.count) !== 1 || ObjC.unwrap(item.tracks.firstObject.mediaType) !== kind)
        throw Error('Unplayable local recording ' + file)
    console.log('Playable offline · ' + file)
}
JXA
"$hp" marketplace remove org.hallpass.general
"$hp" list > "$session/remaining"
if grep -q '^org.hallpass.general ' "$session/remaining"; then exit 1; fi
grep -q '^edu.fieldnotes ' "$session/remaining"
# Offline mode refuses the public feed, even with completely empty caches.
HALL_PASS_HOME="$session/disconnected" "$hp" marketplace list > "$session/offline.log"
test ! -s "$session/offline.log"
echo "Bare release, explicit installs, disconnected study and removal passed."
