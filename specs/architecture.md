# Architecture

> **Kurzfassung (Deutsch):** Ein gemeinsamer Rust-Kern rechnet auf allen Plattformen gleich. Darum herum liegt pro Plattform ein passendes UI: SwiftUI für iOS, Compose für Android, ein Web-UI für alle Desktops. Der Kern kennt weder UI noch Dateien. Dateiformate, Ablage und Export sind austauschbare Adapter. Die Desktop-App gibt es als Beta, mit Tauri als Hülle. Die App für iPhone und iPad gibt es als Beta über TestFlight. Eine erste App für Handys und Tablets mit Android lässt sich bauen, ist aber noch nicht veröffentlicht.

Status: 2 January 2027. The core, the airfoil analysis and the desktop app exist and are released as a beta. The app for iPhone and iPad is a beta on TestFlight. A first app for Android exists in the source, but is not released.

## Decisions

| Topic | Decision | Status |
|---|---|---|
| Core | Rust, shared by all platforms | Decided |
| iOS, iPadOS | SwiftUI | Decided |
| Android | Jetpack Compose | Decided |
| Windows, macOS, Linux | One web UI for all three | Decided |
| Desktop shell | Tauri, used in the beta. Dragging in the wing editor is very smooth on macOS. Not checked yet on a real computer with Linux | Decided |
| Electron | Not used. It ships its own Chromium, which needs regular security releases | Decided |
| Polar calculation | NeuralFoil, ported to Rust in its own crate `airfoil-analysis` | Decided |
| File format | New, clean, English names, documented. Formats are adapters outside the core | Decided |
| File format details | JSON, `.liftoff`, airfoils embedded | Decided |
| Command line | Yes, for tests, agents and own workflows. Works with models and airfoils, see [Command line and MCP](#command-line-and-mcp) | Decided |
| MCP | A thin layer in the command line, started with `liftoff mcp` | Decided |
| Bindings | UniFFI for Swift and Kotlin | Decided |

## Overview

```mermaid
flowchart TD
    Desktop[Desktop: web UI] --> UseCases
    iOS[iOS: SwiftUI] --> UseCases
    Android[Android: Compose] --> UseCases
    CLI[Command line] --> UseCases
    subgraph Core [Rust core]
        UseCases[Use cases] --> Domain[Domain model and calculation]
    end
    Formats[Format adapters] --> Core
    Storage[Storage adapters] --> Core
    Drawing[Drawings and reports] --> Core
    Airfoils[Airfoil library] --> Core
```

An arrow means "depends on". All arrows point to the core.

## Rules

- The core has no UI, no file access, no network and no clock. The build enforces this with `src/core/clippy.toml`, and CI checks that the core has no dependencies.
- Structure by use case, not by technical layer: design, neutral point, spar, wing joiner, airfoils, comparison.
- Calls into the core are few and coarse: model in, result out.
- Calculating never changes the input. The old code did that.
- Logic, drawings and texts live in shared code, so that the UIs do not drift apart. `use-cases` puts core, adapters and airfoil analysis together. The apps and the command line add only their own surface.

## Repository layout

Proposed. One repository for everything.

Decided on 30 December 2026: all source code is in `src`, and the core and each app have their own folder there. `src/shared` holds what the core must not contain and more than one app uses.

| Folder | Content |
|---|---|
| `src/core` | Domain model, calculation, use cases |
| `src/desktop` | User interface for the desktop |
| `src/ios` | App for iPhone and iPad |
| `src/android` | App for Android phones and tablets |
| `src/cli` | Command line, and the MCP server for assistants |
| `src/shared/airfoil-analysis` | Port of NeuralFoil. Same rules as the core, no dependencies |
| `src/shared/adapters` | File formats, airfoil library, export |
| `src/shared/use-cases` | What every app and the command line do with a model: results, suggestions, samples, plan, test flight. No user interface |
| `src/shared/mobile` | Bindings for the apps on phones and tablets, see [iOS app](#ios-app) and [Android app](#android-app) |
| `skills` | Skill that tells assistants how to design a model, ships inside the desktop app |
| `help` | Help texts in German and English |
| `data/airfoils` | Airfoil library, each source in its own folder with a README about its rights |
| `docs` | File format, release notes, questions for a model builder |
| `landing_page` | Website |
| `tools` | Scripts for airfoils, licenses, releases and the website |

## Files

Decided. Fields for the fuselage, the vertical tail and the dihedral are still open, see [business_concept.md](business_concept.md#open).

- One JSON file per model with the extension `.liftoff`. It holds all variants and all airfoils it uses.
- Inputs only, no results. A missing field means "not entered". Liftoff suggests a wing loading, a static margin, a tail arm and a horizontal tail if they are missing. The rules are in `src/core/src/suggestion.rs`.
- The unit is part of the field name. Lengths are in millimeters.
- The wing shape is stored in one place. The old files store it twice, sometimes with different values.
- Unknown fields are kept on save. A file with a newer format version opens read-only.
- A model with a V-tail has the format version 2, all others stay at 1. The V-tail is in `horizontalTail.vTail`, without the fields that a horizontal tail needs. So Liftoff up to 0.12 refuses the file and names a newer version as the reason, instead of calculating a horizontal tail. In the apps the opening angle is the field `vTailOpeningAngleDegrees` of the variant, so that a suggested tail can follow it.
- Users have files in this format since 0.9.0. Later versions must still read them.
- Models and variants have a fixed `id` that stays when the file is renamed or shared.

The schemas are in [docs/file-format](../docs/file-format). Reading and writing is in `src/shared/adapters/src/liftoff_file`. The app keeps the file document while a model is open, because the core does not know ids, descriptions and unknown fields.

### Import of old files

The import is in `src/shared/adapters/src/legacy`. It returns notes for the user next to the model.

- The `id` comes from the content of the old file. Importing the same file on two devices gives one model.
- If the panel break in the basic data differs from the first break of the wing geometry, the geometry wins. The other value goes to `legacy` and is used only by the classic mode.
- Panel breaks outside the tip are kept and reported, because the old Liftoff calculated with them. This happens in Nimbus4_neu.
- Variants without wingspan, root chord or tip chord are skipped.
- An airfoil name must match except for upper and lower case. Otherwise the import only suggests similar names, such as `S4083 (8%)` for `S 4083`.
- Airfoil points are put in one order. If the outline looks damaged, the user has to check it. This affects 38 of the 2242 old airfoils. They have `outlineUnclear` in the file.

### Desktop app

Proposed. The code is in `src/desktop/src-tauri/src/documents.rs`.

- The name of the model is in the sidebar and can be changed there. A new model asks for it at once. The next save renames the file too, unless another file has that name.
- An opened `.mdl` file always gives a new model without a file. The first save asks for a place. Files of the old Liftoff are only read.
- Saving a model under another name gives a copy with its own `id`. A model that starts from a sample gets its own `id` too.
- The app writes to a temporary file first and then replaces the old one. A crash never leaves half a model.
- If another program changed the file since Liftoff read it, Liftoff asks before it overwrites the file.
- A missing sweep offset stays missing in the file until the user changes the shape of the wing.
- An import looks for the airfoils next to the model, in a folder `airfoils` next to it and then in the library. If one is still missing, the user can choose a folder or replace it. The search then starts with the missing name.
- The airfoil library is a Tauri resource, so its files lie next to the program.
- Center of gravity and neutral point come from the complete geometry with the sweep offsets.
- A Wing Designer file replaces the shape of the wing or of the horizontal tail in the open variant, and undo brings it back. What the file does not have stays: spar width, distance of the tail, and an airfoil that nobody knows.
- An export for Wing Designer names the airfoils, but not their folder. Their outlines are exported on the airfoil page.
- Installing Liftoff connects `.liftoff` files with it, but not `.mdl`, because the old Liftoff may still be in use. On Windows and Linux a double click starts another window of its own.
- Deleting a model or an own airfoil moves its file to the trash of the system. The old Liftoff deleted for good. If there is no trash, nothing is deleted. Samples cannot be deleted.
- A message offers to undo the last deletion. Liftoff keeps the content of the file in memory and writes it again, because the Finder has no "Put Back" for files that other apps delete, and it also works in a cloud folder. It never replaces a file. The copy in the trash stays.
- To send a model, Liftoff opens an empty e-mail and shows the file in its folder. A link cannot attach a file, and every system has another way to do it.
- The app starts with a page of all open models and samples. Opening one adds its views and reports to the sidebar. "Models" leads back, and the model stays open with its unsaved changes.
- Decided: the models page has one list "My models". It shows every model in the folder for models and its subfolders, three levels deep, and the last ten from other places with the name of their folder. Recently used ones come first, unsaved new ones stand before them. The samples follow.
- The list reads every file for its picture. In a cloud folder this can download the files. Paths of the last models are in `recent.json` in the data folder of the app.
- Decided: the sidebar is always there, except on the welcome page. "Models" is at the top, the views and reports of the open model follow. Headings group them by the page areas of the phone, with the same names: Draft (Quick design, Shape), Flight (Center of gravity, Performance, Test flight), Build (Spar, Joiner), Output (Compare, Reports). So the user finds everything again on the other device. The groups do not fold. In a low window only the views scroll. The airfoils belong to no model, so they stay at the bottom, outside the groups. Without an open model they show the library, and nothing can be put into a wing.
- Each card of the models page has a menu to rename, copy and delete the model, also with a right click. Copying saves a new file in the same folder. Renaming saves the model at once, unless it has other unsaved changes.
- Decided: a toolbar holds only the main action of its page and the help. Rare actions are in the menu. Content opens with a click on its card.
- "New model" starts with a few inputs from `src/shared/use-cases/samples/new-model.liftoff`. Everything else is a suggestion.
- The first view of a model is the quick design. It has the few inputs of a rough design, then the results, and below them one card per next step. The cards say what is rough, decided or missing.
- One dialog holds the descriptions of the model and its variants, and adds, copies, renames and deletes variants. Nothing changes until the user confirms. A deleted variant cannot be undone, all else can. A new variant starts like a new model.
- Decided: a page compares the variants of a model, one column per variant, with inputs and results by topic. The user chooses the variants and can hide identical values. Two values are identical if they look the same after rounding. Breaks are compared by their order from the root. The printed comparison stays short.
- There is no second set of data for the quick design. It changes the same variant as the other views. A new wingspan scales the whole wing, a new aspect ratio only the chords. Without entered sweep offsets the quarter-chord line stays straight.
- Suggestions carry a mark in the UI, so that they follow the other inputs. A changed value loses its mark. Saving removes all marked values, and a new suggestion is no unsaved change.
- The five other views, except the test flight, show the same wing. Above is the drawing, below are the results of the view. Every change calculates everything again.
- The spar view and the joiner view start with the load cases of the old Liftoff, for carbon and for pine.
- Points outside the polars are pale or dashed. The best glide ratio is then the best covered one and says "at least".

| Package | Reason |
|---|---|
| `tauri-plugin-dialog` | Native dialogs for files and folders. Part of Tauri |
| `uuid` | Random ids for models. Small and widely used |
| `serde_json` | Settings file and the configuration of assistants, in the same order as before. The file formats use it anyway |
| `toml` | Reads the configuration of ChatGPT and Codex. Tauri needs it anyway |
| `trash` | Moves a file to the trash of each system. This needs system calls that our own code must not make, because it forbids `unsafe`. It brings one more small package, on Linux only |
| `tauri-plugin-updater` | Checks the signature of an update and installs it on each system. Part of Tauri. It brings an HTTP client, but no TLS of its own |

### First start and old models

Decided: own models and own airfoils of the old Liftoff are copied, samples and shipped airfoils are not. The rest is proposed. The code is in `src/shared/use-cases/src/old_liftoff.rs`, `welcome.ts` and `tour.ts`.

- The first start shows a welcome page at once. Liftoff looks for files of the old one in the background, only while this page or the import from the menu is open. If there are any, the choice for old models says so. Leaving the page stores `isWelcomed` in the settings.
- Only on Windows does Liftoff know where to look: `%APPDATA%\LiftOff\Models` and `STEPFOUR\airfoils` in the common program files, also in the `VirtualStore` of the user. Elsewhere the user chooses a folder with copies. It is searched three levels deep.
- Own and shipped airfoils lie in the same old folder. An airfoil belongs to the user if the library has none with the same name, coordinates and polars. Comparing all shipped ones takes time, so the models are offered first and the own airfoils follow.
- A changed airfoil with a known name comes as "RG 15 (own version)", and the copied models use it. The shipped one stays.
- The models go to the folder for models from the settings, or to `Liftoff` in the documents. Nothing is replaced, a second copy gets a number.
- The page compares center of gravity and best glide ratio of the first variant in both calculation modes. If something is missing for the calculation, it names the reason instead. The user can keep the classic mode for the copied models. Their files then name it.
- Decided: the welcome page offers four equal choices: a new model with a tour, the models of the old Liftoff, a sample, or a start without a tour. The paths of the old files stay hidden until the user asks for them.
- The tour shows short hints next to the real controls on every page of a model. The app stays usable, and the tour goes along when the user opens another page. The help menu starts the tour and the welcome page again.
- On Windows 11 the search finds the models of the user. The VirtualStore is not tested yet.

### Settings and small windows

Proposed. The code is in `settings.rs` and `windows.rs`.

- Settings, the about window and the help are windows of their own, as usual on macOS. They have their own pages, `settings.html`, `about.html` and `help.html`.
- The settings are in `settings.json` in the data folder of the app. Without a readable file, the app starts with the default settings.
- A change is saved at once, and every window hears of it.
- Language and appearance follow the system until the user chooses something else.
- Decided: a model can have its own calculation mode, above all for old models. It is in the model file and applies to all variants. The mode from the settings applies to all other models. The sidebar and every report page name the mode that counts. Changing it is no undo step.
- The folder for models is only where the dialogs start. A saved model stays in its own folder.
- For own airfoils, Liftoff makes a folder `Liftoff airfoils` in the chosen one. Otherwise it would search a whole cloud folder for airfoils at every start. It copies the present airfoils there, replaces nothing and never deletes the old folder.
- Updates are described in [infrastructure.md](infrastructure.md#updates). Only Rust can call the updater, the UI has no permission for it.
- Links open in the browser of the user. This runs the command that each system has for it, so no package is needed.

### Test flight

Proposed. The calculation is in `src/core/src/test_flight.rs`, the view in `testflight.ts`, `trial.ts` and `crashes.ts`.

- The view sends its settings with the open variant and gets the whole path back. The page only plays it. While one flight is calculated, only the last change waits.
- The app computes a table of lift, drag and moment for each airfoil of the wing. This takes about 0.1 s, so the open model keeps the tables until its airfoils change. The core only reads them.
- The settings on trial are no part of the model. "Adopt" writes `centerOfGravityMm`, `decalageDegrees` and, through the wing loading, the weight in one undo step. Both fields are optional, so the format version stays 1.
- The three levels stay suggestions of Liftoff. Adopted values stand beside them as "From the test flight": below the levels, in the drawing, at the root airfoil, in the results, the comparison and the report. Nothing else uses them.
- The bar with the results of the model is hidden in this view, so that it does not contradict the values on trial.
- The crash animations are SVG and CSS. Their figures are solids in `forms.ts`, drawn in the light and the colors of the model, so that they look like part of the drawing. Each comes once before the first repeats. Without them, for users who want less motion, the page shows the last picture.

### Reports

Proposed. The code is in `src/desktop/ui/sheets.ts`.

- There are the six reports of the old Liftoff and a plan to scale. They show the open variant, also with unsaved changes. The comparison shows all variants.
- The preview is the printed page: A4 sheets in HTML, always in the light colors. The print dialog of the system prints them or saves a PDF, so no library for PDF is needed.
- The core has no reports. Values that only the reports show are in `details` of the result.
- The plan uses the largest usual scale that fits on the sheet. It has a line of 100 mm to check the print. Checked on paper on macOS and Windows on 27 December 2026: on A4 the scale is right. With Letter as the paper, the print dialog shrinks the page to 94 %. On Linux the print dialog adds margins and shrinks the page to about 94 %.
- The plan to scale is an overview to look things up. To build, there is the plan in full size, see below.
- The spar report names the materials and the load it assumes.
- Shear area in the spar report is what the shear force needs, as in the old report.

### Build the spar

Proposed. The user checks off in the workshop which rovings already lie in a carbon spar.

- The rovings are listed by length, not by station, because that is how one cuts and lays them. A roving starts at the center line. The rovings of a station are needed until the next one, so it ends one station after the last one that needs it.
- There are four caps: left and right, upper and lower. The model does not say whether the spar runs through the center, so the lengths are for one wing half and have no extra.
- The file keeps the lengths that were laid per cap, in the optional field `sparBuild` of the variant. The format version stays the same, because older versions keep unknown fields. The progress moves with the model between the devices.
- What still counts is calculated: each laid roving counts for the longest cut that it is long enough for. So the progress survives a change of the model. Up to 10 mm may be missing, because nobody lays more exactly.
- The file also keeps the list that the user started with. If the model needs another list, the apps warn until the user confirms the new one.
- A copy of a model or a variant starts without laid rovings.
- The screen stays on while the page is open. The desktop app uses the Screen Wake Lock API of the web view and goes on without it where it is missing.
- On the desktop, laid rovings are saved without a click if the model has a file and nothing else is unsaved.

### Plan in full size

Decided on 28 December 2026: Liftoff gives the plan in full size, as PDF, as A4 sheets, as airfoil templates and as DXF. The details below are proposed. The code is in `src/shared/adapters/src/full_size_plan`. The buttons are beside the report "Plan to scale".

| File | Content |
|---|---|
| PDF, one page | Wing and horizontal tail, for a plotter or a copy shop. The tail stands below the wing to save paper, so the ASW 15B fits on a roll of 610 mm |
| PDF, A4 sheets | The same drawing with an overlap of 10 mm, crosses, lines to cut and an overview. Blank sheets are left out |
| PDF, airfoil templates | One rib for each section of the wing on A4 in landscape. A chord above 267 mm goes over several sheets |
| DXF | Everything in one drawing in mm. The horizontal tail stands at its real distance |

- A V-tail is drawn in its real size, along the slanted half, with the opening angle in its label.
- It shows the right half, and only what the model really has. Fuselage, vertical tail and dihedral are assumed elsewhere, so they are not in the plan.
- The model does not say where the spar stands. The plan suggests the thickest place of the airfoil, because the calculation of the spar uses the full thickness. The plan calls it a suggestion. Without a spar width or an airfoil, the plan says that the spar is missing.
- A section without an airfoil gets the shape between its neighbors, in proportion to the distance.
- The rib under a sheeting is the area in which a circle with the radius of the sheeting stays inside the airfoil. So the distance to the outline is the same everywhere, also at the nose.
- Liftoff writes the PDF itself. The print dialog scales some paper sizes, and lines and texts need no library. The file asks the print dialog not to scale. Every page has a line of 100 mm, the large page one in each direction.
- The texts use Helvetica without embedding it. A copy shop that needs embedded fonts must convert the file.
- A PDF page can be 5080 mm long. For longer wings there are the A4 sheets and DXF.
- DXF is in the version of AutoCAD R12, because nearly every program reads it. It has no field for the unit, so the drawing also has the line of 100 mm. The layers are `OUTLINE`, `BREAKS`, `QUARTER_CHORD`, `SPAR`, `AIRFOILS`, `MARKS` and `LABELS`.
- Open: print a page on paper and measure it, and open the DXF in a CAD program.

### Shaded model

Proposed. The code is in `src/desktop/ui/solid.ts`.

- The plan and the 3D view draw the same solid. The files have no dimensions of fuselage, vertical tail and dihedral, so these are assumed. The halves of a V-tail stand at their real angle and replace the vertical tail. The outline that the user drags shows them in real size, wider than the solid below. The window and the report say so. No calculation uses them.
- The airfoils of the solid are generic. Only the thickness of the wing is the real one.
- The drawing is SVG without a 3D library. Parts are drawn from back to front. A model has few parts, so this is enough.
- The design report prints the model as it is turned in the preview.

### Help

Decided: the help is part of the app, can be opened from everywhere and is written new. The pages are not on the website yet. Proposed is how it works:

- Each page is a Markdown file in `help/de` and `help/en`, so the website can later use the same files. Both languages have the same pages, anchors and structure. A test checks this and every link.
- An anchor such as `<a id="sweep"></a>` stands above its heading, because the headings differ between the languages.
- The short text behind an i-button is in `src/desktop/ui/texts.ts`. `TERM_HELP` in `help.ts` leads from each term to its place in the help. The compiler reports a term without help.
- The app reads only the part of Markdown that the pages use. This needs no library.
- The help is a window of its own next to the main window, so it covers neither the drawing nor the inputs. Without room on the screen it lies over the right edge, and the user can move it. It stays above the main window.
- When the user changes the view, an open help window shows the page of the new view. Only the first steps stay, because they lead through several views.
- Statements that a model builder still has to check are in [docs/help-review.md](../docs/help-review.md), in German.
- Decided: the views, reports and help pages of spar and joiner carry a calm grey note. It says that the formulas are those of the old Liftoff and that no safety margin is included. It does not depend on the review.

### Airfoil library

Proposed. The code is in `src/shared/adapters/src/airfoil_library.rs`.

- A library is one or more folders with one `.liftoff` file per airfoil: the shipped ones in `data/airfoils` and a folder of the user. If a name is in both, the airfoil of the user wins.
- Opening reads only names and descriptions. An airfoil is loaded when it is needed.
- The page `Profile` shows the outline, the polars and the speed that belongs to each Reynolds number. While the user chooses an airfoil, the present one is drawn in red.
- The search ignores spaces, punctuation, upper and lower case. `hq w 2.5 12` finds `HQ-W-2.5-12`. Without a match it shows the names with the longest common beginning.
- A user can create, copy, edit and export every airfoil, and delete the own ones. The editor changes description, coordinates and polars. The code is in `airfoileditor.ts`.
- A changed shipped airfoil becomes an own one with the same name. When the user deletes it, the shipped one counts again.
- A model file has its own copies of the airfoils. Saving an airfoil also changes the copy in the open model, but not the ones in other models. When an airfoil is deleted, the open models that use it keep a copy.
- A new airfoil starts as NACA 2410. Polars that the user changed by hand no longer name the program that computed them.
- A user can import `.dat` files (Selig or Lednicer order, also with the ending `.dat.txt` that Safari gives them), `.airfoil` files, `.koo` files or a whole folder of them, for example of an old Liftoff. Only airfoils that are not in the library yet are added, nothing is replaced. They go to the folder `airfoils` in the data folder of the app, or to the one from the settings.
- A `.koo` file brings the polars of the `.pef` or `.plr` file with the same name, like in the old Liftoff. The code is in `src/shared/adapters/src/legacy/text_files.rs`. There are no original files of these formats in the repositories, so it follows the old source code only. Real files would help to test it.
- The name of a `.dat` airfoil is its first line. If that name is taken by a different outline, the file name is used.
- After an import the app computes missing polars in the background, for 24 Reynolds numbers. The user can stop this and compute them later on the page of the airfoil.
- An airfoil chosen for the wing or for one section also sets the thickness there. A blended panel break blends the thickness too.
- Below the search, links lead to airfoils that Liftoff cannot ship, see [modern_airfoils.md](modern_airfoils.md#links-to-other-sources).
- The search can be limited to a range of thickness.
- The shipped airfoils take 31 MB, or about 6 to 8 MB compressed. An app should ship them as files next to the program, not inside it.
- On the command line: `liftoff airfoils import` and `liftoff airfoils search`.

### Packages for file formats

| Package | Reason |
|---|---|
| `serde`, `serde_json` | JSON. Widely used and well tested with damaged input. Tauri needs them anyway |
| `roxmltree` | Reads the old XML. Small, read-only, rejects DTDs |

As a test, the 22 model files of the old repository were converted to the new format and back. The old calculation gave the same results for all 28 variants that contain data.

| Format | Direction | Status |
|---|---|---|
| `.mdl`, `.airfoil` (old Liftoff) | Import | In the beta |
| KOO, PEF, PLR, Wing Designer (`.s4w`) | As in the old Liftoff | In the beta |
| `.dat` (Selig, Lednicer) | Import, export | In the beta |
| XFOIL polars | Import, export | Planned |
| DXF | Export | Done, see [Plan in full size](#plan-in-full-size) |
| XFLR5 and flow5, SVG, CSV, JSON | Export | Planned |
| STEP, 3MF | Export | Later |

## Command line and MCP

Decided: the command line ships inside the desktop app, and `liftoff mcp` makes it a tool for assistants such as Claude. Proposed is how:

- `liftoff models` creates, imports, checks and calculates models and writes the plan. `liftoff airfoils` searches, imports and analyzes airfoils. `--json` gives every result as JSON, except for the import of airfoils.
- An existing file is replaced only with `--overwrite`.
- Text and errors are in English. Only the plan has a language.
- Each command explains itself with `--help`. `src/cli/src/help.rs` lists the commands and options once, for the help and for checking the input. The documentation is the help page `command-line.md`, which the README links. A test fails if a command or option is missing there.
- It finds the shipped airfoils next to itself, like the app. `--airfoils` adds folders. It does not read the settings of the app, so it does not know the folder for own airfoils.
- The wind tunnel gives more than in the app: moment, transition, and other conditions such as Ncrit and a turbulator. The polars in a file always have the usual conditions.
- An assistant can design an airfoil and use it in a model. The airfoil is only in that model, not in the library.
- The tools of the MCP server do the same as the commands. The code is in `src/cli/src/mcp`. There is no logic of its own, so app, command line and assistants give the same results.
- The server talks over standard input and output. It opens no port and has no network access.
- It speaks MCP 2026-07-28 and the older versions with a handshake, back to 2024-11-05, because many programs still use them.
- The protocol is written by hand. The server only needs a few messages, and a library would bring an async runtime.
- Paths must be absolute, because an assistant does not know the folder in which the server runs.
- The schema of the inputs comes from `docs/file-format/liftoff-model.schema.json`. Unknown fields are an error, so that a typing mistake of an assistant does not get lost.

### Connecting assistants

Decided: the page AI of the settings connects Claude, Claude Code, ChatGPT and Google Antigravity with one click and installs a skill if the user wants it. Proposed is how. The code is in `src/desktop/src-tauri/src/assistants.rs`.

- Nothing changes in another program without a click.
- Liftoff adds one entry to the configuration of the assistant. Everything else in the file stays. If Liftoff does not understand the file, it changes nothing.
- Claude Code writes to its own file all the time, so Liftoff runs `claude mcp add` instead. ChatGPT and Codex share `~/.codex/config.toml`.
- [Antigravity replaced Gemini CLI](https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/) for private users in June 2026. Companies and API keys still work with it, so Liftoff shows it only if it is there. Both have a file of their own in `~/.gemini`.
- Open: the Gemini app for macOS. It has local MCP servers too, but keeps them in a database of its own.
- The entry names the command line inside the app and the folder for own airfoils. If one of them changes, the settings show the connection as outdated.
- An app that runs from the disk image cannot be connected, because its path is only temporary.
- The skill is in `skills/liftoff-design`. It tells how to design a model, the MCP server tells how to use the tools. One text serves all assistants: `~/.claude/skills` for Claude Code, `~/.agents/skills` for ChatGPT, Codex and Antigravity.
- After an update with another skill, Liftoff asks once whether to replace the installed one.
- Uninstalling Liftoff leaves the entries and the skill. The user removes them in the settings before.

## Storage and sync

Decided: no Liftoff server. Users sync over storage of their choice, such as iCloud, Google Drive, OneDrive or Dropbox. iCloud is the default on Apple devices. Everything works offline.

Proposed, and in use:

- The storage is a plain folder with one file per model and the folder `Liftoff airfoils`. The system or the app of the provider copies the files between the devices. Liftoff has no network code for it.
- **iPhone and iPad.** The user chooses iCloud Drive, only this device, or another folder. With iCloud Drive, the models are in the container `iCloud.ch.idev.liftoff.mobile`, which the user sees as the folder "Liftoff".
- **Android.** The user chooses only this device or another folder. On the device, the models are in the private folder of the app, and a `DocumentsProvider` shows them in the app "Files" as "Liftoff". Another folder comes from the file dialog of the system, and the app keeps the permission for it.
- **Mac.** The desktop app is not in the App Store and has no container of its own. "Share Storage" sets its folders for models and own airfoils to `~/Library/Mobile Documents/iCloud~ch~idev~liftoff~mobile/Documents`. The button is only there if this folder exists.
- **Changes from other devices.** The iOS app watches the folder. The Android app looks when it comes to the front and before it saves. The desktop app looks when its window comes to the front and every 15 seconds. It takes over a changed model only if there are no unsaved changes. Otherwise it asks before it overwrites, as before.
- **Conflicts.** If two devices changed the same model, iCloud reports it, and the iOS app keeps each version as a model of its own. The Android app compares the content before it saves and keeps the other version as a model of its own, also if it cannot read it. If it may not see the folder of the file, the other version goes to the other models. Other providers make a second file themselves.
- **Airfoils on Android.** The Rust code cannot read the files of other apps, so the app has a copy of the folder `Liftoff airfoils` and compares both sides. If both changed an airfoil, it keeps both. If one side deleted an airfoil that the other one changed, the changed one stays.
- **Problems on Android.** If the app cannot save a model, the model stays open, and the user decides whether to close it without the last changes.
- A file that is only in the cloud appears in the list, and the app asks the system for it.

Open:

- The sync itself is not tested on real devices yet: iCloud between iPhone, iPad and Mac, and conflicts.
- Some storage apps do not let other apps choose a folder. Then they are gray in the selection of iOS. Check Google Drive, OneDrive and Dropbox on a real device.
- On Android, check on a real device which storage apps offer a folder. An app such as Google Drive that offers only files may need its own adapter.

## iOS app

Proposed, and in use in `src/ios`. It needs iOS 18.

- **Bindings.** The crate `mobile` is the only one that knows UniFFI. `src/shared/mobile/src/remote.rs` mirrors the types of `use-cases` and `adapters`, and the compiler reports every difference. The same crate serves Android. A section is called `WingSection` in Swift, because SwiftUI has its own `Section`.
- **State.** The app holds the inputs of a model as plain Swift values. `OpenModel` keeps the file as it was read, with polars and unknown fields, and never changes. Each change calls `calculate` in the background, with the whole variant in and all results out.
- **Suggestions.** A missing input stays missing in the variant. The app shows the suggested value from the result. So a suggestion can never reach a file.
- **Models.** Decided: the app has its own first screen with a list of drawn models, not the file browser of iOS. `ModelFolder` does all file access, coordinated with other devices. `OpenFile` holds a `UIDocument`, which saves by itself. The name of a model follows the name of its file. "Open…" opens a file from any other place and leaves it there.
- **Delete.** A deleted model goes to the trash if the storage has one, and "Undo" writes it back. `trashItem` coordinates the access itself. Inside another coordination it waits forever.
- **Old models.** "Open…" also takes a `.mdl` file and makes a model of the user from it. A new model offers the samples and the import, as long as nobody has changed it.
- **Appearance.** Automatic, light or dark, with the colors of the desktop app: paper when light, blueprint when dark. The drawings lie on grid paper.
- **Samples.** The first screen shows the samples as drawings. A tap puts a copy into the storage of the user and opens it, so the sample itself never changes. An unchanged copy serves again.
- **Model in 3D.** The drawing starts as a plan from above with the wingspan, then the model rises from the paper. It swings on after a finger lets go, and new values change its shape softly. With "Reduce Motion", nothing of this moves by itself.
- **Real size.** The app writes the assumed solid as a USDZ file in meters, and the viewer of iOS puts it in the room. The app needs no access to the camera. The button is missing in the simulator, which has no AR.
- **Navigation.** Decided: an iPad has the sidebar of the desktop app, with the same groups in the same order. A phone has four areas as tabs at the bottom, and the pages of the area at the top: Draft (Design, Shape, Airfoils), Flight (Balance, Performance, Test Flight), Build (Spar, Joiner), Output (Reports, Compare). On its side, a phone has the areas at the left. Nothing scrolls sideways. The bars have the solid blue of the blueprint. They are our own, because the bars of the system are made of glass. The first screen is always a blueprint, in the light appearance too.
- **Shared pages.** Airfoils, reports, comparison, help and the about page are the pages of the desktop app in a web view, so that both apps always show the same. `src/ios/Web` holds only the frame. `src/ios/build-pages.mjs` builds them with Node and without any package. They load from the app itself, never from the network. `resultsForPages` in `mobile` gives them the same JSON as in the desktop app.
- **Airfoil page.** It asks `backend.ts` the same questions as on the desktop. `src/ios/Web/appbackend.ts` passes them on to the app, and `answer_airfoil_page` in `mobile` answers them with `src/shared/use-cases/src/airfoil_page.rs`. The app only shows the file dialogs. Own airfoils are in the folder `Liftoff airfoils` of the storage.
- **Changed airfoils.** An open model never changes in Rust. If the user changes an airfoil of the model, Rust returns a new one and the document takes it. A deleted airfoil stays available for the open models until the app ends.
- **Help.** The app uses the pages in `help`. `src/ios/Help` has only the parts that differ on a touch screen. `src/ios/help.mjs` puts them in place of the part with the same heading. A part without text removes it. The page about the command line is only in the desktop app.
- **Crash.** The scenes come from `crashes.ts` of the desktop app. A clear web page lies over the flight and shows them where the model hit the ground. On a phone the flying model is small, so the scene comes closer.
- **Print.** A PDF has A4 sheets in real size. A test checks the pages.
- **Plan in full size.** The same PDF and DXF files as in the desktop app, from `src/shared/use-cases/src/plan.rs`.
- **Plan in 2D.** The plan has the same dimensions, points and plus buttons as in the desktop app. Fingers drag it. The rules are in `PlanShape`, the same as `dragged` in `src/desktop/ui/model.ts`. While a finger drags, the variant is only a draft, so that one drag is one step to undo.
- **Controls.** Cards, gray input boxes, result grid, buttons and line icons look like the ones of the desktop app. `Cards` replaces the form of the system.
- **Buttons above the keyboard.** They are a part of `Cards`. The keyboard toolbar of SwiftUI was sometimes missing.
- **Sheets.** They have a header of their own. In the bar of the system, iOS shows the buttons of the document in every sheet.
- **Texts.** Texts are in a string catalog with English as the key and German as the translation. The terms with their explanations have the same words as in the desktop app. A change there needs the same change here.
- **Build.** The Xcode project builds the Rust code itself with `src/ios/build-core.sh` and writes the Swift interface to `src/ios/Generated`, which is not in Git. The Rust code is always optimized.
- **Welcome page and old Liftoff.** The page of the desktop app in a web view, `welcomepage.ts`. It opens at the first start, and later from the menu on the first screen. iOS cannot look for the old Liftoff, so the user chooses a folder. The rules for the copies are in `src/shared/use-cases/src/old_liftoff.rs`, for both apps.
- **Tour.** The same steps as on the desktop, in `Tour.swift`. It is native, because it points to native controls. It opens the page of each step, because a phone does not show all pages at once. The hint waits while the user types.
- **Lists.** `Cards` lays out all rows at once. With a lazy stack, SwiftUI sometimes never finished the layout when the keyboard came up.
- **Scope.** The app has the features of the desktop app. Updates come from the App Store.

| Package | Reason |
|---|---|
| `uniffi` | Writes the Swift and Kotlin interface to the Rust code. Decided. License MPL-2.0 |

Swift packages: none.

## Android app

Proposed, and in use in `src/android`. It needs Android 8, API level 26. The code is in Kotlin with Jetpack Compose. It has the same features and the same look as the iOS app, and everything in [iOS app](#ios-app) holds here too, except for these points:

- **Bindings.** UniFFI writes the Kotlin interface from the same crate `mobile`. `src/android/uniffi.toml` sets the package. JNA connects it with the Rust library.
- **Dependencies.** Jetpack Compose with Material 3 and `activity-compose` for the user interface, JNA for the bindings. JUnit and `org.json` only for tests. Nothing else.
- **Versions.** Compose stays at the newest version that builds with the installed platform. Compose 1.13 needs Android 37.1.
- **Texts.** `build-assets.mjs` makes `texts.json` from the string catalog of the iOS app. `src/android/texts.json` has only the texts that iOS does not have. A test finds missing and unused ones.
- **Shared pages and help.** The same script builds the pages with `src/ios/build-pages.mjs`. `src/android/Web` and `src/android/Help` have only the parts that differ. The pages load from the app itself under `https://liftoff.invalid`, and the app has no permission for the internet.
- **Files.** `Node` hides whether a folder is on the disk or comes from the file dialog of the system. Rust reads own airfoils only from a real folder, so `AirfoilMirror` keeps a copy of those in a chosen folder.
- **Old Liftoff.** The app copies the chosen folder first, because Rust needs real files. If the storage is a chosen folder, the models take a way over a folder of the app.
- **Other apps.** A model that another app gives to Liftoff is copied into the storage, because such an app often allows only reading. "Open…" changes the file where it is.
- **Print.** The system prints the page. "Share PDF" writes the same pages without the dialog. This needs a class in the package `android.print`, because Android has no open interface for it. If it fails, the app opens the dialog, which can save a PDF too.
- **Share.** The share dialog of Android has no entry for saving a file. `SaveActivity` adds "Save File" to it.
- **Navigation.** A phone has the four tabs of the iPhone, a tablet the sidebar of the desktop app. The width of the window decides, not the device, so it also works beside another app.
- **Back.** The back gesture closes a sheet first and then the model.
- **Build.** Gradle runs `build-core.sh` and `build-assets.mjs`. The result is in the `build` folder, never in Git. The library is for `arm64-v8a`, `armeabi-v7a` and `x86_64` and supports memory pages of 16 KB. `armeabi-v7a` is for old and cheap devices, some of which have a 32-bit Android on a 64-bit chip. It gives the same results up to the last digit. Google Play gives each device only its own library. 32-bit devices with an Intel chip are left out.

What the iOS app has and the Android app does not:

- **Real size.** The model in the room needs ARCore and a viewer, which would be a new dependency. Open: do we want it?
- **Trash.** Android has none for files of an app. "Undo" stays for 10 seconds.
- **iCloud Drive.**

## Polar calculation

NeuralFoil is a neural network trained on XFOIL results. It is small, works offline and has the MIT license. The original is written in Python. `airfoil-analysis` is our port of version 0.4.3 to Rust. It has its own crate because the network adds 5 MB, and the core does not depend on it. Every app that contains it must show the license notice in `src/shared/airfoil-analysis/LICENSE-NeuralFoil.txt`. XFOIL is not integrated because it is GPL.

The port uses the largest network (`xlarge`), the same as the JX polars. It leaves out what Liftoff does not need: Mach numbers above 0 and the boundary layer outputs. Flaps are not covered.

NeuralFoil also says how sure it is, from 0 to 1. A polar stores the median of its points as `confidence`. Below 0.8 the app marks the polar as uncertain. This limit is proposed. The JX airfoils are at 0.96 or more at all Reynolds numbers. Of 742 old airfoils, 4 % are below 0.8 at Re 100,000. A polar is the longest range of angles where lift rises and the confidence is at least 0.5. It does not always contain zero lift, because the network is not sure there if the camber is large. A Reynolds number with fewer than 5 useful points gets no polar.

The app shows the credits from `NOTICE`, the license of NeuralFoil and the licenses of all Rust crates in the about window. A change of `NOTICE` needs the same change in `about` of `src/desktop/ui/texts.ts`. The iOS app shows the same page from `aboutview.ts`, with its own list of crates. The list of the Android app also has the libraries from Gradle. After a change of the crates or libraries, `tools/licenses/build_third_party.py` writes the lists again. A test fails if a version no longer fits.

Checked on 26 December 2026:

| Compared with | Extent | Largest or typical difference |
|---|---|---|
| NeuralFoil 0.4.3 in Python | 2239 airfoils, Re 20,000 to 2,000,000, -12 to 18 degrees, 3 flow conditions | Lift at most 0.00003, drag at most 0.01 % |
| Polars of the old Liftoff, typical glider airfoils (AG, HQ, HQ/W, MH, SD and others) | 87 airfoils, cl 0.1 to 0.8 | Median drag difference 1.7 % at Re 60,000, 0.7 to 1.1 % from 100,000 to 500,000 |
| Polars of the old Liftoff, all usable ones | 1915 airfoils, same range | Median 1.1 to 2.4 %. One airfoil in ten is off by more than 5 to 10 % |

The old polars most likely come from XFOIL. So this shows that we match XFOIL, not that we match reality.

Tests repeat a small part of the first check, and compare with the stored JX polars. The other checks are not automated.

Still open: compare with wind tunnel data at low Reynolds numbers. The app warns when the confidence is low.

## Security and dependencies

- What needs frequent security fixes should come from the operating system, such as the web view.
- The core uses only the Rust standard library. Adapters may use a few checked packages.
- The UI loads only its own content. Links open in the normal browser.
- Files from others are the main attack surface. Validate them. The parsers are not fuzzed yet.
- The network is used only to look for updates, and this can be turned off. If the app loads new airfoil data one day, the same applies.

Only the general goal of few dependencies and few security releases is decided. The points above are proposed.

## Code

- Names follow [ubiquitous_language.md](ubiquitous_language.md). Units are types in the core.
- Every formula names its source.
- Comment rules are in [AGENTS.md](../AGENTS.md).

## Testing

Decided: the maintainer tests by hand on macOS only. Checks on Windows, Linux and Android need another way, such as automated tests or testers. Each release build tests the Windows setup by itself, see [infrastructure.md](infrastructure.md#steps-of-a-release).

Proposed:

- **Reference tests** compare with the old Liftoff, see [calculation.md](calculation.md).
- **Literature tests** check formulas against published examples.
- **Property tests** check basic rules: twice the size gives four times the area, and a break on a straight line changes nothing.
- **End-to-end tests** run the same scenarios on every UI. They do not exist yet.
- A bug gets a test before it gets a fix.
- Test behavior through the public interface. Coverage is not a goal.
