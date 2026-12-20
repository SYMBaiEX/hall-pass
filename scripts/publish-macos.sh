#!/bin/bash
# Stage all three desktops or publish a previously verified draft by ID.
set -euo pipefail
cd "$(dirname "$0")/.."
exec .build/python/bin/python3.15 -ISB scripts/publish-desktop.py "$@"
