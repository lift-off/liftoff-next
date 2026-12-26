//! What the UI can call. Commands with a file dialog are async, because a dialog must not block
//! the main thread.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use liftoff_adapters::liftoff_file::{HorizontalTail, Section, Variant};
use liftoff_core::units::Millimeters;
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::{DialogExt, FilePath};

use crate::airfoils::{self, AirfoilDetails, AirfoilSearch, ThicknessRange};
use crate::calculation::{self, DesignResult};
use crate::documents::{
    AirfoilSource, DocumentId, Documents, FileProblem, MODEL_EXTENSION, OLD_MODEL_EXTENSION,
    OpenModel,
};
use crate::{menu, panel_break, samples, wind_tunnel};

pub struct AppState {
    documents: Mutex<Documents>,
    /// Chosen by the user since the start.
    airfoil_folders: Mutex<Vec<PathBuf>>,
}

impl AppState {
    pub fn new(documents: Documents) -> Self {
        Self {
            documents: Mutex::new(documents),
            airfoil_folders: Mutex::default(),
        }
    }

    fn documents(&self) -> MutexGuard<'_, Documents> {
        lock(&self.documents)
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedFile {
    file_name: String,
    problem: FileProblem,
}

#[derive(Default, Serialize)]
pub struct OpenedFiles {
    models: Vec<OpenModel>,
    failed: Vec<FailedFile>,
}

/// Opens all samples, or only the one with the given name.
#[tauri::command]
pub fn open_samples(state: State<AppState>, name: Option<String>) -> Vec<OpenModel> {
    let mut documents = state.documents();
    let files = samples::files().into_iter();
    let wanted = files.filter(|file| name.as_ref().is_none_or(|name| *name == file.name));
    wanted.map(|file| documents.open_sample(file)).collect()
}

/// Finds airfoils of the model and of the library. An empty text finds all.
#[tauri::command(async)]
pub fn search_airfoils(
    state: State<AppState>,
    id: DocumentId,
    variants: Vec<Variant>,
    text: String,
    thickness: ThicknessRange,
) -> Option<AirfoilSearch> {
    let documents = state.documents();
    documents.search_airfoils(id, &variants, &text, thickness)
}

/// `chord_mm` is for the speeds that belong to the Reynolds numbers.
#[tauri::command(async)]
pub fn airfoil_details(
    state: State<AppState>,
    id: DocumentId,
    name: String,
    chord_mm: f64,
) -> Option<AirfoilDetails> {
    let airfoil = state.documents().airfoil(id, &name)?;
    Some(airfoils::details(&name, &airfoil, Millimeters(chord_mm)))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AirfoilImport {
    imported: Vec<String>,
    already_there: Vec<String>,
    /// The library has another airfoil with this name.
    name_taken: Vec<String>,
    outline_unclear: Vec<String>,
    /// File names.
    failed: Vec<String>,
}

/// Lets the user choose `.airfoil` and `.dat` files, or a folder with such files. `None` if the
/// user cancels.
#[tauri::command(async)]
pub fn import_airfoils(
    app: AppHandle,
    state: State<AppState>,
    from_folder: bool,
) -> Result<Option<AirfoilImport>, FileProblem> {
    let dialog = app.dialog().file();
    let source = if from_folder {
        let folder = dialog.blocking_pick_folder().and_then(to_path);
        folder.map(AirfoilSource::Folder)
    } else {
        // Some systems tell upper and lower case apart.
        let extensions = ["dat", "airfoil", "DAT", "AIRFOIL"];
        let paths = dialog.add_filter("Airfoil", &extensions);
        let paths = paths.blocking_pick_files();
        paths.map(|p| AirfoilSource::Files(p.into_iter().filter_map(to_path).collect()))
    };
    let Some(source) = source else {
        return Ok(None);
    };
    let report = state.documents().import_airfoils(&source)?;
    let failed = report.failed.iter().map(|(path, _)| file_name(path));
    Ok(Some(AirfoilImport {
        failed: failed.collect(),
        imported: report.imported,
        already_there: report.already_there,
        name_taken: report.name_taken,
        outline_unclear: report.outline_unclear,
    }))
}

/// Computes the polars of an airfoil that has none and stores them. False if there is no useful
/// result.
#[tauri::command(async)]
pub fn compute_polars(
    state: State<AppState>,
    id: DocumentId,
    name: String,
) -> Result<bool, FileProblem> {
    let Some(airfoil) = state.documents().airfoil(id, &name) else {
        return Ok(false);
    };
    if !airfoil.polars.is_empty() {
        return Ok(true);
    }
    // Without the lock, so that the rest of the app stays usable.
    let polars = wind_tunnel::polars(&airfoil.coordinates);
    if polars.is_empty() {
        return Ok(false);
    }
    let stored = state.documents().add_polars(&name, &polars);
    stored.map(|()| true).map_err(|_| FileProblem::Inaccessible)
}

/// The open models after a change of the library.
#[tauri::command]
pub fn reload_models(state: State<AppState>, ids: Vec<DocumentId>) -> Vec<OpenModel> {
    let documents = state.documents();
    ids.into_iter()
        .filter_map(|id| documents.view(id))
        .collect()
}

/// Copyright notices and licenses that the app has to show.
#[tauri::command]
pub fn notices() -> [&'static str; 3] {
    [
        include_str!("../../../../NOTICE"),
        include_str!("../../../../airfoil-analysis/LICENSE-NeuralFoil.txt"),
        include_str!("../THIRD-PARTY.txt"),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_licenses_belong_to_the_libraries_in_use() {
        let lock = include_str!("../../../../Cargo.lock");
        let libraries = include_str!("../THIRD-PARTY.txt")
            .lines()
            .filter(|line| line.contains("), http"));
        let mut count = 0;
        for library in libraries {
            let mut words = library.split(' ');
            let (name, version) = (words.next().unwrap(), words.next().unwrap());
            assert!(
                lock.contains(&format!("name = \"{name}\"\nversion = \"{version}\"")),
                "{library} is out of date, run tools/licenses/build_third_party.py"
            );
            count += 1;
        }
        assert!(count > 200);
    }
}

/// Lets the user choose models. Empty if the user cancels.
#[tauri::command(async)]
pub fn open_files(app: AppHandle, state: State<AppState>, only_old: bool) -> OpenedFiles {
    let extensions: &[&str] = if only_old {
        &[OLD_MODEL_EXTENSION]
    } else {
        &[MODEL_EXTENSION, OLD_MODEL_EXTENSION]
    };
    let dialog = app.dialog().file().add_filter("Liftoff", extensions);
    let paths = dialog.blocking_pick_files().unwrap_or_default();
    let folders = lock(&state.airfoil_folders).clone();

    let mut opened = OpenedFiles::default();
    for path in paths.into_iter().filter_map(to_path) {
        match state.documents().open(&path, &folders) {
            Ok(model) => opened.models.push(model),
            Err(problem) => opened.failed.push(FailedFile {
                file_name: file_name(&path),
                problem,
            }),
        }
    }
    opened
}

/// Lets the user choose the airfoil folder of the old Liftoff and looks for the missing airfoils
/// there. `None` if the user cancels.
#[tauri::command(async)]
pub fn find_airfoils(
    app: AppHandle,
    state: State<AppState>,
    ids: Vec<DocumentId>,
) -> Option<Vec<OpenModel>> {
    let folder = to_path(app.dialog().file().blocking_pick_folder()?)?;
    lock(&state.airfoil_folders).push(folder.clone());
    let mut documents = state.documents();
    let models = ids.into_iter();
    Some(
        models
            .filter_map(|id| documents.add_airfoils_from(id, &folder))
            .collect(),
    )
}

/// Saves the model. Asks for the place if it has none or if `is_copy` is set. `None` if the user
/// cancels.
#[tauri::command(async)]
pub fn save_model(
    app: AppHandle,
    state: State<AppState>,
    id: DocumentId,
    variants: Vec<Variant>,
    is_copy: bool,
    may_overwrite_changes: bool,
) -> Result<Option<OpenModel>, FileProblem> {
    let known = state.documents().path(id).map(Path::to_owned);
    let (path, may_overwrite_changes) = match known {
        Some(path) if !is_copy => (path, may_overwrite_changes),
        _ => match ask_for_place(&app, &state, id) {
            // The dialog already asked about replacing the file.
            Some(path) => (path, true),
            None => return Ok(None),
        },
    };
    let mut documents = state.documents();
    let result = documents.save(id, variants, &path, may_overwrite_changes);
    result.map(Some)
}

fn ask_for_place(app: &AppHandle, state: &AppState, id: DocumentId) -> Option<PathBuf> {
    let (folder, name) = state.documents().suggested_place(id)?;
    loop {
        let mut dialog = app
            .dialog()
            .file()
            .add_filter("Liftoff", &[MODEL_EXTENSION])
            .set_file_name(&name);
        if let Some(folder) = &folder {
            dialog = dialog.set_directory(folder);
        }
        let path = to_path(dialog.blocking_save_file()?)?;
        if path.extension().is_some_and(|e| e == MODEL_EXTENSION) {
            return Some(path);
        }
        // The dialog asked about replacing the name without the extension, not about this one.
        let mut complete = path.into_os_string();
        complete.push(format!(".{MODEL_EXTENSION}"));
        let complete = PathBuf::from(complete);
        if !complete.exists() {
            return Some(complete);
        }
    }
}

#[tauri::command]
pub fn close_model(state: State<AppState>, id: DocumentId) {
    state.documents().close(id);
}

#[tauri::command]
pub fn design_model(state: State<AppState>, id: DocumentId, variant: Variant) -> DesignResult {
    let mut documents = state.documents();
    let airfoils = documents.characteristics(id, &variant);
    airfoils.map_or_else(DesignResult::default, |airfoils| {
        calculation::design_model(&variant, airfoils)
    })
}

/// The points of an airfoil with the chord 1, from the trailing edge over the upper side.
#[tauri::command]
pub fn airfoil_outline(
    state: State<AppState>,
    id: DocumentId,
    name: String,
) -> Option<Vec<[f64; 2]>> {
    let airfoil = state.documents().airfoil(id, &name)?;
    Some(airfoil.coordinates)
}

#[tauri::command]
pub fn suggested_tail(
    state: State<AppState>,
    id: DocumentId,
    variant: Variant,
) -> Option<HorizontalTail> {
    let mut documents = state.documents();
    calculation::suggested_tail(&variant, documents.characteristics(id, &variant)?)
}

#[tauri::command]
pub fn insert_panel_break(sections: Vec<Section>, position_mm: f64) -> Option<Vec<Section>> {
    panel_break::insert(sections, position_mm)
}

#[tauri::command]
pub fn set_menu(app: AppHandle, labels: menu::Labels) -> Result<(), String> {
    menu::build(&app, &labels)
        .and_then(|menu| app.set_menu(menu))
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn to_path(path: FilePath) -> Option<PathBuf> {
    path.into_path().ok()
}

fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}
