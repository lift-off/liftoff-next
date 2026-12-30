---
name: deploy-testflight
description: Builds the iOS app on the Mac, uploads it to App Store Connect and gives it to the testers in TestFlight.
argument-hint: "[internal|external]"
disable-model-invocation: true
allowed-tools: Bash(git status *), Bash(git log *), Bash(git diff *), Bash(git fetch *)
---

# TestFlight build of the iOS app

Marc wants this short. He starts `/deploy-testflight`, agrees to the text for testers and tests the build. Do the rest yourself and ask nothing else, unless a check fails. Speak German with him, in short sentences.

Testers: `$ARGUMENTS`. If it is empty, take `internal`: only Marc and the people in his team at Apple get the build. `external` also gives it to the group behind the public link.

This is only for the app for iPhone and iPad. It has its own version, `MARKETING_VERSION` in `apps/ios/Liftoff.xcodeproj`, and does not touch the version of the desktop app.

The background is in `specs/infrastructure.md`, section "TestFlight".

## Limits

- `/deploy-testflight` is the yes for the upload and for internal testers, not for more.
- Send a build to external testers or to the review by Apple, or open the public link, only after Marc has tested this build and said yes in this session.
- The bundle id `ch.idev.liftoff.mobile` and the container `iCloud.ch.idev.liftoff.mobile` are registered. Do not change them.
- Never ask for the password of the Apple account or a code, and never type one. Marc signs in himself.
- Do not submit anything to the App Store. TestFlight is not a release.
- Do not work around a check that fails. Show the error in one sentence, with a proposal.

## 1. Check

Run the checks together:

- `git status --porcelain` is empty and the commit is pushed. Name the branch if it is not `main`.
- At least 10 GB are free.
- `cargo test -p liftoff-mobile` passes. With rustup from Homebrew: `export PATH="/opt/homebrew/opt/rustup/bin:$PATH"`.
- `xcodebuild -project apps/ios/Liftoff.xcodeproj -scheme Liftoff -destination 'platform=iOS Simulator,name=<iPhone>' test` passes. `xcrun simctl list devices available` shows the names.

For the first upload, the app must exist in [App Store Connect](https://appstoreconnect.apple.com/apps) with the bundle id of the project. Marc creates it.

## 2. Version and text for testers

Every upload needs a new version, because the version is also the build number. If the tag `testflight/<version>` or `testflight/<version>-…` exists, raise `MARKETING_VERSION` at both places in the Xcode project, usually to the next patch version.

The texts are in `docs/testflight/de.md` and `docs/testflight/en.md`.

1. Read the changes since the last uploaded build. Its tag is the newest one that matches `testflight/*`. Older tags end with a date.
2. Update "Was du testen kannst" and "What to test": what is new, and what the testers should try. Only what a user notices, at most about six points, German and English the same. German with `ss` and "du".
   Keep the call to model builders with the link to `docs/help-review.md`, as long as that list has open questions.
3. Name a change that affects calculated results first.
4. Show Marc both texts. When he agrees, commit and push.

## 3. Build and upload

Run `UPLOAD=1 tools/release/build_ios.sh` in the background. The Mac must be unlocked. The script uses the version as the build number and checks the signed app before the upload: signature, iCloud and privacy manifest.

After the upload, tag the commit with `git tag testflight/<version>` and push only this tag.

If Apple refuses the upload:

- No account or no profile: Marc signs in under Xcode > Settings > Apple Accounts.
- No app with this bundle id: the app is missing in App Store Connect.
- A missing reason for a system interface: add it to `apps/ios/Liftoff/PrivacyInfo.xcprivacy`, only with a reason that is true.

## 4. Internal test

Apple processes the build before it appears in TestFlight. Do not wait in a loop. Give Marc the link to App Store Connect and the text to paste into "What to Test". He installs the build with the TestFlight app on his device.

Ask him to try what the simulator cannot show, if it has changed: iCloud Drive between two devices, printing, and the model in real size.

For `internal`, end here.

## 5. External testers

Only after his yes to this build:

1. For the first build, Marc fills in the test information in App Store Connect: description of the beta, feedback address, contact and notes for the review. The texts are in `docs/testflight`. He types his phone number himself.
2. Marc adds the build to the external group, pastes "What to Test" and submits it. Write that text also for people who see Liftoff for the first time.
3. Apple reviews the first build of each version. Later builds of the same version may not need a full review.
4. When the build is approved, ask Marc whether the public link should open. If it is open already, say that everyone with the link now gets this build.
5. Put the link on the website or into the README only if Marc asks for it.
