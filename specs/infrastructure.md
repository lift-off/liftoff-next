# Infrastructure

> **Kurzfassung (Deutsch):** Liftoff braucht keinen Server. Alles rechnet auf dem Gerät. Gebaut und veröffentlicht wird über GitHub, die Webseite liegt auf Marcs bestehendem Hosting bei Hostpoint. Neue laufende Kosten entstehen keine. Einmalig kommt die Gebühr für Google Play dazu. Dieses Dokument ist grösstenteils ein Vorschlag, eingerichtet ist noch nichts.

Status: 26 December 2026. No build or release pipeline exists yet.

## Decided

- No server and no platform run by Marc.
- No new running costs.
- The code is open source. The repository is private for now.
- The first release covers iOS, macOS, Windows, Android and Linux.
- As few forced updates and security releases as possible.
- User documentation is also on the web.
- The website is on Hostpoint, like the one of Solar Lens.

## Accounts

| Account | Status |
|---|---|
| Apple Developer | Exists, with apps in the store |
| Google Play | Created, not fully activated. Marc has no Android device |
| Hostpoint | Exists, for static files, limited space. Current site: [idev.ch](https://www.idev.ch) |
| GitHub | [lift-off](https://github.com/lift-off) organization |

## Build and release

Proposed: GitHub Actions for tests, builds, signing and releases.

| Platform | Package | Channel |
|---|---|---|
| iOS, iPadOS | App Store build | App Store |
| macOS | Signed and notarized app | Download |
| Windows | Installer | Download |
| Linux | `.deb`, `.rpm` or Flatpak | Download |
| Android | App bundle and APK | Google Play and download |

- No AppImage. It would ship the web view itself, and we would have to patch it.
- Downloads are on GitHub Releases, which saves space on Hostpoint.
- Without a paid certificate, Windows shows a warning at the first start.
- Builds in GitHub Actions are free for public repositories. While the repository is private, a monthly limit applies.
- Google Play asks new private accounts for a test with 12 testers over 14 days. Check the current rule before the release.

## Website

The landing page is in `landing_page`: static files in German and English, without a build. The workflow `deploy-landing-page.yml` uploads it by FTP, started by hand. It needs the secrets `FTP_SERVER`, `FTP_USERNAME` and `FTP_PASSWORD`.

The download of the old Liftoff stays at its old address under `/sites`, next to `wupdate.ini`. The old program and its change log also link to `/liftoff`, `/liftoff/upgrade` and `/aerodesign/help`. These addresses forward to the start page.

The address is idev.ch. The page replaces the current one, but only when Marc says that Liftoff is ready. Proposed: later the site also holds the documentation, the file format schema, new airfoil data and the update notice. If the site is down, the app keeps working.

## Updates

- Proposed: the desktop app reads a small file on the website and shows a notice. No telemetry and no forced update.
- The old Liftoff reads `wupdate.ini` on idev.ch. We use this to point old users to the new version. The domain must stay with Marc, and the file must probably stay reachable over plain HTTP. Test this with the old installer.

## Costs

| Item | Cost |
|---|---|
| Servers | none |
| GitHub, if the repository is public | none |
| Apple Developer | USD 99 per year, already paid |
| Google Play | USD 25 once |
| Hostpoint | already paid |

## Secrets

Signing keys and store credentials belong in GitHub secrets, never in the repository.

## Open

- When does the repository become public?
- Get a used Android device before the tests with users.
