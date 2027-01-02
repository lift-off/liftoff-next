# Infrastructure

> **Kurzfassung (Deutsch):** Liftoff braucht keinen Server. Alles rechnet auf dem Gerät. Gebaut und veröffentlicht wird über GitHub, die Webseite [idev.ch](https://www.idev.ch) liegt bei Hostpoint. Neue laufende Kosten entstehen keine. Seit dem 27. Dezember 2026 sind die Desktop-App als Beta und die neue Webseite öffentlich. Die App für iPhone und iPad gibt es als Beta über TestFlight, in den App Store kommt sie später. Die Desktop-App aktualisiert sich selbst über GitHub Releases. Benutzer des alten Liftoff werden noch nicht auf die neue Version hingewiesen.

Status: 2 January 2027. The desktop app is public since version 0.9.0, and the website is online. The app for iPhone and iPad is a public beta on [TestFlight](https://testflight.apple.com/join/fAPm7CM5). A first app for Android can be built from the source, but is not released.

## Decided

- No server and no platform of our own.
- No new running costs.
- The code is open source and the repository is public.
- The desktop app comes first, as a public beta for macOS, Windows and Linux. The app for iPhone and iPad followed on TestFlight, the app for Android comes later.
- The app for iPhone and iPad comes to the App Store later, as a normal 0.x version and without the word "Beta" (Marc, 30 December 2026). First, some model builders must confirm the center of gravity and the decalage on real models. Until then it stays on TestFlight with the public link.
- The iOS app has the bundle id `ch.idev.liftoff.mobile` and the iCloud container `iCloud.ch.idev.liftoff.mobile`. Both are registered at Apple. The bundle id cannot change after the first release in the store.
- As few forced updates and security releases as possible.
- User documentation will also be on the web.
- The desktop app updates itself from GitHub Releases.
- The releases are in liftoff-next.
- The website is on [Hostpoint](https://www.hostpoint.ch), as static files.

## Build and release

Proposed, and in use for the desktop app: GitHub Actions for tests and for the packages for Windows and Linux. The macOS app is built, signed and notarized on the Mac of the maintainer.

| Platform | Package | Channel |
|---|---|---|
| iOS, iPadOS | App Store build | TestFlight with a public link, App Store later, see [Decided](#decided) |
| macOS | Signed and notarized app for Apple and Intel processors, as DMG | Download |
| Windows | Installer | Download |
| Linux | `.deb` and `.rpm`, for x86_64 | Download |
| Android | App bundle and APK | Google Play and download, planned |

- No AppImage. It would ship the web view itself, and we would have to patch it.
- Downloads are on GitHub Releases, which saves space on Hostpoint. `Liftoff.dmg`, `Liftoff-setup.exe`, `Liftoff.deb` and `Liftoff.rpm` keep their names, so the website can link `releases/latest/download/<name>`.
- Decided: the DMG window and the Windows setup look like the blueprint of the app. The images are in `src/desktop/src-tauri/installer`. The setup speaks German or English, like the system. Linux packages have no window of their own, only an icon and a description.
- `gh workflow run release-builds.yml -f windows_only=true` builds only the setup, for tests. It also works without the update key.
- The packages contain the command line `liftoff` next to the app, so it is signed, updated and removed with it. `tools/release/build_cli.sh` builds it. Only the release uses `tauri.cli.conf.json`, so a build from the source does not need this step.
- An assistant can still run `liftoff.exe` during an update. Windows cannot replace a running program, so the setup renames the old one first.
- The Linux packages are built on Ubuntu 22.04, because they need at least the system libraries of the build.
- Without a paid certificate, Windows shows a warning at the first start.
- Builds in GitHub Actions are free, because the repository is public.
- The apps for iOS and Android are built and tested on the Mac of the maintainer. CI checks only their Rust code.
- Google Play asks new private accounts for a test with 12 testers over 14 days. Check the current rule before the release.

### Beta

Decided: the desktop app is public as a beta. Proposed is how:

- Every version below 1.0 is a beta, except later in the App Store, see [Decided](#decided). It has a plain number, such as 0.9.0, without `-beta`. So the step to 1.0 is a normal update.
- On GitHub it is a normal release with "Beta" in the title, not a pre-release. GitHub leaves pre-releases out of `releases/latest`, where the app and the website look.
- The about window, the title of the release and the volume name of the DMG follow the version by themselves. For 1.0, remove the title from `installer/windows-hooks.nsh`. A test checks this.
- Decided: feedback comes as GitHub issues, with forms in German and English in `.github/ISSUE_TEMPLATE`. The menu Help opens them and fills in the version and the system. In the iOS app they are in the menus "…", in the Android app in the menus "⋮". Mail is the way for people without an account.
- The setup is not signed. The release text explains the warning of Windows. The next step is to apply for a free certificate at the [SignPath Foundation](https://signpath.org/terms). It asks for an open source license for all components, and the rights to the old airfoils are unclear.

### TestFlight

In use. The name in the store is "Liftoff Modellsegler" and "Liftoff Model Gliders". The first build for internal testers is from 29 December 2026.

- Proposed: the iOS app has its own version, `MARKETING_VERSION` in the Xcode project, because not every release changes all apps. The desktop app keeps the version in `Cargo.toml`. Each has its own skill: `/deploy-release-desktop`, `/deploy-testflight` and `/deploy-release-ios`.
- `tools/release/build_ios.sh` builds the app, signs it for the store and checks it, and sends no build. With `UPLOAD=1` it sends the build to App Store Connect. The build number is the version, as Marc prefers. So every upload needs a new version, and Apple reviews each one fully before external testers get it. Builds up to 0.11.1 have a date as the number, which is higher. iOS takes changes of the iCloud container settings in `Info.plist` only with a higher build number, so devices with such a build may miss them.
- The same build goes from the maintainer to the external testers and later to the App Store. So it is not marked as internal only.
- A release for iOS is a tag `ios/<version>`, never a release on GitHub. The desktop app and the website read `releases/latest`.
- First the maintainer tests as an internal tester. Then a group of external testers gets a public link. Apple reviews the first build for external testers. Only the maintainer decides when the link opens.
- The skill `/deploy-testflight` in `.claude/skills/deploy-testflight` leads through all steps in Claude Code. External testers and the public link need an extra yes from Marc.
- The texts for testers and for the review are in `docs/testflight`.
- `src/ios/Liftoff/PrivacyInfo.xcprivacy` tells Apple that the app collects nothing and why it reads settings and file dates. A new system interface can need a new entry.

### Google Play

Proposed. Nothing is uploaded yet.

- The application id is `ch.idev.liftoff.mobile`, as on iOS. It cannot change after the first upload.
- `./gradlew :app:bundleRelease` in `src/android` builds the app bundle. It is not signed. The upload key does not exist yet.
- `appVersion` in `src/android/app/build.gradle.kts` is the version of the app. The version code follows from it, so every upload needs a new version.
- The app collects nothing and has no permission for the internet. The form for data safety in the Play Console needs this answer.

### Steps of a release

Only the maintainer can publish, because it needs the keys. Everyone else can build the app from the source, see the [README](../README.md).

Once, already done for this repository:

1. `tools/release/tauri.sh signer generate -w ~/.tauri/liftoff.key` creates the update key. Keep a copy of the key and its password in a safe place. Without them, installed apps never accept another update.
2. Put the content of `liftoff.key.pub` into `plugins.updater.pubkey` in `tauri.conf.json`. The current key is `ECF2B16A6694EE68`.
3. Set the GitHub secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
4. `rustup target add x86_64-apple-darwin`
5. Put the password of the update key into the keychain of the Mac, see the top of `tools/release/build_macos.sh`. macOS asks before it hands it out, so no tool reads it unnoticed.

The skill `/deploy-release-desktop` in `.claude/skills/deploy-release-desktop` leads through all steps in Claude Code. It publishes only after Marc has tested the draft and says yes.

For each version:

1. Set the version in `Cargo.toml`. Write what changed for users to `docs/releases/<version>.de.md` and `<version>.en.md`. Push to `main`. Then push nothing more until the draft exists, because all builds must be from the same commit.
2. `tools/release/release.sh` runs these steps:
   - `gh workflow run release-builds.yml` builds the packages for Windows and Linux. It creates no release. Then `tools/release/test_windows_setup.mjs` installs the setup, starts the app with models of the old Liftoff, opens a model, installs again while the command line runs, and uninstalls, on Windows Server and on Windows 11 for ARM. It also installs the published version and lets it update itself to the new one: the test takes the place of github.com on that computer, so this works before the release. It stops the release if something fails and keeps pictures. It cannot check the warnings of Edge and SmartScreen, printing, and the speed of a normal computer.
   - `tools/release/build_macos.sh` builds, signs and notarizes the macOS app. At the end it installs the app from the DMG like a user and checks it.
   - `tools/release/publish.sh` checks that all files belong to this commit and creates a draft.
3. Look at the pictures of the Windows test. Open the DMG of the draft and start the app from there, so that the installed version can test the update later. Then `tools/release/go_live.sh` publishes the draft and checks the public downloads. Installed apps see the version from then on.

All files in the app need plain ASCII names. The Finder writes accents in another form when it copies the app, and macOS then calls it damaged.

## Website

The landing page is in `landing_page`: static files in German and English, without a build. The workflow `deploy-landing-page.yml` uploads it over FTP with TLS:

- It needs the secrets `FTP_SERVER`, `FTP_USERNAME` and `FTP_PASSWORD`. The FTP account starts in the folder of idev.ch and cannot leave it.
- Every push to `main` that changes `landing_page` uploads the page at once. The repository variable `LANDING_PAGE_LIVE` turns this on.
- Started by hand, it only shows what would change. With the option `upload` it uploads.
- Decided: the other folders on the server stay as they are. The upload deletes only files that it uploaded itself. Everything under `/sites` stays.
- Before each upload it tests the rules of `.htaccess` in a separate folder. At the end it checks that the page and the old downloads answer.

The download buttons link to the files of the latest release. Contact is through GitHub issues, with liftoff@idev.ch for people without a GitHub account.

The download of the old Liftoff stays at its old address under `/sites`, next to `wupdate.ini`. The old program and its change log also link to `/liftoff`, `/liftoff/upgrade` and `/aerodesign/help`. These addresses forward to the start page. `/umstieg` is for users of the old Liftoff, see [Updates](#updates).

Proposed: later the site also holds the documentation, the file format schema and new airfoil data. If the site is down, the app keeps working.

## Updates

Decided: the desktop app updates itself from GitHub Releases. No telemetry and no forced update.

Proposed is how it works. The code is in `updates.rs` and `ui/updates.ts`:

- Decided: the app reads `latest.json` of the latest release at every start, and every six hours while it runs. If that fails, it says nothing. The user can turn this off and can always check by hand in the menu.
- The request contains nothing about the user. GitHub sees the IP address, as with every download.
- An automatic check that fails stays silent. An app that runs from a build folder never checks.
- Decided: a card over the top right of the main window shows the version and the changes. The user installs, waits or skips the version. After "Later" a button in the sidebar opens it again. During the welcome and the tour it only appears if the user asks for updates. Before the download, and again before the installation, the app asks about unsaved models.
- Every update is signed with our own key, in addition to the signature for Apple. The signature contains the version, so nobody can offer an old version as a new one. Without a public key in the app, every update is refused.
- TLS comes from the system on macOS and Windows, and from the OpenSSL package on Linux.
- On Linux the system asks for the password. Windows installs only for the user and should need none.
- `latest.json` has a field `changes` of our own, with the changes in German and English.

### Users of the old Liftoff

Decided: the update check of the old Liftoff leads to a page on idev.ch, not to a program, because Microsoft Defender warned about a small test program. The page is online, but the check does not point to it yet.

The old Liftoff reads `wupdate.ini` on idev.ch over plain HTTP, downloads the file from `downloadurl` to the temp folder, opens it with its default program and closes. An HTML file opens the browser. The file will say:

```
[general]
version=2.0
readme=http://www.idev.ch/umstieg/
downloadurl=http://www.idev.ch/umstieg/liftoff-umstieg.html
filename=liftoff-umstieg.html
parameters=
```

- `landing_page/umstieg/liftoff-umstieg.html` only forwards to the page `/umstieg/`. It has no script.
- The old Liftoff has no TLS, and the page has to work in the browsers of Windows XP. So idev.ch serves the folder of `wupdate.ini` and `/umstieg/` over plain HTTP. Everything else redirects to HTTPS.
- The rules are in [`landing_page/.htaccess`](../landing_page/.htaccess). They take the place of the switch "SSL forcieren" in the Hostpoint Control Panel, which knows no exceptions and must stay off. The rules only apply to idev.ch, because other domains may have their folder below this one.
- To check them, `curl -I` must show 200 for `http://www.idev.ch/umstieg/liftoff-umstieg.html` and for `wupdate.ini`, 301 for `http://www.idev.ch/` and 200 for `https://www.idev.ch/`.
- Everyone with an old Liftoff sees the hint as soon as `wupdate.ini` changes. So this file changes last, and only when Marc says so.

## Costs

| Item | Cost |
|---|---|
| Servers | none |
| GitHub, for a public repository | none |
| Apple Developer | USD 99 per year, existing account |
| Google Play | USD 25 once |
| Hostpoint | existing hosting |

## Secrets

Signing keys and store credentials belong in GitHub secrets or in the keychain of the Mac, never in the repository. The workflow gives the update key only to the step that signs.

## Open

- May the airfoils of the old Liftoff ship in an app of the App Store? Their rights are unclear.
- How do we test on a real Android device? So far, the app ran only in emulators for a phone and a tablet with Android 17.
- Does Marc agree with the application id `ch.idev.liftoff.mobile` for Android?
- When does the update check of the old Liftoff point to the new version?
