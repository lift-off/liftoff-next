# Form

In der Zeichnung gibst du dem Flügel seine Form. Sie zeigt die rechte Hälfte von oben, die linke ist gleich.

## In der Zeichnung arbeiten

- **Punkt an der Nase ziehen:** verschiebt den Schnitt nach aussen, nach innen, nach vorn oder nach hinten.
- **Punkt an der Endkante ziehen:** ändert die Tiefe.
- **Fläche ziehen:** verschiebt ein ganzes Flügelstück. Beim Leitwerk ändert sich so der Abstand zum Flügel.
- **Plus-Knopf oder Doppelklick:** fügt einen Knick ein.
- **Umschalttaste beim Ziehen:** hält die Richtung.
- **Pfeiltasten:** verschieben den gewählten Schnitt um 1 mm, mit der Umschalttaste um 10 mm.

Rechts kannst du alle Masse auch eintippen.

<a id="view"></a>
## Zoom und 3D

- Mausrad oder zwei Finger auf dem Trackpad vergrössern die Stelle unter dem Zeiger.
- Ist die Zeichnung vergrössert, verschiebst du sie, indem du an einer leeren Stelle ziehst.
- «3D» zeigt das ganze Modell. Ziehen dreht es, mit der Umschalttaste verschiebst du es. Ein Doppelklick stellt die Ansicht zurück.

Rumpf, Seitenleitwerk und V-Form des Flügels sind in der Zeichnung angenommen. Die Rechnung braucht sie nicht. Ein [V-Leitwerk](shape.md#v-tail) steht im eingegebenen Winkel und ersetzt das Seitenleitwerk.

<a id="sections"></a>
## Schnitte

Ein Schnitt ist eine Stelle am Flügel mit Tiefe, Pfeilung und Profil. Der innerste heisst Wurzel, der äusserste Randbogen. Dazwischen liegen Knicke.

Zwischen zwei Schnitten verlaufen Nase und Endkante gerade.

<a id="position"></a>
## Abstand

Der Abstand zählt von der Mitte des Rumpfs bis zum Schnitt. Der Abstand des Randbogens ist also die halbe Spannweite.

<a id="chord"></a>
## Tiefe

Die Tiefe reicht von der Nase bis zur Endkante, gemessen in Flugrichtung.

<a id="sweep"></a>
## Pfeilung

Die Pfeilung sagt, wie weit die Nase dieses Schnitts hinter der Nase der Wurzel liegt. Sie ist ein Abstand in Millimetern und kein Winkel. Nach vorn ist der Wert negativ.

Pfeilung nach hinten schiebt auch Neutralpunkt und Schwerpunkt nach hinten.

<a id="thickness"></a>
## Profildicke

Hier zählt die Dicke des gebauten Flügels in Prozent der Tiefe. Sie bestimmt, wie hoch der [Holm](spar.md) sein kann. Zwischen zwei Schnitten mit einem Wert ändert sie sich gleichmässig.

Ein dickerer Flügel gibt einen höheren Holm, und der kommt mit weniger Material aus.

<a id="tail"></a>
## Höhenleitwerk

Der Abstand reicht von der Nase der Flügelwurzel bis zur Nase der Leitwerkswurzel.

Ein grösseres Leitwerk oder ein grösserer Abstand schiebt den [Neutralpunkt](center-of-gravity.md#neutral-point) nach hinten. Solange du es nicht änderst, ist es ein [Vorschlag](quick-design.md#suggestion): rechteckig und in der berechneten Grösse.

<a id="v-tail"></a>
## V-Leitwerk

Wähle beim Leitwerk «V-Leitwerk», wenn zwei schräge Hälften Höhen- und Seitenleitwerk ersetzen. Dazu gehören zwei Angaben:

- **Öffnungswinkel:** der Winkel zwischen den beiden Hälften, von hinten gesehen. Liftoff beginnt mit 105°.
- **Masse der Hälften:** Miss Abstand und Tiefe entlang der schrägen Hälfte, so wie du sie baust. Liftoff braucht die wahre Grösse und nicht die Grösse von oben gesehen.

Ein Teil der Fläche wirkt als Höhenleitwerk, der Rest als Seitenleitwerk. Bei 105° sind es knapp zwei Drittel und gut ein Drittel. Liftoff zeigt beide Teile und daneben das empfohlene Seitenleitwerk. Ist der Teil fürs Seitenleitwerk kleiner als die Empfehlung, hilft ein kleinerer Winkel oder mehr Fläche.

Beim Wechsel behält ein eigenes Leitwerk seine Masse. Soll Liftoff die Grösse neu bestimmen, wähle in der Auslegung «Leitwerk wieder vorschlagen lassen».

> Die Rechnung für V-Leitwerke ist noch nicht an echten Modellen bestätigt. Unter 100° ist sie auch durch Messungen im Windkanal nicht mehr gestützt. Sei beim Erstflug besonders vorsichtig.

Ein Modell mit V-Leitwerk lässt sich nur mit einem Liftoff öffnen, das V-Leitwerke kennt. Ältere Versionen lehnen die Datei ab, statt falsch zu rechnen.

<a id="area"></a>
## Flügelfläche

Das ist die Fläche beider Flügelhälften von oben gesehen, ohne Leitwerk.

<a id="aspect-ratio"></a>
## Streckung

Spannweite im Quadrat, geteilt durch die Flügelfläche. Ein Flügel mit 3 m Spannweite und 60 dm² Fläche hat die Streckung 15.

Hohe Streckung senkt den Widerstand, der durch den Auftrieb entsteht. Dafür werden die Tiefen kleiner, die [Re-Zahlen](airfoils.md#reynolds) sinken und der Holm wird niedriger.
