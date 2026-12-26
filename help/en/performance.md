# Performance

This view shows how well your model glides at each speed and how fast it sinks. All values are for calm air.

<a id="lift-coefficient"></a>
## Lift coefficient CL

The CL says how much lift the wing gives for its size and speed. It stands for the speed: a high CL means slow, a low one means fast.

| CL | Flight condition |
|---|---|
| 0.1 to 0.3 | fast flight |
| 0.4 to 0.7 | gliding |
| 0.7 to 1.0 | circling in thermals |

These are rough guides. Every airfoil has its own useful range.

<a id="speed"></a>
## Speed

It follows from wing loading and CL. With four times the wing loading, the model flies twice as fast at the same CL. Meters per second times 3.6 gives km/h.

<a id="wing-loading"></a>
## Wing loading

This is the weight per square decimeter of wing. Low loading means slow flight and little sink. More loading means faster flight and better progress against the wind.

<a id="weight"></a>
### Flying weight

The flying weight is wing area times wing loading. When your model is finished, weigh it and divide the weight by the wing area. Enter the result as wing loading, then the values fit your model.

<a id="glide-ratio"></a>
## Glide ratio

This is how many meters the model flies while it loses one meter of height. A glide ratio of 25 means: 2500 m far from a height of 100 m.

The value is calculated, not measured. It is good for comparing shapes and airfoils.

<a id="sink-rate"></a>
## Sink rate

This is how much height the model loses per second. A small value helps in weak thermals. A model sinks least at a lower speed than the one at which it glides best.

<a id="drag"></a>
## Drag coefficient CD

It says how much the air slows the model down. Liftoff adds these parts:

- **Profile:** from the [polars](airfoils.md#polars) that fit chord and speed.
- **Induced:** caused by lift. It grows with the square of CL and falls with the [aspect ratio](shape.md#aspect-ratio).
- **Rest:** fuselage, junctions and horizontal tail as an estimate.

Because the fuselage is only an estimate, your model can glide better or worse than calculated.

<a id="uncertain"></a>
## Pale rows and "at least"

Polars have an end. If a value is missing, Liftoff takes the nearest one and shows the row pale or the line dashed. The glide ratio there is rather too high.

So the "best glide ratio" only counts what the polars cover. If the best point is not covered, it says "at least".

<a id="index"></a>
## Performance index

It compares models of different size, higher is better. "Allround" covers CL 0.3 to 0.9, "Thermal" 0.6 to 1.0 and "Speed" 0.2 to 0.6.
