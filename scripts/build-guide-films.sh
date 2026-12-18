#!/bin/sh
# Composite only the studio backdrop of the two ensemble recordings.
set -eu
cd "$(dirname "$0")/.."
for name in companions guide-emotions; do
  dest="website/films/$name"
  "${HALL_PASS_FFMPEG:-ffmpeg}" -v error -y -i "docs/screens/$name.mp4" \
    -filter_complex '[0:v]split[bg][fg];[bg]drawbox=color=0x090909:t=fill[black];[fg]format=rgba,colorkey=0x15141b:0.025:0.028[cast];[black][cast]overlay=format=auto,format=yuv420p' \
    -an -c:v libx264 -preset slow -threads 5 -crf 18 -movflags +faststart "$dest.mp4"
  "${HALL_PASS_FFMPEG:-ffmpeg}" -v error -y -i "$dest.mp4" -frames:v 1 -q:v 2 "$dest.jpg"
done
