---
name: deploy-release-desktop
description: Builds and publishes a release of the Liftoff desktop app on the Mac.
argument-hint: "[version]"
disable-model-invocation: true
allowed-tools: Bash(git status *), Bash(git log *), Bash(git diff *), Bash(git ls-remote *), Bash(git pull --ff-only), Bash(gh run list *), Bash(gh run view *), Bash(gh release view *), Bash(gh secret list *), Bash(tools/release/release.sh)
---

# Release of the desktop app

Marc wants this short. He does four things: start `/deploy-release-desktop`, agree to the notes, test the files, say yes. Do the rest yourself and ask nothing else, unless a check fails. Speak German with him, in short sentences.

Version: `$ARGUMENTS`. If it is empty, take the version in `Cargo.toml` if it has no public release yet, also when a draft exists. Otherwise take the next patch version, or the next minor version if there are new features, and name it together with the notes.

The background is in `specs/infrastructure.md`, section "Build and release".

## Limits

- Publish only after Marc has said in this session, after his test of this draft, that you should. An earlier yes, a yes to the notes or a yes to another build does not count.
- Never ask for the password of the update key, and never read or print the key, its password or a secret. `build_macos.sh` gets the password from the keychain, and Marc confirms the dialog of macOS.
- Never replace the update key. Installed apps accept only updates signed with the key in `tauri.conf.json`.
- Never replace or delete a public release. A fix is a new version.
- Do not work around a check that fails. Show the error in one sentence, with a proposal.

## 1. Check

Work in the main folder of the repository, on `main`. Run the checks together:

- `git status --porcelain` is empty, and `git pull --ff-only` works. Do not discard changes of Marc.
- CI is green for the last commit that ran it: `gh run list --workflow ci.yml --branch main --limit 1`.
- `gh secret list` shows `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
- `gh release view v<version> --json isDraft` finds nothing or a draft. The build replaces a draft.
- At least 10 GB are free.
- `security find-generic-password -s liftoff-update-key >/dev/null` finds the entry. Never add `-w` or `-g`, they show the password. If the entry is missing, ask Marc to run this once in his own terminal, not in this chat. It asks for the password of the update key:

  ```
  security add-generic-password -a "$USER" -s liftoff-update-key -T "" -w
  ```

## 2. Version and notes

If `Cargo.toml` already has the version and both files with the notes exist, only check that the notes cover the changes since they were written. If nothing is missing, go on without asking.

1. Set `version` under `[workspace.package]` in `Cargo.toml`, then run `cargo update --workspace --offline` for `Cargo.lock`. With rustup from Homebrew: `export PATH="/opt/homebrew/opt/rustup/bin:$PATH"`.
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

1. Tell Marc: it takes about 15 minutes, macOS asks once for access to the password, and he should click "Allow", not "Always Allow". Until the draft exists, nobody may push to `main`, because all builds must be from the same commit.
2. Run `tools/release/release.sh` in the background. It tests the password, starts the build on GitHub, builds and notarizes for macOS, waits for both and creates the draft.

If only `test-windows` failed, look at it with `gh run view <id> --log-failed`. If the app is fine and the runner was the problem, repeat it with `gh run rerun <id> --failed`, then run `tools/release/release.sh` again.

If the update key does not open, the password in the keychain is wrong: Marc runs `security delete-generic-password -s liftoff-update-key` and stores it again. If the dialog does not work, Marc can run `tools/release/release.sh` in his own terminal, where it asks for the password. If Apple rejects the app, show the output of `xcrun notarytool log <id> --keychain-profile <profile>`.

## 4. Test

Check the draft: `gh release view v<version> --json isDraft,isPrerelease,name,targetCommitish,assets,url`. It is from this commit and has `latest.json`, `Liftoff.dmg`, `Liftoff-setup.exe`, `Liftoff.deb`, `Liftoff.rpm` and the files with the version in their name.

GitHub has already installed, started and removed the Windows setup, and updated the published version to the new one. If `result.md` says "not tested", tell Marc. The results are in `target/release-files/publish/builds/test-windows-latest` and `test-windows-11-arm`: `result.md` and the pictures. Look at the pictures yourself, then show Marc the result and the pictures of `test-windows-latest`. Do not send him to a computer with Windows. Only if the setup itself, its signature or printing has changed, say that this test does not cover the warnings of Edge and SmartScreen and paper, and let him decide.

Give Marc the link and ask him to load `Liftoff.dmg` from the draft, open it and start Liftoff there. He does not drag it to the applications, so that his installed version can test the update later. Then ask whether you should publish.

If something is wrong, do not publish. Fix it, push, and build again from step 3 with the same version.

## 5. Publish

After his yes: `tools/release/go_live.sh`. It publishes the draft and checks the public downloads. Tell Marc the result and the link. From then on, installed apps offer the update. Ask him to open his installed Liftoff and choose "Nach Updates suchen…" in the menu, because the update on macOS is not tested automatically.
