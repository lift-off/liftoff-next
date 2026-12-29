use std::path::Path;

use liftoff_adapters::airfoil_library::{AirfoilEntry, AirfoilLibrary, import_folder};
use serde::Serialize;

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
