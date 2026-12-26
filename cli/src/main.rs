use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use liftoff_adapters::airfoil_library::{AirfoilLibrary, import_folder};

const USAGE: &str = "\
Usage:
  liftoff airfoils import <folder with .airfoil or .dat files> <library folder>
  liftoff airfoils search <text> <library folder>...
  liftoff --version";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["airfoils", "import", source, library] => {
            import_airfoils(Path::new(source), Path::new(library))
        }
        ["airfoils", "search", text, folders @ ..] if !folders.is_empty() => {
            search_airfoils(text, folders)
        }
        ["--version"] => {
            println!("liftoff {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn import_airfoils(source: &Path, target: &Path) -> Result<(), Box<dyn Error>> {
    let library = AirfoilLibrary::open(&[target])?;
    let report = import_folder(source, &library, target)?;
    println!("{} imported", report.imported.len());
    println!("{} already in the library", report.already_there.len());
    for name in &report.name_taken {
        println!("Not imported, the library has another airfoil with this name: {name}");
    }
    for name in &report.outline_unclear {
        println!("Check the outline: {name}");
    }
    for (path, failure) in &report.failed {
        println!("Not imported: {}: {failure}", path.display());
    }
    if report.failed.is_empty() {
        Ok(())
    } else {
        Err(format!("{} files could not be imported", report.failed.len()).into())
    }
}

fn search_airfoils(text: &str, folders: &[&str]) -> Result<(), Box<dyn Error>> {
    let folders: Vec<&Path> = folders.iter().map(Path::new).collect();
    let library = AirfoilLibrary::open(&folders)?;
    for path in library.unreadable() {
        eprintln!("Cannot read {}", path.display());
    }
    for entry in library.search(text) {
        let description = entry.description.as_deref().unwrap_or_default().trim();
        let warning = if entry.outline_unclear {
            "[check the outline]"
        } else {
            ""
        };
        println!("{}\t{description}\t{warning}", entry.name);
    }
    Ok(())
}
