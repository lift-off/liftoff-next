# Business concept

> **Kurzfassung (Deutsch):** Liftoff wird neu gebaut, damit das Wissen aus dem alten Programm in sauberer Form erhalten bleibt und Modellbauer eine moderne Software bekommen. Gratis, Open Source, offline nutzbar, ohne Konto und ohne laufende Kosten für Marc. Der erste Release kommt für iOS, macOS, Windows, Android und Linux und kann alles, was das alte Liftoff konnte.

Status: 26 December 2026. Points are **decided** unless they are listed under [Proposed](#proposed) or [Open](#open).

## Why

Marc Dürst wrote Lift-Off with his father Hans Dürst, an expert in model building. It runs only on Windows and is written in Delphi 7. It has no tests, no layers and no automated build, so it is hard to change safely. Newer airfoils are missing.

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
- **No running costs** beyond what Marc already pays. See [infrastructure.md](infrastructure.md).
- **Little maintenance.** Few dependencies, no regular security releases.

## First release

Platforms: iOS, macOS, Windows, Android and Linux, all at the same time. The desktop version must be fully usable without a phone.

All functions of the old Liftoff stay. How they look and work may be completely new.

| Area | From the old Liftoff | New |
|---|---|---|
| Models | Create, open, save, delete, describe, sample models, import, export, send by mail | Share sheet |
| Variants | Create, copy values, describe, delete, compare | |
| Design | Center of gravity, tail, stability, performance per lift coefficient, suggested values | Results update while you type |
| Wing geometry | Any number of panels for wing and horizontal tail | Edit the shape in the drawing |
| Neutral point | Perseke, Althaus and Schenk methods, three levels for the center of gravity | Shown in the drawing |
| Spar and joiner | Carbon or pine, roving list, round and rectangular joiners | |
| Glide and sink polars | Show and print | |
| Airfoils | Create, copy, delete, edit coordinates and polars, import KOO, PEF and PLR | Modern airfoils, built-in polar calculation, `.dat` import |
| Graphics and reports | Model drawing with zoom, 6 reports with preview | 3D view, PDF |
| Interfaces | STEP-FOUR Wing Designer, KOO export | Command line |
| Other | German and English, own translations, manual, update check | Help in the app, sync over the user's own storage |

### User interface

- The drawing is the workspace. It looks like a building plan on grid paper and is always up to date.
- Each platform feels native.
- On the desktop, the user opens one model and then works only on that one. The sidebar shows the views of this model, not the other models.
- A new model starts with a quick design: wingspan, weight and airfoil are enough, Liftoff suggests the rest. The user then refines the same model step by step. There is no wizard. Marc liked the draft on 27 December 2026 and wants the results above the next steps. He has not tried it in the app yet.
- On the desktop, the sidebar always uses the full height. The input area on the right is always visible.
- Sample models stand out only while the user has no own models.
- Technical functions are explained in everyday language.

The [UI concept](https://claude.ai/artifact/GAe2s6dceHHPcYQ5rKJpRj) shows the screens.

### Documentation

- Documentation is a feature, not an add-on. It is part of the app and opens in context.
- A small info button next to a number shows a short explanation and links to the full page.
- The same pages are on the web.
- Everything is written new, in German and English. The old Word manual is not reused.

### Existing users

- Old models can be imported. The old files stay unchanged.
- The old update check reads a file on idev.ch. We use it to tell users about the new version.

## Proposed

- After the import, show old and new results side by side, with the reason for each difference.
- Find three to five testers in model building forums early, and show them previews.
- Overlay variants in one drawing and in one polar chart.
- Undo and search.
- Export STEP and 3MF after the first release.
- Offer MCP on top of the command line.

## Open

- Who checks the domain content? Marc does not build models himself. An experienced model builder must review results, terms and help texts.
- Does the model file store dimensions of fuselage, vertical tail and dihedral? A true 3D view needs them. The old files do not have them.
- May users still add their own translations?

## Risks

| Risk | What we do |
|---|---|
| Wrong spar values can break a wing | Check twice, print the assumptions on the report |
| Five platforms at once take long | Previews per platform as soon as they are usable |
| Convincing but wrong help texts | A source for each statement, review by a model builder |
| Unclear rights to old airfoil data | Ship the old database as before, one folder per family, so that a family can be removed on request. New airfoils only when cleared. See [modern_airfoils.md](modern_airfoils.md) |
| Third-party code in the old repository | Never copy from `externals` |
