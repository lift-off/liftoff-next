#!/usr/bin/env bash
# Builds Liftoff for macOS, for Apple and Intel processors, signed and notarized.
#
#   tools/release/build_macos.sh
#   SKIP_NOTARIZE=1 tools/release/build_macos.sh    # signed only
#
# Writes to target/release-files/macos: the DMG for people, the .app.tar.gz with its .sig for the updates in the app,
# and the commit. Further arguments go to "tauri build".
#
# Needs the update key in TAURI_SIGNING_PRIVATE_KEY_PATH (or TAURI_SIGNING_PRIVATE_KEY) and its password in
# TAURI_SIGNING_PRIVATE_KEY_PASSWORD.
#
# Once per Mac:
#   rustup target add x86_64-apple-darwin
#   xcrun notarytool store-credentials liftoff-notary --apple-id <apple-id> --team-id UYT5K989XD
#
# For tests without the certificate: SIGNING_IDENTITY=- (ad hoc) and TARGET=aarch64-apple-darwin.
set -euo pipefail
cd "$(dirname "$0")/../.."

TEAM_ID="UYT5K989XD"
TARGET="${TARGET:-universal-apple-darwin}"
OUT="$PWD/target/release-files/macos"
WORK="$PWD/target/release-files/macos-work"
APP="$PWD/target/$TARGET/release/bundle/macos/Liftoff.app"
TAURI="$PWD/tools/release/tauri.sh"

[[ -n "${TAURI_SIGNING_PRIVATE_KEY_PATH:-}${TAURI_SIGNING_PRIVATE_KEY:-}" ]] || {
  echo "Set TAURI_SIGNING_PRIVATE_KEY_PATH to the update key." >&2
  exit 1
}

IDENTITY="${SIGNING_IDENTITY:-$(security find-identity -v -p codesigning | sed -n "s/.*\"\(Developer ID Application: .*($TEAM_ID)\)\"/\1/p" | head -1)}"
[[ -n "$IDENTITY" ]] || { echo "No Developer ID Application certificate of team $TEAM_ID in the keychain." >&2; exit 1; }

if [[ "${SKIP_NOTARIZE:-0}" != "1" ]]; then
  PROFILE=""
  for candidate in ${NOTARY_PROFILE:-liftoff-notary runa-notary sylvra-notary}; do
    if xcrun notarytool history --keychain-profile "$candidate" >/dev/null 2>&1; then
      PROFILE="$candidate"
      break
    fi
  done
  [[ -n "$PROFILE" ]] || { echo "No notary profile in the keychain, see the top of this script." >&2; exit 1; }
fi

COMMIT="$(git rev-parse HEAD)"
[[ -z "$(git status --porcelain)" ]] || COMMIT="$COMMIT with changes"

rm -rf target/release-files/macos target/release-files/macos-work
mkdir -p "$OUT" "$WORK"

echo "▸ Building…"
(cd apps/desktop && npm ci --no-audit --no-fund && npm run build)
# The build runs code of all dependencies, so it must not see the update key.
# With Apple credentials in the environment, Tauri would notarize on its own.
(
  unset TAURI_SIGNING_PRIVATE_KEY TAURI_SIGNING_PRIVATE_KEY_PATH TAURI_SIGNING_PRIVATE_KEY_PASSWORD
  unset APPLE_ID APPLE_PASSWORD APPLE_API_KEY APPLE_API_ISSUER
  cd apps/desktop
  APPLE_SIGNING_IDENTITY="$IDENTITY" "$TAURI" build --ci --target "$TARGET" --bundles app "$@"
)
codesign --verify --deep --strict "$APP"
VERSION="$(/usr/libexec/PlistBuddy -c "Print CFBundleShortVersionString" "$APP/Contents/Info.plist")"
DMG="$OUT/Liftoff-$VERSION.dmg"
TITLE="Liftoff $VERSION"
[[ "$VERSION" != 0.* ]] || TITLE="$TITLE Beta"
ARCHIVE="$OUT/Liftoff-$VERSION.app.tar.gz"

notarize() {
  xcrun notarytool submit "$1" --keychain-profile "$PROFILE" --wait
}

if [[ "${SKIP_NOTARIZE:-0}" != "1" ]]; then
  echo "▸ Notarizing the app (a few minutes)…"
  ditto -c -k --keepParent "$APP" "$WORK/Liftoff.zip"
  notarize "$WORK/Liftoff.zip"
  xcrun stapler staple "$APP"
  spctl --assess --type execute -v "$APP"
fi

echo "▸ Packing the update…"
COPYFILE_DISABLE=1 tar -czf "$ARCHIVE" -C "$(dirname "$APP")" Liftoff.app
"$TAURI" signer sign --app-version "$VERSION" "$ARCHIVE" >/dev/null

echo "▸ Creating the DMG…"
INSTALLER="$PWD/apps/desktop/src-tauri/installer"
python3 -m venv "$WORK/venv"
"$WORK/venv/bin/pip" install --quiet --disable-pip-version-check --require-hashes -r tools/release/requirements.txt
tiffutil -cathidpicheck "$INSTALLER/dmg-background.png" "$INSTALLER/dmg-background@2x.png" -out "$WORK/background.tiff" >/dev/null
"$WORK/venv/bin/dmgbuild" -s tools/release/dmg_settings.py -D "app=$APP" -D "background=$WORK/background.tiff" \
  -D "icon=$PWD/apps/desktop/src-tauri/icons/icon.icns" "$TITLE" "$DMG" >/dev/null
MOUNT="$WORK/mount"
mkdir "$MOUNT"
hdiutil attach -quiet -nobrowse -readonly -mountpoint "$MOUNT" "$DMG"
SIGNATURE_OK=1
codesign --verify --deep --strict "$MOUNT/Liftoff.app" || SIGNATURE_OK=0
hdiutil detach -quiet "$MOUNT"
[[ "$SIGNATURE_OK" == "1" ]] || { echo "The signature of the app in the DMG is broken." >&2; exit 1; }
if [[ "$IDENTITY" != "-" ]]; then codesign --sign "$IDENTITY" --timestamp "$DMG"; fi

if [[ "${SKIP_NOTARIZE:-0}" == "1" ]]; then
  echo "⚠️  Not notarized, so not for a release."
else
  echo "▸ Notarizing the DMG…"
  notarize "$DMG"
  xcrun stapler staple "$DMG"
  spctl --assess --type open --context context:primary-signature -v "$DMG"
fi

echo "$COMMIT" > "$OUT/commit.txt"
echo "✅ $OUT (version $VERSION)"
