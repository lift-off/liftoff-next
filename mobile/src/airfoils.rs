use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::{fs, io};

use liftoff_adapters::airfoil_library::{
    AirfoilLibrary, ImportFailure, ImportReport, OwnAirfoil, import_own_versions,
};
use liftoff_adapters::liftoff_file::Airfoil;

/// The airfoils that the app ships and the ones of the user. Their names are read when they are
/// needed for the first time.
#[derive(Debug, Default, uniffi::Object)]
pub struct Airfoils {
    shipped_folder: PathBuf,
    own_folder: PathBuf,
    library: Mutex<Option<Arc<AirfoilLibrary>>>,
    /// Since the start of the app. Open models can still use them.
    deleted: Mutex<Vec<(String, Airfoil)>>,
}

/// As a fraction of the chord.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct OutlinePoint {
    pub x: f64,
    pub y: f64,
}

#[uniffi::export]
impl Airfoils {
    /// The folder of the user does not need to exist.
    #[uniffi::constructor]
    pub fn new(shipped_folder: String, own_folder: String) -> Arc<Self> {
        Arc::new(Self {
            shipped_folder: shipped_folder.into(),
            own_folder: own_folder.into(),
            ..Self::default()
        })
    }

    /// Reads all names now. This takes a moment, so call it in the background.
    pub fn load(&self) {
        self.library();
    }
}

impl Airfoils {
    /// Empty if the folders cannot be read. Models with their own airfoils still work then.
    pub(crate) fn library(&self) -> Arc<AirfoilLibrary> {
        let mut library = lock(&self.library);
        let library = library.get_or_insert_with(|| Arc::new(self.open().unwrap_or_default()));
        Arc::clone(library)
    }

    fn open(&self) -> io::Result<AirfoilLibrary> {
        AirfoilLibrary::open(&[&self.shipped_folder, &self.own_folder])
    }

    pub(crate) fn own_folder(&self) -> &PathBuf {
        &self.own_folder
    }

    /// After new files in the folder of the user.
    pub(crate) fn reload(&self) -> io::Result<()> {
        let library = self.open()?;
        *lock(&self.library) = Some(Arc::new(library));
        Ok(())
    }

    pub(crate) fn is_own(&self, name: &str) -> bool {
        self.library().path_in(&self.own_folder, name).is_some()
    }

    pub(crate) fn save(&self, name: &str, airfoil: Airfoil) -> Result<(), ImportFailure> {
        self.library();
        let mut library = lock(&self.library);
        let library = library.get_or_insert_default();
        Arc::make_mut(library).save(&self.own_folder, name, airfoil)
    }

    /// Imports airfoils of the old Liftoff. A changed one gets a name with the `label`.
    pub(crate) fn import_own(
        &self,
        airfoils: &[OwnAirfoil],
        label: &str,
    ) -> io::Result<ImportReport> {
        let paths: Vec<_> = airfoils.iter().map(|a| a.path.clone()).collect();
        let report = import_own_versions(&paths, &self.library(), &self.own_folder, label)?;
        self.reload()?;
        Ok(report)
    }

    pub(crate) fn delete(&self, name: &str) -> io::Result<()> {
        let library = self.library();
        let path = library.path_in(&self.own_folder, name);
        let path = path.ok_or(io::ErrorKind::NotFound)?;
        if let Ok(airfoil) = library.load(name) {
            lock(&self.deleted).push((name.to_owned(), airfoil));
        }
        fs::remove_file(path)?;
        self.reload()
    }

    pub(crate) fn last_deleted(&self) -> Option<(String, Airfoil)> {
        lock(&self.deleted).last().cloned()
    }

    pub(crate) fn deleted(&self, name: &str) -> Option<Airfoil> {
        let deleted = lock(&self.deleted);
        let (_, airfoil) = deleted.iter().rev().find(|(other, _)| other == name)?;
        Some(airfoil.clone())
    }
}

/// Every change is complete, so the value stays usable after a panic.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn outline(airfoil: &Airfoil) -> Vec<OutlinePoint> {
    let points = airfoil.coordinates.iter();
    points.map(|&[x, y]| OutlinePoint { x, y }).collect()
}
