//! Finds the airfoils that ship with the app.

use std::env;
use std::error::Error;
use std::path::{Path, PathBuf};

use liftoff_adapters::airfoil_library::AirfoilLibrary;

/// The shipped airfoils and the ones in `own`. An own one wins.
pub fn open(own: &[PathBuf]) -> Result<AirfoilLibrary, Box<dyn Error>> {
    if let Some(folder) = own.iter().find(|folder| !folder.is_dir()) {
        return Err(format!("There is no folder {}", folder.display()).into());
    }
    let shipped = shipped_folder();
    let folders = shipped.iter().chain(own).map(PathBuf::as_path);
    Ok(AirfoilLibrary::open(&folders.collect::<Vec<_>>())?)
}

fn shipped_folder() -> Option<PathBuf> {
    // The command can be a link to the program inside the app.
    let program = env::current_exe().ok()?.canonicalize().ok()?;
    let installed = places_beside(program.parent()?);
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/airfoils");
    let is_development = cfg!(debug_assertions).then_some(source);
    let mut places = installed.into_iter().chain(is_development);
    places.find(|folder| folder.is_dir())
}

/// Where Tauri puts the resources on Windows, macOS and Linux.
fn places_beside(program_folder: &Path) -> [PathBuf; 3] {
    [
        "airfoils",
        "../Resources/airfoils",
        "../lib/Liftoff/airfoils",
    ]
    .map(|place| program_folder.join(place))
}
