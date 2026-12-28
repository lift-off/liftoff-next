//! The open models. No dialogs here, so that tests can use it.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fs, io};

use liftoff_adapters::airfoil_library::{
    AirfoilLibrary, ImportFailure, ImportReport, OwnAirfoil, Renamed, copy_airfoils, import_files,
    import_folder, import_own_versions,
};
use liftoff_adapters::dat::goes_around;
use liftoff_adapters::legacy::{
    AirfoilNameMatch, ImportError, ImportNote, find_airfoil_name, import_airfoil, import_model,
};
use liftoff_adapters::liftoff_file::{
    self, Airfoil, LiftoffFile, ModelFile, Polar, ReadError, Variant, WriteError,
};
use liftoff_core::airfoil_characteristics::{AirfoilCharacteristics, AirfoilCharacteristicsByName};
use liftoff_core::model::CalculationMode;
use liftoff_core::test_flight::CoefficientTable;
use serde::Serialize;

use crate::airfoils::{self, AirfoilSearch, ThicknessRange};
use crate::suggestions::remove_suggestions;
use crate::sweep::{fill_missing_offsets, remove_filled_offsets};
use crate::trash_can::DeletedFile;

pub const MODEL_EXTENSION: &str = "liftoff";
pub const OLD_MODEL_EXTENSION: &str = "mdl";
pub const OLD_AIRFOIL_EXTENSION: &str = "airfoil";

pub type DocumentId = u32;

pub struct Documents {
    library: AirfoilLibrary,
    airfoil_folders: AirfoilFolders,
    /// For models without a mode of their own.
    default_mode: CalculationMode,
    open: BTreeMap<DocumentId, Document>,
    last_id: DocumentId,
}

/// Where the airfoils of the library are.
pub struct AirfoilFolders {
    pub shipped: PathBuf,
    /// Airfoils that the user imported.
    pub own: PathBuf,
}

struct Document {
    file: ModelFile,
    /// `None` for samples and imported models until they are saved.
    stored: Option<Stored>,
    /// Where the save dialog starts.
    folder: Option<PathBuf>,
    /// Prepared once, because every step of a drag calculates again.
    characteristics: AirfoilCharacteristicsByName,
    /// For the test flight. Takes too long to compute it for every move of a slider.
    coefficient_tables: BTreeMap<String, Arc<CoefficientTable>>,
}

#[derive(Default)]
pub struct KnownTables {
    pub tables: BTreeMap<String, Arc<CoefficientTable>>,
    pub missing: Vec<(String, Airfoil)>,
}

struct Stored {
    path: PathBuf,
    /// What Liftoff last read or wrote. Shows whether another program changed the file since.
    content: Vec<u8>,
}

/// An open model as the UI sees it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenModel {
    pub id: DocumentId,
    pub name: String,
    pub description: Option<String>,
    /// `None` means: as in the settings.
    pub calculation_mode: Option<liftoff_file::CalculationMode>,
    pub variants: Vec<Variant>,
    /// Airfoils that a section names, but that nobody has.
    pub missing_airfoils: Vec<String>,
    pub is_saved: bool,
    pub notes: Vec<Note>,
}

/// What the user chose to import.
pub enum AirfoilSource {
    Files(Vec<PathBuf>),
    Folder(PathBuf),
}

/// What the user should know after an import.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Note {
    VariantSkipped {
        variant: String,
    },
    PanelBreakConflict {
        variant: String,
    },
    PanelBreakWithoutSweep {
        variant: String,
    },
    PanelBreakSkipped {
        variant: String,
    },
    PanelBreakOutOfOrder {
        variant: String,
    },
    TailSkipped {
        variant: String,
    },
    /// The outline is probably damaged.
    AirfoilUnclear {
        airfoil: String,
    },
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FileProblem {
    /// The file cannot be read or written, for example because of missing rights.
    Inaccessible,
    /// Not a model, or damaged.
    Unreadable,
    /// An old model without a complete wing.
    NoWing,
    /// Written by a newer Liftoff.
    NewerVersion,
    /// Another program changed the file since Liftoff read it.
    ChangedOutside,
    /// The chosen file is open as another model.
    OpenElsewhere,
    /// A value breaks a rule of the file format.
    Invalid,
    /// The library has another airfoil with this name.
    NameTaken,
    /// The file cannot be moved to the trash, so it is still there.
    NoTrash,
    /// The plan needs an airfoil that nobody has.
    AirfoilMissing,
    /// The sheeting leaves nothing of a rib.
    SheetingTooThick,
    /// The plan is longer than a PDF page can be.
    PlanTooLarge,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedFile {
    pub file_name: String,
    pub problem: FileProblem,
}

impl FailedFile {
    pub fn new(path: &Path, problem: FileProblem) -> Self {
        Self {
            file_name: file_name(path),
            problem,
        }
    }
}

impl From<io::Error> for FileProblem {
    fn from(_: io::Error) -> Self {
        Self::Inaccessible
    }
}

impl From<ImportFailure> for FileProblem {
    fn from(failure: ImportFailure) -> Self {
        match failure {
            ImportFailure::Io(_) => Self::Inaccessible,
            ImportFailure::Import(_) => Self::Unreadable,
            ImportFailure::Write(_) => Self::Invalid,
        }
    }
}

impl Documents {
    /// Starts without the airfoils of the user if their folder cannot be read, for example because
    /// macOS denies the access.
    pub fn new(airfoil_folders: AirfoilFolders) -> io::Result<Self> {
        let library = open_library(&airfoil_folders).or_else(|error| {
            let folder = airfoil_folders.own.display();
            eprintln!("cannot read the airfoils in {folder}: {error}");
            AirfoilLibrary::open(&[&airfoil_folders.shipped])
        })?;
        Ok(Self::with_library(library, airfoil_folders))
    }

    fn with_library(library: AirfoilLibrary, airfoil_folders: AirfoilFolders) -> Self {
        Self {
            library,
            airfoil_folders,
            default_mode: CalculationMode::Modern,
            open: BTreeMap::new(),
            last_id: 0,
        }
    }

    /// For a sample or a new model.
    pub fn open_unsaved(&mut self, file: ModelFile) -> OpenModel {
        self.add(file, None, None, Vec::new())
    }

    /// Opens a `.liftoff` file or imports a `.mdl` file. The old file is only read.
    ///
    /// The airfoils of old models come from the usual places next to the model, then from
    /// `airfoil_folders` and then from the library.
    pub fn open(
        &mut self,
        path: &Path,
        airfoil_folders: &[PathBuf],
    ) -> Result<OpenModel, FileProblem> {
        let path = path.canonicalize()?;
        if let Some(id) = self.id_of(&path) {
            return self.view(id).ok_or(FileProblem::Inaccessible);
        }
        let content = fs::read(&path)?;
        let folder = path.parent().map(Path::to_owned);
        if has_extension(&path, OLD_MODEL_EXTENSION) {
            let folders = [usual_airfoil_folders(&path), airfoil_folders.to_vec()].concat();
            let airfoils = OldAirfoils::new(&folders);
            let old = read_old_model(&path, &content, &airfoils, &self.library)?;
            return Ok(self.add(old.file, None, folder, old.notes));
        }
        match liftoff_file::read(&content) {
            Ok(LiftoffFile::Model(file)) => {
                Ok(self.add(*file, Some(Stored { path, content }), folder, Vec::new()))
            }
            Ok(LiftoffFile::Airfoil(_)) => Err(FileProblem::Unreadable),
            Err(ReadError::NewerVersion(_)) => Err(FileProblem::NewerVersion),
            Err(_) => Err(FileProblem::Unreadable),
        }
    }

    /// Imports an old model and saves it to `folder` under a free name.
    ///
    /// `renamed` are the airfoils that got another name in the library, so that the model uses the
    /// same ones as before.
    pub fn copy_old_model(
        &mut self,
        path: &Path,
        airfoils: &OldAirfoils,
        renamed: &[Renamed],
        folder: &Path,
    ) -> Result<OpenModel, FileProblem> {
        let mut old = read_old_model(path, &fs::read(path)?, airfoils, &self.library)?;
        rename_airfoils(&mut old.file, renamed);
        fs::create_dir_all(folder)?;
        let place = free_place(folder, &old.file.name);
        let model = self.add(old.file, None, None, old.notes);
        match self.save(model.id, model.variants, &place, false) {
            Ok(saved) => Ok(OpenModel {
                notes: model.notes,
                ..saved
            }),
            Err(problem) => {
                self.close(model.id);
                Err(problem)
            }
        }
    }

    /// Saves the model with these variants a second time, under a free name in `folder`. The copy
    /// is open afterwards.
    pub fn copy(
        &mut self,
        id: DocumentId,
        name: &str,
        variants: Vec<Variant>,
        folder: &Path,
    ) -> Result<OpenModel, FileProblem> {
        let document = self.open.get(&id).ok_or(FileProblem::Inaccessible)?;
        let mut file = document.file.clone();
        file.id = uuid::Uuid::new_v4().to_string();
        fs::create_dir_all(folder)?;
        let copy = self.open_unsaved(file);
        let saved = self.save(copy.id, variants, &free_place(folder, name), false);
        if saved.is_err() {
            self.close(copy.id);
        }
        saved
    }

    pub fn close(&mut self, id: DocumentId) {
        self.open.remove(&id);
    }

    /// The next `save` writes the description. An empty one leaves no trace in the file.
    pub fn describe(&mut self, id: DocumentId, description: &str) {
        if let Some(document) = self.open.get_mut(&id) {
            document.file.description = (!description.is_empty()).then(|| description.to_owned());
        }
    }

    /// The next `save` writes the mode. `None` means: as in the settings.
    pub fn set_mode(&mut self, id: DocumentId, mode: Option<liftoff_file::CalculationMode>) {
        if let Some(document) = self.open.get_mut(&id) {
            document.file.calculation_mode = mode;
            document.characteristics.clear();
        }
    }

    pub fn path(&self, id: DocumentId) -> Option<&Path> {
        Some(&self.open.get(&id)?.stored.as_ref()?.path)
    }

    /// The file gets the name too, as soon as the model is saved.
    pub fn rename(&mut self, id: DocumentId, name: String) {
        if let Some(document) = self.open.get_mut(&id) {
            document.file.name = name;
        }
    }

    /// Folder and file name for the save dialog.
    pub fn suggested_place(&self, id: DocumentId) -> Option<(Option<PathBuf>, String)> {
        let document = self.open.get(&id)?;
        Some((document.folder.clone(), file_name_for(&document.file.name)))
    }

    /// Writes the model. A model that gets a new place also gets a new name, and a new id if it is
    /// a copy. The file of a renamed model gets the new name if no other file has it.
    pub fn save(
        &mut self,
        id: DocumentId,
        variants: Vec<Variant>,
        path: &Path,
        may_overwrite_changes: bool,
    ) -> Result<OpenModel, FileProblem> {
        // A file can have several paths, for example through a link. A new file has no other path yet.
        let path = &path.canonicalize().unwrap_or_else(|_| path.to_owned());
        let is_open_elsewhere = self.id_of(path).is_some_and(|other| other != id);
        let document = self.open.get_mut(&id).ok_or(FileProblem::Inaccessible)?;
        if is_open_elsewhere {
            return Err(FileProblem::OpenElsewhere);
        }

        let mut place = path.clone();
        let mut file = document.file.clone();
        file.variants = variants;
        for variant in &mut file.variants {
            remove_filled_offsets(variant);
            remove_suggestions(variant);
        }
        add_used_library_airfoils(&mut file, &self.library);

        match &document.stored {
            Some(stored) if stored.path == *path => {
                // A deleted file is simply written again.
                let is_changed = fs::read(path).is_ok_and(|content| content != stored.content);
                if is_changed && !may_overwrite_changes {
                    return Err(FileProblem::ChangedOutside);
                }
                if !is_named(&stored.content, &file.name) {
                    let renamed = place_in(path.parent().unwrap_or(path), &file.name);
                    if !renamed.exists() {
                        place = renamed;
                    }
                }
            }
            stored => {
                if stored.is_some() {
                    file.id = uuid::Uuid::new_v4().to_string();
                }
                file.name = stem(path);
            }
        }

        let content = liftoff_file::write_model(&file).map_err(|error| match error {
            WriteError::NewerVersion(_) => FileProblem::NewerVersion,
            WriteError::Invalid(_) => FileProblem::Invalid,
        })?;
        write_file(&place, content.as_bytes())?;
        if place != *path && path.exists() {
            fs::remove_file(path)?;
        }
        document.file = file;
        document.folder = path.parent().map(Path::to_owned);
        document.stored = Some(Stored {
            path: place.canonicalize()?,
            content: content.into_bytes(),
        });
        self.view(id).ok_or(FileProblem::Inaccessible)
    }

    /// Adds the missing airfoils that are in `folder` as old `.airfoil` files.
    pub fn add_airfoils_from(&mut self, id: DocumentId, folder: &Path) -> Option<OpenModel> {
        let old_airfoils = OldAirfoils::new(&[folder.to_owned()]);
        let mut notes = Vec::new();
        let document = self.open.get_mut(&id)?;
        for name in missing_airfoils(&document.file, &self.library) {
            if let Some(airfoil) = old_airfoils.find(&name) {
                notes.extend(unclear_outline((&name, &airfoil)));
                document.file.airfoils.insert(name, airfoil);
            }
        }
        self.view(id).map(|view| OpenModel { notes, ..view })
    }

    /// The one of the model or, if it has none, the one from the settings.
    pub fn mode(&self, id: impl Into<Option<DocumentId>>) -> CalculationMode {
        let document = id.into().and_then(|id| self.open.get(&id));
        let own = document.and_then(|d| d.file.calculation_mode);
        own.map_or(self.default_mode, Into::into)
    }

    pub fn default_mode(&self) -> CalculationMode {
        self.default_mode
    }

    pub fn set_default_mode(&mut self, mode: CalculationMode) {
        if mode == self.default_mode {
            return;
        }
        self.default_mode = mode;
        for document in self.open.values_mut() {
            document.characteristics.clear();
        }
    }

    /// Keeps the airfoils of the user in another folder from now on. Copies the present ones there
    /// and leaves the old folder as it is.
    pub fn move_own_airfoils(&mut self, folder: PathBuf) -> io::Result<()> {
        copy_airfoils(&self.airfoil_folders.own, &folder)?;
        let folders = AirfoilFolders {
            shipped: self.airfoil_folders.shipped.clone(),
            own: folder,
        };
        self.library = open_library(&folders)?;
        self.airfoil_folders = folders;
        for document in self.open.values_mut() {
            document.characteristics.clear();
            document.coefficient_tables.clear();
        }
        Ok(())
    }

    /// `variants` are the ones on the screen. They can use other airfoils than the file.
    pub fn search_airfoils(
        &self,
        id: impl Into<Option<DocumentId>>,
        variants: &[Variant],
        text: &str,
        thickness: ThicknessRange,
    ) -> Option<AirfoilSearch> {
        let id = id.into();
        let mut in_model = match id {
            Some(id) => self.open.get(&id)?.file.airfoils.clone(),
            None => BTreeMap::new(),
        };
        for name in airfoil_names(variants) {
            if let Some(airfoil) = self.airfoil(id, &name) {
                in_model.insert(name, airfoil);
            }
        }
        let own_folder = &self.airfoil_folders.own;
        let found = airfoils::search(&in_model, &self.library, own_folder, text, thickness);
        Some(found)
    }

    /// Imports `.airfoil` and `.dat` files into the library.
    pub fn import_airfoils(&mut self, source: &AirfoilSource) -> io::Result<ImportReport> {
        let own = &self.airfoil_folders.own;
        let report = match source {
            AirfoilSource::Files(paths) => import_files(paths, &self.library, own)?,
            AirfoilSource::Folder(folder) => import_folder(folder, &self.library, own)?,
        };
        self.library = open_library(&self.airfoil_folders)?;
        Ok(report)
    }

    /// Imports airfoils of the old Liftoff. A changed one gets a name with the `label`.
    pub fn import_own_airfoils(
        &mut self,
        airfoils: &[OwnAirfoil],
        label: &str,
    ) -> io::Result<ImportReport> {
        let paths: Vec<_> = airfoils
            .iter()
            .map(|airfoil| airfoil.path.clone())
            .collect();
        let own = &self.airfoil_folders.own;
        let report = import_own_versions(&paths, &self.library, own, label)?;
        self.library = open_library(&self.airfoil_folders)?;
        Ok(report)
    }

    pub fn library(&self) -> &AirfoilLibrary {
        &self.library
    }

    /// Adds polars to an airfoil that has none, in the library and in all open models.
    pub fn add_polars(&mut self, name: &str, polars: &[Polar]) -> Result<(), ImportFailure> {
        if let Ok(mut airfoil) = self.library.load(name)
            && airfoil.polars.is_empty()
        {
            airfoil.polars = polars.to_vec();
            let AirfoilNameMatch::Found(name) = self.library.find(name) else {
                return Ok(());
            };
            let name = name.to_owned();
            self.library
                .save(&self.airfoil_folders.own, &name, airfoil)?;
        }
        for document in self.open.values_mut() {
            document.characteristics.remove(name);
            document.coefficient_tables.remove(name);
            if let Some(airfoil) = document.file.airfoils.get_mut(name)
                && airfoil.polars.is_empty()
            {
                airfoil.polars = polars.to_vec();
            }
        }
        Ok(())
    }

    /// Stores an airfoil of the user. A shipped one with this name stays, but the one of the user wins.
    ///
    /// The model `id` gets it too if it has an airfoil with this name. Then the result is true.
    pub fn save_airfoil(
        &mut self,
        id: impl Into<Option<DocumentId>>,
        name: &str,
        mut airfoil: Airfoil,
        is_new: bool,
    ) -> Result<bool, FileProblem> {
        let id = id.into();
        let own = &self.airfoil_folders.own;
        if is_new && !self.library.is_free(own, name) {
            return Err(FileProblem::NameTaken);
        }
        let before = self.airfoil(id, name);
        if before.is_none_or(|before| before.coordinates != airfoil.coordinates) {
            airfoil.outline_unclear = !goes_around(&airfoil.coordinates);
        }
        self.library.save(own, name, airfoil.clone())?;
        for document in self.open.values_mut() {
            document.characteristics.remove(name);
            document.coefficient_tables.remove(name);
        }
        let document = id.and_then(|id| self.open.get_mut(&id));
        let in_model = document.and_then(|d| d.file.airfoils.get_mut(name));
        let is_in_model = in_model.is_some();
        if let Some(in_model) = in_model {
            *in_model = airfoil;
        }
        Ok(is_in_model)
    }

    /// Moves an airfoil of the user to the trash. The models `users` keep a copy.
    pub fn delete_airfoil(
        &mut self,
        name: &str,
        users: &[DocumentId],
    ) -> Result<Option<DeletedFile>, FileProblem> {
        let path = self.library.path_in(&self.airfoil_folders.own, name);
        let path = path.ok_or(FileProblem::Inaccessible)?.to_owned();
        if let Ok(airfoil) = self.library.load(name) {
            for id in users {
                if let Some(document) = self.open.get_mut(id) {
                    let airfoils = &mut document.file.airfoils;
                    airfoils.entry(name.to_owned()).or_insert(airfoil.clone());
                }
            }
        }
        let deleted = DeletedFile::delete(&path)?;
        self.library = open_library(&self.airfoil_folders)?;
        for document in self.open.values_mut() {
            document.characteristics.remove(name);
            document.coefficient_tables.remove(name);
        }
        Ok(deleted)
    }

    /// Fails if the user has another airfoil with this name by now.
    pub fn restore_airfoil(
        &mut self,
        name: &str,
        deleted: &DeletedFile,
    ) -> Result<(), FileProblem> {
        let own = &self.airfoil_folders.own;
        let path = own.join(deleted.path().file_name().unwrap_or_default());
        if self.is_own_airfoil(name) || path.exists() {
            return Err(FileProblem::NameTaken);
        }
        deleted.restore_to(&path)?;
        self.library = open_library(&self.airfoil_folders)?;
        for document in self.open.values_mut() {
            document.characteristics.remove(name);
            document.coefficient_tables.remove(name);
        }
        Ok(())
    }

    /// Whether the user imported or changed the airfoil.
    pub fn is_own_airfoil(&self, name: &str) -> bool {
        let entries = self.library.entries().iter();
        let mut own = entries.filter(|e| e.is_in(&self.airfoil_folders.own));
        own.any(|e| e.name == name)
    }

    /// From the model or, if the model does not have it, from the library.
    pub fn airfoil(&self, id: impl Into<Option<DocumentId>>, name: &str) -> Option<Airfoil> {
        let document = id.into().and_then(|id| self.open.get(&id));
        let in_model = document.and_then(|d| d.file.airfoils.get(name));
        in_model.cloned().or_else(|| self.library.load(name).ok())
    }

    /// The prepared airfoils of a variant. Unknown or damaged ones are left out.
    pub fn characteristics(
        &mut self,
        id: DocumentId,
        variant: &Variant,
    ) -> Option<&AirfoilCharacteristicsByName> {
        let mode = self.mode(id);
        let document = self.open.get_mut(&id)?;
        for name in airfoil_names(std::slice::from_ref(variant)) {
            if document.characteristics.contains_key(&name) {
                continue;
            }
            let airfoil = match document.file.airfoils.get(&name) {
                Some(airfoil) => Some(airfoil.to_domain()),
                None => self.library.load(&name).ok().map(|a| a.to_domain()),
            };
            let characteristics = airfoil.and_then(|a| AirfoilCharacteristics::new(&a, mode).ok());
            if let Some(characteristics) = characteristics {
                document.characteristics.insert(name, characteristics);
            }
        }
        Some(&document.characteristics)
    }

    /// Of the airfoils of a variant, as far as they are known. The caller computes the missing ones
    /// without holding the lock and gives them to [`Self::keep_coefficient_table`].
    pub fn coefficient_tables(&self, id: DocumentId, variant: &Variant) -> KnownTables {
        let mut result = KnownTables::default();
        for name in airfoil_names(std::slice::from_ref(variant)) {
            let known = self
                .open
                .get(&id)
                .and_then(|d| d.coefficient_tables.get(&name));
            if let Some(table) = known {
                result.tables.insert(name, Arc::clone(table));
            } else if let Some(airfoil) = self.airfoil(id, &name) {
                result.missing.push((name, airfoil));
            }
        }
        result
    }

    /// Forgets the table if the airfoil has changed since.
    pub fn keep_coefficient_table(
        &mut self,
        id: DocumentId,
        (name, airfoil): (String, Airfoil),
        table: Arc<CoefficientTable>,
    ) {
        if self.airfoil(id, &name) == Some(airfoil)
            && let Some(document) = self.open.get_mut(&id)
        {
            document.coefficient_tables.insert(name, table);
        }
    }

    fn add(
        &mut self,
        file: ModelFile,
        stored: Option<Stored>,
        folder: Option<PathBuf>,
        notes: Vec<Note>,
    ) -> OpenModel {
        self.last_id += 1;
        let document = Document {
            file,
            stored,
            folder,
            characteristics: BTreeMap::new(),
            coefficient_tables: BTreeMap::new(),
        };
        let view = OpenModel {
            notes,
            ..view(self.last_id, &document, &self.library)
        };
        self.open.insert(self.last_id, document);
        view
    }

    pub fn view(&self, id: DocumentId) -> Option<OpenModel> {
        Some(view(id, self.open.get(&id)?, &self.library))
    }

    pub fn id_of(&self, path: &Path) -> Option<DocumentId> {
        let is_path = |d: &Document| d.stored.as_ref().is_some_and(|s| s.path == path);
        self.open
            .iter()
            .find(|(_, d)| is_path(d))
            .map(|(id, _)| *id)
    }
}

fn open_library(folders: &AirfoilFolders) -> io::Result<AirfoilLibrary> {
    AirfoilLibrary::open(&[&folders.shipped, &folders.own])
}

fn view(id: DocumentId, document: &Document, library: &AirfoilLibrary) -> OpenModel {
    let mut variants = document.file.variants.clone();
    variants.iter_mut().for_each(fill_missing_offsets);
    OpenModel {
        id,
        name: document.file.name.clone(),
        description: document.file.description.clone(),
        calculation_mode: document.file.calculation_mode,
        variants,
        missing_airfoils: missing_airfoils(&document.file, library),
        is_saved: document.stored.is_some(),
        notes: Vec::new(),
    }
}

fn note(note: &ImportNote) -> Option<Note> {
    let variant = |name: &String| name.clone();
    Some(match note {
        ImportNote::IncompleteVariantSkipped { variant: v } => Note::VariantSkipped {
            variant: variant(v),
        },
        ImportNote::PanelBreakConflict { variant: v, .. } => Note::PanelBreakConflict {
            variant: variant(v),
        },
        ImportNote::PanelBreakWithoutSweep { variant: v } => Note::PanelBreakWithoutSweep {
            variant: variant(v),
        },
        ImportNote::PanelBreakSkipped { variant: v, .. } => Note::PanelBreakSkipped {
            variant: variant(v),
        },
        ImportNote::PanelBreakOutOfOrder { variant: v, .. } => Note::PanelBreakOutOfOrder {
            variant: variant(v),
        },
        ImportNote::IncompleteTailSkipped { variant: v } => Note::TailSkipped {
            variant: variant(v),
        },
        // `OpenModel::missing_airfoils` has them.
        ImportNote::AirfoilMissing { .. } => return None,
    })
}

fn unclear_outline((name, airfoil): (&String, &Airfoil)) -> Option<Note> {
    airfoil.outline_unclear.then(|| Note::AirfoilUnclear {
        airfoil: name.clone(),
    })
}

pub fn airfoil_names(variants: &[Variant]) -> BTreeSet<String> {
    let sections = variants.iter().flat_map(|v| &v.wing.sections);
    sections.filter_map(|s| s.airfoil.clone()).collect()
}

pub fn missing_airfoils(file: &ModelFile, library: &AirfoilLibrary) -> Vec<String> {
    airfoil_names(&file.variants)
        .into_iter()
        .filter(|name| !file.airfoils.contains_key(name))
        .filter(|name| !matches!(library.find(name), AirfoilNameMatch::Found(_)))
        .collect()
}

/// The prepared airfoils of a variant, only from the file itself.
pub fn file_characteristics(
    file: &ModelFile,
    variant: &Variant,
    mode: CalculationMode,
) -> AirfoilCharacteristicsByName {
    let names = airfoil_names(std::slice::from_ref(variant)).into_iter();
    let airfoils = names.filter_map(|name| {
        let airfoil = file.airfoils.get(&name)?.to_domain();
        Some((name, AirfoilCharacteristics::new(&airfoil, mode).ok()?))
    });
    airfoils.collect()
}

/// A file holds all airfoils it uses, so that it works on its own.
fn add_used_library_airfoils(file: &mut ModelFile, library: &AirfoilLibrary) {
    for name in airfoil_names(&file.variants) {
        if !file.airfoils.contains_key(&name)
            && let Ok(airfoil) = library.load(&name)
        {
            file.airfoils.insert(name, airfoil);
        }
    }
}

pub struct OldModel {
    pub file: ModelFile,
    pub notes: Vec<Note>,
}

/// The airfoils come from `airfoils` and then from the library.
pub fn read_old_model(
    path: &Path,
    content: &[u8],
    airfoils: &OldAirfoils,
    library: &AirfoilLibrary,
) -> Result<OldModel, FileProblem> {
    let imported = import_model(content, &stem(path), |name| {
        airfoils.find(name).or_else(|| library.load(name).ok())
    })
    .map_err(|error| match error {
        ImportError::NoUsableVariant => FileProblem::NoWing,
        _ => FileProblem::Unreadable,
    })?;
    let mut notes: Vec<Note> = imported.notes.iter().filter_map(note).collect();
    notes.extend(imported.file.airfoils.iter().filter_map(unclear_outline));
    Ok(OldModel {
        file: imported.file,
        notes,
    })
}

fn rename_airfoils(file: &mut ModelFile, renamed: &[Renamed]) {
    for name in airfoil_names(&file.variants) {
        let to = renamed.iter().find(|renamed| {
            matches!(
                find_airfoil_name(&name, &[&renamed.from]),
                AirfoilNameMatch::Found(_)
            )
        });
        let Some(Renamed { to, .. }) = to else {
            continue;
        };
        if let Some(airfoil) = file.airfoils.remove(&name) {
            file.airfoils.insert(to.clone(), airfoil);
        }
        let sections = file.variants.iter_mut().flat_map(|v| &mut v.wing.sections);
        for section in sections {
            if section.airfoil.as_ref() == Some(&name) {
                section.airfoil = Some(to.clone());
            }
        }
    }
}

/// Where the copy of an old model goes if nothing is in the way.
pub fn place_in(folder: &Path, name: &str) -> PathBuf {
    folder.join(file_name_for(name))
}

/// Without the characters that Windows does not allow in file names.
fn file_name_for(name: &str) -> String {
    let name = name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "-");
    format!("{name}.{MODEL_EXTENSION}")
}

fn free_place(folder: &Path, name: &str) -> PathBuf {
    let numbered = (2..).map(|number| place_in(folder, &format!("{name} {number}")));
    std::iter::once(place_in(folder, name))
        .chain(numbered)
        .find(|place| !place.exists())
        .expect("there is always another number")
}

fn is_named(content: &[u8], name: &str) -> bool {
    matches!(liftoff_file::read(content), Ok(LiftoffFile::Model(file)) if file.name == name)
}

/// The old Liftoff keeps its airfoils in a folder next to the models.
fn usual_airfoil_folders(model: &Path) -> Vec<PathBuf> {
    let folder = model.parent().unwrap_or(Path::new("."));
    vec![
        folder.to_owned(),
        folder.join("airfoils"),
        folder.join("../airfoils"),
    ]
}

/// `.airfoil` files of the old Liftoff. The file name is the name of the airfoil.
#[derive(Default)]
pub struct OldAirfoils {
    files: BTreeMap<String, PathBuf>,
}

impl OldAirfoils {
    fn new(folders: &[PathBuf]) -> Self {
        // A folder that does not exist has no airfoils.
        let entries = folders.iter().flat_map(fs::read_dir).flatten().flatten();
        let paths = entries.map(|entry| entry.path());
        Self::from_files(paths.filter(|path| has_extension(path, OLD_AIRFOIL_EXTENSION)))
    }

    /// If two files have the same name, the first one counts.
    pub fn from_files(paths: impl IntoIterator<Item = PathBuf>) -> Self {
        let mut files = BTreeMap::new();
        for path in paths {
            files.entry(stem(&path)).or_insert(path);
        }
        Self { files }
    }

    pub fn files(&self) -> impl Iterator<Item = &PathBuf> {
        self.files.values()
    }

    fn find(&self, name: &str) -> Option<Airfoil> {
        let available: Vec<&str> = self.files.keys().map(String::as_str).collect();
        let AirfoilNameMatch::Found(found) = find_airfoil_name(name, &available) else {
            return None;
        };
        let content = fs::read(&self.files[found]).ok()?;
        Some(import_airfoil(&content).ok()?.airfoil)
    }
}

/// Writes to a temporary file first, so that a crash never leaves half a model.
pub fn write_file(path: &Path, content: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let result = fs::File::create_new(&temporary)
        .and_then(|mut file| {
            file.write_all(content)?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        // The first error matters more than a leftover.
        let _ = fs::remove_file(&temporary);
    }
    result
}

pub fn has_extension(path: &Path, extension: &str) -> bool {
    let found = path.extension().and_then(OsStr::to_str);
    found.is_some_and(|e| e.eq_ignore_ascii_case(extension))
}

pub fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn stem(path: &Path) -> String {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    stem.trim().to_owned()
}

#[cfg(test)]
pub mod tests {
    use std::sync::LazyLock;

    use super::*;
    use crate::{calculation, samples};

    pub struct TestFolder(PathBuf);

    impl TestFolder {
        pub fn new() -> Self {
            let path = std::env::temp_dir().join(format!("liftoff-{}", uuid::Uuid::new_v4()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        pub fn file(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for TestFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    pub fn folders(own: PathBuf) -> AirfoilFolders {
        let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../data/airfoils");
        AirfoilFolders { shipped, own }
    }

    /// The airfoils that the app ships.
    pub fn library() -> &'static AirfoilLibrary {
        static LIBRARY: LazyLock<AirfoilLibrary> =
            LazyLock::new(|| open_library(&folders(PathBuf::from("no own airfoils"))).unwrap());
        &LIBRARY
    }

    pub fn test_documents() -> Documents {
        Documents::with_library(library().clone(), folders(PathBuf::from("no own airfoils")))
    }

    pub fn old_models() -> Vec<PathBuf> {
        let folder =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../adapters/tests/legacy_models");
        let entries = fs::read_dir(folder).unwrap();
        entries.map(|entry| entry.unwrap().path()).collect()
    }

    fn sample(documents: &mut Documents) -> OpenModel {
        documents.open_unsaved(samples::files().swap_remove(0))
    }

    #[test]
    fn an_unreadable_folder_with_own_airfoils_does_not_stop_the_start() {
        let folder = TestFolder::new();
        let own = folder.file("not a folder");
        fs::write(&own, "").unwrap();
        assert!(open_library(&folders(own.clone())).is_err());
        let documents = Documents::new(folders(own)).unwrap();
        assert_eq!(documents.library.entries(), library().entries());
    }

    #[test]
    fn a_saved_model_opens_again_with_the_changes() {
        let folder = TestFolder::new();
        let path = folder.file("My glider.liftoff");
        let mut documents = test_documents();
        let mut model = sample(&mut documents);
        model.variants[0].wing.sections[1].chord_mm = 222.0;
        let saved = documents
            .save(model.id, model.variants, &path, false)
            .unwrap();
        assert_eq!((saved.name.as_str(), saved.is_saved), ("My glider", true));

        let opened = test_documents().open(&path, &[]).unwrap();
        assert_eq!(opened.variants[0].wing.sections[1].chord_mm, 222.0);
        let airfoils = &documents.open[&model.id].file.airfoils;
        assert!(airfoils.keys().eq(["JX-GT3-100"]));
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
    }

    #[test]
    fn variants_and_descriptions_are_saved() {
        let folder = TestFolder::new();
        let path = folder.file("a.liftoff");
        let mut documents = test_documents();
        let model = sample(&mut documents);
        let original = &model.variants[0];
        let copy = samples::new_variant("Copy".to_owned(), Some(original.clone()));
        let fresh = samples::new_variant("Fresh".to_owned(), None);
        assert_eq!(copy.wing, original.wing);
        documents.describe(model.id, "For the slope");
        documents
            .save(model.id, vec![copy.clone(), fresh], &path, false)
            .unwrap();

        let opened = test_documents().open(&path, &[]).unwrap();
        assert_eq!(opened.description.as_deref(), Some("For the slope"));
        let names = opened.variants.iter().map(|v| v.name.as_str());
        assert!(names.eq(["Copy", "Fresh"]));

        documents.describe(model.id, "");
        documents.save(model.id, vec![copy], &path, false).unwrap();
        let opened = test_documents().open(&path, &[]).unwrap();
        assert_eq!((opened.description, opened.variants.len()), (None, 1));
    }

    #[test]
    fn a_model_can_have_its_own_calculation_mode() {
        let folder = TestFolder::new();
        let mut documents = test_documents();
        let other = sample(&mut documents).id;
        let model = sample(&mut documents);
        let id = model.id;
        let glide_ratio = |documents: &mut Documents, id| {
            let mode = documents.mode(id);
            let airfoils = documents.characteristics(id, &model.variants[0]).unwrap();
            calculation::design_model(&model.variants[0], airfoils, mode)
                .key_figures()
                .best_glide_ratio
        };
        let modern = glide_ratio(&mut documents, id);
        documents.set_mode(id, Some(liftoff_file::CalculationMode::Classic));
        let classic = glide_ratio(&mut documents, id);
        assert_ne!(classic, modern);
        assert_eq!(glide_ratio(&mut documents, other), modern);

        let path = folder.file("model.liftoff");
        documents
            .save(id, model.variants.clone(), &path, false)
            .unwrap();
        let mut reopened = test_documents();
        let id = reopened.open(&path, &[]).unwrap().id;
        assert_eq!(glide_ratio(&mut reopened, id), classic);

        reopened.set_mode(id, None);
        assert_eq!(glide_ratio(&mut reopened, id), modern);
        reopened.set_default_mode(CalculationMode::Classic);
        assert_eq!(glide_ratio(&mut reopened, id), classic);
    }

    #[test]
    fn a_renamed_model_renames_its_file_but_never_replaces_another_one() {
        let folder = TestFolder::new();
        let mut documents = test_documents();
        let model = sample(&mut documents);
        let first = folder.file("First.liftoff");
        documents
            .save(model.id, model.variants.clone(), &first, false)
            .unwrap();

        documents.rename(model.id, "Second".to_owned());
        documents
            .save(model.id, model.variants.clone(), &first, false)
            .unwrap();
        let second = folder.file("Second.liftoff").canonicalize().unwrap();
        assert_eq!(documents.path(model.id), Some(second.as_path()));
        assert!(!first.exists());

        fs::write(folder.file("Taken.liftoff"), "other").unwrap();
        documents.rename(model.id, "Taken".to_owned());
        let saved = documents
            .save(model.id, model.variants, &second, false)
            .unwrap();
        assert_eq!(saved.name, "Taken");
        assert_eq!(documents.path(model.id), Some(second.as_path()));
        assert_eq!(fs::read(folder.file("Taken.liftoff")).unwrap(), b"other");
    }

    #[test]
    fn opening_and_saving_changes_nothing() {
        for old in old_models() {
            let folder = TestFolder::new();
            let path = folder.file("model.liftoff");
            let mut documents = test_documents();
            let Ok(imported) = documents.open(&old, &[]) else {
                continue;
            };
            documents
                .save(imported.id, imported.variants, &path, false)
                .unwrap();
            let before = fs::read(&path).unwrap();
            let mut documents = test_documents();
            let model = documents.open(&path, &[]).unwrap();
            documents
                .save(model.id, model.variants, &path, false)
                .unwrap();
            assert_eq!(fs::read(&path).unwrap(), before, "{}", old.display());
        }
    }

    #[test]
    fn an_import_never_touches_the_old_file() {
        let folder = TestFolder::new();
        let old = folder.file("Quasar E.mdl");
        let source = old_models()
            .into_iter()
            .find(|p| p.ends_with("Quasar E.mdl"))
            .unwrap();
        fs::copy(source, &old).unwrap();
        let before = fs::read(&old).unwrap();

        let mut documents = test_documents();
        let model = documents.open(&old, &[]).unwrap();
        assert!(!model.is_saved);
        assert_eq!(documents.path(model.id), None);
        let (place, name) = documents.suggested_place(model.id).unwrap();
        assert_eq!(place, Some(folder.0.canonicalize().unwrap()));
        assert_eq!(name, "Quasar E.liftoff");
        documents
            .save(model.id, model.variants, &folder.file(&name), false)
            .unwrap();
        assert_eq!(fs::read(&old).unwrap(), before);
    }

    #[test]
    fn an_import_takes_the_airfoils_from_the_library() {
        let old = old_models()
            .into_iter()
            .find(|p| p.ends_with("Quasar E.mdl"));
        let model = test_documents().open(&old.unwrap(), &[]).unwrap();
        assert!(model.missing_airfoils.is_empty());
    }

    #[test]
    fn an_imported_airfoil_fills_a_gap_and_gets_polars() {
        let folder = TestFolder::new();
        let mut documents = Documents::new(folders(folder.file("own"))).unwrap();
        let mut model = sample(&mut documents);
        for section in &mut model.variants[0].wing.sections {
            section.airfoil = section.airfoil.take().map(|_| "My airfoil".to_owned());
        }
        let place = folder.file("model.liftoff");
        documents
            .save(model.id, model.variants.clone(), &place, false)
            .unwrap();
        let missing = |documents: &Documents| documents.view(model.id).unwrap().missing_airfoils;
        assert_eq!(missing(&documents), ["My airfoil"]);

        let coordinates = library().load("MH 32").unwrap().coordinates;
        let lines = coordinates.iter().map(|[x, y]| format!("{x} {y}\n"));
        let dat = folder.file("mine.dat");
        fs::write(&dat, format!("My airfoil\n{}", lines.collect::<String>())).unwrap();
        let report = documents
            .import_airfoils(&AirfoilSource::Files(vec![dat]))
            .unwrap();
        assert_eq!(report.imported, ["My airfoil"]);
        assert!(missing(&documents).is_empty());

        let polar_count = |documents: &mut Documents| {
            let airfoils = documents.characteristics(model.id, &model.variants[0]);
            airfoils.unwrap()["My airfoil"].polars.len()
        };
        assert_eq!(polar_count(&mut documents), 0);
        let polars = crate::wind_tunnel::polars(&coordinates);
        documents.add_polars("My airfoil", &polars).unwrap();
        assert_eq!(polar_count(&mut documents), polars.len());
    }

    #[test]
    fn an_airfoil_can_be_created_changed_and_deleted() {
        let folder = TestFolder::new();
        let mut documents = Documents::new(folders(folder.file("own"))).unwrap();
        let mut model = sample(&mut documents);
        let id = model.id;
        let mine = "My airfoil";
        let airfoil = crate::airfoils::new_airfoil();
        assert_eq!(
            documents.save_airfoil(id, mine, airfoil.clone(), true),
            Ok(false)
        );
        assert!(documents.is_own_airfoil(mine));
        for name in ["my AIRFOIL", "MH 32"] {
            let result = documents.save_airfoil(id, name, airfoil.clone(), true);
            assert_eq!(result, Err(FileProblem::NameTaken));
        }
        let mut few_points = airfoil.clone();
        few_points.coordinates.truncate(3);
        let result = documents.save_airfoil(id, mine, few_points, false);
        assert_eq!(result, Err(FileProblem::Invalid));

        model.variants[0].wing.sections[0].airfoil = Some(mine.to_owned());
        let deleted = documents.delete_airfoil(mine, &[id]).unwrap().unwrap();
        assert!(!documents.is_own_airfoil(mine));
        assert_eq!(documents.airfoil(id, mine), Some(airfoil));
        assert!(documents.delete_airfoil("MH 32", &[]).is_err());

        assert_eq!(documents.restore_airfoil(mine, &deleted), Ok(()));
        assert!(documents.is_own_airfoil(mine));
        let again = documents.restore_airfoil(mine, &deleted);
        assert_eq!(again, Err(FileProblem::NameTaken));
    }

    #[test]
    fn the_library_works_without_a_model() {
        let folder = TestFolder::new();
        let mut documents = Documents::new(folders(folder.file("own"))).unwrap();
        let mine = "My airfoil";
        let airfoil = crate::airfoils::new_airfoil();
        let saved = documents.save_airfoil(None, mine, airfoil.clone(), true);
        assert_eq!(saved, Ok(false));
        assert_eq!(documents.airfoil(None, mine), Some(airfoil));

        let found = documents.search_airfoils(None, &[], mine, ThicknessRange::default());
        let found = serde_json::to_value(found.unwrap()).unwrap();
        assert_eq!(found["hits"][0]["name"], mine);
        assert_eq!(found["hits"][0]["isInModel"], false);
    }

    #[test]
    fn a_copy_is_a_model_of_its_own() {
        let folder = TestFolder::new();
        let mut documents = test_documents();
        let original = sample(&mut documents);
        let mut copy = || {
            let variants = original.variants.clone();
            documents.copy(original.id, "Copy", variants, &folder.file("models"))
        };
        assert_eq!(copy().unwrap().name, "Copy");
        assert_eq!(copy().unwrap().name, "Copy 2");
        let id_of = |name: &str| {
            let content = fs::read(folder.file("models").join(name)).unwrap();
            let LiftoffFile::Model(file) = liftoff_file::read(&content).unwrap() else {
                panic!("{name} is no model");
            };
            file.id
        };
        assert_ne!(id_of("Copy.liftoff"), id_of("Copy 2.liftoff"));
    }

    #[test]
    fn a_changed_airfoil_reaches_the_model() {
        let folder = TestFolder::new();
        let mut documents = Documents::new(folders(folder.file("own"))).unwrap();
        let model = sample(&mut documents);
        let (id, name) = (model.id, "JX-GT3-100");
        // A saved model has its own copies of the airfoils.
        let place = folder.file("a.liftoff");
        let variants = model.variants.clone();
        documents.save(id, variants, &place, false).unwrap();
        let zero_lift_angle = |documents: &mut Documents| {
            let airfoils = documents.characteristics(id, &model.variants[0]).unwrap();
            airfoils[name].zero_lift_angle_degrees
        };
        let before = zero_lift_angle(&mut documents);
        let original = documents.airfoil(id, name).unwrap();
        let mut thicker = original.clone();
        for point in &mut thicker.coordinates {
            point[1] *= 1.5;
        }
        assert_eq!(documents.save_airfoil(id, name, thicker, false), Ok(true));
        assert_ne!(zero_lift_angle(&mut documents), before);

        documents.delete_airfoil(name, &[]).unwrap();
        assert_eq!(
            documents.library.load(name).unwrap().coordinates,
            original.coordinates
        );
    }

    #[test]
    fn own_airfoils_move_to_another_folder() {
        let folder = TestFolder::new();
        let (old, new) = (folder.file("old"), folder.file("new"));
        let mut documents = Documents::new(folders(old.clone())).unwrap();
        let airfoil = library().load("MH 32").unwrap();
        let mine = "My airfoil";
        documents.library.save(&old, mine, airfoil).unwrap();
        documents.move_own_airfoils(new.clone()).unwrap();
        documents.move_own_airfoils(new.clone()).unwrap();

        let is_in = |documents: &Documents, folder: &Path| {
            let mut entries = documents.library.entries().iter();
            entries.any(|e| e.name == mine && e.is_in(folder))
        };
        assert!(is_in(&documents, &new));
        assert_eq!(fs::read_dir(&new).unwrap().count(), 1);
        assert!(is_in(&Documents::new(folders(old.clone())).unwrap(), &old));
    }

    #[test]
    fn missing_airfoils_are_found_in_a_folder() {
        let folder = TestFolder::new();
        let old = old_models()
            .into_iter()
            .find(|p| p.ends_with("Quasar E.mdl"))
            .unwrap();
        let mut documents =
            Documents::with_library(AirfoilLibrary::default(), folders(PathBuf::new()));
        let model = documents.open(&old, &[]).unwrap();
        assert_eq!(model.missing_airfoils, ["MH 32"]);

        // The nose is missing.
        let outline = r#"<airfoil><coordinates>
            <point x="50" y="5"/><point x="100" y="0"/>
            <point x="50" y="-3"/><point x="100" y="0"/>
        </coordinates></airfoil>"#;
        fs::write(folder.file("mh 32.airfoil"), outline).unwrap();
        let model = documents.add_airfoils_from(model.id, &folder.0).unwrap();
        assert!(model.missing_airfoils.is_empty());
        let note = Note::AirfoilUnclear {
            airfoil: "MH 32".to_owned(),
        };
        assert_eq!(model.notes, [note]);
    }

    #[test]
    fn filled_sweep_offsets_do_not_change_the_result() {
        for old in old_models() {
            let mut documents = test_documents();
            let Ok(model) = documents.open(&old, &[]) else {
                continue;
            };
            for mut variant in model.variants {
                for section in &mut variant.wing.sections {
                    section.airfoil = section.airfoil.take().map(|_| "JX-GT3-100".to_owned());
                }
                let airfoils = documents
                    .characteristics(model.id, &variant)
                    .unwrap()
                    .clone();
                let filled =
                    calculation::design_model(&variant, &airfoils, documents.mode(model.id));
                remove_filled_offsets(&mut variant);
                let original =
                    calculation::design_model(&variant, &airfoils, documents.mode(model.id));
                assert_eq!(
                    format!("{filled:.6?}"),
                    format!("{original:.6?}"),
                    "{}",
                    old.display()
                );
            }
        }
    }

    #[test]
    fn a_file_changed_by_another_program_is_not_overwritten() {
        let folder = TestFolder::new();
        let path = folder.file("a.liftoff");
        let mut documents = test_documents();
        let model = sample(&mut documents);
        let saved = documents
            .save(model.id, model.variants, &path, false)
            .unwrap();
        fs::write(&path, "other").unwrap();

        let result = documents.save(saved.id, saved.variants.clone(), &path, false);
        assert_eq!(result.unwrap_err(), FileProblem::ChangedOutside);
        assert_eq!(fs::read(&path).unwrap(), b"other");
        documents
            .save(saved.id, saved.variants, &path, true)
            .unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_path_through_a_link_is_the_same_file() {
        let folder = TestFolder::new();
        let path = folder.file("a.liftoff");
        let link = folder.file("link");
        std::os::unix::fs::symlink(&folder.0, &link).unwrap();
        let mut documents = test_documents();
        let model = sample(&mut documents);
        let saved = documents
            .save(model.id, model.variants, &path, false)
            .unwrap();
        fs::write(&path, "other").unwrap();

        let result = documents.save(saved.id, saved.variants, &link.join("a.liftoff"), false);
        assert_eq!(result.unwrap_err(), FileProblem::ChangedOutside);
    }

    #[test]
    fn a_copy_gets_its_own_id() {
        let folder = TestFolder::new();
        let mut documents = test_documents();
        let model = sample(&mut documents);
        let first = documents
            .save(model.id, model.variants, &folder.file("a.liftoff"), false)
            .unwrap();
        let first_id = documents.open[&first.id].file.id.clone();
        documents
            .save(first.id, first.variants, &folder.file("b.liftoff"), false)
            .unwrap();
        assert_ne!(documents.open[&first.id].file.id, first_id);
    }

    #[test]
    fn a_file_of_another_open_model_is_not_overwritten() {
        let folder = TestFolder::new();
        let path = folder.file("a.liftoff");
        let mut documents = test_documents();
        let first = sample(&mut documents);
        documents
            .save(first.id, first.variants, &path, false)
            .unwrap();
        let second = sample(&mut documents);
        let result = documents.save(second.id, second.variants, &path, true);
        assert_eq!(result.unwrap_err(), FileProblem::OpenElsewhere);
    }

    #[test]
    fn opening_a_file_twice_gives_the_same_document() {
        let folder = TestFolder::new();
        let path = folder.file("a.liftoff");
        let mut documents = test_documents();
        let model = sample(&mut documents);
        documents
            .save(model.id, model.variants, &path, false)
            .unwrap();
        assert_eq!(documents.open(&path, &[]).unwrap().id, model.id);
    }

    #[test]
    fn a_damaged_file_is_reported() {
        let folder = TestFolder::new();
        for name in ["a.liftoff", "a.mdl"] {
            fs::write(folder.file(name), "{ no model").unwrap();
            let result = test_documents().open(&folder.file(name), &[]);
            assert_eq!(result.unwrap_err(), FileProblem::Unreadable);
        }
        let result = test_documents().open(&folder.file("none.liftoff"), &[]);
        assert_eq!(result.unwrap_err(), FileProblem::Inaccessible);
    }
}
