//! Finds the files of the old Liftoff that belong to the user. Only reads them.

use std::path::{Path, PathBuf};
use std::{env, fs};

use liftoff_adapters::airfoil_library::{AirfoilLibrary, OwnAirfoil};
use liftoff_adapters::liftoff_file::{ModelFile, Variant};
use liftoff_core::model::CalculationMode;
use liftoff_use_cases::calculation::{KeyFigures, design_model};
use liftoff_use_cases::model_files::{
    OLD_AIRFOIL_EXTENSION, OLD_MODEL_EXTENSION, OldAirfoils, file_characteristics, has_extension,
    missing_airfoils, read_old_model,
};
use liftoff_use_cases::sweep::fill_missing_offsets;
use serde::Serialize;

use crate::documents::{FailedFile, FileProblem, place_in};

/// Enough for a copy of both old folders. Keeps the search short if the user chooses a large
/// folder.
const MAX_DEPTH: u32 = 3;
/// The old Liftoff keeps its own samples here.
const SAMPLE_FOLDER: &str = "samplemodels";

#[derive(Debug, Default)]
pub struct Files {
    models: Vec<PathBuf>,
    /// If two files have the same name, the first one counts.
    airfoils: Vec<PathBuf>,
}

/// The files of the user from the last look.
#[derive(Default)]
pub struct OldLiftoff {
    models: Vec<PathBuf>,
    airfoils: OldAirfoils,
    own_airfoils: Vec<OwnAirfoil>,
}

/// What the user can copy.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OldLiftoffView {
    models: Vec<OldModelView>,
    failed: Vec<FailedFile>,
    /// Shipped or own ones. Telling them apart takes time, see [`OwnAirfoilView`].
    has_airfoils: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct OldModelView {
    name: String,
    /// The first one, for the picture.
    variant: Variant,
    variant_count: usize,
    missing_airfoils: Vec<String>,
    /// The new folder has a model with this name.
    is_present: bool,
    /// Of the first variant, as the old Liftoff calculates.
    before: KeyFigures,
    now: KeyFigures,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnAirfoilView {
    name: String,
    /// The library has another airfoil with this name.
    is_changed: bool,
}

impl From<&OwnAirfoil> for OwnAirfoilView {
    fn from(airfoil: &OwnAirfoil) -> Self {
        Self {
            name: airfoil.name.clone(),
            is_changed: airfoil.is_changed,
        }
    }
}

impl OldLiftoff {
    /// Leaves out the own airfoils. `target` is the folder for the copied models.
    pub fn read(files: Files, library: &AirfoilLibrary, target: &Path) -> (Self, OldLiftoffView) {
        let airfoils = OldAirfoils::from_files(files.airfoils);
        let mut models = Vec::new();
        let mut views = Vec::new();
        let mut failed = Vec::new();
        for path in files.models {
            let content = fs::read(&path).map_err(FileProblem::from);
            match content.and_then(|c| Ok(read_old_model(&path, &c, &airfoils, library)?)) {
                Ok(old) => {
                    views.push(OldModelView::new(old.file, library, target));
                    models.push(path);
                }
                Err(problem) => failed.push(FailedFile::new(&path, problem)),
            }
        }
        let view = OldLiftoffView {
            models: views,
            failed,
            has_airfoils: airfoils.files().next().is_some(),
        };
        let old = Self {
            models,
            airfoils,
            own_airfoils: Vec::new(),
        };
        (old, view)
    }

    pub fn model(&self, index: usize) -> Option<&Path> {
        self.models.get(index).map(PathBuf::as_path)
    }

    pub fn airfoils(&self) -> &OldAirfoils {
        &self.airfoils
    }

    pub fn airfoil_files(&self) -> Vec<PathBuf> {
        self.airfoils.files().cloned().collect()
    }

    /// Empty until [`set_own_airfoils`](Self::set_own_airfoils).
    pub fn own_airfoils(&self) -> &[OwnAirfoil] {
        &self.own_airfoils
    }

    pub fn set_own_airfoils(&mut self, own_airfoils: Vec<OwnAirfoil>) {
        self.own_airfoils = own_airfoils;
    }
}

impl OldLiftoffView {
    pub fn is_empty(&self) -> bool {
        self.models.is_empty() && self.failed.is_empty() && !self.has_airfoils
    }
}

impl OldModelView {
    fn new(file: ModelFile, library: &AirfoilLibrary, target: &Path) -> Self {
        let mut variant = file.variants[0].clone();
        fill_missing_offsets(&mut variant);
        Self {
            variant_count: file.variants.len(),
            missing_airfoils: missing_airfoils(&file, library),
            is_present: place_in(target, &file.name).exists(),
            before: key_figures(&file, &variant, CalculationMode::Classic),
            now: key_figures(&file, &variant, CalculationMode::Modern),
            name: file.name,
            variant,
        }
    }
}

/// An imported file holds all airfoils that anybody has.
fn key_figures(file: &ModelFile, variant: &Variant, mode: CalculationMode) -> KeyFigures {
    design_model(variant, &file_characteristics(file, variant, mode), mode).key_figures()
}

/// Where the old Liftoff keeps the files of this user. `None` on systems other than Windows.
pub fn installed_files() -> Option<Files> {
    if !cfg!(target_os = "windows") {
        return None;
    }
    let folder = |variable: &str| env::var_os(variable).map(PathBuf::from);
    let models = folder("APPDATA")?.join(r"LiftOff\Models");
    // The old Liftoff is a 32-bit program.
    let common = folder("CommonProgramFiles(x86)").or_else(|| folder("CommonProgramFiles"))?;
    let airfoils = common.join(r"STEPFOUR\airfoils");
    // Windows puts files here that an old program cannot write to the program folder. They win.
    let virtual_airfoils = folder("LOCALAPPDATA").map(|local| {
        let without_drive = airfoils.components().skip(2);
        local
            .join("VirtualStore")
            .join(without_drive.collect::<PathBuf>())
    });
    let mut files = files_in(&models);
    for folder in virtual_airfoils.iter().chain([&airfoils]) {
        files.airfoils.append(&mut files_in(folder).airfoils);
    }
    Some(files)
}

/// Looks for models and airfoils in a folder and its subfolders. Leaves out what cannot be read.
pub fn files_in(folder: &Path) -> Files {
    let mut files = Files::default();
    collect(folder, MAX_DEPTH, &mut files);
    files.models.sort();
    files.airfoils.sort();
    files
}

fn collect(folder: &Path, depth: u32, files: &mut Files) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            let is_sample = entry.file_name().eq_ignore_ascii_case(SAMPLE_FOLDER);
            if depth > 0 && !is_sample {
                collect(&path, depth - 1, files);
            }
        } else if has_extension(&path, OLD_MODEL_EXTENSION) {
            files.models.push(path);
        } else if has_extension(&path, OLD_AIRFOIL_EXTENSION) {
            files.airfoils.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use liftoff_adapters::airfoil_library::own_airfoils;

    use liftoff_use_cases::model_files::airfoil_names;

    use super::*;
    use crate::documents::Documents;
    use crate::documents::tests::{TestFolder, folders, old_models};

    const LABEL: &str = "own version";

    /// No shipped airfoil has this outline.
    const CHANGED_AIRFOIL: &str = r#"<airfoil><coordinates>
        <point x="100" y="0"/><point x="80" y="2.5"/><point x="60" y="5"/><point x="30" y="7"/><point x="10" y="5"/>
        <point x="0" y="0"/><point x="10" y="-2"/><point x="30" y="-2"/><point x="60" y="-1"/>
        <point x="80" y="-0.5"/>
        <point x="100" y="0"/>
    </coordinates></airfoil>"#;

    fn old_files(folder: &TestFolder, models: &[&str]) -> PathBuf {
        let old = folder.file("old");
        for name in ["Models", "airfoils", "samplemodels"] {
            fs::create_dir_all(old.join(name)).unwrap();
        }
        for name in models {
            let source = old_models().into_iter().find(|path| path.ends_with(name));
            fs::copy(source.unwrap(), old.join("Models").join(name)).unwrap();
        }
        old
    }

    #[test]
    fn only_files_of_the_user_are_found() {
        let folder = TestFolder::new();
        let old = old_files(&folder, &["Quasar E.mdl", "ASK 13.mdl"]);
        fs::copy(
            old.join("Models/ASK 13.mdl"),
            old.join("samplemodels/Sample.mdl"),
        )
        .unwrap();
        fs::write(old.join("Models/broken.mdl"), "no xml").unwrap();
        fs::write(old.join("airfoils/MH 32.airfoil"), CHANGED_AIRFOIL).unwrap();
        fs::write(old.join("airfoils/Mine.airfoil"), CHANGED_AIRFOIL).unwrap();

        let documents = Documents::new(folders(folder.file("own"))).unwrap();
        let target = folder.file("new");
        let (old, view) = OldLiftoff::read(files_in(&old), documents.library(), &target);
        let names: Vec<_> = view.models.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["ASK 13", "Quasar E"]);
        assert_eq!(view.failed[0].file_name, "broken.mdl");
        assert!(view.has_airfoils);
        let airfoils = own_airfoils(&old.airfoil_files(), documents.library(), LABEL);
        let airfoils = airfoils.iter().map(|a| (a.name.as_str(), a.is_changed));
        assert!(airfoils.eq([("MH 32", true), ("Mine", false)]));
    }

    #[test]
    fn the_first_view_shows_what_the_new_calculation_changes() {
        let folder = TestFolder::new();
        let old = old_files(&folder, &["ASK 13.mdl"]);
        let documents = Documents::new(folders(folder.file("own"))).unwrap();
        let target = folder.file("new");
        let (_, view) = OldLiftoff::read(files_in(&old), documents.library(), &target);
        let [before, now] = [&view.models[0].before, &view.models[0].now]
            .map(|figures| figures.safe_center_of_gravity_mm.unwrap());
        assert!((before - 50.3).abs() < 0.1, "{before}");
        assert!((now - 45.3).abs() < 0.1, "{now}");
    }

    #[test]
    fn a_model_without_airfoil_names_the_reason() {
        let folder = TestFolder::new();
        let old = old_files(&folder, &[]);
        let model = r#"<modell><varianten><variante name="V1">
            <ProfilInnen/><ProfilAussen/><Spannweite>1500</Spannweite>
            <Flaechenbelastung>40</Flaechenbelastung><Wurzeltiefe>200</Wurzeltiefe>
            <TiefeRandbogen>120</TiefeRandbogen>
            <Stabilitaetsmass>8</Stabilitaetsmass><Schwerpunkt>0.7</Schwerpunkt>
        </variante></varianten></modell>"#;
        fs::write(old.join("Models/Draft.mdl"), model).unwrap();
        let documents = Documents::new(folders(folder.file("own"))).unwrap();
        let target = folder.file("new");
        let (_, view) = OldLiftoff::read(files_in(&old), documents.library(), &target);
        let now = serde_json::to_value(&view.models[0].now).unwrap();
        assert_eq!(now["problem"]["kind"], "missingAirfoil", "{now}");
    }

    #[test]
    fn a_copied_model_keeps_the_changed_airfoil() {
        let folder = TestFolder::new();
        let old_folder = old_files(&folder, &["Quasar E.mdl"]);
        fs::write(old_folder.join("airfoils/MH 32.airfoil"), CHANGED_AIRFOIL).unwrap();
        let before = fs::read(old_folder.join("Models/Quasar E.mdl")).unwrap();
        let mut documents = Documents::new(folders(folder.file("own"))).unwrap();
        let shipped = documents.library().load("MH 32").unwrap();
        let target = folder.file("new");
        let mut copy = || {
            let files = files_in(&old_folder);
            let (mut old, view) = OldLiftoff::read(files, documents.library(), &target);
            let own = own_airfoils(&old.airfoil_files(), documents.library(), LABEL);
            old.set_own_airfoils(own);
            let report = documents.import_own_airfoils(old.own_airfoils(), LABEL);
            let model = documents
                .copy_old_model(
                    old.model(0).unwrap(),
                    old.airfoils(),
                    &report.unwrap().renamed,
                    &target,
                )
                .unwrap();
            (view, old, model)
        };
        let (view, _, model) = copy();
        assert!(!view.models[0].is_present);
        assert!(model.is_saved && model.missing_airfoils.is_empty());
        let used = airfoil_names(&model.variants);
        assert!(used.iter().eq(["MH 32 (own version)"]));

        let (view, old, second) = copy();
        assert!(view.models[0].is_present && old.own_airfoils().is_empty());
        assert_eq!(second.name, "Quasar E 2");

        assert_eq!(documents.library().load("MH 32").unwrap(), shipped);
        assert_eq!(
            fs::read(old_folder.join("Models/Quasar E.mdl")).unwrap(),
            before
        );
    }
}
