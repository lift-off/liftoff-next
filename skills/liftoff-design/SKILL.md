---
name: liftoff-design
description: Design model gliders with Liftoff, from the purpose of the model over airfoil, wing, tail, center of gravity and spar to the plan in full size. Use when the user wants to design, change, check or compare a model glider or a .liftoff or .mdl file, or to choose, compare or design an airfoil for one.
---

# Design a model glider with Liftoff

Use the tools of the MCP server `liftoff`. If they are missing, ask the user to connect this assistant in Liftoff under Settings > AI and to start it again.

Liftoff calculates, you design. Never estimate a value that Liftoff can calculate, and never present a number of your own as a result. Answer in the language of the user and use the usual terms of model builders, in German for example Schwerpunkt, EWD, Flächenbelastung, Holm and Flächenverbinder.

## 1. Clear up the purpose

Ask only for what decides the design, all at once: purpose (thermals, slope, speed, allround, first own design), wingspan, weight without wing or a similar model, and how the wing will be built. If the user leaves something open, choose a usual value, say so and go on.

## 2. Start rough

Start from `create_model`, or `read_model` for an existing model. For a new design set the wingspan, the chords, one airfoil and `massWithoutWingG`. Remove from the start model what the user has not decided. Then Liftoff suggests wing loading, static margin and horizontal tail.

- Lift coefficients of the flight conditions: 0.1 to 0.3 fast flight, 0.4 to 0.7 gliding, 0.7 to 1.0 circling in thermals. `design.liftCoefficient` is the one for which center of gravity and decalage count.
- A high aspect ratio lowers the induced drag. In return the chords and Reynolds numbers get smaller and the spar gets lower. For small models that can cost more than it gives. Calculate both.
- Low wing loading means slow flight and little sink. High wing loading means speed and progress against the wind.

## 3. Choose the airfoil

- Reynolds number = 70 * speed in m/s * chord in mm. Work it out at the root and at the tip, for slow and for fast flight. The tip has the smallest one and is the critical place.
- Compare three to five airfoils from `search_airfoils` with `analyze_airfoils` at exactly these Reynolds numbers. Look at the drag at the lift coefficients the model will fly at, not only at the best glide. Use `withPoints` for that.
- Results with `isUncertain` do not count. The wind tunnel assumes a cleanly built airfoil without flaps. It cannot show how gently an airfoil stalls.
- A thicker airfoil gives a higher and lighter spar. Check the choice with the spar.
- Prefer a proven airfoil of the library to a new outline, unless the user wants an own one.

## 4. Refine the wing

Add panel breaks and sweep, then compare the variants with `calculate_model`. Change one thing at a time and keep it only if the calculated values get better for the purpose. Do not make the tip very narrow for a little more glide ratio.

A glide ratio with `isUncertain` is outside the airfoil polars and too good to be true.

## 5. Tail and center of gravity

- Take over the suggested horizontal tail, then adapt it to what the user can build. A larger tail or a larger distance moves the neutral point back and makes the model more stable.
- For a V-tail, enter `horizontalTail.vTail.openingAngleDegrees`, usually 110. Without sections, Liftoff suggests the real size along the slanted halves; put it into `vTail` as well. In `stability.vTail`, the part that works as vertical tail should reach `details.verticalTailAreaDm2`. If it does not, choose a smaller angle or more area, but not below 100°. Say that the calculation of V-tails is not yet confirmed with real models.
- Always give the center of gravity `safe` for the first flights. `glide` is only for skilled pilots, `speed` only for experts. The center of gravity must lie in front of the neutral point.
- Name the decalage that belongs to the center of gravity. For a V-tail it is measured in the vertical, parallel to the fuselage. If one changes, the other changes too.

## 6. Spar and joiner

- Choose the load with the user: `spar.maxLiftCoefficient` and `spar.maxSpeedMPerS`, the speed up to which the pilot may pull fully. Twice the speed means four times the load. Values from experience are:

| Model | Highest lift coefficient | Carbon | Pine |
|---|---|---|---|
| Thermal glider | 0.8 | | 15 m/s |
| Everyday glider | 0.8 | 30 m/s | 20 m/s |
| Large glider | 0.8 | 40 m/s | 30 m/s |
| F3B, F3J, F3F | 0.8 | 50 m/s | |
| Extreme load | 0.8 | 60 m/s | |

- If in doubt, take the higher load.
- Set `sparWidthMm` at root and tip. If the wing is too thin for the load, use a wider spar, a thicker airfoil or a larger chord. Do not lower the load to make the problem disappear.
- Rovings count per cap, with 24,000 filaments each.
- The joiner must fit between the caps. Liftoff does not calculate how long rod and sleeve have to be.
- Hard landings, flutter and torsion are not calculated.

## 7. Check and hand over

1. Call `calculate_model` for the final model. There must be no `problem`, no `missingAirfoils` and no `unknownFields`.
2. Save with `save_model`. Ask before you replace a file. Offer the plan with `save_plan`.
3. Sum up in a few lines: purpose, wingspan, area, flying weight, wing loading, airfoil, best glide ratio, center of gravity `safe`, decalage, tail, spar and joiner. Name what you assumed.
4. Always say: the values for spar and joiner contain no safety margin, the results are calculated and not measured, and before the first flight the finished model must be weighed and balanced at the safe center of gravity.
