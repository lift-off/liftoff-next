//! What the UI can call. Commands with a file dialog are async, because a dialog must not block
//! the main thread.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::{fs, io};

use liftoff_adapters::airfoil_library::{
    IMPORT_EXTENSIONS, export_airfoil as airfoil_file_content, own_airfoils,
    read_airfoil_file as read_file_of_airfoil,
};
use liftoff_adapters::liftoff_file::{Airfoil, CalculationMode, Polar, Section, Variant};
use liftoff_adapters::wing_designer::{export_wing_designer, import_wing_designer};
use liftoff_core::units::Millimeters;
use liftoff_use_cases::airfoil_page::{
    self, AirfoilDetails, AirfoilImport, AirfoilSearch, ThicknessRange,
};
use liftoff_use_cases::calculation::{self, DesignResult};
use liftoff_use_cases::model_files::{MODEL_EXTENSION, OLD_MODEL_EXTENSION, write_file};
use liftoff_use_cases::old_liftoff::{Files, OldLiftoff, OldLiftoffView, OwnAirfoilView, files_in};
use liftoff_use_cases::plan::PlanRequest;
use liftoff_use_cases::test_flight::{self, TestFlightResult};
use liftoff_use_cases::wing_designer::{self, Surface};
use liftoff_use_cases::{panel_break, samples, wind_tunnel};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State, Wry};
use tauri_plugin_dialog::{DialogExt, FileDialogBuilder, FilePath};

use crate::assistants::{Assistant, Assistants, AssistantsView, skill_fingerprint};
use crate::documents::{
    AirfoilSource, DocumentId, Documents, FailedFile, FileProblem, KnownTables, OpenModel,
};
use crate::menu;
use crate::old_liftoff;
use crate::own_models::{self, OwnModel};
use crate::recent::RecentModels;
use crate::settings::{Preferences, Settings, SettingsStore, airfoil_folder_in};
use crate::trash_can::DeletedFile;
use crate::updates::{self, AvailableUpdate, UpdateProblem};
use crate::windows::{self, SmallWindow};

pub struct AppState {
    documents: Mutex<Documents>,
    settings: Mutex<SettingsStore>,
    recent: Mutex<RecentModels>,
    /// What the help window shows when it opens. The UI knows the pages.
    help_target: Mutex<String>,
    /// Chosen by the user since the start.
    airfoil_folders: Mutex<Vec<PathBuf>>,
    /// Files that the system wants Liftoff to open.
    requested: Mutex<Vec<PathBuf>>,
    /// What the welcome page shows.
    old_liftoff: Mutex<OldLiftoff>,
    /// How often Liftoff looked for the old one. A late look must not replace a newer one.
    old_liftoff_looks: AtomicUsize,
    /// The last one, for `undo_delete`.
    deleted: Mutex<Option<Deleted>>,
}

enum Deleted {
    Model(DeletedFile),
    Airfoil { name: String, file: DeletedFile },
}

impl AppState {
    pub fn new(documents: Documents, settings: SettingsStore, recent: RecentModels) -> Self {
        Self {
            documents: Mutex::new(documents),
            settings: Mutex::new(settings),
            recent: Mutex::new(recent),
            help_target: Mutex::default(),
            airfoil_folders: Mutex::default(),
            requested: Mutex::default(),
            old_liftoff: Mutex::default(),
            old_liftoff_looks: AtomicUsize::default(),
            deleted: Mutex::default(),
        }
    }

    /// The UI gets the files with `open_requested`.
    pub fn request(&self, paths: impl IntoIterator<Item = PathBuf>) {
        lock(&self.requested).extend(paths);
    }

    fn documents(&self) -> MutexGuard<'_, Documents> {
        lock(&self.documents)
    }

    fn settings(&self) -> MutexGuard<'_, SettingsStore> {
        lock(&self.settings)
    }

    /// True if `undo_delete` can bring it back.
    fn keep_deleted(&self, deleted: Option<Deleted>) -> bool {
        let can_undo = deleted.is_some();
        *lock(&self.deleted) = deleted;
        can_undo
    }

    fn is_own_model(&self, path: &PathBuf) -> bool {
        let folder = self.settings().model_folder().to_owned();
        let recent = lock(&self.recent).models().to_vec();
        own_models::paths(&folder, &recent).contains(path)
    }

    /// Remembers the file of the model, if it has one.
    fn remember(&self, id: DocumentId) {
        let path = self.documents().path(id).map(Path::to_owned);
        if let Some(path) = path
            && let Err(error) = lock(&self.recent).add(&path)
        {
            // The model itself is fine, so this is no reason to disturb the user.
            eprintln!("cannot store the recent models: {error}");
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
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
    wanted.map(|file| documents.open_unsaved(file)).collect()
}

#[tauri::command]
pub fn create_model(state: State<AppState>, name: String) -> OpenModel {
    state.documents().open_unsaved(samples::new_model(name))
}

/// Copies the values of `source`. Without it, the variant starts like a new model.
#[tauri::command]
pub fn create_variant(name: String, source: Option<Variant>) -> Variant {
    samples::new_variant(name, source)
}

/// Keeps this for the next time the model is saved. Without a mode, the one from the settings counts.
#[tauri::command]
pub fn describe_model(
    state: State<AppState>,
    id: DocumentId,
    description: String,
    calculation_mode: Option<CalculationMode>,
) {
    let mut documents = state.documents();
    documents.describe(id, &description);
    documents.set_mode(id, calculation_mode);
}

/// Finds airfoils of the model, if there is one, and of the library. An empty text finds all.
#[tauri::command(async)]
pub fn search_airfoils(
    state: State<AppState>,
    id: Option<DocumentId>,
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
    id: Option<DocumentId>,
    name: String,
    chord_mm: f64,
) -> Option<AirfoilDetails> {
    let (airfoil, mode, is_own) = {
        let documents = state.documents();
        let airfoil = documents.airfoil(id, &name)?;
        (airfoil, documents.mode(id), documents.is_own_airfoil(&name))
    };
    let chord = Millimeters(chord_mm);
    Some(airfoil_page::details(&name, &airfoil, chord, mode, is_own))
}

/// The complete airfoil for the editor.
#[tauri::command(async)]
pub fn load_airfoil(
    state: State<AppState>,
    id: Option<DocumentId>,
    name: String,
) -> Option<Airfoil> {
    state.documents().airfoil(id, &name)
}

/// A usual outline to begin with.
#[tauri::command]
pub fn new_airfoil() -> Airfoil {
    airfoil_page::new_airfoil()
}

/// Stores an airfoil of the user. True if the model `id` has this airfoil and so changed too.
#[tauri::command(async)]
pub fn save_airfoil(
    state: State<AppState>,
    id: Option<DocumentId>,
    name: String,
    airfoil: Airfoil,
    is_new: bool,
) -> Result<bool, FileProblem> {
    let mut documents = state.documents();
    documents.save_airfoil(id, &name, airfoil, is_new)
}

/// Moves an airfoil of the user to the trash. The models `users` keep a copy. True if `undo_delete`
/// can bring it back.
#[tauri::command(async)]
pub fn delete_airfoil(
    state: State<AppState>,
    name: String,
    users: Vec<DocumentId>,
) -> Result<bool, FileProblem> {
    let file = state.documents().delete_airfoil(&name, &users)?;
    Ok(state.keep_deleted(file.map(|file| Deleted::Airfoil { name, file })))
}

/// Brings back what the user deleted last. The copy in the trash stays.
#[tauri::command(async)]
pub fn undo_delete(state: State<AppState>) -> Result<(), FileProblem> {
    let mut deleted = lock(&state.deleted);
    match &*deleted {
        None => return Err(FileProblem::Inaccessible),
        Some(Deleted::Airfoil { name, file }) => state.documents().restore_airfoil(name, file)?,
        Some(Deleted::Model(file)) => {
            let path = file.restore()?;
            // So the list also shows a model from another folder again.
            if let Err(error) = lock(&state.recent).add(&path) {
                eprintln!("cannot store the recent models: {error}");
            }
        }
    }
    *deleted = None;
    Ok(())
}

/// The polars of an outline that is not stored yet. Empty if there is no useful result.
#[tauri::command(async)]
pub fn analyze_outline(coordinates: Vec<[f64; 2]>) -> Vec<Polar> {
    wind_tunnel::polars(&coordinates)
}

/// Lets the user choose a file with coordinates or with polars. `None` if the user cancels.
#[tauri::command(async)]
pub fn read_airfoil_file(app: AppHandle, has_polars: bool) -> Result<Option<Airfoil>, FileProblem> {
    let extensions: &[&str] = if has_polars {
        &["pef", "plr", "airfoil"]
    } else {
        &IMPORT_EXTENSIONS
    };
    let dialog = with_airfoil_filter(app.dialog().file(), extensions);
    let path = dialog.blocking_pick_file().and_then(to_path);
    Ok(path.as_deref().map(read_file_of_airfoil).transpose()?)
}

/// Writes the outline to a file for other programs. False if the user cancels.
#[tauri::command(async)]
pub fn export_airfoil(
    app: AppHandle,
    state: State<AppState>,
    id: Option<DocumentId>,
    name: String,
) -> Result<bool, FileProblem> {
    let airfoil = state.documents().airfoil(id, &name);
    let airfoil = airfoil.ok_or(FileProblem::Inaccessible)?;
    let dialog = app.dialog().file();
    let dialog = dialog
        .add_filter("Selig (.dat)", &["dat"])
        .add_filter("Liftoff Classic (.koo)", &["koo"])
        .set_file_name(format!("{}.dat", file_name_for(&name)));
    let Some(path) = dialog.blocking_save_file().and_then(to_path) else {
        return Ok(false);
    };
    write_file(&path, &airfoil_file_content(&path, &name, &airfoil))?;
    Ok(true)
}

/// Some systems tell upper and lower case apart.
fn with_airfoil_filter(
    dialog: FileDialogBuilder<Wry>,
    extensions: &[&str],
) -> FileDialogBuilder<Wry> {
    let upper: Vec<String> = extensions.iter().map(|e| e.to_uppercase()).collect();
    let upper = upper.iter().map(String::as_str);
    let both: Vec<&str> = extensions.iter().copied().chain(upper).collect();
    dialog.add_filter("Airfoil", &both)
}

fn file_name_for(name: &str) -> String {
    name.replace(['/', '\\', ':'], "-")
}

/// Lets the user choose `.airfoil`, `.dat` and `.koo` files, or a folder with such files. `None` if the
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
        let paths = with_airfoil_filter(dialog, &IMPORT_EXTENSIONS).blocking_pick_files();
        paths.map(|p| AirfoilSource::Files(p.into_iter().filter_map(to_path).collect()))
    };
    let Some(source) = source else {
        return Ok(None);
    };
    let report = state.documents().import_airfoils(&source)?;
    Ok(Some(report.into()))
}

/// Computes the polars of an airfoil that has none and stores them. False if there is no useful
/// result.
#[tauri::command(async)]
pub fn compute_polars(
    state: State<AppState>,
    id: Option<DocumentId>,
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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutsideChanges {
    models: Vec<OpenModel>,
    is_library_changed: bool,
}

/// What other devices or programs changed. `ids` are open models without unsaved changes.
#[tauri::command(async)]
pub fn read_outside_changes(state: State<AppState>, ids: Vec<DocumentId>) -> OutsideChanges {
    let mut documents = state.documents();
    OutsideChanges {
        is_library_changed: documents.read_changed_library(),
        models: documents.read_changed(&ids),
    }
}

/// What the about window shows about this build. The app has to show the licenses.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct About {
    version: &'static str,
    /// Until version 1.0.
    is_beta: bool,
    /// Such as `windows`.
    system: &'static str,
    neural_foil_license: &'static str,
    libraries: &'static str,
}

#[tauri::command]
pub fn about() -> About {
    About {
        version: env!("CARGO_PKG_VERSION"),
        is_beta: env!("CARGO_PKG_VERSION_MAJOR") == "0",
        system: std::env::consts::OS,
        neural_foil_license: include_str!(
            "../../../shared/airfoil-analysis/LICENSE-NeuralFoil.txt"
        ),
        libraries: include_str!("../THIRD-PARTY.txt"),
    }
}

/// Lets the user choose models. Empty if the user cancels.
#[tauri::command(async)]
pub fn open_files(app: AppHandle, state: State<AppState>) -> OpenedFiles {
    let extensions = [MODEL_EXTENSION, OLD_MODEL_EXTENSION];
    let mut dialog = app.dialog().file().add_filter("Liftoff", &extensions);
    if let Some(folder) = &state.settings().settings().model_folder {
        dialog = dialog.set_directory(folder);
    }
    let paths = dialog.blocking_pick_files().unwrap_or_default();
    open_paths(&state, paths.into_iter().filter_map(to_path))
}

fn open_paths(state: &AppState, paths: impl Iterator<Item = PathBuf>) -> OpenedFiles {
    let folders = lock(&state.airfoil_folders).clone();

    let mut opened = OpenedFiles::default();
    for path in paths {
        let result = state.documents().open(&path, &folders);
        match result {
            Ok(model) => {
                state.remember(model.id);
                opened.models.push(model);
            }
            Err(problem) => opened.failed.push(FailedFile::new(&path, problem)),
        }
    }
    opened
}

/// Opens what the user double-clicked. Empty if there is nothing new.
#[tauri::command(async)]
pub fn open_requested(state: State<AppState>) -> OpenedFiles {
    let paths = std::mem::take(&mut *lock(&state.requested));
    open_paths(&state, paths.into_iter())
}

/// Looks where the old Liftoff keeps its files on this computer. `None` if there is nothing.
#[tauri::command(async)]
pub fn find_old_liftoff(state: State<AppState>) -> Option<OldLiftoffView> {
    let view = look_at(&state, old_liftoff::installed_files)?;
    (!view.is_empty()).then_some(view)
}

/// Lets the user choose a folder with files of the old Liftoff. `None` if the user cancels.
#[tauri::command(async)]
pub fn choose_old_liftoff(app: AppHandle, state: State<AppState>) -> Option<OldLiftoffView> {
    let folder = to_path(app.dialog().file().blocking_pick_folder()?)?;
    look_at(&state, || Some(files_in(&folder)))
}

/// `None` if there are no files or a newer look began meanwhile.
fn look_at(state: &AppState, files: impl FnOnce() -> Option<Files>) -> Option<OldLiftoffView> {
    let look = state.old_liftoff_looks.fetch_add(1, Ordering::SeqCst) + 1;
    // Without the locks, so that the rest of the app stays usable.
    let library = state.documents().library().clone();
    let target = state.settings().model_folder().to_owned();
    let (old, view) = OldLiftoff::read(files()?, &library, &target);
    let mut last = lock(&state.old_liftoff);
    if state.old_liftoff_looks.load(Ordering::SeqCst) != look {
        return None;
    }
    *last = old;
    Some(view)
}

/// The airfoils of the last look that the library does not have. Reads thousands of files.
/// `own_version` marks the name of a changed airfoil.
#[tauri::command(async)]
pub fn find_old_airfoils(state: State<AppState>, own_version: String) -> Vec<OwnAirfoilView> {
    let files = lock(&state.old_liftoff).airfoil_files();
    let library = state.documents().library().clone();
    let own = own_airfoils(&files, &library, &own_version);
    let view = own.iter().map(OwnAirfoilView::from).collect();
    let mut old = lock(&state.old_liftoff);
    // Meanwhile the user may have chosen another folder.
    if old.airfoil_files() == files {
        old.set_own_airfoils(own);
    }
    view
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopiedFiles {
    #[serde(flatten)]
    files: OpenedFiles,
    /// Positions of the models that are not in `files`.
    failed_models: Vec<usize>,
    /// Names in the library.
    airfoils: Vec<String>,
}

/// Copies the chosen models and maybe the own airfoils of the old Liftoff. `models` are positions
/// in the list of the last look.
#[tauri::command(async)]
pub fn copy_old_liftoff(
    state: State<AppState>,
    models: Vec<usize>,
    with_airfoils: bool,
    own_version: String,
) -> Result<CopiedFiles, FileProblem> {
    let old = lock(&state.old_liftoff);
    let target = state.settings().model_folder().to_owned();
    let mut copied = CopiedFiles::default();
    let mut renamed = Vec::new();
    if with_airfoils {
        let own = old.own_airfoils();
        let report = state.documents().import_own_airfoils(own, &own_version)?;
        renamed = report.renamed;
        copied.airfoils = report.imported;
        let failed = report.failed.iter();
        let failed = failed.map(|(path, _)| FailedFile::new(path, FileProblem::Unreadable));
        copied.files.failed.extend(failed);
    }
    for index in models {
        let Some(path) = old.model(index) else {
            continue;
        };
        let result = state
            .documents()
            .copy_old_model(path, old.airfoils(), &renamed, &target);
        match result {
            Ok(model) => {
                state.remember(model.id);
                copied.files.models.push(model);
            }
            Err(problem) => {
                copied.files.failed.push(FailedFile::new(path, problem));
                copied.failed_models.push(index);
            }
        }
    }
    Ok(copied)
}

/// The welcome page does not appear again by itself.
#[tauri::command(async)]
pub fn end_welcome(state: State<AppState>) -> Result<(), FileProblem> {
    if state.settings().settings().is_welcomed {
        return Ok(());
    }
    Ok(change_settings(&state, |settings| {
        settings.is_welcomed = true;
    })?)
}

/// The models in the folder for models and the last ones from other places.
#[tauri::command(async)]
pub fn own_models(state: State<AppState>) -> Vec<OwnModel> {
    let folder = state.settings().model_folder().to_owned();
    let recent = lock(&state.recent).models().to_vec();
    let mode = state.documents().default_mode();
    let paths = own_models::paths(&folder, &recent).into_iter();
    let models = paths.filter_map(|path| {
        let document_id = state.documents().id_of(&path);
        let mut model = OwnModel::read(path, &folder, mode)?;
        model.document_id = document_id;
        Some(model)
    });
    models.collect()
}

/// Opens a model from the list of `own_models`, and no other file.
#[tauri::command(async)]
pub fn open_own_model(state: State<AppState>, path: PathBuf) -> OpenedFiles {
    let is_known = state.is_own_model(&path);
    open_paths(&state, is_known.then_some(path).into_iter())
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
    name: String,
    variants: Vec<Variant>,
    is_copy: bool,
    may_overwrite_changes: bool,
) -> Result<Option<OpenModel>, FileProblem> {
    state.documents().rename(id, name);
    let known = state.documents().path(id).map(Path::to_owned);
    let (path, may_overwrite_changes) = match known {
        Some(path) if !is_copy => (path, may_overwrite_changes),
        _ => match ask_for_place(&app, &state, id) {
            // The dialog already asked about replacing the file.
            Some(path) => (path, true),
            None => return Ok(None),
        },
    };
    let saved = state
        .documents()
        .save(id, variants, &path, may_overwrite_changes)?;
    state.remember(id);
    Ok(Some(saved))
}

fn ask_for_place(app: &AppHandle, state: &AppState, id: DocumentId) -> Option<PathBuf> {
    let (folder, name) = state.documents().suggested_place(id)?;
    // A saved model stays in its folder. The one of an imported model says little about the new place.
    let is_saved = state.documents().path(id).is_some();
    let folder = folder.filter(|_| is_saved).unwrap_or_else(|| {
        let models = state.settings().model_folder().to_owned();
        // Without the folder, the dialog simply starts somewhere else.
        let _ = std::fs::create_dir_all(&models);
        models
    });
    loop {
        let dialog = app
            .dialog()
            .file()
            .add_filter("Liftoff", &[MODEL_EXTENSION])
            .set_file_name(&name)
            .set_directory(&folder);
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

/// Saves a copy next to the model or, if the model has no file, in the folder for models.
#[tauri::command(async)]
pub fn copy_model(
    state: State<AppState>,
    id: DocumentId,
    name: String,
    variants: Vec<Variant>,
) -> Result<OpenModel, FileProblem> {
    let folder = state
        .documents()
        .path(id)
        .and_then(Path::parent)
        .map(Path::to_owned);
    let folder = folder.unwrap_or_else(|| state.settings().model_folder().to_owned());
    let copy = state.documents().copy(id, &name, variants, &folder)?;
    state.remember(copy.id);
    Ok(copy)
}

/// Moves a file of the list "My models" to the trash. The model must not be open. True if
/// `undo_delete` can bring it back.
#[tauri::command(async)]
pub fn delete_own_model(state: State<AppState>, path: PathBuf) -> Result<bool, FileProblem> {
    if !state.is_own_model(&path) || state.documents().id_of(&path).is_some() {
        return Err(FileProblem::Inaccessible);
    }
    let file = DeletedFile::delete(&path)?;
    Ok(state.keep_deleted(file.map(Deleted::Model)))
}

/// Moves the file of a model to the trash and closes the model. True if `undo_delete` can bring the
/// file back.
#[tauri::command(async)]
pub fn delete_model(state: State<AppState>, id: DocumentId) -> Result<bool, FileProblem> {
    let mut documents = state.documents();
    let file = match documents.path(id).filter(|path| path.exists()) {
        Some(path) => DeletedFile::delete(path)?,
        None => None,
    };
    documents.close(id);
    Ok(state.keep_deleted(file.map(Deleted::Model)))
}

/// Shows the file of a saved model in the file manager of the system.
#[tauri::command(async)]
pub fn show_model_file(state: State<AppState>, id: DocumentId) -> Result<(), FileProblem> {
    let path = state.documents().path(id).map(Path::to_owned);
    Ok(show_in_folder(&path.ok_or(FileProblem::Inaccessible)?)?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedShape {
    variant: Variant,
    /// Not taken over.
    unknown_airfoils: Vec<String>,
}

/// Lets the user choose a Wing Designer file and takes over its shape. `None` if the user cancels.
#[tauri::command(async)]
pub fn import_from_wing_designer(
    app: AppHandle,
    state: State<AppState>,
    id: DocumentId,
    mut variant: Variant,
    surface: Surface,
) -> Result<Option<ImportedShape>, FileProblem> {
    let dialog = app.dialog().file();
    let dialog = dialog.add_filter("Wing Designer", &["s4w", "S4W"]);
    let Some(path) = dialog.blocking_pick_file().and_then(to_path) else {
        return Ok(None);
    };
    let sections = import_wing_designer(&fs::read(path)?).map_err(|_| FileProblem::Unreadable)?;
    let documents = state.documents();
    let is_known = |name: &str| documents.airfoil(id, name).is_some();
    let unknown_airfoils = wing_designer::replace(&mut variant, surface, sections, is_known);
    Ok(Some(ImportedShape {
        variant,
        unknown_airfoils,
    }))
}

/// Writes the wing or the tail for Wing Designer. False if the user cancels.
#[tauri::command(async)]
pub fn export_to_wing_designer(
    app: AppHandle,
    variant: Variant,
    surface: Surface,
    file_name: String,
) -> Result<bool, FileProblem> {
    let sections = wing_designer::sections(&variant, surface).ok_or(FileProblem::Invalid)?;
    let dialog = app.dialog().file();
    let dialog = dialog
        .add_filter("Wing Designer", &["s4w"])
        .set_file_name(format!("{}.s4w", file_name_for(&file_name)));
    let Some(path) = dialog.blocking_save_file().and_then(to_path) else {
        return Ok(false);
    };
    write_file(&path, &export_wing_designer(&variant.name, sections))?;
    Ok(true)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanToSave {
    #[serde(flatten)]
    request: PlanRequest,
    /// Without the extension.
    file_name: String,
}

/// Writes the right half in full size. False if the user cancels.
#[tauri::command(async)]
pub fn save_plan(
    app: AppHandle,
    state: State<AppState>,
    id: DocumentId,
    variant: Variant,
    plan: PlanToSave,
) -> Result<bool, FileProblem> {
    let content = {
        let documents = state.documents();
        let find = |name: &str| documents.airfoil(id, name).map(|a| a.coordinates);
        plan.request.content(variant, find)?
    };
    let extension = plan.request.format.extension();
    let dialog = app.dialog().file();
    let dialog = dialog
        .add_filter(extension.to_uppercase(), &[extension])
        .set_file_name(format!("{}.{extension}", file_name_for(&plan.file_name)));
    let Some(path) = dialog.blocking_save_file().and_then(to_path) else {
        return Ok(false);
    };
    write_file(&path, &content)?;
    Ok(true)
}

#[tauri::command]
pub fn design_model(state: State<AppState>, id: DocumentId, variant: Variant) -> DesignResult {
    let mut documents = state.documents();
    let mode = documents.mode(id);
    let airfoils = documents.characteristics(id, &variant);
    airfoils.map_or_else(DesignResult::default, |airfoils| {
        calculation::design_model(&variant, airfoils, mode)
    })
}

/// Async, because the first flight with an airfoil takes a moment.
#[tauri::command(async)]
pub fn test_flight(
    state: State<AppState>,
    id: DocumentId,
    variant: Variant,
    settings: test_flight::Settings,
) -> TestFlightResult {
    let KnownTables {
        mut tables,
        missing,
    } = state.documents().coefficient_tables(id, &variant);
    for (name, airfoil) in missing {
        if let Some(table) = wind_tunnel::coefficient_table(&airfoil.to_domain()) {
            let table = Arc::new(table);
            tables.insert(name.clone(), Arc::clone(&table));
            let mut documents = state.documents();
            documents.keep_coefficient_table(id, (name, airfoil), table);
        }
    }
    let mut documents = state.documents();
    let mode = documents.mode(id);
    let airfoils = documents.characteristics(id, &variant).cloned();
    drop(documents);
    airfoils.map_or_else(TestFlightResult::default, |airfoils| {
        test_flight::fly(&variant, &airfoils, &tables, mode, settings)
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

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    #[serde(flatten)]
    preferences: Preferences,
    model_folder: Option<PathBuf>,
    /// Where models go without a dialog.
    model_target: PathBuf,
    airfoil_folder: PathBuf,
    is_default_airfoil_folder: bool,
    can_share_with_mobile: bool,
    automatic_updates: bool,
    is_welcomed: bool,
}

impl SettingsView {
    fn new(store: &SettingsStore) -> Self {
        let settings = store.settings();
        Self {
            preferences: settings.preferences.clone(),
            model_folder: settings.model_folder.clone(),
            model_target: store.model_folder().to_owned(),
            airfoil_folder: store.airfoil_folder().to_owned(),
            is_default_airfoil_folder: settings.airfoil_folder.is_none(),
            can_share_with_mobile: store.mobile_folder().is_some_and(|folder| {
                store.model_folder() != folder
                    || store.airfoil_folder() != airfoil_folder_in(folder)
            }),
            automatic_updates: settings.updates.automatic,
            is_welcomed: settings.is_welcomed,
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Folder {
    Models,
    Airfoils,
}

#[tauri::command]
pub fn settings(state: State<AppState>) -> SettingsView {
    SettingsView::new(&state.settings())
}

#[tauri::command(async)]
pub fn change_preferences(
    app: AppHandle,
    state: State<AppState>,
    preferences: Preferences,
) -> Result<(), FileProblem> {
    let mode = preferences.calculation_mode;
    change_settings(&state, |settings| settings.preferences = preferences)?;
    state.documents().set_default_mode(mode.into());
    announce_settings(&app, &state);
    Ok(())
}

/// Lets the user choose a folder. Nothing changes if the user cancels.
#[tauri::command(async)]
pub fn choose_folder(
    app: AppHandle,
    state: State<AppState>,
    folder: Folder,
) -> Result<(), FileProblem> {
    match app.dialog().file().blocking_pick_folder().and_then(to_path) {
        Some(path) => change_folder(&app, &state, folder, Some(path)),
        None => Ok(()),
    }
}

#[tauri::command(async)]
pub fn reset_folder(
    app: AppHandle,
    state: State<AppState>,
    folder: Folder,
) -> Result<(), FileProblem> {
    change_folder(&app, &state, folder, None)
}

/// Keeps models and airfoils where the app for iPhone and iPad keeps them.
#[tauri::command(async)]
pub fn share_with_mobile(app: AppHandle, state: State<AppState>) -> Result<(), FileProblem> {
    let folder = state.settings().mobile_folder().map(Path::to_owned);
    let folder = folder.ok_or(FileProblem::Inaccessible)?;
    change_folder(&app, &state, Folder::Airfoils, Some(folder.clone()))?;
    change_folder(&app, &state, Folder::Models, Some(folder))
}

fn change_folder(
    app: &AppHandle,
    state: &AppState,
    folder: Folder,
    path: Option<PathBuf>,
) -> Result<(), FileProblem> {
    match folder {
        Folder::Models => change_settings(state, |settings| settings.model_folder = path)?,
        Folder::Airfoils => {
            let path = path.map(|path| airfoil_folder_in(&path));
            let default = state.settings().default_airfoil_folder().to_owned();
            let target = path.clone().unwrap_or(default);
            state.documents().move_own_airfoils(target)?;
            change_settings(state, |settings| settings.airfoil_folder = path)?;
        }
    }
    announce_settings(app, state);
    Ok(())
}

fn change_settings(state: &AppState, change: impl FnOnce(&mut Settings)) -> io::Result<()> {
    let mut store = state.settings();
    let mut settings = store.settings().clone();
    change(&mut settings);
    store.change(settings)
}

fn announce_settings(app: &AppHandle, state: &AppState) {
    let view = SettingsView::new(&state.settings());
    // Fails only while a window closes.
    let _ = app.emit("settings", view);
}

#[tauri::command(async)]
pub fn show_airfoil_folder(state: State<AppState>) -> Result<(), FileProblem> {
    let folder = state.settings().airfoil_folder().to_owned();
    fs::create_dir_all(&folder)?;
    Ok(open_in_system(folder.as_os_str())?)
}

fn assistants_on(app: &AppHandle, state: &AppState) -> Result<Assistants, FileProblem> {
    let folder = |folder: tauri::Result<PathBuf>| folder.map_err(|_| FileProblem::Inaccessible);
    let home = folder(app.path().home_dir())?;
    let configuration = folder(app.path().config_dir())?;
    let own_airfoils = state.settings().airfoil_folder().to_owned();
    Ok(Assistants::new(home, &configuration, &own_airfoils)?)
}

#[tauri::command(async)]
pub fn assistants(app: AppHandle, state: State<AppState>) -> Result<AssistantsView, FileProblem> {
    Ok(assistants_on(&app, &state)?.view())
}

#[tauri::command(async)]
pub fn connect_assistant(
    app: AppHandle,
    state: State<AppState>,
    assistant: Assistant,
) -> Result<(), FileProblem> {
    assistants_on(&app, &state)?.connect(assistant)
}

#[tauri::command(async)]
pub fn disconnect_assistant(
    app: AppHandle,
    state: State<AppState>,
    assistant: Assistant,
) -> Result<(), FileProblem> {
    assistants_on(&app, &state)?.disconnect(assistant)
}

#[tauri::command(async)]
pub fn install_skill(app: AppHandle, state: State<AppState>) -> Result<(), FileProblem> {
    Ok(assistants_on(&app, &state)?.install_skill()?)
}

#[tauri::command(async)]
pub fn remove_skill(app: AppHandle, state: State<AppState>) -> Result<(), FileProblem> {
    Ok(assistants_on(&app, &state)?.remove_skill()?)
}

/// True once for each new skill, if the user has another one installed.
#[tauri::command(async)]
pub fn should_offer_skill(app: AppHandle, state: State<AppState>) -> Result<bool, FileProblem> {
    let offered = Some(skill_fingerprint());
    let is_new = state.settings().settings().offered_skill != offered;
    if !is_new || !assistants_on(&app, &state)?.has_other_skill() {
        return Ok(false);
    }
    change_settings(&state, |settings| settings.offered_skill = offered)?;
    Ok(true)
}

/// Must not run on the main thread, because Windows would hang.
#[tauri::command(async)]
pub fn show_window(app: AppHandle, window: SmallWindow, title: String) -> Result<(), String> {
    windows::show(&app, window, &title).map_err(|error| error.to_string())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct HelpRequest {
    target: String,
    /// The user changed the view and did not ask for help.
    is_following: bool,
}

/// Must not run on the main thread, like `show_window`.
#[tauri::command(async)]
pub fn show_help(
    app: AppHandle,
    state: State<AppState>,
    target: String,
    title: String,
) -> Result<(), String> {
    lock(&state.help_target).clone_from(&target);
    send_to_help(&app, target, false).map_err(|error| error.to_string())?;
    windows::show(&app, SmallWindow::Help, &title).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn follow_in_help(app: AppHandle, target: String) -> Result<(), String> {
    send_to_help(&app, target, true).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn help_target(state: State<AppState>) -> String {
    lock(&state.help_target).clone()
}

/// Reaches nobody if the window is closed.
fn send_to_help(app: &AppHandle, target: String, is_following: bool) -> tauri::Result<()> {
    let request = HelpRequest {
        target,
        is_following,
    };
    app.emit_to(SmallWindow::Help.label(), "help", request)
}

/// Opens a web page in the browser of the user, or a new message in the mail program.
#[tauri::command(async)]
pub fn open_link(url: String) -> Result<(), FileProblem> {
    if !["https://", "mailto:"].iter().any(|s| url.starts_with(s)) {
        return Err(FileProblem::Invalid);
    }
    Ok(open_in_system(OsStr::new(&url))?)
}

/// Looks for an update if the user has not turned this off. `None` if there is nothing to tell the
/// user, also when the look failed.
#[tauri::command]
pub async fn automatic_update(app: AppHandle) -> Option<AvailableUpdate> {
    let state = app.state::<AppState>();
    if !state.settings().settings().updates.automatic {
        return None;
    }
    let found = updates::find(&app).await.ok().flatten()?;
    let is_skipped = state
        .settings()
        .settings()
        .updates
        .is_skipped(&found.version);
    (!is_skipped).then_some(found)
}

/// Also gives a version that the user skipped. `None` if the app is up to date.
#[tauri::command]
pub async fn find_update(app: AppHandle) -> Result<Option<AvailableUpdate>, UpdateProblem> {
    updates::find(&app).await
}

#[tauri::command(async)]
pub fn skip_update(state: State<AppState>, version: String) -> Result<(), FileProblem> {
    let skip = |settings: &mut Settings| settings.updates.skipped_version = Some(version);
    Ok(change_settings(&state, skip)?)
}

#[tauri::command]
pub async fn download_update(app: AppHandle) -> Result<(), UpdateProblem> {
    updates::download(&app).await
}

/// Ends the app. The UI has to ask about unsaved models first.
#[tauri::command(async)]
pub fn install_update(app: AppHandle) -> Result<(), UpdateProblem> {
    updates::install(&app)
}

#[tauri::command(async)]
pub fn set_automatic_updates(
    app: AppHandle,
    state: State<AppState>,
    is_on: bool,
) -> Result<(), FileProblem> {
    change_settings(&state, |settings| settings.updates.automatic = is_on)?;
    announce_settings(&app, &state);
    Ok(())
}

/// Opens a folder or an address with the program that the system has for it.
fn open_in_system(target: &OsStr) -> io::Result<()> {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "windows") {
        "explorer"
    } else {
        "xdg-open"
    };
    // Not every system gives a useful exit code.
    Command::new(program).arg(target).status().map(|_| ())
}

/// Selects the file where the system can do that. Otherwise only its folder opens.
fn show_in_folder(path: &Path) -> io::Result<()> {
    #[cfg(target_os = "macos")]
    return Command::new("open")
        .arg("-R")
        .arg(path)
        .status()
        .map(|_| ());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        // Explorer does not understand the usual quotes around the whole argument. It also does not
        // know the prefix of complete paths.
        let path = path.to_string_lossy();
        let path = path.strip_prefix(r"\\?\").unwrap_or(&path);
        let argument = format!("/select,\"{path}\"");
        Command::new("explorer")
            .raw_arg(argument)
            .status()
            .map(|_| ())
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    open_in_system(path.parent().unwrap_or(path).as_os_str())
}

fn to_path(path: FilePath) -> Option<PathBuf> {
    path.into_path().ok()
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
