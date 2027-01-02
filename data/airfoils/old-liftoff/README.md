# Airfoils of the old Liftoff

All 2242 airfoils of the [old Liftoff](https://github.com/lift-off/liftoff) (`src/airfoils`), converted to the Liftoff format.

## Rights

**These files are not under the Apache License of this repository, and we do not claim any other license.** The rights belong to the authors of the airfoils. They are unclear for most of them.

- Marc Dürst decided on 26 December 2026 to ship them, because the old Liftoff has shipped them for many years without a complaint.
- According to Marc Dürst, one part of the data comes from the older programs AEROCALC and AERODESIGN. Another part was recalculated for Liftoff with the program Profili. Which airfoil belongs to which part is not recorded.
- Some descriptions contain a copyright notice, such as those of Hartmut Siegmann and some of Norbert Habbe. They are kept.
- What we know about HQ, MH and AG is in [modern_airfoils.md](../../../specs/modern_airfoils.md).

## Families

Each family has its own folder. The names of the files decide the family, so a few can be wrong.

| Folder | Airfoils | Origin, as far as the name tells |
|---|---|---|
| AG-HT-DAE | 40 | Mark Drela. More of his airfoils are in [`drela`](../drela/README.md) |
| MH | 50 | Martin Hepperle |
| HQ | 84 | Helmut Quabeck |
| HN | 101 | Norbert Habbe |
| RG | 16 | Rolf Girsberger |
| S-SD-SG-SA | 109 | Michael Selig and others |
| Eppler | 218 | Richard Eppler |
| Wortmann-FX | 81 | Franz Xaver Wortmann |
| Althaus | 10 | Dieter Althaus |
| Ritz | 33 | F. Ritz |
| Marzocchi-MM | 30 | Mario Marzocchi |
| Siegmann-HS | 6 | Hartmut Siegmann |
| Benedek | 72 | György Benedek |
| NACA-NASA | 289 | NACA and NASA |
| Goettingen | 416 | Aerodynamische Versuchsanstalt Göttingen |
| Other | 687 | Many authors, or unknown |

To remove a family on request, delete its folder, its line in this table and its line in `tools/airfoils/build_old_library.py`, and adapt the number in `src/shared/adapters/tests/airfoil_library.rs`. Models keep working, because they contain their airfoils.

## Changes to the original

- The points are in one order: trailing edge, upper side, leading edge, lower side, trailing edge.
- Coordinates are fractions of the chord instead of percent.
- Spaces at the end of a name are gone.

Nothing else was changed or corrected. Five airfoils have no polars: HQ-W-3.5-8, -9, -10, -12 and -14.

## Check the outline

38 airfoils look damaged. They have `"outlineUnclear": true`, and the app has to show a warning. Rs001t and Rs004at cannot be used for a calculation at all.

AG 11, AG 18, AG 25, AG12 New SuperGee DLG by Mark Drela, AG46ct  -02f rot. New SuperGee DLG by Mark Drela, E393, EPPLER E850, HQ-W-0-10, HQ-W-1.5-12, HQ-W-2.5-9, NACA 0007, NACA 6413, NACA-K6S, BP4D, Boeing Commercial Airplane Company airfoil J, DU868418, HD48, HD54, JGM4-126, JPM3-07, MT172, Rs001t, Rs004at, SIKORSKY SC1094R8, cap 21, rs001t10, S1221-4, S1221, S2091, S3002, S4061, S4062, S4080, S4081, S4082, S4180, S4233, SD7032

## Rebuild

See `tools/airfoils/build_old_library.py`.
