use std::path::Path;
use std::sync::Arc;

use liftoff_adapters::airfoil_library::{AirfoilEntry, AirfoilLibrary};
use liftoff_adapters::liftoff_file::Airfoil;

use crate::model::FileError;

/// The airfoils that the app ships.
#[derive(Debug, Default, uniffi::Object)]
pub struct Airfoils {
    pub(crate) library: AirfoilLibrary,
}

#[derive(Debug, uniffi::Record)]
pub struct AirfoilSearch {
    /// Including the ones that are not in `hits`.
    pub total: u32,
    /// Nothing matches the text. The hits only begin alike.
    pub is_similar: bool,
    pub hits: Vec<AirfoilHit>,
}

#[derive(Debug, uniffi::Record)]
pub struct AirfoilHit {
    pub name: String,
    pub description: Option<String>,
    pub thickness_percent: Option<f64>,
    /// The outline is probably damaged.
    pub is_outline_unclear: bool,
}

/// As a fraction of the chord.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct OutlinePoint {
    pub x: f64,
    pub y: f64,
}

#[uniffi::export]
impl Airfoils {
    /// Reads the names in a folder and its subfolders. This takes a moment.
    #[uniffi::constructor]
    pub fn open(folder: &str) -> Result<Arc<Self>, FileError> {
        let library = AirfoilLibrary::open(&[Path::new(folder)]);
        let library = library.map_err(|_| FileError::Inaccessible)?;
        Ok(Arc::new(Self { library }))
    }

    /// Ignores spaces, punctuation, upper and lower case.
    pub fn search(&self, text: &str, max_hits: u32) -> AirfoilSearch {
        let mut found = self.library.search(text);
        let is_similar = found.is_empty();
        if is_similar {
            found = self.library.similar(text);
        }
        let hits = found.iter().take(max_hits as usize);
        AirfoilSearch {
            total: found.len() as u32,
            is_similar,
            hits: hits.map(|entry| hit(entry)).collect(),
        }
    }

    pub fn outline(&self, name: &str) -> Option<Vec<OutlinePoint>> {
        Some(outline(&self.library.load(name).ok()?))
    }
}

pub(crate) fn outline(airfoil: &Airfoil) -> Vec<OutlinePoint> {
    let points = airfoil.coordinates.iter();
    points.map(|&[x, y]| OutlinePoint { x, y }).collect()
}

fn hit(entry: &AirfoilEntry) -> AirfoilHit {
    AirfoilHit {
        name: entry.name.clone(),
        description: entry.description.clone(),
        thickness_percent: entry.thickness_percent,
        is_outline_unclear: entry.outline_unclear,
    }
}
