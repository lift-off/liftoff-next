# Modelle und Dateien

Ein Modell ist eine Datei mit der Endung .liftoff. Sie enthält alle Varianten und alle Profile, die das Modell braucht.

Die Dateien liegen dort, wo du sie sicherst. Du kannst sie kopieren, verschicken und in einem Ordner deiner Cloud ablegen. Ist Liftoff installiert, öffnet ein Doppelklick das Modell.

<a id="folders"></a>
## Ordner

In den Einstellungen unter «Ablage» legst du fest:

- **Modelle:** der Ordner, in dem Liftoff beim Öffnen und beim ersten Sichern beginnt.
- **Eigene Profile:** der Ort für Profile, die du importierst. Liftoff legt dort den Ordner «Liftoff airfoils» an und kopiert deine Profile hinein. Der alte Ordner bleibt, wie er ist.

Liegen beide Ordner in deiner Cloud, hast du alles auf mehreren Computern. Ändert ein anderes Gerät ein Modell, das bei dir ohne ungesicherte Änderungen offen ist, zeigt Liftoff die neue Fassung von selbst. Auch neue Profile erscheinen von selbst.

**iPhone und iPad:** Benutzt du Liftoff dort mit iCloud Drive, wählst du auf dem Mac «Ablage teilen». Dann haben alle Geräte den gleichen Stand. Deine bisherigen Modelle bleiben im alten Ordner. Ziehe sie im Finder hinüber, wenn du sie überall willst.

<a id="save"></a>
## Sichern

- Du arbeitest immer an einem Modell. Gehst du zurück zu «Modelle», bleibt es mit allen Änderungen offen. Beim Schliessen und Beenden fragt Liftoff, ob du sichern willst.
- Unter «Modelle» stehen alle Modelle aus deinem Ordner für Modelle, die zuletzt benutzten zuerst. Modelle aus anderen Ordnern, die du kürzlich geöffnet hast, stehen auch dort. Weitere öffnest du im Menü «Ablage» mit «Aus Datei öffnen…».
- Den Namen des Modells änderst du links oben. Beim nächsten Sichern bekommt auch die Datei diesen Namen, ausser es gibt dort schon eine andere so benannte.
- Ein Punkt neben dem Namen heisst: Es gibt ungesicherte Änderungen.
- Beispiele bleiben immer, wie sie sind. Beim Sichern entsteht ein eigenes Modell.
- Hat ein anderes Programm die Datei inzwischen geändert, fragt Liftoff, bevor es sie überschreibt.

<a id="old-models"></a>
## Alte Modelle übernehmen

Im Menü «Ablage» mit «Modelle aus dem alten Liftoff übernehmen…» holst du Modelle und eigene Profile aus dem alten Liftoff. Unter Windows findet Liftoff sie selbst. Auf einem anderen Computer wählst du einen Ordner mit Kopien der alten Dateien.

Liftoff kopiert nur. Die alten Dateien bleiben unverändert, und das alte Liftoff kannst du weiter benutzen. Beispiele und mitgelieferte Profile bleiben dort. Hast du ein mitgeliefertes Profil geändert, kommt es als «eigene Version» dazu, und deine Modelle verwenden sie.

Eine einzelne .mdl-Datei öffnest du im Menü «Ablage» mit «Aus Datei öffnen…».

Sind in der alten Datei Angaben unvollständig oder widersprüchlich, steht das über der Zeichnung. Prüfe dann die Form. Fehlt ein Profil, hilft [Fehlende Profile](airfoils.md#missing).

Die Ergebnisse können vom alten Liftoff abweichen, weil mehrere alte Fehler behoben sind. Mehr dazu unter [So rechnet Liftoff](calculation.md#differences).

<a id="variants"></a>
## Varianten

Eine Variante ist eine Auslegung desselben Modells, zum Beispiel mit anderem Profil. Du wechselst sie links unter dem Namen. Der [Vergleich](files.md#compare) stellt sie nebeneinander.

Der Knopf «…» daneben öffnet «Modell und Varianten». Hier kannst du:

- eine neue Variante anlegen oder eine vorhandene kopieren
- Varianten umbenennen und löschen
- das Modell und jede Variante beschreiben

«Abbrechen» lässt alles, wie es war. In der Datei stehen die Änderungen erst nach dem Sichern.

<a id="compare"></a>
## Varianten vergleichen

«Vergleich» in der Seitenleiste zeigt die Varianten des Modells nebeneinander: eine Spalte pro Variante, mit deinen Eingaben und den gerechneten Werten.

- Oben wählst du, welche Varianten du vergleichst.
- «Identische Werte ausblenden» lässt nur Zeilen stehen, die sich unterscheiden. Dabei zählen die Werte, wie sie in der Tabelle stehen, also gerundet.
- Unterschiede sind farbig. Ein Strich heisst, dass es den Wert bei dieser Variante nicht gibt.

Knicke vergleicht Liftoff der Reihe nach, von der Wurzel aus.

<a id="send"></a>
## Umbenennen, kopieren, verschicken und löschen

- Unter «Modelle» hat jede Kachel einen Knopf «…». Damit benennst du ein Modell um, kopierst oder löschst es. Ein Rechtsklick auf die Kachel geht auch. Die Kopie liegt im gleichen Ordner.
- «Per E-Mail senden…» im Menü «Ablage» öffnet eine neue E-Mail und zeigt dir die Datei. Ziehe sie in die E-Mail. Wer sie bekommt, braucht nur Liftoff, denn die Profile sind dabei.
- «Löschen» gibt es auch im Menü «Ablage» für das offene Modell. Liftoff schliesst das Modell und legt die Datei in den Papierkorb. Eine alte .mdl-Datei, aus der das Modell entstand, bleibt.

<a id="restore"></a>
## Gelöschtes zurückholen

Nach dem Löschen erscheint unten eine Meldung mit «Rückgängig». Sie bringt das Modell oder das eigene Profil zurück, so wie es zuletzt gesichert war. Gibt es inzwischen ein anderes Modell mit diesem Namen, bekommt das zurückgeholte eine Nummer.

Später geht es über den Papierkorb, solange du ihn nicht leerst:

- **Modell:** Ziehe die Datei aus dem Papierkorb in deinen Ordner für Modelle. Er steht unter «Meine Modelle». Öffne danach die Seite «Modelle» neu.
- **Eigenes Profil:** Ziehe die Datei in den Ordner für eigene Profile. Er steht in den Einstellungen unter «Ablage». Starte Liftoff danach neu.

Auf dem Mac fehlt im Papierkorb oft der Eintrag «Zurücklegen». Das Ziehen geht trotzdem.

<a id="wing-designer"></a>
## Wing Designer

Liftoff liest und schreibt Dateien des STEP-FOUR Wing Designer (.s4w). Du findest das im Menü «Ablage» unter «Wing Designer», je für Flügel und Höhenleitwerk.

- **Importieren:** ersetzt die Form in der offenen Variante. Holmbreite und Abstand des Leitwerks stehen nicht in der Datei und bleiben, wie sie sind. Kennt Liftoff ein Profil nicht, bleibt das bisherige. «Widerrufen» bringt die alte Form zurück.
- **Exportieren:** schreibt Tiefen, Dicken, Pfeilung und die Namen der Profile. Die Koordinaten der Profile braucht Wing Designer als eigene Dateien. Du exportierst sie auf der Seite [Profile](airfoils.md#edit).
