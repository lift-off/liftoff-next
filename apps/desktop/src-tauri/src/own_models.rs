//! The files behind the list "My models".

use std::cmp::Reverse;
use std::fs;
use std::path::{Path, PathBuf};

use liftoff_adapters::liftoff_file::{self, LiftoffFile, ModelFile, Variant};
use liftoff_core::model::CalculationMode;
use liftoff_use_cases::model_files::{MODEL_EXTENSION, file_characteristics, has_extension};
use liftoff_use_cases::suggestions::{Suggestions, renew_suggestions};
use liftoff_use_cases::sweep::fill_missing_offsets;
use serde::Serialize;

use crate::documents::DocumentId;

/// Keeps the search short if the user chooses a large folder.
const MAX_DEPTH: u32 = 3;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnModel {
    path: PathBuf,
    /// The name of the file.
    name: String,
    /// Only the name. `None` for a model that is directly in the folder for models.
    folder: Option<String>,
    pub document_id: Option<DocumentId>,
    /// `None` if the file is damaged or written by a newer Liftoff.
    preview: Option<Preview>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Preview {
    /// The first one, for the picture.
    variant: Variant,
    suggestions: Suggestions,
    variant_count: usize,
}

/// The models in `folder` and its subfolders, and the `recent` ones in other places. The recent
/// ones come first, then the ones that changed last.
pub fn paths(folder: &Path, recent: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if let Ok(folder) = folder.canonicalize() {
        collect(&folder, MAX_DEPTH, &mut found);
    }
    found.retain(|path| !recent.contains(path));
    found.sort_by_cached_key(|path| Reverse(fs::metadata(path).and_then(|m| m.modified()).ok()));
    let present = recent.iter().filter(|path| path.exists());
    present.cloned().chain(found).collect()
}

fn collect(folder: &Path, depth: u32, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            if depth > 0 {
                collect(&path, depth - 1, found);
            }
        } else if has_extension(&path, MODEL_EXTENSION) {
            found.push(path);
        }
    }
}

impl OwnModel {
    /// `None` if the file holds something else than a model.
    ///
    /// `default_mode` is for models without a mode of their own.
    pub fn read(path: PathBuf, model_folder: &Path, default_mode: CalculationMode) -> Option<Self> {
        let content = fs::read(&path).unwrap_or_default();
        let preview = match liftoff_file::read(&content) {
            Ok(LiftoffFile::Model(file)) => Some(Preview::new(&file, default_mode)),
            Ok(LiftoffFile::Airfoil(_)) => return None,
            Err(_) => None,
        };
        let parent = path.parent().unwrap_or(&path);
        let is_direct = model_folder.canonicalize().is_ok_and(|f| f == parent);
        let text = |name: Option<&std::ffi::OsStr>| {
            let name = name.unwrap_or_default();
            name.to_string_lossy().into_owned()
        };
        Some(Self {
            name: text(path.file_stem()),
            folder: (!is_direct).then(|| text(parent.file_name())),
            document_id: None,
            preview,
            path,
        })
    }
}

impl Preview {
    fn new(file: &ModelFile, default_mode: CalculationMode) -> Self {
        let mode = file.calculation_mode.map_or(default_mode, Into::into);
        let mut variant = file.variants[0].clone();
        fill_missing_offsets(&mut variant);
        let airfoils = file_characteristics(file, &variant, mode);
        Self {
            suggestions: renew_suggestions(&mut variant.clone(), &airfoils, mode),
            variant_count: file.variants.len(),
            variant,
        }
    }
}

#[cfg(test)]
mod tests {
    use liftoff_use_cases::samples;

    use super::*;
    use crate::documents::tests::{TestFolder, test_documents};

    #[test]
    fn recent_models_come_first_and_other_folders_are_named() {
        let folder = TestFolder::new();
        let models = folder.file("models");
        let mut documents = test_documents();
        let mut save = |place: &str| {
            let path = folder.file(place);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let model = documents.open_unsaved(samples::new_model("New".to_owned()));
            let saved = documents.save(model.id, model.variants, &path, false);
            saved.unwrap();
            path.canonicalize().unwrap()
        };
        let direct = save("models/A.liftoff");
        let below = save("models/Club/B.liftoff");
        let elsewhere = save("other/C.liftoff");
        fs::write(models.join("Broken.liftoff"), "?").unwrap();

        let recent = [elsewhere.clone(), folder.file("gone.liftoff"), below];
        let paths = paths(&models, &recent);
        assert_eq!(paths[0], elsewhere);
        assert!(paths.contains(&direct));
        let found: Vec<_> = paths
            .into_iter()
            .filter_map(|path| OwnModel::read(path, &models, CalculationMode::Modern))
            .collect();
        let mut facts: Vec<_> = found
            .iter()
            .map(|m| (m.name.as_str(), m.folder.as_deref(), m.preview.is_some()))
            .collect();
        assert_eq!(facts[1], ("B", Some("Club"), true));
        facts.sort_unstable();
        let expected = [
            ("A", None, true),
            ("B", Some("Club"), true),
            ("Broken", None, false),
            ("C", Some("other"), true),
        ];
        assert_eq!(facts, expected);
        let preview = found[0].preview.as_ref().unwrap();
        assert!(preview.suggestions.horizontal_tail.is_some());
    }
}
