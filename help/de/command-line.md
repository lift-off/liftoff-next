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
| `liftoff models calculate Modell.liftoff` | berechnet Schwerpunkt, Leistung, Holm und Flächenverbinder |
| `liftoff models plan Modell.liftoff Plan.pdf --language de` | schreibt den Bauplan in Originalgrösse, mit der Endung .dxf für CAD |
| `liftoff airfoils search MH32` | sucht Profile |
| `liftoff airfoils analyze "MH 32" Eigenes.dat` | rechnet Profile im Windkanal und vergleicht sie |
| `liftoff --help` | zeigt alle Befehle und Optionen |

- Mit `--json` kommt das Ergebnis in einer Form, die andere Programme lesen können.
- Im Windkanal wählst du die Re-Zahlen mit `--reynolds 100000,200000`, die Ruhe der Luft mit `--ncrit` und einen Turbulator auf der Oberseite mit `--forced-transition-upper 0.6`, also bei 60 % der Tiefe. Siehe [Windkanal](airfoils.md#wind-tunnel).
- Hat ein Modell mehrere Varianten, wählst du für den Bauplan eine mit `--variant` und ihrem Namen.
- Eigene Profile findet das Programm im Modell selbst. Weitere gibst du mit `--airfoils` und dem Ordner an.
- Eine vorhandene Datei bleibt, wie sie ist, ausser du gibst `--overwrite` an.

<a id="assistants"></a>
## Mit einem Assistenten an Modellen arbeiten

Claude und andere Assistenten, die MCP unterstützen, können Liftoff als Werkzeug benutzen. Du beschreibst dann zum Beispiel ein Modell in Worten, und der Assistent legt es an, lässt Liftoff rechnen und sichert die Datei. Danach öffnest du sie in der App. Er kann auch Profile im Windkanal vergleichen, ein eigenes Profil entwerfen und es im Modell verwenden.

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
