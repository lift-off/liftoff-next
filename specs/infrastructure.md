# Infrastructure

> **Kurzfassung (Deutsch):** Liftoff braucht keinen Server. Alles rechnet auf dem Gerät. Gebaut und veröffentlicht wird über GitHub, die Webseite liegt auf Marcs bestehendem Hosting bei Hostpoint. Neue laufende Kosten entstehen keine. Einmalig kommt die Gebühr für Google Play dazu. Die Desktop-App aktualisiert sich selbst über GitHub Releases, das ist entschieden. Die Releases liegen im Repository liftoff-next, das seit dem 27. Dezember 2026 öffentlich ist. Die Skripte für ein Release sind da, veröffentlicht ist noch nichts. Der Rest dieses Dokuments ist grösstenteils ein Vorschlag.

Status: 27 December 2026. The tools for releases of the desktop app exist. Nothing is released yet.

## Decided

- No server and no platform run by Marc.
- No new running costs.
- The code is open source and the repository is public.
- The desktop app comes first, as a public beta for macOS, Windows and Linux. The apps for iOS and Android follow.
- As few forced updates and security releases as possible.
- User documentation is also on the web.
- The desktop app updates itself from GitHub Releases, like Sylvra, Runa and Mina.
- The releases are in liftoff-next.
- The website is on Hostpoint, like the one of Solar Lens.

## Accounts

| Account | Status |
|---|---|
| Apple Developer | Exists, with apps in the store |
| Google Play | Created, not fully activated. Marc has no Android device |
| Hostpoint | Exists, for static files, limited space. Current site: [idev.ch](https://www.idev.ch) |
| GitHub | [lift-off](https://github.com/lift-off) organization |

## Build and release

Proposed: GitHub Actions for tests and for the packages for Windows and Linux. The macOS app is built, signed and notarized on a Mac, because minutes on macOS count ten times.

| Platform | Package | Channel |
|---|---|---|
| iOS, iPadOS | App Store build | App Store |
| macOS | Signed and notarized app for Apple and Intel processors, as DMG | Download |
| Windows | Installer | Download |
| Linux | `.deb` and `.rpm`, for x86_64 | Download |
| Android | App bundle and APK | Google Play and download |

- No AppImage. It would ship the web view itself, and we would have to patch it.
- Downloads are on GitHub Releases, which saves space on Hostpoint. `Liftoff.dmg`, `Liftoff-setup.exe`, `Liftoff.deb` and `Liftoff.rpm` keep their names, so the website can link `releases/latest/download/<name>`.
- Decided: the DMG window and the Windows setup look like the blueprint of the app. The images are in `apps/desktop/src-tauri/installer`. The setup speaks German or English, like the system. Linux packages have no window of their own, only an icon and a description.
- `gh workflow run release-builds.yml -f windows_only=true` builds only the setup, for tests. It also works without the update key.
- The Linux packages are built on Ubuntu 22.04, because they need at least the system libraries of the build.
- Without a paid certificate, Windows shows a warning at the first start.
- Builds in GitHub Actions are free, because the repository is public.
- Google Play asks new private accounts for a test with 12 testers over 14 days. Check the current rule before the release.

### Beta

Decided: the desktop app goes public as a beta. Proposed is how:

- Every version below 1.0 is a beta. It has a plain number, such as 0.9.0, without `-beta`. So the step to 1.0 is a normal update.
- On GitHub it is a normal release with "Beta" in the title, not a pre-release. GitHub leaves pre-releases out of `releases/latest`, where the app and the website look.
- The about window, the title of the release and the volume name of the DMG follow the version by themselves. For 1.0, remove the title from `installer/windows-hooks.nsh`. A test checks this.
- Decided: feedback comes as GitHub issues, with forms in German and English in `.github/ISSUE_TEMPLATE`. The menu Help opens them and fills in the version and the system. Mail is the way for people without an account.
- The setup is not signed. The release text explains the warning of Windows. After the first release, apply for a free certificate at the [SignPath Foundation](https://signpath.org/terms). It only accepts projects that are already released, with an open source license for all components, so the airfoils of unclear rights may be a problem.

### Steps of a release

Once:

1. `tools/release/tauri.sh signer generate -w ~/.tauri/liftoff.key` creates the update key. Keep a copy of the key and its password in a safe place. Without them, installed apps never accept another update.
2. Put the content of `liftoff.key.pub` into `plugins.updater.pubkey` in `tauri.conf.json`. Done for the key `ECF2B16A6694EE68`.
3. Set the GitHub secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
4. `rustup target add x86_64-apple-darwin`
5. Put the password of the update key into the keychain of the Mac, see the top of `tools/release/build_macos.sh`. macOS asks before it hands it out, so no tool reads it unnoticed.

The skill `/release` in `.claude/skills/release` leads through all steps in Claude Code. It publishes only after Marc has tested the draft and says yes.

For each version:

1. Set the version in `Cargo.toml`. Write what changed for users to `docs/releases/<version>.de.md` and `<version>.en.md`. Push to `main`.
2. `tools/release/release.sh` runs these steps:
   - `gh workflow run release-builds.yml` builds the packages for Windows and Linux. It creates no release. Then `tools/release/test_windows_setup.mjs` installs the setup, starts the app with models of the old Liftoff, opens a model, installs again and uninstalls, on Windows Server and on Windows 11 for ARM. It also installs the published version and lets it update itself to the new one: the test takes the place of github.com on that computer, so this works before the release. It stops the release if something fails and keeps pictures. It cannot check the warnings of Edge and SmartScreen, printing, and the speed of a normal computer.
   - `tools/release/build_macos.sh` builds, signs and notarizes the macOS app. At the end it installs the app from the DMG like a user and checks it.
   - `tools/release/publish.sh` checks that all files belong to this commit and creates a draft.
3. Look at the pictures of the Windows test. Install the DMG of the draft and start it. Then `tools/release/go_live.sh` publishes the draft and checks the public downloads. Installed apps see the version from then on.

All files in the app need plain ASCII names. The Finder writes accents in another form when it copies the app, and macOS then calls it damaged.

## Website

The landing page is in `landing_page`: static files in German and English, without a build. The workflow `deploy-landing-page.yml` uploads it over FTP with TLS:

- It needs the secrets `FTP_SERVER`, `FTP_USERNAME` and `FTP_PASSWORD`. The FTP account starts in the folder of idev.ch and cannot leave it.
- Started by hand, it only shows what would change. With the option `upload` it uploads. The first upload replaces the old website, so it waits for Marc.
- After that, the repository variable `LANDING_PAGE_LIVE` is set to `true`. From then on every push to main that changes `landing_page` uploads the page.
- Decided: the other folders on the server stay as they are. The upload deletes only files that it uploaded itself. Everything under `/sites` stays. The first run stops if a file or folder of the page already exists on the server, except `index.html` and `robots.txt`.
- The first run saves the old `index.html` as an artifact for 90 days. It stops if a `.htaccess` is already on the server, or if the account starts in the wrong folder.
- At the end it checks that the page and the old downloads answer.

The desktop versions come first as a public beta. The page says so at the download. Contact is through GitHub issues, with liftoff@idev.ch for people without a GitHub account. The download buttons link to the files of the latest release.

The download of the old Liftoff stays at its old address under `/sites`, next to `wupdate.ini`. The old program and its change log also link to `/liftoff`, `/liftoff/upgrade` and `/aerodesign/help`. These addresses forward to the start page. `/umstieg` is for users of the old Liftoff, see [Updates](#updates).

The address is idev.ch. The page replaces the current one, but only when Marc says that Liftoff is ready. Proposed: later the site also holds the documentation, the file format schema and new airfoil data. If the site is down, the app keeps working.

## Updates

Decided: the desktop app updates itself from GitHub Releases. No telemetry and no forced update.

Proposed is how it works. The code is in `updates.rs` and `ui/updates.ts`:

- The app reads `latest.json` of the latest release at most once in 24 hours. It notes the time before the request, so a computer without a network does not ask at every start. The user can turn this off and can always check by hand in the menu.
- The request contains nothing about the user. GitHub sees the IP address, as with every download.
- An automatic check that fails stays silent. An app that runs from a build folder never checks.
- A card shows the version and the changes. The user installs, waits or skips the version. Before the download, and again before the installation, the app asks about unsaved models.
- Every update is signed with our own key, in addition to the signature for Apple. The signature contains the version, so nobody can offer an old version as a new one. Without a public key in the app, every update is refused.
- TLS comes from the system on macOS and Windows, and from the OpenSSL package on Linux.
- On Linux the system asks for the password. Windows installs only for the user and should need none.
- `latest.json` has a field `changes` of our own, with the changes in German and English.

### Users of the old Liftoff

Decided: the update check of the old Liftoff leads to a page on idev.ch, not to a program. Microsoft Defender classified a small test program as `Program:Win32/Wacapew.A!ml`, also when it changed nothing on the computer.

The old Liftoff reads `wupdate.ini` on idev.ch over plain HTTP, downloads the file from `downloadurl` to the temp folder, opens it with its default program and closes. An HTML file opens the browser:

```
[general]
version=2.0
readme=http://www.idev.ch/umstieg/
downloadurl=http://www.idev.ch/umstieg/liftoff-umstieg.html
filename=liftoff-umstieg.html
parameters=
```

- `landing_page/umstieg/liftoff-umstieg.html` only forwards to the page `/umstieg/`. It has no script.
- The old Liftoff has no TLS, and the page has to work in the browsers of Windows XP. So idev.ch must serve `wupdate.ini` and `/umstieg/` over plain HTTP. On 2026-12-27 it redirected `wupdate.ini` to HTTPS, so the update check probably fails without a message until this changes.
- The redirect is the switch "Alle Anfragen automatisch auf https:// weiterleiten (SSL forcieren)" in the Hostpoint Control Panel, under Websites, idev.ch. It knows no exceptions. A `.htaccess` in the document root `www/idev.ch` takes its place:

  ```
  RewriteEngine On
  RewriteCond %{HTTPS} !=on
  RewriteCond %{HTTP:X-Forwarded-Proto} !=https
  RewriteCond %{REQUEST_URI} !^/sites/default/files/downloads/liftoff/
  RewriteCond %{REQUEST_URI} !^/umstieg/
  RewriteCond %{HTTP_HOST} ^(www\.)?idev\.ch$ [NC]
  RewriteRule ^ https://%{HTTP_HOST}%{REQUEST_URI} [R=301,L]
  ```

  The rules only apply to idev.ch, because other domains may have their folder below this one. Other folders of idev.ch redirect to HTTPS as before.

  Hostpoint does not document how a rule sees HTTPS. If neither condition works there, HTTPS pages redirect to themselves. So the rules are in `landing_page/.htaccess`, and the workflow first uploads them to the folder `https-test`. It only goes on if a page there answers with 200. The steps:

  1. Upload the page with the workflow. The switch is still on, so nothing changes for the redirects.
  2. Turn the switch off.
  3. `curl -I` must show 200 for `http://www.idev.ch/umstieg/liftoff-umstieg.html` and for `wupdate.ini`, 301 for `http://www.idev.ch/` and 200 for `https://www.idev.ch/`.

  Way back: turn the switch on again. Then delete the `.htaccess`.
- Everyone with an old Liftoff sees the hint as soon as `wupdate.ini` changes. So this file changes last, and only when Marc says so: after the release, the import of old models at the first start, and a test with the real old Liftoff.
- The domain must stay with Marc.

## Costs

| Item | Cost |
|---|---|
| Servers | none |
| GitHub, if the repository is public | none |
| Apple Developer | USD 99 per year, already paid |
| Google Play | USD 25 once |
| Hostpoint | already paid |

## Secrets

Signing keys and store credentials belong in GitHub secrets or in the keychain of the Mac, never in the repository. The workflow gives the update key only to the step that signs.

## Open

- Get a used Android device before the tests with users.
