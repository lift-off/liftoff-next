#!/usr/bin/env bash
# The Tauri command line in the version that all release tools use. Only releases need it, not the app.
set -euo pipefail
exec npx --yes @tauri-apps/cli@2.13.1 "$@"
