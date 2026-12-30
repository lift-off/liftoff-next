//! Finds the files of the old Liftoff that belong to the user. Only reads them.

use std::fs;
use std::path::{Path, PathBuf};

use liftoff_adapters::airfoil_library::{AirfoilLibrary, OwnAirfoil};
use liftoff_adapters::liftoff_file::{ModelFile, Variant};
use liftoff_core::model::CalculationMode;
use serde::Serialize;

use crate::calculation::{KeyFigures, design_model};
use crate::model_files::{
    OLD_AIRFOIL_EXTENSION, OLD_MODEL_EXTENSION, OldAirfoils, file_characteristics, file_name,
    has_extension, missing_airfoils, place_in, read_old_model,
};
use crate::sweep::fill_missing_offsets;

/// Enough for a copy of both old folders. Keeps the search short if the user chooses a large
/// folder.
const MAX_DEPTH: u32 = 3;
/// The old Liftoff keeps its own samples here.
const SAMPLE_FOLDER: &str = "samplemodels";

#[derive(Debug, Default)]
pub struct Files {
    pub models: Vec<PathBuf>,
    /// If two files have the same name, the first one counts.
    pub airfoils: Vec<PathBuf>,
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
    pub models: Vec<OldModelView>,
    pub failed: Vec<UnreadableFile>,
    /// Shipped or own ones. Telling them apart takes time, see [`OwnAirfoilView`].
    pub has_airfoils: bool,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnreadableFile {
    pub file_name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OldModelView {
    pub name: String,
    /// The first one, for the picture.
    variant: Variant,
    variant_count: usize,
    missing_airfoils: Vec<String>,
    /// The new folder has a model with this name.
    pub is_present: bool,
    /// Of the first variant, as the old Liftoff calculates.
    pub before: KeyFigures,
    pub now: KeyFigures,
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
            let content = fs::read(&path).ok();
            match content.and_then(|c| read_old_model(&path, &c, &airfoils, library).ok()) {
                Some(old) => {
                    views.push(OldModelView::new(old.file, library, target));
                    models.push(path);
                }
                None => failed.push(UnreadableFile {
                    file_name: file_name(&path),
                }),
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
