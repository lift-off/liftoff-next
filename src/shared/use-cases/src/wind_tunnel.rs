//! Computes the polars of airfoils that have none.

use liftoff_adapters::liftoff_file::{Polar, UnknownFields};
use liftoff_airfoil_analysis::{self as analysis, AirfoilAnalysis};
use liftoff_core::airfoil::Airfoil;
use liftoff_core::test_flight::{CoefficientTable, LiftAndDrag};
use serde::Serialize;

pub use liftoff_airfoil_analysis::{FlowConditions, InvalidCoordinates};

const METHOD: &str = "NeuralFoil 0.4.3 xlarge, Ncrit 9";
/// The same as in `tools/airfoils/build_jx_library.py`.
#[rustfmt::skip]
const REYNOLDS_THOUSANDS: [u32; 24] = [
    30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 170, 200, 250, 300, 350, 400, 500,
    600, 800, 1000, 1500,
];
/// Shorter polars say nothing about flying. The network then found almost no solution.
const MIN_POINTS: usize = 5;

/// Below this median, the airfoil analysis is not reliable. Of the JX airfoils, none is below 0.96.
/// Of 370 other airfoils, one in eight is below this at Re 100,000, mostly old thin and strongly
/// curved ones.
pub const LOW_CONFIDENCE: f64 = 0.8;

/// Leaves out the Reynolds numbers without a useful result. Takes about half a second.
pub fn polars(coordinates: &[[f64; 2]]) -> Vec<Polar> {
    let Ok(analysis) = AirfoilAnalysis::new(coordinates) else {
        return Vec::new();
    };
    let reynolds = REYNOLDS_THOUSANDS.map(|thousands| f64::from(thousands) * 1000.0);
    let polars = analysis.polars(&reynolds, &FlowConditions::default());
    let useful = polars.iter().filter(|p| p.points.len() >= MIN_POINTS);
    useful.map(to_file).collect()
}

/// One Reynolds number in the wind tunnel, with more than a polar in a file has.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Measurement {
    pub reynolds: f64,
    /// The median over the points, from 0 to 1. `None` without points.
    pub confidence: Option<f64>,
    /// Do not trust the values, see [`LOW_CONFIDENCE`]. Also true without points.
    pub is_uncertain: bool,
    /// The last point with a useful result. The real maximum can be higher.
    pub highest_lift: Option<MeasuredPoint>,
    pub lowest_drag: Option<MeasuredPoint>,
    /// The best ratio of lift to drag of the airfoil alone.
    pub best_glide: Option<MeasuredPoint>,
    /// In order of rising angle of attack.
    pub points: Vec<MeasuredPoint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeasuredPoint {
    pub angle_of_attack_degrees: f64,
    pub lift_coefficient: f64,
    pub drag_coefficient: f64,
    /// About a quarter of the chord, positive nose up.
    pub moment_coefficient: f64,
    pub glide_ratio: f64,
    /// Where the flow turns turbulent, as a fraction of the chord.
    pub transition_upper: f64,
    pub transition_lower: f64,
}

/// Measures an outline at any conditions, for example with a turbulator.
///
/// # Panics
///
/// If a Reynolds number is not above 0.
pub fn measure(
    coordinates: &[[f64; 2]],
    reynolds: &[f64],
    flow: &FlowConditions,
) -> Result<Vec<Measurement>, InvalidCoordinates> {
    let polars = AirfoilAnalysis::new(coordinates)?.polars(reynolds, flow);
    Ok(polars.iter().map(measurement).collect())
}

fn measurement(polar: &analysis::Polar) -> Measurement {
    let is_useful = polar.points.len() >= MIN_POINTS;
    let points: Vec<MeasuredPoint> = match is_useful {
        true => polar.points.iter().map(measured_point).collect(),
        false => Vec::new(),
    };
    let confidence = is_useful.then(|| median_confidence(polar));
    let by = |key: fn(&MeasuredPoint) -> f64| {
        let best = points.iter().max_by(|a, b| key(a).total_cmp(&key(b)));
        best.copied()
    };
    Measurement {
        reynolds: polar.reynolds,
        confidence,
        is_uncertain: confidence.is_none_or(|c| c < LOW_CONFIDENCE),
        highest_lift: by(|p| p.lift_coefficient),
        lowest_drag: by(|p| -p.drag_coefficient),
        best_glide: by(|p| p.glide_ratio),
        points,
    }
}

fn measured_point(point: &analysis::PolarPoint) -> MeasuredPoint {
    let c = point.coefficients;
    MeasuredPoint {
        angle_of_attack_degrees: point.angle_of_attack_degrees,
        lift_coefficient: round(c.lift_coefficient, 4),
        drag_coefficient: round(c.drag_coefficient, 5),
        moment_coefficient: round(c.moment_coefficient, 4),
        glide_ratio: round(c.lift_coefficient / c.drag_coefficient, 1),
        transition_upper: round(c.transition_upper, 3),
        transition_lower: round(c.transition_lower, 3),
    }
}

/// From the chord line. Also covers the time after the stall.
const TEST_FLIGHT_ANGLES_DEGREES: std::ops::RangeInclusive<i32> = -12..=20;
const TEST_FLIGHT_REYNOLDS_THOUSANDS: [u32; 12] =
    [20, 35, 50, 75, 100, 150, 200, 300, 450, 700, 1000, 1500];

/// What the test flight needs. `None` if the airfoil has no usable outline.
pub fn coefficient_table(airfoil: &Airfoil) -> Option<CoefficientTable> {
    let points = airfoil.coordinates_on_chord_line();
    let coordinates: Vec<[f64; 2]> = points.iter().map(|p| [p.x, p.y]).collect();
    let analysis = AirfoilAnalysis::new(&coordinates).ok()?;
    let angles: Vec<f64> = TEST_FLIGHT_ANGLES_DEGREES.map(f64::from).collect();
    let reynolds = TEST_FLIGHT_REYNOLDS_THOUSANDS.map(|thousands| f64::from(thousands) * 1000.0);
    let cases: Vec<(f64, f64)> = reynolds
        .iter()
        .flat_map(|&reynolds| angles.iter().map(move |&angle| (angle, reynolds)))
        .collect();
    let coefficients = analysis.coefficients(&cases, &FlowConditions::default());
    let rows = coefficients
        .chunks(angles.len())
        .map(|row| {
            row.iter()
                .map(|c| LiftAndDrag {
                    lift_coefficient: c.lift_coefficient,
                    drag_coefficient: c.drag_coefficient,
                })
                .collect()
        })
        .collect();
    CoefficientTable::new(angles, reynolds.to_vec(), rows).ok()
}

fn to_file(polar: &analysis::Polar) -> Polar {
    let coefficients = || polar.points.iter().map(|p| p.coefficients);
    let point = |lift, drag| [round(lift, 4), round(drag, 5)];
    Polar {
        reynolds: polar.reynolds,
        method: Some(METHOD.to_owned()),
        confidence: Some(median_confidence(polar)),
        points: coefficients()
            .map(|c| point(c.lift_coefficient, c.drag_coefficient))
            .collect(),
        unknown: UnknownFields::new(),
    }
}

/// The polar must have points.
fn median_confidence(polar: &analysis::Polar) -> f64 {
    let points = polar.points.iter();
    let mut confidences: Vec<f64> = points.map(|p| p.coefficients.confidence).collect();
    confidences.sort_by(f64::total_cmp);
    round(confidences[confidences.len() / 2], 3)
}

fn round(value: f64, decimals: i32) -> f64 {
    let factor = 10_f64.powi(decimals);
    (value * factor).round() / factor
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::library;

    #[test]
    fn a_glider_airfoil_gets_reliable_polars() {
        let polars = polars(&library().load("MH 32").unwrap().coordinates);
        assert_eq!(polars.len(), REYNOLDS_THOUSANDS.len());
        assert!(
            polars
                .iter()
                .all(|p| p.confidence.unwrap() > LOW_CONFIDENCE)
        );
        let points = &polars
            .iter()
            .find(|p| p.reynolds == 200_000.0)
            .unwrap()
            .points;
        let best = points.iter().map(|[lift, drag]| lift / drag);
        assert!((50.0..100.0).contains(&best.fold(0.0, f64::max)));
    }

    #[test]
    fn a_measurement_matches_the_polar_and_a_turbulator_moves_the_transition() {
        let coordinates = library().load("MH 32").unwrap().coordinates;
        let reynolds = [200_000.0];
        let measured = |flow| measure(&coordinates, &reynolds, &flow).unwrap().remove(0);
        let clean = measured(FlowConditions::default());
        let polars = polars(&coordinates);
        let polar = polars.iter().find(|p| p.reynolds == reynolds[0]).unwrap();
        let points = clean.points.iter();
        let points: Vec<_> = points
            .map(|p| [p.lift_coefficient, p.drag_coefficient])
            .collect();
        assert_eq!(points, polar.points);
        assert_eq!(clean.confidence, polar.confidence);

        let with_turbulator = measured(FlowConditions {
            forced_transition_upper: 0.1,
            ..FlowConditions::default()
        });
        let transition = |m: &Measurement| m.lowest_drag.unwrap().transition_upper;
        assert!(transition(&with_turbulator) < 0.15 && transition(&clean) > 0.2);
        assert!(measure(&[[1.0, 0.0]], &reynolds, &FlowConditions::default()).is_err());
    }

    #[test]
    fn much_camber_does_not_shorten_the_polar() {
        let polars = polars(&library().load("GOE 226 (MVA H.36)").unwrap().coordinates);
        let polar = polars.iter().find(|p| p.reynolds == 200_000.0).unwrap();
        assert!(polar.points.last().unwrap()[0] > 1.5);
        assert!(polar.confidence.unwrap() > LOW_CONFIDENCE);
    }

    #[test]
    fn an_unusual_airfoil_gets_a_low_confidence_and_a_useless_outline_nothing() {
        let polars = polars(&library().load("BE3309B").unwrap().coordinates);
        let polar = polars.iter().find(|p| p.reynolds == 100_000.0).unwrap();
        assert!(polar.confidence.unwrap() < LOW_CONFIDENCE);
        assert!(super::polars(&[[1.0, 0.0], [0.0, 0.0]]).is_empty());
    }
}
