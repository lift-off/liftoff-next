#!/usr/bin/env bash
# Publishes the tested draft of the version in Cargo.toml and checks the public downloads. From then on, installed apps
# offer the update. Only Marc decides this.
#
#   tools/release/go_live.sh
set -euo pipefail
cd "$(dirname "$0")/../.."

fail() {
  echo "$1" >&2
  exit 1
}

VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)"
TAG="v$VERSION"
REPOSITORY=https://github.com/lift-off/liftoff-next
FILES="latest.json Liftoff.dmg Liftoff-setup.exe Liftoff.deb Liftoff.rpm"

IS_DRAFT="$(gh release view "$TAG" --json isDraft --jq .isDraft)" || fail "There is no draft $TAG. Run tools/release/release.sh first."
if [[ "$IS_DRAFT" == "true" ]]; then
  ASSETS="$(gh release view "$TAG" --json assets --jq '.assets[].name')"
  for file in $FILES; do
    grep -qxF "$file" <<<"$ASSETS" || fail "$file is missing in the draft."
  done
  gh release edit "$TAG" --draft=false --prerelease=false --latest
fi

echo "▸ Checking the public downloads…"
is_public() {
  local latest file
  latest="$(curl -fsSL "$REPOSITORY/releases/latest/download/latest.json")" || return 1
  [[ "$(python3 -c 'import json, sys; print(json.load(sys.stdin)["version"])' <<<"$latest")" == "$VERSION" ]] || return 1
  for file in $FILES; do
    curl -fsSL --range 0-0 --output /dev/null "$REPOSITORY/releases/latest/download/$file" || return 1
  done
}
# GitHub needs a moment until "latest" points to the new version.
for _ in 1 2 3 4 5 6; do
  if is_public; then
    echo "✅ $TAG is public: $REPOSITORY/releases/tag/$TAG"
    exit 0
  fi
  sleep 10
done
fail "$TAG is published, but not all downloads work yet. Run this script again in a few minutes."
