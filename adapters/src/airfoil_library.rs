//! The airfoils a user can choose from: folders with one `.liftoff` file per airfoil.

use std::collections::HashMap;
use std::error::Error;
use std::ffi::OsStr;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::legacy::{
    AirfoilNameMatch, ImportError, find_airfoil_name, import_airfoil, letters_and_digits,
};
use crate::liftoff_file::{
    self, Airfoil, AirfoilFile, AirfoilFormat, FORMAT_VERSION, LiftoffFile, ReadError, WriteError,
};

/// A single letter in common says nothing.
const MIN_SHARED_CHARACTERS: usize = 2;

/// The index of an airfoil library. The airfoils themselves stay on disk until they are needed.
#[derive(Debug, Clone, Default)]
pub struct AirfoilLibrary {
    entries: Vec<AirfoilEntry>,
    unreadable: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AirfoilEntry {
    pub name: String,
    pub description: Option<String>,
    /// The outline is probably damaged. Show a warning.
    pub outline_unclear: bool,
    path: PathBuf,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IndexFields {
    #[serde(rename = "format")]
    _format: AirfoilFormat,
    name: String,
    description: Option<String>,
    #[serde(default)]
    outline_unclear: bool,
}

impl AirfoilLibrary {
    /// Reads the index of all folders and their subfolders. A folder that does not exist is empty.
    ///
    /// If two folders contain the same name, the later folder wins. Put the airfoils of the user
    /// last.
    pub fn open(folders: &[&Path]) -> io::Result<Self> {
        let mut by_name = HashMap::new();
        let mut unreadable = Vec::new();
        for folder in folders {
            for path in files_with_extension(folder, "liftoff")? {
                match read_entry(&path) {
                    Some(entry) => _ = by_name.insert(entry.name.to_lowercase(), entry),
                    None => unreadable.push(path),
                }
            }
        }
        let mut entries: Vec<_> = by_name.into_values().collect();
        entries.sort_by_cached_key(|e| e.name.to_lowercase());
        Ok(Self {
            entries,
            unreadable,
        })
    }

    /// Sorted by name.
    pub fn entries(&self) -> &[AirfoilEntry] {
        &self.entries
    }

    /// Files that are damaged or contain something other than an airfoil.
    pub fn unreadable(&self) -> &[PathBuf] {
        &self.unreadable
    }

    /// Finds airfoils whose name or description contains every word. Spaces, punctuation, upper
    /// and lower case do not matter: "hq w 2.5 12" finds "HQ-W-2.5-12".
    ///
    /// Names that start with the text come first. An empty text finds everything.
    pub fn search(&self, text: &str) -> Vec<&AirfoilEntry> {
        let wanted = letters_and_digits(text);
        let words: Vec<_> = text.split_whitespace().map(letters_and_digits).collect();
        let mut found: Vec<_> = self
            .entries
            .iter()
            .filter_map(|entry| Some((search_rank(entry, &wanted, &words)?, entry)))
            .collect();
        found.sort_by_key(|(rank, _)| *rank);
        found.into_iter().map(|(_, entry)| entry).collect()
    }

    /// For a text without a match: the airfoils whose names have the longest beginning in common
    /// with it. "S 4089" finds "S4083 (8%)".
    pub fn similar(&self, text: &str) -> Vec<&AirfoilEntry> {
        let wanted: Vec<char> = letters_and_digits(text).chars().collect();
        let shared = |entry: &AirfoilEntry| {
            let name = letters_and_digits(&entry.name);
            name.chars()
                .zip(&wanted)
                .take_while(|(a, b)| a == *b)
                .count()
        };
        let longest = self.entries.iter().map(shared).max().unwrap_or(0);
        if longest < MIN_SHARED_CHARACTERS {
            return Vec::new();
        }
        let entries = self.entries.iter();
        entries.filter(|e| shared(e) == longest).collect()
    }

    /// Looks up a name from an old model file.
    pub fn find(&self, name: &str) -> AirfoilNameMatch<'_> {
        let names: Vec<_> = self.entries.iter().map(|e| e.name.as_str()).collect();
        find_airfoil_name(name, &names)
    }

    /// Loads the airfoil that [`find`](Self::find) finds without doubt.
    pub fn load(&self, name: &str) -> Result<Airfoil, LoadError> {
        let AirfoilNameMatch::Found(name) = self.find(name) else {
            return Err(LoadError::NotFound);
        };
        let entry = self.entries.iter().find(|e| e.name == name);
        read_airfoil(&entry.ok_or(LoadError::NotFound)?.path)
    }
}

/// Whether the name contains every word of the text, compared like in a [search](AirfoilLibrary::search).
pub fn name_matches(name: &str, text: &str) -> bool {
    let name = letters_and_digits(name);
    let mut words = text.split_whitespace();
    words.all(|word| name.contains(&letters_and_digits(word)))
}

/// The best match has the lowest rank. `None` if the entry does not match.
fn search_rank(entry: &AirfoilEntry, wanted: &str, words: &[String]) -> Option<u8> {
    let name = letters_and_digits(&entry.name);
    if name == wanted {
        return Some(0);
    }
    if name.starts_with(wanted) {
        return Some(1);
    }
    if name.contains(wanted) {
        return Some(2);
    }
    let description = letters_and_digits(entry.description.as_deref().unwrap_or_default());
    words
        .iter()
        .all(|word| name.contains(word) || description.contains(word))
        .then_some(3)
}

#[derive(Debug)]
pub enum LoadError {
    NotFound,
    Io(io::Error),
    Read(ReadError),
    /// The file changed since the library was opened and is no airfoil any more.
    NoAirfoil,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "the airfoil is not in the library"),
            Self::Io(e) => e.fmt(f),
            Self::Read(e) => e.fmt(f),
            Self::NoAirfoil => write!(f, "the file does not contain an airfoil"),
        }
    }
}

impl Error for LoadError {}

/// Names from the import of an old airfoil database.
#[derive(Debug, Default)]
pub struct ImportReport {
    pub imported: Vec<String>,
    /// The same airfoil is already in the library.
    pub already_there: Vec<String>,
    /// The library has another airfoil with this name. It was not replaced.
    pub name_taken: Vec<String>,
    /// Imported, but the outline is probably damaged. A person has to check it.
    pub outline_unclear: Vec<String>,
    pub failed: Vec<(PathBuf, ImportFailure)>,
}

#[derive(Debug)]
pub enum ImportFailure {
    Io(io::Error),
    Import(ImportError),
    Write(WriteError),
}

impl fmt::Display for ImportFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => e.fmt(f),
            Self::Import(e) => e.fmt(f),
            Self::Write(e) => e.fmt(f),
        }
    }
}

/// Imports all `.airfoil` files of an old Liftoff into `target`, a folder of the user.
///
/// Airfoils that `library` already has are left out. Open the library again afterwards. The old
/// files are not changed. Fails only if a folder cannot be read or created.
pub fn import_legacy_folder(
    source: &Path,
    library: &AirfoilLibrary,
    target: &Path,
) -> io::Result<ImportReport> {
    // Unlike a library folder, a missing source is a mistake.
    fs::read_dir(source)?;
    fs::create_dir_all(target)?;
    let mut report = ImportReport::default();
    for path in files_with_extension(source, "airfoil")? {
        let stem = path.file_stem().and_then(OsStr::to_str).unwrap_or_default();
        let name = stem.trim().to_owned();
        let airfoil = match read_legacy_airfoil(&path) {
            Ok(airfoil) => airfoil,
            Err(failure) => {
                report.failed.push((path, failure));
                continue;
            }
        };
        match library.load(&name) {
            Ok(existing) if has_same_data(&existing, &airfoil) => {
                report.already_there.push(name);
                continue;
            }
            Err(LoadError::NotFound) => {}
            _ => {
                report.name_taken.push(name);
                continue;
            }
        }
        let outline_unclear = airfoil.outline_unclear;
        match add_airfoil(target, &name, airfoil) {
            Ok(()) => {
                if outline_unclear {
                    report.outline_unclear.push(name.clone());
                }
                report.imported.push(name);
            }
            Err(ImportFailure::Io(e)) if e.kind() == ErrorKind::AlreadyExists => {
                report.name_taken.push(name);
            }
            Err(failure) => report.failed.push((path, failure)),
        }
    }
    Ok(report)
}

fn read_legacy_airfoil(path: &Path) -> Result<Airfoil, ImportFailure> {
    let content = fs::read(path).map_err(ImportFailure::Io)?;
    let imported = import_airfoil(&content).map_err(ImportFailure::Import)?;
    Ok(imported.airfoil)
}

fn has_same_data(a: &Airfoil, b: &Airfoil) -> bool {
    let curves = |airfoil: &Airfoil| -> Vec<_> {
        let polars = airfoil.polars.iter();
        polars.map(|p| (p.reynolds, p.points.clone())).collect()
    };
    a.coordinates == b.coordinates && curves(a) == curves(b)
}

fn add_airfoil(folder: &Path, name: &str, airfoil: Airfoil) -> Result<(), ImportFailure> {
    let file = AirfoilFile {
        format: AirfoilFormat::LiftoffAirfoil,
        format_version: FORMAT_VERSION,
        name: name.to_owned(),
        airfoil,
    };
    let text = liftoff_file::write_airfoil(&file).map_err(ImportFailure::Write)?;
    let path = folder.join(format!("{}.liftoff", file_name(name)));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(ImportFailure::Io)?;
    file.write_all(text.as_bytes()).map_err(ImportFailure::Io)
}

/// Replaces characters that Windows does not allow in file names.
fn file_name(name: &str) -> String {
    name.replace(|c: char| c.is_control() || r#"/\:*?"<>|"#.contains(c), "_")
}

fn read_entry(path: &Path) -> Option<AirfoilEntry> {
    let content = fs::read(path).ok()?;
    let fields: IndexFields = serde_json::from_slice(&content).ok()?;
    Some(AirfoilEntry {
        name: fields.name,
        description: fields.description,
        outline_unclear: fields.outline_unclear,
        path: path.to_owned(),
    })
}

fn read_airfoil(path: &Path) -> Result<Airfoil, LoadError> {
    let content = fs::read(path).map_err(LoadError::Io)?;
    match liftoff_file::read(&content).map_err(LoadError::Read)? {
        LiftoffFile::Airfoil(file) => Ok(file.airfoil),
        LiftoffFile::Model(_) => Err(LoadError::NoAirfoil),
    }
}

/// Sorted, so that the result does not depend on the file system. Links to folders are not
/// followed.
fn files_with_extension(folder: &Path, extension: &str) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            files.extend(files_with_extension(&path, extension)?);
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(extension))
        {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}
