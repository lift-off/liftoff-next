#!/usr/bin/env bash
# Builds Liftoff for macOS, for Apple and Intel processors, signed and notarized.
#
#   tools/release/build_macos.sh
#   SKIP_NOTARIZE=1 tools/release/build_macos.sh    # signed only
#
# Writes to target/release-files/macos: the DMG for people, the .app.tar.gz with its .sig for the updates in the app,
# and the commit. Further arguments go to "tauri build".
#
# Takes the update key from ~/.tauri/liftoff.key and its password from the keychain. macOS asks before it hands out the
# password. Without an entry in the keychain, the script asks for it. TAURI_SIGNING_PRIVATE_KEY_PATH and TAURI_SIGNING_PRIVATE_KEY_PASSWORD override both.
#
# Once per Mac:
#   rustup target add x86_64-apple-darwin
#   xcrun notarytool store-credentials liftoff-notary --apple-id <apple-id> --team-id UYT5K989XD
#   security add-generic-password -a "$USER" -s liftoff-update-key -T "" -w    # stores the password of the update key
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

UPDATE_KEY="${TAURI_SIGNING_PRIVATE_KEY_PATH:-$HOME/.tauri/liftoff.key}"
[[ -f "$UPDATE_KEY" ]] || { echo "The update key $UPDATE_KEY is missing." >&2; exit 1; }
if [[ -n "${TAURI_SIGNING_PRIVATE_KEY_PASSWORD+set}" ]]; then
  UPDATE_KEY_PASSWORD="$TAURI_SIGNING_PRIVATE_KEY_PASSWORD"
else
  echo "▸ Reading the password of the update key. If macOS asks for permission, allow it."
  UPDATE_KEY_PASSWORD="$(security find-generic-password -s liftoff-update-key -w 2>/dev/null)" || UPDATE_KEY_PASSWORD=""
fi
# The build runs code of all dependencies, so it must not see the update key.
unset TAURI_SIGNING_PRIVATE_KEY TAURI_SIGNING_PRIVATE_KEY_PATH TAURI_SIGNING_PRIVATE_KEY_PASSWORD

# sign_update <file> <version>
sign_update() {
  TAURI_SIGNING_PRIVATE_KEY_PATH="$UPDATE_KEY" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="$UPDATE_KEY_PASSWORD" \
    "$TAURI" signer sign --app-version "$2" "$1" >/dev/null
}

echo "▸ Testing the update key…"
TEST_FOLDER="$(mktemp -d)"
trap 'rm -rf "$TEST_FOLDER"' EXIT
echo test > "$TEST_FOLDER/test"
until [[ -n "$UPDATE_KEY_PASSWORD" ]] && sign_update "$TEST_FOLDER/test" 0.0.0 </dev/null; do
  [[ -t 0 ]] || { echo "The update key does not open. Is the right password in the keychain?" >&2; exit 1; }
  IFS= read -rsp "Password of the update key (Ctrl+C to stop): " UPDATE_KEY_PASSWORD
  echo
done

# The SHA-1 of the certificate, because codesign does not find the name with its "ü".
IDENTITY="${SIGNING_IDENTITY:-$(security find-identity -v -p codesigning | sed -n "s/^.* \([0-9A-F]\{40\}\) \"Developer ID Application: .*($TEAM_ID)\".*/\1/p" | head -1)}"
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
tools/release/build_cli.sh "$TARGET"
# With Apple credentials in the environment, Tauri would notarize on its own.
(
  unset APPLE_ID APPLE_PASSWORD APPLE_API_KEY APPLE_API_ISSUER
  cd apps/desktop
  APPLE_SIGNING_IDENTITY="$IDENTITY" "$TAURI" build --ci --target "$TARGET" --bundles app --config src-tauri/tauri.cli.conf.json "$@"
)
codesign --verify --deep --strict "$APP"
"$APP/Contents/MacOS/liftoff" airfoils search "JX-GT3-100" | grep -q "JX-GT3-100" || {
  echo "The command line does not find the airfoils of the app." >&2
  exit 1
}
# The Finder writes accents in another form. For macOS the installed app is then damaged.
if LC_ALL=C find "$APP" -print | LC_ALL=C grep '[^ -~]'; then
  echo "These file names must be plain ASCII." >&2
  exit 1
fi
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
sign_update "$ARCHIVE" "$VERSION"
tar -xzf "$ARCHIVE" -C "$TEST_FOLDER"
codesign --verify --deep --strict "$TEST_FOLDER/Liftoff.app"
rm -rf "$TEST_FOLDER/Liftoff.app"

echo "▸ Creating the DMG…"
INSTALLER="$PWD/apps/desktop/src-tauri/installer"
python3 -m venv "$WORK/venv"
"$WORK/venv/bin/pip" install --quiet --disable-pip-version-check --require-hashes -r tools/release/requirements.txt
tiffutil -cathidpicheck "$INSTALLER/dmg-background.png" "$INSTALLER/dmg-background@2x.png" -out "$WORK/background.tiff" >/dev/null
"$WORK/venv/bin/dmgbuild" -s tools/release/dmg_settings.py -D "app=$APP" -D "background=$WORK/background.tiff" \
  -D "icon=$PWD/apps/desktop/src-tauri/icons/icon.icns" "$TITLE" "$DMG" >/dev/null
if [[ "$IDENTITY" != "-" ]]; then codesign --sign "$IDENTITY" --timestamp "$DMG"; fi

if [[ "${SKIP_NOTARIZE:-0}" == "1" ]]; then
  echo "⚠️  Not notarized, so not for a release."
else
  echo "▸ Notarizing the DMG…"
  notarize "$DMG"
  xcrun stapler staple "$DMG"
  spctl --assess --type open --context context:primary-signature -v "$DMG"
fi

echo "▸ Installing from the DMG like a user…"
MOUNT="$WORK/mount"
mkdir "$MOUNT"
hdiutil attach -quiet -nobrowse -readonly -mountpoint "$MOUNT" "$DMG"
COPIED=1
cp -R "$MOUNT/Liftoff.app" "$TEST_FOLDER" || COPIED=0
hdiutil detach -quiet "$MOUNT"
[[ "$COPIED" == "1" ]] || { echo "The app cannot be copied from the DMG." >&2; exit 1; }
xattr -w com.apple.quarantine "0083;$(printf %x "$(date +%s)");Safari;" "$TEST_FOLDER/Liftoff.app"
codesign --verify --deep --strict "$TEST_FOLDER/Liftoff.app"
if [[ "${SKIP_NOTARIZE:-0}" != "1" ]]; then spctl --assess --type execute -v "$TEST_FOLDER/Liftoff.app"; fi

echo "$COMMIT" > "$OUT/commit.txt"
echo "✅ $OUT (version $VERSION)"
