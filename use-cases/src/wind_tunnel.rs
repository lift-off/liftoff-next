//! Computes the polars of airfoils that have none.

use liftoff_adapters::liftoff_file::{Polar, UnknownFields};
use liftoff_airfoil_analysis::{self as analysis, AirfoilAnalysis, FlowConditions};
use liftoff_core::airfoil::Airfoil;
use liftoff_core::test_flight::{CoefficientTable, LiftAndDrag};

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
    let mut confidences: Vec<f64> = coefficients().map(|c| c.confidence).collect();
    confidences.sort_by(f64::total_cmp);
    let point = |lift, drag| [round(lift, 4), round(drag, 5)];
    Polar {
        reynolds: polar.reynolds,
        method: Some(METHOD.to_owned()),
        confidence: Some(round(confidences[confidences.len() / 2], 3)),
        points: coefficients()
            .map(|c| point(c.lift_coefficient, c.drag_coefficient))
            .collect(),
        unknown: UnknownFields::new(),
    }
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
