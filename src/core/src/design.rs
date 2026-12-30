use crate::airfoil_characteristics::{AirfoilCharacteristics, AirfoilCharacteristicsByName};
use crate::classic;
use crate::error::{CalculationError, Input};
use crate::model::{CalculationMode, Section, Variant};
use crate::performance::{self, Performance};
use crate::planform::Planform;
use crate::suggestion::{usual_airfoil_thickness, usual_wing_mass};
use crate::units::{
    Degrees, Grams, GramsPerSquareDecimeter, Millimeters, Percent, SquareDecimeters,
};
use crate::v_tail::{TailDihedral, VTailAreas};

pub(crate) const MM2_PER_DM2: f64 = 10_000.0;

/// "Perseke" stands for volume 3 of his books and "Thies" for volume 1, both as cited in the old
/// Liftoff.
#[derive(Debug, Clone, PartialEq)]
pub struct Design {
    pub wing: WingResult,
    pub mass_g: Grams,
    pub zero_lift_moment_coefficient: f64,
    pub zero_lift_angle_degrees: Degrees,
    /// All positions are behind the leading edge of the wing root and assume a wing with a
    /// straight, unswept quarter-chord line.
    pub center_of_pressure_mm: Millimeters,
    /// The center of pressure, moved forward by [`Self::recommended_static_margin_percent`].
    pub center_of_gravity_mm: Millimeters,
    /// Center of pressure plus the entered static margin.
    pub neutral_point_mm: Millimeters,
    /// The entered static margin in percent of the area-bisecting chord.
    pub static_margin_mm: Millimeters,
    pub recommended_static_margin_percent: Percent,
    pub horizontal_tail: HorizontalTailResult,
    /// Of the tail in `horizontal_tail`. `None` for a horizontal tail.
    pub v_tail_areas: Option<VTailAreas>,
    /// The recommended one, also for a V-tail.
    pub vertical_tail_area_dm2: SquareDecimeters,
    pub thies_yaw_stability_factor: f64,
    pub performance: Performance,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WingResult {
    pub area_dm2: SquareDecimeters,
    pub aspect_ratio: f64,
    pub mean_chord_mm: Millimeters,
    pub area_bisecting_chord_mm: Millimeters,
    pub area_bisecting_position_mm: Millimeters,
    pub effective_taper_ratio: f64,
}

/// What needs no airfoils. The mass and the airfoil thickness need the wing loading.
#[derive(Debug, Clone, PartialEq)]
pub struct Overview {
    pub wing: WingResult,
    pub mass_g: Option<Grams>,
    /// Of a wing of this size, by a rule of thumb.
    pub usual_wing_mass_g: Grams,
    /// For this wing loading, by a rule of thumb.
    pub usual_airfoil_thickness_percent: Option<Percent>,
}

/// The tail that gives the wanted neutral point. Sizes of a V-tail are real, along its halves.
#[derive(Debug, Clone, PartialEq)]
pub struct HorizontalTailResult {
    pub tail_arm_mm: Millimeters,
    pub area_dm2: SquareDecimeters,
    pub area_percent_of_wing: Percent,
    pub wingspan_mm: Millimeters,
    pub mean_chord_mm: Millimeters,
    /// Of a V-tail, only the part that works as a horizontal tail counts.
    pub horizontal_tail_volume_coefficient: f64,
    /// Counts the area seen from above.
    pub fai_wing_loading_g_per_dm2: GramsPerSquareDecimeter,
}

pub fn overview(variant: &Variant, mode: CalculationMode) -> Result<Overview, CalculationError> {
    let planform = design_planform(variant, mode)?;
    let wing = WingResult::new(&planform);
    let wing_loading = variant.design.wing_loading_g_per_dm2;
    Ok(Overview {
        mass_g: wing_loading.map(|loading| Grams(loading.0 * wing.area_dm2.0)),
        usual_wing_mass_g: usual_wing_mass(&planform),
        usual_airfoil_thickness_percent: wing_loading.map(usual_airfoil_thickness),
        wing,
    })
}

pub fn design_model(
    variant: &Variant,
    airfoils: &AirfoilCharacteristicsByName,
    mode: CalculationMode,
) -> Result<Design, CalculationError> {
    let missing = CalculationError::MissingInput;
    let inputs = &variant.design;
    let wing_loading = inputs
        .wing_loading_g_per_dm2
        .ok_or(missing(Input::WingLoading))?;
    let static_margin = inputs
        .static_margin_percent
        .ok_or(missing(Input::StaticMargin))?;
    let lift_coefficient = inputs
        .lift_coefficient
        .filter(|&c| c > 0.0)
        .ok_or(missing(Input::LiftCoefficient))?;

    let wing_airfoils = WingAirfoils::new(&variant.wing.sections, airfoils, mode)?;
    let planform = design_planform(variant, mode)?;
    let bisector = planform.area_bisector();
    let chord = bisector.chord;
    let wingspan = planform.wingspan();
    let wingspan_m = wingspan / 1000.0;
    let area_dm2 = planform.area() / MM2_PER_DM2;
    let aspect_ratio = planform.aspect_ratio();

    let zero_lift_moment =
        wing_airfoils.blend(bisector.y, |airfoil| airfoil.zero_lift_moment_coefficient);
    let zero_lift_angle = wing_airfoils.blend(bisector.y, |a| a.zero_lift_angle_degrees.0);

    // Perseke p. 124, in dm.
    let tail_arm_dm = match inputs.tail_arm_mm {
        Some(arm) => arm.0 / 100.0,
        None => {
            let factor = 0.0476 * (wingspan_m - 1.8) + 0.7;
            factor * aspect_ratio.powf(1.0 / 8.0) * (area_dm2 / 100.0).sqrt() * 10.0
        }
    };

    // Perseke p. 125. Measured behind the leading edge at the area-bisecting chord.
    let static_margin_mm = chord * static_margin.0 / 100.0;
    let center_of_pressure = chord * (0.25 - zero_lift_moment / lift_coefficient);
    let neutral_point = center_of_pressure + static_margin_mm;
    let leading_edge = (planform.root_chord() - chord) / 4.0;

    let Percent(recommended_static_margin) = static_margin_for(zero_lift_moment);

    // Perseke p. 118, with the formula he changed in 1989.
    if aspect_ratio <= 3.2 {
        return Err(CalculationError::AspectRatioTooLow);
    }
    let tail_aspect_ratio: f64 = 3.0 + wingspan / 2000.0;
    let correction = ((aspect_ratio - 3.2).powf(1.0 / ((aspect_ratio - 4.0) * 0.13 + 7.0))
        + 2.0 * tail_aspect_ratio.log10())
        / 5.287;
    let horizontal_area =
        (neutral_point - 0.25 * chord) * area_dm2 / (tail_arm_dm * 100.0 * correction);
    let dihedral = TailDihedral::of(variant)?;
    let tail_area = horizontal_area / dihedral.horizontal_share();
    let tail_wingspan = (tail_aspect_ratio * tail_area).sqrt() * 100.0;
    let tail_chord = tail_area / tail_wingspan * MM2_PER_DM2;
    let mass_g = wing_loading.0 * area_dm2;

    // Perseke p. 125, with the factor 1.4 instead of 2.57.
    let vertical_tail_area = (area_dm2 / 100.0 * wingspan_m)
        / (35.5 * (1.4 / wingspan_m).cbrt() * tail_arm_dm / 1000.0 * 2.0);

    let v_tail_areas = dihedral.areas(variant, tail_area);
    let built_vertical_area = v_tail_areas.map_or(vertical_tail_area, |areas| areas.vertical_dm2.0);

    let center_of_pressure = center_of_pressure + leading_edge;
    let performance = performance::calculate(&performance::Flight {
        planform: &planform,
        airfoils: &wing_airfoils,
        mode,
        wing_loading_g_per_dm2: wing_loading.0,
        mass_g,
        tail_arm_dm,
        tail_chord,
        tail_area_ratio: tail_area / area_dm2,
        recommended_static_margin_percent: recommended_static_margin,
    });

    Ok(Design {
        wing: WingResult::new(&planform),
        mass_g: Grams(mass_g),
        zero_lift_moment_coefficient: zero_lift_moment,
        zero_lift_angle_degrees: Degrees(zero_lift_angle),
        center_of_pressure_mm: Millimeters(center_of_pressure),
        center_of_gravity_mm: Millimeters(
            center_of_pressure * (1.0 - recommended_static_margin / 100.0),
        ),
        neutral_point_mm: Millimeters(neutral_point + leading_edge),
        static_margin_mm: Millimeters(static_margin_mm),
        recommended_static_margin_percent: Percent(recommended_static_margin),
        horizontal_tail: HorizontalTailResult {
            tail_arm_mm: Millimeters(tail_arm_dm * 100.0),
            area_dm2: SquareDecimeters(tail_area),
            area_percent_of_wing: Percent(tail_area / area_dm2 * 100.0),
            wingspan_mm: Millimeters(tail_wingspan),
            mean_chord_mm: Millimeters(tail_chord),
            // Thies p. 78.
            horizontal_tail_volume_coefficient: tail_arm_dm * horizontal_area / area_dm2 / chord
                * 100.0,
            fai_wing_loading_g_per_dm2: GramsPerSquareDecimeter(
                mass_g / (area_dm2 + tail_area * dihedral.cos()),
            ),
        },
        v_tail_areas,
        vertical_tail_area_dm2: SquareDecimeters(vertical_tail_area),
        // Thies p. 91.
        thies_yaw_stability_factor: area_dm2 * wingspan
            / 200.0
            / (tail_arm_dm * built_vertical_area),
        performance,
    })
}

impl WingResult {
    fn new(planform: &Planform) -> Self {
        let bisector = planform.area_bisector();
        Self {
            area_dm2: SquareDecimeters(planform.area() / MM2_PER_DM2),
            aspect_ratio: planform.aspect_ratio(),
            mean_chord_mm: Millimeters(planform.mean_chord()),
            area_bisecting_chord_mm: Millimeters(bisector.chord),
            area_bisecting_position_mm: Millimeters(bisector.y),
            effective_taper_ratio: 2.0 * planform.mean_chord() / planform.root_chord() - 1.0,
        }
    }
}

/// Needs only the wing and its airfoils.
pub(crate) fn recommended_static_margin(
    variant: &Variant,
    airfoils: &AirfoilCharacteristicsByName,
    mode: CalculationMode,
) -> Result<Percent, CalculationError> {
    let wing_airfoils = WingAirfoils::new(&variant.wing.sections, airfoils, mode)?;
    let bisector = design_planform(variant, mode)?.area_bisector();
    let moment = wing_airfoils.blend(bisector.y, |a| a.zero_lift_moment_coefficient);
    Ok(static_margin_for(moment))
}

/// After Perseke.
fn static_margin_for(zero_lift_moment_coefficient: f64) -> Percent {
    let moment = zero_lift_moment_coefficient.abs();
    Percent(moment.sqrt() * 48.0 - (12.66 * moment).powf(1.38) + 2.65)
}

pub(crate) fn design_planform(
    variant: &Variant,
    mode: CalculationMode,
) -> Result<Planform, CalculationError> {
    if variant.wing.sections.len() < 2 {
        return Err(CalculationError::UnusablePlanform);
    }
    match mode {
        CalculationMode::Modern => Planform::new(&variant.wing.sections),
        CalculationMode::Classic => Planform::new(&classic::simplified_sections(variant)),
    }
}

/// The airfoils along the half wing, blended in between.
pub(crate) struct WingAirfoils<'a> {
    stations: Vec<(f64, &'a AirfoilCharacteristics)>,
}

impl<'a> WingAirfoils<'a> {
    pub fn new(
        sections: &[Section],
        airfoils: &'a AirfoilCharacteristicsByName,
        mode: CalculationMode,
    ) -> Result<Self, CalculationError> {
        let mut stations = Vec::new();
        let last = sections.len().saturating_sub(1);
        for (index, section) in sections.iter().enumerate() {
            let is_end = index == 0 || index == last;
            if mode == CalculationMode::Classic && !is_end {
                continue;
            }
            if let Some(name) = &section.airfoil {
                let airfoil = airfoils
                    .get(name)
                    .ok_or_else(|| CalculationError::UnknownAirfoil(name.clone()))?;
                stations.push((section.position_mm.0, airfoil));
            }
        }
        if stations.is_empty() {
            return Err(CalculationError::MissingInput(Input::Airfoil));
        }
        Ok(Self { stations })
    }

    pub fn root(&self) -> &'a AirfoilCharacteristics {
        self.stations[0].1
    }

    pub fn tip(&self) -> &'a AirfoilCharacteristics {
        self.stations[self.stations.len() - 1].1
    }

    pub fn blend(&self, y: f64, value: impl Fn(&AirfoilCharacteristics) -> f64) -> f64 {
        let points: Vec<_> = self.stations.iter().map(|&(y, a)| (y, value(a))).collect();
        crate::planform::interpolate(&points, y)
    }

    pub fn have_polars(&self) -> bool {
        self.stations
            .iter()
            .all(|(_, airfoil)| airfoil.polars.iter().any(|p| !p.points.is_empty()))
    }
}
