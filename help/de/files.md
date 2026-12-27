# Modelle und Dateien

Ein Modell ist eine Datei mit der Endung .liftoff. Sie enthält alle Varianten und alle Profile, die das Modell braucht.

Die Dateien liegen dort, wo du sie sicherst. Du kannst sie kopieren, verschicken und in einem Ordner deiner Cloud ablegen. Ist Liftoff installiert, öffnet ein Doppelklick das Modell.

<a id="folders"></a>
## Ordner

In den Einstellungen unter «Ablage» legst du fest:

- **Modelle:** der Ordner, in dem Liftoff beim Öffnen und beim ersten Sichern beginnt.
- **Eigene Profile:** der Ort für Profile, die du importierst. Liftoff legt dort den Ordner «Liftoff airfoils» an und kopiert deine Profile hinein. Der alte Ordner bleibt, wie er ist.

Liegen beide Ordner in deiner Cloud, hast du alles auf mehreren Computern. Neue Profile von einem anderen Computer erscheinen nach dem nächsten Start.

<a id="save"></a>
## Sichern

- Du arbeitest immer an einem Modell. Gehst du zurück zu «Modelle», bleibt es mit allen Änderungen offen. Beim Schliessen und Beenden fragt Liftoff, ob du sichern willst.
- Unter «Zuletzt geöffnet» findest du deine letzten zehn Modelle wieder. Fehlt eines, wurde die Datei verschoben oder gelöscht. Dann hilft «Öffnen…».
- Ein Punkt neben dem Namen heisst: Es gibt ungesicherte Änderungen.
- Beispiele bleiben immer, wie sie sind. Beim Sichern entsteht ein eigenes Modell.
- Hat ein anderes Programm die Datei inzwischen geändert, fragt Liftoff, bevor es sie überschreibt.

<a id="old-models"></a>
## Alte Modelle übernehmen

Mit «Alte übernehmen…» öffnest du .mdl-Dateien des alten Liftoff. Die alte Datei bleibt unverändert, es entsteht ein neues Modell.

Sind in der alten Datei Angaben unvollständig oder widersprüchlich, steht das über der Zeichnung. Prüfe dann die Form. Fehlt ein Profil, hilft [Fehlende Profile](airfoils.md#missing).

Die Ergebnisse können vom alten Liftoff abweichen, weil mehrere alte Fehler behoben sind. Mehr dazu unter [So rechnet Liftoff](calculation.md#differences).

<a id="variants"></a>
## Varianten

Eine Variante ist eine Auslegung desselben Modells, zum Beispiel mit anderem Profil. Du wechselst sie links unter dem Namen. Der [Bericht](reports.md) «Variantenvergleich» stellt sie nebeneinander.

Der Knopf «…» daneben öffnet «Modell und Varianten». Hier kannst du:

- eine neue Variante anlegen oder eine vorhandene kopieren
- Varianten umbenennen und löschen
- das Modell und jede Variante beschreiben

«Abbrechen» lässt alles, wie es war. In der Datei stehen die Änderungen erst nach dem Sichern.

<a id="send"></a>
## Verschicken und löschen

- «Per E-Mail senden…» im Menü «Ablage» öffnet eine neue E-Mail und zeigt dir die Datei. Ziehe sie in die E-Mail. Wer sie bekommt, braucht nur Liftoff, denn die Profile sind dabei.
- «Modell löschen…» schliesst das Modell und legt die Datei in den Papierkorb. Dort holst du sie zurück, solange du ihn nicht leerst. Eine alte .mdl-Datei, aus der das Modell entstand, bleibt.

<a id="wing-designer"></a>
## Wing Designer

Liftoff liest und schreibt Dateien des STEP-FOUR Wing Designer (.s4w). Du findest das im Menü «Ablage» unter «Wing Designer», je für Flügel und Höhenleitwerk.

- **Importieren:** ersetzt die Form in der offenen Variante. Holmbreite und Abstand des Leitwerks stehen nicht in der Datei und bleiben, wie sie sind. Kennt Liftoff ein Profil nicht, bleibt das bisherige. «Widerrufen» bringt die alte Form zurück.
- **Exportieren:** schreibt Tiefen, Dicken, Pfeilung und die Namen der Profile. Die Koordinaten der Profile braucht Wing Designer als eigene Dateien. Du exportierst sie auf der Seite [Profile](airfoils.md#edit).
