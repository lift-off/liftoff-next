![Liftoff app icon](assets/app-icon/liftoff-128.png)

# Liftoff

Design software for model gliders. Enter the wing and tail, and Liftoff calculates the center of gravity, stability, performance, spar and wing joiner. It saves the plan in full size: as PDF for a plotter, a copy shop or A4 sheets, as templates for the ribs, and as DXF for CAD programs, laser cutters and mills.

This is the new version of [Lift-Off for Windows](https://github.com/lift-off/liftoff), for Windows, macOS and Linux. iOS and Android come later. It works offline, needs no account and is free.

**Status:** beta. The downloads are under [Releases](https://github.com/lift-off/liftoff-next/releases). The [old version](https://github.com/lift-off/liftoff) still works on Windows.

## Feedback

Report bugs, wrong results, wishes and questions as an [issue](https://github.com/lift-off/liftoff-next/issues/new/choose), in German or English. In the app, use Help > Give Feedback. Without a GitHub account, write to liftoff@idev.ch.

## What is here

| Folder | Content |
|---|---|
| [`specs`](specs) | What we build and why |
| [`apps/desktop`](apps/desktop) | Desktop app |
| [`data/airfoils`](data/airfoils) | Airfoils that ship with the app |
| [`tools`](tools) | Scripts that build the data |
| [`assets`](assets) | App icon |
| [`landing_page`](landing_page) | Website, static files without a build |

## Start the desktop app from the source

It needs [Rust](https://rustup.rs) and [Node.js](https://nodejs.org) 22 or newer.

```sh
npm start --prefix apps/desktop
```

No experienced model builder has checked all results yet. Compare them with a proven model before you build.

## Specs

| Spec | Content |
|---|---|
| [Business concept](specs/business_concept.md) | Goals, users, scope of the first release |
| [Architecture](specs/architecture.md) | Core, user interfaces, file format, coding and testing |
| [Calculation](specs/calculation.md) | Calculation modes, tolerances, known errors in the old version |
| [Infrastructure](specs/infrastructure.md) | Build, release, website, costs |
| [Ubiquitous language](specs/ubiquitous_language.md) | Domain terms in German and English |
| [Modern airfoils](specs/modern_airfoils.md) | Which airfoils ship and what is missing |

Each spec starts with a short summary in German.

## License

[Apache 2.0](LICENSE). Credits are in [NOTICE](NOTICE). The airfoils are not under this license: those in `data/airfoils/jx` are licensed under CC BY-SA 4.0, and the rights to those in [`data/airfoils/old-liftoff`](data/airfoils/old-liftoff/README.md) belong to their authors.
