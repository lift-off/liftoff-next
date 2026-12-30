# Befehlszeile und Assistenten

Liftoff bringt ein zweites Programm mit, das ohne Fenster arbeitet. Es heisst **liftoff** und rechnet genau wie die App. Du brauchst es nur, wenn du eigene Abläufe automatisieren oder mit einem Assistenten wie Claude an Modellen arbeiten willst.

<a id="where"></a>
## Wo das Programm liegt

| System | Pfad |
|---|---|
| macOS | `/Applications/Liftoff.app/Contents/MacOS/liftoff` |
| Windows | `%LOCALAPPDATA%\Liftoff\liftoff.exe` |
| Linux | `/usr/bin/liftoff` |

Unter Linux genügt im Terminal der Name `liftoff`, unter macOS und Windows gibst du den ganzen Pfad an. Das Programm wird zusammen mit der App aktualisiert.

<a id="commands"></a>
## Befehle

Das Programm spricht Englisch. Statt Modell.liftoff kannst du auch eine alte .mdl-Datei angeben.

| Befehl | Was er tut |
|---|---|
| `liftoff models create Name Modell.liftoff` | legt ein neues Modell an |
| `liftoff models import Alt.mdl Modell.liftoff` | übernimmt ein Modell aus dem alten Liftoff |
| `liftoff models check Modell.liftoff` | meldet fehlende Profile und unvollständige Angaben |
| `liftoff models calculate Modell.liftoff` | berechnet Schwerpunkt, Leistung, Holm und Flächenverbinder, auch mit [V-Leitwerk](shape.md#v-tail) |
| `liftoff models plan Modell.liftoff Plan.pdf --language de` | schreibt den Bauplan in Originalgrösse, mit der Endung .dxf für CAD |
| `liftoff airfoils search MH32` | sucht Profile |
| `liftoff airfoils analyze "MH 32" Eigenes.dat` | rechnet Profile im Windkanal und vergleicht sie |
| `liftoff airfoils import Quelle Ziel` | übernimmt alle Profile (.airfoil, .koo und .dat) aus dem Ordner Quelle als .liftoff-Dateien in den Ordner Ziel |
| `liftoff mcp` | startet den Server für Assistenten, das macht der Assistent selbst |
| `liftoff --help` | zeigt alle Befehle |
| `liftoff models plan --help` | erklärt einen Befehl mit seinen Optionen, das geht bei jedem |
| `liftoff --version` | zeigt die Version |

<a id="options"></a>
## Optionen

Bei fast allen Befehlen:

- `--json` gibt das Ergebnis so aus, dass andere Programme es lesen können. Das geht nicht bei `airfoils import` und `mcp`.
- `--overwrite` ersetzt eine vorhandene Datei, sonst bleibt sie, wie sie ist. Das gilt für `models create`, `import` und `plan`.
- `--airfoils Ordner` benutzt auch die Profile in diesem Ordner, mehrmals möglich. Eigene Profile im Modell findet das Programm selbst. Bei `airfoils import` gibt es die Option nicht.

Bei `models calculate`:

- `--variant Name` rechnet nur diese Variante. Statt des Namens geht auch die Nummer.
- `--mode classic` rechnet klassisch, `--mode modern` neu. Sonst gilt der [Rechenmodus](calculation.md#mode) des Modells.

Bei `models plan`:

- `--variant Name` wählt die Variante. Nötig, wenn das Modell mehrere hat.
- `--format sheets` schreibt A4-Blätter zum Zusammenkleben, `page` eine grosse Seite, `airfoilTemplates` Profilschablonen und `dxf` eine Datei für CAD. Sonst entscheidet die Endung: .pdf gibt eine grosse Seite, .dxf eine Datei für CAD.
- `--sheeting-mm 1.5` macht die Profile um die Dicke der Beplankung kleiner, 0 bis 20 mm.
- `--language de` schreibt die Texte im Bauplan auf Deutsch, sonst sind sie auf Englisch.

Bei `airfoils analyze`, siehe auch [Windkanal](airfoils.md#wind-tunnel):

- `--reynolds 100000,200000` bestimmt die Re-Zahlen. Sonst sind es 100000, 200000 und 400000.
- `--ncrit 7` sagt, wie ruhig die Luft ist, von 0 bis 20. Sonst gilt 9, weniger heisst unruhiger.
- `--forced-transition-upper 0.6` setzt einen Turbulator auf die Oberseite, hier bei 60 % der Tiefe.
- `--forced-transition-lower 0.6` setzt ihn auf die Unterseite.

<a id="assistants"></a>
## Mit einem Assistenten an Modellen arbeiten

Claude und andere Assistenten, die MCP unterstützen, können Liftoff als Werkzeug benutzen. Du beschreibst dann zum Beispiel ein Modell in Worten, und der Assistent legt es an, lässt Liftoff rechnen und sichert die Datei. Danach öffnest du sie in der App. Er kann auch Profile im Windkanal vergleichen, ein eigenes Profil entwerfen und es im Modell verwenden. Auch ein [V-Leitwerk](shape.md#v-tail) kann er auslegen, wenn du den Öffnungswinkel nennst oder ihn vorschlagen lässt.

So verbindest du einen Assistenten:

1. Öffne in Liftoff die Einstellungen und dort «KI».
2. Klicke bei deinem Assistenten auf «Verbinden». Das geht mit Claude, Claude Code, ChatGPT auf dem Computer samt Codex und Google Antigravity. Hast du noch Gemini CLI, erscheint es auch.
3. Beende den Assistenten ganz und starte ihn neu.

Der Assistent kennt dann auch deine eigenen Profile. Hast du Liftoff verschoben oder den Ordner für deine Profile gewechselt, steht dort «Verbindung ist veraltet». Dann hilft «Erneuern». ChatGPT und Claude im Browser können Liftoff auf deinem Computer nicht benutzen.

<a id="skill"></a>
## Skill: Modelle auslegen

Der Skill ist eine Anleitung für den Assistenten. Sie zeigt ihm den Weg vom Einsatzzweck über Profil, Flügel, Leitwerk und Schwerpunkt bis zum Holm. Du installierst ihn in den Einstellungen unter «KI», für Claude Code, ChatGPT und Antigravity. Verbinde den Assistenten auch, denn rechnen kann er nur mit Liftoff.

Danach schreibst du einfach, was du willst, zum Beispiel:

- «Entwirf mir mit Liftoff einen Hangsegler mit 2 m Spannweite.»
- «Prüfe mein Modell und schlage ein besseres Profil vor.»

Meistens nimmt der Assistent den Skill dann von selbst. Sonst wählst du «liftoff-design» gezielt aus:

- **Claude Code und Antigravity**: `/liftoff-design`
- **ChatGPT**: `@` tippen und den Skill auswählen
- **Codex**: `$liftoff-design`

Bringt ein Update eine neue Fassung mit, fragt Liftoff einmal, ob sie die installierte ersetzen soll.

<a id="by-hand"></a>
## Von Hand verbinden

Das brauchst du nur, wenn «Verbinden» nicht klappt oder du einen anderen Assistenten benutzt. In der App Claude auf dem Computer:

1. Öffne die Einstellungen, dann «Entwickler» und «Konfiguration bearbeiten».
2. Trage Liftoff in die Datei ein: `{"mcpServers": {"liftoff": {"command": "/Applications/Liftoff.app/Contents/MacOS/liftoff", "args": ["mcp"]}}}`
3. Beende Claude ganz und starte es neu.

Stehen in der Datei schon andere Einträge, ergänze nur den Teil mit «liftoff». Unter Windows schreibst du den Pfad ausgeschrieben und mit doppelten Schrägstrichen: `C:\\Users\\DeinName\\AppData\\Local\\Liftoff\\liftoff.exe`

In Claude Code genügt: `claude mcp add --scope user liftoff -- /Applications/Liftoff.app/Contents/MacOS/liftoff mcp`

In ChatGPT auf dem Computer fügst du in den Einstellungen unter «MCP-Server» einen Server vom Typ STDIO hinzu, mit dem Pfad des Programms und dem Argument `mcp`. In der Befehlszeile von Antigravity genügt: `agy mcp add liftoff -- /Applications/Liftoff.app/Contents/MacOS/liftoff mcp`

Eigene Profile kommen mit `--airfoils` und dem Ordner nach `mcp` dazu.

<a id="careful"></a>
## Worauf du achten solltest

> Der Assistent kann Modelle an jedem Ort lesen und sichern, auf den du Zugriff hast. Vorhandene Dateien ersetzt er nur, wenn er das ausdrücklich verlangt. Lies darum, was er tun will, bevor du zustimmst.

Liftoff selbst schickt nichts ins Internet. Der Assistent bekommt aber die Angaben und Ergebnisse der Modelle, mit denen er arbeitet.

Ein Assistent kann sich irren. Prüfe seine Entwürfe in der App, bevor du baust. Die Werte für Holm und Flächenverbinder enthalten keine Sicherheitsreserve, siehe [Holm](spar.md).
