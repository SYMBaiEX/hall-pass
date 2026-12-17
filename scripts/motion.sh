#!/bin/bash
# Record only the live GPUI scene of a disposable profile. Requires a visible window.
set -euo pipefail
cd "$(dirname "$0")/.."
encoder="${HALL_PASS_FFMPEG:-ffmpeg}"
"$encoder" -version >/dev/null
if [[ $# == 0 ]]; then
  log=$(mktemp)
  trap 'rm -f "$log"' EXIT
  HALL_PASS_RECORD="${HALL_PASS_RECORD:-1}" CARGO_NET_OFFLINE=true scripts/smoke.sh ambient | tee "$log"
  profile=$(head -1 "$log")
else
  profile=$1
fi
test -f "$profile/.test-profile" && test -f "$profile/complete" || exit 1
frames="$profile/frames"
name=ambient
case "$(cat "$profile/complete")" in
  interactions) name=interactions ;;
  rewards) name=rewards ;;
  guide-chat) name=guide-chat ;;
esac
# Refuse to speed up or slow down a recording dropped by a busy desktop.
rate=12
if [[ -f "$frames/fps" ]]; then rate=$(cat "$frames/fps"); fi
case "$rate" in 12|24|36|60) ;; *) exit 1 ;; esac
awk -F, -v rate="$rate" '{ lag=$2-(NR-1)*1000/rate; if (lag>170 || lag< -100) bad=1 } END{exit (NR!=20*rate || bad)}' "$frames/timestamps.csv"
"$encoder" -loglevel error -y -framerate "$rate" -i "$frames/%04d.png" \
  -vf scale=1320:890:flags=lanczos -c:v libx264 -crf 13 -pix_fmt yuv420p \
  -movflags +faststart "$profile/$name.mp4"
cp "$profile/$name.mp4" "docs/screens/$name.mp4"
if [[ "$name" == interactions ]]; then
  sips -Z 1320 "$frames/0119.png" --out docs/screens/progress.png >/dev/null
fi
