use crate::{AirfoilAnalysis, AirfoilCoefficients, FlowConditions};

const FIRST_ANGLE_DEGREES: f64 = -10.0;
const ANGLE_STEP_DEGREES: f64 = 0.5;
const ANGLE_COUNT: usize = 51;
const SMALLEST_CONFIDENCE: f64 = 0.5;

/// Lift and drag of an airfoil at one Reynolds number.
#[derive(Debug, Clone, PartialEq)]
pub struct Polar {
    pub reynolds: f64,
    /// In order of rising angle of attack and rising lift.
    pub points: Vec<PolarPoint>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolarPoint {
    pub angle_of_attack_degrees: f64,
    pub coefficients: AirfoilCoefficients,
}

impl AirfoilAnalysis {
    /// Computes one polar for each Reynolds number, from -10 to 15 degrees.
    ///
    /// A polar ends where lift stops rising or where the confidence drops below 0.5. The last
    /// point is therefore not always the maximum lift.
    ///
    /// # Panics
    ///
    /// If a Reynolds number is not above 0.
    pub fn polars(&self, reynolds: &[f64], flow: &FlowConditions) -> Vec<Polar> {
        let angles: [f64; ANGLE_COUNT] =
            std::array::from_fn(|i| FIRST_ANGLE_DEGREES + ANGLE_STEP_DEGREES * i as f64);
        let cases: Vec<(f64, f64)> = reynolds
            .iter()
            .flat_map(|&reynolds| angles.map(|angle| (angle, reynolds)))
            .collect();
        let coefficients = self.coefficients(&cases, flow);
        let (per_reynolds, _) = coefficients.as_chunks::<ANGLE_COUNT>();
        per_reynolds
            .iter()
            .zip(reynolds)
            .map(|(coefficients, &reynolds)| {
                let points: Vec<PolarPoint> = angles
                    .iter()
                    .zip(coefficients)
                    .map(|(&angle_of_attack_degrees, &coefficients)| PolarPoint {
                        angle_of_attack_degrees,
                        coefficients,
                    })
                    .collect();
                Polar {
                    reynolds,
                    points: usable_part(&points).to_vec(),
                }
            })
            .collect()
    }
}

/// The part around zero lift where lift rises with the angle and the network is confident.
fn usable_part(points: &[PolarPoint]) -> &[PolarPoint] {
    let lift = |i: usize| points[i].coefficients.lift_coefficient;
    let is_confident = |i: usize| points[i].coefficients.confidence >= SMALLEST_CONFIDENCE;
    let mut first = (0..points.len())
        .min_by(|&a, &b| lift(a).abs().total_cmp(&lift(b).abs()))
        .unwrap_or(0);
    let mut last = first;
    while first > 0 && lift(first - 1) < lift(first) && is_confident(first - 1) {
        first -= 1;
    }
    while last + 1 < points.len() && lift(last + 1) > lift(last) && is_confident(last + 1) {
        last += 1;
    }
    &points[first..=last]
}
