# Holm

Der Holm trägt die Biegung des Flügels. Liftoff rechnet alle 100 mm, wie viele Rovings oder wie viel Kiefer du brauchst.

> Die Rechnung folgt den bewährten Formeln des klassischen Liftoff. Eine Sicherheitsreserve ist nicht eingerechnet. Liftoff rechnet, aber wie fest das Modell am Ende ist, hängt stark davon ab, wie genau du baust und welches Material du verwendest. Plane darum eine Reserve ein.

<a id="load"></a>
## Belastung

Zwei Werte bestimmen die grösste Last:

- **Ca max.:** der grösste Auftriebsbeiwert, mit dem du rechnest.
- **V max.:** bis zu diesem Tempo hält der Holm diesen Auftrieb aus.

Doppeltes Tempo heisst vierfache Last. Die Vorgaben von Thermiksegler bis «Extreme Belastung» sind Erfahrungswerte aus dem alten Liftoff. Nimm im Zweifel den höheren Fall.

V max. ist nicht das höchste erlaubte Tempo im Geradeausflug. Es ist das Tempo, bis zu dem du voll ziehen darfst.

<a id="caps"></a>
## Gurte und Rovings

Ober- und Untergurt nehmen Druck und Zug auf. Beide bekommen gleich viel Material.

- **CFK:** Liftoff zeigt die Anzahl Rovings pro Gurt. Gerechnet ist mit Rovings mit 24 000 Filamenten und 1,4 mm² Querschnitt. Für Rovings mit 12 000 Filamenten brauchst du die doppelte Anzahl.
- **Kiefer:** Liftoff zeigt die Dicke der Leisten in Millimetern.

In der Mitte ist die Biegung am grössten, darum liegt dort am meisten Material.

<a id="moment"></a>
### Biegemoment

So stark will die Luft den Flügel an dieser Stelle nach oben biegen. Es ist an der Wurzel am grössten und am Randbogen null.

<a id="width"></a>
## Holmbreite

Die Holmbreite gibst du an der Wurzel und am Randbogen ein, bei Bedarf auch an den Knicken. Dazwischen ändert sie sich gleichmässig. Ein breiter Holm kommt mit dünneren Gurten aus.

Denke an die [Steckung](wing-joiner.md): Der Stab muss samt Hülse in den Holm passen.

<a id="web"></a>
## Steg und Kern

Der Steg verbindet die beiden Gurte und nimmt die Querkraft auf. «Stegwand» ist die Dicke jeder der beiden Stegwände, vorn und hinten am Holm.

Beim CFK-Holm füllt ein Kern aus Hartschaum den Raum dazwischen. «Kern trägt» zeigt, wie viel Querkraft er allein aushält.

<a id="too-weak"></a>
## «Der Flügel ist für diese Belastung zu dünn»

Dann reicht die Höhe des Flügels an dieser Stelle nicht. Es hilft ein breiterer Holm, ein dickeres Profil, eine grössere Tiefe oder eine kleinere Last.

<a id="build"></a>
## Holm bauen

Mit «Holm bauen» hakst du beim Bauen ab, welche Rovings schon im Holm liegen. Das geht nur beim CFK-Holm.

- **Zuschnitt:** Die Liste zeigt, wie viele Rovings du in welcher Länge brauchst. Jeder Roving beginnt in der Mitte und reicht 100 mm weiter als die letzte Stelle, die ihn braucht, aber höchstens bis zum Randbogen.
- **Vier Gurte:** Du zählst links und rechts, oben und unten einzeln. Alle vier Gurte bekommen gleich viel.
- **Abhaken:** Lege den Roving ein und drücke die grosse Taste. Sie schlägt immer den längsten vor, der noch fehlt. Eine andere Länge hakst du in der Liste ab. Einen Fehler nimmst du mit «Letzten zurücknehmen» oder «−» zurück.
- **Tastatur:** Leertaste für «Eingelegt», Rücktaste zum Zurücknehmen, ↑ und ↓ für die Länge, ← und → für den Gurt.

Der Bildschirm bleibt dabei an. Der Stand gehört zum Modell. Liegt das Modell schon in einer Datei und ist sonst nichts ungesichert, sichert Liftoff ihn selbst. Eine Kopie des Modells oder der Variante beginnt von vorn.

Die Längen gelten für eine Flügelhälfte und haben keine Zugabe. Geht der Holm am Stück durch die Mitte, schneide die Rovings doppelt so lang. Hake sie dann links und rechts ab.

Änderst du danach das Modell und braucht der Holm andere Rovings, warnt Liftoff. Eingelegte Rovings zählen weiter, wo sie lang genug sind. Bis zu 10 mm dürfen fehlen.

<a id="assumptions"></a>
## Was die Rechnung annimmt

- Der Auftrieb verteilt sich gleichmässig über die Spannweite.
- Die Beplankung nimmt oben und unten zusammen 1,6 mm der Höhe weg.
- Zulässige Spannung im Gurt: 800 N/mm² für CFK, 70 N/mm² für Kiefer.
- Harte Landungen, Flattern und Verdrehung sind nicht gerechnet.
