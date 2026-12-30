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

<a id="build"></a>
## Build the spar

With "Build the spar" you check off which rovings already lie in the spar. This works only for a carbon spar.

- **Rovings to cut:** The list shows how many rovings you need in which length. Each roving starts in the center and reaches 100 mm further than the last place that needs it, but at most to the wing tip.
- **Four caps:** You count left and right, upper and lower on their own. All four caps get the same.
- **Check off:** Lay the roving and press the large button. It always suggests the longest one that is missing. Check off another length in the list. Take back a mistake with "Take back the last one" or "−".
- **Keyboard:** Space for "Laid", backspace to take back, ↑ and ↓ for the length, ← and → for the cap.

The screen stays on meanwhile. Your progress belongs to the model. If the model is already in a file and nothing else is unsaved, Liftoff saves it by itself. A copy of the model or of the variant starts from the beginning.

The lengths are for one wing half and have no extra. If the spar runs through the center in one piece, cut the rovings twice as long. Then check them off on the left and on the right.

If you change the model later and the spar needs other rovings, Liftoff warns you. Laid rovings still count where they are long enough. Up to 10 mm may be missing.

<a id="assumptions"></a>
## What the calculation assumes

- The lift is spread evenly over the wingspan.
- The skin takes 1.6 mm of the height, top and bottom together.
- Allowed stress in the cap: 800 N/mm² for carbon, 70 N/mm² for pine.
- Hard landings, flutter and torsion are not calculated.
