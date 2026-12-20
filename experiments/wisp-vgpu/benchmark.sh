#!/bin/sh
# One synchronized control pair per route and round, never multiple pairs at once.
set -eu
cd "$(dirname "$0")/../.."
out=.build/wisp-vgpu
variant=${1:-studio}
case "$variant" in
  studio) fixture=studio ;;
  vgpu) fixture=public ;;
  packed-gl) fixture=gl ;;
  *) echo "Choose studio, vgpu or packed-gl" >&2; exit 1 ;;
esac
TOGETHER=1 VERIFY_WISP="$variant" CHECK=1 POINTER=1 COMPARE=website/public \
  node scripts/benchmark-public.cjs "$out/$fixture" "${2:-6}"
