#!/usr/bin/env bash
# From the commit on main to a draft on GitHub Releases, for all systems. Publishes nothing.
#
#   tools/release/release.sh
#
# Before that, set the version, write the release notes and push, see specs/infrastructure.md.
set -euo pipefail
cd "$(dirname "$0")/../.."

command -v cargo >/dev/null || export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
WORKFLOW=release-builds.yml

[[ "$(git branch --show-current)" == "main" ]] || { echo "Switch to main first." >&2; exit 1; }
[[ -z "$(git status --porcelain)" ]] || { echo "Commit your changes first." >&2; exit 1; }
git pull --quiet --ff-only
COMMIT="$(git rev-parse HEAD)"
[[ "$COMMIT" == "$(git rev-parse origin/main)" ]] || { echo "Push to main first." >&2; exit 1; }

# The newest build of this commit that has not failed.
find_run() {
  gh run list --workflow "$WORKFLOW" --commit "$COMMIT" --limit 5 --json databaseId,displayTitle,status,conclusion \
    --jq '[.[] | select(.displayTitle == "Release builds" and (.status != "completed" or .conclusion == "success"))][0].databaseId // empty'
}

RUN="$(find_run)"
if [[ -z "$RUN" ]]; then
  echo "▸ Starting the build for Windows and Linux on GitHub…"
  gh workflow run "$WORKFLOW" --ref main
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    sleep 3
    RUN="$(find_run)"
    [[ -z "$RUN" ]] || break
  done
  [[ -n "$RUN" ]] || { echo "GitHub did not start the build of $COMMIT." >&2; exit 1; }
fi

tools/release/build_macos.sh

echo "▸ Waiting for Windows and Linux…"
gh run watch "$RUN" --exit-status --interval 20 >/dev/null || { echo "The build on GitHub failed: gh run view $RUN" >&2; exit 1; }

tools/release/publish.sh
