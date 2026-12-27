#!/usr/bin/env bash
# Puts a version on GitHub Releases: collects the files, writes latest.json and creates a DRAFT with the tag
# v<version>. Installed apps see the version only when the release is public. An older draft of the version is replaced.
#
#   tools/release/publish.sh              # a draft to look at on GitHub
#   tools/release/publish.sh --publish    # public at once
#
# Before that, for the same commit on main:
#   1. Set the version in Cargo.toml and write docs/releases/<version>.de.md and .en.md, then push.
#   2. tools/release/build_macos.sh
#   3. gh workflow run release-builds.yml    # Windows and Linux
set -euo pipefail
cd "$(dirname "$0")/../.."

MODE=--draft
case "${1:-}" in
  "") ;;
  --publish) MODE=--latest ;;
  *) echo "Unknown option: $1" >&2; exit 1 ;;
esac

fail() {
  echo "$1" >&2
  exit 1
}

[[ -z "$(git status --porcelain)" ]] || fail "Commit your changes first."
git fetch --quiet --tags origin main
COMMIT="$(git rev-parse HEAD)"
git merge-base --is-ancestor HEAD origin/main || fail "Push to main first."

VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)"
[[ -n "$VERSION" ]] || fail "No version in Cargo.toml."
TAG="v$VERSION"
TITLE="Liftoff $VERSION"
[[ "$VERSION" != 0.* ]] || TITLE="$TITLE Beta"
[[ -z "$(git ls-remote --tags origin "$TAG")" ]] || fail "The tag $TAG exists already."
IS_DRAFT="$(gh release view "$TAG" --json isDraft --jq .isDraft 2>/dev/null || true)"
[[ "$IS_DRAFT" != "false" ]] || fail "The release $TAG is public already."
for language in de en; do
  [[ -s "docs/releases/$VERSION.$language.md" ]] || fail "docs/releases/$VERSION.$language.md is missing."
done

MACOS="target/release-files/macos"
DMG="$MACOS/Liftoff-$VERSION.dmg"
[[ -f "$DMG" ]] || fail "$DMG is missing, run tools/release/build_macos.sh first."
[[ "$(cat "$MACOS/commit.txt")" == "$COMMIT" ]] || fail "The macOS build is from another commit, run tools/release/build_macos.sh again."
xcrun stapler validate "$DMG" >/dev/null || fail "$DMG is not notarized."

RUN="$(gh run list --workflow release-builds.yml --commit "$COMMIT" --status success --limit 5 \
  --json databaseId,displayTitle --jq '[.[] | select(.displayTitle == "Release builds")][0].databaseId // empty')"
[[ -n "$RUN" ]] || fail "No finished build for Windows and Linux of this commit. Run: gh workflow run release-builds.yml"

WORK="target/release-files/publish"
rm -rf target/release-files/publish
mkdir -p "$WORK/builds" "$WORK/packages" "$WORK/upload"
gh run download "$RUN" --dir "$WORK/builds"
cp "$MACOS/Liftoff-$VERSION.app.tar.gz" "$MACOS/Liftoff-$VERSION.app.tar.gz.sig" "$WORK/packages"

# Gives the only package with this ending the name of the release, and also its signature.
take() {
  local found
  found="$(find "$WORK/builds" -type f -name "*$1")"
  [[ -n "$found" && "$(wc -l <<<"$found")" -eq 1 ]] || fail "Expected one *$1 in the builds, found: ${found:-none}"
  cp "$found" "$WORK/packages/$2"
  cp "$found.sig" "$WORK/packages/$2.sig"
}
take "-setup.exe" "Liftoff-$VERSION-setup.exe"
take ".deb" "Liftoff-$VERSION.deb"
take ".rpm" "Liftoff-$VERSION.rpm"

python3 tools/release/latest_json.py "$WORK/packages" "$VERSION" "$WORK/upload/latest.json"
cp "$DMG" "$WORK/packages/Liftoff-$VERSION.app.tar.gz" "$WORK/upload"
# The website links the names without a version under releases/latest/download.
cp "$DMG" "$WORK/upload/Liftoff.dmg"
for ending in -setup.exe .deb .rpm; do
  cp "$WORK/packages/Liftoff-$VERSION$ending" "$WORK/upload"
  cp "$WORK/packages/Liftoff-$VERSION$ending" "$WORK/upload/Liftoff$ending"
done

{
  echo "## Deutsch"
  echo
  cat "docs/releases/$VERSION.de.md"
  echo
  echo "## English"
  echo
  cat "docs/releases/$VERSION.en.md"
  echo
  echo "## Download"
  echo
  echo "- macOS: **Liftoff.dmg**"
  echo "- Windows: **Liftoff-setup.exe**"
  echo "- Debian, Ubuntu: **Liftoff.deb**"
  echo "- Fedora, openSUSE: **Liftoff.rpm**"
  echo
  echo "The other files are for the updates in the app."
  echo
  echo "**Windows:** Liftoff ist noch nicht signiert, darum warnt Windows beim Setup. Klicke auf «Weitere Informationen», dann auf «Trotzdem ausführen». / Liftoff is not signed yet, so Windows warns about the setup. Click \"More info\", then \"Run anyway\"."
  echo
  echo "**Feedback:** [GitHub Issues](https://github.com/lift-off/liftoff-next/issues/new/choose), liftoff@idev.ch"
} > "$WORK/notes.md"

if [[ "$(gh repo view --json visibility --jq .visibility)" != "PUBLIC" ]]; then
  echo "⚠️  The repository is not public, so installed apps cannot see the release."
fi
# Never --prerelease, not even for a beta: GitHub leaves it out of releases/latest, where the app and the website look.
if [[ "$IS_DRAFT" == "true" ]]; then
  echo "▸ Replacing the old draft…"
  gh release delete "$TAG" --yes
fi
# gh creates the tag together with the release, so a failed upload leaves no tag behind.
gh release create "$TAG" "$WORK/upload"/* --target "$COMMIT" --title "$TITLE" --notes-file "$WORK/notes.md" "$MODE"
