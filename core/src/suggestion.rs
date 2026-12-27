//! Values for inputs that the user has not decided yet.

use crate::airfoil_characteristics::AirfoilCharacteristicsByName;
use crate::design::{MM2_PER_DM2, design_model, design_planform, recommended_static_margin};
use crate::error::CalculationError;
use crate::model::{CalculationMode, HorizontalTail, Section, Variant};
use crate::planform::Planform;
use crate::units::{Grams, GramsPerSquareDecimeter, Millimeters, Percent};

/// Only for missing inputs. A value is also `None` if it cannot be calculated.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Suggestions {
    /// Needs the mass without the wing.
    pub wing_loading_g_per_dm2: Option<GramsPerSquareDecimeter>,
    pub static_margin_percent: Option<Percent>,
    /// Rectangular, in the size that the design calculation asks for.
    pub horizontal_tail: Option<HorizontalTail>,
}

/// Each suggestion counts for the next one. All are rounded to what one can enter and build.
pub fn suggest(
    variant: &Variant,
    airfoils: &AirfoilCharacteristicsByName,
    mode: CalculationMode,
) -> Suggestions {
    let mut variant = variant.clone();
    let mut suggestions = Suggestions::default();
    if variant.design.wing_loading_g_per_dm2.is_none() {
        let loading = wing_loading(&variant, mode);
        suggestions.wing_loading_g_per_dm2 = loading;
        variant.design.wing_loading_g_per_dm2 = loading;
    }
    if variant.design.static_margin_percent.is_none() {
        let margin = recommended_static_margin(&variant, airfoils, mode).ok();
        let margin = margin.map(|m| Percent(to_tenths(m.0)));
        suggestions.static_margin_percent = margin;
        variant.design.static_margin_percent = margin;
    }
    if variant.horizontal_tail.is_none() {
        suggestions.horizontal_tail = horizontal_tail(&variant, airfoils, mode).ok();
    }
    suggestions
}

fn wing_loading(variant: &Variant, mode: CalculationMode) -> Option<GramsPerSquareDecimeter> {
    let mass_without_wing = variant.design.mass_without_wing_g?;
    let planform = design_planform(variant, mode).ok()?;
    let mass = usual_wing_mass(&planform) + mass_without_wing;
    let loading = mass.0 / (planform.area() / MM2_PER_DM2);
    Some(GramsPerSquareDecimeter(to_tenths(loading)))
}

fn horizontal_tail(
    variant: &Variant,
    airfoils: &AirfoilCharacteristicsByName,
    mode: CalculationMode,
) -> Result<HorizontalTail, CalculationError> {
    let tail = design_model(variant, airfoils, mode)?.horizontal_tail;
    let chord = tail.mean_chord_mm.0.round();
    let root_chord = variant.wing.sections[0].chord_mm.0;
    let section = |position: f64| Section {
        position_mm: Millimeters(position),
        chord_mm: Millimeters(chord),
        sweep_offset_mm: Some(Millimeters(0.0)),
        ..Section::default()
    };
    Ok(HorizontalTail {
        // The tail arm goes from quarter chord to quarter chord.
        distance_from_wing_mm: Millimeters(
            (tail.tail_arm_mm.0 + (root_chord - chord) / 4.0).round(),
        ),
        sections: vec![section(0.0), section((tail.wingspan_mm.0 / 2.0).round())],
    })
}

/// Rule of thumb of the old Liftoff (`calcflaechenbelastung.pas`), which names no source.
pub(crate) fn usual_wing_mass(planform: &Planform) -> Grams {
    let wingspan_m = planform.wingspan() / 1000.0;
    let kg_per_m2 = 0.43 * (wingspan_m.powf(0.25) + planform.aspect_ratio().powf(0.333));
    Grams(kg_per_m2 * 10.0 * planform.area() / MM2_PER_DM2)
}

/// Rule of thumb of the old Liftoff (`calcflaechenbelastung.pas`), which names no source.
pub(crate) fn usual_airfoil_thickness(wing_loading: GramsPerSquareDecimeter) -> Percent {
    Percent(1.75 * wing_loading.0.sqrt())
}

fn to_tenths(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}
