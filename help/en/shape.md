# Shape

In the drawing you give the wing its shape. It shows the right half from above, the left half is the same.

## Work in the drawing

- **Drag a point at the leading edge:** moves the section outward, inward, forward or back.
- **Drag a point at the trailing edge:** changes the chord.
- **Drag a panel:** moves a whole piece of the wing. For the tail, this changes the distance to the wing.
- **Plus button or double-click:** inserts a panel break.
- **Shift while dragging:** keeps the direction.
- **Arrow keys:** move the selected section by 1 mm, with Shift by 10 mm.

You can also type all dimensions on the right.

<a id="view"></a>
## Zoom and 3D

- The mouse wheel or two fingers on the trackpad enlarge the place under the pointer.
- When the drawing is enlarged, drag an empty place to move it.
- "3D" shows the whole model. Drag to turn it, hold Shift to move it. A double-click resets the view.

Fuselage, vertical tail and dihedral of the wing are assumed in the drawing. The calculation does not use them. A [V-tail](shape.md#v-tail) stands at the angle you enter and replaces the vertical tail.

<a id="sections"></a>
## Sections

A section is a place on the wing with chord, sweep and airfoil. The innermost is the root, the outermost is the tip. Between them are panel breaks.

Between two sections, the leading and the trailing edge are straight.

<a id="position"></a>
## Position

The position is measured from the center of the fuselage to the section. The position of the tip is half the wingspan.

<a id="chord"></a>
## Chord

The chord reaches from the leading edge to the trailing edge, in the direction of flight.

<a id="sweep"></a>
## Sweep offset

The sweep offset says how far the leading edge of this section lies behind the leading edge of the root. It is a distance in millimeters, not an angle. Forward is negative.

Sweeping the wing back also moves neutral point and center of gravity back.

<a id="thickness"></a>
## Thickness

This is the thickness of the built wing in percent of the chord. It decides how high the [spar](spar.md) can be. Between two sections with a value, it changes evenly.

A thicker wing gives a higher spar, which needs less material.

<a id="tail"></a>
## Horizontal tail

The distance reaches from the leading edge of the wing root to the leading edge of the tail root.

A larger tail or a larger distance moves the [neutral point](center-of-gravity.md#neutral-point) back. Until you change it, it is a [suggestion](quick-design.md#suggestion): rectangular and in the calculated size.

<a id="v-tail"></a>
## V-tail

Choose "V-tail" if two slanted halves replace the horizontal and the vertical tail. It needs two things:

- **Opening angle:** the angle between the two halves, seen from behind. Liftoff starts with 105°.
- **Size of the halves:** Measure position and chord along the slanted half, just as you build it. Liftoff needs the real size, not the size seen from above.

One part of the area works as a horizontal tail, the rest as a vertical tail. At 105° these are a little less than two thirds and a little more than one third. Liftoff shows both parts, and beside them the recommended vertical tail. If the part for the vertical tail is smaller than recommended, a smaller angle or more area helps.

When you switch, a tail of your own keeps its size. To let Liftoff find the size again, choose "Suggest the tail again" in the quick design.

> The calculation of V-tails is not yet confirmed with real models. Below 100°, measurements in the wind tunnel no longer support it either. Be extra careful on the first flight.

Only a Liftoff that knows V-tails can open a model with a V-tail. Older versions refuse the file instead of calculating wrong values.

<a id="area"></a>
## Wing area

This is the area of both wing halves seen from above, without the tail.

<a id="aspect-ratio"></a>
## Aspect ratio

The square of the wingspan, divided by the wing area. A wing with 3 m wingspan and 60 dm² area has an aspect ratio of 15.

A high aspect ratio lowers the drag caused by lift. In return, the chords get smaller, the [Reynolds numbers](airfoils.md#reynolds) drop and the spar gets lower.
