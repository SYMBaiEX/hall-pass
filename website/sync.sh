#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p media
cp ../Art/AppIcon.svg media/
for page in home code paths practice awards market; do
  cp "../docs/screens/$page.png" media/
done
cp ../docs/screens/interactions.mp4 media/
mkdir -p public
cp -R robots.txt index.html style.css app.js media public/
