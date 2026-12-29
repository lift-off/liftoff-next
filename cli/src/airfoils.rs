use std::path::{Path, PathBuf};

use liftoff_adapters::airfoil_library::{
    AirfoilEntry, AirfoilLibrary, import_folder, read_airfoil_file,
};
use liftoff_adapters::liftoff_file::Airfoil;
use liftoff_use_cases::model_files::{has_extension, stem};
use liftoff_use_cases::wind_tunnel::{self, FlowConditions, Measurement};
use serde::{Deserialize, Serialize};

use crate::Answer;
use crate::models::Result;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundAirfoil {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thickness_percent: Option<f64>,
    /// The outline is probably damaged.
    pub outline_unclear: bool,
}

pub fn search(library: &AirfoilLibrary, text: &str) -> Vec<FoundAirfoil> {
    describe(library.search(text))
}

pub fn describe(entries: Vec<&AirfoilEntry>) -> Vec<FoundAirfoil> {
    let entries = entries.into_iter();
    entries
        .map(|entry| FoundAirfoil {
            name: entry.name.clone(),
            description: entry.description.as_deref().map(|d| d.trim().to_owned()),
            thickness_percent: entry.thickness_percent.map(|t| (t * 10.0).round() / 10.0),
            outline_unclear: entry.outline_unclear,
        })
        .collect()
}

pub fn list(airfoils: &[FoundAirfoil]) -> String {
    let line = |airfoil: &FoundAirfoil| {
        let description = airfoil.description.as_deref().unwrap_or_default();
        let warning = if airfoil.outline_unclear {
            "[check the outline]"
        } else {
            ""
        };
        format!("{}\t{description}\t{warning}\n", airfoil.name)
    };
    airfoils.iter().map(line).collect()
}

/// The outline of an airfoil that is not in the library.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OutlineInput {
    pub path: Option<PathBuf>,
    pub coordinates: Option<Vec<[f64; 2]>>,
}

impl OutlineInput {
    pub fn read(self) -> Result<Airfoil> {
        match (self.path, self.coordinates) {
            (Some(path), None) => read_outline(&path),
            (None, Some(coordinates)) => Ok(Airfoil {
                coordinates,
                ..Airfoil::default()
            }),
            _ => Err("Give either a path or coordinates".into()),
        }
    }
}

const OUTLINE_EXTENSIONS: [&str; 3] = ["dat", "koo", "airfoil"];

pub fn is_outline_file(path: &Path) -> bool {
    OUTLINE_EXTENSIONS.iter().any(|e| has_extension(path, e))
}

pub fn read_outline(path: &Path) -> Result<Airfoil> {
    if !is_outline_file(path) {
        let extensions = OUTLINE_EXTENSIONS.join(", .");
        return Err(format!("{} must end with .{extensions}", path.display()).into());
    }
    let read = read_airfoil_file(path);
    read.map_err(|e| format!("Cannot read {}: {e}", path.display()).into())
}

/// Reads a file with an outline, otherwise looks for the name in the library.
pub fn named_or_file(text: &str, library: &AirfoilLibrary) -> Result<(String, Airfoil)> {
    let path = Path::new(text);
    if is_outline_file(path) {
        return Ok((stem(path), read_outline(path)?));
    }
    Ok((text.to_owned(), from_library(text, library)?))
}

pub fn from_library(name: &str, library: &AirfoilLibrary) -> Result<Airfoil> {
    let read = library.load(name);
    read.map_err(|_| format!("Nobody has the airfoil \"{name}\". Search for it first").into())
}

const DEFAULT_REYNOLDS: [f64; 3] = [100_000.0, 200_000.0, 400_000.0];
const MAX_REYNOLDS_NUMBERS: usize = 24;
const REYNOLDS_RANGE: std::ops::RangeInclusive<f64> = 10_000.0..=10_000_000.0;
const MAX_CRITICAL_AMPLIFICATION: f64 = 20.0;

#[derive(Debug, Default)]
pub struct Conditions {
    /// Empty means the usual ones for a model glider.
    pub reynolds: Vec<f64>,
    pub critical_amplification: Option<f64>,
    pub forced_transition_upper: Option<f64>,
    pub forced_transition_lower: Option<f64>,
}

impl Conditions {
    fn check(self) -> Result<(Vec<f64>, FlowConditions)> {
        let reynolds = match self.reynolds.is_empty() {
            true => DEFAULT_REYNOLDS.to_vec(),
            false => self.reynolds,
        };
        if reynolds.len() > MAX_REYNOLDS_NUMBERS {
            return Err(format!("At most {MAX_REYNOLDS_NUMBERS} Reynolds numbers").into());
        }
        if !reynolds.iter().all(|r| REYNOLDS_RANGE.contains(r)) {
            return Err("A Reynolds number must be from 10000 to 10000000".into());
        }
        let usual = FlowConditions::default();
        let flow = FlowConditions {
            critical_amplification: self
                .critical_amplification
                .unwrap_or(usual.critical_amplification),
            forced_transition_upper: self
                .forced_transition_upper
                .unwrap_or(usual.forced_transition_upper),
            forced_transition_lower: self
                .forced_transition_lower
                .unwrap_or(usual.forced_transition_lower),
        };
        if !(0.0..=MAX_CRITICAL_AMPLIFICATION).contains(&flow.critical_amplification) {
            return Err(format!("Ncrit must be from 0 to {MAX_CRITICAL_AMPLIFICATION}").into());
        }
        let transitions = [flow.forced_transition_upper, flow.forced_transition_lower];
        if !transitions.iter().all(|t| (0.0..=1.0).contains(t)) {
            return Err("A forced transition must be from 0 to 1, as a part of the chord".into());
        }
        Ok((reynolds, flow))
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub critical_amplification: f64,
    pub forced_transition_upper: f64,
    pub forced_transition_lower: f64,
    pub airfoils: Vec<AnalyzedAirfoil>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzedAirfoil {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thickness_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camber_percent: Option<f64>,
    /// The outline is probably damaged.
    pub outline_unclear: bool,
    pub polars: Vec<Measurement>,
}

/// Every airfoil gets the same conditions, so that they can be compared.
pub fn analyze(airfoils: Vec<(String, Airfoil)>, conditions: Conditions) -> Result<Analysis> {
    let (reynolds, flow) = conditions.check()?;
    let analyze = |(name, airfoil): (String, Airfoil)| -> Result<AnalyzedAirfoil> {
        let polars = wind_tunnel::measure(&airfoil.coordinates, &reynolds, &flow);
        let polars = polars.map_err(|e| format!("{name}: {e}"))?;
        let shape = airfoil.to_domain();
        let round = |v: f64| (v * 100.0).round() / 100.0;
        Ok(AnalyzedAirfoil {
            thickness_percent: shape.thickness_percent().map(|p| round(p.0)),
            camber_percent: shape.camber_percent().map(|p| round(p.0)),
            outline_unclear: airfoil.outline_unclear,
            name,
            polars,
        })
    };
    Ok(Analysis {
        critical_amplification: flow.critical_amplification,
        forced_transition_upper: flow.forced_transition_upper,
        forced_transition_lower: flow.forced_transition_lower,
        airfoils: airfoils.into_iter().map(analyze).collect::<Result<_>>()?,
    })
}

pub fn import(source: &Path, target: &Path) -> Result<Answer> {
    let library = AirfoilLibrary::open(&[target])?;
    let report = import_folder(source, &library, target)?;
    let mut lines = vec![
        format!("{} imported", report.imported.len()),
        format!("{} already in the library", report.already_there.len()),
    ];
    let taken = report.name_taken.iter();
    lines.extend(taken.map(|name| {
        format!("Not imported, the library has another airfoil with this name: {name}")
    }));
    let unclear = report.outline_unclear.iter();
    lines.extend(unclear.map(|name| format!("Check the outline: {name}")));
    for (path, failure) in &report.failed {
        lines.push(format!("Not imported: {}: {failure}", path.display()));
    }
    Ok(Answer {
        text: lines.join("\n") + "\n",
        is_good: report.failed.is_empty(),
    })
}
