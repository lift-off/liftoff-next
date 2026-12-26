use liftoff_adapters::liftoff_file::{AirfoilFile, Variant};
use liftoff_core::airfoil_characteristics::{AirfoilCharacteristics, AirfoilCharacteristicsByName};
use liftoff_core::design::design_model;
use liftoff_core::error::CalculationError;
use liftoff_core::model::CalculationMode;
use liftoff_core::neutral_point::neutral_point;
use liftoff_core::performance::PerformancePoint;
use serde::Serialize;

const MODE: CalculationMode = CalculationMode::Modern;

/// What the editor shows. Positions are behind the leading edge of the wing root.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignResult {
    centers_of_gravity_mm: CentersOfGravity,
    neutral_point_mm: f64,
    mass_g: f64,
    area_dm2: f64,
    aspect_ratio: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    best_glide_ratio: Option<BestGlideRatio>,
}

#[derive(Debug, Serialize)]
struct CentersOfGravity {
    safe: f64,
    glide: f64,
    speed: f64,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct BestGlideRatio {
    value: f64,
    is_uncertain: bool,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    AspectRatioTooLow,
    TailTooClose,
    Other,
}

impl From<CalculationError> for Problem {
    fn from(error: CalculationError) -> Self {
        match error {
            CalculationError::AspectRatioTooLow => Self::AspectRatioTooLow,
            CalculationError::TailTooClose => Self::TailTooClose,
            _ => Self::Other,
        }
    }
}

/// Keeps the prepared airfoils, because every step of a drag calculates again.
pub struct Calculator {
    airfoils: AirfoilCharacteristicsByName,
}

impl Calculator {
    pub fn new(airfoils: &[AirfoilFile]) -> Self {
        let airfoils = airfoils
            .iter()
            .map(|file| {
                let characteristics = AirfoilCharacteristics::new(&file.airfoil.to_domain(), MODE)
                    .expect("embedded airfoil is usable");
                (file.name.clone(), characteristics)
            })
            .collect();
        Self { airfoils }
    }

    pub fn design_model(&self, variant: &Variant) -> Result<DesignResult, Problem> {
        let mut variant = variant.to_domain();
        // The core lists centers of gravity for a range. The editor needs only the entered one.
        variant.neutral_point.min_lift_coefficient = variant.design.lift_coefficient;
        variant.neutral_point.max_lift_coefficient = variant.design.lift_coefficient;

        let design = design_model(&variant, &self.airfoils, MODE)?;
        let margin = design.recommended_static_margin_percent;
        let stability = neutral_point(&variant, &self.airfoils, margin, MODE)?;
        let center_of_gravity = stability.centers_of_gravity.first().ok_or(Problem::Other)?;
        Ok(DesignResult {
            centers_of_gravity_mm: CentersOfGravity {
                safe: center_of_gravity.safe_mm.0,
                glide: center_of_gravity.glide_mm.0,
                speed: center_of_gravity.speed_mm.0,
            },
            neutral_point_mm: stability.neutral_point_mm.0,
            mass_g: design.mass_g.0,
            area_dm2: design.wing.area_dm2.0,
            aspect_ratio: design.wing.aspect_ratio,
            best_glide_ratio: best_glide_ratio(&design.performance.points),
        })
    }
}

/// Points outside the polars look better than they are. If the best one is such a point, this
/// returns the best covered point and marks it as uncertain.
fn best_glide_ratio(points: &[PerformancePoint]) -> Option<BestGlideRatio> {
    let best = |is_allowed: fn(&PerformancePoint) -> bool| {
        points
            .iter()
            .filter(|p| is_allowed(p))
            .max_by(|a, b| a.glide_ratio.total_cmp(&b.glide_ratio))
    };
    let overall = best(|_| true)?;
    let shown = best(|p| !p.is_outside_polars).unwrap_or(overall);
    Some(BestGlideRatio {
        value: shown.glide_ratio,
        is_uncertain: overall.is_outside_polars,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples;

    fn calculator() -> Calculator {
        Calculator::new(&samples::airfoils())
    }

    #[test]
    fn every_sample_is_stable_at_the_safe_level() {
        for sample in samples::models() {
            let result = calculator().design_model(&sample.variant).unwrap();
            let centers = &result.centers_of_gravity_mm;
            assert!(0.0 < centers.safe && centers.safe < centers.glide);
            assert!(centers.safe < result.neutral_point_mm, "{}", sample.name);
            assert!(result.best_glide_ratio.unwrap().value > 10.0);
        }
    }

    #[test]
    fn a_tail_too_close_to_the_wing_is_a_problem() {
        let mut variant = samples::models().swap_remove(0).variant;
        variant
            .horizontal_tail
            .as_mut()
            .unwrap()
            .distance_from_wing_mm = 100.0;
        let result = calculator().design_model(&variant);
        assert_eq!(result.unwrap_err(), Problem::TailTooClose);
    }

    #[test]
    fn a_best_point_outside_the_polars_is_uncertain() {
        let variant = samples::models().swap_remove(0).variant.to_domain();
        let design = design_model(&variant, &calculator().airfoils, MODE).unwrap();
        let mut points = design.performance.points[..2].to_vec();
        points[0].glide_ratio = 20.0;
        points[0].is_outside_polars = false;
        points[1].glide_ratio = 30.0;
        points[1].is_outside_polars = true;
        let expected = BestGlideRatio {
            value: 20.0,
            is_uncertain: true,
        };
        assert_eq!(best_glide_ratio(&points), Some(expected));
    }
}
