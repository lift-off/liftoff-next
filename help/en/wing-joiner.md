# Joiner

The joiner is the rod that connects the parts of the wing. Liftoff calculates how thick it has to be at the chosen place.

> No experienced model builder has checked this calculation yet. Do not build by these values alone, compare them with a proven model of similar size. A break in flight can endanger people.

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

"Too big" means there is no room for the rod. A stronger material, a wider spar, a thicker airfoil or a split further out helps.

<a id="materials"></a>
## Material

The calculation uses an allowed stress of 800 N/mm² for carbon, 750 N/mm² for glass and 1200 N/mm² for steel. This is only true for high-quality rods. Simple steel from the hardware store withstands much less.

> The sleeve must fit tightly and pass its force to the spar. Liftoff does not calculate how long rod and sleeve have to be.
