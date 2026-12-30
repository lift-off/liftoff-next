use std::collections::BTreeMap;

use crate::airfoil::Airfoil;
use crate::units::{
    Degrees, Grams, GramsPerSquareDecimeter, MetersPerSecond, Millimeters, Percent,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CalculationMode {
    #[default]
    Modern,
    /// Gives the results of the old Liftoff, including its errors.
    Classic,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub name: String,
    /// Overrides the setting of the app.
    pub calculation_mode: Option<CalculationMode>,
    pub variants: Vec<Variant>,
    /// Keyed by the name that [`Section::airfoil`] uses.
    pub airfoils: BTreeMap<String, Airfoil>,
}

/// Inputs only. `None` means "not entered".
#[derive(Debug, Clone, PartialEq)]
pub struct Variant {
    pub name: String,
    pub wing: Wing,
    pub horizontal_tail: Option<HorizontalTail>,
    /// Between the two halves, seen from behind, above 0 and at most 180 degrees. The tail is then a
    /// V-tail, and its positions run along the slanted halves.
    pub v_tail_opening_angle_degrees: Option<Degrees>,
    pub design: DesignInputs,
    pub neutral_point: NeutralPointInputs,
    pub spar: SparInputs,
    pub wing_joiner: Option<WingJoinerShape>,
    pub legacy_panel_break: Option<LegacyPanelBreak>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Wing {
    /// Right half from the root to the tip. The left half is mirrored.
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HorizontalTail {
    /// Leading edge of the wing root to leading edge of the tail root.
    pub distance_from_wing_mm: Millimeters,
    /// Right half from the root to the tip. The left half is mirrored.
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Section {
    /// Distance from the center line, 0 at the root.
    pub position_mm: Millimeters,
    pub chord_mm: Millimeters,
    /// Leading edge behind (+) or ahead of (-) the leading edge of the root.
    /// `None` keeps the quarter-chord line straight.
    pub sweep_offset_mm: Option<Millimeters>,
    /// `None` blends the airfoils of the neighbours.
    pub airfoil: Option<String>,
    /// Built thickness for the spar, in percent of the chord.
    pub thickness_percent: Option<Percent>,
    pub spar_width_mm: Option<Millimeters>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DesignInputs {
    pub wing_loading_g_per_dm2: Option<GramsPerSquareDecimeter>,
    /// Everything but the wing. Only [`suggest`](crate::suggestion::suggest) uses it, for a missing
    /// wing loading.
    pub mass_without_wing_g: Option<Grams>,
    pub static_margin_percent: Option<Percent>,
    /// The center of gravity is calculated for this lift coefficient.
    pub lift_coefficient: Option<f64>,
    /// `None` lets the calculation suggest a value.
    pub tail_arm_mm: Option<Millimeters>,
    /// What the user adopted from the test flight, behind the leading edge of the wing root. The
    /// calculations suggest their own values and do not use it.
    pub center_of_gravity_mm: Option<Millimeters>,
    /// Also adopted from the test flight.
    pub decalage_degrees: Option<Degrees>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NeutralPointInputs {
    pub min_lift_coefficient: Option<f64>,
    pub max_lift_coefficient: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SparInputs {
    pub construction: Option<SparConstruction>,
    pub max_lift_coefficient: Option<f64>,
    pub max_speed_m_per_s: Option<MetersPerSecond>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SparConstruction {
    Carbon,
    Pine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WingJoinerShape {
    Rectangular,
    Round,
}

/// Old files store the panel break twice. This is the value the old design
/// calculation used, where it contradicts the wing sections. Only for
/// [`CalculationMode::Classic`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LegacyPanelBreak {
    pub position_mm: Millimeters,
    pub chord_mm: Millimeters,
}
