# Agent guide

Liftoff is design software for model gliders. This repository holds the rewrite. The old Delphi version is in [lift-off/liftoff](https://github.com/lift-off/liftoff).

The desktop app is a public beta since version 0.9.0. The app for iPhone and iPad is a public beta on TestFlight. The app for Android exists in the source, but is not released. Marc Dürst leads the project, and only he publishes a release.

## Read first

| Before you work on | Read |
|---|---|
| Scope, users, features | `specs/business_concept.md` |
| Structure, file format, code, tests | `specs/architecture.md` |
| Formulas, results, reference tests | `specs/calculation.md` |
| Build, release, website | `specs/infrastructure.md` |
| Any name in code, files or UI | `specs/ubiquitous_language.md` |
| Airfoils and polars | `specs/modern_airfoils.md` |

The specs mark each point as decided, proposed or open. Do not treat a proposal as a decision. When a decision changes, update the spec in the same change.

## Rules

- The core has no UI, no file access, no network and no clock.
- Take names from `specs/ubiquitous_language.md`. Add a missing term there first.
- Put the unit in the name: `chordMm`, `maxSpeedMPerS`.
- Derive formulas from the literature and name the source. Do not translate the old Delphi code line by line.
- Explain every difference from the old results that is above the tolerance.
- Every new dependency needs a reason. Prefer none.
- Do not add an airfoil without a clear license or a written permission. The only exception is the database of the old Liftoff, see `specs/modern_airfoils.md`.

## Comments

- When in doubt, write no comment.
- First make the code clearer: a better name, a smaller function.
- Comment only what the code cannot show: the source of a formula, a physical limit, a quirk of a file format or platform.
- Do not repeat the name or the code. Do not describe history or alternatives. That belongs in the specs.
- Comments on members use the documentation format of the language, so that IDEs show them: `///` in Rust and Swift, KDoc `/** */` in Kotlin, TSDoc `/** */` in TypeScript.
- A member comment tells the caller what the signature does not: meaning, unit, valid range, errors.

## Language

- Code, comments, commits and specs: English, short sentences, simple words.
- Specs start with a short summary in German (`ss`, not `ß`).
- UI and user documentation: always German and English, in the same change.

## Commits and pull requests

- Short titles and descriptions in plain language: what changes and why.
- Author and committer of every commit is `Marc Dürst <marc@marcduerst.com>`, also for commits by agents and from the cloud. Check `git config user.name` and `git config user.email` before the first commit, and set them for this repository if they differ.
- No HTML, no "Co-Authored-By", no links to agent sessions.
