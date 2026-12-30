# How Liftoff calculates

Liftoff uses proven formulas from the literature on model gliders. This page shows what the calculation can do, what it assumes and where the formulas come from.

Liftoff does the calculation, but you build the result. How close your model gets to the values depends very much on how precisely you build.

<a id="steps"></a>
## Two calculations

- **Design:** a quick first estimate. It assumes that the line at a quarter of the chord is straight. It gives weight, suggested tail and performance.
- **Neutral point and centers of pressure:** uses the complete drawn shape with its sweep. Center of gravity and neutral point in the drawing come from here.

<a id="limits"></a>
## Limits

- Liftoff is made for models with a wing and a horizontal tail or a [V-tail](shape.md#v-tail). It does not calculate flying wings and canards.
- The aspect ratio of the wing must be above about 3.
- Flaps, washout and dihedral of the wing are not part of the calculation.
- The fuselage only counts as a fixed share of the drag. Its effect on stability is missing.
- All values are for calm air near the ground.

<a id="differences"></a>
## Differences from the old Liftoff

The old program had some errors, which are fixed. So values can differ:

- Glide ratio and sink rate mostly differ by a few percent, for some models by 20 % and more.
- The center of gravity mostly differs by less than 1 mm, with some airfoils by a few millimeters.
- For wings with several panel breaks, the old spar could be too weak in places, because the thickness was read wrongly.

<a id="mode"></a>
## Calculate the new or the classic way

There are two calculation modes. "New" calculates with the errors fixed. "Classic" calculates like the old version, including its errors. This lets you compare with earlier results or keep the values you have experience with. For new models, "New" is the better choice. This matters most for the spar, because with "Classic" it can be too weak if there are several panel breaks.

- **For one model:** Click "Calculation mode" at the bottom left and choose it under "Model and variants". The choice applies to all variants and is saved with the model.
- **For all other models:** Choose it in the settings under "Calculation".

The mode is always shown at the bottom left of the window and on every report. When you bring over models from the old Liftoff, it asks how to calculate them.

<a id="sources"></a>
## Sources

| Calculation | Source |
|---|---|
| Center of gravity, tail size, decalage, induced drag | Perseke, volume 3 |
| Neutral point | Althaus, Perseke, Schenk (FMT-Kolleg 7/1990) |
| Center of pressure | Dubs |
| Drag of fuselage and tail | Torunski, FMT 7/1985 |
| V-tail | Purser and Campbell, NACA Report 823, 1945 |
| Volume coefficient and yaw stability | Thies, volume 1 |
| Performance index | FMT-Kolleg 5 |
| Zero lift and zero-lift moment of the airfoils | Glauert, with numbers from Lichte and Wiechers |
| Polars of the airfoil analysis | NeuralFoil by Peter Sharpe |

The formulas of Perseke, Thies, Althaus and Dubs come from the old Liftoff, which cites these books.
