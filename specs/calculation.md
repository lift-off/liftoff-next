# Calculation

> **Kurzfassung (Deutsch):** Standard ist der neue Rechenmodus. Wer will, stellt auf «Klassisch Liftoff, inkl. Fehler» um. Unter 0.2 mm Abweichung im Endresultat gilt als gleich, das ist genauer, als man bauen kann. Das alte Programm rechnet an mehreren Stellen falsch. Das betrifft vor allem Widerstand und Gleitzahl, kaum die Baumasse.

Status: 26 December 2026.

## Decided

- There are two calculation modes. **Modern** is the default. **Classic** gives the results of the old Liftoff, including its errors. The user can change the mode in the settings.
- A deviation below 0.2 mm in the final result counts as equal.
- Modern results may differ more where the old ones were wrong.

## Proposed

- The mode can also be set per model.
- Drag, glide ratio and sink rate count as equal up to 1.5 %.
- Every larger difference needs an explanation in the test.
- The core uses `f64`. It does not copy the old rounding.
- The app rounds to values one can build, such as whole or half millimeters for the center of gravity.

## Why `f64` is enough

The old code stores most values as Delphi `currency` with four decimals and rounds at each assignment. We compared this with `f64` on 27 model variants:

| Value | Difference |
|---|---|
| Center of gravity from the design calculation | at most 0.013 mm |
| 2068 values in mm | 99 % within 0.2 mm, largest 0.43 mm |
| Glide ratio | median 0.12 %, at most 1.3 % |

The old code was compiled with Free Pascal for this, with a copy of the Delphi rounding. The copy was not checked against the original program. Printouts from about 2005 match in 79 of 80 values that do not depend on polars.

## Known errors in the old version

Line numbers refer to `src` in [lift-off/liftoff](https://github.com/lift-off/liftoff). The effect was measured on 27 variants with 187 performance rows. There are probably more errors.

| Error | Where | Effect | Certainty |
|---|---|---|---|
| The last point of the upper side is loaded twice | `profile.pas:835` | Center of gravity at most 0.13 mm, center of gravity per lift coefficient at most 0.73 mm | Proven |
| `Fl` instead of `F1` | `varianten.pas:984` | Drag. Glide ratio mostly below 2.5 %, at most 11 % | Very likely |
| `CalcCWI` instead of `CalcCWP` in the inner panel | `varianten.pas:974` | Glide ratio, sometimes 20 % and more | Likely |
| Polars end too early and the last value is used on | Airfoil data | Glide ratio jumps up at high lift | Proven |
| Drag of 0.1 and more is cut off | Polars | No sample model affected | Proven |
| Spar width uses variables without a start value | `varianten.pas:1541` | Result can depend on memory content | Proven |
| Calculating changes the input: root chord +0.1 mm, polar +0.001 | Several places | The order of clicks can change the result | Proven |
| Inch times 6.452 instead of 25.4 | `WingDesignerInterface.pas:96` | Imported dimensions about four times too small | Proven |

Classic mode cannot copy the errors that depend on memory content or on the order of clicks.

## How we check the modern mode

The old result is a comparison, not the truth. The modern mode is also checked against:

- worked examples from the literature
- a second program such as XFLR5
- basic rules, see [architecture.md](architecture.md#testing)

Formulas are derived new from the literature, not copied from the old code. This also applies to the spar calculation, which started from an outside contribution.

## Open

Questions for an experienced model builder:

- Does the static margin refer to the area-bisecting chord (old Liftoff) or to the mean aerodynamic chord (common today)? For the Quasar E the difference is about 1.8 mm. Proposed: mean aerodynamic chord in modern mode, area-bisecting chord in classic mode.
- Do we still need three levels for the center of gravity (safe, glide, speed)?

Other:

- Compare with the original program. The installer of version 1.7.0 is still needed for that.
