//! The commands with their inputs and options, for the help and for checking what the user typed.

use std::fmt::Write;

pub struct Command {
    pub name: &'static str,
    inputs: &'static str,
    summary: &'static str,
    details: &'static str,
    pub options: &'static [CommandOption],
}

#[derive(Clone, Copy)]
pub struct CommandOption {
    pub name: &'static str,
    /// What follows the option. Empty if nothing does.
    pub value: &'static str,
    text: &'static str,
}

const fn option(name: &'static str, value: &'static str, text: &'static str) -> CommandOption {
    CommandOption { name, value, text }
}

const JSON: CommandOption = option("--json", "", "Gives the result as JSON");
const OVERWRITE: CommandOption = option("--overwrite", "", "Replaces a file that exists already");
const AIRFOILS: CommandOption = option(
    "--airfoils",
    "<folder>",
    "Also uses the airfoils in this folder. Can be repeated",
);
const MODEL: &str = "A model is a .liftoff file or an old .mdl file.";

pub const COMMANDS: [Command; 9] = [
    Command {
        name: "models create",
        inputs: "<name> <new .liftoff file>",
        summary: "Makes a new model",
        details: "It starts with a simple wing that you can change in the app.",
        options: &[JSON, OVERWRITE, AIRFOILS],
    },
    Command {
        name: "models import",
        inputs: "<old .mdl file> <new .liftoff file>",
        summary: "Brings over a model from the old Liftoff",
        details: "The old file stays as it is.",
        options: &[JSON, OVERWRITE, AIRFOILS],
    },
    Command {
        name: "models check",
        inputs: "<model>",
        summary: "Reports missing airfoils and incomplete data",
        details: "A model is a .liftoff file or an old .mdl file. The exit code is 1 if there is a problem.",
        options: &[JSON, AIRFOILS],
    },
    Command {
        name: "models calculate",
        inputs: "<model>",
        summary: "Calculates center of gravity, performance, spar and wing joiner",
        details: MODEL,
        options: &[
            option(
                "--variant",
                "<name>",
                "Only this variant. Its name or its number, starting at 1",
            ),
            option(
                "--mode",
                "modern|classic",
                "The calculation mode. Without it, the one of the model counts",
            ),
            JSON,
            AIRFOILS,
        ],
    },
    Command {
        name: "models plan",
        inputs: "<model> <new .pdf or .dxf file>",
        summary: "Writes the plan in full size",
        details: MODEL,
        options: &[
            option(
                "--variant",
                "<name>",
                "The name of the variant or its number, starting at 1. Needed if there are several",
            ),
            option(
                "--format",
                "page|sheets|airfoilTemplates|dxf",
                "One large page, A4 sheets to glue together, airfoil templates or DXF for CAD.\n\
                 Without it, .pdf means page and .dxf means dxf",
            ),
            option(
                "--sheeting-mm",
                "<0 to 20>",
                "Makes the airfoils smaller by the thickness of the sheeting. Usually 0",
            ),
            option(
                "--language",
                "de|en",
                "The language of the texts in the plan. Usually en",
            ),
            JSON,
            OVERWRITE,
            AIRFOILS,
        ],
    },
    Command {
        name: "airfoils search",
        inputs: "<text> [<folder>...]",
        summary: "Finds airfoils",
        details: "With folders, it only searches there and not in the library of Liftoff.",
        options: &[JSON, AIRFOILS],
    },
    Command {
        name: "airfoils analyze",
        inputs: "<name or .dat, .koo or .airfoil file>...",
        summary: "Calculates airfoils in the wind tunnel and compares them",
        details: "All airfoils get the same conditions.",
        options: &[
            option(
                "--reynolds",
                "<number>,...",
                "The Reynolds numbers. Usually 100000,200000,400000",
            ),
            option(
                "--ncrit",
                "<0 to 20>",
                "How calm the air is. Usually 9, less means more turbulence",
            ),
            option(
                "--forced-transition-upper",
                "<0 to 1>",
                "A turbulator on the upper side, as a part of the chord. 0.6 is at 60 %",
            ),
            option(
                "--forced-transition-lower",
                "<0 to 1>",
                "The same on the lower side",
            ),
            JSON,
            AIRFOILS,
        ],
    },
    Command {
        name: "airfoils import",
        inputs: "<folder with .airfoil, .koo or .dat files> <folder for the airfoils>",
        summary: "Converts airfoils to .liftoff files",
        details: "Use the second folder with --airfoils, or choose it in the settings of the app.\n\
                  Airfoils that are there already are left out.",
        options: &[],
    },
    Command {
        name: "mcp",
        inputs: "",
        summary: "Starts the server for assistants such as Claude",
        details: "The assistant starts it by itself. It talks over standard input and output.",
        options: &[AIRFOILS],
    },
];

impl Command {
    fn words(&self) -> impl Iterator<Item = &str> {
        self.name.split(' ')
    }

    fn help(&self) -> String {
        let mut text = format!("{}\n\nUsage:\n  liftoff {}", self.summary, self.name);
        for part in [
            self.inputs,
            if self.options.is_empty() {
                ""
            } else {
                "[options]"
            },
        ] {
            if !part.is_empty() {
                text += " ";
                text += part;
            }
        }
        text += "\n\n";
        text += self.details;
        text += "\n";
        if !self.options.is_empty() {
            text += "\nOptions:\n";
            for option in self.options {
                let name = format!("{} {}", option.name, option.value);
                let explanation = option.text.replace('\n', "\n      ");
                let _ = writeln!(text, "  {}\n      {explanation}", name.trim_end());
            }
        }
        text
    }
}

/// The command at the start of `words`.
pub fn find<S: AsRef<str>>(words: &[S]) -> Option<&'static Command> {
    COMMANDS.iter().find(|command| {
        let given = words
            .iter()
            .map(AsRef::as_ref)
            .take(command.words().count());
        given.eq(command.words())
    })
}

/// Whether the option exists for any command.
pub fn find_option(name: &str) -> Option<&'static CommandOption> {
    let mut options = COMMANDS.iter().flat_map(|command| command.options);
    options.find(|option| option.name == name)
}

/// True for `--help` anywhere before `--`, and for the word `help` at the start.
pub fn is_wanted(given: &[String]) -> bool {
    let before_words = given.iter().take_while(|argument| *argument != "--");
    given.first().is_some_and(|first| first == "help")
        || before_words
            .into_iter()
            .any(|argument| argument == "--help" || argument == "-h")
}

/// About the command in `given`, otherwise about all commands that start with the same word.
pub fn text(given: &[String]) -> String {
    let words = given.iter().filter(|argument| !argument.starts_with('-'));
    let words: Vec<&String> = words.skip_while(|word| *word == "help").collect();
    if let Some(command) = find(&words) {
        return command.help();
    }
    let is_in_group = |command: &&Command| {
        words
            .first()
            .is_some_and(|word| command.words().next() == Some(word))
    };
    let group: Vec<&Command> = COMMANDS.iter().filter(is_in_group).collect();
    let listed = match group.is_empty() {
        true => COMMANDS.iter().collect(),
        false => group,
    };
    let mut text = "Usage:\n  liftoff <command> [options]\n\nCommands:\n".to_owned();
    for command in listed {
        let _ = writeln!(text, "  {:<18}{}", command.name, command.summary);
    }
    text + "\nliftoff <command> --help shows the inputs and options of a command.\n\
            liftoff --version shows the version.\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn help(line: &str) -> String {
        let given: Vec<String> = line.split(' ').map(str::to_owned).collect();
        assert!(is_wanted(&given), "{line}");
        text(&given)
    }

    #[test]
    fn every_command_has_its_own_help() {
        for command in &COMMANDS {
            let expected = command.help();
            assert_eq!(help(&format!("{} --help", command.name)), expected);
            assert_eq!(
                help(&format!("{} a.liftoff --json -h", command.name)),
                expected
            );
            assert_eq!(help(&format!("help {}", command.name)), expected);
        }
    }

    #[test]
    fn without_a_command_the_help_lists_them() {
        assert!(help("--help").contains("models plan") && help("help").contains("mcp"));
        let group = help("models --help");
        assert!(group.contains("models plan") && !group.contains("airfoils search"));
        assert_eq!(help("fly --help"), help("--help"));
    }

    #[test]
    fn after_two_dashes_help_is_a_name() {
        let given = ["airfoils", "search", "--", "--help"].map(str::to_owned);
        assert!(!is_wanted(&given));
    }

    #[test]
    fn the_help_pages_name_every_command_and_option() {
        for page in [
            include_str!("../../../help/de/command-line.md"),
            include_str!("../../../help/en/command-line.md"),
        ] {
            for command in &COMMANDS {
                assert!(
                    page.contains(&format!("`liftoff {}", command.name)),
                    "{}",
                    command.name
                );
                for option in command.options {
                    assert!(
                        page.contains(&format!("\n- `{}", option.name)),
                        "{}",
                        option.name
                    );
                }
            }
        }
    }
}
