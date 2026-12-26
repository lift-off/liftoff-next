//! The narrow interface between UI and calculation. It uses the names of the
//! `.liftoff` draft and goes away once the core has its domain model.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    pub position_mm: f64,
    pub chord_mm: f64,
    #[serde(default)]
    pub sweep_offset_mm: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub airfoil: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thickness_percent: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spar_width_mm: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Wing {
    pub sections: Vec<Section>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HorizontalTail {
    pub distance_from_wing_mm: f64,
    pub sections: Vec<Section>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignInputs {
    pub wing_loading_g_per_dm2: f64,
    pub static_margin_percent: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Variant {
    pub wing: Wing,
    pub horizontal_tail: HorizontalTail,
    pub design: DesignInputs,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignResult {
    /// Distance behind the leading edge of the wing root. Placeholder.
    pub center_of_gravity_mm: f64,
    /// Distance behind the leading edge of the wing root. Placeholder.
    pub neutral_point_mm: f64,
    pub mass_g: f64,
    pub area_dm2: f64,
    pub aspect_ratio: f64,
    pub mean_aerodynamic_chord_mm: f64,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DesignError {
    InvalidSections,
    PositionOutsideWing,
}

#[derive(Debug, Serialize)]
pub struct SampleModel {
    pub name: String,
    pub variant: Variant,
}

/// The first variant of each embedded sample model.
pub fn sample_models() -> Vec<SampleModel> {
    #[derive(Deserialize)]
    struct ModelFile {
        name: String,
        variants: Vec<Variant>,
    }

    [
        include_str!("../samples/quasar-e.liftoff"),
        include_str!("../samples/asw-15b.liftoff"),
        include_str!("../samples/nimbus-4.liftoff"),
    ]
    .into_iter()
    .map(|json| {
        let mut file: ModelFile = serde_json::from_str(json).expect("sample model is valid");
        SampleModel {
            name: file.name,
            variant: file.variants.swap_remove(0),
        }
    })
    .collect()
}
