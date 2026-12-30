# Center of gravity

This is where the finished model must balance level. The value is measured back from the leading edge of the wing root.

<a id="level"></a>
## The three levels

| Level | Position | Meant for |
|---|---|---|
| Safe | furthest forward | all models and the first flight |
| Glide | 5 % further back | best glide, only for skilled pilots |
| Speed | 10 % further back | high speed, only for experts |

With the center of gravity forward, a model flies more calmly and forgives more. Further back, it reacts more strongly to the elevator.

> Fly with "Safe" first. After that, move the center of gravity only in small steps.

<a id="neutral-point"></a>
## Neutral point

The neutral point is the limit: if the center of gravity lies behind it, the model is no longer stable. After a disturbance it does not return to its flight condition by itself.

Wing and tail decide it together. It lies further back if the tail is larger, if it is further away or if the wing is swept back.

If the center of gravity says "Unstable", it lies behind the neutral point. Choose a level further forward, or make the tail larger or its distance longer.

<a id="methods"></a>
### Three methods

Liftoff calculates the neutral point after Althaus, Perseke and Schenk. It shows the foremost value, because that is the most careful one. The view "Center of gravity" shows all three.

<a id="lift"></a>
## Why it depends on a CL

The center of gravity belongs to one [lift coefficient CL](performance.md#lift-coefficient), so to one speed. The [center of pressure](center-of-gravity.md#center-of-pressure) moves with the CL, and Liftoff places the center of gravity a bit in front of it. So every CL has its own value.

A high CL belongs to slow flight, a low one to fast flight. The table in the view "Center of gravity" shows the values for several CL.

<a id="center-of-pressure"></a>
## Center of pressure

The lift of the wing acts at the center of pressure. With usual cambered airfoils it moves back when the model flies faster. The center of gravity lies a bit in front of it.

<a id="static-margin"></a>
## Static margin

The static margin is the distance from the center of gravity to the neutral point, in percent of the chord.

The value you enter in the [quick design](quick-design.md) under "More values" only decides the size of the suggested tail, and so has an effect on the glide ratio. The center of gravity you see comes from the drawn shape and the chosen level. Until you enter a value, Liftoff uses the recommendation after Perseke. The report "Model design" shows it too.

<a id="decalage"></a>
## Decalage

Decalage is the angle between wing and tail. With the right decalage, the model flies straight at the chosen CL without elevator trim.

Center of gravity and decalage belong together. If you move the center of gravity, you have to adjust the decalage too.

For a [V-tail](shape.md#v-tail), the decalage is measured in the vertical, parallel to the axis of the fuselage. If you measure at a right angle to the slanted half, the angle is smaller: 82 % of it at an opening angle of 110°.

The [test flight](test-flight.md) shows what happens if they do not fit. It often gives a slightly [larger decalage](test-flight.md#decalage) than here.

<a id="mean-chord"></a>
## Mean aerodynamic chord

This is the chord of an imagined rectangular wing that behaves like yours. It is not the same as area divided by wingspan.

<a id="tail-arm"></a>
## Tail arm

The arm reaches from the wing to the tail, measured at a quarter of the chord on both. A long arm makes the tail more effective.
