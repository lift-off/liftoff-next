use liftoff_adapters::liftoff_file::{HorizontalTail, Section, UnknownFields, Variant};
use liftoff_core::airfoil_characteristics::AirfoilCharacteristicsByName;
use liftoff_core::design;
use liftoff_core::error::{CalculationError, Input};
use liftoff_core::model::CalculationMode;
use liftoff_core::neutral_point::neutral_point;
use liftoff_core::performance::PerformancePoint;
use serde::Serialize;

pub const MODE: CalculationMode = CalculationMode::Modern;

/// What the editor shows. A part is missing if it cannot be calculated, `problem` tells why.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    overview: Option<Overview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stability: Option<Stability>,
    #[serde(skip_serializing_if = "Option::is_none")]
    problem: Option<Problem>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Overview {
    mass_g: f64,
    area_dm2: f64,
    aspect_ratio: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    best_glide_ratio: Option<BestGlideRatio>,
}

/// Positions are behind the leading edge of the wing root.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Stability {
    centers_of_gravity_mm: CentersOfGravity,
    neutral_point_mm: f64,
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
enum Problem {
    AspectRatioTooLow,
    TailTooClose,
    UnknownAirfoil,
    MissingAirfoil,
    MissingWingLoading,
    MissingLiftCoefficient,
    MissingStaticMargin,
    MissingHorizontalTail,
    Other,
}

impl From<CalculationError> for Problem {
    fn from(error: CalculationError) -> Self {
        match error {
            CalculationError::AspectRatioTooLow => Self::AspectRatioTooLow,
            CalculationError::TailTooClose => Self::TailTooClose,
            CalculationError::UnknownAirfoil(_) => Self::UnknownAirfoil,
            CalculationError::MissingInput(input) => match input {
                Input::Airfoil => Self::MissingAirfoil,
                Input::WingLoading => Self::MissingWingLoading,
                Input::LiftCoefficient => Self::MissingLiftCoefficient,
                Input::StaticMargin => Self::MissingStaticMargin,
                Input::HorizontalTail => Self::MissingHorizontalTail,
                Input::AirfoilThickness | Input::SparWidth => Self::Other,
            },
            _ => Self::Other,
        }
    }
}

pub fn design_model(variant: &Variant, airfoils: &AirfoilCharacteristicsByName) -> DesignResult {
    let mut variant = variant.to_domain();
    // The core lists centers of gravity for a range. The editor needs only the entered one.
    variant.neutral_point.min_lift_coefficient = variant.design.lift_coefficient;
    variant.neutral_point.max_lift_coefficient = variant.design.lift_coefficient;

    let design = match design::design_model(&variant, airfoils, MODE) {
        Ok(design) => design,
        Err(error) => {
            return DesignResult {
                problem: Some(error.into()),
                ..DesignResult::default()
            };
        }
    };
    let overview = Some(Overview {
        mass_g: design.mass_g.0,
        area_dm2: design.wing.area_dm2.0,
        aspect_ratio: design.wing.aspect_ratio,
        best_glide_ratio: best_glide_ratio(&design.performance.points),
    });

    let margin = design.recommended_static_margin_percent;
    match neutral_point(&variant, airfoils, margin, MODE) {
        Ok(result) => DesignResult {
            overview,
            stability: result.centers_of_gravity.first().map(|center| Stability {
                centers_of_gravity_mm: CentersOfGravity {
                    safe: center.safe_mm.0,
                    glide: center.glide_mm.0,
                    speed: center.speed_mm.0,
                },
                neutral_point_mm: result.neutral_point_mm.0,
            }),
            problem: None,
        },
        Err(error) => DesignResult {
            overview,
            stability: None,
            problem: Some(error.into()),
        },
    }
}

/// A rectangular tail of the size that the design calculation asks for.
pub fn suggested_tail(
    variant: &Variant,
    airfoils: &AirfoilCharacteristicsByName,
) -> Option<HorizontalTail> {
    let design = design::design_model(&variant.to_domain(), airfoils, MODE).ok()?;
    let tail = design.horizontal_tail;
    let chord_mm = tail.mean_chord_mm.0.round();
    let root_chord_mm = variant.wing.sections.first()?.chord_mm;
    let section = |position_mm: f64| Section {
        position_mm,
        chord_mm,
        sweep_offset_mm: Some(0.0),
        ..Section::default()
    };
    Some(HorizontalTail {
        // The tail arm goes from quarter chord to quarter chord.
        distance_from_wing_mm: (tail.tail_arm_mm.0 + (root_chord_mm - chord_mm) / 4.0).round(),
        sections: vec![section(0.0), section((tail.wingspan_mm.0 / 2.0).round())],
        unknown: UnknownFields::new(),
    })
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
    use crate::documents::OpenModel;
    use crate::documents::tests::test_documents;
    use crate::samples;

    /// The samples with their airfoils.
    fn sample_variants() -> Vec<(Variant, AirfoilCharacteristicsByName)> {
        let mut documents = test_documents();
        samples::files()
            .into_iter()
            .map(|file| {
                let OpenModel {
                    id, mut variants, ..
                } = documents.open_sample(file);
                let variant = variants.swap_remove(0);
                let airfoils = documents.characteristics(id, &variant).unwrap().clone();
                (variant, airfoils)
            })
            .collect()
    }

    #[test]
    fn every_sample_is_stable_at_the_safe_level() {
        for (variant, airfoils) in sample_variants() {
            let result = design_model(&variant, &airfoils);
            assert_eq!(result.problem, None);
            let stability = result.stability.unwrap();
            let centers = &stability.centers_of_gravity_mm;
            assert!(0.0 < centers.safe && centers.safe < centers.glide);
            assert!(centers.safe < stability.neutral_point_mm);
            assert!(result.overview.unwrap().best_glide_ratio.unwrap().value > 10.0);
        }
    }

    #[test]
    fn sweep_moves_the_neutral_point_and_the_center_of_gravity() {
        let (mut variant, airfoils) = sample_variants().swap_remove(0);
        let straight = design_model(&variant, &airfoils).stability.unwrap();
        let tip = variant.wing.sections.last_mut().unwrap();
        tip.sweep_offset_mm = tip.sweep_offset_mm.map(|offset| offset + 100.0);
        let swept = design_model(&variant, &airfoils).stability.unwrap();
        assert!(swept.neutral_point_mm > straight.neutral_point_mm);
        assert!(swept.centers_of_gravity_mm.safe > straight.centers_of_gravity_mm.safe);
    }

    #[test]
    fn a_tail_too_close_to_the_wing_is_a_problem() {
        let (mut variant, airfoils) = sample_variants().swap_remove(0);
        variant
            .horizontal_tail
            .as_mut()
            .unwrap()
            .distance_from_wing_mm = 100.0;
        let result = design_model(&variant, &airfoils);
        assert_eq!(result.problem, Some(Problem::TailTooClose));
        assert!(result.overview.is_some());
    }

    #[test]
    fn the_suggested_tail_gives_a_stable_model() {
        for (mut variant, airfoils) in sample_variants() {
            variant.horizontal_tail = None;
            let without = design_model(&variant, &airfoils);
            assert_eq!(without.problem, Some(Problem::MissingHorizontalTail));
            variant.horizontal_tail = suggested_tail(&variant, &airfoils);
            let stability = design_model(&variant, &airfoils).stability.unwrap();
            assert!(stability.centers_of_gravity_mm.safe < stability.neutral_point_mm);
        }
    }

    #[test]
    fn a_best_point_outside_the_polars_is_uncertain() {
        let (variant, airfoils) = sample_variants().swap_remove(0);
        let design = design::design_model(&variant.to_domain(), &airfoils, MODE).unwrap();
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
