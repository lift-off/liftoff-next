# Spar

The spar carries the bending of the wing. Every 100 mm, Liftoff calculates how many rovings or how much pine you need.

> The calculation follows the proven formulas of Liftoff Classic. It does not include a safety margin. Liftoff calculates, but how strong the model turns out depends very much on how precisely you build and which material you use. So plan a margin of your own.

<a id="load"></a>
## Load

Two values decide the largest load:

- **Max. CL:** the largest lift coefficient you want to count on.
- **Max. speed:** up to this speed, the spar withstands this lift.

Twice the speed means four times the load. The presets from thermal glider to extreme load are values from experience, taken from the old Liftoff. If in doubt, take the higher one.

The maximum speed is not the highest speed allowed in straight flight. It is the speed up to which you may pull fully.

<a id="caps"></a>
## Caps and rovings

The upper and the lower cap take compression and tension. Both get the same amount of material.

- **Carbon:** Liftoff shows the number of rovings per cap. It counts on rovings with 24,000 filaments and a cross-section of 1.4 mm². With 12,000 filaments you need twice the number.
- **Pine:** Liftoff shows the thickness of the strips in millimeters.

Bending is largest in the middle, so most of the material lies there.

<a id="moment"></a>
### Bending moment

This is how strongly the air wants to bend the wing up at this place. It is largest at the root and zero at the tip.

<a id="width"></a>
## Spar width

You enter the spar width at root and tip, and at the panel breaks if you need it. In between, it changes evenly. A wide spar gets by with thinner caps.

Think of the [joiner](wing-joiner.md): the rod with its sleeve must fit into the spar.

<a id="web"></a>
## Web and core

The web connects the two caps and takes the shear force. "Web wall" is the thickness of each of the two web walls, at the front and the back of the spar.

In the carbon spar, a core of rigid foam fills the space between them. "Core carries" shows how much shear force it withstands alone.

<a id="too-weak"></a>
## "The wing is too thin for this load"

Then the wing is not high enough at this place. A wider spar, a thicker airfoil, a larger chord or a smaller load helps.

<a id="assumptions"></a>
## What the calculation assumes

- The lift is spread evenly over the wingspan.
- The skin takes 1.6 mm of the height, top and bottom together.
- Allowed stress in the cap: 800 N/mm² for carbon, 70 N/mm² for pine.
- Hard landings, flutter and torsion are not calculated.
