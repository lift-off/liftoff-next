//! What a model file needs around its format: its airfoils, old models and safe writing.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::{fs, io};

use liftoff_adapters::airfoil_library::{AirfoilLibrary, Renamed};
use liftoff_adapters::legacy::{
    AirfoilNameMatch, ImportError, ImportNote, find_airfoil_name, import_airfoil, import_model,
};
use liftoff_adapters::liftoff_file::{Airfoil, ModelFile, Variant};
use liftoff_core::airfoil_characteristics::{AirfoilCharacteristics, AirfoilCharacteristicsByName};
use liftoff_core::model::CalculationMode;
use serde::Serialize;

pub const MODEL_EXTENSION: &str = "liftoff";
pub const OLD_MODEL_EXTENSION: &str = "mdl";
pub const OLD_AIRFOIL_EXTENSION: &str = "airfoil";

/// What the user should know after an import.
#[derive(Debug, Clone, PartialEq, Serialize)]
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
) -> Result<OldModel, ImportError> {
    let imported = import_model(content, &stem(path), |name| {
        airfoils.find(name).or_else(|| library.load(name).ok())
    })?;
    let mut notes: Vec<Note> = imported.notes.iter().filter_map(note).collect();
    notes.extend(imported.file.airfoils.iter().filter_map(unclear_outline));
    Ok(OldModel {
        file: imported.file,
        notes,
    })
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
        // `missing_airfoils` has them.
        ImportNote::AirfoilMissing { .. } => return None,
    })
}

pub fn unclear_outline((name, airfoil): (&String, &Airfoil)) -> Option<Note> {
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

/// The airfoil of the model or, if the model does not have it, of the library.
pub fn find_airfoil(file: &ModelFile, library: &AirfoilLibrary, name: &str) -> Option<Airfoil> {
    let in_model = file.airfoils.get(name).cloned();
    in_model.or_else(|| library.load(name).ok())
}

/// The prepared airfoils of a variant, also from the library. Unknown or damaged ones are left out.
pub fn characteristics(
    file: &ModelFile,
    variant: &Variant,
    library: &AirfoilLibrary,
    mode: CalculationMode,
) -> AirfoilCharacteristicsByName {
    let names = airfoil_names(std::slice::from_ref(variant)).into_iter();
    let airfoils = names.filter_map(|name| {
        let airfoil = find_airfoil(file, library, &name)?.to_domain();
        Some((name, AirfoilCharacteristics::new(&airfoil, mode).ok()?))
    });
    airfoils.collect()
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
pub fn add_used_library_airfoils(file: &mut ModelFile, library: &AirfoilLibrary) {
    for name in airfoil_names(&file.variants) {
        if !file.airfoils.contains_key(&name)
            && let Ok(airfoil) = library.load(&name)
        {
            file.airfoils.insert(name, airfoil);
        }
    }
}

/// The old Liftoff keeps its airfoils in a folder next to the models.
pub fn usual_airfoil_folders(model: &Path) -> Vec<PathBuf> {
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
    pub fn new(folders: &[PathBuf]) -> Self {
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

    pub fn find(&self, name: &str) -> Option<Airfoil> {
        let available: Vec<&str> = self.files.keys().map(String::as_str).collect();
        let AirfoilNameMatch::Found(found) = find_airfoil_name(name, &available) else {
            return None;
        };
        let content = fs::read(&self.files[found]).ok()?;
        Some(import_airfoil(&content).ok()?.airfoil)
    }
}

/// Writes to a temporary file first, so that a crash never leaves half a file. A replaced file keeps
/// its permissions.
pub fn write_file(path: &Path, content: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let result = fs::File::create_new(&temporary)
        .and_then(|mut file| {
            #[cfg(unix)]
            if let Ok(replaced) = fs::metadata(path) {
                file.set_permissions(replaced.permissions())?;
            }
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

pub fn stem(path: &Path) -> String {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    stem.trim().to_owned()
}

/// The same content as a model of its own.
pub fn copy_of(file: &ModelFile) -> ModelFile {
    ModelFile {
        id: uuid::Uuid::new_v4().to_string(),
        ..file.clone()
    }
}

/// Where the copy of an old model goes if nothing is in the way.
pub fn place_in(folder: &Path, name: &str) -> PathBuf {
    folder.join(file_name_for(name))
}

/// Without the characters that Windows does not allow in file names.
pub fn file_name_for(name: &str) -> String {
    let name = name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "-");
    format!("{name}.{MODEL_EXTENSION}")
}

/// Like [`place_in`], with a number if a file is in the way.
pub fn free_place(folder: &Path, name: &str) -> PathBuf {
    let numbered = (2..).map(|number| place_in(folder, &format!("{name} {number}")));
    std::iter::once(place_in(folder, name))
        .chain(numbered)
        .find(|place| !place.exists())
        .expect("there is always another number")
}

pub fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

/// So that the model uses the same airfoils as before, after some got another name in the library.
pub fn rename_airfoils(file: &mut ModelFile, renamed: &[Renamed]) {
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
