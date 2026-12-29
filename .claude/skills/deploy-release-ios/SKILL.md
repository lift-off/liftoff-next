---
name: deploy-release-ios
description: Prepares a version of the Liftoff app for iPhone and iPad for the App Store, from a build tested in TestFlight.
argument-hint: "[version]"
disable-model-invocation: true
allowed-tools: Bash(git status *), Bash(git log *), Bash(git diff *), Bash(git fetch *)
---

# App Store release of the iOS app

This releases only the app for iPhone and iPad. The desktop app has its own version and `/deploy-release-desktop`. Speak German with Marc, in short sentences.

Version: `$ARGUMENTS`. If it is empty, take `MARKETING_VERSION` in `apps/ios/Liftoff.xcodeproj`.

## Limits

- The App Store gets a build that Marc has tested in TestFlight, not a new one. Without such a build, stop and name `/deploy-testflight`.
- Marc submits the version to Apple and releases it, in App Store Connect. Never do this for him.
- For the first release, ask Marc whether the rights of the old airfoils are clear for the App Store, see `specs/modern_airfoils.md`. Without a yes, stop.
- Never create a GitHub release for iOS. Installed desktop apps and the website read `releases/latest`, so it would break their updates and downloads.

## Steps

1. Find the build: the newest tag `testflight/<version>-<build>`. Ask Marc whether this is the build he has tested.
2. Read the changes since the last `ios/*` tag. Write "Neu in dieser Version" and "What's New" to `docs/releases/ios-<version>.de.md` and `docs/releases/ios-<version>.en.md`. The rules for release notes in `.claude/skills/deploy-release-desktop/SKILL.md` apply. The first version needs a description, keywords, pictures, and an address with the privacy policy too.
3. Show Marc the texts. When he agrees, commit and push.
4. Give Marc the link to [App Store Connect](https://appstoreconnect.apple.com/apps), the number of the build and the texts to paste. He submits the version.
5. When Marc says that the version is in the App Store, tag the commit of the build with `ios/<version>` and push only this tag. Then raise `MARKETING_VERSION` to the next version, because Apple takes no more builds for a released one.
