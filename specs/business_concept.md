# Business concept

> **Kurzfassung (Deutsch):** Liftoff wird neu gebaut, damit das Wissen aus dem alten Programm in sauberer Form erhalten bleibt und Modellbauer eine moderne Software bekommen. Gratis, Open Source, offline nutzbar, ohne Konto und ohne neue laufende Kosten. Die Desktop-App für macOS, Windows und Linux ist seit dem 27. Dezember 2026 als Beta öffentlich. Die App für iPhone und iPad gibt es als Beta über TestFlight. Android folgt. Alle Funktionen des alten Liftoff bleiben.

Status: 2 January 2027. The apps for the desktop, iPhone and iPad are a public beta. Points are **decided** unless they are listed under [Proposed](#proposed) or [Open](#open).

## Why

Marc Dürst wrote Lift-Off with his father Hans Dürst, an expert in model building. It runs only on Windows and is written in Delphi 7. It has no tests, no layers and no automated build, so it is hard to change safely. Newer airfoils are missing. The source code is in [lift-off/liftoff](https://github.com/lift-off/liftoff).

The rewrite has two goals:

1. Keep the knowledge in Liftoff alive in clean, open source code.
2. Give model builders modern software on the devices they use.

Earning money is not a goal.

## Users

Hobbyists who design and build their own model gliders. What we assume about them:

- They do not like to pay, and many do not like the cloud.
- They need the app at the airfield and in the workshop, often without internet.
- Many have old Liftoff models that must keep working.
- Some want the data for their own workflow, such as CNC milling.

## Principles

- **Free and open source.** Apache 2.0.
- **Offline.** Every function works without internet.
- **The data belongs to the user.** Open file format. The user chooses where files are stored. No account, no Liftoff cloud.
- **Same or better results.** See [calculation.md](calculation.md).
- **No new running costs.** See [infrastructure.md](infrastructure.md).
- **Little maintenance.** Few dependencies, no regular security releases.

## Scope

Platforms: macOS, Windows, Linux, iOS and iPadOS are a public beta. Android follows. The desktop version must be fully usable without a phone.

All functions of the old Liftoff stay. How they look and work may be completely new.

| Area | From the old Liftoff | New |
|---|---|---|
| Models | Create, open, save, delete, describe, sample models, import, export, send by mail | Share sheet |
| Variants | Create, copy values, describe, delete, compare | |
| Design | Center of gravity, tail, stability, performance per lift coefficient, suggested values | Results update while you type |
| Wing geometry | Any number of panels for wing and horizontal tail | Edit the shape in the drawing, V-tail with real size and opening angle |
| Neutral point | Perseke, Althaus and Schenk methods, three levels for the center of gravity | Shown in the drawing |
| Test flight | | The open model flies from the side, without steering. Try out center of gravity, decalage and weight before building |
| Spar and joiner | Carbon or pine, roving list, round and rectangular joiners | |
| Glide and sink polars | Show and print | |
| Airfoils | Create, copy, delete, edit coordinates and polars, import KOO, PEF and PLR | Modern airfoils, built-in polar calculation, `.dat` import |
| Graphics and reports | Model drawing with zoom, 6 reports with preview | 3D view, PDF, plan in full size, airfoil templates |
| Interfaces | STEP-FOUR Wing Designer, KOO export | DXF, command line, MCP for assistants such as Claude |
| Other | German and English, own translations, manual, update check | Help in the app, sync over the user's own storage |

### User interface

- The drawing is the workspace. It looks like a building plan on grid paper and is always up to date.
- Each platform feels native.
- On the desktop, the user opens one model and then works only on that one. The sidebar shows the views of this model, not the other models.
- A new model starts with a quick design: wingspan, weight and airfoil are enough, Liftoff suggests the rest. The user then refines the same model step by step. There is no wizard. The results stand above the next steps.
- On the desktop, the sidebar always uses the full height. The input area on the right is always visible.
- Sample models stand out only while the user has no own models.
- Trying out in the test flight never changes the model. Only one button adopts the values.
- A crash in the test flight ends with one of several small, quiet scenes with dry humor. They are drawn like the model, harmless, and never hide the verdict.
- Technical functions are explained in everyday language.

### Documentation

- Documentation is a feature, not an add-on. It is part of the app and opens in context.
- A small info button next to a number shows a short explanation and links to the full page.
- The same pages will be on the web.
- Everything is written new, in German and English. The old Word manual is not reused.

### Existing users

- Old models can be imported. The old files stay unchanged.
- The old update check reads a file on idev.ch. We will use it to tell users about the new version. This is not switched on yet, see [infrastructure.md](infrastructure.md#users-of-the-old-liftoff).

## Not in the beta yet

- The app for Android. It is in the source, but not released and not tested on a real device. Decided: the apps for iOS and Android get the same features as the desktop app. Both already have them, see [iOS app](architecture.md#ios-app) and [Android app](architecture.md#android-app).
- Sync between devices over the user's own storage. It is in the source, but not tested on real devices, see [architecture.md](architecture.md#storage-and-sync).
- The help pages on the web
- Turns, wind and steering in the test flight, and an export for flight simulators
- More formats, see [architecture.md](architecture.md#packages-for-file-formats)

## Proposed

- After the import, show all old and new results side by side, with the reason for each difference. Today the app compares only the center of gravity and the best glide ratio.
- Find three to five testers for the beta in model building forums.
- Overlay variants in one drawing and in one polar chart.
- Export STEP and 3MF later.
- Help with the fuselage. A model builder asked for it: programs calculate the wing, but nobody helps with the proportions from nose to tail. Two ideas, not decided: guide values for nose length, tail arm and fuselage height, or draw the fuselage in the side view, together with the wing. Both need rules of thumb from model builders. Drawing it also needs the fields for the fuselage, see [Open](#open).
- Confirm the calculation of V-tails with flown models, see [calculation.md](calculation.md#v-tail). Then remove the note in the app. The data of a first model is in [docs/help-review.md](../docs/help-review.md#erstes-geflogenes-modell), but it does not decide the question.

Wishes of model builders, not decided:

- Enter the flying weight directly. Today the user enters the weight without the wing, and Liftoff estimates the wing.
- Read the planform of a wing from a PDF or DXF file. This is a lot of work, because such files do not say which line is which.
- Say more clearly at the static margin that it only changes the size of the suggested tail, and not the center of gravity.

## Open

- Who checks the domain content? An experienced model builder must review results, terms and help texts. The questions are in [docs/help-review.md](../docs/help-review.md). Help is welcome.
- Does the model file store dimensions of fuselage, vertical tail and dihedral? A true 3D view needs them. The old files do not have them.
- May users still add their own translations?

## Risks

| Risk | What we do |
|---|---|
| Wrong spar values can break a wing | Check twice, print the assumptions on the report, say that no safety margin is included |
| Five platforms take long | Release the desktop first, the others when they are usable |
| Convincing but wrong help texts | A source for each statement, review by a model builder |
| Unclear rights to old airfoil data | Ship the old database as before, one folder per family, so that a family can be removed on request. New airfoils only when cleared. See [modern_airfoils.md](modern_airfoils.md) |
| Third-party code in the old repository | Never copy from `externals` |
