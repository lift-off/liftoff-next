# Profile

Das Profil ist der Querschnitt des Flügels. Es entscheidet mit, wie viel Widerstand der Flügel bei welchem Tempo hat.

<a id="choose"></a>
## Ein Profil wählen

Klicke rechts beim Profil auf den Namen. Die Suche achtet nicht auf Leerzeichen und Striche: «hq w 2.5 12» findet HQ-W-2.5-12.

Wurzel und Randbogen brauchen ein eigenes Profil. Bei einem Knick kannst du «Übergang» wählen, dann mischt Liftoff die beiden Nachbarn.

Mit dem Profil übernimmt Liftoff auch seine [Dicke](shape.md#thickness). Baust du dicker oder dünner, trage den Wert danach selbst ein.

<a id="library"></a>
## Ohne Modell nachschauen

«Profile» steht immer unten links, auch wenn kein Modell offen ist. Dann suchst, betrachtest und bearbeitest du Profile, ohne ein Modell zu öffnen. Einsetzen kannst du ein Profil nur in einem geöffneten Modell. Das Tempo bei den Re-Zahlen gilt dann für 200 mm Flügeltiefe.

<a id="reynolds"></a>
## Re-Zahl

Die Re-Zahl ist Tempo mal Flügeltiefe mal 70, mit dem Tempo in m/s und der Tiefe in mm. Ein Flügel mit 200 mm Tiefe hat bei 10 m/s die Re-Zahl 140 000.

Kleine und langsame Flügel haben kleine Re-Zahlen, und dort bremsen viele Profile deutlich mehr. Am schmalen Randbogen ist die Re-Zahl am kleinsten.

Du musst die Re-Zahl nicht einstellen. Liftoff nimmt für jede Stelle des Flügels die passende Polare.

<a id="polars"></a>
## Polaren

Eine Polare zeigt, wie viel Widerstand das Profil bei welchem Auftrieb hat. Zu jeder Re-Zahl gehört eine eigene Kurve. Links ist wenig Widerstand, oben viel Auftrieb.

Ohne Polaren fehlen Gleitzahl und Sinken. Schwerpunkt und Holm gehen trotzdem.

<a id="wind-tunnel"></a>
## Windkanal

Für eigene Profile rechnet Liftoff die Polaren selbst, mit dem Programm NeuralFoil. Das ist eine Rechnung und keine Messung. Liftoff nimmt dabei ein sauber gebautes Profil ohne Klappen und Turbulator an.

Steht bei einer Polare «unsicher», ist die Rechnung für dieses Profil bei dieser Re-Zahl nicht verlässlich. Baue nicht allein nach diesen Werten.

<a id="import"></a>
## Eigene Profile

Mit «Dateien…» oder «Ordner…» importierst du Profile im Format .dat, .airfoil oder .koo. Liftoff ersetzt dabei nie ein vorhandenes Profil.

Eine .dat-Datei beginnt mit dem Namen. Danach folgen die Punkte der Kontur als x und y. Das alte Format .koo enthält nur die Kontur. Liegt eine .pef- oder .plr-Datei mit demselben Namen daneben, liest Liftoff daraus auch die Polaren.

<a id="more"></a>
## Weitere Profile finden

Nicht jedes Profil darf Liftoff mitliefern. «Weitere Profile finden…» unten links führt dich zu den Seiten, auf denen du sie selbst herunterlädst.

| Profile | Autor | Wofür |
|---|---|---|
| AG 34 bis AG 38 | Mark Drela | Leichte Segler mit Holzflügel, zum Beispiel RES und F3L |
| HQ/DS, HQ/ACRO, HQ/Winglet | Helmut Quabeck | Schnelle und grosse Segler, Kunstflug, kleine Re-Zahlen |
| UIUC-Profilsammlung | Michael Selig | Über 1700 Profile aus allen Bereichen |

1. Lade die Profile herunter. Bei den HQ-Profilen steht der Link «Koordinaten» rechts unter «Update 2023». Ein ZIP-Archiv entpackst du zuerst, unter Windows mit Rechtsklick und «Alle extrahieren…», auf dem Mac mit Doppelklick.
2. Klicke unter «Profile» auf «Dateien…». Nimm die .dat-Dateien, auch wenn dasselbe Profil noch in anderen Formaten dabei ist.
3. Liftoff rechnet die Polaren selbst. Danach findest du das Profil in der Suche.

Zeigt der Browser nur Zahlen, statt die Datei zu laden? Dann gehe zurück, klicke mit der rechten Maustaste auf den Link und sichere die verlinkte Datei. Auch eine Datei mit der Endung .dat.txt kannst du importieren.

<a id="edit"></a>
## Profile zeichnen und bearbeiten

«Neu…» beginnt mit einem gewöhnlichen Profil, das du umformst. Bei jedem Profil findest du «Bearbeiten…», «Kopieren…» und «Exportieren…».

- **Koordinaten:** Ziehe die Punkte in der Zeichnung oder tippe die Werte in die Tabelle, in Prozent der Tiefe. Die Reihenfolge ist wichtig: von der Endkante über die Oberseite zur Nase und unten zurück.
- **Polaren:** Wähle links eine Re-Zahl und ändere daneben Auftrieb und Widerstand. Für eine neue Polare tippst du eine Re-Zahl und wählst «Neu».
- **Windkanal:** «Polaren im Windkanal rechnen» ersetzt alle Polaren durch gerechnete. Das ist nötig, wenn du die Kontur änderst.
- **Aus Datei:** liest nur die Koordinaten oder nur die Polaren einer Datei.

Änderst du ein mitgeliefertes Profil, legt Liftoff deine Fassung daneben. Löschst du sie, gilt wieder das Original. Ein Modell enthält seine Profile selbst: Deine Änderung wirkt auf das offene Modell, andere gesicherte Modelle behalten ihre Fassung.

<a id="outline"></a>
## Kontur prüfen

Diesen Hinweis zeigt Liftoff, wenn die Punkte eines Profils beschädigt aussehen, zum Beispiel mit einem Sprung in der Linie. Vergleiche die Zeichnung mit einer anderen Quelle, bevor du danach baust.

<a id="missing"></a>
## Fehlende Profile

Alte Modelle nennen nur den Namen des Profils. Findet Liftoff es nicht, kannst du den Ordner «airfoils» des alten Liftoff wählen oder das Profil durch ein anderes ersetzen.

Bis dahin fehlen Werte, die das Profil brauchen.
