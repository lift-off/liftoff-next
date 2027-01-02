# Calculation

> **Kurzfassung (Deutsch):** Standard ist der neue Rechenmodus. Wer will, stellt auf «Klassisch Liftoff, inkl. Fehler» um. Unter 0.2 mm Abweichung im Endresultat gilt als gleich, das ist genauer, als man bauen kann. Das alte Programm rechnet an mehreren Stellen falsch. Das betrifft vor allem Widerstand und Gleitzahl, kaum die Baumasse.

Status: 2 January 2027. Both modes are in the beta. No experienced model builder has checked all results yet.

## Decided

- There are two calculation modes. **Modern** is the default. **Classic** gives the results of the old Liftoff, including its errors. The user can change the mode in the settings. A model can have its own mode, see [architecture.md](architecture.md#settings-and-small-windows).
- A deviation below 0.2 mm in the final result counts as equal.
- Modern results may differ more where the old ones were wrong.
- There are two steps, in both modes:
  - The **design calculation** is a first estimate. It always assumes a straight, unswept quarter-chord line, so that the user gets a rough result without entering the whole wing geometry.
  - The calculation of **neutral point and centers of pressure** uses the complete geometry with the sweep offsets.

## Proposed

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
| The airfoil curve starts at the second point. Behind it, the height of the second point is used | `profile.pas`, `CalcAlpha0Cm0` | Zero-lift moment too large if the second point is before 98.3 % of the chord, as in the HQ airfoils. Center of gravity up to 4.4 mm (ASK 13) | Proven |
| The line between leading and trailing edge is taken as horizontal. Many airfoils are stored at an angle | `profile.pas`, `CalcAlpha0Cm0` | Zero-lift moment and angle wrong for 325 of 2142 airfoils, whose ends differ by more than 0.3 % of the chord, for example BA 18 (-1.14 instead of -0.10) | Proven |
| Positions of the panel breaks are added up, although each is measured from the center line | `varianten.pas`, `GetInterpolierteDatenAt` | Airfoil thickness for the spar wrong from the second break on, in Nimbus4_neu 15.7 mm instead of 8.2 mm. The spar can come out too weak | Proven |
| Profile drag is the mean over the span, not over the area | `varianten.pas`, `CalcS1` | Drag of tapered wings | Proven |
| Equal drag values raise the polar by 0.001 for all following lift coefficients | `profile.pas`, `GetCWcalcByCA` | Glide ratio | Proven |
| Spar width uses variables without a start value | `varianten.pas:1541` | Result can depend on memory content | Proven |
| Calculating changes the input: root chord +0.1 mm, polar +0.001 | Several places | The order of clicks can change the result | Proven |
| Inch times 6.452 instead of 25.4 | `WingDesignerInterface.pas:96` | Imported dimensions about four times too small | Proven |
| A trailing edge sweep in mm is ignored | `WingDesignerInterface.pas`, `PE` | Imported sweep wrong | Proven |

Classic mode cannot copy the errors that depend on memory content or on the order of clicks.

## What is implemented

The calculation is in `core`. Classic mode was compared with the old code in `src/shared/adapters/tests/old_liftoff.rs`:

- All dimensions are within 0.2 mm. Exceptions are the mean aerodynamic chord, the neutral point and the center of gravity per lift coefficient. They differ by up to 0.45 mm, because the old code rounds the slopes of the panels to four decimals.
- Drag, glide ratio and sink rate are within 1.5 %. The airfoils come from `data/airfoils/old-liftoff`.

Classic mode repeats the errors above, except those that depend on memory content or on the order of clicks.

Proposed, and implemented this way in modern mode:

- It uses all sections of the wing. The old design calculation knows only one panel break.
- The zero-lift angle and moment are measured from the chord line, so a tilted outline gives the same values. Checked against NeuralFoil on the tilted airfoils of the old library and of UIUC where its confidence is above 0.9: the median difference of the zero-lift moment falls from 0.047 to 0.005.
- Profile drag is integrated over the area of the wing.
- Where the polars end, the nearest value is used and the point is marked as outside the polars. Classic mode ends the table if a polar is missing.
- The spar table ends at the wing tip. The old one goes on for up to 100 mm.

Missing inputs are suggested, in both modes:

- **Wing loading:** from the mass without the wing plus the usual mass of a wing, `0.43 * (b^0.25 + AR^0.333)` kg/m² with the wingspan `b` in m and the aspect ratio `AR`. This rule comes from `calcflaechenbelastung.pas` of the old Liftoff, which names no source.
- **Static margin:** the recommended one after Perseke.
- **Horizontal tail:** rectangular, in the size and at the distance from the design calculation.

The static margin refers to the area-bisecting chord in both modes until the question below is decided.

## V-tail

Decided: Liftoff calculates V-tails, on every platform. The user enters the real size along the slanted halves and the opening angle. The rest is proposed until the questions 25 to 30 in [docs/help-review.md](../docs/help-review.md#fragen-25-bis-30-v-leitwerk) are answered. The app says so beside every V-tail. The code is in `src/core/src/v_tail.rs`.

- The source is Purser and Campbell, *Experimental verification of a simplified vee-tail theory*, [NACA Report 823](https://ntrs.nasa.gov/citations/19930091901), 1945. With the real area `S`, the dihedral `Γ = (180° − opening angle) / 2` and the aspect ratio of the real tail, `S cos²Γ` works as horizontal tail (equation 13) and `S sin²Γ` as vertical tail (equation 14).
- The wind tunnel tests cover a dihedral of up to about 40°. Below an opening angle of 100° the app says that they no longer support the calculation.
- Neutral point, tail volume and suggested size use the horizontal part. The Thies yaw factor uses the vertical part. The recommended vertical tail does not change, so the user can compare.
- Drag and Reynolds number use the real area and the real chord. The FAI wing loading uses the area seen from above, `S cosΓ`.
- The decalage is measured in the plane of symmetry, parallel to the fuselage, as model builders do it ([E. Müller](https://www.ecalc.ch/toolbox/ewd-v-leitwerk.pdf)). At a right angle to the slanted half it is smaller by `cosΓ`. So the formulas of the decalage stay the same.
- In the test flight each half meets the air at the smaller angle, so the tail stalls later, by `1 / cosΓ`.
- An opening angle of 180° gives exactly the horizontal tail. Models with a horizontal tail do not change in either mode.
- Compared with a second program, the spreadsheet *Sailplane Calc V-Tail* (metric, May 2016, by Curtis Suter), for two models and opening angles from 90° to 110°: the horizontal and vertical parts are the same. The neutral point differs by the assumed efficiency of the tail. With the 0.6 preset there, it lies 5 to 9 % of the mean aerodynamic chord ahead of ours. With 0.9, the value in our formula after Althaus, the difference is below 1 %. The center of gravity "safe" lies ahead of both neutral points. Only results were compared, nothing was taken over.
- A first flown model with a V-tail was compared on 2 January 2027. Its center of gravity lies 22 mm ahead of our neutral point. This does not contradict the calculation, but does not confirm it either. The data is in [docs/help-review.md](../docs/help-review.md#erstes-geflogenes-modell).

## Test flight

Decided: the test flight shows the motion in the vertical plane, without steering. It is an approximation, and the app says so next to the verdict. The rest is proposed. The code is in `src/core/src/test_flight.rs`.

- The equations of motion are the usual ones for a rigid model, see Etkin and Reid, *Dynamics of Flight*, chapter 4. They are solved in steps of 0.01 s.
- Lift, drag and moment of the wing are the mean over strips of the wing with their real airfoils. The app computes a table for each airfoil with the port of NeuralFoil. Beyond the stall, the airfoil turns into a flat plate after Viterna and Corrigan.
- Induced drag, fuselage and tail use the same formulas as the performance table, and the neutral point is the foremost of the three methods. So a steady glide agrees with the other views. For the Quasar E the glide ratio is 26.1 instead of 26.3.
- The fitting decalage is the one with which the steady glide has the design CL. It counts the load of the tail. The decalage in the performance table does not, see the question below.
- "Glide" starts at the speed and the angle of the design CL. "Nose down" starts 20° downwards.
- Assumed are the radius of gyration (0.35 of the tail arm), the stall of the tail and a minimum drag of the fuselage. The moment of the fuselage is missing, so the real model is a bit less stable.
- A crash is a ground contact steeper than 20° or with a sink rate above 3 m/s.
- The static margin here refers to the mean aerodynamic chord.

The tests compare the period of the phugoid with Lanchester's formula, the steady glide with the performance table, and check basic rules.

## How we check the modern mode

The old result is a comparison, not the truth. The modern mode is also checked against basic rules and textbook values, see [architecture.md](architecture.md#testing). Still missing are more worked examples from the literature and a comparison with a second program such as XFLR5.

Formulas are derived new from the literature, not copied from the old code. This also applies to the spar calculation, which started from an outside contribution.

## Open

Questions for an experienced model builder:

- Does the static margin refer to the area-bisecting chord (old Liftoff) or to the mean aerodynamic chord (common today)? For the Quasar E the difference is about 1.8 mm. Proposed: mean aerodynamic chord in modern mode, area-bisecting chord in classic mode.
- Does the usual mass of a wing still fit today's building methods? For 2.5 m and an aspect ratio of 15 it gives about 16 g/dm².
- Is a new model with 2.5 m, 900 g without the wing and the JX-GT3-100 a good start?
- Do we still need three levels for the center of gravity (safe, glide, speed)?
- Which decalage is right? The performance table and the table for the center of gravity assume a tail without load, so a center of gravity at the center of pressure. The levels lie ahead of it, and the test flight needs more decalage: 3.4° instead of 2.5° for the Quasar E at CL 0.5 and "safe". Until somebody checks it, both stay as they are. How to check it is in [docs/help-review.md](../docs/help-review.md#frage-20-welche-ewd-stimmt), question 20.

Other:

- Compare with the original program, version 1.7.0. So far only its source code was used, and a few printouts.
