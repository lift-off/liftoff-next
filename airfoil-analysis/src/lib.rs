//! Airfoil analysis: computes lift, drag and moment of an airfoil from its coordinates.
//!
//! A port of [NeuralFoil](https://github.com/peterdsharpe/NeuralFoil) 0.4.3 by Peter Sharpe
//! (MIT, see `LICENSE-NeuralFoil.txt`), a neural network trained on XFOIL results.
//! Works offline and has no dependencies. Low speed only (Mach 0), no flaps.

mod network;
mod polar;
mod shape_fit;

use network::{INPUT_COUNT, LatentInput};
use shape_fit::ShapeFit;

pub use polar::{Polar, PolarPoint};
pub use shape_fit::InvalidCoordinates;

/// Air flow around the airfoil, apart from angle of attack and Reynolds number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlowConditions {
    /// Ncrit: how much a disturbance grows before the flow turns turbulent. Not below 0.
    /// 9 is an average wind tunnel, 12 to 14 a glider in calm air, 4 to 8 a dirty wind tunnel.
    pub critical_amplification: f64,
    /// Where a turbulator forces transition on the upper side, as a fraction of the chord.
    /// 1 means no turbulator.
    pub forced_transition_upper: f64,
    /// Same as `forced_transition_upper`, for the lower side.
    pub forced_transition_lower: f64,
}

impl Default for FlowConditions {
    fn default() -> Self {
        Self {
            critical_amplification: 9.0,
            forced_transition_upper: 1.0,
            forced_transition_lower: 1.0,
        }
    }
}

/// Result for one angle of attack and one Reynolds number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirfoilCoefficients {
    /// From 0 to 1. Roughly how likely XFOIL is to find a solution, lower for unusual inputs.
    /// It is not an error estimate.
    pub confidence: f64,
    pub lift_coefficient: f64,
    pub drag_coefficient: f64,
    /// About the point (0.25, 0) of the coordinates, positive nose up.
    pub moment_coefficient: f64,
    /// Where the flow turns turbulent on the upper side, as a fraction of the chord.
    pub transition_upper: f64,
    /// Where the flow turns turbulent on the lower side, as a fraction of the chord.
    pub transition_lower: f64,
}

/// An airfoil that is ready to be analyzed at any angle of attack and Reynolds number.
#[derive(Debug, Clone, PartialEq)]
pub struct AirfoilAnalysis {
    shape: ShapeFit,
}

impl AirfoilAnalysis {
    /// Takes the contour as `[x, y]` in fractions of the chord, from trailing edge around the
    /// leading edge back to the trailing edge, in either direction.
    pub fn new(coordinates: &[[f64; 2]]) -> Result<Self, InvalidCoordinates> {
        Ok(Self {
            shape: shape_fit::fit(coordinates)?,
        })
    }

    /// Computes one result for each pair of angle of attack in degrees and Reynolds number.
    ///
    /// Many pairs in one call are much faster than many calls. Angles beyond about 40 degrees are
    /// not covered by the training data. The confidence is then close to 0.
    ///
    /// # Panics
    ///
    /// If a Reynolds number is not above 0.
    pub fn coefficients(
        &self,
        angles_and_reynolds: &[(f64, f64)],
        flow: &FlowConditions,
    ) -> Vec<AirfoilCoefficients> {
        let inputs: Vec<LatentInput> = angles_and_reynolds
            .iter()
            .map(|&(angle_of_attack_degrees, reynolds)| {
                assert!(reynolds > 0.0, "Reynolds number {reynolds} is not above 0");
                self.encode(angle_of_attack_degrees, reynolds, flow)
            })
            .collect();
        network::evaluate(&inputs)
            .into_iter()
            .zip(angles_and_reynolds)
            .map(|(output, &(angle_of_attack_degrees, _))| {
                self.decode(output, angle_of_attack_degrees)
            })
            .collect()
    }

    fn encode(
        &self,
        angle_of_attack_degrees: f64,
        reynolds: f64,
        flow: &FlowConditions,
    ) -> LatentInput {
        let shape = &self.shape;
        let angle = (angle_of_attack_degrees + shape.incidence_degrees).to_radians();
        let mut input = [0.0; INPUT_COUNT];
        input[..8].copy_from_slice(&shape.upper_weights);
        input[8..16].copy_from_slice(&shape.lower_weights);
        input[16] = shape.leading_edge_weight;
        input[17] = shape.trailing_edge_thickness.max(0.0) * 50.0;
        input[18] = (2.0 * angle).sin();
        input[19] = angle.cos();
        input[20] = 1.0 - angle.cos().powi(2);
        input[21] = ((reynolds * shape.chord).ln() - 12.5) / 3.5;
        input[22] = 0.0; // Mach number
        input[23] = (flow.critical_amplification.max(0.0) - 9.0) / 4.5;
        input[24] = flow.forced_transition_upper.clamp(0.0, 1.0);
        input[25] = flow.forced_transition_lower.clamp(0.0, 1.0);
        input
    }

    fn decode(
        &self,
        output: network::LatentOutput,
        angle_of_attack_degrees: f64,
    ) -> AirfoilCoefficients {
        let [
            confidence,
            lift,
            drag,
            moment,
            transition_upper,
            transition_lower,
        ] = output;
        let lift_coefficient = lift / 2.0;
        let drag_coefficient = ((drag - 2.0) * 2.0).exp();
        AirfoilCoefficients {
            confidence: 0.5 * (1.0 + (confidence / 2.0).tanh()),
            lift_coefficient,
            drag_coefficient,
            moment_coefficient: self.moment_about_given_quarter_chord(
                moment / 20.0,
                lift_coefficient,
                drag_coefficient,
                angle_of_attack_degrees.to_radians(),
            ),
            transition_upper: transition_upper.clamp(0.0, 1.0),
            transition_lower: transition_lower.clamp(0.0, 1.0),
        }
    }

    /// The network knows only the fitted airfoil, whose quarter chord can lie elsewhere.
    fn moment_about_given_quarter_chord(
        &self,
        fitted_moment: f64,
        lift: f64,
        drag: f64,
        angle: f64,
    ) -> f64 {
        let shape = &self.shape;
        let incidence = shape.incidence_degrees.to_radians();
        let reference_x = 0.25 * incidence.cos() + (shape.leading_edge[0] - 0.25) / shape.chord;
        let reference_y = -0.25 * incidence.sin() + shape.leading_edge[1] / shape.chord;
        let normal_force = lift * angle.cos() + drag * angle.sin();
        let axial_force = drag * angle.cos() - lift * angle.sin();
        fitted_moment - normal_force * reference_x + axial_force * reference_y
    }
}
