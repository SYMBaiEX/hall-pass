#!/bin/bash
# Cargo fingerprints this absolute path for workspace crates only.
set -eu
if [[ -n "${HALL_PASS_PARENT_WRAPPER:-}" ]]; then
  exec "$HALL_PASS_PARENT_WRAPPER" "$@"
fi
exec "$@"
