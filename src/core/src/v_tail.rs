//! A V-tail works as a horizontal and as a vertical tail at once.
//!
//! Purser and Campbell, Experimental verification of a simplified vee-tail theory, NACA Report 823,
//! 1945. Wind tunnel tests confirm it for a dihedral of up to about 40 degrees.

use crate::error::CalculationError;
use crate::model::Variant;
use crate::units::{Degrees, SquareDecimeters};

/// Below this opening angle, the wind tunnel tests no longer confirm the formulas.
pub const LEAST_CONFIRMED_OPENING_ANGLE: Degrees = Degrees(100.0);

/// The parts of the real area that replace a horizontal and a vertical tail. Together they are the
/// real area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VTailAreas {
    pub horizontal_dm2: SquareDecimeters,
    pub vertical_dm2: SquareDecimeters,
}

/// Angle between each half of the tail and the horizontal, 0 for a horizontal tail. In radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TailDihedral(f64);

impl TailDihedral {
    pub fn of(variant: &Variant) -> Result<Self, CalculationError> {
        let Some(opening) = variant.v_tail_opening_angle_degrees else {
            return Ok(Self(0.0));
        };
        if !(opening.0 > 0.0 && opening.0 <= 180.0) {
            return Err(CalculationError::UnusablePlanform);
        }
        Ok(Self(((180.0 - opening.0) / 2.0).to_radians()))
    }

    pub fn cos(self) -> f64 {
        self.0.cos()
    }

    /// Equation 13. The lift slope belongs to the real aspect ratio.
    pub fn horizontal_share(self) -> f64 {
        self.cos().powi(2)
    }

    /// Equation 14.
    fn vertical_share(self) -> f64 {
        self.0.sin().powi(2)
    }

    /// `None` for a variant with a horizontal tail.
    pub fn areas(self, variant: &Variant, real_area_dm2: f64) -> Option<VTailAreas> {
        variant.v_tail_opening_angle_degrees.map(|_| VTailAreas {
            horizontal_dm2: SquareDecimeters(real_area_dm2 * self.horizontal_share()),
            vertical_dm2: SquareDecimeters(real_area_dm2 * self.vertical_share()),
        })
    }
}
