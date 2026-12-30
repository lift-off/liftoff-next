#!/usr/bin/env bash
# Builds Liftoff for iPhone and iPad, signed for TestFlight and the App Store.
#
#   tools/release/build_ios.sh             # build and check, sends no build to Apple
#   UPLOAD=1 tools/release/build_ios.sh    # also sends the build to App Store Connect
#
# An uploaded build reaches the internal testers only. A person gives it to external testers or to the App Store on the
# website. The iOS app has its own version, MARKETING_VERSION in the Xcode project. It is also the build number, so every
# upload needs a new version.
#
# Xcode registers a missing bundle id, iCloud container or profile in the Apple account of the team, also without an upload.
#
# Once per Mac: sign in to Xcode with the Apple account of the team (Xcode > Settings > Apple Accounts).
# Once per app: create the app with this bundle id in App Store Connect.
#
# The skills /deploy-testflight and /deploy-release-ios lead through all steps.
set -euo pipefail
cd "$(dirname "$0")/../.."

TEAM_ID="UYT5K989XD"
CONTAINER="iCloud.ch.idev.liftoff.mobile"
PROJECT="apps/ios/Liftoff.xcodeproj"
OUT="$PWD/target/release-files/ios"

if [[ "${UPLOAD:-0}" == "1" && -n "$(git status --porcelain)" ]]; then
  echo "Commit the changes first, so that the build can be traced to a commit." >&2
  exit 1
fi

VERSION="$(sed -n 's/.*MARKETING_VERSION = \(.*\);/\1/p' "$PROJECT/project.pbxproj" | sort -u)"
[[ "$VERSION" =~ ^[0-9]+(\.[0-9]+)*$ ]] || { echo "MARKETING_VERSION must be the same everywhere in $PROJECT." >&2; exit 1; }
if [[ "${UPLOAD:-0}" == "1" && -n "$(git ls-remote origin "refs/tags/testflight/$VERSION" "refs/tags/testflight/$VERSION-*")" ]]; then
  echo "$VERSION is already uploaded, and Apple takes each build number only once. Raise MARKETING_VERSION first." >&2
  exit 1
fi
# The Organizer of Xcode shows the archives in this folder.
ARCHIVE="$HOME/Library/Developer/Xcode/Archives/$(date +%Y-%m-%d)/Liftoff $VERSION $(date +%H.%M).xcarchive"

rm -rf "$OUT"
mkdir -p "$OUT"

# export_archive <export or upload>
export_archive() {
  cat > "$OUT/$1.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>method</key>
	<string>app-store-connect</string>
	<key>destination</key>
	<string>$1</string>
	<key>teamID</key>
	<string>$TEAM_ID</string>
	<key>signingStyle</key>
	<string>automatic</string>
	<key>uploadSymbols</key>
	<true/>
	<key>manageAppVersionAndBuildNumber</key>
	<false/>
</dict>
</plist>
PLIST
  xcodebuild -exportArchive -archivePath "$ARCHIVE" -exportPath "$OUT/$1" \
    -exportOptionsPlist "$OUT/$1.plist" -allowProvisioningUpdates
}

echo "▸ Building $VERSION…"
xcodebuild -quiet -project "$PROJECT" -scheme Liftoff -configuration Release \
  -destination 'generic/platform=iOS' -archivePath "$ARCHIVE" -allowProvisioningUpdates \
  CURRENT_PROJECT_VERSION="$VERSION" archive

echo "▸ Checking the app as testers get it…"
export_archive export
unzip -q "$OUT/export/Liftoff.ipa" -d "$OUT/ipa"
APP="$OUT/ipa/Payload/Liftoff.app"
codesign --verify --deep --strict "$APP"
[[ -f "$APP/PrivacyInfo.xcprivacy" ]] || { echo "The privacy manifest is missing in the app." >&2; exit 1; }
# Only the export signs for the real iCloud, the archive still has the one for development.
codesign -d --entitlements - --xml "$APP" 2>/dev/null | python3 -c '
import plistlib, sys
rights = plistlib.loads(sys.stdin.buffer.read())
container = sys.argv[1]
if container not in rights.get("com.apple.developer.ubiquity-container-identifiers", []):
    sys.exit(f"The app has no access to {container}.")
if rights.get("com.apple.developer.icloud-container-environment") != "Production":
    sys.exit("The app is not signed for the real iCloud.")
if rights.get("get-task-allow"):
    sys.exit("The app is signed for development.")
' "$CONTAINER"
git rev-parse HEAD > "$OUT/commit.txt"

if [[ "${UPLOAD:-0}" != "1" ]]; then
  echo "✅ $VERSION, not uploaded: $OUT/export/Liftoff.ipa"
  exit 0
fi

echo "▸ Uploading to App Store Connect…"
export_archive upload
echo "✅ Uploaded $VERSION. Apple checks the build before it appears in TestFlight."
