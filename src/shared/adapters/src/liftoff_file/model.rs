use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Airfoil, UnknownFields};

/// A model with all its variants and all airfoils they use. Holds inputs only, no results.
///
/// `None` means "not entered".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelFile {
    pub format: ModelFormat,
    pub format_version: u32,
    /// UUID. Stays the same when the file is renamed, synced or shared.
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// RFC 3339 in UTC. For display only, not for detecting conflicts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified_at: Option<String>,
    /// `None` means: use the app setting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calculation_mode: Option<CalculationMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub airfoil_database_version: Option<String>,
    pub variants: Vec<Variant>,
    /// Keyed by the name used in [`Section::airfoil`].
    #[serde(default)]
    pub airfoils: BTreeMap<String, Airfoil>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ModelFormat {
    #[default]
    #[serde(rename = "liftoff-model")]
    LiftoffModel,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CalculationMode {
    #[default]
    Modern,
    Classic,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Variant {
    /// UUID.
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub wing: Wing,
    /// `None` means: Liftoff suggests one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizontal_tail: Option<HorizontalTail>,
    /// Between the two halves of a V-tail, seen from behind. `horizontal_tail` then holds its real
    /// size along the halves. `None` means that the model has a horizontal tail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub v_tail_opening_angle_degrees: Option<f64>,
    pub design: Design,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neutral_point: Option<NeutralPointRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spar: Option<Spar>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wing_joiner: Option<WingJoiner>,
    /// `None` means: the user has not started to build the spar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spar_build: Option<SparBuild>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legacy: Option<LegacyValues>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Wing {
    /// Right half from the center line outwards: root first, tip last.
    pub sections: Vec<Section>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HorizontalTail {
    /// From the leading edge of the wing root to the leading edge of the tail root.
    pub distance_from_wing_mm: f64,
    /// Right half from the center line outwards: root first, tip last.
    pub sections: Vec<Section>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    /// Distance from the center line.
    pub position_mm: f64,
    pub chord_mm: f64,
    /// Leading edge behind (+) or ahead of (-) the leading edge of the root. `None` means that the
    /// quarter-chord line is straight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sweep_offset_mm: Option<f64>,
    /// Key in [`ModelFile::airfoils`]. `None` means: blended between the neighbors.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub airfoil: Option<String>,
    /// Built thickness for the spar calculation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thickness_percent: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spar_width_mm: Option<f64>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Design {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wing_loading_g_per_dm2: Option<f64>,
    /// Everything but the wing. Liftoff suggests a wing loading from it if none is entered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mass_without_wing_g: Option<f64>,
    /// `None` means: Liftoff uses the recommended one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub static_margin_percent: Option<f64>,
    /// Lift coefficient the center of gravity is designed for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lift_coefficient: Option<f64>,
    /// `None` means: Liftoff suggests a value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tail_arm_mm: Option<f64>,
    /// Behind the leading edge of the wing root. Adopted from the test flight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub center_of_gravity_mm: Option<f64>,
    /// Between the chord lines of wing and tail. Adopted from the test flight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decalage_degrees: Option<f64>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

/// Range of lift coefficients for the neutral point calculation.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NeutralPointRange {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_lift_coefficient: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_lift_coefficient: Option<f64>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Spar {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub construction: Option<SparConstruction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_lift_coefficient: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_speed_m_per_s: Option<f64>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SparConstruction {
    Carbon,
    Pine,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct WingJoiner {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<JoinerShape>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

/// What the user has already built of a carbon spar. The lengths are those of the laid rovings,
/// in the order of laying.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SparBuild {
    /// The rovings per cap as the user last saw them, to notice a later change of the model.
    #[serde(default)]
    pub confirmed_cuts: Vec<RovingCut>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_upper_laid_mm: Vec<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_lower_laid_mm: Vec<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub right_upper_laid_mm: Vec<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub right_lower_laid_mm: Vec<f64>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

/// Rovings with the same length in one spar cap.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RovingCut {
    /// From the center line.
    pub length_mm: f64,
    pub count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum JoinerShape {
    Rectangular,
    Round,
}

/// Values from an old file that contradicts itself. Only the classic mode uses them.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyValues {
    /// The single panel break the old design calculation used, if it is not the first break of
    /// the wing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simplified_panel_break: Option<PanelBreak>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelBreak {
    pub position_mm: f64,
    pub chord_mm: f64,
}
