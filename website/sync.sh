#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p media
cp ../Vendor/Geist/Geist-*.ttf media/
cp ../Art/AppIcon.svg media/
for page in home code paths practice awards market finder course-search certificates settings sidebar-collapsed ambient music-player; do
  cp "../docs/screens/$page.png" media/
done
cp ../docs/screens/interactions.mp4 media/
mkdir -p public
cp -R robots.txt *.html *.css *.js media public/
cp ../Vendor/GeistMono/GeistMono-Regular.ttf public/media/
cp ../Vendor/Geist/OFL.txt public/media/Geist-license.txt
cp ../Vendor/GeistMono/OFL.txt public/media/GeistMono-license.txt
python3 generate.py
cp ../Vendor/Alegreya/Alegreya.ttf public/media/
cp ../Vendor/Alegreya/OFL.txt public/media/Alegreya-license.txt
