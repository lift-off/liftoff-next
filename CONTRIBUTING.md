# Contributing

> **Kurzfassung (Deutsch):** Danke, dass du mithelfen willst! Am meisten hilft uns, wenn du Liftoff mit einem bewährten Modell vergleichst und uns Fehler meldest, gerne auf Deutsch. Dafür musst du nicht programmieren. Bei grösseren Änderungen am Code öffne bitte zuerst ein Issue. Code und Commits sind auf Englisch.

Thank you for helping! Liftoff is a free project that Marc Dürst leads in his spare time, so an answer can take a while.

## Help without code

You can write in German or English. Everything on GitHub is public, also the models you attach.

- **Compare results** with a model that flies well, and report a [wrong result](https://github.com/lift-off/liftoff-next/issues/new/choose).
- **Answer our questions.** If you have experience with building models, look at the [list of statements to check](docs/help-review.md), in German.
- **Report bugs and wishes** as an [issue](https://github.com/lift-off/liftoff-next/issues/new/choose), or write to liftoff@idev.ch.
- **Test on Linux.** The app has not been checked on a real computer with Linux yet.
- **Send old files** in the formats KOO, PEF, PLR or Wing Designer (`.s4w`), if you may share them. We have no real ones to test with.

## Change the code

1. For anything larger than a small fix, open an issue first. This avoids work that does not fit.
2. Read the [agent guide](AGENTS.md). Its rules apply to people too. It also says which [spec](README.md#specs) belongs to which part.
3. Fork the repository and make a branch.
4. Keep a pull request to one topic. Say in a few simple sentences what changes and why.

You need [Rust](https://rustup.rs) and [Node.js](https://nodejs.org) 22 or newer. On Linux, Tauri also needs [some system libraries](https://tauri.app/start/prerequisites/#linux).

```sh
npm start --prefix apps/desktop    # starts the app
```

Run these checks before you open a pull request:

```sh
cargo fmt --all --check
cargo clippy --workspace --exclude liftoff-desktop --all-targets -- -D warnings
cargo test --workspace --exclude liftoff-desktop
npm ci --prefix apps/desktop
npm run build --prefix apps/desktop
npm test --prefix apps/desktop
```

If you changed `apps/desktop/src-tauri`, also run `cargo test -p liftoff-desktop`.

What we look at:

- A bug gets a test before it gets a fix.
- A changed formula names its source. A change of results needs an explanation, see [calculation.md](specs/calculation.md).
- Texts in the app and the help are in German and English. If you know only one of them, say so and we help with the other.
- Every new dependency needs a reason.

## Airfoils

We can only include an airfoil with a clear license or a written permission of its author. Put the source and the license into the pull request. See [modern_airfoils.md](specs/modern_airfoils.md#adding-an-airfoil).

## License

Your contribution is under the [Apache License 2.0](LICENSE), like the rest of the code. Airfoil data keeps its own license.
