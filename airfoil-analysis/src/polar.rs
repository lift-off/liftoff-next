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
    /// A polar holds the longest part where lift rises and the confidence is at least 0.5. The last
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

/// The longest part where lift rises with the angle and the network is confident. With much camber
/// the network is not confident around zero lift, so the part does not have to contain it.
fn usable_part(points: &[PolarPoint]) -> &[PolarPoint] {
    let is_confident = |p: &PolarPoint| p.coefficients.confidence >= SMALLEST_CONFIDENCE;
    let belong_together = |a: &PolarPoint, b: &PolarPoint| {
        let rises = a.coefficients.lift_coefficient < b.coefficients.lift_coefficient;
        rises && is_confident(a) && is_confident(b)
    };
    points
        .chunk_by(belong_together)
        .max_by_key(|part| part.len())
        .unwrap_or_default()
}
