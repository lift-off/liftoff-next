# Joiner

The joiner is the rod that connects the parts of the wing. Liftoff calculates how thick it has to be at the chosen place.

> The calculation follows the proven formulas of Liftoff Classic. It does not include a safety margin. Liftoff calculates, but how strong the model turns out depends very much on how precisely you build and which material you use. So plan a margin of your own.

## What to do

1. Set the load. It is the same as for the [spar](spar.md#load).
2. Choose a round or a rectangular rod.
3. Set the position of the joiner to the place where you split the wing.
4. Compare the materials.

The closer the joiner is to the middle, the larger is the load and the thicker the rod has to be.

<a id="fits"></a>
## Does the rod fit?

The rod lies between the spar caps. Liftoff leaves 3 mm in height and in width for the sleeve.

- **Round:** you see the diameter you need.
- **Rectangular:** the rod uses the whole height, you see the width you need.

If it says "too big" next to the rod, there is no room for it. A stronger material, a wider spar, a thicker airfoil or a split further out helps.

<a id="materials"></a>
## Material

The calculation uses an allowed stress of 800 N/mm² for carbon, 750 N/mm² for glass and 1200 N/mm² for steel. This is only true for high-quality rods. Simple steel from the hardware store withstands much less.

> The sleeve must fit tightly and pass its force to the spar. Liftoff does not calculate how long rod and sleeve have to be.
