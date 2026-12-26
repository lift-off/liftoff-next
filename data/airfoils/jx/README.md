# JX airfoils

62 airfoils by Jochen Guenzel, from [jxjo/Airfoils](https://github.com/jxjo/Airfoils) (commit `24c1e3f`, 22 December 2026).

| Family | Airfoils | Use |
|---|---|---|
| JX-GS3 | 10 | High speed F3F slope gliders |
| JX-GT3 | 13 | All-round F3F/F3B, slope gliders |
| JX-GP4 | 3 | F3F/F3B, medium to light conditions |
| JX-MT | 11 | Small, fast 60-inch slope gliders |
| JX-MTW | 4 | Same as JX-MT, for wooden construction |
| JX-ST | 16 | Large gliders with high wing loading |
| JX-RS | 3 | Flying planks |
| JX-Fe | 2 | Tailplane and fin |

The count includes the blended airfoils between the main ones.

## License

The files in this folder are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), not under the license of the rest of this repository.

Changes to the original: converted from `.dat` to the Liftoff format, polars added. The coordinates are unchanged.

## Polars

Computed with NeuralFoil 0.4.3 (`xlarge`), Ncrit 9, 24 Reynolds numbers from 30,000 to 1,500,000. No flaps.

- A polar ends where lift stops rising or where NeuralFoil's confidence drops below 0.5. The last point is therefore not always the maximum lift.
- Compared with the old Liftoff polars (9 airfoils, Re 100,000 to 500,000, cl 0.1 to 0.8), the median drag difference per polar is 0.2 to 1.7 %.
- Compared with the XFOIL chart of JX-ST (Re 200,000 to 800,000), drag differs by less than 3 %, read off the chart by eye.
- Above Re 800,000 there was nothing to compare with.

## Rebuild

See `tools/airfoils/build_jx_library.py`.
