//! What the airfoil page shows.

use std::collections::BTreeMap;
use std::path::Path;

use liftoff_adapters::airfoil_library::{AirfoilEntry, AirfoilLibrary, ImportReport, name_matches};
use liftoff_adapters::dat::goes_around;
use liftoff_adapters::liftoff_file::Airfoil;
use liftoff_core::airfoil::Airfoil as DomainAirfoil;
use liftoff_core::airfoil_characteristics::AirfoilCharacteristics;
use liftoff_core::model::CalculationMode;
use liftoff_core::performance::speed_at_reynolds;
use liftoff_core::units::Millimeters;
use serde::{Deserialize, Serialize};

use crate::wind_tunnel::LOW_CONFIDENCE;

/// More would be slow to load and nobody reads them.
const MAX_HITS: usize = 50;

/// Of the whole airfoil, in percent of the chord.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThicknessRange {
    min_percent: Option<f64>,
    max_percent: Option<f64>,
}

impl ThicknessRange {
    /// Compares what the user sees, which is rounded to one decimal.
    fn contains(self, thickness_percent: Option<f64>) -> bool {
        let Some(thickness) = thickness_percent.map(|t| (t * 10.0).round() / 10.0) else {
            return self.min_percent.is_none() && self.max_percent.is_none();
        };
        self.min_percent.is_none_or(|min| thickness >= min)
            && self.max_percent.is_none_or(|max| thickness <= max)
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AirfoilSearch {
    /// Including the ones that are not in `hits`.
    total: usize,
    /// Nothing matches the text. The hits only begin alike.
    is_similar: bool,
    hits: Vec<AirfoilHit>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AirfoilHit {
    name: String,
    is_in_model: bool,
    /// Imported by the user.
    is_own: bool,
    #[serde(flatten)]
    shape: Shape,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Shape {
    outline: Vec<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    thickness_percent: Option<f64>,
    outline_unclear: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AirfoilDetails {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<String>,
    /// The user can delete it.
    is_own: bool,
    #[serde(flatten)]
    shape: Shape,
    #[serde(skip_serializing_if = "Option::is_none")]
    camber_percent: Option<f64>,
    /// Liftoff cannot calculate a model with this outline.
    is_unusable: bool,
    /// Sorted by Reynolds number.
    polars: Vec<PolarCurve>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PolarCurve {
    reynolds: f64,
    /// At the chord that the UI asked for.
    speed_m_per_s: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    method: Option<String>,
    /// The airfoil analysis had a low confidence.
    is_unreliable: bool,
    /// `[lift coefficient, drag coefficient]`
    points: Vec<[f64; 2]>,
}

/// What the page tells after an import.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AirfoilImport {
    imported: Vec<String>,
    already_there: Vec<String>,
    /// The library has another airfoil with this name.
    name_taken: Vec<String>,
    outline_unclear: Vec<String>,
    /// File names.
    failed: Vec<String>,
}

impl From<ImportReport> for AirfoilImport {
    fn from(report: ImportReport) -> Self {
        let failed = report
            .failed
            .iter()
            .filter_map(|(path, _)| path.file_name());
        Self {
            failed: failed.map(|n| n.to_string_lossy().into_owned()).collect(),
            imported: report.imported,
            already_there: report.already_there,
            name_taken: report.name_taken,
            outline_unclear: report.outline_unclear,
        }
    }
}

impl Shape {
    fn new(airfoil: &Airfoil) -> Self {
        Self {
            outline: airfoil.coordinates.clone(),
            thickness_percent: airfoil.to_domain().thickness_percent().map(|p| p.0),
            outline_unclear: airfoil.outline_unclear,
        }
    }
}

/// A usual outline to begin with.
pub fn new_airfoil() -> Airfoil {
    let round = |value: f64| (value * 1e5).round() / 1e5;
    let outline = DomainAirfoil::naca_four_digit(2410, 21).coordinates;
    Airfoil {
        coordinates: outline.iter().map(|p| [round(p.x), round(p.y)]).collect(),
        ..Airfoil::default()
    }
}

/// Looks at the outline again if the user changed it.
pub fn with_checked_outline(mut airfoil: Airfoil, before: Option<&Airfoil>) -> Airfoil {
    if before.is_none_or(|before| before.coordinates != airfoil.coordinates) {
        airfoil.outline_unclear = !goes_around(&airfoil.coordinates);
    }
    airfoil
}

/// Shows the airfoils of the model first, then the ones of the user and then the other ones of the
/// library.
pub fn search(
    in_model: &BTreeMap<String, Airfoil>,
    library: &AirfoilLibrary,
    own_folder: &Path,
    text: &str,
    thickness: ThicknessRange,
) -> AirfoilSearch {
    let mut in_model: Vec<_> = in_model
        .iter()
        .filter(|(name, _)| name_matches(name, text))
        .collect();
    let is_new = |entry: &&AirfoilEntry| {
        let name = entry.name.to_lowercase();
        !in_model.iter().any(|(n, _)| n.to_lowercase() == name)
    };
    let mut found: Vec<_> = library.search(text).into_iter().filter(is_new).collect();
    let is_similar = in_model.is_empty() && found.is_empty();
    if is_similar {
        found = library.similar(text);
    }
    in_model.retain(|(_, a)| thickness.contains(Shape::new(a).thickness_percent));
    found.retain(|entry| thickness.contains(entry.thickness_percent));
    if text.trim().is_empty() {
        found.sort_by_key(|entry| !entry.is_in(own_folder));
    }

    let total = in_model.len() + found.len();
    let model_hits = in_model.iter().map(|(name, airfoil)| AirfoilHit {
        name: (*name).clone(),
        is_in_model: true,
        is_own: false,
        shape: Shape::new(airfoil),
    });
    let library_hits = found.iter().filter_map(|entry| {
        Some(AirfoilHit {
            name: entry.name.clone(),
            is_in_model: false,
            is_own: entry.is_in(own_folder),
            shape: Shape::new(&library.load(&entry.name).ok()?),
        })
    });
    AirfoilSearch {
        total,
        is_similar,
        hits: model_hits.chain(library_hits).take(MAX_HITS).collect(),
    }
}

pub fn details(
    name: &str,
    airfoil: &Airfoil,
    chord: Millimeters,
    mode: CalculationMode,
    is_own: bool,
) -> AirfoilDetails {
    let domain = airfoil.to_domain();
    let polars = airfoil.polars.iter().filter(|p| !p.points.is_empty());
    let mut polars: Vec<_> = polars
        .map(|polar| PolarCurve {
            reynolds: polar.reynolds,
            speed_m_per_s: speed_at_reynolds(polar.reynolds, chord).0,
            method: polar.method.clone(),
            is_unreliable: polar.confidence.is_some_and(|c| c < LOW_CONFIDENCE),
            points: polar.points.clone(),
        })
        .collect();
    polars.sort_by(|a, b| a.reynolds.total_cmp(&b.reynolds));
    AirfoilDetails {
        name: name.to_owned(),
        description: airfoil.description.clone(),
        source: airfoil.source.clone(),
        is_own,
        shape: Shape::new(airfoil),
        camber_percent: domain.camber_percent().map(|p| p.0),
        is_unusable: AirfoilCharacteristics::new(&domain, mode).is_err(),
        polars,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::library;

    #[test]
    fn the_airfoils_of_the_model_come_first() {
        let name = "JX-GT3-100";
        let in_model = BTreeMap::from([(name.to_owned(), library().load(name).unwrap())]);
        let own_folder = Path::new("no own airfoils");
        let search_range = |text, range| search(&in_model, library(), own_folder, text, range);
        let search = |text| search_range(text, ThicknessRange::default());
        let all = search("");
        assert_eq!(all.hits[0].name, name);
        assert!(all.hits[0].is_in_model);
        assert_eq!(all.hits.len(), MAX_HITS);
        assert!(all.total > 2000);

        let found = search("s 4083");
        assert_eq!(found.hits[0].name, "S4083 (8%)");
        assert!(!found.hits[0].is_in_model && !found.is_similar);
        assert!(search("s 4089").is_similar);

        let thin = ThicknessRange {
            min_percent: Some(8.0),
            max_percent: Some(8.0),
        };
        let found = search_range("s4", thin);
        assert!(found.total > 0 && found.total < search("s4").total);
        let thickness = found
            .hits
            .iter()
            .map(|h| h.shape.thickness_percent.unwrap());
        assert!(thickness.into_iter().all(|t| (t - 8.0).abs() <= 0.05));
    }

    #[test]
    fn details_have_the_speed_for_the_chord() {
        let airfoil = library().load("MH 32").unwrap();
        let chord = Millimeters(200.0);
        let details = details("MH 32", &airfoil, chord, CalculationMode::Modern, false);
        assert!((details.shape.thickness_percent.unwrap() - 8.7).abs() < 0.05);
        assert!(!details.is_unusable);
        let polar = details.polars.iter().find(|p| p.reynolds == 100_000.0);
        assert!((polar.unwrap().speed_m_per_s - 7.14).abs() < 0.01);
    }
}
