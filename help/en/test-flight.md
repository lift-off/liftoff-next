# Test flight

Here your model flies before you build it. You see from the side whether center of gravity and decalage fit together. It is always the open variant that flies, with its wings, airfoils and tail.

> The test flight is an approximation. It does not replace a careful first flight and does not guarantee that it succeeds.

<a id="start"></a>
## Start

- **Glide:** The model starts level at a height of 40 m with the speed that belongs to your [CL](performance.md#lift-coefficient).
- **Nose down:** The model starts with its nose 20° down. A stable model with a fitting decalage recovers by itself.

Nobody steers. The model does everything you see on its own.

<a id="settings"></a>
## Trying out

Move [center of gravity](center-of-gravity.md), [decalage](center-of-gravity.md#decalage) and [flying weight](performance.md#weight). Your model does not change. The flight starts again after every change.

It begins with the values that you adopted in the model. If there are none, the test flight begins with the chosen [level](center-of-gravity.md#level) and the decalage that fits it.

"Set fitting decalage" finds the decalage with which the model glides at the chosen CL. With a center of gravity behind the neutral point there is none.

<a id="drawing"></a>
## What the drawing shows

- The solid line is the path of the center of gravity, to scale in meters.
- The dashed line shows the same center of gravity with the fitting decalage.
- Red is the part of the path where the flow separates from the wing.
- The pale models stand every 3 seconds. The model is drawn much larger than the scale, and it flies twice as fast as in reality.

After a crash, something else happens. It is not always the same.

<a id="verdict"></a>
## The verdict

| Verdict | What you can do |
|---|---|
| Glides calmly, Recovers well | Center of gravity and decalage fit together |
| Flies too fast, Dives into the ground | Increase the decalage |
| Flies too slowly and porpoises, Porpoises and stalls | Reduce the decalage. If it fits already, choose a lower CL |
| Barely stable, Unstable | Center of gravity forward, then set the fitting decalage |
| Finds no equilibrium | Set the fitting decalage |

<a id="figures"></a>
## The values

Speed, [glide ratio](performance.md#glide-ratio), [sink rate](performance.md#sink-rate) and CL are for the steady glide with these settings. Without one, there is a dash.

The static margin says how far the center of gravity lies ahead of the [neutral point](center-of-gravity.md#neutral-point), in percent of the [mean aerodynamic chord](center-of-gravity.md#mean-chord).

<a id="adopt"></a>
## Adopt in the model

Only "Adopt in the model" writes center of gravity, decalage and flying weight into the model. The flying weight changes the [wing loading](performance.md#wing-loading). "Undo" takes everything back in one step.

Adopted values stand below the three levels as "From the test flight", and also in the drawing, the comparison and the report. The levels beside them stay suggestions of Liftoff. "Remove" deletes the adopted values again.

> If you change the wing or the tail later, do the test flight again. Adopted values do not adapt.

<a id="decalage"></a>
## Why the decalage is different here

The decalage in the views "Center of gravity" and "Performance" is often smaller than the fitting decalage of the test flight. There, Liftoff calculates as before, as if the tail had nothing to carry. This is right if the center of gravity lies at the [center of pressure](center-of-gravity.md#center-of-pressure).

But the three levels lie ahead of the center of pressure. To keep the nose up, the tail has to push down, and this needs more decalage. For the sample Quasar E with CL 0.5 and "Safe" it is 3.4° instead of 2.5°.

> No experienced model builder has confirmed this difference yet. So make the first flights carefully and trim the model.

<a id="limits"></a>
## What the test flight cannot do

- The fuselage is missing in the balance. It makes a model a bit less stable than calculated here.
- After a stall, the flight is only a rough calculation.
- For a [V-tail](shape.md#v-tail), only the part that works as a horizontal tail counts for the balance. This calculation is not yet confirmed with real models.
- There are no turns, gusts, control surfaces or building errors.
- How the weight is spread in the model is assumed. This changes how fast it pitches.
