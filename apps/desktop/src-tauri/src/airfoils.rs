//! What the airfoil page shows.

use std::collections::BTreeMap;

use liftoff_adapters::airfoil_library::{AirfoilEntry, AirfoilLibrary, name_matches};
use liftoff_adapters::liftoff_file::Airfoil;
use liftoff_core::airfoil_characteristics::AirfoilCharacteristics;
use liftoff_core::performance::speed_at_reynolds;
use liftoff_core::units::Millimeters;
use serde::Serialize;

use crate::calculation::MODE;

/// More would be slow to load and nobody reads them.
const MAX_HITS: usize = 50;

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
    /// `[lift coefficient, drag coefficient]`
    points: Vec<[f64; 2]>,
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

/// Shows the airfoils of the model first and then the ones of the library.
pub fn search(
    in_model: &BTreeMap<String, Airfoil>,
    library: &AirfoilLibrary,
    text: &str,
) -> AirfoilSearch {
    let in_model: Vec<_> = in_model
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

    let total = in_model.len() + found.len();
    let hit = |name: &str, airfoil: &Airfoil, is_in_model| AirfoilHit {
        name: name.to_owned(),
        is_in_model,
        shape: Shape::new(airfoil),
    };
    let model_hits = in_model.iter().map(|(name, a)| hit(name, a, true));
    let library_hits = found
        .iter()
        .filter_map(|entry| Some(hit(&entry.name, &library.load(&entry.name).ok()?, false)));
    AirfoilSearch {
        total,
        is_similar,
        hits: model_hits.chain(library_hits).take(MAX_HITS).collect(),
    }
}

pub fn details(name: &str, airfoil: &Airfoil, chord: Millimeters) -> AirfoilDetails {
    let domain = airfoil.to_domain();
    let polars = airfoil.polars.iter().filter(|p| !p.points.is_empty());
    let mut polars: Vec<_> = polars
        .map(|polar| PolarCurve {
            reynolds: polar.reynolds,
            speed_m_per_s: speed_at_reynolds(polar.reynolds, chord).0,
            points: polar.points.clone(),
        })
        .collect();
    polars.sort_by(|a, b| a.reynolds.total_cmp(&b.reynolds));
    AirfoilDetails {
        name: name.to_owned(),
        description: airfoil.description.clone(),
        source: airfoil.source.clone(),
        shape: Shape::new(airfoil),
        camber_percent: domain.camber_percent().map(|p| p.0),
        is_unusable: AirfoilCharacteristics::new(&domain, MODE).is_err(),
        polars,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::tests::test_documents;
    use crate::samples;

    #[test]
    fn the_airfoils_of_the_model_come_first() {
        let mut documents = test_documents();
        let model = documents.open_sample(samples::files().swap_remove(0));
        let search = |text| {
            let found = documents.search_airfoils(model.id, &model.variants, text);
            found.unwrap()
        };
        let all = search("");
        assert_eq!(all.hits[0].name, "JX-GT3-100");
        assert!(all.hits[0].is_in_model);
        assert_eq!(all.hits.len(), MAX_HITS);
        assert!(all.total > 2000);

        let found = search("s 4083");
        assert_eq!(found.hits[0].name, "S4083 (8%)");
        assert!(!found.hits[0].is_in_model && !found.is_similar);
        assert!(search("s 4089").is_similar);
    }

    #[test]
    fn details_have_the_speed_for_the_chord() {
        let mut documents = test_documents();
        let id = documents.open_sample(samples::files().swap_remove(0)).id;
        let airfoil = documents.airfoil(id, "MH 32").unwrap();
        let details = details("MH 32", &airfoil, Millimeters(200.0));
        assert!((details.shape.thickness_percent.unwrap() - 8.7).abs() < 0.05);
        assert!(!details.is_unusable);
        let polar = details.polars.iter().find(|p| p.reynolds == 100_000.0);
        assert!((polar.unwrap().speed_m_per_s - 7.14).abs() < 0.01);
    }
}
