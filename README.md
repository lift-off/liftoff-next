![Liftoff app icon](assets/app-icon/liftoff-128.png)

# Liftoff

Design software for model gliders. Enter the wing and a horizontal tail or V-tail, and Liftoff calculates the center of gravity, stability, performance, spar and wing joiner. In a test flight on the screen you see whether center of gravity and decalage fit. It saves the plan in full size: as PDF for a plotter, a copy shop or A4 sheets, as airfoil templates, and as DXF for CAD programs, laser cutters and mills.

This is the new version of [Lift-Off for Windows](https://github.com/lift-off/liftoff), for Windows, macOS, Linux, iPhone and iPad. The app for Android is in the source, but it is not released and not tested on a real device yet. Liftoff works offline, needs no account and is free.

**Status:** beta. The downloads for computers are under [Releases](https://github.com/lift-off/liftoff-next/releases). The beta for iPhone and iPad is on [TestFlight](https://testflight.apple.com/join/fAPm7CM5). The [old version](https://github.com/lift-off/liftoff) still works on Windows.

## Feedback

Report bugs, wrong results, wishes and questions as an [issue](https://github.com/lift-off/liftoff-next/issues/new/choose), in German or English. In the app, use Help > Give Feedback. Without a GitHub account, write to liftoff@idev.ch.

Do you want to help, with or without code? See [CONTRIBUTING.md](CONTRIBUTING.md).

## Command line and assistants

The desktop app contains the program `liftoff` for the terminal. It creates, checks and calculates models, writes plans and compares airfoils. It also connects assistants such as Claude with Liftoff (MCP).

All commands and options: [English](help/en/command-line.md), [German](help/de/command-line.md)

## What is here

| Folder | Content |
|---|---|
| [`specs`](specs) | What we build and why |
| [`src/core`](src/core) | Core: the calculation, without user interface and files |
| [`src/desktop`](src/desktop) | App for macOS, Windows and Linux |
| [`src/ios`](src/ios) | App for iPhone and iPad |
| [`src/android`](src/android) | App for Android phones and tablets, not released yet |
| [`src/cli`](src/cli) | Command line for models and airfoils, and the server for assistants (MCP) |
| [`src/shared/airfoil-analysis`](src/shared/airfoil-analysis) | Computes airfoil polars |
| [`src/shared/adapters`](src/shared/adapters) | File formats and airfoil library |
| [`src/shared/use-cases`](src/shared/use-cases) | What the apps and the command line share |
| [`src/shared/mobile`](src/shared/mobile) | Connects the Rust code with the apps on phones and tablets |
| [`help`](help) | Help texts of the app, in German and English |
| [`skills`](skills) | Skill that tells assistants such as Claude how to design a model |
| [`data/airfoils`](data/airfoils) | Airfoils that ship with the app |
| [`tools`](tools) | Scripts for airfoils, licenses, releases and the website |
| [`assets`](assets) | App icon |
| [`landing_page`](landing_page) | Website, static files without a build |

## Start the desktop app from the source

It needs [Rust](https://rustup.rs) and [Node.js](https://nodejs.org) 22 or newer.

```sh
npm start --prefix src/desktop
```

## Start the iOS app from the source

It needs a Mac with Xcode 27, [Rust](https://rustup.rs) and [Node.js](https://nodejs.org) 22.13 or newer. Open `src/ios/Liftoff.xcodeproj` and run the scheme Liftoff in a simulator. The first build takes a few minutes, because it also builds the Rust code. For a real device, choose your own team under Signing & Capabilities.

## Start the Android app from the source

It needs [Android Studio](https://developer.android.com/studio) with the platform 37 and the NDK 30.0.16248370, Java 21, [Rust](https://rustup.rs) and [Node.js](https://nodejs.org) 22.13 or newer.

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
```

Open `src/android` in Android Studio and run `app` in an emulator, or build it on the command line:

```sh
cd src/android && ./gradlew :app:assembleDebug
```

`./gradlew :app:testDebugUnitTest` runs the tests. They need the Rust code for the computer first: `cargo build --release -p liftoff-mobile`.

No experienced model builder has checked all results yet. Compare them with a proven model before you build.

## Specs

| Spec | Content |
|---|---|
| [Business concept](specs/business_concept.md) | Goals, users, scope, what is still missing |
| [Architecture](specs/architecture.md) | Core, user interfaces, file format, coding and testing |
| [Calculation](specs/calculation.md) | Calculation modes, tolerances, known errors in the old version |
| [Infrastructure](specs/infrastructure.md) | Build, release, website, costs |
| [Ubiquitous language](specs/ubiquitous_language.md) | Domain terms in German and English |
| [Modern airfoils](specs/modern_airfoils.md) | Which airfoils ship and what is missing |

Each spec starts with a short summary in German. The points in the specs have one of three states:

- **Decided:** Marc Dürst, who leads the project, has decided it.
- **Proposed:** a plan, or how the app works today, but not a final decision.
- **Open:** a question without an answer. Hints are welcome as an [issue](https://github.com/lift-off/liftoff-next/issues/new/choose).

## License

[Apache 2.0](LICENSE). Credits are in [NOTICE](NOTICE). The airfoils are not under this license: those in `data/airfoils/jx` are licensed under CC BY-SA 4.0, those in [`data/airfoils/drela`](data/airfoils/drela/README.md) are public, and the rights to those in [`data/airfoils/old-liftoff`](data/airfoils/old-liftoff/README.md) belong to their authors.
