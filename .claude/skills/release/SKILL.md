---
name: release
description: Prepares a release of the Liftoff desktop app on the Mac, from the version number to the draft on GitHub.
argument-hint: "[version]"
disable-model-invocation: true
---

# Release of the desktop app

Prepare version `$ARGUMENTS` up to a draft on GitHub. If no version is given, propose the next one and ask. The background is in `specs/infrastructure.md`, section "Build and release".

## Limits

- Never publish. Do not use `publish.sh --publish` or `gh release edit`. Marc clicks "Publish release" himself.
- Never ask for the password of the update key, and never read or print the key, its password or a secret. `build_macos.sh` gets the password from the keychain, and Marc confirms the dialog of macOS. If the password is missing there, show Marc the command at the top of that script. He runs it in his own terminal, not in this chat.
- Never replace the update key. Installed apps accept only updates signed with the key in `tauri.conf.json`.
- Do not work around a check that fails. Show the error and stop.

## 1. Check

Work in the main folder of the repository, on `main`.

- `git status --porcelain` is empty, and `git pull --ff-only` works. Do not discard changes of Marc.
- CI is green for the last commit that ran it: `gh run list --workflow ci.yml --branch main --limit 1`.
- `gh secret list` shows `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
- The tag `v<version>` does not exist: `git ls-remote --tags origin`.
- At least 10 GB are free.
- cargo is in the path. With rustup from Homebrew: `export PATH="/opt/homebrew/opt/rustup/bin:$PATH"`.

## 2. Version and text

Skip what is already there.

1. Set `version` under `[workspace.package]` in `Cargo.toml`, then run `cargo update --workspace --offline` for `Cargo.lock`.
2. Write the release notes to `docs/releases/<version>.de.md` and `<version>.en.md`, see below.
3. For 1.0, read "Beta" in the spec first.
4. Show Marc both texts. Go on when he agrees.
5. Run `cargo test --workspace`, commit as "Release <version>" and push to `main`.

### Release notes

The readers are model builders, not developers. The same text is on GitHub and in the update card of the app.

- Read all changes since the last release: `git log v<last version>..HEAD`, and the diff where a title does not show the effect.
- Describe only what a user notices, and what it is good for. Leave out code, tests, builds, tools and the website.
- Always name a change that affects calculated results, first in the list. Say which values change, in which direction if known, and what this means for existing models: whether saved models now show other values, and whether the classic mode stays the same. `specs/calculation.md` has the reasons.
- Also name what users have to do, and known problems.
- Everyday language, short sentences, at most about six points. Use the names from the UI and from `specs/ubiquitous_language.md`. No commit numbers and no names of files or libraries.
- German and English say the same. German with `ss` and "du".
- Promise nothing that is not tested. If nothing changed for users, say so in one sentence.

Example: not "Refactor neutral point calculation", but "Der Schwerpunkt bei stark gepfeilten Flügeln ist genauer. Bestehende Modelle zeigen dort neue Werte. Im Modus «Klassisch» bleibt alles gleich."

## 3. Build

Both builds must be from the same commit. Tell Marc that nothing may be pushed to `main` until the draft exists.

1. `gh workflow run release-builds.yml`, then find the run with `gh run list --workflow release-builds.yml --limit 1` and check that its commit is `HEAD`.
2. Tell Marc that macOS will ask for access to the password. He should click "Allow", not "Always Allow".
3. `tools/release/build_macos.sh` in the background. It first tests the password with a small signature, then builds for two processors and waits twice for Apple. If the test fails, the password in the keychain is wrong: Marc deletes the entry with `security delete-generic-password -s liftoff-update-key` and stores it again.
4. `gh run watch <id> --exit-status` in the background.

If the build on GitHub warns "No update key", the secrets are missing. If Apple rejects the app, show the output of `xcrun notarytool log <id> --keychain-profile <profile>`.

## 4. Draft

1. `tools/release/publish.sh`
2. `gh release view v<version> --json isDraft,isPrerelease,name,targetCommitish,assets`: a draft, not a pre-release, from this commit, with `latest.json`, `Liftoff.dmg`, `Liftoff-setup.exe`, `Liftoff.deb`, `Liftoff.rpm` and the files with the version in their name.

## 5. Hand over

Give Marc the link to the draft and this list:

- Download the DMG and the setup from the draft, install and start both.
- Click "Publish release". "Set as a pre-release" is off, "Set as the latest release" is on.
- After that, an installed older version finds the update in its menu.
