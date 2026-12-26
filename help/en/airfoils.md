# Airfoils

The airfoil is the cross-section of the wing. It helps to decide how much drag the wing has at which speed.

<a id="choose"></a>
## Choose an airfoil

Click the name of the airfoil on the right. The search ignores spaces and dashes: "hq w 2.5 12" finds HQ-W-2.5-12.

Root and tip need an airfoil of their own. At a panel break you can choose "Blended", then Liftoff mixes the two neighbors.

<a id="reynolds"></a>
## Reynolds number

The Reynolds number is speed times chord times 70, with the speed in m/s and the chord in mm. A wing with a chord of 200 mm has a Reynolds number of 140,000 at 10 m/s.

Small and slow wings have small Reynolds numbers, and many airfoils have clearly more drag there. The Reynolds number is smallest at the narrow tip.

You do not have to set it. For each place on the wing, Liftoff takes the polar that fits.

<a id="polars"></a>
## Polars

A polar shows how much drag the airfoil has at which lift. Every Reynolds number has its own curve. Left means little drag, up means much lift.

Without polars, glide ratio and sink rate are missing. Center of gravity and spar still work.

<a id="wind-tunnel"></a>
## Airfoil analysis

For your own airfoils, Liftoff computes the polars itself with the program NeuralFoil. This is a calculation, not a measurement. It assumes a cleanly built airfoil without flaps and turbulator.

If a polar says "uncertain", the calculation is not reliable for this airfoil at this Reynolds number. Do not build by these values alone.

<a id="import"></a>
## Your own airfoils

"Files…" and "Folder…" import airfoils in the formats .dat and .airfoil. Liftoff never replaces an airfoil that is already there.

A .dat file starts with the name. The points of the outline follow as x and y.

<a id="outline"></a>
## Check outline

Liftoff shows this note if the points of an airfoil look damaged, for example with a jump in the line. Compare the drawing with another source before you build by it.

<a id="missing"></a>
## Missing airfoils

Old models only hold the name of the airfoil. If Liftoff cannot find it, you can choose the folder "airfoils" of the old Liftoff or replace the airfoil with another one.

Until then, the values that need the airfoil are missing.
