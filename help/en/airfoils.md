# Airfoils

The airfoil is the cross-section of the wing. It helps to decide how much drag the wing has at which speed.

<a id="choose"></a>
## Choose an airfoil

Click the name of the airfoil on the right. The search ignores spaces and dashes: "hq w 2.5 12" finds HQ-W-2.5-12.

Root and tip need an airfoil of their own. At a panel break you can choose "Blended", then Liftoff mixes the two neighbors.

With the airfoil, Liftoff also takes its [thickness](shape.md#thickness). If you build thicker or thinner, enter the value yourself afterwards.

<a id="library"></a>
## Browse without a model

"Airfoils" is always at the bottom left, also when no model is open. Then you search, look at and edit airfoils without opening a model. To use an airfoil, open a model first. The speeds next to the Reynolds numbers are for a chord of 200 mm then.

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

"Files…" and "Folder…" import airfoils in the formats .dat, .airfoil and .koo. Liftoff never replaces an airfoil that is already there.

A .dat file starts with the name. The points of the outline follow as x and y. The old format .koo has only the outline. If a .pef or .plr file with the same name lies next to it, Liftoff also reads the polars from there.

<a id="more"></a>
## Find more airfoils

Liftoff is not allowed to include every airfoil. "Find more airfoils…" at the bottom left leads you to the pages where you download them yourself.

| Airfoils | Author | Used for |
|---|---|---|
| AG 34 to AG 38 | Mark Drela | Light gliders with wooden wings, for example RES and F3L |
| HQ/DS, HQ/ACRO, HQ/Winglet | Helmut Quabeck | Fast and large gliders, aerobatics, low Reynolds numbers |
| UIUC airfoil database | Michael Selig | More than 1700 airfoils of all kinds |

1. Download the airfoils. For the HQ airfoils, the link "Koordinaten" is on the right, under "Update 2023". Unpack a ZIP archive first: on Windows with a right-click and "Extract All…", on a Mac with a double-click.
2. Click "Files…" under "Airfoils". Take the .dat files, even if the same airfoil comes in other formats too.
3. Liftoff computes the polars itself. Then you find the airfoil in the search.

Does the browser only show numbers instead of downloading the file? Then go back, right-click the link and save the linked file. You can also import a file that ends in .dat.txt.

<a id="edit"></a>
## Draw and edit airfoils

"New…" begins with a usual airfoil that you reshape. Every airfoil has the buttons "Edit…", "Copy…" and "Export…".

- **Coordinates:** drag the points in the drawing or type the values in the table, in percent of the chord. The order matters: from the trailing edge over the upper side to the nose and back below.
- **Polars:** choose a Reynolds number on the left and change lift and drag next to it. For a new polar, type a Reynolds number and choose "New".
- **Airfoil analysis:** "Compute the polars" replaces all polars with computed ones. You need this when you change the outline.
- **From file:** reads only the coordinates or only the polars of a file.

If you change a shipped airfoil, Liftoff keeps your version next to it. If you delete yours, the original counts again. A model contains its airfoils itself: your change affects the open model, other saved models keep their version.

<a id="outline"></a>
## Check outline

Liftoff shows this note if the points of an airfoil look damaged, for example with a jump in the line. Compare the drawing with another source before you build by it.

<a id="missing"></a>
## Missing airfoils

Old models only hold the name of the airfoil. If Liftoff cannot find it, you can choose the folder "airfoils" of the old Liftoff or replace the airfoil with another one.

Until then, the values that need the airfoil are missing.
