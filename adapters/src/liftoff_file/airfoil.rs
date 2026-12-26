use serde::{Deserialize, Serialize};

use super::UnknownFields;

/// A single airfoil in its own `.liftoff` file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AirfoilFile {
    pub format: AirfoilFormat,
    pub format_version: u32,
    pub name: String,
    #[serde(flatten)]
    pub airfoil: Airfoil,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AirfoilFormat {
    #[default]
    #[serde(rename = "liftoff-airfoil")]
    LiftoffAirfoil,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Airfoil {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Where the coordinates come from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The outline is probably damaged. A person has to check it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub outline_unclear: bool,
    /// `[x, y]` as fraction of the chord: trailing edge, upper side, leading edge, lower side,
    /// trailing edge.
    pub coordinates: Vec<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub polars: Vec<Polar>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Polar {
    pub reynolds: f64,
    /// Program and version that computed the polar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// How reliable the airfoil analysis is, from 0 to 1. The median over the points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    /// `[lift coefficient, drag coefficient]`
    pub points: Vec<[f64; 2]>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

fn is_false(value: &bool) -> bool {
    !value
}
