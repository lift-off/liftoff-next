#[derive(Debug, Clone, Default, PartialEq)]
pub struct Airfoil {
    /// Trailing edge, upper side, leading edge, lower side, trailing edge.
    pub coordinates: Vec<Coordinate>,
    pub polars: Vec<Polar>,
}

/// Fractions of the chord, 0 at the leading edge and 1 at the trailing edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coordinate {
    pub x: f64,
    pub y: f64,
}

/// The points of one Reynolds number.
#[derive(Debug, Clone, PartialEq)]
pub struct Polar {
    pub reynolds: f64,
    pub points: Vec<PolarPoint>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolarPoint {
    pub lift_coefficient: f64,
    pub drag_coefficient: f64,
}
