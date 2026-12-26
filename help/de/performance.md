# Leistung

Diese Ansicht zeigt, wie gut dein Modell bei jedem Tempo gleitet und wie schnell es sinkt. Alle Werte gelten für ruhige Luft.

<a id="lift-coefficient"></a>
## Auftriebsbeiwert Ca

Der Ca sagt, wie stark der Flügel gerade trägt. Er steht für das Tempo: Ein hoher Ca heisst langsam, ein tiefer schnell.

| Ca | Flugzustand |
|---|---|
| 0,1 bis 0,3 | Schnellflug |
| 0,4 bis 0,7 | Gleiten |
| 0,7 bis 1,0 | Kreisen in der Thermik |

Das sind grobe Richtwerte. Jedes Profil hat seinen eigenen brauchbaren Bereich.

<a id="speed"></a>
## Geschwindigkeit

Sie folgt aus Flächenbelastung und Ca. Mit der vierfachen Flächenbelastung fliegt das Modell beim gleichen Ca doppelt so schnell. Meter pro Sekunde mal 3,6 gibt km/h.

<a id="wing-loading"></a>
## Flächenbelastung

Das ist das Gewicht pro Quadratdezimeter Flügel. Wenig Belastung heisst langsam fliegen und wenig sinken. Mehr Belastung heisst schneller fliegen und besser gegen den Wind ankommen.

<a id="weight"></a>
### Fluggewicht

Das Fluggewicht ist Flügelfläche mal Flächenbelastung. Ist dein Modell fertig, dann wiege es und teile das Gewicht durch die Flügelfläche. Trage das Ergebnis als Flächenbelastung ein, dann passen die Werte zu deinem Modell.

<a id="glide-ratio"></a>
## Gleitzahl

So viele Meter weit kommt das Modell, wenn es einen Meter Höhe verliert. Gleitzahl 25 heisst: aus 100 m Höhe 2500 m weit.

Der Wert ist gerechnet, nicht gemessen. Er eignet sich gut, um Formen und Profile zu vergleichen.

<a id="sink-rate"></a>
## Sinken

So viel Höhe verliert das Modell pro Sekunde. Ein kleiner Wert hilft in schwacher Thermik. Am wenigsten sinkt ein Modell bei einem tieferen Tempo, als es am besten gleitet.

<a id="drag"></a>
## Widerstandsbeiwert cw

Er sagt, wie stark die Luft bremst. Liftoff zählt diese Teile zusammen:

- **Profil:** aus den [Polaren](airfoils.md#polars), passend zu Tiefe und Tempo.
- **Induziert:** entsteht durch den Auftrieb. Er wächst mit dem Ca im Quadrat und sinkt mit der [Streckung](shape.md#aspect-ratio).
- **Rest:** Rumpf, Übergänge und Höhenleitwerk als Schätzung.

Weil der Rumpf nur geschätzt ist, kann dein Modell besser oder schlechter gleiten als gerechnet.

<a id="uncertain"></a>
## Blasse Zeilen und «mindestens»

Polaren reichen nicht beliebig weit. Fehlt ein Wert, nimmt Liftoff den nächsten und zeigt die Zeile blass oder die Linie gestrichelt. Die Gleitzahl ist dort eher zu hoch.

Darum zählt für die «Beste Gleitzahl» nur, was die Polaren abdecken. Ist der beste Punkt nicht dabei, steht «mindestens».

<a id="index"></a>
## Leistungsindex

Er vergleicht Modelle verschiedener Grösse, höher ist besser. «Allround» zählt Ca 0,3 bis 0,9, «Thermik» 0,6 bis 1,0 und «Speed» 0,2 bis 0,6.
