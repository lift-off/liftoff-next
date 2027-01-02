# Airfoils by Mark Drela

10 airfoils by Mark Drela that the old Liftoff did not have, from the [Drela Airfoil Shop](https://charlesriverrc.org/articles/on-line-plans/mark-drela-designs/drela-airfoil-shop/) of the Charles River Radio Controllers, downloaded on 2 January 2027.

| Airfoils | Use |
|---|---|
| AG 34 to AG 38 | Built-up wings of light gliders, for example RES and F3L |
| AG44ct, AG45ct | Composite 2 m gliders with ailerons. The outline has the flap at -2 degrees, as in the source |
| HT 13, HT 14, HT21 | Tails |

His other AG and HT airfoils are in [`old-liftoff`](../old-liftoff/README.md). AG 31 to AG 33 are missing, because the files of the source are only placeholders.

## Rights

Mark Drela confirmed to Marc Dürst by email on 2 January 2027 that these airfoils are public and may be used freely. He named no license.

Changes to the original: converted from `.dat` to the Liftoff format, polars added. The coordinates are unchanged.

## Polars

Computed like those of the [JX airfoils](../jx/README.md#polars), with the same Reynolds numbers.

- NeuralFoil's median confidence is at least 0.95 for every polar.
- Compared with Mark Drela's XFOIL chart of AG 35 at cl 1.0 (Re 100,000 and 200,000), drag differs by less than 3 %, read off the chart by eye.

## Rebuild

See `tools/airfoils/build_drela_library.py`.
