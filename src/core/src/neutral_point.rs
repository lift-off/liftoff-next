use std::f64::consts::PI;

use crate::airfoil_characteristics::AirfoilCharacteristicsByName;
use crate::classic;
use crate::design::{MM2_PER_DM2, WingAirfoils};
use crate::error::{CalculationError, Input};
use crate::model::{CalculationMode, Variant};
use crate::planform::Planform;
use crate::units::{Millimeters, Percent, SquareDecimeters};
use crate::v_tail::{TailDihedral, VTailAreas};

/// All positions are behind the leading edge of the wing root.
#[derive(Debug, Clone, PartialEq)]
pub struct NeutralPoint {
    pub mean_aerodynamic_chord_mm: Millimeters,
    pub wing_aerodynamic_center_mm: Millimeters,
    /// Behind the leading edge of the tail root.
    pub tail_aerodynamic_center_mm: Millimeters,
    /// Real area, also of a V-tail.
    pub tail_area_dm2: SquareDecimeters,
    /// `None` for a horizontal tail.
    pub v_tail_areas: Option<VTailAreas>,
    pub tail_aspect_ratio: f64,
    pub tail_mean_aerodynamic_chord_mm: Millimeters,
    pub tail_arm_mm: Millimeters,
    pub althaus_mm: Millimeters,
    pub perseke_mm: Millimeters,
    pub schenk_mm: Millimeters,
    /// The foremost of the three methods.
    pub neutral_point_mm: Millimeters,
    pub centers_of_gravity: Vec<CenterOfGravityAtLift>,
}

/// Flight without a moment of the tail.
#[derive(Debug, Clone, PartialEq)]
pub struct CenterOfGravityAtLift {
    pub lift_coefficient: f64,
    pub center_of_pressure_mm: Millimeters,
    pub safe_mm: Millimeters,
    pub glide_mm: Millimeters,
    pub speed_mm: Millimeters,
}

/// `recommended_static_margin_percent` comes from [`Design`](crate::design::Design).
pub fn neutral_point(
    variant: &Variant,
    airfoils: &AirfoilCharacteristicsByName,
    recommended_static_margin_percent: Percent,
    mode: CalculationMode,
) -> Result<NeutralPoint, CalculationError> {
    let tail_input = variant
        .horizontal_tail
        .as_ref()
        .ok_or(CalculationError::MissingInput(Input::HorizontalTail))?;
    if variant.wing.sections.len() < 2 {
        return Err(CalculationError::UnusablePlanform);
    }
    let wing = match mode {
        CalculationMode::Modern => Planform::new(&variant.wing.sections)?,
        CalculationMode::Classic => Planform::new(&classic::geometry_sections(variant))?,
    };
    let tail = Planform::new(&tail_input.sections)?;
    let dihedral = TailDihedral::of(variant)?;
    let root_airfoil = WingAirfoils::new(&variant.wing.sections, airfoils, mode)?.root();

    let chord = wing.mean_aerodynamic_chord();
    let wing_center = wing.aerodynamic_center();
    let tail_center = tail.aerodynamic_center();
    let tail_arm = tail_input.distance_from_wing_mm.0 - wing_center + tail_center;
    let geometry = Geometry {
        wing_aspect_ratio: wing.aspect_ratio(),
        tail_aspect_ratio: tail.aspect_ratio(),
        area_ratio: tail.area() * dihedral.horizontal_share() / wing.area(),
        span_ratio: wing.wingspan() / tail.wingspan(),
        tail_arm,
        half_span: wing.wingspan() / 2.0,
        chord,
    };
    let althaus = wing_center + geometry.althaus();
    let perseke = wing_center + geometry.perseke()?;
    let schenk = wing_center + geometry.schenk()?;

    let center_of_pressure =
        |lift: f64| wing_center - chord * root_airfoil.zero_lift_moment_coefficient / lift;
    let centers_of_gravity = lift_coefficients(variant)
        .map(|lift| {
            let center_of_pressure = center_of_pressure(lift);
            let margin_percent = recommended_static_margin_percent.0 - (lift - 0.4) * 20.0;
            let safe = center_of_pressure * (1.0 - margin_percent / 100.0) * 0.977;
            CenterOfGravityAtLift {
                lift_coefficient: lift,
                center_of_pressure_mm: Millimeters(center_of_pressure),
                safe_mm: Millimeters(safe),
                glide_mm: Millimeters(safe * 1.05),
                speed_mm: Millimeters(safe * 1.1),
            }
        })
        .collect();

    Ok(NeutralPoint {
        mean_aerodynamic_chord_mm: Millimeters(chord),
        wing_aerodynamic_center_mm: Millimeters(wing_center),
        tail_aerodynamic_center_mm: Millimeters(tail_center),
        tail_area_dm2: SquareDecimeters(tail.area() / MM2_PER_DM2),
        v_tail_areas: dihedral.areas(variant, tail.area() / MM2_PER_DM2),
        tail_aspect_ratio: tail.aspect_ratio(),
        tail_mean_aerodynamic_chord_mm: Millimeters(tail.mean_aerodynamic_chord()),
        tail_arm_mm: Millimeters(tail_arm),
        althaus_mm: Millimeters(althaus),
        perseke_mm: Millimeters(perseke),
        schenk_mm: Millimeters(schenk),
        neutral_point_mm: Millimeters(althaus.min(perseke).min(schenk)),
        centers_of_gravity,
    })
}

/// Steps of 0.1 in the entered range.
fn lift_coefficients(variant: &Variant) -> impl Iterator<Item = f64> {
    let entered = |value: Option<f64>, default: f64| value.filter(|&v| v > 0.0).unwrap_or(default);
    let from = entered(variant.neutral_point.min_lift_coefficient, 0.5);
    let to = entered(variant.neutral_point.max_lift_coefficient, 0.8);
    let steps = ((to - from) / 0.1 + 1e-6).floor().clamp(-1.0, 100.0) as i32;
    (0..=steps).map(move |step| from + f64::from(step) * 0.1)
}

struct Geometry {
    wing_aspect_ratio: f64,
    tail_aspect_ratio: f64,
    /// Tail to wing, for a V-tail only the part that works as a horizontal tail.
    area_ratio: f64,
    /// Wing to tail.
    span_ratio: f64,
    tail_arm: f64,
    half_span: f64,
    chord: f64,
}

/// Each method gives the distance of the neutral point behind the aerodynamic center of the wing.
impl Geometry {
    /// Althaus, as cited in the old Liftoff.
    fn althaus(&self) -> f64 {
        let (wing, tail) = (self.wing_aspect_ratio, self.tail_aspect_ratio);
        let volume = self.area_ratio * self.tail_arm / self.chord;
        let downwash = 4.0 / (wing + 2.0);
        let wing_lift_slope = 2.0 * PI * wing / (wing + 2.0);
        let tail_moment_slope =
            0.9 * volume * tail * PI / (1.0 + (1.0 + (tail / 2.0).powi(2)).sqrt());
        self.chord * tail_moment_slope / wing_lift_slope * (1.0 - downwash)
    }

    /// Perseke, volume 3, p. 118.
    fn perseke(&self) -> Result<f64, CalculationError> {
        let wing = self.wing_aspect_ratio;
        if wing <= 3.0 {
            return Err(CalculationError::AspectRatioTooLow);
        }
        let correction = ((wing - 3.0).powf(1.0 / ((wing - 4.0) * 0.13 + 7.0))
            + 2.0 * self.tail_aspect_ratio.log10())
            / 5.45;
        Ok(self.area_ratio * self.tail_arm * correction)
    }

    /// Schenk, FMT-Kolleg 7/1990.
    fn schenk(&self) -> Result<f64, CalculationError> {
        let (wing, tail) = (self.wing_aspect_ratio, self.tail_aspect_ratio);
        let distance = self.tail_arm / self.half_span;
        let downwash_factor = match distance {
            d if d <= 0.2 => return Err(CalculationError::TailTooClose),
            d if d < 0.4 => 6.14 - 8.25 * d,
            d if d < 0.6 => 4.05 - 3.0 * d,
            d if d < 1.0 => 2.92 - 1.12 * d,
            d if d < 1.6 => 2.05 - 0.25 * d,
            _ => 1.65,
        };
        let slope_ratio = wing * (tail + 2.0) / tail / (wing + 2.0);
        let efficiency = 1.0 - self.span_ratio.min(1.0) * downwash_factor / (1.0 + 0.5 * wing);
        Ok(self.tail_arm / (slope_ratio / self.area_ratio / efficiency + 1.0))
    }
}
