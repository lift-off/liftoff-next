# Modelle und Dateien

Ein Modell ist eine Datei mit der Endung .liftoff. Sie enthält alle Varianten und alle Profile, die das Modell braucht. Liftoff auf dem Mac, unter Windows und Linux öffnet dieselben Dateien.

## Ordner

Deine Modelle liegen in der App «Dateien», auf dem Gerät oder in iCloud Drive. Liegen sie in iCloud Drive, hast du sie auf allen deinen Geräten.

Profile, die du importierst oder zeichnest, bleiben auf diesem Gerät. Ein Modell enthält aber immer die Profile, die es benutzt.

## Sichern

- Liftoff sichert jede Änderung von selbst.
- Den Namen des Modells änderst du oben mit dem kleinen Pfeil neben dem Namen. Die Datei heisst immer gleich wie das Modell.
- Beispiele bleiben immer, wie sie sind. Beim Öffnen entsteht ein eigenes Modell.

## Alte Modelle übernehmen

Kopiere die Dateien des alten Liftoff zuerst in die App «Dateien», zum Beispiel in iCloud Drive. Auf dem Startbildschirm tippst du dann im Menü «…» auf «Alte Modelle übernehmen…» und wählst den Ordner. So holst du Modelle und eigene Profile zusammen.

Liftoff kopiert nur. Die alten Dateien bleiben unverändert, und das alte Liftoff kannst du weiter benutzen. Beispiele und mitgelieferte Profile bleiben dort. Hast du ein mitgeliefertes Profil geändert, kommt es als «eigene Version» dazu, und deine Modelle verwenden sie.

Für eine einzelne .mdl-Datei beginnst du ein neues Modell und tippst auf «Mit Beispiel oder altem Modell beginnen…».

Sind in der alten Datei Angaben unvollständig oder widersprüchlich, zeigt Liftoff einen Hinweis. Prüfe dann die Form. Fehlt ein Profil, hilft [Fehlende Profile](airfoils.md#missing).

Die Ergebnisse können vom alten Liftoff abweichen, weil mehrere alte Fehler behoben sind. Mehr dazu unter [So rechnet Liftoff](calculation.md#differences).

## Varianten

Eine Variante ist eine Auslegung desselben Modells, zum Beispiel mit anderem Profil. Du wechselst sie im Menü «…» oben rechts. Der [Vergleich](files.md#compare) stellt sie nebeneinander.

Im gleichen Menü öffnest du «Modell und Varianten». Hier kannst du:

- eine neue Variante anlegen oder eine vorhandene kopieren
- Varianten umbenennen und löschen
- das Modell und jede Variante beschreiben

## Varianten vergleichen

«Vergleich» in der blauen Leiste zeigt die Varianten des Modells nebeneinander: eine Spalte pro Variante, mit deinen Eingaben und den gerechneten Werten.

- Oben wählst du, welche Varianten du vergleichst.
- «Identische Werte ausblenden» lässt nur Zeilen stehen, die sich unterscheiden. Dabei zählen die Werte, wie sie in der Tabelle stehen, also gerundet.
- Unterschiede sind farbig. Ein Strich heisst, dass es den Wert bei dieser Variante nicht gibt.

Knicke vergleicht Liftoff der Reihe nach, von der Wurzel aus.

## Umbenennen, kopieren, verschicken und löschen

Halte auf dem Startbildschirm den Finger auf ein Modell. Dann kannst du es umbenennen, kopieren, teilen oder löschen. Wer es bekommt, braucht nur Liftoff, denn die Profile sind dabei.

## Gelöschtes zurückholen

- **Modell:** In der App «Dateien» liegt es noch eine Weile unter «Zuletzt gelöscht».
- **Eigenes Profil:** Nach dem Löschen erscheint unten eine Meldung mit «Rückgängig». Später geht es nicht mehr. Modelle, die das Profil benutzen, behalten es.

## Wing Designer

Liftoff liest und schreibt Dateien des STEP-FOUR Wing Designer (.s4w). Du findest das unter «Form» am Ende der Werte, je für Flügel und Höhenleitwerk.

- **Importieren:** ersetzt die Form in der offenen Variante. Holmbreite und Abstand des Leitwerks stehen nicht in der Datei und bleiben, wie sie sind. Kennt Liftoff ein Profil nicht, bleibt das bisherige. «Widerrufen» bringt die alte Form zurück.
- **Exportieren:** schreibt Tiefen, Dicken, Pfeilung und die Namen der Profile. Die Koordinaten der Profile braucht Wing Designer als eigene Dateien. Du exportierst sie auf der Seite [Profile](airfoils.md#edit).
