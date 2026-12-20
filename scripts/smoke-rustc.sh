#!/bin/bash
# Cargo fingerprints this absolute path for workspace crates only.
set -eu
# The configured wrapper may be this script, a link, or another checkout's
# copy. Consume the handoff before exec so a second copy cannot forward again.
parent=${HALL_PASS_PARENT_WRAPPER:-}
unset HALL_PASS_PARENT_WRAPPER
if [[ -n "$parent" && ! "$parent" -ef "$0" ]]; then
  exec "$parent" "$@"
fi
exec "$@"
