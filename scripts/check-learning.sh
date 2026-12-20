#!/bin/bash
# A short local review after a batch of learner-facing changes. Use the same
# tracked GPUI pair as the deployed site and refuse a stale browser build.
set -euo pipefail
cd "$(dirname "$0")/.."
sh scripts/build-web-gpui.sh --check
sh website/sync.sh
node scripts/test-drawing-demo.cjs
node --test --test-concurrency=1 \
  --test-name-pattern='^(only submitted lessons|fresh GPUI,|reader recovers|real single-choice|new learner can)' \
  scripts/test-first-study.cjs scripts/test-web-marketplace.cjs \
  scripts/test-reader-access.cjs scripts/test-dashboard-theme.cjs
