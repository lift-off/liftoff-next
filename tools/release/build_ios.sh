#!/usr/bin/env bash
# Builds Liftoff for iPhone and iPad.
#
#   tools/release/build_ios.sh             # archive only, nothing leaves the Mac
#   UPLOAD=1 tools/release/build_ios.sh    # also sends the build to App Store Connect
#
# An uploaded build reaches the internal testers only. A person adds it to a group of external testers on the website.
#
# An upload may register the bundle id and the iCloud container in the Apple account, and creates missing profiles.
# Without an upload, a profile of the app with iCloud must already be on the Mac.
#
# Once per Mac: sign in to Xcode with the Apple account of the team (Xcode > Settings > Apple Accounts).
# Once per app: create the app with this bundle id in App Store Connect.
#
# The skill /deploy-testflight leads through all steps.
set -euo pipefail
cd "$(dirname "$0")/../.."

TEAM_ID="UYT5K989XD"
OUT="$PWD/target/release-files/ios"
ARCHIVE="$OUT/Liftoff.xcarchive"
APP="$ARCHIVE/Products/Applications/Liftoff.app"

if [[ "${UPLOAD:-0}" == "1" && -n "$(git status --porcelain)" ]]; then
  echo "Commit the changes first, so that the build can be traced to a commit." >&2
  exit 1
fi

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
# App Store Connect accepts each build number only once per version.
BUILD="$(date -u +%Y%m%d%H%M)"

rm -rf "$OUT"
mkdir -p "$OUT"

PROVISIONING=()
[[ "${UPLOAD:-0}" != "1" ]] || PROVISIONING=(-allowProvisioningUpdates)

echo "▸ Building $VERSION ($BUILD)…"
xcodebuild -quiet -project apps/ios/Liftoff.xcodeproj -scheme Liftoff -configuration Release \
  -destination 'generic/platform=iOS' -archivePath "$ARCHIVE" \
  ${PROVISIONING[@]+"${PROVISIONING[@]}"} \
  MARKETING_VERSION="$VERSION" CURRENT_PROJECT_VERSION="$BUILD" archive

codesign --verify --deep --strict "$APP"
[[ -f "$APP/PrivacyInfo.xcprivacy" ]] || { echo "The privacy manifest is missing in the app." >&2; exit 1; }
git rev-parse HEAD > "$OUT/commit.txt"

if [[ "${UPLOAD:-0}" != "1" ]]; then
  echo "✅ $ARCHIVE (not uploaded)"
  exit 0
fi

cat > "$OUT/export.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>method</key>
	<string>app-store-connect</string>
	<key>destination</key>
	<string>upload</string>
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

echo "▸ Uploading to App Store Connect…"
xcodebuild -exportArchive -archivePath "$ARCHIVE" -exportPath "$OUT/export" \
  -exportOptionsPlist "$OUT/export.plist" -allowProvisioningUpdates
echo "✅ Uploaded $VERSION ($BUILD). Apple checks the build before it appears in TestFlight."
