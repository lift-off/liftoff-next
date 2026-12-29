# Modelle und Dateien

Ein Modell ist eine Datei mit der Endung .liftoff. Sie enthält alle Varianten und alle Profile, die das Modell braucht. Liftoff auf dem Mac, unter Windows und Linux öffnet dieselben Dateien.

## Ordner

Auf dem Startbildschirm steht unter «Meine Modelle», wo deine Modelle liegen. Tippe darauf, um die Ablage zu wählen. Du findest sie auch im Menü «…».

- **iCloud Drive:** Alle deine Geräte mit dem gleichen Apple Account zeigen die gleichen Modelle und eigenen Profile. Das ist die Vorgabe, wenn iCloud Drive eingeschaltet ist.
- **Nur dieses Gerät:** Die Modelle liegen in der App «Dateien», im Ordner «Liftoff».
- **Anderer Ordner:** zum Beispiel in OneDrive oder Dropbox. Ist eine Speicher-App in der Auswahl grau, lässt sie Liftoff keinen Ordner wählen.

Beim Wechsel kopiert Liftoff deine eigenen Profile und fragt, ob die Modelle mitkommen.

Du kannst auch ohne Internet arbeiten. Die Änderungen erscheinen auf den anderen Geräten, sobald beide wieder verbunden sind. Hast du ein Modell auf zwei Geräten gleichzeitig geändert, behält Liftoff beide Fassungen als eigene Modelle.

**Mac:** Öffne in Liftoff die Einstellungen und dort «Ablage». Bei iCloud Drive wählst du «Ablage teilen». Der Knopf erscheint, sobald der Ordner der iPhone-App auf dem Mac angekommen ist. Bei einem anderen Ordner wählst du auf dem Mac den gleichen, für Modelle und für eigene Profile.

## Sichern

- Liftoff sichert jede Änderung von selbst.
- Den Namen des Modells änderst du oben mit dem kleinen Pfeil neben dem Namen, auf dem iPad direkt in der Seitenleiste. Die Datei heisst immer gleich wie das Modell.
- Beispiele bleiben immer, wie sie sind. Beim Öffnen entsteht ein eigenes Modell.

## Alte Modelle übernehmen

Kopiere die Dateien des alten Liftoff zuerst in die App «Dateien», zum Beispiel in iCloud Drive. Auf dem Startbildschirm tippst du dann im Menü «…» auf «Alte Modelle übernehmen…» und wählst den Ordner. So holst du Modelle und eigene Profile zusammen.

Liftoff kopiert nur. Die alten Dateien bleiben unverändert, und das alte Liftoff kannst du weiter benutzen. Beispiele und mitgelieferte Profile bleiben dort. Hast du ein mitgeliefertes Profil geändert, kommt es als «eigene Version» dazu, und deine Modelle verwenden sie.

Eine einzelne .mdl-Datei öffnest du auf dem Startbildschirm mit «Öffnen…». Liftoff legt daraus ein eigenes Modell an.

Sind in der alten Datei Angaben unvollständig oder widersprüchlich, zeigt Liftoff einen Hinweis. Prüfe dann die Form. Fehlt ein Profil, hilft [Fehlende Profile](airfoils.md#missing).

Die Ergebnisse können vom alten Liftoff abweichen, weil mehrere alte Fehler behoben sind. Mehr dazu unter [So rechnet Liftoff](calculation.md#differences).

## Varianten

Eine Variante ist eine Auslegung desselben Modells, zum Beispiel mit anderem Profil. Du wechselst sie auf dem iPhone im Menü «…» oben rechts, auf dem iPad in der Seitenleiste unter dem Namen. Der [Vergleich](files.md#compare) stellt sie nebeneinander.

Im gleichen Menü öffnest du «Modell und Varianten», auf dem iPad mit «…» neben der Variante. Hier kannst du:

- eine neue Variante anlegen oder eine vorhandene kopieren
- Varianten umbenennen und löschen
- das Modell und jede Variante beschreiben

## Varianten vergleichen

«Vergleich» zeigt die Varianten des Modells nebeneinander: eine Spalte pro Variante, mit deinen Eingaben und den gerechneten Werten.

- Oben wählst du, welche Varianten du vergleichst.
- «Identische Werte ausblenden» lässt nur Zeilen stehen, die sich unterscheiden. Dabei zählen die Werte, wie sie in der Tabelle stehen, also gerundet.
- Unterschiede sind farbig. Ein Strich heisst, dass es den Wert bei dieser Variante nicht gibt.

Knicke vergleicht Liftoff der Reihe nach, von der Wurzel aus.

## Umbenennen, kopieren, verschicken und löschen

Auf dem Startbildschirm hat jedes Modell einen Knopf «…». Damit benennst du es um, kopierst, teilst oder löschst es. Du kannst auch den Finger auf das Modell halten. Wer es bekommt, braucht nur Liftoff, denn die Profile sind dabei.

Mit «Öffnen…» öffnest du ein Modell, das nicht in deiner Ablage liegt. Es bleibt an seinem Ort.

## Gelöschtes zurückholen

- **Modell:** Nach dem Löschen erscheint unten eine Meldung mit «Widerrufen». Später findest du es in der App «Dateien» unter «Zuletzt gelöscht», solange die Ablage das anbietet.
- **Eigenes Profil:** Nach dem Löschen erscheint unten eine Meldung mit «Rückgängig». Später geht es nicht mehr. Modelle, die das Profil benutzen, behalten es.

## Wing Designer

Liftoff liest und schreibt Dateien des STEP-FOUR Wing Designer (.s4w). Du findest das unter «Form» am Ende der Werte, je für Flügel und Höhenleitwerk.

- **Importieren:** ersetzt die Form in der offenen Variante. Holmbreite und Abstand des Leitwerks stehen nicht in der Datei und bleiben, wie sie sind. Kennt Liftoff ein Profil nicht, bleibt das bisherige. «Widerrufen» bringt die alte Form zurück.
- **Exportieren:** schreibt Tiefen, Dicken, Pfeilung und die Namen der Profile. Die Koordinaten der Profile braucht Wing Designer als eigene Dateien. Du exportierst sie auf der Seite [Profile](airfoils.md#edit).
