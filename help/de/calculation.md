# So rechnet Liftoff

Liftoff rechnet mit bewährten Formeln aus der Modellflugliteratur. Hier steht, was die Rechnung kann, was sie annimmt und woher die Formeln stammen.

Liftoff rechnet, das Ergebnis baust du. Wie nahe dein Modell an die Werte kommt, hängt stark davon ab, wie genau du baust.

<a id="steps"></a>
## Zwei Rechnungen

- **Auslegung:** eine schnelle erste Schätzung. Sie nimmt an, dass die Linie bei einem Viertel der Tiefe gerade verläuft. Sie liefert Gewicht, Leitwerksvorschlag und Leistung.
- **Neutralpunkt und Druckpunkte:** rechnet mit der ganzen gezeichneten Form samt Pfeilung. Von hier kommen Schwerpunkt und Neutralpunkt in der Zeichnung.

<a id="limits"></a>
## Grenzen

- Liftoff ist für Modelle mit Flügel und Höhenleitwerk gedacht. Nurflügel, Enten und V-Leitwerke rechnet es nicht.
- Die Streckung des Flügels muss über etwa 3 liegen.
- Klappen, Verwindung und V-Form gehen nicht in die Rechnung ein.
- Der Rumpf zählt nur als Pauschale im Widerstand. Sein Einfluss auf die Stabilität fehlt.
- Alle Werte gelten für ruhige Luft in Bodennähe.

<a id="differences"></a>
## Unterschiede zum alten Liftoff

Das alte Programm hatte einige Fehler, die behoben sind. Darum können Werte abweichen:

- Gleitzahl und Sinken weichen meist um wenige Prozent ab, bei einzelnen Modellen um 20 % und mehr.
- Der Schwerpunkt weicht meist um weniger als 1 mm ab, bei einzelnen Profilen um einige Millimeter.
- Bei Flügeln mit mehreren Knicken konnte der alte Holm stellenweise zu schwach werden, weil die Dicke falsch gelesen wurde.

Willst du mit früher vergleichen, wähle in den Einstellungen unter «Berechnung» den Modus «Klassisch». Dann rechnet Liftoff wie die alte Version, samt ihren Fehlern. Links unten im Fenster und auf den Berichten steht dann «klassisch». Zum Bauen ist «Neu» die bessere Wahl.

<a id="sources"></a>
## Quellen

| Rechnung | Quelle |
|---|---|
| Schwerpunkt, Leitwerksgrösse, EWD, induzierter Widerstand | Perseke, Band 3 |
| Neutralpunkt | Althaus, Perseke, Schenk (FMT-Kolleg 7/1990) |
| Druckpunkt | Dubs |
| Widerstand von Rumpf und Leitwerk | Torunski, FMT 7/1985 |
| Volumenbeiwert und Seitenstabilität | Thies, Band 1 |
| Leistungsindex | FMT-Kolleg 5 |
| Nullauftrieb und Nullmoment der Profile | Glauert, mit Zahlen von Lichte und Wiechers |
| Polaren im Windkanal | NeuralFoil von Peter Sharpe |

Die Formeln von Perseke, Thies, Althaus und Dubs stammen aus dem alten Liftoff, das diese Bücher angibt.
