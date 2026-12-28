use std::fmt;

use crate::units::Millimeters;

#[derive(Debug, Clone, PartialEq)]
pub enum CalculationError {
    MissingInput(Input),
    UnknownAirfoil(String),
    /// Fewer than three points, or no upper or lower side.
    UnusableAirfoil,
    /// The wing or the tail has no area.
    UnusablePlanform,
    /// The formulas of Perseke need an aspect ratio above about 3.
    AspectRatioTooLow,
    TailTooClose,
    /// A setting of the test flight is no number, or the mass is not above 0.
    UnusableSettings,
    SparTooWeak {
        position_mm: Millimeters,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    WingLoading,
    StaticMargin,
    LiftCoefficient,
    Airfoil,
    HorizontalTail,
    AirfoilThickness,
    SparWidth,
}

impl fmt::Display for CalculationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for CalculationError {}
