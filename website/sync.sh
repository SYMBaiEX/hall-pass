#!/bin/sh
set -eu
cd "$(dirname "$0")"

# Validate the deployment before generating any client files.
if [ "${VERCEL_ENV:-}" = production ]; then
  node --input-type=module -e '
    import { delivery } from "./server/email.js"
    import { verifyDeployment } from "./server/targets.js"
    verifyDeployment()
    if (!delivery()) {
      console.error("Configure HP_EMAIL_FROM, HP_EMAIL_ACCOUNT_ID, HP_EMAIL_API_TOKEN and a separate HP_EMAIL_CODE_KEY (32+ bytes).")
      process.exit(1)
    }
  '
fi

# Replace the entire generated tree, including files from older, public lesson builds.
guest=$(mktemp -d ./public.XXXXXX)
trap 'rm -rf "$guest"' EXIT
mkdir "$guest/media"
cp -R gpui "$guest/gpui"
cp ../Vendor/MathJax/math.js "$guest/gpui/math.js"
cp ../Vendor/MathJax/LICENSE "$guest/gpui/math-LICENSE.txt"
cp -R orbit "$guest/orbit"
# Compile the same Earth lighting into the film and the browser's single shader.
cat orbit/earthrise.sksl >> "$guest/orbit/planet.frag"
rm "$guest/orbit/earthrise.sksl"
cp -R films "$guest/films"
# Offline desktop pilots may sync without installing the hosted site's packages.
if [ -f node_modules/gsap/dist/gsap.min.js ] || [ "${VERCEL:-}" = 1 ]; then
  cp node_modules/gsap/dist/gsap.min.js node_modules/gsap/dist/ScrollTrigger.min.js "$guest/"
else
  : > "$guest/gsap.min.js"
  : > "$guest/ScrollTrigger.min.js"
fi
if [ -d node_modules/pyodide ] || [ "${VERCEL:-}" = 1 ]; then
  mkdir "$guest/runtime"
  cp node_modules/pyodide/pyodide.js node_modules/pyodide/pyodide.asm.* node_modules/pyodide/python_stdlib.zip node_modules/pyodide/pyodide-lock.json "$guest/runtime/"
  cp node_modules/sql.js/LICENSE "$guest/runtime/sql-LICENSE.txt"
  cp node_modules/sql.js/dist/sql-wasm.js node_modules/sql.js/dist/sql-wasm.wasm "$guest/runtime/"
  cp ../Vendor/TypeScript/lib/* ../Vendor/TypeScript/*.txt "$guest/runtime/"
  cp ../src/typescript.js "$guest/runtime/check-ts.js"
fi
python3 blog.py "$guest"
cp billing.html billing.css billing.js "$guest/"
cp site.css device-data.js offline.js identity.js navigation.js sign-in.html sign-in.js desktop.html desktop.js desktop.css "$guest/"
cp offline-worker.js manifest.webmanifest offline.html "$guest/"
cp delete-account.html delete-account.js pricing.html access.js index.html landing.css landing.js activities.js sky.js base.css privacy.html records.css installer.css installer.js robots.txt "$guest/"
cp ../Vendor/Geist/Geist-*.ttf ../Vendor/GeistMono/GeistMono-Regular.ttf ../Art/AppIcon.svg ../Art/Brand/HallPass.svg ../Art/Brand/TouchIcon.png "$guest/media/"
cp ../Vendor/Geist/OFL.txt "$guest/media/Geist-license.txt"
cp ../Vendor/GeistMono/OFL.txt "$guest/media/GeistMono-license.txt"
mkdir "$guest/showcase"
cp ../docs/screens/installer.png "$guest/media/"
cp ../Vendor/Alegreya/Alegreya.ttf "$guest/media/"
cp ../Vendor/Alegreya/OFL.txt "$guest/media/Alegreya-license.txt"
for page in web-gpui guide-recommendation code market awards home guide-page certificates finder settings music-player; do
  cp "../docs/screens/$page.png" "$guest/showcase/"
done
if [ -n "${HP_STRIPE_KEY:-}" ]; then
  node --input-type=module - "$guest/pricing.html" <<'NODE'
import { readFileSync, writeFileSync } from 'node:fs'
import { billingTarget } from './server/targets.js'
import { prepareBilling } from './server/prepare-billing.js'
await prepareBilling(billingTarget())
const file = process.argv[2]
writeFileSync(file, readFileSync(file, 'utf8')
  .replace('href="/sign-in" data-study>Start studying', 'href="/billing">View Cloud plan'))
NODE
fi
rm -rf .study
mkdir -p .study/media
python3 -B generate.py
python3 frame.py "$guest"
# Local pilots can still assemble the original PNG/TTF site without npm.
if [ -d node_modules/sharp ] || [ "${VERCEL:-}" = 1 ]; then
  node scripts/marketing-assets.mjs "$guest"
fi
chmod 755 "$guest"
rm -rf ./public
mv "$guest" public

# Only the authenticated server may read this directory.
cp *.css *.js learn.html workspace.html curriculum.html profile.html settings.html lab.html .study/
# Share only the four practice examples and their drawings with the public
# directory. Installation, lesson data and recorded progress stay in the reader.
python3 -B - <<'PYTHON'
from pathlib import Path
import json
samples = json.loads(Path('../src/samples.json').read_text())
for item in samples:
    item['svg'] = Path('../Art/FieldGuide',item['art'] + '.svg').read_text()
# Keep the guest and offline reader search rules identical without another request.
search = Path('scripts/path-query.js').read_text()
Path('public/orbit/paths.js').write_text(search + Path('orbit/paths.js').read_text())
preview = '\n'.join(Path('scripts', name + '.js').read_text()
                    for name in ('lab-models', 'field-labs', 'subject-preview'))
for stylesheet in ('public/orbit/try-subject.css', '.study/catalog.css'):
    with Path(stylesheet).open('a') as css:
        css.write('\n' + Path('scripts/field-labs.css').read_text())
def with_preview(data, host, private=''):
    return ';(() => {\n' + data + json.dumps(samples) + ';\n' + private + preview + '\n' + Path(host).read_text() + '\n})()\n'
Path('public/orbit/try-subject.js').write_text(with_preview('const examples = ', 'orbit/try-subject.js'))
twists = json.loads(Path('../src/lesson_twists.json').read_text())
for item in twists:
    del item['nativeDigest']
# Only a lesson result uses the worked solution. Review and the public sampler
# do not need it, and neither should depend on the lesson reader being loaded.
questions = [{k:v for k,v in t.items() if k != 'steps'} for t in twists]
review = 'const reviewQuestions = ' + json.dumps(questions, separators=(',', ':')) + ';\n'
Path('.study/catalog.js').write_text(search + with_preview('window.hpExamples = ', 'catalog.js', review))
Path('.study/learn.js').write_text('window.hpLessonTwists = ' + json.dumps(twists) + ';\n' + Path('learn.js').read_text())
PYTHON
# The accessible lesson reader uses the same bundled thresholds and names as Rust and Wasm.
{ printf 'window.hpRewardRules = '; cat ../src/rewards.json; printf ';\n'; cat shell.js; } > .study/shell.js
cp public/desktop.html .study/desktop.html
cp -R public/media/. .study/media/
for page in home code paths practice awards market finder course-search certificates settings sidebar-collapsed ambient music-player; do
  cp "../docs/screens/$page.png" .study/media/
done
cp ../docs/screens/interactions.mp4 .study/media/
cp ../Vendor/Alegreya/Alegreya.ttf .study/media/
cp ../Vendor/Alegreya/OFL.txt .study/media/Alegreya-license.txt
node scripts/revision-dashboard.mjs
cp public/offline-worker.js .study/offline-worker.js
python3 mcp/build.py
if [ "${VERCEL:-}" = 1 ]; then python3 server/bundle.py; fi
