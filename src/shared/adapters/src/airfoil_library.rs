//! The airfoils a user can choose from: folders with one `.liftoff` file per airfoil.

use std::collections::HashMap;
use std::error::Error;
use std::ffi::OsStr;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::num::NonZero;
use std::panic::resume_unwind;
use std::path::{Path, PathBuf};
use std::thread;

use serde::Deserialize;

use crate::dat::{export_dat, import_dat};
use crate::legacy::{
    AirfoilNameMatch, ImportError, export_koo, find_airfoil_name, import_airfoil, import_koo,
    import_pef, import_plr, letters_and_digits,
};
use crate::liftoff_file::{
    self, Airfoil, AirfoilFile, AirfoilFormat, FORMAT_VERSION, LiftoffFile, ReadError, WriteError,
};

/// What [`import_files`] reads. A `.koo` file brings the polars that lie next to it.
pub const IMPORT_EXTENSIONS: [&str; 3] = ["airfoil", "dat", "koo"];

/// For files that the user picks one by one. Safari saves a `.dat` file as `.dat.txt`.
pub const PICKED_EXTENSIONS: [&str; 4] = ["airfoil", "dat", "koo", "txt"];

/// A single letter in common says nothing.
const MIN_SHARED_CHARACTERS: usize = 2;

/// The index of an airfoil library. The airfoils themselves stay on disk until they are needed.
#[derive(Debug, Clone, Default)]
pub struct AirfoilLibrary {
    entries: Vec<AirfoilEntry>,
    unreadable: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AirfoilEntry {
    pub name: String,
    pub description: Option<String>,
    /// The outline is probably damaged. Show a warning.
    pub outline_unclear: bool,
    pub thickness_percent: Option<f64>,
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
    coordinates: Vec<[f64; 2]>,
}

impl AirfoilEntry {
    pub fn is_in(&self, folder: &Path) -> bool {
        self.path.starts_with(folder)
    }

    fn new(name: String, airfoil: &Airfoil, path: PathBuf) -> Self {
        Self {
            name,
            description: airfoil.description.clone(),
            outline_unclear: airfoil.outline_unclear,
            thickness_percent: airfoil.to_domain().thickness_percent().map(|t| t.0),
            path,
        }
    }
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
        // Comparing in other ways is slow for thousands of names.
        if let Some(entry) = self.entries.iter().find(|e| e.name == name) {
            return AirfoilNameMatch::Found(&entry.name);
        }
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

    /// The file of the airfoil with this name if it lies in `folder`, the one of the user. Open the
    /// library again after deleting it, because another folder can have an airfoil with this name.
    pub fn path_in(&self, folder: &Path, name: &str) -> Option<&Path> {
        let entry = self.entries.iter().find(|e| e.name == name)?;
        entry.is_in(folder).then_some(&*entry.path)
    }

    /// Whether a new airfoil in `folder` may have this name.
    pub fn is_free(&self, folder: &Path, name: &str) -> bool {
        let wanted = name.to_lowercase();
        let mut names = self.entries.iter().map(|e| e.name.to_lowercase());
        !names.any(|name| name == wanted) && !own_path(folder, name).exists()
    }

    /// Writes an airfoil to `folder`, the one of the user. Replaces the airfoil with this name in
    /// that folder. An airfoil in another folder stays, but this one wins.
    pub fn save(
        &mut self,
        folder: &Path,
        name: &str,
        airfoil: Airfoil,
    ) -> Result<(), ImportFailure> {
        let index = self.entries.iter().position(|e| e.name == name);
        let present = index.map(|i| &self.entries[i]).filter(|e| e.is_in(folder));
        let new = AirfoilEntry::new(name.to_owned(), &airfoil, PathBuf::new());
        let path = if let Some(present) = present {
            let path = present.path.clone();
            let temporary = path.with_extension("tmp");
            fs::write(&temporary, file_text(name, airfoil)?).map_err(ImportFailure::Io)?;
            fs::rename(&temporary, &path).map_err(ImportFailure::Io)?;
            path
        } else {
            fs::create_dir_all(folder).map_err(ImportFailure::Io)?;
            add_airfoil(folder, name, airfoil)?
        };
        let entry = AirfoilEntry { path, ..new };
        match index {
            Some(index) => self.entries[index] = entry,
            None => {
                let key = name.to_lowercase();
                let place = self
                    .entries
                    .partition_point(|e| e.name.to_lowercase() < key);
                self.entries.insert(place, entry);
            }
        }
        Ok(())
    }
}

/// Copies the airfoils of one folder to another, without the ones that are already there.
pub fn copy_airfoils(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    let present = AirfoilLibrary::open(&[to])?;
    for entry in AirfoilLibrary::open(&[from])?.entries {
        let is_present = matches!(present.find(&entry.name), AirfoilNameMatch::Found(_));
        let target = to.join(entry.path.file_name().unwrap_or_default());
        if !is_present && !target.exists() {
            fs::copy(&entry.path, target)?;
        }
    }
    Ok(())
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

/// Names from an import of airfoils.
#[derive(Debug, Default)]
pub struct ImportReport {
    pub imported: Vec<String>,
    /// The same airfoil is already in the library.
    pub already_there: Vec<String>,
    /// The library has another airfoil with this name. It was not replaced.
    pub name_taken: Vec<String>,
    /// The library has another airfoil with this name, so this one has a name of its own.
    pub renamed: Vec<Renamed>,
    /// Imported, but the outline is probably damaged. A person has to check it.
    pub outline_unclear: Vec<String>,
    pub failed: Vec<(PathBuf, ImportFailure)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Renamed {
    pub from: String,
    pub to: String,
}

/// An airfoil of the old Liftoff that the library does not have.
#[derive(Debug, Clone, PartialEq)]
pub struct OwnAirfoil {
    pub path: PathBuf,
    pub name: String,
    /// The library has another airfoil with this name.
    pub is_changed: bool,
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

/// Imports all `.airfoil`, `.dat` and `.koo` files of a folder and its subfolders, see [`import_files`].
pub fn import_folder(
    source: &Path,
    library: &AirfoilLibrary,
    target: &Path,
) -> io::Result<ImportReport> {
    // Unlike a library folder, a missing source is a mistake.
    fs::read_dir(source)?;
    let mut paths = Vec::new();
    for extension in IMPORT_EXTENSIONS {
        paths.append(&mut files_with_extension(source, extension)?);
    }
    import_files(&paths, library, target)
}

/// Imports `.airfoil` and `.koo` files of the old Liftoff and `.dat` files into `target`, a folder of the
/// user.
///
/// Airfoils that `library` already has are left out. Open the library again afterwards. The
/// imported files are not changed. Fails only if `target` cannot be created.
pub fn import_files(
    paths: &[PathBuf],
    library: &AirfoilLibrary,
    target: &Path,
) -> io::Result<ImportReport> {
    import(paths, library, target, None)
}

/// Like [`import_files`], but an airfoil whose name is taken gets a name of its own, such as
/// "RG 15 (own version)" with the `label` "own version".
pub fn import_own_versions(
    paths: &[PathBuf],
    library: &AirfoilLibrary,
    target: &Path,
    label: &str,
) -> io::Result<ImportReport> {
    import(paths, library, target, Some(label))
}

/// What [`import_own_versions`] would import. Leaves out files that cannot be read.
pub fn own_airfoils(paths: &[PathBuf], library: &AirfoilLibrary, label: &str) -> Vec<OwnAirfoil> {
    // The old Liftoff has thousands of small files, and a virus scanner checks each one.
    let threads = thread::available_parallelism().map_or(1, NonZero::get);
    let share = paths.len().div_ceil(threads).max(1);
    thread::scope(|scope| {
        let look = |paths: &[PathBuf]| -> Vec<_> {
            let own = paths
                .iter()
                .filter_map(|path| own_airfoil(path, library, label));
            own.collect()
        };
        let searches: Vec<_> = paths
            .chunks(share)
            .map(|paths| scope.spawn(move || look(paths)))
            .collect();
        let found = searches.into_iter().map(|search| search.join());
        found
            .flat_map(|own| own.unwrap_or_else(|panic| resume_unwind(panic)))
            .collect()
    })
}

fn own_airfoil(path: &Path, library: &AirfoilLibrary, label: &str) -> Option<OwnAirfoil> {
    let (names, airfoil) = read_foreign_airfoil(path).ok()?;
    if names
        .iter()
        .any(|name| has_airfoil(library, name, &airfoil))
    {
        return None;
    }
    let free = names.iter().find(|name| is_unknown(library, name));
    let mut versions =
        own_version_names(&names[0], label).take_while(|name| !is_unknown(library, name));
    if free.is_none() && versions.any(|name| has_airfoil(library, &name, &airfoil)) {
        return None;
    }
    Some(OwnAirfoil {
        path: path.to_owned(),
        name: free.unwrap_or(&names[0]).clone(),
        is_changed: free.is_none(),
    })
}

fn import(
    paths: &[PathBuf],
    library: &AirfoilLibrary,
    target: &Path,
    own_version_label: Option<&str>,
) -> io::Result<ImportReport> {
    fs::create_dir_all(target)?;
    let mut report = ImportReport::default();
    for path in paths {
        let (names, airfoil) = match read_foreign_airfoil(path) {
            Ok(read) => read,
            Err(failure) => {
                report.failed.push((path.clone(), failure));
                continue;
            }
        };
        if let Some(name) = names
            .iter()
            .find(|name| has_airfoil(library, name, &airfoil))
        {
            report.already_there.push(name.clone());
            continue;
        }
        let is_free = |name: &str| is_unknown(library, name) && !own_path(target, name).exists();
        let name = if let Some(name) = names.iter().find(|name| is_free(name)) {
            name.clone()
        } else if let Some(label) = own_version_label {
            let to = own_version_names(&names[0], label)
                .find(|name| is_free(name) || has_airfoil(library, name, &airfoil))
                .expect("there is always another number");
            report.renamed.push(Renamed {
                from: names[0].clone(),
                to: to.clone(),
            });
            if !is_free(&to) {
                report.already_there.push(to);
                continue;
            }
            to
        } else {
            report.name_taken.push(names[0].clone());
            continue;
        };
        let outline_unclear = airfoil.outline_unclear;
        match add_airfoil(target, &name, airfoil) {
            Ok(_) => {
                if outline_unclear {
                    report.outline_unclear.push(name.clone());
                }
                report.imported.push(name);
            }
            Err(failure) => {
                report.renamed.retain(|renamed| renamed.to != name);
                report.failed.push((path.clone(), failure));
            }
        }
    }
    Ok(report)
}

/// "RG 15 (own version)", "RG 15 (own version 2)" and so on.
fn own_version_names(name: &str, label: &str) -> impl Iterator<Item = String> {
    (1..).map(move |number| match number {
        1 => format!("{name} ({label})"),
        _ => format!("{name} ({label} {number})"),
    })
}

fn has_airfoil(library: &AirfoilLibrary, name: &str, airfoil: &Airfoil) -> bool {
    let present = library.load(name);
    present.is_ok_and(|present| has_same_data(&present, airfoil))
}

fn is_unknown(library: &AirfoilLibrary, name: &str) -> bool {
    matches!(library.load(name), Err(LoadError::NotFound))
}

/// The names begin with the best one. There is always one.
fn read_foreign_airfoil(path: &Path) -> Result<(Vec<String>, Airfoil), ImportFailure> {
    let content = fs::read(path).map_err(ImportFailure::Io)?;
    let stem = path.file_stem().and_then(OsStr::to_str).unwrap_or_default();
    let stem = stem.trim().to_owned();
    if has_extension(path, "airfoil") {
        let imported = import_airfoil(&content).map_err(ImportFailure::Import)?;
        return Ok((vec![stem], imported.airfoil));
    }
    if has_extension(path, "koo") {
        let imported = import_koo(&content).map_err(ImportFailure::Import)?;
        // The old models name the file, not the first line.
        let names = [stem].into_iter().chain(imported.name);
        let airfoil = with_polars_next_to(path, imported.airfoil)?;
        return Ok((names.collect(), airfoil));
    }
    let imported = import_dat(&content).map_err(ImportFailure::Import)?;
    let names = imported.name.into_iter().chain([stem]);
    Ok((names.collect(), imported.airfoil))
}

/// A `.pef` file counts more than a `.plr` file, like in the old Liftoff.
fn with_polars_next_to(koo: &Path, mut airfoil: Airfoil) -> Result<Airfoil, ImportFailure> {
    let folder = koo.parent().unwrap_or(Path::new("."));
    let files: Vec<PathBuf> = fs::read_dir(folder)
        .map_err(ImportFailure::Io)?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.file_stem() == koo.file_stem())
        .collect();
    let companion = ["pef", "plr"]
        .iter()
        .find_map(|extension| files.iter().find(|path| has_extension(path, extension)));
    if let Some(path) = companion {
        let read = read_airfoil_file(path)?;
        airfoil.polars = read.polars;
        airfoil.description = read.description;
    }
    Ok(airfoil)
}

/// Reads any airfoil file. The coordinates or the polars are empty if the file has none.
pub fn read_airfoil_file(path: &Path) -> Result<Airfoil, ImportFailure> {
    let content = || fs::read(path).map_err(ImportFailure::Io);
    if has_extension(path, "plr") {
        let polars = import_plr(&content()?).map_err(ImportFailure::Import)?;
        return Ok(Airfoil {
            polars,
            ..Airfoil::default()
        });
    }
    if has_extension(path, "pef") {
        let (description, polars) = import_pef(&content()?).map_err(ImportFailure::Import)?;
        return Ok(Airfoil {
            description,
            polars,
            ..Airfoil::default()
        });
    }
    Ok(read_foreign_airfoil(path)?.1)
}

/// The content of a file for other programs: `.koo` for the old Liftoff, otherwise `.dat`.
pub fn export_airfoil(path: &Path, name: &str, airfoil: &Airfoil) -> Vec<u8> {
    if has_extension(path, "koo") {
        export_koo(name, &airfoil.coordinates)
    } else {
        export_dat(name, &airfoil.coordinates).into_bytes()
    }
}

fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(extension))
}

/// Polars that only the library has were computed after an earlier import.
fn has_same_data(library: &Airfoil, imported: &Airfoil) -> bool {
    let curves = |airfoil: &Airfoil| -> Vec<_> {
        let polars = airfoil.polars.iter();
        polars.map(|p| (p.reynolds, p.points.clone())).collect()
    };
    library.coordinates == imported.coordinates
        && (imported.polars.is_empty() || curves(library) == curves(imported))
}

fn file_text(name: &str, airfoil: Airfoil) -> Result<String, ImportFailure> {
    let file = AirfoilFile {
        format: AirfoilFormat::LiftoffAirfoil,
        format_version: FORMAT_VERSION,
        name: name.to_owned(),
        airfoil,
    };
    liftoff_file::write_airfoil(&file).map_err(ImportFailure::Write)
}

fn add_airfoil(folder: &Path, name: &str, airfoil: Airfoil) -> Result<PathBuf, ImportFailure> {
    let text = file_text(name, airfoil)?;
    let path = own_path(folder, name);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(ImportFailure::Io)?;
    file.write_all(text.as_bytes()).map_err(ImportFailure::Io)?;
    Ok(path)
}

fn own_path(folder: &Path, name: &str) -> PathBuf {
    folder.join(format!("{}.liftoff", file_name(name)))
}

/// Replaces characters that Windows does not allow in file names.
fn file_name(name: &str) -> String {
    name.replace(|c: char| c.is_control() || r#"/\:*?"<>|"#.contains(c), "_")
}

fn read_entry(path: &Path) -> Option<AirfoilEntry> {
    let content = fs::read(path).ok()?;
    let fields: IndexFields = serde_json::from_slice(&content).ok()?;
    let airfoil = Airfoil {
        description: fields.description,
        outline_unclear: fields.outline_unclear,
        coordinates: fields.coordinates,
        ..Airfoil::default()
    };
    Some(AirfoilEntry::new(fields.name, &airfoil, path.to_owned()))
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
        } else if has_extension(&path, extension) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}
