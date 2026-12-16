#!/bin/bash
# Test the distributable outside the checkout. No system preferences are changed.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p .build
session=$(mktemp -d "${TMPDIR:-/tmp}/hall-pass-offline.XXXXXX")
echo "Checking in $session"
ditto "${1:-dist/Hall Pass.app}" "$session/Hall Pass.app"
cd "$session"
codesign --verify --deep --strict "Hall Pass.app"
hp="$session/Hall Pass.app/Contents/MacOS/Hall Pass"
res="$session/Hall Pass.app/Contents/Resources"
export HALL_PASS_HOME="$session/learner" HALL_PASS_OFFLINE=1 HALL_PASS_REGISTRY=""
export PATH=/usr/bin:/bin
"$hp" test-builtins
"$hp" list > "$session/builtins"
# Decode the bytes in the actual installed lessons. Ask AVFoundation to check
# playability without launching another app or changing volume or preferences.
"$res/python/bin/python3.15" -ISB - "$res" <<'PY'
import base64, json, sys
from pathlib import Path
res = Path(sys.argv[1])
for mod, asset, name in [('7-org.hallpass.cs', 'cs05-halves', 'halves.mp4'),
                         ('8-org.hallpass.general', 'ge05-intervals', 'intervals.wav'),
                         ('8-org.hallpass.general', 'ge11-motif', 'motif.wav')]:
    m = json.loads((res / 'modules' / (mod + '.json')).read_bytes())
    a = next(a for a in m['assets'] if a['id'] == asset)
    data = base64.b64decode(a['data'], validate=True)
    if not a['caption'] or data != (res / 'curriculum/media' / name).read_bytes():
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
for path in vibe-coding agentic-engineering cs general; do
  test "$(grep -Fc "org.hallpass.$path " "$session/builtins")" = 1
  if grep -Fq "local.hallpass.$path " "$session/builtins"; then
    echo "Unexpected standalone copy of $path in the built-in catalog" >&2
    exit 1
  fi
done
"$hp" check-registry "$res/registry/catalog.json"
"$hp" validate "$res/templates/starter.json"
"$hp" install "$res/templates/starter.json"
"$hp" install "$res/registry/packages/edu.fieldnotes.json"
"$hp" list | tee "$session/installed"
grep -q 'example.readings' "$session/installed"
grep -q 'edu.fieldnotes' "$session/installed"
# Exercise the real HTTP adapter with a fixture, failing before a socket can open.
sed 's|"packages/edu.fieldnotes.json"|"https://raw.githubusercontent.com/example/offline/0000000000000000000000000000000000000000/packages/edu.fieldnotes.json"|' \
  "$res/registry/catalog.json" > "$session/pinned.json"
if "$hp" check-registry "$session/pinned.json" > "$session/offline.log" 2>&1; then
  echo "Expected offline mode to reject a remote package" >&2
  exit 1
fi
grep -q 'Offline mode' "$session/offline.log"
echo "Release package passed in offline mode."
