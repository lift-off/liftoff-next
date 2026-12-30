# Command line and assistants

Liftoff comes with a second program that works without a window. It is called **liftoff** and calculates exactly like the app. You only need it to automate your own workflows, or to work on models with an assistant such as Claude.

<a id="where"></a>
## Where the program is

| System | Path |
|---|---|
| macOS | `/Applications/Liftoff.app/Contents/MacOS/liftoff` |
| Windows | `%LOCALAPPDATA%\Liftoff\liftoff.exe` |
| Linux | `/usr/bin/liftoff` |

On Linux the name `liftoff` is enough in the terminal. On macOS and Windows you give the whole path. The program is updated together with the app.

<a id="commands"></a>
## Commands

Instead of Model.liftoff you can also give an old .mdl file.

| Command | What it does |
|---|---|
| `liftoff models create Name Model.liftoff` | makes a new model |
| `liftoff models import Old.mdl Model.liftoff` | brings over a model from the old Liftoff |
| `liftoff models check Model.liftoff` | reports missing airfoils and incomplete data |
| `liftoff models calculate Model.liftoff` | calculates center of gravity, performance, spar and wing joiner, also with a [V-tail](shape.md#v-tail) |
| `liftoff models plan Model.liftoff Plan.pdf` | writes the plan in full size, with the ending .dxf for CAD |
| `liftoff airfoils search MH32` | finds airfoils |
| `liftoff airfoils analyze "MH 32" Own.dat` | calculates airfoils in the wind tunnel and compares them |
| `liftoff airfoils import Source Target` | brings over all airfoils (.airfoil, .koo and .dat) from the folder Source as .liftoff files into the folder Target |
| `liftoff mcp` | starts the server for assistants, the assistant does that by itself |
| `liftoff --help` | shows all commands |
| `liftoff models plan --help` | explains a command with its options, this works for each one |
| `liftoff --version` | shows the version |

<a id="options"></a>
## Options

For almost all commands:

- `--json` gives the result in a form that other programs can read. `airfoils import` and `mcp` do not have it.
- `--overwrite` replaces an existing file, otherwise it stays as it is. This is for `models create`, `import` and `plan`.
- `--airfoils Folder` also uses the airfoils in this folder, and can be repeated. The program finds your own airfoils in the model by itself. `airfoils import` does not have this option.

For `models calculate`:

- `--variant Name` calculates only this variant. The number works too instead of the name.
- `--mode classic` calculates the classic way, `--mode modern` the new way. Otherwise the [calculation mode](calculation.md#mode) of the model counts.

For `models plan`:

- `--variant Name` chooses the variant. Needed if the model has several.
- `--format sheets` writes A4 sheets to glue together, `page` one large page, `airfoilTemplates` airfoil templates and `dxf` a file for CAD. Otherwise the ending decides: .pdf gives one large page, .dxf a file for CAD.
- `--sheeting-mm 1.5` makes the airfoils smaller by the thickness of the sheeting, 0 to 20 mm.
- `--language de` writes the texts in the plan in German, otherwise they are in English.

For `airfoils analyze`, see also [Wind tunnel](airfoils.md#wind-tunnel):

- `--reynolds 100000,200000` sets the Reynolds numbers. Otherwise they are 100000, 200000 and 400000.
- `--ncrit 7` tells how calm the air is, from 0 to 20. Otherwise it is 9, less means more turbulence.
- `--forced-transition-upper 0.6` puts a turbulator on the upper side, here at 60 % of the chord.
- `--forced-transition-lower 0.6` puts it on the lower side.

<a id="assistants"></a>
## Work on models with an assistant

Claude and other assistants that support MCP can use Liftoff as a tool. For example, you describe a model in words, and the assistant creates it, lets Liftoff calculate and saves the file. Then you open it in the app. It can also compare airfoils in the wind tunnel, design an airfoil and use it in the model. It can also design a [V-tail](shape.md#v-tail), if you name the opening angle or let it suggest one.

This is how you connect an assistant:

1. Open the settings in Liftoff and go to "AI".
2. Click "Connect" next to your assistant. This works with Claude, Claude Code, ChatGPT on the computer together with Codex, and Google Antigravity. If you still have Gemini CLI, it appears too.
3. Quit the assistant completely and start it again.

The assistant then also knows your own airfoils. If you moved Liftoff or changed the folder for your airfoils, it says "Connection is outdated". Then "Renew" helps. ChatGPT and Claude in the browser cannot use Liftoff on your computer.

<a id="skill"></a>
## Skill: Design models

The skill is a set of instructions for the assistant. It shows the way from the purpose over airfoil, wing, tail and center of gravity to the spar. You install it in the settings under "AI", for Claude Code, ChatGPT and Antigravity. Connect the assistant too, because it can only calculate with Liftoff.

Then you just write what you want, for example:

- "Design a slope glider with a wingspan of 2 m with Liftoff."
- "Check my model and suggest a better airfoil."

Mostly the assistant then takes the skill by itself. If not, choose "liftoff-design" yourself:

- **Claude Code and Antigravity**: `/liftoff-design`
- **ChatGPT**: type `@` and choose the skill
- **Codex**: `$liftoff-design`

If an update brings a new version, Liftoff asks once whether it should replace the installed one.

<a id="by-hand"></a>
## Connect by hand

You only need this if "Connect" does not work or if you use another assistant. In the Claude app on the computer:

1. Open the settings, then "Developer" and "Edit Config".
2. Add Liftoff to the file: `{"mcpServers": {"liftoff": {"command": "/Applications/Liftoff.app/Contents/MacOS/liftoff", "args": ["mcp"]}}}`
3. Quit Claude completely and start it again.

If the file already has other entries, add only the part with "liftoff". On Windows, write out the path with double backslashes: `C:\\Users\\YourName\\AppData\\Local\\Liftoff\\liftoff.exe`

In Claude Code this is enough: `claude mcp add --scope user liftoff -- /Applications/Liftoff.app/Contents/MacOS/liftoff mcp`

In the ChatGPT app on the computer, open "MCP servers" in the settings and add a server of the type STDIO, with the path of the program and the argument `mcp`. In the command line of Antigravity one command is enough: `agy mcp add liftoff -- /Applications/Liftoff.app/Contents/MacOS/liftoff mcp`

Add your own airfoils with `--airfoils` and the folder after `mcp`.

<a id="careful"></a>
## What to watch out for

> The assistant can read and save models in every place that you can access. It replaces existing files only if it asks for that explicitly. So read what it wants to do before you agree.

Liftoff itself sends nothing to the internet. But the assistant gets the inputs and results of the models it works with.

An assistant can be wrong. Check its designs in the app before you build. The values for spar and wing joiner contain no safety margin, see [Spar](spar.md).
