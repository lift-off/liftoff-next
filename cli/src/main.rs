mod airfoils;
mod arguments;
mod library;
mod mcp;
mod models;
mod text;

use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use liftoff_adapters::airfoil_library::AirfoilLibrary;
use liftoff_use_cases::plan::PlanLanguage;
use serde::Serialize;

use crate::airfoils::Conditions;
use crate::arguments::{Arguments, UsageError};
use crate::models::{Model, PlanOptions, Result, choice};

const USAGE: &str = "\
Usage:
  liftoff models create <name> <new .liftoff file>
  liftoff models import <old .mdl file> <new .liftoff file>
  liftoff models check <model>
  liftoff models calculate <model> [--variant <name>] [--mode modern|classic]
  liftoff models plan <model> <new .pdf or .dxf file> [--variant <name>]
      [--format page|sheets|airfoilTemplates|dxf] [--sheeting-mm <0 to 20>] [--language de|en]
  liftoff airfoils search <text> [<folder>...]
  liftoff airfoils analyze <name or .dat, .koo or .airfoil file>... [--reynolds <number>,...]
      [--ncrit <0 to 20>] [--forced-transition-upper <0 to 1>] [--forced-transition-lower <0 to 1>]
  liftoff airfoils import <folder with .airfoil or .dat files> <folder for the airfoils>
  liftoff mcp
  liftoff --version

A model is a .liftoff file or an old .mdl file.

Options:
  --json               The result as JSON
  --overwrite          Replaces a file that exists already
  --airfoils <folder>  Also uses the airfoils in this folder. Can be repeated
  --variant <name>     The name of a variant or its number, starting at 1";

/// A command that ran, but whose answer is no.
struct Answer {
    text: String,
    is_good: bool,
}

impl From<String> for Answer {
    fn from(text: String) -> Self {
        Self {
            text,
            is_good: true,
        }
    }
}

fn main() -> ExitCode {
    let given: Vec<String> = std::env::args().skip(1).collect();
    match run(given) {
        Ok(answer) => match io::stdout().write_all(answer.text.as_bytes()) {
            // The reader, such as `head`, has seen enough.
            Err(error) if error.kind() != ErrorKind::BrokenPipe => {
                eprintln!("Error: {error}");
                ExitCode::FAILURE
            }
            _ if answer.is_good => ExitCode::SUCCESS,
            _ => ExitCode::FAILURE,
        },
        Err(error) if error.is::<UsageError>() => {
            eprintln!("{error}\n\n{USAGE}");
            ExitCode::from(2)
        }
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(given: Vec<String>) -> Result<Answer> {
    if let [only] = &given[..] {
        match only.as_str() {
            "--version" => return Ok(format!("liftoff {}\n", env!("CARGO_PKG_VERSION")).into()),
            "--help" | "-h" | "help" => return Ok(format!("{USAGE}\n").into()),
            _ => {}
        }
    }
    let arguments = Arguments::parse(given)?;
    let words: Vec<&str> = arguments.words.iter().map(String::as_str).collect();
    let allow = |options: &[&str]| arguments.allow(options);
    let is_json = arguments.has("--json");
    let overwrite = arguments.has("--overwrite");
    let library = || open_library(&arguments);

    match words[..] {
        ["models", "create", name, path] => {
            allow(&["--json", "--overwrite", "--airfoils"])?;
            let library = library()?;
            save(Model::new(name), path, &library, overwrite, is_json)
        }
        ["models", "import", old, path] => {
            allow(&["--json", "--overwrite", "--airfoils"])?;
            let library = library()?;
            let model = Model::read(Path::new(old), &library)?;
            save(model, path, &library, overwrite, is_json)
        }
        ["models", "check", path] => {
            allow(&["--json", "--airfoils"])?;
            let library = library()?;
            let check = Model::read(Path::new(path), &library)?.check(&library);
            Ok(Answer {
                is_good: check.is_ok,
                text: output(is_json, &check, text::check)?,
            })
        }
        ["models", "calculate", path] => {
            allow(&["--json", "--airfoils", "--variant", "--mode"])?;
            let mode = arguments
                .value("--mode")
                .map(option("--mode"))
                .transpose()?;
            let library = library()?;
            let model = Model::read(Path::new(path), &library)?;
            let result = model.calculate(&library, arguments.value("--variant"), mode)?;
            Ok(output(is_json, &result, text::calculation)?.into())
        }
        ["models", "plan", path, target] => {
            allow(&[
                "--json",
                "--overwrite",
                "--airfoils",
                "--variant",
                "--format",
                "--sheeting-mm",
                "--language",
            ])?;
            let options = plan_options(&arguments)?;
            let library = library()?;
            let model = Model::read(Path::new(path), &library)?;
            model.save_plan(&library, Path::new(target), &options, overwrite)?;
            let saved = Saved { path: target };
            Ok(output(is_json, &saved, |saved| format!("Saved {}\n", saved.path))?.into())
        }
        ["airfoils", "import", source, folder] => {
            allow(&[])?;
            airfoils::import(Path::new(source), Path::new(folder))
        }
        ["airfoils", "search", text, ref folders @ ..] => {
            allow(&["--json", "--airfoils"])?;
            let library = if folders.is_empty() {
                library()?
            } else {
                let folders: Vec<&Path> = folders.iter().map(Path::new).collect();
                AirfoilLibrary::open(&folders)?
            };
            for path in library.unreadable() {
                eprintln!("Cannot read {}", path.display());
            }
            let found = airfoils::search(&library, text);
            Ok(output(is_json, &found, |found| airfoils::list(found))?.into())
        }
        ["airfoils", "analyze", ref names @ ..] if !names.is_empty() => {
            allow(&[
                "--json",
                "--airfoils",
                "--reynolds",
                "--ncrit",
                "--forced-transition-upper",
                "--forced-transition-lower",
            ])?;
            let conditions = conditions(&arguments)?;
            let library = library()?;
            let airfoils = names
                .iter()
                .map(|name| airfoils::named_or_file(name, &library));
            let analysis = airfoils::analyze(airfoils.collect::<Result<_>>()?, conditions)?;
            Ok(output(is_json, &analysis, text::analysis)?.into())
        }
        ["mcp"] => {
            allow(&["--airfoils"])?;
            // An own folder can be missing for a while, for example in a cloud.
            let (own, missing): (Vec<_>, Vec<_>) =
                own_folders(&arguments).partition(|folder| folder.is_dir());
            for folder in missing {
                eprintln!("There is no folder {}", folder.display());
            }
            mcp::serve(library::open(&own)?)?;
            Ok(String::new().into())
        }
        [] => Err(UsageError("A command is missing".to_owned()).into()),
        _ => Err(UsageError(format!("Unknown command: {}", words.join(" "))).into()),
    }
}

#[derive(Serialize)]
struct Saved<'a> {
    path: &'a str,
}

fn open_library(arguments: &Arguments) -> Result<AirfoilLibrary> {
    library::open(&own_folders(arguments).collect::<Vec<_>>())
}

fn own_folders(arguments: &Arguments) -> impl Iterator<Item = PathBuf> {
    arguments.values("--airfoils").map(PathBuf::from)
}

fn save(
    mut model: Model,
    path: &str,
    library: &AirfoilLibrary,
    overwrite: bool,
    is_json: bool,
) -> Result<Answer> {
    model.save(Path::new(path), library, overwrite)?;
    let view = model.view(library);
    let text = output(is_json, &view, |view| {
        let mut lines = vec![format!("Saved {path}")];
        lines.extend(view.notes.iter().map(text::note));
        let missing = view.missing_airfoils.iter();
        lines.extend(missing.map(|name| format!("Nobody has the airfoil \"{name}\"")));
        lines.join("\n") + "\n"
    })?;
    Ok(text.into())
}

fn plan_options(arguments: &Arguments) -> Result<PlanOptions> {
    let sheeting_mm = arguments.value("--sheeting-mm").unwrap_or("0").parse();
    let sheeting_mm = sheeting_mm.map_err(|_| UsageError("--sheeting-mm is no number".into()))?;
    let format = arguments.value("--format").map(option("--format"));
    let language = arguments.value("--language").map(option("--language"));
    Ok(PlanOptions {
        format: format.transpose()?,
        sheeting_mm,
        language: language.transpose()?.unwrap_or(PlanLanguage::English),
        variant: arguments.value("--variant").map(str::to_owned),
    })
}

fn conditions(arguments: &Arguments) -> Result<Conditions> {
    let number = |name: &str| -> Result<Option<f64>> {
        arguments
            .value(name)
            .map(|v| parse_number(name, v))
            .transpose()
    };
    let reynolds = arguments.values("--reynolds").flat_map(|v| v.split(','));
    let reynolds = reynolds.map(|value| parse_number("--reynolds", value.trim()));
    Ok(Conditions {
        reynolds: reynolds.collect::<Result<_>>()?,
        critical_amplification: number("--ncrit")?,
        forced_transition_upper: number("--forced-transition-upper")?,
        forced_transition_lower: number("--forced-transition-lower")?,
    })
}

fn parse_number(name: &str, value: &str) -> Result<f64> {
    let number = value.parse();
    Ok(number.map_err(|_| UsageError(format!("{name} cannot be \"{value}\"")))?)
}

fn option<T: for<'a> serde::Deserialize<'a>>(name: &str) -> impl Fn(&str) -> Result<T> {
    move |value| {
        let problem = |_| UsageError(format!("{name} cannot be \"{value}\"")).into();
        choice(value).map_err(problem)
    }
}

fn output<T: Serialize>(is_json: bool, result: &T, text: impl Fn(&T) -> String) -> Result<String> {
    if is_json {
        Ok(serde_json::to_string_pretty(result)? + "\n")
    } else {
        Ok(text(result))
    }
}
